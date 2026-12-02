//! `<argMin>`, `<argMax>`, `<indexOf>` and `<searchSorted>`, which share
//! their table: a position among their children read as a list (ADR
//! 0041), one value per text piece and per reference, as the current
//! core's index operators (`ListIndexOperators.js`) compute numerically.
//! `<indexOf>` and `<searchSorted>` look for one `target`; a list of
//! targets, which the current core answers with a list, is refused.

use super::{PieceKind, operands};
use crate::compile::api::*;
use crate::components::ComponentDef;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::limits::byte;
use crate::program::{Reduction, VecOp};

component! {
    /// `<argMin>3 1 2</argMin>`: the position (from 1) of its least
    /// operand, the first of equal ones; 0 with none.
    tags: ["argMin"],
    variant: Find::Least,
    flags: [copyable],
    value: Number,
    props {
        value: by_planner { rendered },
        ..anchor
    }
    attributes {
        target: Scalar,
        side: Text,
        allowUnsorted: LiteralFlag,
    }
    children: List,
    planner: Plan(plan),
}

/// `<argMax>`: the position of its greatest operand.
pub(crate) const ARG_MAX: ComponentDef = DEFINITION.variant(&["argMax"], &Find::Greatest);
/// `<indexOf target>`: the position of the first operand equal to its
/// target, 0 when none is.
pub(crate) const INDEX_OF: ComponentDef = DEFINITION.variant(&["indexOf"], &Find::Equal);
/// `<searchSorted target side allowUnsorted>`: the position at which its
/// target would go among its operands, which must be in increasing order
/// unless `allowUnsorted`; 0 when they are not, or there are none.
pub(crate) const SEARCH_SORTED: ComponentDef = DEFINITION.variant(&["searchSorted"], &Find::Place);

/// What a type of this table looks for among its operands.
#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Find {
    /// The least: an `<argMin>`'s.
    Least,
    /// The greatest: an `<argMax>`'s.
    Greatest,
    /// The first equal to its target: an `<indexOf>`'s.
    Equal,
    /// Where its target would go: a `<searchSorted>`'s.
    Place,
}

/// A diagnostic for an `<indexOf>` or `<searchSorted>` with no `target`,
/// which no document can answer: the registry's
/// index-operator-missing-target.
const NO_TARGET: &str = "doenet-w0134";
/// An info for an operator with no values at all to look through: the
/// registry's index-operator-no-values. Only a fact of the source is
/// reported, an operator with no operands written; a list that is empty
/// for a while as it runs is not (ADR 0013).
const NO_VALUES: &str = "doenet-i0049";

/// Its `value`: an instruction over the target, for the two that take
/// one, and a hidden port per operand ([`operands`]).
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let ty = ctx.component_type();
    let find = *ty.variant::<Find>();
    let attrs = Attrs::of(ctx.record());
    let refuse = |attr: &str| {
        Err(Error::Unsupported(format!(
            "<{} {attr}>: only <searchSorted> takes `side` and `allowUnsorted`, and only it and <indexOf> a `target`",
            ty.tag()
        )))
    };
    let takes_target = matches!(find, Find::Equal | Find::Place);
    if !takes_target && attrs.target.is_some() {
        return refuse("target");
    }
    if find != Find::Place {
        if attrs.side.is_some() {
            return refuse("side");
        }
        if attrs.allowUnsorted.is_some() {
            return refuse("allowUnsorted");
        }
    }
    let right = match attrs.side.as_deref().map(|s| s.trim().to_ascii_lowercase()) {
        None => false,
        Some(s) if s == "left" => false,
        Some(s) if s == "right" => true,
        Some(s) => {
            return Err(Error::BadValue {
                attr: "side".into(),
                text: s,
            });
        }
    };
    let unsorted = match attrs.allowUnsorted {
        None => false,
        Some(Some(b)) => b,
        Some(None) => {
            return Err(Error::Unsupported(
                "<searchSorted allowUnsorted> bound to a value".into(),
            ));
        }
    };
    let op = match find {
        Find::Least => Reduction::ArgMin,
        Find::Greatest => Reduction::ArgMax,
        Find::Equal => Reduction::IndexOf,
        Find::Place => Reduction::SearchSorted { right, unsorted },
    };
    let pieces = ctx.list_entries(attrs.children, f64::INFINITY)?;
    // A text holds a string id, which no number comparison orders; the
    // current core compares texts as text.
    if pieces
        .iter()
        .any(|e| ctx.entry_kind(e) == Some(ValueKind::Text))
    {
        return Err(Error::Unsupported(format!(
            "a text among the operands of <{}>: only numbers are compared",
            ty.tag()
        )));
    }
    let mut wiring = ElemWiring::of(ty);
    let value = match (takes_target, attrs.target) {
        // No position, as the current core answers (0), with the warning.
        (true, None) => {
            ctx.warn_with(
                NO_TARGET,
                &format!(
                    "`{}` has no `target` to look for, so it cannot report a position and gives 0.",
                    ty.tag()
                ),
                &[("component", ty.tag().to_string())],
            );
            Wire::constant(0.0)
        }
        // Nothing to look through: no position.
        _ if pieces.is_empty() => {
            ctx.warn_with(
                NO_VALUES,
                &format!(
                    "`{}` has no values to look through, so it gives 0, which is not the index of any item.",
                    ty.tag()
                ),
                &[("component", ty.tag().to_string())],
            );
            Wire::constant(0.0)
        }
        (_, target) => {
            let mut args = Vec::new();
            if let Some(target) = target {
                args.push(wiring.hidden(target));
            }
            args.extend(operands(
                ctx,
                &mut wiring,
                pieces,
                PieceKind::Number,
                false,
            )?);
            Source::vector(
                VecOp::Reduce {
                    op,
                    n: byte(args.len()),
                },
                args,
            )
            .into()
        }
    };
    wiring.set_planned(Planned { value });
    Ok(wiring)
}

#[cfg(test)]
#[path = "index_of.spec.rs"]
mod spec;
