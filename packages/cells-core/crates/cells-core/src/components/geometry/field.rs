//! `<slopeField>` and `<vectorField>` (ADR 0092): a function of `x` and
//! `y` drawn over the graph as marks on a lattice, a slope field's one
//! output a mark's slope and a vector field's two an arrow.
//!
//! The parser's sugar wraps a field's expression in a `<function
//! variables="x y">` (or the field's own `variables`), so a field holds
//! one `<function>` member, planned here as a curve plans its own: its
//! formula in its variables, or the function its one reference names,
//! passed through in that function's own variables.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::components::values::curve::{
    self as function, domain_of, formula_binds, n_variables, plan_domains,
};
use crate::error::{Error, Result, Wanted};
use crate::program::Post;

/// What a field is among the two, which its planner reads: how many
/// outputs its function gives, and how long a mark is by default.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Field {
    /// The outputs its function must give: 1 for a slope, 2 for a vector.
    outputs: usize,
    /// A mark's default length, in pixels.
    mark_length: f64,
    /// The other field, which takes a function with the other number of
    /// outputs, as a warning names it.
    other: &'static str,
}

component! {
    /// A field of marks over a lattice, drawn from its function, each tag
    /// with the outputs it takes.
    tags {
        /// `<slopeField>y - x</slopeField>` or `<slopeField>$f</slopeField>`: a
        /// mark of slope `f(x, y)` at each point of the lattice, `dx` by `dy`
        /// from (`xoffset`, `yoffset`), `markLength` pixels long, at most
        /// `maxMarks`. Its function is `expr` in `variablesExpr` (math cells),
        /// taking `numInputs` and giving `numOutputs`, with the domain props of
        /// a function of one input; `haveFunction` is 1 when it has one with
        /// the outputs it needs. The renderer evaluates it.
        "slopeField" => Field { outputs: 1, mark_length: 20.0, other: "vectorField" },
        /// `<vectorField>(y, -x)</vectorField>`: an arrow of `F(x, y)` at each
        /// point of the lattice, all `markLength` long when `normalize`, else the
        /// longest.
        "vectorField" => Field { outputs: 2, mark_length: 24.0, other: "slopeField" },
    }
    renders: InGraph,
    props {
        haveFunction: by_planner { rendered },
        expr: by_planner { rendered },
        variablesExpr: by_planner { rendered },
        numInputs: by_planner { rendered },
        numOutputs: by_planner { rendered },
        domainMin: by_planner { rendered },
        domainMax: by_planner { rendered },
        domainMinClosed: by_planner { rendered },
        domainMaxClosed: by_planner { rendered },
        // Its function's domain, an interval per input, for one of two
        // inputs, which narrows the lattice as the current core's does
        // (CORE-REQUESTS row 194); none for one input, whose domain is
        // the four props above.
        domain: by_planner { rendered },
        // What its function is, for the renderer's `functionType`: 0 a
        // formula, 1 interpolated (through points, maxima, minima or
        // extrema), 2 piecewise (CORE-REQUESTS row 194). The core's own.
        functionKind: by_planner { private, rendered },
        // What the renderer evaluates one that is no formula by, where the
        // field names it (#5467): a piecewise function's pieces in its
        // variable, an interpolated function's cubics between its knots.
        evalExpr: by_planner { private, rendered },
        variable: by_planner { private, rendered },
        splineKnots: by_planner { private, rendered },
        splineCoefficients: by_planner { private, rendered },
        dx: by_planner { rendered },
        dy: by_planner { rendered },
        xoffset: by_planner { rendered },
        yoffset: by_planner { rendered },
        markLength: by_planner { rendered },
        maxMarks: by_planner { rendered },
        // A vector field's: every arrow drawn the same length.
        normalize: by_planner { rendered },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
    }
    // Its style overrides, over its style's (ADR 0084).
    presentation { lineStyle, lineWidth }
    attributes {
        // Moved onto the `<function>` the parser's sugar wraps the
        // expression in; one left here does nothing, which the parser
        // says (`doenet-w0124`).
        variables: Written,
        dx: Scalar,
        dy: Scalar,
        xoffset: Scalar,
        yoffset: Scalar,
        markLength: Scalar,
        maxMarks: Scalar,
        normalize: OptFlag,
    }
    children: Math { functions: [Function] },
    planner: Plan(plan),
}

