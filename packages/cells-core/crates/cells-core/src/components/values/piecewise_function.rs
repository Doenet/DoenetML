//! `<piecewiseFunction>`: a function of one variable made of the
//! `<function>`s among its children, each on its own domain (ADR 0049).

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::OrRef;
use crate::components::define::*;
use crate::components::operators::sort::MAX_LIVE_ITEMS;
use crate::components::values::curve::{self, graph_range, plan_domain};
use crate::error::{Error, Result};
use crate::program::{Post, SymKind, VecOp};

component! {
    /// `<piecewiseFunction><function domain="(0, Infinity)">1</function>
    /// <function>0</function></piecewiseFunction>`: at `x`, the first of
    /// its functions whose domain holds `x` (a piece whose domain has an
    /// endpoint that is no number is left out), missing where none does
    /// or outside its own `domain`. Without one, its domain is the least
    /// interval holding its pieces'. Drawn in a graph as one curve, the
    /// `SAMPLES` cells from `samples` on over the graph's x-range cut to
    /// its domain; its pieces are not drawn on their own. Its formula,
    /// `expr`, is its pieces combined into cases (ADR 0104,
    /// `SymKind::PiecewiseCases`), in its variable (`variables`, else its
    /// first piece's), which math reads and LaTeX writes as a `cases`
    /// environment; its derivative is not taken.
    tags: ["piecewiseFunction"],
    flags: [copyable, value_in_text, evaluated_numerically],
    renders: InGraphAlone,
    roles: [PiecewiseFunction],
    default_prop: expr,
    props {
        expr: by_planner { expr_of: expr },
        // Its formula as drawn, in math notation (`<me>$f</me>`): `expr`,
        // but for a piece with no formula a blank on its line, where the
        // whole `expr` is one (`SymKind::PiecewiseDrawn`, #4828).
        drawn: by_planner { private, rendered },
        // The math cell holding its variable's symbol.
        variable: by_planner,
        domainMin: by_planner,
        domainMax: by_planner,
        domainMinClosed: by_planner,
        domainMaxClosed: by_planner,
        xmin: by_planner { rendered },
        xmax: by_planner { rendered },
        // Always 1: the bridge draws it as a `<function>`'s curve.
        curve: by_planner { rendered },
        samples: by_planner { rendered, sampled: curve },
        // Its extrema (ADR 0061): its pieces', each on what of its domain
        // no earlier piece takes, and the ends between them.
        xscale: by_planner { private },
        minima: by_planner { expr_when: minima },
        maxima: by_planner { expr_when: maxima },
        extrema: computed(OpSpec::Sym(SymKind::MergeExtrema), [minima, maxima]) {
            expr_when: extrema
        },
        numMinima: computed(OpSpec::Sym(SymKind::Count), [minima]),
        numMaxima: computed(OpSpec::Sym(SymKind::Count), [maxima]),
        numExtrema: computed(OpSpec::Sym(SymKind::Count), [extrema]),
        globalMinimum: by_planner { expr_when: globalMinimum },
        globalInfimum: by_planner { expr_when: globalInfimum },
        globalMaximum: by_planner { expr_when: globalMaximum },
        globalSupremum: by_planner { expr_when: globalSupremum },
        // Each global extremum's location and value, a number, a blank
        // where there is none (function.global-extrema, #5269).
        globalMinimumLocation: by_planner { infinite },
        globalMinimumValue: by_planner { infinite },
        globalInfimumLocation: by_planner { infinite },
        globalInfimumValue: by_planner { infinite },
        globalMaximumLocation: by_planner { infinite },
        globalMaximumValue: by_planner { infinite },
        globalSupremumLocation: by_planner { infinite },
        globalSupremumValue: by_planner { infinite },
        // How its formula shows, as a `<function>`'s.
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        displayBlanks: display,
        // How it evaluates, as the current core's: one input, its first
        // piece's outputs (else one), and symbolic unless written false.
        symbolic: by_planner,
        numInputs: by_planner,
        numOutputs: by_planner,
        // Its variable as one math cell, which `variables` lists.
        variablesExpr: by_planner,
        // What a numeric evaluation reads as its one piece: its pieces
        // (`SymKind::PiecewisePieces`), an interpolated one's too, which
        // its formula can't write. Rendered: the PreFigure conversion draws
        // each on its domain.
        evalExpr: by_planner { rendered },
        // Its label as text (INHERITANCE-1.9), as a `<function>`'s.
        label: display { text },
        // Attributes read back as the current core shows them (ADR 0124).
        xScale: echo("1"),
        yScale: echo("1"),
        labelIsName: echo("false"),
        applyStyleToLabel: echo("false"),
        labelPosition: choice(crate::components::POINT_LABEL_POSITIONS) { rendered },
    }
    alternate_names {
        formula: expr,
    }
    // Its style overrides (ADR 0084), over its style's.
    presentation { lineStyle, lineWidth, applyStyleToLabel }
    attributes {
        domain: Math,
        xscale: Scalar,
        // The scale of its outputs, which the current core's reads only
        // where it is made through points (none here): read back as its
        // `yScale` (#2866).
        yscale: Scalar,
        variables: Entries,
        variable: Entries,
        // False unless written, whatever its pieces are.
        symbolic: Bool(false),
        // Read back; a piecewise function is evaluated numerically and
        // shows its pieces as written, so they change no value of it.
        simplify: TextOrRef,
        expand: Bool(false),
        // Whether a point constrained to it goes to the nearest point of its
        // graph, rather than the one over it.
        nearestPointAsCurve: LiteralFlag,
    }
    // Drawn in a graph, a click or a focus changes nothing of it; a button
    // may wait on one (`triggerWhenObjectsClicked`, #3346).
    actions {
        curveClicked: crate::components::geometry::point::nothing [Click],
        curveFocused: crate::components::geometry::point::nothing [Focus],
    }
    planner: Plan(plan),
}

