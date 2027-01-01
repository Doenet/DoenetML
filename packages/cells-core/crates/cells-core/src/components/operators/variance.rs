//! `<variance>` and `<standardDeviation>`, which share their table: a
//! sample's or a population's spread of their children read as a list
//! (ADR 0041), or, over math, its expression (ADR 0043).

use super::over_math::{self, Kind};
use super::{MAX_REDUCED, PieceKind, operands_up_to, reduce};
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::Result;
use crate::program::{OpSpec, Post, Reduction, VecOp};

component! {
    /// The variance of its operands, or a measure of it, each tag with its own.
    tags {
        /// `<variance population>1 2 $a</variance>`: the variance of its
        /// operands, a sample's unless `population` holds; with none, no value.
        /// Over math it is the expression, the sum of the squares less the
        /// square of the sum over their number, over that number (less one for
        /// a sample's). A request
        /// cannot change it, as in the current core.
        "variance" => Reduction::Variance,
        /// `<standardDeviation>`: the square root of the variance.
        "standardDeviation" => Reduction::StandardDeviation,
    }
    flags: [copyable, joins_references],
    value: Math(expr),
    props {
        expr: by_planner { rendered, expr_of: expr },
        population: by_planner,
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
        population: Flag(false),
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

/// The variance of operands spelled `texts` (each in parentheses), as the
/// current core builds it: a population's when `population`, and its
/// square root for a standard deviation. `texts` are the operands twice
/// over, once for the squares and once for the sum, in the order the text
/// spells them, so the operator expression's leaves are the text's.
fn spelled(op: Reduction, population: bool, texts: &[String]) -> String {
    let (squared, summed) = texts.split_at(texts.len() / 2);
    let n = squared.len();
    let squares: Vec<String> = squared.iter().map(|t| format!("{t}^2")).collect();
    let spread = format!(
        "(({}) - ({})^2 / {n}) / {}",
        squares.join(" + "),
        summed.join(" + "),
        if population { n } else { n - 1 }
    );
    if op == Reduction::StandardDeviation {
        format!("sqrt({spread})")
    } else {
        spread
    }
}

/// Its `value`: over numbers, an instruction over `population` and a
/// hidden port per operand ([`operands_up_to`]); over math, an `Evaluate` of
/// `expr` ([`over_math`]).
fn plan(ctx: &mut PlanCtx<'_, '_>, &reduction: &Reduction) -> Result<ElemWiring> {
    let ty = ctx.component_type();
    let attrs = Attrs::of(ctx.record());
    let at = Props::PORTS;
    let mut wiring = ElemWiring::of(ty);
    let pieces = over_math::number_texts(ctx.list_entries(attrs.children, f64::INFINITY)?);
    // The blank with no items, which a reader may leave it (#4235).
    super::info_if_items_may_be_none(ctx, &pieces);
    // Over math the expression's shape depends on `population`: of one a
    // value gives, a sample's and a population's, the one it is now.
    let whole = match attrs.population.literal() {
        Some(v) => vec![v != 0.0],
        None => vec![false, true],
    };
    let kind = Kind::forced(attrs.forceSymbolic, attrs.forceNumeric);
    let simplify = over_math::simplify_of(ctx, attrs.simplify.as_deref());
    // Of the wires planned for each of `whole`, the one that applies.
    let of_two = |wiring: &mut ElemWiring, mut wires: Vec<Wire>| -> Wire {
        if wires.len() == 1 {
            return wires.remove(0);
        }
        let one = wiring.hidden(Source::constant(1.0));
        let pick = Source::computed(OpSpec::Add, vec![one, at.population]);
        let mut ports = vec![wiring.hidden(pick)];
        ports.extend(wires.into_iter().map(|w| wiring.hidden_wire(w)));
        Source::vector(VecOp::Choose { n: 2 }, ports).into()
    };
    let mut joined = Vec::new();
    for &population in &whole {
        let after = over_math::After {
            kind,
            simplify,
            expand: attrs.expand,
            assumptions: attrs.assumptions.as_deref(),
        };
        let of = over_math::reduced_join(ctx, &mut wiring, &pieces, reduction, population, &after)?;
        joined.extend(of);
    }
    if joined.len() == whole.len() {
        let (mut exprs, mut values, mut assumed) = (Vec::new(), Vec::new(), Wire::absent());
        for [expr, value, assumptions] in joined {
            exprs.push(expr);
            values.push(value);
            assumed = assumptions;
        }
        let expr = of_two(&mut wiring, exprs);
        let value = of_two(&mut wiring, values);
        wiring.set_planned(Planned {
            expr,
            population: Wire::scalar(attrs.population, GivenId::Attr(attr::population, 0)),
            value,
            assumptions: assumed,
        });
        return Ok(wiring);
    }
    // One reference to a capped list (ADR 0129): reduced inside its value
    // of its live entries, as a fold's is, not read as one cell.
    let capped = match pieces[..] {
        [ListEntry::Ref(p)] => ctx.names_capped(p).is_some(),
        _ => false,
    };
    let symbolic = !pieces.is_empty() && kind != Kind::Numeric;
    let mut assumptions = Wire::absent();
    let mut exprs = Vec::new();
    for &population in &whole {
        let held = if symbolic {
            let args = over_math::operand_exprs(ctx, &pieces)?;
            let post = over_math::simplify_post(simplify, attrs.expand);
            Some(
                if capped || over_math::one_value(ctx, &pieces, false).is_some() {
                    // One math value: its entries, reduced inside it (ADR 0063).
                    let id = ctx.operator_expr(&args, |texts| texts[0].clone());
                    (id, over_math::reduce_post(reduction, population, post))
                } else {
                    let twice = [args.as_slice(), args.as_slice()].concat();
                    let id =
                        ctx.operator_expr(&twice, |texts| spelled(reduction, population, texts));
                    if let Some(opts) = over_math::operand_reading(ctx) {
                        ctx.read_as(id, opts);
                    }
                    (id, over_math::numbers_post(ctx, kind, &args, post))
                },
            )
        } else {
            None
        };
        let expr = match held {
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
        let (expr, assumed) = over_math::assuming(
            ctx,
            &mut wiring,
            attrs.assumptions.as_deref(),
            held.filter(|_| simplify == crate::program::Simplify::Full),
            attrs.expand,
            expr,
        )?;
        assumptions = assumed;
        exprs.push(expr);
    }
    let expr = match symbolic {
        true => of_two(&mut wiring, exprs),
        false => exprs.remove(0),
    };
    let none_written = pieces.is_empty();
    // Its value is the reduction inside the live value alone.
    let args = if capped && symbolic {
        None
    } else {
        Some(operands_up_to(
            ctx,
            &mut wiring,
            pieces,
            PieceKind::Math,
            false,
            MAX_REDUCED,
        )?)
    };
    let numeric = if let Some(args) = args {
        if args.is_empty() {
            // No items written (#4235): the blank, with a warning.
            if none_written {
                super::no_items_written(ctx);
            }
            Wire::missing()
        } else {
            reduce(ctx, &mut wiring, reduction, Some(at.population), args)?.into()
        }
    } else {
        Wire::absent()
    };
    let value = over_math::value(&mut wiring, at.expr, numeric);
    wiring.set_planned(Planned {
        expr,
        population: Wire::scalar(attrs.population, GivenId::Attr(attr::population, 0)),
        value,
        assumptions,
    });
    Ok(wiring)
}

#[cfg(test)]
#[path = "variance.spec.rs"]
mod spec;