/// The diagnostic code of a field given a function with the wrong number
/// of outputs.
const WRONG_OUTPUTS: &str = "doenet-w0122";

/// The values of [`WRONG_OUTPUTS`]' entry for a function of `found` outputs:
/// the other field where that function suits it.
fn wrong_outputs_args(
    field: Field,
    ty: ComponentType,
    found: usize,
) -> [(&'static str, String); 4] {
    let alternative = if found == 3 - field.outputs {
        field.other
    } else {
        "none"
    };
    [
        ("component", ty.tag().to_string()),
        ("expected", field.outputs.to_string()),
        ("found", found.to_string()),
        ("alternative", alternative.to_string()),
    ]
}

/// The props of a field's function: whether it has one, its expression,
/// its variables, its inputs and outputs, its first input's domain, and
/// its domain of every input, its kind (`functionKind`), and what one that
/// is no formula is evaluated by (`evalExpr` and the three after it).
type FieldFunction = ([Wire; 5], [Wire; 4], Wire, Wire, [Wire; 4]);

/// What evaluates a formula: itself.
fn by_formula() -> [Wire; 4] {
    std::array::from_fn(|_| Wire::absent())
}

/// `functionKind`'s codes.
const INTERPOLATED: f64 = 1.0;
const PIECEWISE: f64 = 2.0;

/// Its function, from its `<function>` member; its lattice from its
/// attributes.
fn plan(ctx: &mut PlanCtx<'_, '_>, &field: &Field) -> Result<ElemWiring> {
    let ty = ctx.component_type();
    // A spacing read from what a reader enters, which they can leave 0 or
    // no number: an info at it, at load, 1 meanwhile
    // (DIAGNOSTICS-2.9, #5180).
    for name in ["dx", "dy"] {
        ctx.info_if_reader_decides(
            name,
            crate::diagnostics::Meanwhile::Default("1"),
            &format!("`{name}` is read from what a reader enters: while that is 0 or no number, 1 is used"),
        );
    }
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ty);
    let number = |given: Option<Source>, a: Attr, default: f64| {
        Wire::attr(a, given).unwrap_or_else(|| Wire::constant(default))
    };
    let normalize = match &attrs.normalize {
        Some(_) if field.outputs == 1 => {
            return Err(Error::Unsupported(format!(
                "'normalize' on a <{}>: only a <vectorField> takes it",
                ty.tag()
            )));
        }
        Some(source) => Wire::scalar(source.clone(), GivenId::Attr(attr::normalize, 0)),
        None => Wire::constant(0.0),
    };
    if attrs
        .children
        .as_ref()
        .is_some_and(|nodes| !nodes.is_empty())
    {
        return Err(Error::Unsupported(format!(
            "<{}> whose content is not one <function>",
            ty.tag()
        )));
    }
    let (
        [have, expr, variables, inputs, outputs],
        [d0, d1, d2, d3],
        domain,
        kind,
        [eval_expr, variable, knots, coefficients],
    ) = match attrs.functions.as_slice() {
        [] => {
            ctx.warn_content_needed(
                "function",
                &format!(
                    "`<{}>` has no function, so it draws nothing. Write one in it.",
                    ty.tag()
                ),
            );
            no_function()
        }
        // Of several the last is used (REFERENCES-1.7), with an info at
        // each before it (slopeField.not-its-function, #5466).
        [replaced @ .., member] => {
            for other in replaced {
                ctx.info_at_attribute_of(
                    other.node,
                    None,
                    "cells-replaced-by-a-later-one",
                    "This `<function>` isn't used: a later one written beside it replaces it.",
                    &[("componentType", "function".to_string())],
                );
            }
            plan_function(ctx, &mut wiring, field, ty, member)?
        }
    };
    prefigure_warnings(ctx, attrs.functions.as_slice(), attrs.markLength.is_some());
    // A spacing of 0 or no number, and a length that is no number, read
    // as not written (#5234).
    use crate::components::geometry::{Takes, setting};
    let dx = setting(
        ctx,
        &mut wiring,
        "dx",
        attrs.dx.clone(),
        1.0,
        Takes::NonZero,
    );
    let dy = setting(
        ctx,
        &mut wiring,
        "dy",
        attrs.dy.clone(),
        1.0,
        Takes::NonZero,
    );
    let mark_length = setting(
        ctx,
        &mut wiring,
        "markLength",
        attrs.markLength.clone(),
        field.mark_length,
        Takes::Number,
    );
    wiring.set_planned(Planned {
        haveFunction: have,
        expr,
        variablesExpr: variables,
        numInputs: inputs,
        numOutputs: outputs,
        domainMin: d0,
        domainMax: d1,
        domainMinClosed: d2,
        domainMaxClosed: d3,
        domain,
        functionKind: kind,
        evalExpr: eval_expr,
        variable,
        splineKnots: knots,
        splineCoefficients: coefficients,
        dx,
        dy,
        xoffset: number(attrs.xoffset, attr::xoffset, 0.0),
        yoffset: number(attrs.yoffset, attr::yoffset, 0.0),
        markLength: mark_length,
        maxMarks: number(attrs.maxMarks, attr::maxMarks, 2500.0),
        normalize,
    });
    Ok(wiring)
}

