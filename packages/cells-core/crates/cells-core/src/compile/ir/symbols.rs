//! Which cells may hold a symbolic number, a coordinate that is math and no
//! number (ADR 0139), told from how each was planned: a coordinate computed
//! from one is math too (#3441). The build and the template graph ask the
//! same of their own cells ([`reaches_symbol`]).

use std::hash::Hash;

use super::source::{Arg, Flow, Sel, Source};
use super::{Plans, RefId, expr};
use crate::components::{PropAt, PropSel};
use crate::fx::HashMap;
use crate::program::{OpSpec, SymKind, VecOp};

impl Plans {
    /// Whether the cell planned as `source` may hold a symbolic number of
    /// its own, written `a` or read from a math. If not, it holds one where
    /// one of the cells `each` is given does, or is math, which it passes
    /// on or computes with.
    pub(crate) fn symbol_from(&self, source: &Source, each: &mut dyn FnMut(Arg)) -> bool {
        let Source::Flow(flow) = source else {
            return false;
        };
        match flow {
            Flow::Symbol(_) => return true,
            Flow::Math(id) if self.coord_maths.contains(id) => {
                // With a symbol of its own, `a+$n`.
                if !self.arena.is_numeric(*id) {
                    return true;
                }
                let each = std::cell::RefCell::new(each);
                self.arena.any_cell(*id, &|leaf| {
                    if let expr::Expr::Cell(p) = self.arena.get(leaf) {
                        (each.borrow_mut())(Arg::Ref(*p, Sel::Whole));
                    }
                    false
                });
            }
            Flow::Alias(arg) => each(*arg),
            Flow::VecOut(head, _) => each(Arg::Own(*head)),
            Flow::Op(op, args) => {
                let read = match **op {
                    OpSpec::Sym(SymKind::Coordinate | SymKind::LineCoeffs) => return true,
                    OpSpec::Copy
                    | OpSpec::Shown
                    | OpSpec::ReadOnly
                    | OpSpec::BlankTo
                    | OpSpec::ZeroTo
                    | OpSpec::NumberOrMath
                    | OpSpec::NonNegTo
                    | OpSpec::SubCoord
                    | OpSpec::MulCoord
                    | OpSpec::Length
                    | OpSpec::Vec(
                        VecOp::Pair { .. }
                        | VecOp::Centroid { .. }
                        | VecOp::SegmentMeasures
                        | VecOp::CircleCenterPoint
                        | VecOp::CircleTwoPointsRadius
                        | VecOp::Magnitude,
                    ) => args.len(),
                    // The point constrained, which it leaves where it is no
                    // number; the constraint's own after.
                    OpSpec::Vec(VecOp::Constrain { .. }) => args.len().min(2),
                    _ => 0,
                };
                args[..read].iter().for_each(|&arg| each(arg));
            }
            _ => {}
        }
        false
    }

    /// Whether any cell of the document may hold a symbolic number that a
    /// coordinate computes with: one is written or read from a math, or a
    /// reference is to what may be math.
    pub(crate) fn finds_symbols(&self) -> bool {
        if self.coord_maths.is_empty() {
            return false;
        }
        (self.templates.iter().flat_map(|t| &t.tables.plans))
            .flat_map(|plan| &plan.props)
            .any(|source| {
                let mut math = matches!(source, Source::Flow(Flow::Op(op, _))
                    if matches!(**op, OpSpec::NumberOrMath));
                self.symbol_from(source, &mut |arg| {
                    math |= match arg {
                        Arg::Ref(p, Sel::Whole | Sel::Coord(_)) => !self.names_a_number(p),
                        // A port of an element of the document, asked of
                        // its own.
                        _ => false,
                    }
                }) || math
            })
    }

    /// Whether reference `p` names a cell that is a number by its type: a
    /// prop that is one, or a coordinate of a point.
    fn names_a_number(&self, p: RefId) -> bool {
        let plan = &self.refs[p.index()];
        let Some(rp) = plan.prop.filter(|_| plan.then.is_none()) else {
            return false;
        };
        let PropSel::At(PropAt::Position(k)) = rp.sel else {
            return false;
        };
        let coordinate = matches!(rp.of.default_sel(), Some(s @ PropSel::Parts { .. })
            if s.parts().contains(&(k as _)));
        coordinate
            || (rp.of.prop_defs().get(k)).is_some_and(|d| {
                d.expr.is_none()
                    && rp.of.prop_type(d.name).and_then(|t| t.value_kind())
                        == Some(crate::compile::api::ValueKind::Number)
            })
    }
}

/// What one cell says of whether it holds a symbolic number.
pub(crate) enum SymbolOf {
    /// It may.
    Symbol,
    /// It does where one of the cells it gave does.
    AsThose,
    /// It is not known yet: what it reads isn't built.
    Unknown,
}

/// Whether cell `start` may hold a symbolic number, through any number of
/// cells: `ask` says it of one, giving the cells it reads. What is found is
/// kept in `known`, but no "no" while something isn't built yet.
pub(crate) fn reaches_symbol<N: Copy + Eq + Hash>(
    start: N,
    known: &mut HashMap<N, bool>,
    ask: &mut dyn FnMut(N, &mut Vec<N>) -> SymbolOf,
) -> bool {
    if let Some(&found) = known.get(&start) {
        return found;
    }
    // Each cell reached, and which one read it.
    let mut reached = vec![(start, 0)];
    // Held as a "no" while the rest is asked, so none is asked twice.
    known.insert(start, false);
    let mut reads = Vec::new();
    let (mut built, mut found) = (true, None);
    let mut k = 0;
    while found.is_none() && k < reached.len() {
        reads.clear();
        match ask(reached[k].0, &mut reads) {
            SymbolOf::Symbol => found = Some(k),
            SymbolOf::Unknown => built = false,
            SymbolOf::AsThose => {
                for &n in &reads {
                    match known.get(&n) {
                        Some(true) => found = Some(k),
                        Some(false) => {}
                        None => {
                            known.insert(n, false);
                            reached.push((n, k));
                        }
                    }
                }
            }
        }
        k += 1;
    }
    if found.is_some() || !built {
        for (n, _) in &reached {
            known.remove(n);
        }
    }
    // Every cell between it and the symbol holds one too.
    if let Some(mut k) = found {
        loop {
            known.insert(reached[k].0, true);
            if k == 0 {
                break;
            }
            k = reached[k].1;
        }
    }
    found.is_some()
}
