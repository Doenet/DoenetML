//! `<cumulativeSum>`, `<cumulativeProduct>`, `<cumulativeMin>`,
//! `<cumulativeMax>` and `<differences>`, which share their table: a list
//! over the prefixes of their children read as a list (ADR 0041), one
//! operand per text piece and per reference, as the current core's scan
//! operators (`MathListOperators.js`) compute them: numbers, or, when an
//! operand can be a non-number, expressions (ADR 0043, per element).

use super::over_math::{self, Kind};
use super::sort::{live_count, live_operands};
use super::{PieceKind, operands};
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::limits::byte;
use crate::program::{OpSpec, Post, Reduction, Scan, VecOp};

component! {
    /// A running reduction of its operands as a list, each tag with its own
    /// scan.
    tags {
        /// `<cumulativeSum>30 45 12</cumulativeSum>`: the running sums of its
        /// operands, each a number, math text or a reference, as a list
        /// (`numbers`, `number1`, ...) as long as its operands: numbers, or,
        /// over math (an operand that can be an expression, or
        /// `forceSymbolic`), the expressions `x`, `x + y`, ..., unless
        /// `forceNumeric`. A request cannot change an entry, as in the current
        /// core.
        "cumulativeSum" => Scan::Sum,
        /// `<cumulativeProduct>`: the running products of its operands.
        "cumulativeProduct" => Scan::Product,
        /// `<cumulativeMin>`: the running minima of its operands.
        "cumulativeMin" => Scan::Min,
        /// `<cumulativeMax>`: the running maxima of its operands.
        "cumulativeMax" => Scan::Max,
        /// `<differences>`: each operand less the one before it, one fewer than
        /// its operands.
        "differences" => Scan::Differences => .with_entries_less(1),
    }
    flags: [copyable, settings_for_entries, joins_references],
    default_prop: numbers,
    props {
        // How many entries it lists: the live length, all of them but for
        // a collection among its operands whose count only the run knows
        // (ADR 0129, amended).
        numComponents: by_planner { rendered },
        // Shown neither drawn nor in its parent's text; planned as a
        // display setting is (ADR 0071).
        hide: display,
        // How its entries are shown, as the current core's scan operators
        // pass them to the numbers they make (ADR 0071).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        displayBlanks: display,
    }
    list {
        names: [numbers, values],
        item: number,
        values: number of Math, entries: children,
        rendered: true,
        live: numComponents,
    }
    alternate_names {
        // Its count, as a collection's is named (LISTS-2.3).
        numItems: numComponents,
    }
    // Whether a renderer shows the entries separated by commas.
    presentation { asList }
    attributes {
        forceSymbolic: On,
        forceNumeric: On,
    }
    children: List,
    planner: Plan(plan),
}

