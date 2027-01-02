//! `<regionBetweenCurves>`: the region between the graphs of two functions
//! over an interval, as the current core's `RegionBetweenCurves.js`, and
//! what it shares with `<regionBetweenCurveXAxis>`: its interval, its
//! functions as props a renderer and a point constrained to it read
//! ([`REGION_FUNCTION_PROPS`]), and how such a point is held in it
//! ([`ride_region`]).
//!
//! A point constrained to a region is held in it by its own wiring, as a
//! point riding a function's graph is (ADR 0080 decision 5): what holds
//! it evaluates the functions where the point is, which no constraint
//! program can. Its coordinate along the interval is clamped into it,
//! the other between the functions' values there; a point with a
//! coordinate that is no number is left where it is. A drag writes what
//! was asked, held in the region when read.

use crate::compile::api::*;
use crate::components::define::*;
use crate::components::structure::select_random_numbers::{spliced_number, spliced_numbers};
use crate::components::{ComponentType, ConstrainTarget, FUNCTION_PROPS};
use crate::error::{Error, Result};
use crate::program::{SymKind, VecOp};

component! {
    /// `<regionBetweenCurves boundaryValues="a b" flipFunctions>$f1
    /// $f2</regionBetweenCurves>`: the points between the graphs of its two
    /// functions over `[a, b]` (`[0, 1]` by default), drawn `x = f(y)`
    /// with `flipFunctions`.
    tags: ["regionBetweenCurves"],
    // A reference to it, in another graph, is a region there (#4960).
    flags: [copyable],
    renders: InGraph,
    props {
        boundaryValue1: by_planner { rendered },
        boundaryValue2: by_planner { rendered },
        flipFunctions: by_planner { boolean, rendered },
        // Whether both are functions of one input with one output.
        haveFunctions: by_planner { boolean, rendered },
        function1: by_planner { rendered },
        variable1: by_planner { rendered },
        domainMin1: by_planner { rendered },
        domainMax1: by_planner { rendered },
        domainMinClosed1: by_planner { rendered },
        domainMaxClosed1: by_planner { rendered },
        function2: by_planner { rendered },
        variable2: by_planner { rendered },
        domainMin2: by_planner { rendered },
        domainMax2: by_planner { rendered },
        domainMinClosed2: by_planner { rendered },
        domainMaxClosed2: by_planner { rendered },
        // What each function is, for the renderer (`function_kind`).
        functionKind1: by_planner { private, rendered },
        functionKind2: by_planner { private, rendered },
        // Always 1: its functions' samples are there.
        curve: by_planner { rendered },
        // Each function's `SAMPLES` values over its interval, evenly
        // spaced from its lower end to its upper: what a renderer shades
        // between.
        samples1: by_planner { rendered, sampled: curve },
        samples2: by_planner { rendered, sampled: curve },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        // Attributes read back as the current core shows them (ADR 0124).
        labelIsName: echo("false"),
        applyStyleToLabel: echo("false"),
        maskLabel: echo("false"),
    }
    combined_props {
        boundaryValues: [boundaryValue1, boundaryValue2],
    }
    // Its style overrides (ADR 0084), over its style's.
    presentation { fillOpacity, fillPatternOpacity, fillStyle, applyStyleToLabel, maskLabel }
    constrain_target { by_element: constrain_target }
    attributes {
        boundaryValues: Scalars,
        flipFunctions: Bool(false),
    }
    children: Math,
    planner: Plan(plan),
}

/// The names of the props of a region's function `k` (1 or 2), as
/// [`FUNCTION_PROPS`] has them after its expression.
pub(crate) const REGION_FUNCTION_PROPS: [[&str; 6]; 2] = [
    [
        "function1",
        "variable1",
        "domainMin1",
        "domainMax1",
        "domainMinClosed1",
        "domainMaxClosed1",
    ],
    [
        "function2",
        "variable2",
        "domainMin2",
        "domainMax2",
        "domainMinClosed2",
        "domainMaxClosed2",
    ],
];

/// What a point constrained to a region of record `record` is held in:
/// the region, flipped as its literal `flipFunctions` says.
pub(crate) fn constrain_target(
    _ctx: &mut PlanCtx<'_, '_>,
    _p: RefId,
    record: &Record,
) -> Result<ConstrainTarget> {
    Ok(ConstrainTarget::Region {
        x_axis: false,
        flipped: Attrs::of(record).flipFunctions,
    })
}

