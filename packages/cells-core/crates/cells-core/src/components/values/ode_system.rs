//! `<odeSystem>` and its `<rightHandSide>`s: a system of first-order
//! ODEs and its numerical solution (ADR 0118).

use crate::compile::api::*;
use crate::components::Role;
use crate::components::define::*;
use crate::components::values::curve::{self, Variable};
use crate::components::values::math;
use crate::error::{Error, Result};
use crate::program::{Post, SymKind};

component! {
    /// `<odeSystem initialConditions="1"><rightHandSide>a x</rightHandSide>
    /// </odeSystem>`: dx/dt = a x, x(0) = 1, as the current core's
    /// `ODESystem.js` holds it. Each `<rightHandSide>` child is one
    /// equation, for the variable `variables` names in its place (else `x`,
    /// `y`, `z`, or `x_1`, ... for more than three), in the independent
    /// variable `independentVariable` (`t`) from
    /// `initialIndependentVariableValue` (0) on, starting at its entry of
    /// `initialConditions` (0 without one). Its `numericalSolutions` are a
    /// math each, a marker the engine evaluates lazily (ADR 0118): the
    /// same Dormand-Prince integrator as the current core's, in chunks of
    /// `chunkSize` (10) at `tolerance` (1e-6) with at most `maxIterations`
    /// (1000) steps each, the solution ending where a chunk stops early.
    /// A `<function extend="$ode.numericalSolution">`, an `<evaluate>` and
    /// `$$(ode.numericalSolution)(2)` read one. Before `t0`, at a time no
    /// number, and everywhere but `t0` when the variables are not
    /// distinct symbols other than the independent variable, the value is
    /// missing. `latex` writes the system (and, unless
    /// `hideInitialCondition`, its initial conditions) as the current
    /// core's does, each value rounded as its display attributes say. The
    /// numbered names of the right-hand sides and initial conditions
    /// (`rhs2`, `initialCondition2`) are not supported: `rhss[2]` and
    /// `initialConditions[2]` are. With `number` (a literal) it is
    /// numbered among the document's equations: its `equationTag` is its
    /// number as text, which tags the first line of its `latex`.
    tags: ["odeSystem"],
    flags: [copyable],
    default_prop: latex,
    props {
        numDimensions: by_planner,
        independentVariable: by_planner,
        initialIndependentVariableValue: by_planner,
        chunkSize: by_planner,
        tolerance: by_planner,
        maxIterations: by_planner,
        hideInitialCondition: by_planner,
        // The first of each sequence, as the current core's singular names.
        numericalSolution: by_planner,
        rhs: by_planner,
        initialCondition: by_planner,
        // The system written out, as display math reads it.
        latex: by_planner { rendered },
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        // Whether it is numbered, as its literal `number` says.
        number: by_planner,
        numbered: by_planner { unnamed },
        equationNumber: aggregate(Count, Equations) { unnamed },
        // Its number as text, numbered; empty otherwise.
        equationTag: by_planner { text },
    }
    list {
        names: [numericalSolutions],
        item: numericalSolution,
        values: math of Math,
        sequences: [rhss, initialConditions, variables],
    }
    alternate_names {
        rightHandSide: rhs,
        rightHandSides: rhss,
    }
    attributes {
        independentVariable: Entries,
        variables: Entries,
        initialConditions: Entries,
        initialIndependentVariableValue: Scalar,
        chunkSize: Scalar,
        tolerance: Scalar,
        maxIterations: Scalar,
        hideInitialCondition: Content,
        number: LiteralFlag,
    }
    planner: Plan(plan),
}

/// The most equations: the operators read each input's kind in two bits
/// of a `u128`.
const MAX_EQUATIONS: usize = (64 - crate::program::ODE_FIXED) / 3;

/// The most equations of a numbered one, whose LaTeX reads its number too.
const MAX_NUMBERED_EQUATIONS: usize = (63 - crate::program::ODE_FIXED) / 3;

