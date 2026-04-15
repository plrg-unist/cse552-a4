use std::collections::HashMap;

use Interval::Range;
use rustc_middle::{
    mir::{BasicBlock, Local, Location},
    ty::TyCtxt,
};
use rustc_span::def_id::LocalDefId;

use crate::{analysis, domains::*, utils};

const BOT: Interval = Interval::Bot;

fn print_mir_with_res(res: &HashMap<ProgramPoint, AbsState>, tcx: TyCtxt<'_>) {
    for def_id in tcx.hir_body_owners() {
        println!("{}", tcx.item_name(def_id.to_def_id()));
        let body = tcx.optimized_mir(def_id);
        for (bb, bbd) in body.basic_blocks.iter_enumerated() {
            println!("  {bb:?}");
            for (i, stmt) in bbd.statements.iter().enumerate() {
                let location = Location {
                    block: bb,
                    statement_index: i,
                };
                let pp = ProgramPoint::new(def_id, location);
                println!("    // {:?}", res.get(&pp));
                println!("    {i}: {stmt:?}");
            }
            let location = Location {
                block: bb,
                statement_index: bbd.statements.len(),
            };
            let pp = ProgramPoint::new(def_id, location);
            println!("    // {:?}", res.get(&pp));
            println!("    {}: {:?}", bbd.statements.len(), bbd.terminator().kind);
        }
    }
}

fn embed_mir(funcs: &[(&str, &str, &str)]) -> String {
    let mut code = r#"
        #![feature(core_intrinsics, custom_mir)]
        #![allow(internal_features)]
        use core::intrinsics::mir::*;
        "#
    .to_string();
    for (name, params, body) in funcs {
        use std::fmt::Write as _;
        write!(
            code,
            r#"
            #[custom_mir(dialect = "runtime", phase = "optimized")]
            fn {name}({params}) -> i32 {{
                mir! {{ {body} }}
            }}
            "#,
        )
        .unwrap();
    }
    code
}

fn make_name_to_def_id_map(tcx: TyCtxt<'_>) -> HashMap<String, LocalDefId> {
    let mut map = HashMap::new();
    for def_id in tcx.hir_body_owners() {
        let name = tcx.item_name(def_id.to_def_id()).to_string();
        map.insert(name, def_id);
    }
    map
}

fn test(funcs: &[(&str, &str, &str)], expected: &[(&str, usize, usize, &[(usize, Interval)])]) {
    let code = embed_mir(funcs);
    utils::run_compiler_on_str(&code, |tcx| {
        let res = analysis::analyze(tcx);
        print_mir_with_res(&res, tcx);
        let name_to_def_id = make_name_to_def_id_map(tcx);
        for (func, bb, stmt_idx, intervals) in expected {
            let location = Location {
                block: BasicBlock::from_usize(*bb),
                statement_index: *stmt_idx,
            };
            let def_id = name_to_def_id[*func];
            let pp = ProgramPoint::new(def_id, location);
            let state = res.get(&pp);
            for (local, interval) in *intervals {
                let var = LocalVar::new(def_id, Local::from_usize(*local));
                let expected = state.and_then(|state| state.0.get(&var)).unwrap_or(&BOT);
                assert_eq!(interval, expected, "{func}@bb{bb}:{stmt_idx} _{local}");
            }
        }
    })
    .unwrap();
}

#[test]
fn test_simple() {
    let funcs: &[(&str, &str, &str)] = &[
        (
            "main",
            "",
            "
            let x;
            let y;
            let z;
            {
                x = 1;
                Call(y = foo(x), ReturnTo(bb1), UnwindContinue())
            }
            bb1 = {
                z = x + y;
                RET = z;
                Return()
            }
            ",
        ),
        (
            "foo",
            "a: i32",
            "
            {
                RET = a + a;
                Return()
            }
            ",
        ),
    ];
    let expected: &[(&str, usize, usize, &[(usize, Interval)])] = &[
        ("foo", 0, 0, &[(0, BOT), (1, Range(Some(1), Some(1)))]),
        (
            "foo",
            0,
            1,
            &[(0, Range(Some(2), Some(2))), (1, Range(Some(1), Some(1)))],
        ),
        (
            "main",
            1,
            0,
            &[
                (1, Range(Some(1), Some(1))),
                (2, Range(Some(2), Some(2))),
                (3, BOT),
            ],
        ),
        (
            "main",
            1,
            1,
            &[
                (1, Range(Some(1), Some(1))),
                (2, Range(Some(2), Some(2))),
                (3, Range(Some(3), Some(3))),
            ],
        ),
    ];
    test(funcs, expected);
}

