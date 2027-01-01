//! `<sum>`, `<product>`, `<mean>`, `<median>`, `<min>`, `<max>`, `<mod>`,
//! `<gcd>`, `<lcm>` and `<count>`, which share their table: a number over
//! their children read as a list (ADR 0041), one operand per text piece and
//! per reference, or, over math, the engine's operator over the operands
//! (ADR 0043).

use super::over_math::{self, Kind};
use super::{MAX_REDUCED, PieceKind, operands_up_to, reduce};
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;
use crate::limits::MAX_VEC_IN;
use crate::program::{OpSpec, Post, Reduction, VecOp};

component! {
    /// A number over its children read as a list (ADR 0041), or over math the
    /// engine's operator over them (ADR 0043), each tag with its own fold.
    tags {
        /// `<sum>1 2 $a</sum>`: the sum of its operands, each a number, math
        /// text or a reference; with none, no value. Over math (an operand that
        /// can be an expression, or `forceSymbolic`) it is the expression
        /// `x + 2 x`, simplified or expanded as `simplify` and `expand` say,
        /// unless `forceNumeric`. A request cannot change it, as in the current
        /// core, except a numeric `<min>` or `<max>` of one operand, which
        /// writes it.
        "sum" => Fold::Reduce(Reduction::Sum, Spelled::Joined(" + ")),
        /// `<product>`: the product of its operands.
        "product" => Fold::Reduce(Reduction::Product, Spelled::Joined(" * ")),
        /// `<mean>`: the mean of its operands.
        "mean" => Fold::Reduce(Reduction::Mean, Spelled::Mean),
        /// `<median>`: the median of its operands, numeric only.
        "median" => Fold::Reduce(Reduction::Median, Spelled::Never),
        /// `<min>`: the least of its operands.
        "min" => Fold::Reduce(Reduction::Min, Spelled::Call("min")),
        /// `<max>`: the greatest of its operands.
        "max" => Fold::Reduce(Reduction::Max, Spelled::Call("max")),
        /// `<mod>`: the first of its two operands mod the second.
        "mod" => Fold::Reduce(Reduction::Mod, Spelled::CallOfTwo("mod")),
        /// `<gcd>`: the greatest common divisor of its integer operands.
        "gcd" => Fold::Reduce(Reduction::Gcd, Spelled::Call("gcd")),
        /// `<lcm>`: the least common multiple of its integer operands.
        "lcm" => Fold::Reduce(Reduction::Lcm, Spelled::Call("lcm")),
        /// `<count>`: how many operands it has, a number.
        "count" => Fold::Count,
    }
    flags: [copyable, joins_references],
    value: Math(expr),
    props {
        expr: by_planner { rendered, expr_of: expr },
        value: by_planner { rendered, expr_of: expr },
        // How its value shows (ADR 0058), as a `<math>`'s (#4233).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        displayBlanks: display,
        // Whether its value is compared in any order, as a `<math>`'s: as
        // written, else a sole reference child's (ADR 0104).
        unordered: display,
        // What a full simplify of its value assumes, as written, else the
        // blank, as a `<math>`'s (ADR 0102); made only where read.
        assumptions: by_planner { derived, expr_of: assumptions },
        ..anchor
    }
    attributes {
        // How its value is typeset, as a `<math>`'s.
        renderMode: Choice(&["inline", "display"]),
        unordered: Flag(false),
        forceSymbolic: On,
        forceNumeric: On,
        // How its text operands are read, as the current core's operand
        // `<math>`s take them from it (`over_math::operand_reading`); its
        // `format` they don't take, so it changes nothing.
        format: Text,
        splitSymbols: Bool(true),
        functionSymbols: Text,
        parseScientificNotation: Bool(false),
        // Done to its value after the operator, as a `<math>`'s: a
        // simplify one of its levels (ADR 0095).
        simplify: Text,
        expand: OnOrRef,
        // What a full simplify of its value assumes (ADR 0102).
        assumptions: Math,
        // Its value's tuples made vectors, its pairs intervals, after the
        // operator, as the current core's (#2866).
        createVectors: On,
        createIntervals: On,
    }
    children: List,
    planner: Plan(plan),
}