/// Its interval and its two functions, the references its children name.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ComponentType::RegionBetweenCurves);
    let [b1, b2] = boundary_values(ctx, &mut wiring, attrs.boundaryValues, attr::boundaryValues)?;
    let nodes = attrs.children.clone().unwrap_or_default();
    let (toks, _) = ctx.math_tokens(&nodes)?;
    let refs: Vec<RefId> = toks
        .iter()
        .filter_map(|t| match t {
            Token::Cell(p) => Some(*p),
            _ => None,
        })
        .collect();
    if refs.len() != toks.len() {
        return Err(Error::Unsupported(
            "<regionBetweenCurves> whose children are not functions".into(),
        ));
    }
    // Between its first two functions, as the current core's; with fewer
    // it has none, and nothing is drawn: content it needs, a warning at it
    // (DIAGNOSTICS-2.1, #5235).
    let &[p1, p2, ..] = &refs[..] else {
        ctx.warn_with(
            "cells-region-needs-two-functions",
            &format!(
                "a `<regionBetweenCurves>` is between two functions, and this one has {}: nothing is drawn",
                refs.len()
            ),
            &[("count", refs.len().to_string())],
        );
        wiring.set_planned(Planned {
            boundaryValue1: b1,
            boundaryValue2: b2,
            flipFunctions: Wire::constant(f64::from(attrs.flipFunctions)),
            haveFunctions: Wire::constant(0.0),
            function1: Wire::absent(),
            variable1: Wire::absent(),
            domainMin1: Wire::absent(),
            domainMax1: Wire::absent(),
            domainMinClosed1: Wire::absent(),
            domainMaxClosed1: Wire::absent(),
            function2: Wire::absent(),
            variable2: Wire::absent(),
            domainMin2: Wire::absent(),
            domainMax2: Wire::absent(),
            domainMinClosed2: Wire::absent(),
            domainMaxClosed2: Wire::absent(),
            functionKind1: Wire::constant(0.0),
            functionKind2: Wire::constant(0.0),
            // No samples to read.
            curve: Wire::constant(0.0),
            samples1: Wire::absent(),
            samples2: Wire::absent(),
        });
        return Ok(wiring);
    };
    let (f1, have1) = function_props(ctx, &mut wiring, p1)?;
    let (f2, have2) = function_props(ctx, &mut wiring, p2)?;
    let kind1 = function_kind(ctx, &mut wiring, p1)?;
    let kind2 = function_kind(ctx, &mut wiring, p2)?;
    let have1 = wiring.hidden_wire(have1);
    let have2 = wiring.hidden_wire(have2);
    let [g1, v1, lo1, hi1, loc1, hic1] = f1;
    let [g2, v2, lo2, hi2, loc2, hic2] = f2;
    let at = Props::PORTS;
    let interval = [at.boundaryValue1, at.boundaryValue2];
    let samples1 = sample_function(
        &mut wiring,
        interval,
        at.function1,
        at.variable1,
        [
            at.domainMin1,
            at.domainMax1,
            at.domainMinClosed1,
            at.domainMaxClosed1,
        ],
    );
    let samples2 = sample_function(
        &mut wiring,
        interval,
        at.function2,
        at.variable2,
        [
            at.domainMin2,
            at.domainMax2,
            at.domainMinClosed2,
            at.domainMaxClosed2,
        ],
    );
    wiring.set_planned(Planned {
        boundaryValue1: b1,
        boundaryValue2: b2,
        flipFunctions: Wire::constant(f64::from(attrs.flipFunctions)),
        haveFunctions: Wire::computed(OpSpec::Mul, vec![have1, have2]),
        function1: g1,
        variable1: v1,
        domainMin1: lo1,
        domainMax1: hi1,
        domainMinClosed1: loc1,
        domainMaxClosed1: hic1,
        function2: g2,
        variable2: v2,
        domainMin2: lo2,
        domainMax2: hi2,
        domainMinClosed2: loc2,
        domainMaxClosed2: hic2,
        functionKind1: kind1,
        functionKind2: kind2,
        curve: Wire::constant(1.0),
        samples1,
        samples2,
    });
    Ok(wiring)
}

/// A region's function sampled over its interval `[b1, b2]` (either way
/// round): `SAMPLES` values evenly spaced from the lesser end to the
/// greater, missing outside the function's domain, as a function's curve
/// is sampled (ADR 0049). The function is the region's own props: its
/// expression as an evaluation reads it, its variable and its domain.
pub(crate) fn sample_function(
    wiring: &mut ElemWiring,
    [b1, b2]: [Port; 2],
    expr: Port,
    variable: Port,
    domain: [Port; 4],
) -> Wire {
    let lo = wiring.hidden(Source::computed(OpSpec::Min, vec![b1, b2]));
    let hi = wiring.hidden(Source::computed(OpSpec::Max, vec![b1, b2]));
    let mut inputs = vec![lo, hi];
    inputs.extend(crate::components::values::curve::one_piece(
        wiring, expr, variable, domain,
    ));
    Wire::computed(OpSpec::Sym(SymKind::SampleFunction), inputs)
}