/// No function: nothing to draw.
fn no_function() -> FieldFunction {
    (
        [
            Wire::constant(0.0),
            Wire::absent(),
            Wire::absent(),
            Wire::absent(),
            Wire::absent(),
        ],
        function::whole_line(),
        Wire::absent(),
        Wire::constant(0.0),
        by_formula(),
    )
}

/// The field's function from its `<function>` member: the function the
/// member's one reference names, in that function's own variables and
/// domain, or the member's formula in its variables, with its domain for
/// one input.
fn plan_function(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    field: Field,
    ty: ComponentType,
    member: &Member,
) -> Result<FieldFunction> {
    let f = function::Attrs::of(&member.record);
    let nodes = f.children.clone().unwrap_or_default();
    // A piecewise function written in it (`<slopeField><piecewiseFunction>`,
    // which the parser's sugar wraps): a function of one input and one
    // output, which a field does not evaluate, as a piecewise function it
    // names (`functionKind`).
    if ctx.lone_element(&nodes).as_deref() == Some("piecewiseFunction") {
        if field.outputs != 1 {
            warn_one_output(ctx, field, ty);
            return Ok(no_function());
        }
        return Ok((
            [
                Wire::constant(1.0),
                Wire::absent(),
                Wire::absent(),
                Wire::constant(1.0),
                Wire::constant(1.0),
            ],
            function::whole_line(),
            Wire::absent(),
            Wire::constant(PIECEWISE),
            by_formula(),
        ));
    }
    let (toks, _) = ctx.math_tokens(&nodes)?;
    if let [Token::Cell(p)] = toks[..]
        && let Some(named) = ctx
            .reference_type(p)?
            .filter(|&t| t.is_function() && has_prop(t, "variablesExpr"))
    {
        let mut prop = |name: &'static str| -> Result<Wire> {
            Ok(if has_prop(named, name) {
                Source::reference(ctx.with_prop(p, name)?).into()
            } else {
                Wire::absent()
            })
        };
        let expr = prop("expr")?;
        let variables = prop("variablesExpr")?;
        let inputs = prop("numInputs")?;
        let outputs = prop("numOutputs")?;
        let domain = [
            prop("domainMin")?,
            prop("domainMax")?,
            prop("domainMinClosed")?,
            prop("domainMaxClosed")?,
        ];
        let all = prop("domain")?;
        // It has a function when the one named gives the outputs it needs
        // (a piecewise function, one).
        let have = if has_prop(named, "numOutputs") {
            let at = wiring.hidden_wire(outputs.clone());
            let need = wiring.hidden_wire(Wire::constant(field.outputs as f64));
            Wire::computed(OpSpec::Eq, vec![at, need])
        } else {
            Wire::constant(f64::from(field.outputs == 1))
        };
        let pieces = if named.plays(crate::components::Role::PiecewiseFunction) {
            [prop("evalExpr")?, prop("variable")?]
        } else {
            [Wire::absent(), Wire::absent()]
        };
        let [eval_expr, variable] = pieces;
        let kind = super::region_between_curves::function_kind(ctx, wiring, p)?;
        let mut spline = |name| {
            (ctx.with_private_prop(p, named, name))
                .map_or_else(Wire::absent, |q| Source::reference(q).into())
        };
        let by = [
            eval_expr,
            variable,
            spline("splineKnots"),
            spline("splineCoefficients"),
        ];
        // One whose outputs nothing can change (DIAGNOSTICS-2.2, #5466).
        if let Some(m) = text_outputs(ctx, p)
            && m != field.outputs
        {
            warn_outputs(ctx, field, ty, m);
        }
        // The names the field writes, which the parse moves to the function
        // it makes of the content, name nothing in another's (#5466). The
        // parse gives `x y` where none are written.
        let named: Vec<&str> = (f.variables.iter())
            .filter_map(|piece| match piece {
                ListPiece::Text(text) => Some(text.split_whitespace()),
                _ => None,
            })
            .flatten()
            .collect();
        if !f.variables.is_empty() && named != ["x", "y"] {
            ctx.warn_at_attribute_of(
                member.node,
                Some("variables"),
                "doenet-w0124",
                &format!(
                    "`<{}>`: the `variables` attribute names the variables of an expression written directly inside the component. No such expression is given here, so `variables` is ignored.",
                    ty.tag()
                ),
                &[
                    ("component", ty.tag().to_string()),
                    ("reason", "no-expression".to_string()),
                ],
            );
        }
        return Ok((
            [have, expr, variables, inputs, outputs],
            domain,
            all,
            kind,
            by,
        ));
    }
    // Given by points it passes through, maxima, minima or extrema: an
    // interpolated function of one input and one output, which a field
    // does not evaluate (its renderer draws no mark, as the current
    // core's PreFigure conversion draws none), a slope field's function
    // all the same.
    if f.through.is_some() || f.minima.is_some() || f.maxima.is_some() || f.extrema.is_some() {
        if field.outputs != 1 {
            warn_one_output(ctx, field, ty);
            return Ok(no_function());
        }
        return Ok((
            [
                Wire::constant(1.0),
                Wire::absent(),
                Wire::absent(),
                Wire::constant(1.0),
                Wire::constant(1.0),
            ],
            function::whole_line(),
            Wire::absent(),
            Wire::constant(INTERPOLATED),
            by_formula(),
        ));
    }
    // Its outputs, as a function's: its formula's entries, a `numOutputs`
    // of another count being an error at it, read as not written
    // (function.outputs, #5968). It stands where a reference in the formula
    // may bring others.
    let written = f.numOutputs.clone()?;
    let (own, known) = function::formula_outputs(ctx, &toks);
    let m = if !known && written >= 1.0 {
        written.round() as usize
    } else {
        if !toks.is_empty() && !written.is_nan() && written != own as f64 {
            let text = (ctx.attr_fixed_text_of(member.node, "numOutputs"))
                .map_or_else(|| written.to_string(), |(t, _)| t.trim().to_string());
            let error = Error::BadParameter {
                attr: "numOutputs".into(),
                text,
                wanted: Wanted::Outputs(own),
            };
            ctx.error_at_member(member, &error);
        }
        own
    };
    if toks.is_empty() || m != field.outputs {
        if !toks.is_empty() {
            warn_outputs(ctx, field, ty, m);
        }
        return Ok(no_function());
    }
    let at = (member.node != crate::dast::NodeId::NONE).then_some(member.node);
    let written = function::written_variables_at(ctx, &f, at)?;
    let n = written.len().max(1);
    let vars = n_variables(ctx, written, n);
    let ids: Vec<ExprId> = vars.iter().map(|v| v.id).collect();
    let was = ctx.set_formula_binds(Some(formula_binds(&f)));
    let id = ctx
        .math_text(&nodes)
        .and_then(|mt| ctx.sym_math(&nodes, &mt));
    ctx.set_formula_binds(was);
    let id = id?;
    let variables = if ids.len() == 1 {
        ids[0]
    } else {
        ctx.operator_expr(&ids, |texts| format!("({})", texts.join(", ")))
    };
    // Each input's domain; the first the four props, the rest hidden.
    let (mut domains, _) = plan_domains(ctx, wiring, f.domain.as_deref(), n)?;
    let all = if n > 1 {
        let at = Props::PORTS;
        let mut ports = vec![
            at.domainMin,
            at.domainMax,
            at.domainMinClosed,
            at.domainMaxClosed,
        ];
        for d in &domains[1..] {
            for w in d.clone() {
                ports.push(wiring.hidden_wire(w));
            }
        }
        domain_of(ports)
    } else {
        Wire::absent()
    };
    let domain = domains.swap_remove(0);
    Ok((
        [
            Wire::constant(1.0),
            Source::sym_expr(id, Post::None).into(),
            Source::sym_expr(variables, Post::None).into(),
            Wire::constant(n as f64),
            Wire::constant(m as f64),
        ],
        domain,
        all,
        Wire::constant(0.0),
        by_formula(),
    ))
}

