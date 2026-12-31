//! `<periodicSet>`: a periodic set of numbers, `{offset + k period}` over
//! its offsets, as the current core's `PeriodicSet.js`. Its value is the
//! math engine's `discrete_infinite_set` (the current core's
//! `periodic_set`), which compares equal to another set of the same
//! numbers ([`crate::sym::Engine::periodic_set`]).

use super::super::operators::over_math;
use crate::compile::api::*;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::program::{Post, SymKind};

component! {
    /// `<periodicSet offsets="pi/4 3pi/4" period="pi"/>`: the numbers
    /// `pi/4 + k pi` and `3pi/4 + k pi` for every integer `k` from
    /// `minIndex` to `maxIndex` (every integer by default).
    tags: ["periodicSet"],
    flags: [copyable],
    value: Math(expr),
    props {
        expr: by_planner { rendered, expr_of: expr },
        value: by_planner { rendered, expr_of: expr },
        // Its offsets, as a list, and how many.
        offsets: by_planner { expr_of: offsets },
        numOffsets: by_planner,
        period: by_planner { expr_of: period },
        minIndex: by_planner,
        maxIndex: by_planner,
        // 1 when two offsets differ by a multiple of the period.
        redundantOffsets: by_planner { boolean },
        // Its numbers from period `minIndexAsList` to `maxIndexAsList`,
        // between two `…`.
        asList: by_planner { expr_of: asList },
        minIndexAsList: by_planner,
        maxIndexAsList: by_planner,
        // Attributes read back as the current core shows them (ADR 0124).
        format: echo_choice(&["text", "latex"]),
        simplify: echo_choice(crate::components::values::math::SIMPLIFY),
        expand: echo("false"),
        renderMode: echo_choice(&["inline", "display"]),
        createVectors: echo("false"),
        createIntervals: echo("false"),
        splitSymbols: echo("true"),
        parseScientificNotation: echo("false"),
        displayBlanks: echo("true"),
        // What a full simplify of its value assumes, as written, else the
        // blank, as a `<math>`'s (ADR 0102); made only where read.
        assumptions: by_planner { derived, expr_of: assumptions },
        positionFromAnchor: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        ..anchor
    }
    attributes {
        offsets: Entries,
        period: Math,
        minIndex: Scalar,
        maxIndex: Scalar,
        minIndexAsList: Scalar,
        maxIndexAsList: Scalar,
        // How its offsets' and its period's text is read, as a math
        // list's items' (`PlanCtx::list_read_opts`).
        splitSymbols: Bool(true),
        functionSymbols: Text,
        parseScientificNotation: Bool(false),
        // How it is typeset, as a `<math>`'s; it renders nothing.
        renderMode: Choice(&["inline", "display"]),
        // Done to its value, as a `<math>`'s, as the current core's: to
        // the offsets and period in it (`simplify` makes `pi/4 + pi`
        // `5pi/4`); its `offsets`, `period` and `asList` are as written.
        simplify: Text,
        expand: On,
        createVectors: On,
        createIntervals: On,
        // What a full simplify of its value assumes (ADR 0102).
        assumptions: Math,
    }
    children: None,
    planner: Plan(plan),
}

/// The entries of an attribute as math cells: none, one, or the list of
/// several.
fn entries_math(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    pieces: Vec<ListPiece>,
    opts: &crate::sym::ParseOpts,
) -> Result<Option<(Port, usize)>> {
    let entries = ctx.list_entries(pieces, f64::INFINITY)?;
    let ids = over_math::operand_exprs(ctx, &entries)?;
    if !opts.is_default() {
        for &id in &ids {
            ctx.read_as(id, opts.clone());
        }
    }
    let ports: Vec<Port> = ids
        .into_iter()
        .map(|id| wiring.hidden(Source::sym_expr(id, Post::None)))
        .collect();
    Ok(match ports[..] {
        [] => None,
        [one] => Some((one, 1)),
        _ => {
            // A list's inputs are typed two bits each in a 128-bit mask
            // (`kinds_of`), so it reads at most `MAX_VEC_IN`.
            let n_ports = ports.len();
            if n_ports > crate::limits::MAX_VEC_IN {
                return Err(Error::Unsupported(format!(
                    "a periodic set of more than {} offsets",
                    crate::limits::MAX_VEC_IN
                )));
            }
            let list = wiring.hidden(Source::computed(
                OpSpec::Sym(SymKind::ListOf {
                    n: crate::limits::byte(n_ports),
                    kinds: 0,
                }),
                ports,
            ));
            Some((list, n_ports))
        }
    })
}

