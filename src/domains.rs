use std::collections::HashMap;

use rustc_middle::mir::{Local, Location};
use rustc_span::def_id::LocalDefId;

/// Interval abstract domain for `i32` values.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Interval {
    /// A closed interval with optional infinite bounds.
    Range(Option<i32>, Option<i32>),
    /// The empty interval.
    Bot,
}

impl std::fmt::Debug for Interval {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Interval::Range(Some(l), Some(u)) => write!(f, "[{l}, {u}]"),
            Interval::Range(Some(l), None) => write!(f, "[{l}, ∞]"),
            Interval::Range(None, Some(u)) => write!(f, "[-∞, {u}]"),
            Interval::Range(None, None) => write!(f, "[-∞, ∞]"),
            Interval::Bot => write!(f, "⊥"),
        }
    }
}

/// A MIR local identified with its enclosing function.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct LocalVar {
    /// Function containing the local.
    pub func: LocalDefId,
    /// Local index within the function body.
    pub local: Local,
}

impl std::fmt::Debug for LocalVar {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::utils::fmt_def_id(f, self.func)?;
        write!(f, "::{:?}", self.local)
    }
}

impl LocalVar {
    /// Creates a local variable identifier.
    #[inline]
    pub fn new(func: LocalDefId, local: Local) -> Self {
        Self { func, local }
    }
}

/// Abstract state mapping MIR locals to intervals.
#[derive(Clone)]
pub struct AbsState(pub HashMap<LocalVar, Interval>);

impl std::fmt::Debug for AbsState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut entries = self.0.iter().collect::<Vec<_>>();
        entries.sort_by_key(|(var, _)| (var.func.local_def_index.index(), var.local));
        f.debug_map().entries(entries).finish()
    }
}

/// A MIR location identified with its enclosing function.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct ProgramPoint {
    /// Function containing the location.
    pub func: LocalDefId,
    /// Location within the function body.
    pub location: Location,
}

impl std::fmt::Debug for ProgramPoint {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        crate::utils::fmt_def_id(f, self.func)?;
        write!(f, "@{:?}", self.location)
    }
}

impl ProgramPoint {
    /// Creates a program point.
    #[inline]
    pub fn new(func: LocalDefId, location: Location) -> Self {
        Self { func, location }
    }
}