/// How many outputs the `<function>` reference `p` names has, where its
/// formula is text alone, which nothing can change: the entries of the tuple
/// it writes, else one. None for any other.
fn text_outputs(ctx: &PlanCtx<'_, '_>, p: RefId) -> Option<usize> {
    let own = ctx.ref_written_alone(p)
        && ctx.ref_written_tag(p) == Some("function")
        && ctx.ref_attr_written(p, "numOutputs") == Some(None);
    let (text, _) = own.then(|| ctx.ref_written_content(p))??;
    (!text.trim().is_empty()).then(|| crate::compile::tuple_dims(&text).unwrap_or(1))
}

/// The warning a function of `m` outputs gets, which the field can't use.
fn warn_outputs(ctx: &mut PlanCtx<'_, '_>, field: Field, ty: ComponentType, m: usize) {
    let needs = if field.outputs == 1 {
        "one output"
    } else {
        "two outputs"
    };
    let has = if m == 1 {
        "1 output".to_string()
    } else {
        format!("{m} outputs")
    };
    ctx.warn_with(
        WRONG_OUTPUTS,
        &format!(
            "`<{}>` needs a function with {needs}, but the one given has {has}. \
             `<{}>` is the component for that function.",
            ty.tag(),
            field.other
        ),
        &wrong_outputs_args(field, ty, m),
    );
}