#[test]
fn test_two_call_sites() {
    let funcs: &[(&str, &str, &str)] = &[
        (
            "main",
            "input: i32",
            "
            let x;
            let y;
            let z;
            let w;
            let b;
            {
                b = input == 0;
                match b {
                    true => bb1,
                    _ => bb2,
                }
            }
            bb1 = {
                x = 1;
                Call(y = foo(x), ReturnTo(bb3), UnwindContinue())
            }
            bb2 = {
                z = 2;
                Call(w = foo(z), ReturnTo(bb4), UnwindContinue())
            }
            bb3 = {
                Goto(bb5)
            }
            bb4 = {
                Goto(bb5)
            }
            bb5 = {
                RET = 0;
                Return()
            }
            ",
        ),
        (
            "foo",
            "a: i32",
            "
            {
                RET = a + a;
                Return()
            }
            ",
        ),
    ];
    let expected: &[(&str, usize, usize, &[(usize, Interval)])] = &[
        ("foo", 0, 0, &[(0, BOT), (1, Range(Some(1), Some(2)))]),
        (
            "foo",
            0,
            1,
            &[(0, Range(Some(2), Some(4))), (1, Range(Some(1), Some(2)))],
        ),
        (
            "main",
            3,
            0,
            &[
                (2, Range(Some(1), Some(1))),
                (3, Range(Some(2), Some(4))),
                (4, BOT),
                (5, BOT),
            ],
        ),
        (
            "main",
            4,
            0,
            &[
                (2, BOT),
                (3, BOT),
                (4, Range(Some(2), Some(2))),
                (5, Range(Some(2), Some(4))),
            ],
        ),
        (
            "main",
            5,
            0,
            &[
                (2, Range(Some(1), Some(1))),
                (3, Range(Some(2), Some(4))),
                (4, Range(Some(2), Some(2))),
                (5, Range(Some(2), Some(4))),
            ],
        ),
    ];
    test(funcs, expected);
}

#[test]
fn test_recursion() {
    let funcs: &[(&str, &str, &str)] = &[
        (
            "main",
            "",
            "
            let x;
            {
                Call(x = foo(10), ReturnTo(bb1), UnwindContinue())
            }
            bb1 = {
                RET = x;
                Return()
            }
            ",
        ),
        (
            "foo",
            "x: i32",
            "
            let y;
            let z;
            let b;
            {
                b = x <= 0;
                match b {
                    true => bb1,
                    _ => bb2,
                }
            }
            bb1 = {
                RET = 0;
                Goto(bb4)
            }
            bb2 = {
                y = x - 1;
                Call(z = foo(y), ReturnTo(bb3), UnwindContinue())
            }
            bb3 = {
                RET = z + 1;
                Goto(bb4)
            }
            bb4 = {
                Return()
            }
            ",
        ),
    ];
    let expected: &[(&str, usize, usize, &[(usize, Interval)])] = &[
        ("foo", 0, 0, &[(1, Range(Some(0), Some(10)))]),
        ("foo", 1, 0, &[(1, Range(Some(0), Some(0)))]),
        (
            "foo",
            1,
            1,
            &[(0, Range(Some(0), Some(0))), (1, Range(Some(0), Some(0)))],
        ),
        ("foo", 2, 0, &[(1, Range(Some(1), Some(10)))]),
        (
            "foo",
            2,
            1,
            &[(1, Range(Some(1), Some(10))), (2, Range(Some(0), Some(9)))],
        ),
        ("foo", 3, 0, &[(3, Range(Some(0), None))]),
        (
            "foo",
            3,
            1,
            &[(0, Range(Some(1), None)), (3, Range(Some(0), None))],
        ),
        ("foo", 4, 0, &[(0, Range(Some(0), None))]),
    ];
    test(funcs, expected);
}