/// Its equations from its `<rightHandSide>` children, its variables, its
/// initial conditions, and one `SymKind::OdeSolution` per equation and
/// one `SymKind::OdeLatex` over them all.
fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let at = Props::PORTS;
    let children = ctx.children_playing(Role::RightHandSide);
    let n = children.len();
    // Whether it is numbered decides what each equation after it counts:
    // a literal.
    let numbered = match attrs.number {
        Some(Some(on)) => on,
        Some(None) => {
            return Err(Error::Unsupported(
                "'number' on an <odeSystem> must be a literal true or false: \
                 it decides what the equations after it count"
                    .into(),
            ));
        }
        None => false,
    };
    let max = if numbered {
        MAX_NUMBERED_EQUATIONS
    } else {
        MAX_EQUATIONS
    };
    if n > max {
        return Err(Error::Unsupported(format!(
            "an <odeSystem> of more than {max} equations"
        )));
    }
    // Nothing written in it, and no referent it takes them from: no
    // equation to show or solve (odeSystem.no-equation, DIAGNOSTICS-2.1).
    if n == 0 && !ctx.extends() && ctx.children_source().trim().is_empty() {
        ctx.warn(
            "cells-ode-no-equation",
            "This `<odeSystem>` has no `<rightHandSide>`, so it has no equation to show or solve. Write each equation's right-hand side in a `<rightHandSide>` inside it.",
        );
    }
    let mut wiring = ElemWiring::with_list(ctx.component_type(), n);

    // Its independent variable: the one written, else `t`.
    let written_ind = curve::variables_of(
        ctx,
        "independentVariable",
        attrs.independentVariable.clone(),
    )?;
    // One that is no variable is an error, read as not written
    // (DIAGNOSTICS-2.8, #5537).
    let ind_name = match written_ind.first() {
        Some(Some(v)) => v.name.clone(),
        _ => Some("t".to_string()),
    };
    let ind = match written_ind.into_iter().next() {
        Some(Some(v)) => v.wire,
        _ => Wire::from(ctx.symbol("t")),
    };
    let ind = wiring.hidden_wire(ind);

    let written = curve::variables_of(ctx, "variables", attrs.variables.clone())?;
    let vars: Vec<Variable> = curve::n_variables(ctx, written, n);
    // Warned when the source decides them (DIAG-2): a variable that is
    // the independent variable, two the same.
    let names: Vec<&str> = vars.iter().filter_map(|v| v.name.as_deref()).collect();
    let cause = match ctx.written_attr_nodes("variables").is_some() {
        true => "variables",
        false => "independentVariable",
    };
    if ind_name.as_deref().is_some_and(|ind| names.contains(&ind)) {
        // Where the author wrote the cause (DIAGNOSTICS-2.4, #5538).
        ctx.warn_at_attribute(
            cause,
            "doenet-w0045",
            "Variables of `<odeSystem>` must be different than independent variable",
            &[],
        );
    }
    if (1..names.len()).any(|i| names[..i].contains(&names[i])) {
        ctx.warn_at_attribute(
            "variables",
            "doenet-w0046",
            "Can't define ODE RHS functions with duplicate dependent variable names",
            &[],
        );
    }
    let vars: Vec<Port> = vars
        .into_iter()
        .map(|v| wiring.hidden_wire(v.wire))
        .collect();

    // Each right-hand side as a math cell, a number one too.
    let rhss: Vec<Port> = children
        .iter()
        .map(|&child| {
            let expr = ctx.inner_expr(child, math::Props::PORTS.value);
            wiring.hidden(expr)
        })
        .collect();

    // Its initial conditions, 0 where none is written.
    let mut ics = Vec::new();
    for entry in ctx.list_entries(attrs.initialConditions, n as f64)? {
        if let Some(id) = ctx.entry_math(&entry) {
            ics.push(wiring.hidden(Source::sym_expr(id, Post::None)));
        }
    }
    ics.truncate(n);
    while ics.len() < n {
        ics.push(wiring.hidden_wire(Wire::constant(0.0)));
    }

    let scalar = |source: Option<Source>, default: f64| match source {
        Some(s) => Wire::from(s),
        None => Wire::constant(default),
    };
    // One written as literal text that is no number is an error at the
    // attribute, read as not written (DIAGNOSTICS-2.8, #5571).
    let mut written = |name: &str, source: Option<Source>| match ctx.literal_not_a_number(name) {
        true => None,
        false => source,
    };
    let (chunk, tolerance, max_iterations) = (
        written("chunkSize", attrs.chunkSize),
        written("tolerance", attrs.tolerance),
        written("maxIterations", attrs.maxIterations),
    );
    let fixed = [
        scalar(attrs.initialIndependentVariableValue, 0.0),
        scalar(chunk, 10.0),
        scalar(tolerance, 1e-6),
        scalar(max_iterations, 1000.0),
    ]
    .map(|w| wiring.hidden_wire(w));
    let hide = match attrs.hideInitialCondition {
        // Written bare: on.
        Some(v) if matches!(v.value, ChildValue::Blank) || v.nodes.is_empty() => {
            Wire::constant(1.0)
        }
        v => crate::components::inputs::trigger_when(ctx, v, &mut wiring)?,
    };
    let hide = wiring.hidden_wire(hide);

    let mut inputs = vec![ind];
    inputs.extend(fixed);
    inputs.extend([
        hide,
        at.displayDigits,
        at.displayDecimals,
        at.displaySmallAsZero,
        at.padZeros,
        at.avoidScientificNotation,
    ]);
    inputs.extend(&vars);
    inputs.extend(&rhss);
    inputs.extend(&ics);
    let n8 = n as u8;
    let solutions: Vec<Port> = (0..n)
        .map(|k| {
            wiring.hidden(Source::computed(
                OpSpec::Sym(SymKind::OdeSolution {
                    n: n8,
                    k: k as u8,
                    kinds: 0,
                }),
                inputs.clone(),
            ))
        })
        .collect();
    let (tag, latex) = if numbered {
        let mut tagged = inputs;
        tagged.push(at.equationNumber);
        (
            Source::computed(
                crate::components::containers::equation::TAG,
                vec![at.equationNumber],
            ),
            Source::computed(
                OpSpec::Sym(SymKind::OdeLatex {
                    n: n8,
                    kinds: 0,
                    tagged: true,
                }),
                tagged,
            ),
        )
    } else {
        (
            Source::Leaf(Leaf::GivenText(Some(ctx.intern("")))),
            Source::computed(
                OpSpec::Sym(SymKind::OdeLatex {
                    n: n8,
                    kinds: 0,
                    tagged: false,
                }),
                inputs,
            ),
        )
    };

    let own = |ports: &[Port]| ports.iter().map(|&p| Wire::own(p)).collect::<Vec<_>>();
    let first = |ports: &[Port]| ports.first().map_or_else(Wire::absent, |&p| Wire::own(p));
    wiring.set_entries(own(&solutions));
    wiring.set_sequence("rhss", own(&rhss));
    wiring.set_sequence("initialConditions", own(&ics));
    wiring.set_sequence("variables", own(&vars));
    wiring.set_planned(Planned {
        numDimensions: Wire::constant(n as f64),
        independentVariable: Wire::own(ind),
        initialIndependentVariableValue: Wire::own(fixed[0]),
        chunkSize: Wire::own(fixed[1]),
        tolerance: Wire::own(fixed[2]),
        maxIterations: Wire::own(fixed[3]),
        hideInitialCondition: Wire::own(hide),
        numericalSolution: first(&solutions),
        rhs: first(&rhss),
        initialCondition: first(&ics),
        latex: latex.into(),
        number: Wire::constant(f64::from(numbered)),
        numbered: Wire::constant(f64::from(numbered)),
        equationTag: tag.into(),
    });
    Ok(wiring)
}

#[cfg(test)]
#[path = "ode_system.spec.rs"]
mod spec;