/// Its entries, each the expression over its prefix when the element is
/// symbolic, else the number ([`Flow::HeldOf`], picked by the type pass,
/// ADR 0043): the numbers are the outputs of one instruction, its
/// tag's scan, over a hidden port per operand ([`operands`]); the
/// expressions are operator expressions over every operand, so the type
/// pass types them alike, each spelled over its prefix ([`spelled`]).
/// With no operand (or, for `<differences>`, one) it has no entries.
fn plan(ctx: &mut PlanCtx<'_, '_>, &scan: &Scan) -> Result<ElemWiring> {
    let ty = ctx.component_type();
    let attrs = Attrs::of(ctx.record());
    let pieces = ctx.list_entries(attrs.children, f64::INFINITY)?;
    // A collection whose count only the run knows, written last: its items
    // are the last live entries of a capped list (ADR 0129, amended).
    let (pieces, counts, trailing) = live_operands(ctx, pieces);
    if !counts.is_empty() && !trailing {
        return Err(Error::Unsupported(format!(
            "a <{}> of a collection whose count a value gives, beside operands after it or another such collection: write one, last",
            ty.tag()
        )));
    }
    let n_pieces = pieces.len();
    let op = VecOp::Scan {
        op: scan,
        n: byte(pieces.len().min(u8::MAX as usize)),
    };
    let n = if pieces.is_empty() { 0 } else { op.n_out() };
    let mut wiring = ElemWiring::with_list(ty, n);
    let mut live_len = Wire::constant(n as f64);
    if n > 0 {
        let kind = Kind::forced(attrs.forceSymbolic, attrs.forceNumeric);
        let exprs = match kind {
            Kind::Numeric => None,
            _ => Some(over_math::operand_exprs(ctx, &pieces)?),
        };
        // A point among them is no number: its entries stay expressions.
        let with_point = (pieces.iter()).any(|p| ctx.entry_kind(p) == Some(ValueKind::Point));
        let maths = exprs.is_some()
            && (pieces.iter()).any(|p| ctx.entry_kind(p) != Some(ValueKind::Number));
        let args = operands(ctx, &mut wiring, pieces, PieceKind::Math, false)?;
        // The numbers, in consecutive hidden ports: the scan's head, then
        // each output after it.
        let scan_head = Source::vector(op, args);
        let head = wiring.hidden(scan_head);
        let numbers = wiring.outputs(head, n);
        let mut entries: Vec<Wire> = (0..n)
            .map(|k| match &exprs {
                None => Wire::own(numbers[k]),
                // The least or greatest of the items so far, compared by
                // value, exact values included, as a `<min>` or `<max>` of
                // them is (LISTS-2.5, #4236).
                Some(exprs)
                    if let Some(op) = extreme(scan)
                        && k > 0
                        && kind == Kind::ByOperands
                        && !with_point =>
                {
                    let id = ctx.operator_expr(exprs, |texts| texts[..=k].join(", "));
                    let post = over_math::reduce_post(op, false, Post::None);
                    let expr = wiring.hidden_wire(kind.expr(Some(id), post));
                    Source::held_of(expr, numbers[k]).into()
                }
                Some(exprs) => {
                    let id = ctx.operator_expr(exprs, |texts| spelled(scan, texts, k));
                    let read = match scan {
                        Scan::Differences => &exprs[k..k + 2],
                        _ => &exprs[..=k],
                    };
                    // Beside operands that are numbers as it runs, one over
                    // written numbers alone reads no cell to find it so: it
                    // is their number.
                    let post = match over_math::numbers_post(ctx, kind, exprs, Post::None) {
                        Post::NumberOverNumbers { .. }
                            if !read.iter().any(|&id| ctx.reads_a_cell(id)) =>
                        {
                            Post::Simplify
                        }
                        post => post,
                    };
                    let expr = wiring.hidden_wire(kind.expr(Some(id), post));
                    Source::held_of(expr, numbers[k]).into()
                }
            })
            .collect();
        if !counts.is_empty() {
            let cap = ctx.live_cap();
            let mut live = live_count(&mut wiring, cap, n_pieces - cap, &counts);
            if scan == Scan::Differences {
                live = one_fewer(&mut wiring, live);
            }
            // Past them nothing, not a sum of maths with a blank in it: a
            // sum of numbers is blank there already.
            let missing = wiring.hidden(Source::constant(crate::program::MISSING));
            entries = (entries.into_iter().enumerate())
                .map(|(k, entry)| {
                    if !maths || k < n_pieces - cap {
                        return entry;
                    }
                    let none = Source::computed_k(OpSpec::Lt, live, (k + 1) as f64);
                    let none = wiring.hidden(none);
                    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, none, 1.0));
                    let entry = wiring.hidden_wire(entry);
                    let vec = OpSpec::Vec(VecOp::Choose { n: 2 });
                    Source::computed(vec, vec![pick, entry, missing]).into()
                })
                .collect();
            wiring.set_live(live);
            live_len = Wire::own(live);
        }
        wiring.set_entries(entries);
    }
    wiring.set_planned(Planned {
        numComponents: live_len,
    });
    Ok(wiring)
}

/// One fewer than `live` operands, none for none.
pub(super) fn one_fewer(wiring: &mut ElemWiring, live: Port) -> Port {
    let one = wiring.hidden(Source::constant(1.0));
    let zero = wiring.hidden(Source::constant(0.0));
    let less = wiring.hidden(Source::computed(OpSpec::Sub, vec![live, one]));
    wiring.hidden(Source::computed(OpSpec::Max, vec![zero, less]))
}

/// The reduction each entry of `scan` is of the items so far, where it is
/// one of them.
fn extreme(scan: Scan) -> Option<Reduction> {
    match scan {
        Scan::Min => Some(Reduction::Min),
        Scan::Max => Some(Reduction::Max),
        _ => None,
    }
}

/// Entry `k` of `scan` over operands spelled `texts`, as the current core
/// builds it: a sum or product of the first `k + 1`, the first alone; a
/// `min` or `max` of them, the first alone; operand `k + 1` less operand
/// `k`.
fn spelled(scan: Scan, texts: &[String], k: usize) -> String {
    let prefix = &texts[..=k.min(texts.len() - 1)];
    match scan {
        Scan::Sum => prefix.join(" + "),
        Scan::Product => prefix.join(" * "),
        Scan::Min | Scan::Max if k == 0 => prefix[0].clone(),
        Scan::Min => format!("min({})", prefix.join(", ")),
        Scan::Max => format!("max({})", prefix.join(", ")),
        Scan::Differences => format!("{} - {}", texts[k + 1], texts[k]),
    }
}

#[cfg(test)]
#[path = "scan.spec.rs"]
mod spec;
