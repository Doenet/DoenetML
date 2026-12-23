//! `<argMin>`, `<argMax>`, `<indexOf>` and `<searchSorted>`, which share
//! their table: a position among their children read as a list (ADR
//! 0041), one value per text piece and per reference, as the current
//! core's index operators (`ListIndexOperators.js`) compute numerically.
//! `<indexOf>` and `<searchSorted>` look for one `target`; a list of
//! targets, which the current core answers with a list, is refused.
//! Their operands are read as `<sort>` reads its (`type`, else what each
//! looks like): texts compare as text ([`SymKind::TextFind`]), booleans
//! (`type="boolean"`) false before true.

use super::sort::{Mode, Operand, Pieces, operand_ports, operands_of, pieces_of};
use super::{PieceKind, operands};
use crate::compile::api::*;
use crate::compile::ir::{Leaf, Sel};
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::limits::byte;
use crate::program::{Reduction, VecOp};
use crate::program::{SymKind, TextFind};

component! {
    /// A position among its operands, each tag with what it looks for.
    tags {
        /// `<argMin>3 1 2</argMin>`: the position (from 1) of its least
        /// operand, the first of equal ones; 0 with none.
        "argMin" => Find::Least,
        /// `<argMax>`: the position of its greatest operand.
        "argMax" => Find::Greatest,
        /// `<indexOf target>`: the position of the first operand equal to its
        /// target, 0 when none is.
        "indexOf" => Find::Equal,
        /// `<searchSorted target side allowUnsorted>`: the position at which its
        /// target would go among its operands, which must be in increasing order
        /// unless `allowUnsorted`; 0 when they are not, or there are none.
        "searchSorted" => Find::Place,
    }
    flags: [copyable],
    value: Number,
    props {
        value: by_planner { rendered },
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        ..anchor
    }
    attributes {
        target: Scalar,
        side: Text,
        allowUnsorted: LiteralFlag,
        r#type: Text,
    }
    children: List,
    planner: Plan(plan),
}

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
/// A warning for a `<searchSorted>` whose values are not in increasing
/// order, so it gives 0: the registry's index-operator-values-not-sorted.
/// Only a fact of the source is reported, values written as literals out
/// of order; a list that is out of order for a while as it runs is not
/// (ADR 0013).
const NOT_SORTED: &str = "doenet-w0164";