/// Whether `piece` may not be there.
fn comes_and_goes(piece: &HeldFunction) -> bool {
    piece.picked || !piece.cases.is_empty()
}

/// Prop `name` of `piece`, the missing value while a conditional it is in
/// shows another case (#5210); None if its type has none.
fn prop_there(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    piece: &HeldFunction,
    name: &'static str,
) -> Result<Option<Source>> {
    let Some(mut own) = ctx.held_prop(piece, name)? else {
        return Ok(None);
    };
    for &(shown, case) in &piece.cases {
        let shown = wiring.hidden(Source::reference(shown));
        let there = wiring.hidden(Source::computed_k(OpSpec::Eq, shown, case as f64));
        let port = wiring.hidden(own);
        own = super::typed_sequence::choose(wiring, there, &[port]);
    }
    // An end that is no number leaves its piece out of the least interval
    // holding them all; the missing value would leave that missing.
    if comes_and_goes(piece) && name.starts_with("domain") {
        let ports = vec![
            wiring.hidden(own),
            wiring.hidden(Source::constant(NO_VALUE)),
        ];
        own = Source::computed(OpSpec::BlankTo, ports);
    }
    Ok(Some(own))
}

/// Prop `name` of the first of `pieces` that is there: the first, unless
/// it may not be (one in a case, #5210); `otherwise` while none is, as
/// where none is written. `None` of no pieces.
fn first_there(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    pieces: &[HeldFunction],
    name: &'static str,
    otherwise: Source,
) -> Result<Option<Source>> {
    if pieces.is_empty() {
        return Ok(None);
    }
    let (n, mut first) = match pieces.iter().position(|piece| !comes_and_goes(piece)) {
        Some(k) => (k + 1, None),
        None => (pieces.len(), Some(otherwise)),
    };
    for piece in pieces[..n].iter().rev() {
        let Some(own) = prop_there(ctx, wiring, piece, name)? else {
            continue;
        };
        first = Some(match first {
            Some(next) => {
                let ports = vec![wiring.hidden(own), wiring.hidden(next)];
                Source::computed(OpSpec::NanTo, ports)
            }
            None => own,
        });
    }
    Ok(first)
}

