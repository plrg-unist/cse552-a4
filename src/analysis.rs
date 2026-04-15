use std::collections::HashMap;

use rustc_middle::{
    mir::{
        BinOp, Const, Local, Location, Operand, Place, Rvalue, Statement, StatementKind,
        Terminator, TerminatorKind,
    },
    ty::{TyCtxt, TyKind},
};
use rustc_span::def_id::LocalDefId;

use crate::domains::*;

/// Runs interprocedural interval analysis with `main` as entry point.
pub fn analyze(tcx: TyCtxt<'_>) -> HashMap<ProgramPoint, AbsState> {
    let mut cmp_assigns = HashMap::new();
    for def_id in tcx.hir_body_owners() {
        let body = tcx.optimized_mir(def_id);

        use crate::rustc_middle::mir::visit::Visitor as _;
        let mut visitor = CmpVisitor::default();
        visitor.visit_body(body);

        cmp_assigns.insert(def_id, visitor.cmp_assigns);
    }

    // possibly more preparation steps

    let mut analysis = IntervalAnalysis {
        tcx,
        cmp_assigns,
        states: HashMap::new(),
    };
    analysis.find_fixed_point();
    analysis.narrow_fixed_point();
    analysis.states
}

/// Holds the transfer logic and fixed-point procedures for interval analysis.
struct IntervalAnalysis<'tcx> {
    tcx: TyCtxt<'tcx>,
    /// Remembers each boolean comparison temporary as `(op, tested_local, constant)`
    /// so `SwitchInt` transfer can refine the corresponding branch states.
    cmp_assigns: HashMap<LocalDefId, HashMap<Local, (BinOp, Local, i32)>>,
    /// Maps each program point to its current abstract state.
    states: HashMap<ProgramPoint, AbsState>,
    // possibly more fields
}

impl IntervalAnalysis<'_> {
    /// Computes a widening-based fixed point.
    fn find_fixed_point(&mut self) {
        todo!()
    }

    /// Refines the widened result by propagating information with narrowing.
    fn narrow_fixed_point(&mut self) {
        todo!()
    }

    /// Applies the abstract semantics of one assignment statement.
    fn transfer_stmt(
        &self,
        stmt: &Statement<'_>,
        _curr_func: LocalDefId,
        state: &AbsState,
    ) -> AbsState {
        if let StatementKind::Assign(box (_, r)) = &stmt.kind {
            match r {
                Rvalue::Use(_) => todo!(),
                Rvalue::BinaryOp(op, _) => match op {
                    BinOp::Add => todo!(),
                    BinOp::Sub => todo!(),
                    BinOp::Mul => todo!(),
                    BinOp::Div => todo!(),
                    BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge | BinOp::Eq | BinOp::Ne => {
                        state.clone()
                    }
                    _ => panic!("unsupported"),
                },
                _ => panic!("unsupported"),
            }
        } else {
            panic!("unsupported")
        }
    }

    /// Propagates an abstract state through one terminator to its successors.
    fn transfer_term(
        &self,
        term: &Terminator<'_>,
        curr_func: LocalDefId,
        _state: &AbsState,
    ) -> Vec<(AbsState, ProgramPoint)> {
        match &term.kind {
            TerminatorKind::Goto { .. } => todo!(),
            TerminatorKind::SwitchInt { discr, targets } => {
                let discr = discr.place().unwrap().local;
                let (_binop, _l, _r) = self.cmp_assigns[&curr_func][&discr];
                let _true_branch = targets.target_for_value(1);
                let _false_branch = targets.otherwise();
                todo!()
            }
            TerminatorKind::Return => todo!(),
            TerminatorKind::Call {
                func,
                args: _args,
                destination: _destination,
                target,
                ..
            } => {
                let _callee = if let Operand::Constant(c) = func
                    && let Const::Val(_, ty) = c.const_
                    && let TyKind::FnDef(def_id, _) = ty.kind()
                    && let Some(def_id) = def_id.as_local()
                {
                    def_id
                } else {
                    panic!("unsupported");
                };
                let _target = target.unwrap();
                todo!()
            }
            _ => panic!("unsupported"),
        }
    }
}

impl AbsState {
    /// Joins two abstract states.
    fn join(&self, _other: &Self) -> Self {
        todo!()
    }

    /// Widens two abstract states.
    fn widen(&self, _other: &Self) -> Self {
        todo!()
    }

    /// Narrows two abstract states.
    fn narrow(&self, _other: &Self) -> Self {
        todo!()
    }
}

impl Interval {
    /// Returns the least upper bound of two intervals.
    fn join(&self, _other: &Self) -> Self {
        todo!()
    }

    /// Applies interval widening to accelerate convergence.
    fn widen(&self, _other: &Self) -> Self {
        todo!()
    }

    /// Returns the greatest lower bound of two intervals.
    fn meet(&self, _other: &Self) -> Self {
        todo!()
    }

    /// Refines widened bounds.
    fn narrow(&self, _other: &Self) -> Self {
        todo!()
    }

    /// Computes the best interval abstraction of integer addition.
    fn add(&self, _other: &Self) -> Self {
        todo!()
    }

    /// Computes the best interval abstraction of integer subtraction.
    fn sub(&self, _other: &Self) -> Self {
        todo!()
    }

    /// Computes the best interval abstraction of integer multiplication.
    fn mul(&self, _other: &Self) -> Self {
        todo!()
    }

    /// Computes the best interval abstraction of integer division.
    fn div(&self, _other: &Self) -> Self {
        todo!()
    }

    /// Keeps only values that are strictly smaller than `n`.
    fn filter_lt(&self, _n: i32) -> Self {
        todo!()
    }

    /// Keeps only values that are smaller than or equal to `n`.
    fn filter_le(&self, _n: i32) -> Self {
        todo!()
    }

    /// Keeps only values that are strictly greater than `n`.
    fn filter_gt(&self, _n: i32) -> Self {
        todo!()
    }

    /// Keeps only values that are greater than or equal to `n`.
    fn filter_ge(&self, _n: i32) -> Self {
        todo!()
    }

    /// Keeps only values that are equal to `n`.
    fn filter_eq(&self, _n: i32) -> Self {
        todo!()
    }

    /// Keeps only values that are different from `n`.
    fn filter_ne(&self, _n: i32) -> Self {
        todo!()
    }
}

/// Records comparison assignments so branch transfer can recover the tested condition.
#[derive(Default, Debug, Clone)]
struct CmpVisitor {
    /// Maps a temporary boolean local to the comparison `(op, tested_local, constant)`.
    cmp_assigns: HashMap<Local, (BinOp, Local, i32)>,
}

impl<'tcx> rustc_middle::mir::visit::Visitor<'tcx> for CmpVisitor {
    /// Collects assignments of the form `tmp = x cop c` for later `SwitchInt` filtering.
    fn visit_assign(&mut self, place: &Place<'tcx>, rvalue: &Rvalue<'tcx>, location: Location) {
        self.super_assign(place, rvalue, location);
        if let Rvalue::BinaryOp(
            op @ (BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge | BinOp::Eq | BinOp::Ne),
            box (l, r),
        ) = rvalue
            && let Some(l) = l.place()
            && let Some(r) = r.constant()
        {
            self.cmp_assigns.insert(
                place.local,
                (*op, l.local, r.const_.try_to_scalar_int().unwrap().to_i32()),
            );
        }
    }
}