/// Its value from its offsets and period: blank without either.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let at = Props::PORTS;
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ctx.component_type());
    let opts = ctx.list_read_opts().unwrap_or_default();
    let offsets = entries_math(ctx, &mut wiring, attrs.offsets, &opts)?;
    // One math: `2 pi` is one period, not two entries.
    let period = match attrs.period.as_deref() {
        Some(nodes) if !nodes.is_empty() => {
            let id = ctx.math_read_with(nodes, opts)?;
            Some(wiring.hidden(Source::sym_expr(id, Post::None)))
        }
        _ => None,
    };
    let min = Wire::attr(attr::minIndex, attrs.minIndex.clone())
        .unwrap_or_else(|| Wire::constant(f64::NEG_INFINITY));
    let max = Wire::attr(attr::maxIndex, attrs.maxIndex.clone())
        .unwrap_or_else(|| Wire::constant(f64::INFINITY));
    let min_listed = Wire::attr(attr::minIndexAsList, attrs.minIndexAsList.clone())
        .unwrap_or_else(|| Wire::constant(-1.0));
    let max_listed = Wire::attr(attr::maxIndexAsList, attrs.maxIndexAsList.clone())
        .unwrap_or_else(|| Wire::constant(1.0));
    let (offsets_wire, num_offsets) = match offsets {
        // One entry may be a list (`$o.list`): its entries are the
        // offsets.
        Some((p, 1)) => (
            Wire::own(p),
            Wire::computed(OpSpec::Sym(SymKind::Count), vec![p]),
        ),
        Some((p, n)) => (Wire::own(p), Wire::constant(n as f64)),
        None => (Wire::absent(), Wire::constant(0.0)),
    };
    let period_wire = match period {
        Some(p) => Wire::own(p),
        None => Wire::absent(),
    };
    let (expr, redundant, listed) = match (offsets, period) {
        (Some((o, _)), Some(p)) => {
            let set = wiring.hidden(Source::op(
                OpSpec::Sym(SymKind::PeriodicSet { kinds: 0 }),
                vec![
                    Arg::Own(o),
                    Arg::Own(p),
                    Arg::Own(at.minIndex),
                    Arg::Own(at.maxIndex),
                    Arg::Own(at.minIndexAsList),
                    Arg::Own(at.maxIndexAsList),
                ],
            ));
            let redundant = wiring.hidden(Source::Flow(Flow::VecOut(set, 1)));
            let listed = wiring.hidden(Source::Flow(Flow::VecOut(set, 2)));
            let value = over_math::done_after_assuming(
                ctx,
                &mut wiring,
                Wire::own(set),
                attrs.simplify.as_deref(),
                attrs.expand,
                (attrs.createVectors, attrs.createIntervals),
                attrs.assumptions.as_deref(),
            )?;
            (value, Wire::own(redundant), Wire::own(listed))
        }
        _ => (
            (Wire::absent(), Wire::absent()),
            Wire::constant(0.0),
            Wire::absent(),
        ),
    };
    let (expr, assumptions) = expr;
    let value = over_math::value(&mut wiring, at.expr, Wire::absent());
    wiring.set_planned(Planned {
        expr,
        value,
        offsets: offsets_wire,
        numOffsets: num_offsets,
        period: period_wire,
        minIndex: min,
        maxIndex: max,
        redundantOffsets: redundant,
        asList: listed,
        minIndexAsList: min_listed,
        maxIndexAsList: max_listed,
        assumptions,
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "periodic_set.spec.rs"]
mod spec;