/// A region's interval from its `boundaryValues`, `[0, 1]` when not given.
pub(crate) fn boundary_values(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    given: Vec<Source>,
    at: Attr,
) -> Result<[Wire; 2]> {
    // A boundary a reader may leave no number holds no point meanwhile
    // (DIAGNOSTICS-2.9, #5180).
    ctx.info_if_reader_decides(
        "boundaryValues",
        crate::diagnostics::Meanwhile::Blank,
        "`boundaryValues` is read from what a reader enters: while a boundary is no number, the region holds no point",
    );
    // Written empty, it is read as not written, a warning at it
    // (regionBetweenCurves.diagnostics, DIAGNOSTICS-2.8, #5247).
    if ctx
        .written_attr_text("boundaryValues")
        .is_some_and(|t| t.trim().is_empty())
    {
        ctx.warn_at_attribute(
            "boundaryValues",
            "cells-boundary-values-empty",
            "`boundaryValues` is written empty, so the region is from 0 to 1, as if it weren't written.",
            &[],
        );
    }
    // A list whole is its entries.
    // While a conditional it names shows none, it is as not written
    // (VALUES-1.7).
    let at_times = matches!(given[..], [Source::Flow(Flow::Alias(Arg::Ref(p, _)))]
        if ctx.shows_nothing_at_times(p));
    let given = spliced_numbers(ctx, given)?;
    let mut boundary = |k: u32, s: Source| {
        let wire = spliced_number(wiring, at, k, s);
        if !at_times {
            return wire;
        }
        let shown = wiring.hidden_wire(wire);
        Source::computed_k(OpSpec::NanTo, shown, f64::from(k)).into()
    };
    match <[Source; 2]>::try_from(given) {
        Ok([a, b]) => Ok([boundary(0, a), boundary(1, b)]),
        Err(v) if v.is_empty() => Ok([Wire::constant(0.0), Wire::constant(1.0)]),
        // Another count can't be used: an error at it, and the region is
        // from 0 to 1, as if it weren't written (DIAGNOSTICS-2.8, #5234).
        Err(_) => {
            let text = ctx.written_attr_text("boundaryValues").unwrap_or_default();
            ctx.error_at_attribute(
                "boundaryValues",
                "cells-bad-attribute-value",
                &format!(
                    "`boundaryValues` is `{}`, and it takes two numbers, so the region is from 0 to 1, as if it weren't written.",
                    text.trim()
                ),
                &[
                    ("attribute", "boundaryValues".to_string()),
                    ("value", text.trim().to_string()),
                    ("wanted", "other".to_string()),
                ],
            );
            Ok([Wire::constant(0.0), Wire::constant(1.0)])
        }
    }
}

/// The props of the function reference `p` names, as a region holds them
/// ([`REGION_FUNCTION_PROPS`]): what an evaluation of it reads, then
/// [`FUNCTION_PROPS`]; and whether it is a function of one input with one
/// output, as the current core asks of a region's.
pub(crate) fn function_props(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    p: RefId,
) -> Result<([Wire; 6], Wire)> {
    let ty = ctx.reference_type(p)?;
    let has = |name: &str| ty.is_some_and(|t| t.prop_index(name).is_some());
    if !FUNCTION_PROPS.iter().all(|name| has(name)) {
        return Err(Error::Unsupported(format!(
            "a region bounded by a <{}>: only a function's graph",
            ty.map_or("reference", |t| t.tag())
        )));
    }
    // What an evaluation reads: an interpolated function's pieces, or its
    // formula (ADR 0095), as a point riding a function's graph reads it.
    let evaluated = if has("evalExpr") {
        "evalExpr"
    } else if has("expr") {
        "expr"
    } else {
        "functionExpr"
    };
    let mut prop = |name: &'static str| -> Result<Wire> {
        Ok(Source::reference(ctx.with_prop(p, name)?).into())
    };
    let props = [
        prop(evaluated)?,
        prop(FUNCTION_PROPS[0])?,
        prop(FUNCTION_PROPS[1])?,
        prop(FUNCTION_PROPS[2])?,
        prop(FUNCTION_PROPS[3])?,
        prop(FUNCTION_PROPS[4])?,
    ];
    let mut one = |name: &'static str| -> Result<Option<Port>> {
        if !has(name) {
            return Ok(None);
        }
        let at = wiring.hidden(Source::reference(ctx.with_prop(p, name)?));
        let one = wiring.hidden_wire(Wire::constant(1.0));
        Ok(Some(
            wiring.hidden(Source::computed(OpSpec::Eq, vec![at, one])),
        ))
    };
    let have = match (one("numInputs")?, one("numOutputs")?) {
        (Some(a), Some(b)) => Wire::computed(OpSpec::Mul, vec![a, b]),
        (Some(a), None) | (None, Some(a)) => Wire::own(a),
        (None, None) => Wire::constant(1.0),
    };
    Ok((props, have))
}