/// A vector field given a function of one output (an interpolated or a
/// piecewise one): the warning a formula of one output gets.
fn warn_one_output(ctx: &mut PlanCtx<'_, '_>, field: Field, ty: ComponentType) {
    warn_outputs(ctx, field, ty, 1);
}

/// Whether `ty` has a prop `name`.
fn has_prop(ty: ComponentType, name: &str) -> bool {
    ty.prop_defs().iter().any(|d| d.name == name)
}

#[cfg(all(test, feature = "testing"))]
#[path = "field.spec.rs"]
mod spec;

/// What PreFigure would warn of in a field it draws, in a graph written
/// `renderer="prefigure"` (CORE-REQUESTS row 187), decided from what is
/// written: a function given by points or in pieces, which it can't
/// evaluate (`doenet-w0171`), and else a slope field's literal
/// `markLength` but the default, which it sizes itself (`doenet-w0173`),
/// a warning at it; and a vector field's `normalize` where a pixel is
/// another length across than up, an info, as nothing in the document is
/// wrong (`doenet-w0174`, graph.prefigure-fields).
fn prefigure_warnings(ctx: &mut PlanCtx<'_, '_>, functions: &[Member], mark_length: bool) {
    let drawn = ctx
        .enclosing_attr(|t| t.tag() == "graph", "renderer")
        .flatten()
        .is_some_and(|r| r.trim().eq_ignore_ascii_case("prefigure"));
    if !drawn
        || ctx
            .written_attr_text("hide")
            .is_some_and(|h| matches!(h.trim().to_ascii_lowercase().as_str(), "" | "true"))
    {
        return;
    }
    let ty = ctx.component_type();
    let subject = match ctx.written_attr_text("name") {
        Some(n) => format!("<{}> ({})", ty.tag(), n.trim()),
        None => format!("<{}>", ty.tag()),
    };
    let kind = functions.last().and_then(|member| {
        let f = function::Attrs::of(&member.record);
        if f.through.is_some() || f.minima.is_some() || f.maxima.is_some() || f.extrema.is_some() {
            return Some("interpolated");
        }
        let nodes = f.children.clone().unwrap_or_default();
        let (toks, _) = ctx.math_tokens(&nodes).ok()?;
        match toks[..] {
            [Token::Cell(p)] => ctx
                .reference_type(p)
                .ok()
                .flatten()
                .filter(|t| t.plays(crate::components::Role::PiecewiseFunction))
                .map(|_| "piecewise"),
            _ => None,
        }
    });
    if let Some(kind) = kind {
        ctx.warn_with(
            "doenet-w0171",
            &format!(
                "{subject}: PreFigure can draw a field only from a function given by a formula, not one of type '{kind}'; descendant skipped."
            ),
            &[("subject", subject.clone()), ("definitionType", kind.to_string())],
        );
    } else if ty.tag() == "slopeField"
        && mark_length
        && ctx
            .written_attr_text("markLength")
            .and_then(|t| t.trim().parse::<f64>().ok())
            .is_some_and(|v| v != 20.0)
    {
        ctx.warn_at_attribute(
            "markLength",
            "doenet-w0173",
            &format!(
                "{subject}: PreFigure sizes each slope mark from the lattice spacing, so `markLength` is ignored."
            ),
            &[("subject", subject)],
        );
    } else if ty.tag() == "vectorField"
        && ctx
            .written_attr_text("normalize")
            .is_some_and(|t| matches!(t.trim().to_ascii_lowercase().as_str(), "" | "true"))
        && unequal_scales(ctx)
    {
        ctx.info_at_attribute(
            Some("normalize"),
            "doenet-w0174",
            &format!(
                "{subject}: the graph's axes are scaled unequally, so PreFigure draws `normalize`d arrows at lengths that vary with their direction."
            ),
            &[("subject", subject)],
        );
    }
}

/// Whether what is written of the graph around makes its two axes' scales
/// differ. One given by a reference is the run's, so says nothing (ADR
/// 0013).
fn unequal_scales(ctx: &PlanCtx<'_, '_>) -> bool {
    let written = |name: &str| ctx.enclosing_attr(|t| t.tag() == "graph", name);
    let number = |name: &str, otherwise: f64| match written(name) {
        None => Some(otherwise),
        Some(text) => text?.trim().parse::<f64>().ok().filter(|v| v.is_finite()),
    };
    let same = match written("identicalAxisScales") {
        None => false,
        Some(text) => text.is_none_or(|t| !t.trim().eq_ignore_ascii_case("false")),
    };
    let ratio = (|| {
        let across = number("xMax", 10.0)? - number("xMin", -10.0)?;
        let up = number("yMax", 10.0)? - number("yMin", -10.0)?;
        Some((up / across).abs() * number("aspectRatio", 1.0).filter(|&r| r > 0.0)?)
    })();
    !same && ratio.is_some_and(|r| r.is_finite() && (r - 1.0).abs() > 1e-6)
}