/// What a type of this table computes of its operands.
#[derive(Clone, Copy)]
pub(crate) enum Fold {
    /// Over numbers, a reduction of them; over math, as spelled.
    Reduce(Reduction, Spelled),
    /// How many there are: a `<count>`'s, a number.
    Count,
}

/// What a type of this table is over math, as the engine reads it, as
/// the current core builds it.
#[derive(Clone, Copy)]
pub(crate) enum Spelled {
    /// Its operands joined by an operator: `a + b`.
    Joined(&'static str),
    /// Their sum over their number.
    Mean,
    /// A function of them: `min(a, b)`.
    Call(&'static str),
    /// A function of exactly two: a `<mod>` of any other number has no
    /// value either way (the current core's is the blank expression).
    CallOfTwo(&'static str),
    /// Nothing: the current core computes it over numbers only.
    Never,
}

impl crate::components::ComponentType {
    /// Whether this type reduces its operands to one value, missing where
    /// one of them is: a `<sum>` or a `<max>`, not a `<count>`.
    pub(crate) fn reduces(self) -> bool {
        use crate::components::ComponentType as T;
        matches!(
            self,
            T::Sum
                | T::Product
                | T::Mean
                | T::Median
                | T::Min
                | T::Max
                | T::Mod
                | T::Gcd
                | T::Lcm
                | T::Variance
                | T::StandardDeviation
        )
    }
}

impl Spelled {
    /// The expression over operands spelled `texts` (each in
    /// parentheses), if there is one.
    fn of(self, texts: &[String]) -> Option<String> {
        let n = texts.len();
        let call = |f: &str| format!("{f}({})", texts.join(", "));
        Some(match self {
            Spelled::Joined(op) => texts.join(op),
            Spelled::Mean => format!("({}) / {n}", texts.join(" + ")),
            Spelled::Call(f) => call(f),
            Spelled::CallOfTwo(f) if n == 2 => call(f),
            Spelled::CallOfTwo(_) | Spelled::Never => return None,
        })
    }
}

/// Its `value`: over numbers, an instruction over a hidden port per operand
/// ([`operands_up_to`]). With no operand it has no value, as in the current
/// core; a `<count>` counts its pieces; a `<min>` or `<max>` of one operand
/// is that operand, so a request on it writes there, as the current core's
/// does when one operand can change (of several, this core writes none).
/// Over math, `expr` is the engine's operator over the operands
/// ([`over_math`]), and `value` evaluates it.
fn plan(ctx: &mut PlanCtx<'_, '_>, &fold: &Fold) -> Result<ElemWiring> {
    let ty = ctx.component_type();
    let spelled = match fold {
        Fold::Reduce(_, spelled) => spelled,
        Fold::Count => Spelled::Never,
    };
    let attrs = Attrs::of(ctx.record());
    // A list named whole counts the entries it holds: a math among them is
    // one, whatever its value (count.items, #4441).
    let of_list = matches!(fold, Fold::Count)
        && matches!(attrs.children[..], [ListPiece::Reference(p) | ListPiece::Element(p)]
            if ctx.reference_entries(p).is_some() || ctx.points_count(p).is_some());
    let pieces = over_math::number_texts(ctx.list_entries(attrs.children, f64::INFINITY)?);
    // A reduction that is the blank with no items, which a reader may
    // leave it (#4235).
    if let Fold::Reduce(op, _) = fold
        && !matches!(op, Reduction::Sum | Reduction::Product)
    {
        super::info_if_items_may_be_none(ctx, &pieces);
    }
    let at = Props::PORTS;
    let mut wiring = ElemWiring::of(ty);
    let kind = Kind::forced(attrs.forceSymbolic, attrs.forceNumeric);
    let simplify = over_math::simplify_of(ctx, attrs.simplify.as_deref());
    let post = over_math::simplify_post(simplify, attrs.expand);
    let read = over_math::operand_reading(ctx);
    if let Fold::Reduce(op, spelled) = fold
        && let Some([expr, value, assumptions]) = over_math::reduced_join(
            ctx,
            &mut wiring,
            &pieces,
            op,
            false,
            &over_math::After {
                kind: match spelled {
                    Spelled::Never => Kind::Numeric,
                    _ => kind,
                },
                simplify,
                expand: attrs.expand,
                assumptions: attrs.assumptions.as_deref(),
            },
        )?
    {
        wiring.set_planned(Planned {
            expr,
            value,
            assumptions,
        });
        return Ok(wiring);
    }
    // One reference to a math value: its entries are the operands,
    // reduced inside the value (ADR 0063).
    let mut one_value = over_math::one_value(ctx, &pieces, false);
    // One reference to a capped list whose count is read from elsewhere
    // (ADR 0129), not spliced into entries: reduced inside its value of
    // its live entries, as a math value's are.
    let capped = match pieces[..] {
        [ListEntry::Ref(p)] => ctx.names_capped(p).map(|_| p),
        _ => None,
    };
    one_value = capped.or(one_value);
    // A count or a median of one math value, read from the value itself.
    // A median reads it whatever kind it is (a repeat's or a sequence's
    // values, #4176): a number is its own median.
    let known = !matches!(fold, Fold::Reduce(Reduction::Median, _));
    // A capped list is reduced inside its live value, below, whatever the
    // fold: its cells are its entries, not one value (24fba700b made a
    // typed list of one repeat a capped one).
    if capped.is_none()
        && !of_list
        && let Some(p) = over_math::one_value(ctx, &pieces, known)
        && kind != Kind::Numeric
    {
        let value = match fold {
            Fold::Count => {
                let id = ctx
                    .entry_math(&ListEntry::Ref(p))
                    .expect("a reference is math");
                let held = wiring.hidden(Source::sym_expr(id, crate::program::Post::None));
                Some(Wire::computed(
                    OpSpec::Sym(crate::program::SymKind::ListCount),
                    vec![held],
                ))
            }
            Fold::Reduce(op @ Reduction::Median, _) => {
                let held = wiring.hidden(over_math::reduced_value(ctx, p, op, false));
                Some(Wire::computed(
                    OpSpec::Sym(crate::program::SymKind::Evaluate),
                    vec![held],
                ))
            }
            Fold::Reduce(..) => None,
        };
        if let Some(value) = value {
            let (_, assumptions) = over_math::assuming(
                ctx,
                &mut wiring,
                attrs.assumptions.as_deref(),
                None,
                attrs.expand,
                Wire::absent(),
            )?;
            wiring.set_planned(Planned {
                expr: Wire::absent(),
                value,
                assumptions,
            });
            return Ok(wiring);
        }
    }
    // Only the shape of the text matters here: whether there is one.
    let over_math = match one_value {
        // A capped list is reduced inside its live value whatever the
        // fold's spelling: a median's too, which has no text of its own.
        Some(_) if capped.is_some() && matches!(fold, Fold::Reduce(..)) => true,
        Some(_) => !matches!(spelled, Spelled::Never),
        None => spelled.of(&vec![String::new(); pieces.len()]).is_some(),
    };
    let has_expr = !(pieces.is_empty() || kind == Kind::Numeric || !over_math);
    // A point is a tuple among them, as in a list of maths (LISTS-2.5,
    // LISTS-2.8, #4395): `expr` holds it, and it is no number.
    let with_point = has_expr
        && pieces.iter().any(|p| {
            ctx.entry_kind(p) == Some(ValueKind::Point)
                && !matches!(p, ListEntry::Ref(q) if ctx.ref_list_parts(*q))
        });
    let symbolic = if !has_expr {
        None
    } else {
        let args = over_math::operand_exprs(ctx, &pieces)?;
        Some(match (fold, one_value) {
            // The value itself, its entries reduced after (ADR 0063).
            (Fold::Reduce(op, _), Some(_)) => {
                let id = ctx.operator_expr(&args, |texts| texts[0].clone());
                (id, over_math::reduce_post(op, false, post))
            }
            // Compared by value, exact values included, and given the item
            // (min.value, #4236): reduced as the list of its operands. So is
            // a gcd or an lcm, a number where each is one as the document
            // runs (an input's), which the engine finds of a list alone.
            (
                Fold::Reduce(
                    op @ (Reduction::Min | Reduction::Max | Reduction::Gcd | Reduction::Lcm),
                    _,
                ),
                None,
            ) if kind == Kind::ByOperands && !with_point => {
                let id = ctx.operator_expr(&args, |texts| texts.join(", "));
                if let Some(opts) = read {
                    ctx.read_as(id, opts);
                }
                (id, over_math::reduce_post(op, false, post))
            }
            _ => {
                let id =
                    ctx.operator_expr(&args, |texts| spelled.of(texts).expect("a type over math"));
                if let Some(opts) = read {
                    ctx.read_as(id, opts);
                }
                // With a point among them, no number: the engine's greatest of
                // a number and a tuple is the number.
                let post = if with_point {
                    post
                } else {
                    over_math::numbers_post(ctx, kind, &args, post)
                };
                (id, post)
            }
        })
    };
    let expr = match symbolic {
        // Its shapes after, where its value may hold a tuple: not a
        // number over numbers, nor a reduction of one value's entries,
        // where they are refused over a reference that may hold one.
        Some((id, post @ (Post::NumberOverNumbers { .. } | Post::Reduce { .. }))) => {
            if !pieces.iter().all(|p| matches!(p, ListEntry::Text(..))) {
                over_math::refuse_shapes(ctx);
            }
            kind.expr(Some(id), post)
        }
        Some((id, post)) => {
            let expr = kind.expr(Some(id), post);
            over_math::done_after(
                ctx,
                &mut wiring,
                expr,
                None,
                false,
                (attrs.createVectors, attrs.createIntervals),
            )
        }
        None => Wire::absent(),
    };
    let numeric = match fold {
        // No items written (#4235): a sum of none is 0, a product 1, another
        // reduction of none the blank, with a warning; a count is not one
        // of these.
        Fold::Reduce(op, _) if pieces.is_empty() => {
            super::no_items_written(ctx);
            match op {
                Reduction::Sum => Wire::constant(0.0),
                Reduction::Product => Wire::constant(1.0),
                _ => Wire::missing(),
            }
        }
        // A count of none is 0 (LISTS-2.11, count.items).
        Fold::Count if pieces.is_empty() => Wire::constant(0.0),
        _ if pieces.is_empty() => Wire::absent(),
        // A repeat or a collect counts its items (LISTS-1.3), which follow
        // its count; a capped list (ADR 0129) its live length, not one.
        Fold::Count => {
            let mut known = 0.0;
            let mut counts = Vec::new();
            for piece in &pieces {
                // A boolean is no number (VALUES-1.4): a type mix, counted
                // all the same.
                if let ListEntry::Ref(p) = piece
                    && ctx.ref_kind(*p) == Some(ValueKind::Boolean)
                {
                    let message = ctx.boolean_as_number(*p);
                    ctx.type_mix(Some(*p), &message);
                }
                match piece {
                    ListEntry::Ref(p) => match ctx
                        .items_count(*p)
                        .or_else(|| {
                            // A text's items or words (#2988).
                            if let Some((count, _)) = ctx.piece_items(*p, 0) {
                                return Some(count.of);
                            }
                            // Or a point's coordinates, or a list input's
                            // entries.
                            if !ctx.ref_list_parts(*p) && !ctx.names_list_input(*p) {
                                ctx.names_capped(*p)?;
                            }
                            ctx.capped_items(*p, 0).map(|(count, _)| count.of)
                        })
                        // A list of components kept whole (a repeat in a
                        // `<list>`): as many as its `numItems`.
                        .or_else(|| ctx.item_list_count(*p))
                    {
                        Some(q) => {
                            let mut n = wiring.hidden(Source::reference(q));
                            // Of what a conditional shows, none while it
                            // shows no case (CHOICES-1.8).
                            if let Some(c) = ctx.shown_at_times(&[ListPiece::Reference(*p)]) {
                                let choice = wiring.hidden(Source::reference(c));
                                let any =
                                    wiring.hidden(Source::computed_k(OpSpec::Min, choice, 1.0));
                                let pick = wiring.hidden(Source::computed_k(OpSpec::Add, any, 1.0));
                                let none = wiring.hidden(Source::constant(0.0));
                                let args = vec![pick, none, n];
                                n = wiring.hidden(Source::vector(VecOp::Choose { n: 2 }, args));
                            }
                            counts.push(n);
                        }
                        // A list of points, a shape's among them, counts
                        // each point (LISTS-1.3).
                        None => match ctx.static_points(*p) {
                            Some(n) => known += n as f64,
                            None => match ctx.points_count(*p) {
                                Some(q) => counts.push(wiring.hidden(Source::reference(q))),
                                // One list by an index only the run knows
                                // (`$r[$i]`): as many as it has, or the one
                                // blank where the index names none.
                                None => match ctx.indexed_list_count(*p) {
                                    Some(q) => {
                                        let n = wiring.hidden(Source::reference(q));
                                        let one = wiring.hidden(Source::constant(1.0));
                                        let made = wiring
                                            .hidden(Source::computed(OpSpec::IsFinite, vec![n]));
                                        let pick = wiring
                                            .hidden(Source::computed(OpSpec::Add, vec![one, made]));
                                        counts.push(wiring.hidden(Source::vector(
                                            VecOp::Choose { n: 2 },
                                            vec![pick, one, n],
                                        )));
                                    }
                                    // What a conditional shows, none at
                                    // times (CHOICES-1.8).
                                    None => match ctx.count_shown(*p) {
                                        Some(shown) => {
                                            let (choice, each) = shown?;
                                            let choice = Source::reference(choice);
                                            let choice = wiring.hidden(choice);
                                            counts.push(count_of_case(&mut wiring, choice, &each));
                                        }
                                        // A value that is a list of its
                                        // own: each of its items (#4705).
                                        None if ctx.is_a_list_valued_math(*p) => {
                                            let id = ctx
                                                .entry_math(&ListEntry::Ref(*p))
                                                .expect("a reference is math");
                                            let held = wiring.hidden(Source::sym_expr(
                                                id,
                                                crate::program::Post::None,
                                            ));
                                            counts.push(wiring.hidden(Source::computed(
                                                OpSpec::Sym(crate::program::SymKind::ListCount),
                                                vec![held],
                                            )));
                                        }
                                        None => known += 1.0,
                                    },
                                },
                            },
                        },
                    },
                    _ => known += 1.0,
                }
            }
            if counts.is_empty() {
                Wire::constant(known)
            } else {
                if known > 0.0 {
                    counts.push(wiring.hidden(Source::constant(known)));
                }
                reduce(ctx, &mut wiring, Reduction::Sum, None, counts)?.into()
            }
        }
        // Its value is the reduction inside the live value alone.
        Fold::Reduce(..) if capped.is_some() && has_expr => Wire::absent(),
        Fold::Reduce(..) if with_point => Wire::missing(),
        Fold::Reduce(op, _) => {
            let single = pieces.len() == 1 && matches!(op, Reduction::Min | Reduction::Max);
            let max = match op {
                Reduction::Sum
                | Reduction::Product
                | Reduction::Min
                | Reduction::Max
                | Reduction::Mean => MAX_REDUCED,
                _ => MAX_VEC_IN - 1,
            };
            let args = operands_up_to(ctx, &mut wiring, pieces, PieceKind::Math, single, max)?;
            if single {
                Wire::own(args[0])
            } else {
                reduce(ctx, &mut wiring, op, None, args)?.into()
            }
        }
    };
    let (expr, assumptions) = over_math::assuming(
        ctx,
        &mut wiring,
        attrs.assumptions.as_deref(),
        (simplify == crate::program::Simplify::Full)
            .then_some(symbolic)
            .flatten(),
        attrs.expand,
        expr,
    )?;
    let value = if with_point {
        numeric
    } else {
        over_math::value(&mut wiring, at.expr, numeric)
    };
    wiring.set_planned(Planned {
        expr,
        value,
        assumptions,
    });
    Ok(wiring)
}

/// How many a conditional shows, its cases showing `each`: none while its
/// `choice` is 0, that of the case it numbers else.
fn count_of_case(wiring: &mut ElemWiring, choice: Port, each: &[usize]) -> Port {
    if each.iter().all(|&n| n == 1) {
        return wiring.hidden(Source::computed_k(OpSpec::Min, choice, 1.0));
    }
    let mut args = vec![wiring.hidden(Source::computed_k(OpSpec::Add, choice, 1.0))];
    for n in std::iter::once(0).chain(each.iter().copied()) {
        args.push(wiring.hidden(Source::constant(n as f64)));
    }
    let n = crate::limits::byte(args.len() - 1);
    wiring.hidden(Source::vector(VecOp::Choose { n }, args))
}

#[cfg(test)]
#[path = "fold.spec.rs"]
mod spec;