/// Its domain, its own or its pieces' hull, and its curve sampled from
/// its pieces' expressions, variables and domains.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    if let Some(OrRef::Ref(p)) = attrs.simplify {
        let words = crate::components::derived::FUNCTION_SIMPLIFY;
        super::math::told_word(ctx, "simplify", p, words);
    }
    let at = Props::PORTS;
    let mut wiring = ElemWiring::of(ctx.component_type());
    let mut pieces = Vec::new();
    let children = ctx.functions_held()?;
    for &count in children.iter().flat_map(|piece| &piece.counts) {
        let count = wiring.hidden(Source::reference(count));
        wiring.caps(count, ctx.live_cap_from(LIVE_PIECES), MAX_LIVE_ITEMS);
    }
    // Its variable: the one `variables` names, else its first piece's,
    // else `x` (ADR 0104).
    let (name, written) = if attrs.variables.is_empty() {
        ("variable", attrs.variable.clone())
    } else {
        ("variables", attrs.variables.clone())
    };
    let written = curve::variables_of(ctx, name, written)?
        .into_iter()
        .next()
        .flatten();
    let one = Source::constant(1.0);
    let num_outputs = first_there(ctx, &mut wiring, &children, "numOutputs", one.clone())?;
    let num_outputs = Wire::from(num_outputs.unwrap_or(one));
    let x = ctx.symbol("x");
    let first_variable = first_there(ctx, &mut wiring, &children, "variable", x)?;
    let variable = match (written, first_variable) {
        (Some(v), _) => Some(v.wire),
        (None, Some(first)) => Some(Wire::from(first)),
        (None, None) => None,
    };
    // Each piece as a numeric evaluation reads it: its formula, or an
    // interpolated function's pieces (`evalExpr`), which an evaluation
    // and the curve take on the piece's domain and the formula can't
    // write (`sym::piecewise::cases`).
    // Whether each piece is a piecewise function, whose pieces its extrema
    // search in its place (`Pieces::Nested`).
    let mut nested = Vec::new();
    // The `xScale` each piece writes, which its own search goes by, unless
    // the whole writes one (#5349).
    let whole = Wire::attr(attr::xscale, attrs.xscale);
    let mut scales: Vec<Option<Source>> = Vec::new();
    // The ends of each piece's domain, where one is a letter: the line of
    // the cases it has holds them as written (#5272).
    let mut letters: Vec<Option<[Port; 4]>> = Vec::new();
    for piece in &children {
        letters.push(ctx.letters_of_domain(piece).map(|(ends, closed)| {
            let [lo, hi] = ends.map(|id| wiring.hidden(Source::sym_expr(id, Post::None)));
            let [lo_in, hi_in] = closed.map(|c| {
                let flag = crate::sym::piecewise::WRITTEN_END + f64::from(u8::from(c));
                wiring.hidden(Source::constant(flag))
            });
            [lo, hi, lo_in, hi_in]
        }));
        nested.push(piece.ty == ComponentType::PiecewiseFunction);
        scales.push(prop_there(ctx, &mut wiring, piece, "xscale")?);
        for name in std::iter::once("evalExpr").chain(crate::components::FUNCTION_PROPS) {
            let port = prop_there(ctx, &mut wiring, piece, name)?
                .ok_or_else(|| Error::Unsupported(format!("a <{}> as a piece", piece.ty.tag())))?;
            pieces.push(wiring.hidden(port));
        }
    }
    // An extend of a function that writes no pieces of its own, as it
    // writes its own `domain` (REFERENCES-1.5, #5209): its referent, one
    // piece on the referent's domain, which its own then cuts.
    let mut referent_variable = None;
    if children.is_empty()
        && let Some((p, _, ty)) = ctx.extended_value()
        && std::iter::once("evalExpr")
            .chain(crate::components::FUNCTION_PROPS)
            .all(|name| ty.prop_index(name).is_some())
    {
        nested.push(ty == ComponentType::PiecewiseFunction);
        let scale = ty.prop_index("xscale").is_some();
        scales.push(match scale {
            true => Some(Source::reference(ctx.with_prop(p, "xscale")?)),
            false => None,
        });
        for name in std::iter::once("evalExpr").chain(crate::components::FUNCTION_PROPS) {
            let r = ctx.with_prop(p, name)?;
            let port = wiring.hidden(Source::reference(r));
            if name == "variable" {
                referent_variable = Some(port);
            }
            pieces.push(port);
        }
    }
    let n = pieces.len() / crate::program::PIECE_CELLS;
    let variable = match (variable, referent_variable) {
        (Some(v), _) => v,
        (None, Some(port)) => Wire::own(port),
        (None, None) => Wire::from(ctx.symbol("x")),
    };
    let mut cases = vec![at.variable];
    cases.extend(pieces.iter().copied());
    let (own, _) = cases[1..].as_chunks_mut::<{ crate::program::PIECE_CELLS }>();
    for (piece, ends) in own.iter_mut().zip(&letters) {
        if let Some(ends) = ends {
            piece[2..].copy_from_slice(ends);
        }
    }
    // A function operator has a value and no formula to write, so the whole
    // has none, as with an interpolated piece.
    let operator = |ty| {
        matches!(
            ty,
            ComponentType::ClampFunction | ComponentType::WrapFunctionPeriodic
        )
    };
    let mut shown = cases.clone();
    for (k, piece) in children.iter().enumerate() {
        if operator(piece.ty) {
            shown[1 + k * crate::program::PIECE_CELLS] = wiring.hidden_wire(Wire::missing());
        }
    }
    let drawn = Wire::computed(OpSpec::Sym(SymKind::PiecewiseDrawn), shown);
    let expr = if children.iter().any(|piece| operator(piece.ty)) {
        Wire::missing()
    } else {
        Wire::computed(OpSpec::Sym(SymKind::PiecewiseCases), cases)
    };
    let of_whole = whole.is_some();
    let xscale = whole.unwrap_or_else(|| Wire::constant(1.0));
    let mut f = vec![
        at.domainMin,
        at.domainMax,
        at.domainMinClosed,
        at.domainMaxClosed,
    ];
    let mut with_scales = vec![at.variable];
    for ((piece, &nested), scale) in pieces
        .as_chunks::<{ crate::program::PIECE_CELLS }>()
        .0
        .iter()
        .zip(&nested)
        .zip(scales)
    {
        f.extend_from_slice(piece);
        with_scales.extend_from_slice(piece);
        // One that is a piecewise function gives each piece's own, in its
        // `evalExpr`, unless the whole writes one.
        let scale = match scale.filter(|_| !of_whole) {
            Some(_) if nested => wiring.hidden(Source::constant(f64::NEG_INFINITY)),
            Some(scale) => wiring.hidden(scale),
            None => at.xscale,
        };
        with_scales.push(scale);
        f.push(match nested && of_whole {
            true => wiring.hidden(Source::computed_k(OpSpec::Mul, scale, -1.0)),
            false => scale,
        });
    }
    let eval_expr = Wire::computed(OpSpec::Sym(SymKind::PiecewisePieces), with_scales);
    let extrema = curve::plan_extrema(
        &mut wiring,
        at.xscale,
        f,
        crate::sym::extrema::Pieces::Nested,
    );
    let (domain, given) = plan_domain(ctx, &mut wiring, attrs.domain.as_deref())?;
    // Its pieces' while a conditional that gives it shows nothing, as where
    // it isn't written (VALUES-1.7).
    let shown = match attrs.domain.as_deref() {
        Some(nodes) if given => match ctx.math_tokens(nodes)?.0[..] {
            [Token::Cell(p)] => ctx.may_show_none(p),
            _ => None,
        },
        _ => None,
    };
    let [d0, d1, d2, d3] = if n == 0 || given && shown.is_none() {
        domain
    } else {
        let hull_inputs = pieces
            .as_chunks::<{ crate::program::PIECE_CELLS }>()
            .0
            .iter()
            .flat_map(|p| p[2..].to_vec())
            .collect();
        let hull = wiring.hidden_vector(VecOp::DomainHull { n: n as u8 }, hull_inputs);
        let mut own = [hull[0], hull[1], hull[2], hull[3]].map(Wire::own);
        if let Some(c) = shown {
            let shown = wiring.hidden(Source::reference(ctx.with_prop(c, "choice")?));
            for (d, given) in own.iter_mut().zip(domain) {
                *d = curve::while_shown(&mut wiring, shown, given, d.clone());
            }
        }
        own
    };
    // With no pieces, the graph's range and no samples (nor a curve).
    let (xmin, xmax, samples) = if n == 0 {
        let [xmin, xmax] = graph_range(ctx);
        (xmin, xmax, Wire::absent())
    } else {
        let [gxmin, gxmax] = graph_range(ctx);
        let gxmin = wiring.hidden_wire(gxmin);
        let gxmax = wiring.hidden_wire(gxmax);
        let range = wiring.hidden_vector(
            VecOp::DomainRange,
            vec![gxmin, gxmax, at.domainMin, at.domainMax],
        );
        let mut inputs = vec![
            at.xmin,
            at.xmax,
            at.domainMin,
            at.domainMax,
            at.domainMinClosed,
            at.domainMaxClosed,
        ];
        inputs.extend(pieces);
        (
            Wire::own(range[0]),
            Wire::own(range[1]),
            Wire::computed(OpSpec::Sym(SymKind::SampleFunction), inputs),
        )
    };
    wiring.set_planned(Planned {
        expr,
        drawn,
        variable,
        domainMin: d0,
        domainMax: d1,
        domainMinClosed: d2,
        domainMaxClosed: d3,
        xmin,
        xmax,
        // With no pieces it has no curve: nothing for a view to draw, and
        // no samples to read past its one absent cell.
        curve: Wire::constant(if n == 0 { 0.0 } else { 1.0 }),
        samples,
        xscale,
        minima: extrema.minima,
        maxima: extrema.maxima,
        globalMinimum: extrema.global_minimum,
        globalInfimum: extrema.global_infimum,
        globalMaximum: extrema.global_maximum,
        globalSupremum: extrema.global_supremum,
        globalMinimumLocation: extrema.global_minimum_location,
        globalMinimumValue: extrema.global_minimum_value,
        globalInfimumLocation: extrema.global_infimum_location,
        globalInfimumValue: extrema.global_infimum_value,
        globalMaximumLocation: extrema.global_maximum_location,
        globalMaximumValue: extrema.global_maximum_value,
        globalSupremumLocation: extrema.global_supremum_location,
        globalSupremumValue: extrema.global_supremum_value,
        symbolic: Wire::constant(if attrs.symbolic { 1.0 } else { 0.0 }),
        numInputs: Wire::constant(1.0),
        numOutputs: num_outputs,
        variablesExpr: Wire::own(at.variable),
        evalExpr: eval_expr,
    });
    Ok(wiring)
}

#[cfg(test)]
#[path = "piecewise_function.spec.rs"]
mod spec;
