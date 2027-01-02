//! `<clampFunction>` and `<wrapFunctionPeriodic>`: a function whose values
//! are held between, or wrapped into, `lowerValue` and `upperValue`. Each is
//! a math cell, the engine's expression of its function's with the bounds
//! applied (`SymKind::ClampFunction`, `SymKind::WrapFunctionPeriodic`), so it
//! is evaluated, sampled as a curve and differentiated as a `<function>` is.

use crate::compile::api::*;
use crate::compile::ir::{Leaf, expr::tuple_entries};
use crate::components::OrRef;
use crate::components::define::*;
use crate::components::values::curve::{self, FunctionParts, function_curve, referenced_function};
use crate::error::{Error, Result};
use crate::program::{Post, SymKind, VecOp};

component! {
    /// Its children's function with every value brought into the range from
    /// `lowerValue` to `upperValue`, each tag with the engine's operator that
    /// does it.
    tags {
        /// `<clampFunction lowerValue="-3" upperValue="5">$f</clampFunction>`:
        /// its children's function (a `$f`, or math in `x`) with every value
        /// held between `lowerValue` (0 by default) and `upperValue` (1). As a
        /// curve, its `SAMPLES` cells from `samples` on, over the enclosing
        /// graph's x-range, as a `<function>`'s.
        "clampFunction" => SymKind::ClampFunction,
        /// `<wrapFunctionPeriodic lowerValue="-2" upperValue="3">$f</wrapFunctionPeriodic>`:
        /// its children's function with every value wrapped into the range from
        /// `lowerValue` to `upperValue`, `lowerValue + mod(f(x) - lowerValue,
        /// upperValue - lowerValue)`; a clamp's definition under its own tag.
        "wrapFunctionPeriodic" => SymKind::WrapFunctionPeriodic,
    }
    flags: [copyable, symbolic],
    renders: InGraph,
    default_prop: expr,
    props {
        expr: by_planner { expr_of: expr },
        lowerValue: by_planner,
        upperValue: by_planner,
        // Its function's variable and domain (ADR 0049): `x` and the whole
        // line for math in `x`.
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
        // A function's, as the current core's (`Function`): its function
        // child's, else one input, symbolic, and as many outputs as its
        // math has entries (a tuple's or a vector's).
        symbolic: by_planner,
        // How it is evaluated (ADR 0081), as a `<function>`'s: through its
        // function's pieces where that has no formula, and symbolically
        // only where that is.
        symbolicExpr: by_planner,
        evalExpr: by_planner,
        numInputs: by_planner,
        numOutputs: by_planner,
        // Its extrema (ADR 0061), as the current core searches a function
        // operator's: by its values alone, without a derivative, so a
        // stretch held at a bound is no extremum of its own.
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
        // Attributes read back as the current core shows them (ADR 0124).
        applyStyleToLabel: echo("false"),
        // Its label as text (INHERITANCE-1.9), as a `<function>`'s.
        label: display { text },
        // How its numbers show (ADR 0058), as the current core's (#2866).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
    }
    // `$f.formula`: its expression, as the current core names it.
    alternate_names {
        formula: expr,
    }
    // Its style overrides (ADR 0084), over its style's.
    presentation { lineStyle, lineWidth, applyStyleToLabel }
    // A point constrained to it rides its graph, as one constrained to a
    // `<function>` does.
    constrain_target { function: expr }
    attributes {
        lowerValue: Scalar,
        upperValue: Scalar,
        xscale: Scalar,
        // The scale of its outputs, which the current core's reads only
        // where a function is made through points: read back as its
        // `yScale` (#2866).
        yscale: Scalar,
        // The variable of the math in it, and where it is defined, as a
        // `<function>`'s; a variable is refused over a `$f`, which has its
        // own.
        variable: Entries,
        variables: Entries,
        domain: Math,
        // The math in it is of one input and one output: taken where they
        // say so, else refused.
        numInputs: Value,
        numOutputs: Value,
        // Whether it is evaluated symbolically, as a `<function>`'s.
        symbolic: OptFlag,
        // How a formula is shown, which holds no value: read back.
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
    refuses: impossible,
    children: Math,
    planner: Plan(plan),
}

/// The error of one whose bounds, as the DoenetML shows them, hold no value
/// (clampFunction.impossible) or leave no period
/// (wrapFunctionPeriodic.impossible, #5195).
fn impossible(d: &crate::dast::Dast, node: crate::dast::NodeId) -> Option<Error> {
    use crate::components::values::clamp_number::{empty_range, no_period};
    if d.str(node) == "clampFunction" {
        empty_range(d, node, "clampFunction")
    } else {
        no_period(d, node, "wrapFunctionPeriodic")
    }
}

/// The children's expression, the bounds (literal or computed, else 0 and
/// 1), the operator over them, and its samples over the x-range of the
/// graph it sits in, else [-10, 10].
fn plan(ctx: &mut PlanCtx<'_, '_>, &kind: &SymKind) -> Result<ElemWiring> {
    let component_type = ctx.component_type();
    let attrs = Attrs::of(ctx.record());
    if let Some(OrRef::Ref(p)) = attrs.simplify {
        let words = crate::components::derived::FUNCTION_SIMPLIFY;
        super::math::told_word(ctx, "simplify", p, words);
    }
    let nodes = attrs.children.unwrap_or_default();
    let at = Props::PORTS;
    let mut wiring = ElemWiring::of(component_type);
    let mt = ctx.math_text(&nodes)?;
    let (name, written) = if attrs.variables.is_empty() {
        ("variable", attrs.variable.clone())
    } else {
        ("variables", attrs.variables.clone())
    };
    let mut written = curve::variables_of(ctx, name, written)?;
    // Of a function, in its variable and on its domain (ADR 0049).
    let (of, parts, described) = match referenced_function(ctx, &nodes)? {
        Some((f, mut parts)) => {
            let described = function_description(ctx, &nodes)?;
            // The function's math is in its own variable, which one
            // written here would rename: refused, never read in another.
            if !written.is_empty() {
                refuse(ctx, name);
            }
            // A domain written limits it (wrapFunctionPeriodic.domain,
            // #5196), within that function's, past which it has no value.
            let (own, given) = curve::plan_domain(ctx, &mut wiring, attrs.domain.as_deref())?;
            if given {
                parts.domain = common_domain(&mut wiring, parts.domain, own);
            }
            // Nor how many inputs and outputs it has.
            for (name, is_written) in [
                ("numInputs", attrs.numInputs.is_some()),
                ("numOutputs", attrs.numOutputs.is_some()),
            ] {
                if is_written {
                    refuse(ctx, name);
                }
            }
            (wiring.hidden(f), parts, described)
        }
        None => {
            let id = ctx.sym_math(&nodes, &mt)?;
            let one = |n: &Option<Source>| {
                matches!(
                    n,
                    None | Some(Source::Leaf(Leaf::Given(1.0, _) | Leaf::Const(1.0)))
                )
            };
            let outputs = tuple_entries(mt.tokens()).map_or(1, |entries| entries.len());
            for (what, holds) in [
                ("numInputs", one(&attrs.numInputs)),
                (
                    "numOutputs",
                    attrs.numOutputs.is_none() || (outputs == 1 && one(&attrs.numOutputs)),
                ),
            ] {
                if !holds {
                    ctx.error_not_boxing(&Error::Unsupported(format!(
                        "<{} {what}> other than of the math in it, of one input and one output: write that math in a <function {what}> in it",
                        component_type.tag()
                    )));
                }
            }
            // Of one variable alone.
            if written.len() > 1 {
                refuse(ctx, name);
                written.clear();
            }
            let written = written.into_iter().next().flatten();
            let (domain, has_domain) =
                curve::plan_domain(ctx, &mut wiring, attrs.domain.as_deref())?;
            let parts = FunctionParts {
                plain: written.is_none() && !has_domain,
                variable: written.map_or_else(|| ctx.symbol("x").into(), |v| v.wire),
                domain,
            };
            (wiring.hidden(Source::sym_expr(id, Post::None)), parts, None)
        }
    };
    let [mut symbolic, num_inputs, num_outputs] = described.unwrap_or_else(|| {
        [
            Wire::constant(1.0),
            Wire::constant(1.0),
            Wire::computed(OpSpec::Sym(SymKind::Count), vec![of]),
        ]
    });
    let bound = |source: Option<Source>, attr: Attr, default: f64| {
        Wire::attr(attr, source).unwrap_or(Wire::constant(default))
    };
    // An ODE system's solution itself: a function with no formula.
    let (toks, _) = ctx.math_tokens(&nodes)?;
    let solution = curve::is_ode_solution(ctx, &toks);
    let evaluated = curve::evaluated_as(ctx, &nodes)?;
    let numerically = evaluated.as_ref().is_some_and(|e| e.numerically);
    let (eval_port, eval_expr, mut symbolic_expr) = match evaluated {
        Some(e) => {
            let eval = wiring.hidden(e.eval);
            let made = Wire::computed(
                OpSpec::Sym(kind),
                vec![eval, at.lowerValue, at.upperValue, at.variable],
            );
            (at.evalExpr, made, e.symbolic_expr)
        }
        None if solution => {
            let made = Wire::computed(
                OpSpec::Sym(kind),
                vec![of, at.lowerValue, at.upperValue, at.variable],
            );
            (at.evalExpr, made, Wire::absent())
        }
        None => (at.expr, Wire::own(at.expr), Wire::own(at.expr)),
    };
    // Its own `symbolic`, over that of what is in it (ATTRIBUTES-2.5).
    match &attrs.symbolic {
        Some(Source::Leaf(Leaf::Given(v, _))) => {
            symbolic = Wire::constant(*v);
            if *v == 0.0 {
                symbolic_expr = Wire::absent();
            }
        }
        Some(source) => symbolic = source.clone().into(),
        None => {}
    }
    // The engine's operator over the function and the bounds.
    let domain_ports = [
        at.domainMin,
        at.domainMax,
        at.domainMinClosed,
        at.domainMaxClosed,
    ];
    let [xmin, xmax, samples] = function_curve(
        ctx,
        &mut wiring,
        parts.plain,
        [eval_port, at.variable],
        domain_ports,
        [at.xmin, at.xmax],
    );
    let [d0, d1, d2, d3] = parts.domain;
    let xscale = Wire::attr(attr::xscale, attrs.xscale).unwrap_or_else(|| Wire::constant(1.0));
    let f = curve::one_piece(&mut wiring, eval_port, at.variable, domain_ports);
    let extrema = curve::plan_extrema(
        &mut wiring,
        at.xscale,
        f,
        crate::sym::extrema::Pieces::Numeric,
    );
    let only_shown = wiring.hidden_wire(Wire::missing());
    wiring.set_planned(Planned {
        // None over a function evaluated numerically, which has none.
        expr: if numerically {
            Wire::missing()
        } else {
            Wire::computed(
                OpSpec::Sym(kind),
                vec![of, at.lowerValue, at.upperValue, only_shown],
            )
        },
        lowerValue: bound(attrs.lowerValue, attr::lowerValue, 0.0),
        upperValue: bound(attrs.upperValue, attr::upperValue, 1.0),
        variable: parts.variable,
        domainMin: d0,
        domainMax: d1,
        domainMinClosed: d2,
        domainMaxClosed: d3,
        xmin,
        xmax,
        curve: Wire::constant(1.0),
        samples,
        symbolic,
        symbolicExpr: symbolic_expr,
        evalExpr: eval_expr,
        numInputs: num_inputs,
        numOutputs: num_outputs,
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
    });
    Ok(wiring)
}

/// What domains `f` and `g`, as [`FunctionParts::domain`] has them, share:
/// the greater of their lower endpoints and the lesser of their upper ones,
/// closed where each domain that ends there is.
fn common_domain(wiring: &mut ElemWiring, f: [Wire; 4], g: [Wire; 4]) -> [Wire; 4] {
    let f = f.map(|w| wiring.hidden_wire(w));
    let g = g.map(|w| wiring.hidden_wire(w));
    let mut end = |k: usize, inner: OpSpec| {
        let mut op = |op, inputs| wiring.hidden(Source::computed(op, inputs));
        // 1 where the ends are one, 2 where `f`'s is within `g`'s, else 3.
        let (within, beyond) = match k {
            0 => ([g[0], f[0]], [f[0], g[0]]),
            _ => ([f[1], g[1]], [g[1], f[1]]),
        };
        let within = op(OpSpec::Lt, within.to_vec());
        let beyond = op(OpSpec::Lt, beyond.to_vec());
        let which = op(OpSpec::Add, vec![beyond, beyond]);
        let which = op(OpSpec::Add, vec![which, within]);
        let both = op(OpSpec::Mul, vec![f[k + 2], g[k + 2]]);
        let pick = wiring.hidden(Source::computed_k(OpSpec::Add, which, 1.0));
        let closed = OpSpec::Vec(VecOp::Choose { n: 3 });
        (
            Wire::computed(inner, vec![f[k], g[k]]),
            Wire::computed(closed, vec![pick, both, f[k + 2], g[k + 2]]),
        )
    };
    let (lo, lo_closed) = end(0, OpSpec::Max);
    let (hi, hi_closed) = end(1, OpSpec::Min);
    [lo, hi, lo_closed, hi_closed]
}

/// Attribute `attr` refused, as one not taken, on an element made without
/// it.
fn refuse(ctx: &mut PlanCtx<'_, '_>, attr: &str) {
    ctx.error_not_boxing(&Error::UnsupportedAttribute {
        tag: ctx.component_type().tag().into(),
        attr: attr.into(),
    });
}

/// The referenced function's `symbolic`, `numInputs` and `numOutputs`,
/// where its type has all three: what the current core reads from a
/// function child.
fn function_description(
    ctx: &mut PlanCtx<'_, '_>,
    nodes: &[crate::dast::NodeId],
) -> Result<Option<[Wire; 3]>> {
    let (toks, _) = ctx.math_tokens(nodes)?;
    let [Token::Cell(p)] = toks[..] else {
        return Ok(None);
    };
    let Some(ty) = ctx.reference_type(p)? else {
        return Ok(None);
    };
    let names = ["symbolic", "numInputs", "numOutputs"];
    if names.iter().any(|n| ty.prop_index(n).is_none()) {
        return Ok(None);
    }
    let mut wire = |name: &'static str| -> Result<Wire> {
        Ok(Source::reference(ctx.with_prop(p, name)?).into())
    };
    Ok(Some([wire(names[0])?, wire(names[1])?, wire(names[2])?]))
}

#[cfg(test)]
#[path = "function_operators.spec.rs"]
mod spec;