/// Its `value`: an instruction over the target, for the two that take
/// one, and a hidden port per operand ([`operands`]).
fn plan(ctx: &mut PlanCtx<'_, '_>, &find: &Find) -> Result<ElemWiring> {
    let ty = ctx.component_type();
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
    // How bare text is read, and so how the operands compare: as text when
    // any is a text, as booleans when `type` says so, else as numbers.
    let read = pieces_of(ctx, attrs.r#type.as_deref(), &pieces, false);
    let ops = operands_of(ctx, pieces.clone(), read)?;
    let as_text = ops.iter().any(|o| o.kind == ValueKind::Text);
    let as_boolean = !as_text && read == Pieces::Boolean;
    if find == Find::Place && !unsorted {
        // Judged by the comparison the search uses: `2 10` is out of
        // order as text.
        let texts: Option<Vec<&str>> = pieces
            .iter()
            .map(|e| match e {
                ListEntry::Text(_, text) => Some(text.trim()),
                _ => None,
            })
            .collect();
        let out_of_order = texts.is_some_and(|t| {
            if as_text {
                return t.windows(2).any(|w| w[1] < w[0]);
            }
            let v: Option<Vec<f64>> = t
                .iter()
                .map(|x| x.parse::<f64>().ok().filter(|v| !v.is_nan()))
                .collect();
            v.is_some_and(|v| v.windows(2).any(|w| w[1] < w[0]))
        });
        if out_of_order {
            ctx.warn_with(
                NOT_SORTED,
                &format!(
                    "`{}` reports where a target belongs among values that are already in ascending order, and these are not in that order, so it gives 0, which is not the index of any item. Order the values first, such as with `<sort>`, or write `allowUnsorted` to have the position worked out from the values as they are.",
                    ty.tag()
                ),
                &[("component", ty.tag().to_string())],
            );
        }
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
        // Texts, compared as text in the tick (ADR 0053), the target read
        // as one.
        (_, target) if as_text => {
            if ops.len() >= crate::limits::MAX_VEC_IN {
                return Err(Error::Unsupported(format!(
                    "<{}> of more than {} operands",
                    ty.tag(),
                    crate::limits::MAX_VEC_IN - 1
                )));
            }
            let mut args = Vec::new();
            if let Some(target) = target {
                args.push(target_port(ctx, &mut wiring, target, Mode::Text)?);
            }
            args.extend(operand_ports(ctx, &mut wiring, &ops, Mode::Text, false)?);
            let find = match find {
                Find::Least => TextFind::Least,
                Find::Greatest => TextFind::Greatest,
                Find::Equal => TextFind::Equal,
                Find::Place => TextFind::Place { right, unsorted },
            };
            Source::computed(
                OpSpec::Sym(SymKind::TextFind {
                    n: byte(args.len()),
                    kinds: 0,
                    find,
                }),
                args,
            )
            .into()
        }
        (_, target) => {
            let mut args = Vec::new();
            if let Some(target) = target {
                args.push(if as_boolean {
                    target_port(ctx, &mut wiring, target, Mode::Boolean)?
                } else {
                    wiring.hidden(target)
                });
            }
            if as_boolean {
                args.extend(operand_ports(ctx, &mut wiring, &ops, Mode::Boolean, false)?);
            } else {
                args.extend(operands(
                    ctx,
                    &mut wiring,
                    pieces,
                    PieceKind::Number,
                    false,
                )?);
            }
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

/// The port of a `target` read as `mode` reads the operands: one
/// reference as an operand, else its text (a string, or a boolean:
/// `true` 1, anything else 0).
fn target_port(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    target: Source,
    mode: Mode,
) -> Result<Port> {
    if let Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) = target {
        let entry = ListEntry::Ref(p);
        let kind = ctx.entry_kind(&entry).unwrap_or(ValueKind::Number);
        return Ok(operand_ports(ctx, wiring, &[Operand { entry, kind }], mode, false)?[0]);
    }
    let id = GivenId::Attr(attr::target, 0);
    // A boolean literal, which the attribute reads as a number.
    if let (Mode::Boolean, Source::Leaf(Leaf::Given(v) | Leaf::Const(v))) = (mode, &target) {
        let v = if *v != 0.0 && !v.is_nan() { 1.0 } else { 0.0 };
        return Ok(wiring.hidden_wire(Wire::given(id, v)));
    }
    let Some(text) = ctx.source_text(&target) else {
        return Err(Error::Unsupported(format!(
            "the `target` of a <{}> of texts or booleans: a literal or one reference",
            ctx.component_type().tag()
        )));
    };
    Ok(wiring.hidden_wire(match mode {
        Mode::Boolean => {
            let v = text.trim().eq_ignore_ascii_case("true");
            Wire::given(id, if v { 1.0 } else { 0.0 })
        }
        _ => Wire::given_text(id, ctx.intern(text.trim())),
    }))
}

/// An `<indexOf>` whose `target` is a list (#3984): a list of positions,
/// one per target entry, as the current core answers a list of targets.
pub(crate) mod list {
    use super::*;

    component! {
        /// `<indexOf target="$t">` with `$t` a list, as outlining settles
        /// it: `numbers` (`number1`, ...), entry k the position of the
        /// first operand equal to the target's entry k, 0 when none is;
        /// `numComponents` the target's count. Drawn as the number list it
        /// is.
        tags: ["numberList"],
        flags: [copyable, internal],
        roles: [IndexPositions],
        default_prop: numbers,
        props {
            numComponents: list_len { rendered },
            // Shown neither drawn nor in its parent's text; planned as a
            // display setting is (ADR 0071).
            hide: display,
        }
        list {
            names: [numbers, values],
            item: number,
            values: number of Number, max_by: maxNumber, entries: children,
            rendered: true,
        }
        alternate_names {
            numItems: numComponents,
            numValues: numComponents,
        }
        attributes {
            target: Entries,
            r#type: Text,
            maxNumber: Literal(f64::INFINITY),
        }
        children: List,
        planner: Plan(plan),
    }

    /// One position per entry of its target, each over the same operand
    /// ports, compared as one `<indexOf>` compares (texts as text,
    /// booleans as booleans, else numbers).
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let ty = ctx.component_type();
        let attrs = Attrs::of(ctx.record());
        // The target list's entries: a reference to a list, its entries.
        let mut targets = Vec::new();
        for entry in ctx.list_entries(attrs.target, attrs.maxNumber?)? {
            match entry {
                ListEntry::Ref(p) => match ctx.reference_entries(p) {
                    Some(entries) => targets.extend(entries),
                    None => targets.push(ListEntry::Ref(p)),
                },
                other => targets.push(other),
            }
        }
        let pieces = ctx.list_entries(attrs.children, f64::INFINITY)?;
        let read = pieces_of(ctx, attrs.r#type.as_deref(), &pieces, false);
        let ops = operands_of(ctx, pieces.clone(), read)?;
        let as_text = ops.iter().any(|o| o.kind == ValueKind::Text);
        let as_boolean = !as_text && read == Pieces::Boolean;
        let mode = if as_text {
            Mode::Text
        } else if as_boolean {
            Mode::Boolean
        } else {
            Mode::Number
        };
        if ops.len() >= crate::limits::MAX_VEC_IN {
            return Err(Error::Unsupported(format!(
                "<indexOf> of more than {} operands",
                crate::limits::MAX_VEC_IN - 2
            )));
        }
        let n = targets.len();
        let mut wiring = ElemWiring::with_list(ty, n);
        let operand_args = match mode {
            Mode::Number => operands(ctx, &mut wiring, pieces, PieceKind::Number, false)?,
            _ => operand_ports(ctx, &mut wiring, &ops, mode, false)?,
        };
        let mut entries = Vec::with_capacity(n);
        for (k, target) in targets.into_iter().enumerate() {
            // A piece written in the attribute, a given of it.
            let p = match target {
                ListEntry::Ref(p) => p,
                ListEntry::Text(_, text) => {
                    let id = GivenId::Attr(attr::target, k as u32);
                    let wire = match mode {
                        Mode::Text => Wire::given_text(id, ctx.intern(text.trim())),
                        Mode::Boolean => Wire::given(
                            id,
                            f64::from(u8::from(text.trim().eq_ignore_ascii_case("true"))),
                        ),
                        _ => Wire::given(
                            id,
                            text.trim()
                                .parse::<f64>()
                                .unwrap_or(crate::program::MISSING),
                        ),
                    };
                    let target = wiring.hidden_wire(wire);
                    entries.push(position(target, &operand_args, as_text));
                    continue;
                }
                ListEntry::Math(_) => {
                    return Err(Error::Unsupported(
                        "<indexOf> of a target list holding math text".into(),
                    ));
                }
            };
            // An entry of the list named, read as the operands are.
            let kind = ctx
                .entry_kind(&ListEntry::Ref(p))
                .unwrap_or(ValueKind::Number);
            let target = if mode == Mode::Number {
                let number = ctx.entry_number(&mut wiring, p);
                wiring.hidden(number)
            } else {
                operand_ports(
                    ctx,
                    &mut wiring,
                    &[Operand {
                        entry: ListEntry::Ref(p),
                        kind,
                    }],
                    mode,
                    false,
                )?[0]
            };
            entries.push(position(target, &operand_args, as_text));
        }
        wiring.set_entries(entries);
        wiring.set_planned(Planned {});
        Ok(wiring)
    }

    /// The position of the first operand equal to `target`, 0 when none
    /// is: compared as text, or as numbers (booleans read as 0 and 1).
    fn position(target: Port, operands: &[Port], as_text: bool) -> Wire {
        let mut args = vec![target];
        args.extend(operands.iter().copied());
        if as_text {
            Source::computed(
                OpSpec::Sym(SymKind::TextFind {
                    n: byte(args.len()),
                    kinds: 0,
                    find: TextFind::Equal,
                }),
                args,
            )
            .into()
        } else {
            Source::vector(
                VecOp::Reduce {
                    op: Reduction::IndexOf,
                    n: byte(args.len()),
                },
                args,
            )
            .into()
        }
    }
}

#[cfg(test)]
#[path = "index_of.spec.rs"]
mod spec;
