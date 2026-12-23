//! `<and>`, `<or>`, `<xor>`, `<iff>` and `<implies>`, which share their
//! table: a boolean over their children read as a list (ADR 0041), one
//! operand per text piece (`true`, `false`) and per reference.

use super::{PieceKind, operands};
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;
use crate::limits::byte;
use crate::program::{Reduction, VecOp};

component! {
    /// A boolean connective over its operands, each tag with its own.
    tags {
        /// `<and>true $b</and>`: true when every operand is. A blank operand
        /// (an empty input, an entry past a list's end) is not true, and a
        /// request cannot change it (VALUES-1.3).
        "and" => Reduction::All,
        /// `<or>`: true when some operand is.
        "or" => Reduction::Any,
        /// `<xor>`: true when exactly one operand is.
        "xor" => Reduction::Xor,
        /// `<iff>`: true when every operand is as the first is.
        "iff" => Reduction::Iff,
        /// `<implies>`: true when the first operand implies the second; of one
        /// operand, its negation; of none, true; of more than two, false.
        "implies" => Reduction::Implies,
    }
    flags: [copyable, compares_nothing],
    value: Boolean,
    props {
        value: by_planner { rendered },
    }
    children: List,
    planner: Plan(plan),
}

/// Its `value`: its connective, its tag's, over a hidden port per
/// operand ([`operands`]), each read two-valued, a blank as false, so the
/// boolean is never blank (VALUES-1.3); with none, what the connective
/// gives of none.
fn plan(ctx: &mut PlanCtx<'_, '_>, &op: &Reduction) -> Result<ElemWiring> {
    let ty = ctx.component_type();
    let pieces = ctx.list_entries(Attrs::of(ctx.record()).children, f64::INFINITY)?;
    let mut wiring = ElemWiring::of(ty);
    let args: Vec<Port> = operands(ctx, &mut wiring, pieces, PieceKind::Boolean, false)?
        .into_iter()
        .map(|p| wiring.hidden(Source::computed(crate::program::OpSpec::Truthy, vec![p])))
        .collect();
    let value = if args.is_empty() {
        Wire::constant(op.eval(&[]))
    } else {
        let n = byte(args.len());
        Source::vector(VecOp::Reduce { op, n }, args).into()
    };
    wiring.set_planned(Planned { value });
    Ok(wiring)
}

#[cfg(test)]
#[path = "logic.spec.rs"]
mod spec;