/// What the function `p` names is, as a field's and a region's
/// `functionKind` codes it for the renderer: 2 a piecewise function's, 1
/// an interpolated function's (one that holds pieces), else 0, a
/// formula's (CORE-REQUESTS row 194).
pub(crate) fn function_kind(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    p: RefId,
) -> Result<Wire> {
    let Some(ty) = ctx.reference_type(p)? else {
        return Ok(Wire::constant(0.0));
    };
    Ok(if ty.plays(crate::components::Role::PiecewiseFunction) {
        Wire::constant(2.0)
    } else if ty.prop_index("pieces").is_some() {
        let pieces = wiring.hidden(Source::reference(ctx.with_prop(p, "pieces")?));
        let blank = wiring.hidden(Source::computed(
            OpSpec::Sym(crate::program::SymKind::IsBlank { matrix: false }),
            vec![pieces],
        ));
        let zero = wiring.hidden_wire(Wire::constant(0.0));
        Wire::computed(OpSpec::Eq, vec![blank, zero])
    } else {
        Wire::constant(0.0)
    })
}

/// A point held in the region `p` names (`ConstrainTarget::Region`): its
/// coordinate along the interval clamped into it, the other between the
/// functions' values there (between the function's and 0 over the
/// x-axis), the two swapped when `flipped`; left where it is when either
/// is no number, as the current core's `nearestPoint` leaves it. A drag
/// writes the raw coordinates what was asked (`Attract` with no
/// threshold), held when read. Returns the point's `x`, `y` and
/// `constraintUsed`.
pub(crate) fn ride_region(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    [raw_x, raw_y]: [Port; 2],
    p: RefId,
    x_axis: bool,
    flipped: bool,
) -> Result<[Wire; 3]> {
    let mut reference = |wiring: &mut ElemWiring, name: &'static str| -> Result<Port> {
        Ok(wiring.hidden(Source::reference(ctx.with_prop(p, name)?)))
    };
    let b1 = reference(wiring, "boundaryValue1")?;
    let b2 = reference(wiring, "boundaryValue2")?;
    let mut functions = Vec::new();
    for names in &REGION_FUNCTION_PROPS[..if x_axis { 1 } else { 2 }] {
        let mut f = Vec::new();
        for &name in names {
            f.push(reference(wiring, name)?);
        }
        functions.push(f);
    }
    let (along_raw, across_raw) = if flipped {
        (raw_y, raw_x)
    } else {
        (raw_x, raw_y)
    };
    let min = |wiring: &mut ElemWiring, a: Port, b: Port| {
        wiring.hidden(Source::computed(OpSpec::Min, vec![a, b]))
    };
    let max = |wiring: &mut ElemWiring, a: Port, b: Port| {
        wiring.hidden(Source::computed(OpSpec::Max, vec![a, b]))
    };
    let lo = min(wiring, b1, b2);
    let hi = max(wiring, b1, b2);
    let along = wiring.hidden(Source::vector(VecOp::Clamp, vec![along_raw, lo, hi]));
    let mut values = Vec::new();
    for f in functions {
        let domain = [f[2], f[3], f[4], f[5]];
        let mut eval = vec![along];
        eval.extend(crate::components::values::curve::one_piece(
            wiring, f[0], f[1], domain,
        ));
        values.push(wiring.hidden(Source::computed(OpSpec::Sym(SymKind::EvalFunction), eval)));
    }
    if x_axis {
        values.push(wiring.hidden_wire(Wire::constant(0.0)));
    }
    let vlo = min(wiring, values[0], values[1]);
    let vhi = max(wiring, values[0], values[1]);
    let across = wiring.hidden(Source::vector(VecOp::Clamp, vec![across_raw, vlo, vhi]));
    let (qx, qy) = if flipped {
        (across, along)
    } else {
        (along, across)
    };
    // The held point when both are numbers, else the point as asked; a
    // request written to the raw point as asked.
    let always = wiring.hidden_wire(Wire::constant(f64::INFINITY));
    let out = wiring.hidden_vector(VecOp::HeldIn, vec![raw_x, raw_y, qx, qy, always]);
    let finite_x = wiring.hidden(Source::computed(OpSpec::IsFinite, vec![qx]));
    let finite_y = wiring.hidden(Source::computed(OpSpec::IsFinite, vec![qy]));
    let used = Wire::computed(OpSpec::Mul, vec![finite_x, finite_y]);
    // A coordinate that is no number leaves the point as written, `a` and
    // all, which `HeldIn` passes on (regionBetweenCurveXAxis.constraint,
    // ADR 0139, #5247).
    Ok([Wire::own(out[0]), Wire::own(out[1]), used])
}

#[cfg(all(test, feature = "testing"))]
#[path = "region_between_curves.spec.rs"]
mod spec;
