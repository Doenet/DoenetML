//! `<function>` and `<derivative>`, which share their table: their
//! definitions and their planner.

use crate::compile::api::*;
use crate::components::ConstrainTarget;
use crate::components::OrRef;
use crate::components::define::*;
use crate::components::prop::graph;
use crate::error::{Error, Result, Wanted};
use crate::limits::{MAX_FUNCTION_INPUTS, MAX_FUNCTION_OUTPUTS};
use crate::program::{Post, SymKind, VecOp};
use crate::sym::extrema::Pieces;
use crate::sym::interpolate::{self, Kind};

component! {
    /// A function of its variable on its domain, and a derivative, d/dx of
    /// one, sampled as one.
    tags {
        /// `<function>`: a math cell `expr` in its variable (`x`, or the one
        /// `variables` names), its domain (ADR 0049) and, as a curve, the
        /// `SAMPLES` cells from `samples` on, filled by a `Sample`
        /// instruction over the enclosing graph's x-range cut to the
        /// domain. Drawn in a graph, as its curve through the samples when
        /// `curve` is 1; in text, as its formula (`value_in_text`).
        "function" => Differentiated::No,
        /// `<derivative>$f</derivative>`: d/dx of a function or math,
        /// sampled like a function. Of a function, it is in the function's
        /// variable and has its domain. No function a `<functionIterates>`
        /// iterates (no role).
        "derivative" => Differentiated::Yes => .roles(&[]),
    }
    flags: [copyable, symbolic, value_in_text],
    renders: InGraph,
    roles: [Function],
    // inputs-ode group
    // `<function extend="$ode.numericalSolution"/>`: the math it extends
    // is its one child, its formula (ADR 0118).
    extend_value: Children,
    default_prop: expr,
    // Its variables, one entry each, as the current core's `variables`
    // (#5184).
    sequence: [variables],
    props {
        // Rendered: a renderer writes it in math notation (`<me>$f</me>`).
        expr: children { expr_of: expr, rendered },
        // The math cell holding its variable's symbol: `x` unless
        // `variables` names another.
        variable: by_planner,
        // Its domain (ADR 0049), read as the current core parses an
        // interval: the endpoints, -∞ and ∞ without one, and whether each
        // end is closed (1) or open (0).
        domainMin: by_planner,
        domainMax: by_planner,
        domainMinClosed: by_planner,
        domainMaxClosed: by_planner,
        // Its domain as the current core's `domain`: an interval, or one
        // per variable (`$f.domain[1]`), from the four props above or a
        // function of several variables' domains.
        domain: by_planner,
        xmin: by_planner { rendered },
        xmax: by_planner { rendered },
        // 1 when the function has a curve, 0 when it has none (it takes
        // several variables or returns a tuple): a fact about the source,
        // so the bridge need not ask how `samples` is computed.
        curve: by_planner { rendered },
        // `samples` is the first of `SAMPLES` consecutive cells, outputs
        // with it when `curve` is 1 (`sampled`).
        samples: by_planner { rendered, sampled: curve },
        // 1 for one of one variable returning a pair, drawn as the
        // parametric curve of its two entries (#5257): their x-coordinates
        // from `samplesX` on, and their y-coordinates from `samples` on.
        // The view's alone, as the current core has none.
        parametric: by_planner { rendered, private },
        samplesX: by_planner { rendered, private, sampled: parametric },
        // Its extrema (ADR 0061), as the current core searches them: the
        // grid's width is 200 `xscale` where the domain is unbounded.
        // Read by its search, no property (a reference to it is unknown, as
        // on the current core, whose property is `xScale`).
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
        // An interpolated function's (ADR 0061): the height an extremum
        // stands out by, and its pieces as one value, for a reader.
        yscale: by_planner { private },
        pieces: by_planner,
        // An interpolated function's spline for a renderer that draws its
        // cubics (PreFigure, CORE-REQUESTS row 191): its knots, every one,
        // and each segment's coefficients in `x - x_i`.
        splineKnots: by_planner { rendered, private },
        splineCoefficients: by_planner { rendered, private },
        // A derivative's variables of differentiation, in order, as one
        // math cell (a tuple of several): its `derivVariables`, else its
        // first variable; none for a function.
        derivVariablesExpr: by_planner { private },
        // How it evaluates (ADR 0081): 1 when it is `symbolic` (true
        // unless written false), and its expression when an `<evaluate>`
        // of it is, else no value, the port whose type an evaluation's
        // kind follows: an interpolated function's, whatever its
        // `symbolic`, since it has no formula.
        symbolic: by_planner,
        symbolicExpr: by_planner,
        // What a symbolic evaluation does to the substituted expression
        // (`program::substitute_post`: bit 0 simplify, bit 1 expand).
        substitutePost: by_planner,
        // What a numeric evaluation reads as its one piece: its formula,
        // or an interpolated function's pieces.
        evalExpr: by_planner,
        // How many inputs it takes and outputs it gives.
        numInputs: by_planner,
        numOutputs: by_planner,
        // Its variables as one math cell: its variable, or a tuple of
        // them for a function of several.
        variablesExpr: by_planner,
        // Its formula when it takes several inputs or gives several
        // outputs, else no value: whose type a forced numeric evaluation
        // follows, math for such a function's.
        multiExpr: by_planner,
        // The domains of a function of several variables as one math
        // cell, four numbers per variable; else no value (its domain is
        // the four props above).
        domainsExpr: by_planner,
        // How an evaluation of it shows its value, as the current core's
        // `<evaluate>` takes them from its function (ADR 0095).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        displayBlanks: display,
        // Where its label sits (ADR 0089).
        labelPosition: choice(crate::components::POINT_LABEL_POSITIONS) { rendered },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
    }
    // `$f.formula`: its expression, as the current core names it.
    alternate_names {
        formula: expr,
    }
    // A point constrained to a function rides its graph: `x` is what was
    // asked, held in the domain, and `y` is f(x). (The current core moves
    // to the nearest point of the curve instead.)
    // Its style overrides (ADR 0084), over its style's; whether its label
    // takes its style, as a `<piecewiseFunction>`'s.
    presentation { lineStyle, lineWidth, applyStyleToLabel }
    constrain_target { function: expr }
    // One returning a pair is drawn as a parametric curve, and ridden so.
    refine_target: function_target,
    attributes {
        variables: Entries,
        variable: Entries,
        symbolic: OptFlag,
        simplify: TextOrRef,
        expand: Flag(false),
        numInputs: Literal(NO_VALUE),
        numOutputs: Literal(NO_VALUE),
        domain: Math,
        xscale: Scalar,
        yscale: Scalar,
        through: Math,
        minima: Math,
        maxima: Math,
        extrema: Math,
        throughSlopes: Scalars,
        // A derivative's: what it differentiates by (a `<function>`
        // reads neither, so it refuses them).
        derivVariables: Entries,
        derivVariable: Entries,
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
    children: Math,
    planner: Plan(plan),
}

/// What a function's planner is handed by its tag: whether it is a
/// derivative of what it is given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Differentiated {
    /// A `<function>`: its formula, through points, or a reference's.
    No,
    /// A `<derivative>`: d/dx of what it is given.
    Yes,
}

/// A function's variable as its planner reads it (ADR 0081): a math
/// cell holding its symbol, and its name when it was written as text.
#[derive(Clone)]
pub(crate) struct Variable {
    /// The math cell.
    pub(crate) wire: Wire,
    /// The name written, or a default's.
    pub(crate) name: Option<String>,
    /// Its expression, a symbol or a reference's leaf.
    pub(crate) id: ExprId,
}

impl Variable {
    /// The symbol `name`.
    fn symbol(ctx: &mut PlanCtx<'_, '_>, name: &str) -> Self {
        let Source::Flow(Flow::SymExpr(id, _)) = ctx.symbol(name) else {
            unreachable!("a symbol is a math cell")
        };
        Variable {
            wire: Source::sym_expr(id, Post::None).into(),
            name: Some(name.to_string()),
            id,
        }
    }
}

/// The most inputs a function whose `numInputs` a value gives may take
/// (#5383): its variables are made for each count up to it, and past it,
/// as for a count that is no whole number, it takes none.
pub(crate) const LIVE_INPUTS_MOST: usize = 8;

/// The count a function's `numInputs` reads from a value (`numInputs="$n"`),
/// which may change (#5383): None where it is written as a number, or not.
fn live_count(ctx: &mut PlanCtx<'_, '_>) -> Result<Option<Source>> {
    if ctx.attr_ref_written("numInputs").is_none() {
        return Ok(None);
    }
    let Some(nodes) = ctx.written_attr_nodes("numInputs") else {
        return Ok(None);
    };
    Ok(Some(ctx.scalar_of(&nodes)?))
}

/// A function's `numInputs` and `variablesExpr` where a value gives its
/// count (#5383): the count rounded where it is a whole number from 1 to
/// [`LIVE_INPUTS_MOST`], else missing; its variables the `written` ones and
/// then the usual names, as many as that.
fn live_inputs(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    n: Port,
    written: Vec<Option<Variable>>,
) -> (Wire, Wire) {
    let k = wiring.hidden(Source::computed(OpSpec::Round, vec![n]));
    let mut counts = vec![k];
    let mut tuples = vec![k];
    for j in 1..=LIVE_INPUTS_MOST {
        counts.push(wiring.hidden(Source::constant(j as f64)));
        let vars = n_variables(ctx, written.clone(), j);
        let w = variables_expr(ctx, &vars, Props::PORTS.variable);
        tuples.push(wiring.hidden_wire(w));
    }
    let choose = OpSpec::Vec(crate::program::VecOp::Choose {
        n: LIVE_INPUTS_MOST as u8,
    });
    (
        Wire::from(Source::computed(choose, counts)),
        Wire::from(Source::computed(choose, tuples)),
    )
}

/// How many intervals `domain` writes, as a function whose count a value
/// gives reads them ([`live_domains`]); one where it writes none.
fn intervals_written(
    ctx: &mut PlanCtx<'_, '_>,
    domain: Option<&[crate::dast::NodeId]>,
) -> Result<usize> {
    let intervals = match domain {
        Some(nodes) => ctx.intervals(nodes)?,
        None => None,
    };
    let count = intervals.map_or(1, |v| v.len());
    Ok(match count {
        1..=LIVE_INPUTS_MOST => count,
        _ => 1,
    })
}

/// The `domain` of a function whose `count` a value gives (its
/// `numInputs`): an interval for each input it takes, those of `ports`,
/// four a variable, and the whole line for any past them.
fn live_domain(wiring: &mut ElemWiring, count: Port, ports: &[Port]) -> Wire {
    let whole = whole_line().map(|w| wiring.hidden_wire(w));
    let mut args = vec![count];
    for j in 1..=LIVE_INPUTS_MOST {
        // One interval is a function of one variable's alone.
        let own = if ports.len() == 4 && j > 1 {
            &[]
        } else {
            ports
        };
        let of = (own.chunks(4).chain(std::iter::repeat(&whole[..])))
            .take(j)
            .flatten()
            .copied()
            .collect();
        args.push(wiring.hidden_wire(domain_of(of)));
    }
    let choose = OpSpec::Vec(crate::program::VecOp::Choose {
        n: LIVE_INPUTS_MOST as u8,
    });
    Wire::from(Source::computed(choose, args))
}

/// How many variables the math `list` holds: a list's or a tuple's entries,
/// one for any other (#5835).
fn variables_held(wiring: &mut ElemWiring, list: Wire) -> Wire {
    let list = wiring.hidden_wire(list);
    Wire::computed(OpSpec::Sym(SymKind::ListCount), vec![list])
}

/// The domains of a function of `n` variables planned at load whose count
/// a value gives (#5383), its `domain` written as intervals: those while
/// the count `k` is how many there are, else the whole space (it is
/// defined everywhere), with an info at load at it where a reader decides
/// the count (DIAGNOSTICS-2.9). None for a domain written otherwise.
fn live_domains(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    nodes: &[crate::dast::NodeId],
    n: usize,
    k: Port,
) -> Result<Option<Vec<[Wire; 4]>>> {
    let Some(intervals) = ctx.intervals(nodes)? else {
        return Ok(None);
    };
    let m = intervals.len();
    if m == 0 || m > LIVE_INPUTS_MOST {
        return Ok(None);
    }
    if ctx.attr_reads_an_input("numInputs") {
        use crate::diagnostics::{Meanwhile, meanwhile_args};
        let line = "(-infinity, infinity)";
        ctx.info_at_attribute(
            Some("domain"),
            "cells-setting-default",
            &format!(
                "`domain` gives {m} interval{}, and how many inputs the function takes is read from what a reader enters: while that isn't {m}, the function is defined everywhere",
                if m == 1 { "" } else { "s" }
            ),
            &meanwhile_args("domain", Meanwhile::Default(line)),
        );
    }
    let given: Vec<[Wire; 4]> = (intervals.into_iter().enumerate())
        .map(|(i, iv)| interval_wires(wiring, iv, 2 * i as u32))
        .collect();
    let rounded = wiring.hidden(Source::computed(OpSpec::Round, vec![k]));
    let fits = wiring.hidden(Source::computed_k(OpSpec::Eq, rounded, m as f64));
    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, fits, 1.0));
    let choose = OpSpec::Vec(crate::program::VecOp::Choose { n: 2 });
    let mut out = Vec::with_capacity(n);
    for j in 0..n {
        let whole = whole_line();
        let Some(d) = given.get(j) else {
            out.push(whole);
            continue;
        };
        let mut gated = whole.clone();
        for (i, slot) in gated.iter_mut().enumerate() {
            let w = wiring.hidden_wire(whole[i].clone());
            let g = wiring.hidden_wire(d[i].clone());
            *slot = Wire::from(Source::computed(choose, vec![pick, w, g]));
        }
        out.push(gated);
    }
    Ok(Some(out))
}

/// The variables `vars` as one math cell: the one's port `one`, or a
/// tuple of them.
fn variables_expr(ctx: &mut PlanCtx<'_, '_>, vars: &[Variable], one: Port) -> Wire {
    match vars {
        [] => return Wire::own(one),
        // The one written (`derivVariable="y"`), not the first variable.
        [v] => return v.wire.clone(),
        _ => {}
    }
    let ids: Vec<ExprId> = vars.iter().map(|v| v.id).collect();
    let id = ctx.operator_expr(&ids, |texts| format!("({})", texts.join(", ")));
    Source::sym_expr(id, Post::None).into()
}

/// The variables a derivative's `derivVariables`, else its
/// `derivVariable`, writes, in order, as the current core's
/// `derivVariables`: one it differentiates by twice is written twice.
fn deriv_variables(ctx: &mut PlanCtx<'_, '_>, attrs: &Attrs) -> Result<Vec<Variable>> {
    let (name, pieces) = if attrs.derivVariables.is_empty() {
        ("derivVariable", attrs.derivVariable.clone())
    } else {
        ("derivVariables", attrs.derivVariables.clone())
    };
    Ok(variables_of(ctx, name, pieces)?
        .into_iter()
        .flatten()
        .collect())
}

/// `vars` each once, in the order first written: a symbol by its name,
/// a reference by its expression.
fn distinct(vars: &[Variable]) -> Vec<Variable> {
    let mut out: Vec<Variable> = Vec::new();
    for v in vars {
        let seen = out.iter().any(|o| match (&o.name, &v.name) {
            (Some(a), Some(b)) => a == b,
            _ => o.id == v.id,
        });
        if !seen {
            out.push(v.clone());
        }
    }
    out
}

/// The derivative of the math at port `of` by each of `by` in turn.
fn differentiate(wiring: &mut ElemWiring, of: Port, by: &[Variable]) -> Wire {
    let mut at = of;
    for v in by {
        let var = wiring.hidden_wire(v.wire.clone());
        at = wiring.hidden(Source::computed(
            OpSpec::Sym(SymKind::DerivativeBy),
            vec![at, var],
        ));
    }
    Wire::own(at)
}

/// Whether `text` names a variable: a letter, then letters and digits,
/// and perhaps a subscript of them (`x_1`).
pub(crate) fn is_variable_name(text: &str) -> bool {
    let (name, sub) = match text.split_once('_') {
        Some((name, sub)) => (name, Some(sub)),
        None => (text, None),
    };
    let mut cs = name.chars();
    cs.next().is_some_and(char::is_alphabetic)
        && cs.all(char::is_alphanumeric)
        && sub.is_none_or(|s| !s.is_empty() && s.chars().all(char::is_alphanumeric))
}

/// The symbol `text`, written in a `variable` that takes one variable (a
/// subset's), names: `x` where it is empty or, an error at the attribute,
/// where it names none (DIAGNOSTICS-2.8, #5478).
pub(crate) fn variable_named(ctx: &mut PlanCtx<'_, '_>, text: &str) -> String {
    let text = text.trim();
    if !text.is_empty() {
        if is_variable_name(text) {
            return text.to_string();
        }
        bad_variable(ctx, None, "variable", text.to_string());
    }
    "x".to_string()
}

/// The variables a function's `variables`, else its `variable`, writes
/// (ADR 0081), in order: text is the symbol it names, a reference the
/// math it names. Text that names no variable is warned of, and the
/// default stands in its place (`None`).
pub(crate) fn written_variables(
    ctx: &mut PlanCtx<'_, '_>,
    attrs: &Attrs,
) -> Result<Vec<Option<Variable>>> {
    written_variables_at(ctx, attrs, None)
}

/// [`written_variables`] of a member written at `node` (a field's
/// function, which the parser makes, moving the field's `variables` to
/// it): its info is at that node's attribute.
pub(crate) fn written_variables_at(
    ctx: &mut PlanCtx<'_, '_>,
    attrs: &Attrs,
    node: Option<crate::dast::NodeId>,
) -> Result<Vec<Option<Variable>>> {
    // Written with nothing in it: an error at it, and the default variable.
    if attrs.variables.is_empty()
        && ctx
            .written_attr_text("variables")
            .is_some_and(|text| text.trim().is_empty())
    {
        bad_variable(ctx, node, "variables", String::new());
    }
    let (name, pieces) = if attrs.variables.is_empty() {
        ("variable", attrs.variable.clone())
    } else {
        ("variables", attrs.variables.clone())
    };
    let mut input = None;
    let out = variables_reading(ctx, name, pieces, &mut input, node)?;
    // Variables a reader enters may be other than the formula's, or
    // another number of them: an info at load, whatever they are then
    // (DIAGNOSTICS-2.9, #5180).
    if let Some(reference) = input {
        let message = format!(
            "`{name}` is read from `{reference}`, which a reader enters: if they enter other variables than the formula's, or another number of them, what the function gives changes, or is a blank"
        );
        let args = [("attribute", name.to_string()), ("reference", reference)];
        match node {
            Some(node) => {
                ctx.info_at_attribute_of(node, Some(name), "doenet-i0068", &message, &args)
            }
            None => ctx.info_at_attribute(Some(name), "doenet-i0068", &message, &args),
        }
    }
    Ok(out)
}

/// The variables the attribute `name`'s entries `pieces` write, as a
/// function's `variables` writes them ([`written_variables`]): a
/// `<piecewiseFunction>`'s too (ADR 0104).
pub(crate) fn variables_of(
    ctx: &mut PlanCtx<'_, '_>,
    name: &str,
    pieces: Vec<ListPiece>,
) -> Result<Vec<Option<Variable>>> {
    variables_reading(ctx, name, pieces, &mut None, None)
}

/// [`variables_of`], and the first input a variable is a reference to, as
/// the reference shows it: a reader may enter what is no variable there.
pub(crate) fn variables_and_input(
    ctx: &mut PlanCtx<'_, '_>,
    name: &str,
    pieces: Vec<ListPiece>,
) -> Result<(Vec<Option<Variable>>, Option<String>)> {
    let mut input = None;
    let variables = variables_reading(ctx, name, pieces, &mut input, None)?;
    Ok((variables, input))
}

/// [`variables_of`], with `input` set to the first input a variable is a
/// reference to, as the reference shows it.
fn variables_reading(
    ctx: &mut PlanCtx<'_, '_>,
    name: &str,
    pieces: Vec<ListPiece>,
    input: &mut Option<String>,
    at: Option<crate::dast::NodeId>,
) -> Result<Vec<Option<Variable>>> {
    let mut out = Vec::new();
    // The entries that are no variable, named in one error (#5253).
    let mut bad: Vec<String> = Vec::new();
    for entry in ctx.list_entries(pieces, f64::INFINITY)? {
        match entry {
            // A comma separates variables as a space does (`x, y`, `x,y`),
            // as a repeat's `for` is split (#4687).
            ListEntry::Text(_, text) => {
                for text in text.split(',').map(str::trim).filter(|t| !t.is_empty()) {
                    let text = text.to_string();
                    if is_variable_name(&text) {
                        out.push(Some(Variable::symbol(ctx, &text)));
                    } else {
                        bad.push(text);
                        out.push(None);
                    }
                }
            }
            entry => {
                if input.is_none()
                    && let ListEntry::Ref(q) = &entry
                    && ctx
                        .reference_type(*q)
                        .ok()
                        .flatten()
                        .is_some_and(|ty| ty.is_input())
                {
                    *input = Some(ctx.ref_shown(*q));
                }
                // A text that is no symbol (`x y`) gives no variable, a
                // warning there, and the default stands in its place
                // (function.variables, #5354).
                if let ListEntry::Ref(q) = &entry
                    && ctx
                        .ref_elem_type(*q)
                        .is_some_and(|ty| ty.def().extend_value.is_some() && !ty.is_input())
                    && let Some((text, _)) = ctx.ref_written_content(*q)
                    && !ctx.attr_reads_an_input(name)
                    && !is_variable_name(text.trim())
                {
                    let error = Error::BadVariable {
                        attr: name.to_string(),
                        text: text.trim().to_string(),
                    };
                    let args = [("value", text.trim().to_string())];
                    let (code, message) = (error.code(), error.to_string());
                    match at {
                        Some(n) => ctx.warn_at_attribute_of(n, Some(name), code, &message, &args),
                        None => {
                            ctx.warn_at_attribute(name, code, &message, &args);
                        }
                    }
                    out.push(None);
                    continue;
                }
                let id = ctx.entry_math(&entry).expect("a reference is math");
                out.push(Some(Variable {
                    wire: Source::sym_expr(id, Post::None).into(),
                    name: None,
                    id,
                }));
            }
        }
    }
    if !bad.is_empty() {
        bad_variable(ctx, at, name, bad.join("`, `"));
    }
    Ok(out)
}

/// Variables `text` written in attribute `attr` that are no symbols: an
/// error at the attribute, of the element or of its member at `at`, where
/// the parser moved it (a field's function, #5234).
fn bad_variable(
    ctx: &mut PlanCtx<'_, '_>,
    at: Option<crate::dast::NodeId>,
    attr: &str,
    text: String,
) {
    let error = Error::BadVariable {
        attr: attr.to_string(),
        text: text.clone(),
    };
    match at {
        Some(node) => ctx.error_at_attribute_of(
            node,
            Some(attr),
            error.code(),
            &error.to_string(),
            &[("value", text)],
        ),
        None => ctx.error_not_boxing(&error),
    }
}

/// The first variable a function's record writes (ADR 0081), none when
/// it writes none: a `<curve>`'s function member's.
pub(crate) fn first_variable(ctx: &mut PlanCtx<'_, '_>, attrs: &Attrs) -> Result<Option<Variable>> {
    Ok(written_variables(ctx, attrs)?.into_iter().next().flatten())
}

/// How many inputs a function takes (ADR 0081): its `numInputs`, else as
/// many as its variables written, at least one.
fn num_inputs(ctx: &mut PlanCtx<'_, '_>, attrs: &Attrs, written: usize) -> Result<usize> {
    let given = match attrs.numInputs.clone()? {
        n if n.is_nan() => None,
        n => {
            let takes = Wanted::Whole(1, MAX_FUNCTION_INPUTS);
            settled_count(ctx, "numInputs", n, takes, |n| n <= MAX_FUNCTION_INPUTS)
        }
    };
    let n = given.unwrap_or(written.max(1));
    if n > MAX_FUNCTION_INPUTS {
        return Err(Error::TooLarge(format!(
            "a function of {n} variables is larger than the core builds: more than \
             {MAX_FUNCTION_INPUTS} variables"
        )));
    }
    Ok(n)
}

/// `n` variables, the ones written first and then the current core's
/// defaults for the rest (`returnNVariables`): `x`, `y`, `z` for up to
/// three, else `x_1`, `x_2`, ...; a default a written name takes is
/// skipped.
pub(crate) fn n_variables(
    ctx: &mut PlanCtx<'_, '_>,
    written: Vec<Option<Variable>>,
    n: usize,
) -> Vec<Variable> {
    let names = written
        .iter()
        .map(|v| v.as_ref().and_then(|v| v.name.clone()));
    let names = variable_names(names.collect(), n);
    let mut written = written.into_iter();
    (names.into_iter())
        .map(|name| match written.next().flatten() {
            Some(v) => v,
            None => Variable::symbol(ctx, &name),
        })
        .collect()
}

/// The count of a function's inputs `text` writes, where it is one it can
/// have: any other is an error, read as not written (#5422).
pub(crate) fn whole_inputs(text: &str) -> Option<usize> {
    let n: f64 = text.trim().parse().ok()?;
    (n.fract() == 0.0 && n >= 1.0 && n <= MAX_FUNCTION_INPUTS as f64).then_some(n as usize)
}

/// The names of `n` variables: those `written`, a place without one, and
/// each past them, having the usual name (function.several-inputs).
pub(crate) fn variable_names(written: Vec<Option<String>>, n: usize) -> Vec<String> {
    let mut used: Vec<String> = written.iter().flatten().cloned().collect();
    let mut out = Vec::with_capacity(n);
    let mut written = written.into_iter();
    for i in 1..=n {
        if let Some(name) = written.next().flatten() {
            out.push(name);
            continue;
        }
        let preferred: Vec<String> = match (i, n > 3) {
            (1, false) => vec!["x".into()],
            (1, true) => vec!["x_1".into()],
            (2, false) => vec!["y".into(), "x_2".into()],
            (2, true) => vec!["x_2".into(), "y_2".into()],
            (3, false) => vec!["z".into(), "x_3".into(), "z_3".into()],
            (3, true) => vec!["x_3".into(), "y_3".into(), "z_3".into()],
            _ => ["x", "y", "z", "u", "v", "w", "X", "Y", "Z"]
                .iter()
                .map(|v| format!("{v}_{i}"))
                .collect(),
        };
        let name = preferred
            .iter()
            .find(|v| !used.contains(v))
            .unwrap_or(&preferred[0])
            .clone();
        used.push(name.clone());
        out.push(name);
    }
    out
}

/// What a symbolic evaluation of a function does to the substituted
/// expression (ADR 0081), as `program::substitute_post` reads it: its
/// `simplify` (on unless `none` or `false`, or a level short of full,
/// ADR 0095) and `expand`.
fn substitute_post(attrs: &Attrs) -> f64 {
    let written = match &attrs.simplify {
        Some(OrRef::Literal(text)) => Some(text.as_str()),
        _ => None,
    };
    post_code(written, super::math::written_flag(&attrs.expand), true)
}

/// [`substitute_post`], where a reference gives `simplify` or `expand`: as
/// it says as the document runs (#5710, #3010).
fn live_substitute_post(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    attrs: &Attrs,
) -> Option<Wire> {
    let expand = super::math::written_flag(&attrs.expand);
    let on = super::math::live_flag(ctx, &attrs.expand);
    let code = match attrs.simplify {
        Some(OrRef::Ref(p)) => {
            let words = crate::components::derived::FUNCTION_SIMPLIFY;
            let level = super::math::word_of(ctx, wiring, "simplify", p, words);
            let level = wiring.hidden(level);
            let code = OpSpec::Sym(SymKind::SubstitutePostOf { expand });
            Source::computed(code, vec![level])
        }
        _ if on.is_some() => Source::constant(substitute_post(attrs)),
        _ => return None,
    };
    let Some(on) = on else {
        return Some(code.into());
    };
    // The code with `expand` is the one without it and its bit.
    let code = wiring.hidden(code);
    let on = wiring.hidden(on);
    let expanding = wiring.hidden(Source::computed_k(OpSpec::Add, code, 2.0));
    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, on, 1.0));
    let choose = OpSpec::Vec(VecOp::Choose { n: 2 });
    Some(Wire::computed(choose, vec![pick, code, expanding]))
}

/// The code of what is done to an expression after substituting
/// (`program::substitute_post`) for `simplify` and `expand` as written,
/// full simplification when `simplify` is not written and `by_default`.
pub(crate) fn post_code(simplify: Option<&str>, expand: bool, by_default: bool) -> f64 {
    use crate::program::{Simplify, SimplifyLevel as L};
    let (simplify, level) = match simplify.map(crate::program::simplify_level) {
        None => (by_default, 0),
        Some(Some(Simplify::Full)) | Some(None) => (true, 0),
        Some(Some(Simplify::None)) => (false, 0),
        Some(Some(Simplify::Level(level))) => (
            false,
            match level {
                L::Numbers => 1,
                L::NumbersPreserveOrder => 2,
                L::NormalizeOrder => 3,
            },
        ),
    };
    f64::from(u8::from(simplify) | (u8::from(expand) << 1) | (level << 2))
}

/// What a function of one variable is besides its expression (ADR 0049):
/// its variable and its domain, each a wire of its table's props.
#[derive(Clone)]
pub(crate) struct FunctionParts {
    /// The math cell holding the variable's symbol.
    pub(crate) variable: Wire,
    /// The domain's lower and upper endpoints and whether each is closed.
    pub(crate) domain: [Wire; 4],
    /// Whether the variable is `x` and the domain the whole line, as the
    /// source says: a curve sampled as before domains, with no cut.
    pub(crate) plain: bool,
}

/// The whole line as a domain's four wires: open at both infinite ends, as
/// the current core stores a function's default domain.
pub(crate) fn whole_line() -> [Wire; 4] {
    [
        Wire::constant(f64::NEG_INFINITY),
        Wire::constant(f64::INFINITY),
        Wire::constant(0.0),
        Wire::constant(0.0),
    ]
}

/// The domain an element's `domain` attribute writes (ADR 0049), as four
/// wires: the endpoints (one that is no number is NaN) and closedness; the
/// whole line without one, and with a warning when it is not one
/// interval. The second is whether one was given. An endpoint written as
/// math is its value: lowered when the compile can lower it, else its
/// expression evaluated (`sqrt(10)`, which ADR 0043 keeps as written), in
/// hidden ports of `wiring`.
pub(crate) fn plan_domain(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    nodes: Option<&[crate::dast::NodeId]>,
) -> Result<([Wire; 4], bool)> {
    let (mut domains, given) = plan_domains(ctx, wiring, nodes, 1)?;
    Ok((domains.remove(0), given))
}

/// The domains of a function of `n` variables its `domain` attribute
/// writes (ADR 0081), an interval per variable (`(-4, 2] [1, 3)`), each
/// as [`plan_domain`] plans one; the whole line in every variable without
/// one, and with a warning when it is not `n` intervals.
pub(crate) fn plan_domains(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    nodes: Option<&[crate::dast::NodeId]>,
    n: usize,
) -> Result<(Vec<[Wire; 4]>, bool)> {
    let whole = || (0..n).map(|_| whole_line()).collect();
    let Some(nodes) = nodes else {
        return Ok((whole(), false));
    };
    // One a reader changes (`[0, $b]`, `$i` of an interval from an input)
    // is an info at load, there for good: while it is no interval, the
    // function is defined on the whole line (DIAGNOSTICS-2.9, #5180).
    let line = "(-infinity, infinity)";
    ctx.info_if_reader_decides(
        "domain",
        crate::diagnostics::Meanwhile::Default(line),
        &format!(
            "`domain` is read from what a reader enters: while that is no interval, the function is defined on {line}"
        ),
    );
    if let Some(domains) = referenced_domains(ctx, wiring, nodes, n)? {
        return Ok((domains, true));
    }
    let intervals = ctx.intervals(nodes)?.filter(|v| v.len() == n);
    let Some(intervals) = intervals else {
        let message = if n == 1 {
            "`domain` is not one interval such as [a, b) or (-infinity, b]: \
             the function is defined on the whole line."
                .to_string()
        } else {
            format!(
                "`domain` is not {n} intervals such as [a, b) or (-infinity, b], one per \
                 variable: the function is defined everywhere."
            )
        };
        // Written as literal text, an error at it, or, written blank, as if
        // not written with a warning (DIAGNOSTICS-2.8). One that reads a
        // value that is no interval (a math referenced) stays a warning.
        match ctx.literal_text(nodes) {
            Some(text) if !text.trim().is_empty() => {
                ctx.error_not_boxing(&Error::BadDomain {
                    attr: "domain".into(),
                    message,
                });
            }
            Some(_) => {
                ctx.warn_at_attribute("domain", "doenet-w0039", &message, &[]);
            }
            None => {
                ctx.warn("doenet-w0039", &message);
            }
        }
        return Ok((whole(), false));
    };
    let mut out = Vec::with_capacity(n);
    for (i, iv) in intervals.into_iter().enumerate() {
        out.push(interval_wires(wiring, iv, 2 * i as u32));
    }
    Ok((out, true))
}

/// An interval written, as four wires; `k` its lower endpoint's place among
/// the attribute's. An endpoint that is no number stays one: no bound for
/// the function itself, a piece left out of a piecewise function.
fn interval_wires(
    wiring: &mut ElemWiring,
    iv: crate::compile::ir::IntervalAttr,
    k: u32,
) -> [Wire; 4] {
    let mut end = |source: Source, k: u32| -> Wire {
        match source {
            Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v)) if !v.is_nan() => Wire::constant(v),
            // Math text: its value, as an operator over math has one
            // (ADR 0043): evaluated when the type pass keeps it as
            // written, else lowered.
            Source::Flow(Flow::Math(id)) => {
                let expr = wiring.hidden(Source::math_handle(id, Post::None));
                let numeric = wiring.hidden(Source::math(id));
                Source::value_of(expr, numeric).into()
            }
            source => Wire::scalar(source, GivenId::Attr(attr::domain, k)),
        }
    };
    let flag = |closed: bool| Wire::constant(if closed { 1.0 } else { 0.0 });
    let (lo, hi) = (end(iv.lo, k), end(iv.hi, k + 1));
    [lo, hi, flag(iv.lo_closed), flag(iv.hi_closed)]
}

/// Whether `p`, a `domain`, names a math or a math input whose value may be
/// an interval (ATTRIBUTES-1.2, #6018): not one written as something else
/// that nothing a reader enters changes.
fn names_a_math_interval(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> bool {
    ctx.ref_kind(p) == Some(ValueKind::Math)
        && (ctx.attr_reads_an_input("domain")
            || ctx.starts_as(p).is_none_or(|text| {
                let text = text.trim();
                text.contains(',') && text.starts_with(['(', '[']) && text.ends_with([')', ']'])
            }))
}

/// The domains of a function of `n` variables whose `domain` names an
/// interval (`$i`), a list of them or another function's `domain`, alone or
/// among others and intervals written (`$i (0, 1]`): read as the document
/// runs, the whole line while they aren't intervals (#4298). None where it
/// names none, or something else.
fn referenced_domains(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    nodes: &[crate::dast::NodeId],
    n: usize,
) -> Result<Option<Vec<[Wire; 4]>>> {
    let (toks, _) = ctx.math_tokens(nodes)?;
    // What is outside any bracket names one; the runs between are written.
    let mut depth = 0i32;
    let mut named = false;
    let mut parts: Vec<(Option<RefId>, Vec<Token>)> = Vec::new();
    for tok in toks {
        match tok {
            Token::Cell(p) if depth == 0 => {
                if !ctx.names_intervals(p) && !names_a_math_interval(ctx, p) {
                    return Ok(None);
                }
                named = true;
                parts.push((Some(p), Vec::new()));
            }
            tok => {
                if tok.opens() {
                    depth += 1;
                } else if tok.closes() {
                    depth -= 1;
                }
                match parts.last_mut() {
                    Some((None, run)) => run.push(tok),
                    _ => parts.push((None, vec![tok])),
                }
            }
        }
    }
    if !named {
        return Ok(None);
    }
    let mut maths = Vec::new();
    for (named, run) in parts {
        let Some(p) = named else {
            let Some(written) = ctx.intervals_of(&run)? else {
                return Ok(None);
            };
            for iv in written {
                let k = 1000 + 2 * maths.len() as u32;
                let ends = interval_wires(wiring, iv, k).map(|w| wiring.hidden_wire(w));
                maths.push(wiring.hidden_wire(domain_of(ends.into())));
            }
            continue;
        };
        for entry in ctx.list_entries(vec![ListPiece::Reference(p)], f64::INFINITY)? {
            let ListEntry::Ref(q) = entry else {
                return Ok(None);
            };
            // A pair in a math is an interval here (function.domain).
            let pairs = Post::None.with_shapes(false, !ctx.names_intervals(p));
            let math = Source::sym_expr(ctx.sym_tokens_id(&[Token::Cell(q)])?, pairs);
            maths.push(wiring.hidden(math));
        }
    }
    let (Ok(count), Ok(vars)) = (u8::try_from(maths.len()), u8::try_from(n)) else {
        return Err(Error::Unsupported("a domain of this many intervals".into()));
    };
    let ends = OpSpec::Sym(SymKind::IntervalEnds { n: count, vars });
    let head = wiring.hidden(Source::computed(ends, maths));
    let ports = wiring.outputs(head, 4 * n);
    Ok(Some(
        ports
            .chunks_exact(4)
            .map(|d| [d[0], d[1], d[2], d[3]].map(Wire::own))
            .collect(),
    ))
}

/// The formula of a function with nothing written: 0, state as its essential
/// formula is in the current core.
fn zero_formula() -> Wire {
    Wire::given_math(GivenId::Children(0), Some(crate::sym::Tree::Num(0.0)))
}

/// `value` while the `choice` of a conditional, `shown`, is a case, else
/// `other`.
pub(crate) fn while_shown(wiring: &mut ElemWiring, shown: Port, value: Wire, other: Wire) -> Wire {
    let one = wiring.hidden(Source::constant(1.0));
    let any = wiring.hidden(Source::computed(OpSpec::Min, vec![shown, one]));
    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, any, 1.0));
    let (other, value) = (wiring.hidden_wire(other), wiring.hidden_wire(value));
    let choose = OpSpec::Vec(VecOp::Choose { n: 2 });
    Wire::computed(choose, vec![pick, other, value])
}

/// What a function made of another is evaluated by, in its own variable: the
/// other's pieces, `eval` in `variable`, where it has them, else its
/// formula ([`SymKind::PiecesIn`]).
fn pieces_in(wiring: &mut ElemWiring, eval: Source, variable: Wire) -> Wire {
    let at = Props::PORTS;
    let inputs = vec![
        wiring.hidden(eval),
        wiring.hidden_wire(variable),
        at.variable,
        at.expr,
    ];
    Wire::computed(OpSpec::Sym(SymKind::PiecesIn), inputs)
}

/// The domains of a function of `n` variables made of the one `nodes` name,
/// of `of` variables: that one's for the variables they share, and the whole
/// line for the rest (function.from-function, #5206).
fn shared_domains(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    nodes: &[crate::dast::NodeId],
    of: usize,
    n: usize,
) -> Result<Vec<[Wire; 4]>> {
    let (toks, _) = ctx.math_tokens(nodes)?;
    let mut domains = Vec::with_capacity(n);
    if of == 1 {
        domains.extend(referenced_function(ctx, nodes)?.map(|(_, parts)| parts.domain));
    } else if let ([Token::Cell(p)], Ok(vars)) = (&toks[..], u8::try_from(of)) {
        let domain = Source::reference(ctx.with_prop(*p, "domain")?);
        let domain = wiring.hidden(domain);
        let ends = OpSpec::Sym(SymKind::IntervalEnds { n: 1, vars });
        let head = wiring.hidden(Source::computed(ends, vec![domain]));
        let ports = wiring.outputs(head, 4 * of);
        domains.extend(
            (ports.chunks_exact(4).take(n)).map(|d| [d[0], d[1], d[2], d[3]].map(Wire::own)),
        );
    }
    domains.resize_with(n, whole_line);
    Ok(domains)
}

/// The domains of a function, four ports per variable, as one math cell
/// (`SymKind::Pack`) an evaluation reads (ADR 0081).
fn domains_expr(ports: Vec<Port>) -> Wire {
    let n = u8::try_from(ports.len()).expect("a function of at most 63 variables");
    Wire::computed(OpSpec::Sym(SymKind::Pack { n }), ports)
}

/// A function's `domain` prop from its domains, four ports per variable
/// (`SymKind::Domains`).
pub(crate) fn domain_of(ports: Vec<Port>) -> Wire {
    let n = u8::try_from(ports.len() / 4).expect("a function of at most 63 variables");
    Wire::computed(OpSpec::Sym(SymKind::Domains { n }), ports)
}

/// The x-range a curve is sampled over: the graph's it sits in, else
/// [-10, 10].
pub(crate) fn graph_range(ctx: &PlanCtx<'_, '_>) -> [Wire; 2] {
    // Past each side of the graph by a tenth of its width, as the current
    // core's curve samples a function (CORE-REQUESTS row 29).
    match (
        ctx.enclosing_graph_prop(graph::Props::PORTS.curveXmin),
        ctx.enclosing_graph_prop(graph::Props::PORTS.curveXmax),
    ) {
        (Some(xmin), Some(xmax)) => [xmin.into(), xmax.into()],
        _ => [Wire::constant(-10.0), Wire::constant(10.0)],
    }
}

/// The parts of the function `$f` names, when the math text `mt` is that
/// one reference and it names a function of one variable (ADR 0049): its
/// expression, variable and domain props, read through the reference.
pub(crate) fn referenced_function(
    ctx: &mut PlanCtx<'_, '_>,
    nodes: &[crate::dast::NodeId],
) -> Result<Option<(Source, FunctionParts)>> {
    let (toks, _) = ctx.math_tokens(nodes)?;
    let [Token::Cell(p)] = toks[..] else {
        return Ok(None);
    };
    function_named(ctx, p)
}

/// The element `p` names and its type: of the formula of the function a
/// conditional's case holds, that function (#5205).
fn function_and_type(
    ctx: &mut PlanCtx<'_, '_>,
    p: RefId,
) -> Result<Option<(RefId, crate::components::ComponentType)>> {
    if let Some((f, _)) = ctx.function_of_a_case(p) {
        return Ok(Some((f, crate::components::ComponentType::Function)));
    }
    let ty = ctx.reference_type(p)?;
    // One in an iteration, by its index (`$r[2].f`), too.
    Ok(ty.or_else(|| ctx.ref_elem_type(p)).map(|ty| (p, ty)))
}

/// [`referenced_function`] of the element `p` names.
fn function_named(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Result<Option<(Source, FunctionParts)>> {
    let Some((p, ty)) = function_and_type(ctx, p)? else {
        return Ok(None);
    };
    let expr = match ty.def().constrain_target {
        Some(ConstrainTarget::Graph {
            expr,
            function: true,
            flipped: crate::components::Flipped::No,
        }) => expr,
        // One of several pieces, which no point rides by a formula.
        _ if ty.def().flags.evaluated_numerically => "expr",
        _ => return Ok(None),
    };
    let mut prop =
        |name: &'static str| -> Result<Source> { Ok(Source::reference(ctx.with_prop(p, name)?)) };
    let [v, lo, hi, loc, hic] = crate::components::FUNCTION_PROPS;
    Ok(Some((
        prop(expr)?,
        FunctionParts {
            variable: prop(v)?.into(),
            domain: [
                prop(lo)?.into(),
                prop(hi)?.into(),
                prop(loc)?.into(),
                prop(hic)?.into(),
            ],
            plain: false,
        },
    )))
}

/// How the function `$f` that `nodes` are is evaluated, for one made of it
/// (ADR 0081): through its `evalExpr`, the pieces of a function that has
/// no formula, and as symbolically as it is.
#[derive(Clone)]
pub(crate) struct EvaluatedAs {
    /// Its `evalExpr`, else its expression.
    pub(crate) eval: Source,
    /// Its `symbolic`, for a type that has it.
    pub(crate) symbolic: Option<Source>,
    /// Its `symbolicExpr`, the port whose type an evaluation's kind
    /// follows: none for a type evaluated numerically.
    pub(crate) symbolic_expr: Wire,
    /// Its type is evaluated numerically, whatever its formula: a
    /// function of it has none.
    pub(crate) numerically: bool,
    /// Its `splineKnots` and `splineCoefficients`, for a type that has
    /// them: no value for a function that is not interpolated.
    pub(crate) spline: Option<[Source; 2]>,
}

/// [`EvaluatedAs`] of the function `$f` that `nodes` are, where
/// [`referenced_function`] finds one.
pub(crate) fn evaluated_as(
    ctx: &mut PlanCtx<'_, '_>,
    nodes: &[crate::dast::NodeId],
) -> Result<Option<EvaluatedAs>> {
    let (toks, _) = ctx.math_tokens(nodes)?;
    let [Token::Cell(p)] = toks[..] else {
        return Ok(None);
    };
    Ok(evaluated_named(ctx, p)?.map(|(_, _, evaluated)| evaluated))
}

/// The private `xscale` of the function `nodes` names alone.
fn scale_named(ctx: &mut PlanCtx<'_, '_>, nodes: &[crate::dast::NodeId]) -> Result<Option<Source>> {
    let [Token::Cell(p)] = ctx.math_tokens(nodes)?.0[..] else {
        return Ok(None);
    };
    let Some((p, ty)) = function_and_type(ctx, p)? else {
        return Ok(None);
    };
    if !ty.prop_defs().iter().any(|d| d.name == "xscale") {
        return Ok(None);
    }
    Ok(Some(Source::reference(ctx.with_prop(p, "xscale")?)))
}

/// The variables of the function `nodes` names alone, where its DoenetML
/// writes them ([`PlanCtx::referent_variables`]).
fn inherited_variables(
    ctx: &mut PlanCtx<'_, '_>,
    nodes: &[crate::dast::NodeId],
) -> Result<Option<Vec<String>>> {
    let (toks, _) = ctx.math_tokens(nodes)?;
    let [Token::Cell(p)] = toks[..] else {
        return Ok(None);
    };
    if let Some(names) = ctx.case_variables(p)? {
        return Ok(Some(names));
    }
    Ok(ctx.referent_variables(p))
}

/// The function `p` names, as [`referenced_function`] and
/// [`evaluated_as`] give it.
pub(crate) fn evaluated_named(
    ctx: &mut PlanCtx<'_, '_>,
    p: RefId,
) -> Result<Option<(Source, FunctionParts, EvaluatedAs)>> {
    let Some((expr, parts)) = function_named(ctx, p)? else {
        return Ok(None);
    };
    let Some((p, ty)) = function_and_type(ctx, p)? else {
        return Ok(None);
    };
    let mut prop = |name: &'static str| -> Result<Option<Source>> {
        if !ty.prop_defs().iter().any(|d| d.name == name) {
            return Ok(None);
        }
        Ok(Some(Source::reference(ctx.with_prop(p, name)?)))
    };
    let numerically = ty.def().flags.evaluated_numerically;
    let shown = expr.clone();
    let evaluated = EvaluatedAs {
        eval: prop("evalExpr")?.unwrap_or_else(|| expr.clone()),
        symbolic: prop("symbolic")?,
        symbolic_expr: match prop("symbolicExpr")? {
            Some(s) => s.into(),
            None if numerically => Wire::absent(),
            None => expr.into(),
        },
        numerically,
        spline: match ["splineKnots", "splineCoefficients"]
            .map(|name| ctx.with_private_prop(p, ty, name))
        {
            [Some(knots), Some(coefficients)] => Some([knots, coefficients].map(Source::reference)),
            _ => None,
        },
    };
    Ok(Some((shown, parts, evaluated)))
}

/// The curve of a function of one variable (ADR 0049): its x-range and
/// samples. A plain one is sampled in `x` over the graph's range; one
/// with a variable of its own or a domain over the range cut to the
/// domain, as one piece. The ports are the table's: its expression,
/// variable and domain, and the `xmin` and `xmax` the samples are spaced
/// over.
pub(crate) fn function_curve(
    ctx: &PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    plain: bool,
    [expr, variable]: [Port; 2],
    domain: [Port; 4],
    [xmin, xmax]: [Port; 2],
) -> [Wire; 3] {
    let [gxmin, gxmax] = graph_range(ctx);
    if plain {
        return [
            gxmin,
            gxmax,
            Wire::computed(OpSpec::Sym(SymKind::Sample), vec![expr, xmin, xmax]),
        ];
    }
    let gxmin = wiring.hidden_wire(gxmin);
    let gxmax = wiring.hidden_wire(gxmax);
    let range = wiring.hidden_vector(VecOp::DomainRange, vec![gxmin, gxmax, domain[0], domain[1]]);
    let mut inputs = vec![xmin, xmax];
    inputs.extend(one_piece(wiring, expr, variable, domain));
    [
        Wire::own(range[0]),
        Wire::own(range[1]),
        Wire::computed(OpSpec::Sym(SymKind::SampleFunction), inputs),
    ]
}

/// A function of one variable as [`SymKind::EvalFunction`] reads one
/// (ADR 0049): its domain, then one piece, its expression in its variable
/// on the whole line.
pub(crate) fn one_piece(
    wiring: &mut ElemWiring,
    expr: Port,
    variable: Port,
    domain: [Port; 4],
) -> Vec<Port> {
    let mut f = domain.to_vec();
    f.extend([expr, variable]);
    for w in whole_line() {
        f.push(wiring.hidden_wire(w));
    }
    f
}

/// A function's extrema (ADR 0061): its minima and maxima, searched over
/// `f` (its domain and pieces, as [`SymKind::EvalFunction`] reads them
/// after its input) with the grid's scale `xscale`, each search one
/// value its props read entries of: the local ones, the global one, the
/// infimum or supremum.
pub(crate) struct Extrema {
    pub(crate) minima: Wire,
    pub(crate) maxima: Wire,
    pub(crate) global_minimum: Wire,
    pub(crate) global_infimum: Wire,
    pub(crate) global_maximum: Wire,
    pub(crate) global_supremum: Wire,
    pub(crate) global_minimum_location: Wire,
    pub(crate) global_minimum_value: Wire,
    pub(crate) global_infimum_location: Wire,
    pub(crate) global_infimum_value: Wire,
    pub(crate) global_maximum_location: Wire,
    pub(crate) global_maximum_value: Wire,
    pub(crate) global_supremum_location: Wire,
    pub(crate) global_supremum_value: Wire,
}

/// The [`Extrema`] of the function `f`, whose pieces are `of`.
pub(crate) fn plan_extrema(
    wiring: &mut ElemWiring,
    xscale: Port,
    f: Vec<Port>,
    of: Pieces,
) -> Extrema {
    let mut inputs = vec![xscale];
    inputs.extend(f);
    let mut search = |max: bool| {
        wiring.hidden(Source::computed(
            OpSpec::Sym(SymKind::Extrema { max, of }),
            inputs.clone(),
        ))
    };
    let (min, max) = (search(false), search(true));
    let mut entry = |of: Port, k: f64| {
        let k = wiring.hidden_wire(Wire::constant(k));
        Wire::computed(OpSpec::Sym(SymKind::Entry), vec![of, k])
    };
    // A global one's location or value, a number: entry `k` of the
    // point, a blank where there is none.
    let (gmin, ginf) = (entry(min, 2.0), entry(min, 3.0));
    let (gmax, gsup) = (entry(max, 2.0), entry(max, 3.0));
    let minima = entry(min, 1.0);
    let maxima = entry(max, 1.0);
    let mut part = |of: &Wire, k: f64| {
        let of = wiring.hidden_wire(of.clone());
        let k = wiring.hidden_wire(Wire::constant(k));
        let at = wiring.hidden_wire(Wire::computed(OpSpec::Sym(SymKind::Entry), vec![of, k]));
        Wire::computed(OpSpec::Sym(SymKind::EntryNumber), vec![at])
    };
    let parts = [
        part(&gmin, 1.0),
        part(&gmin, 2.0),
        part(&ginf, 1.0),
        part(&ginf, 2.0),
        part(&gmax, 1.0),
        part(&gmax, 2.0),
        part(&gsup, 1.0),
        part(&gsup, 2.0),
    ];
    let [
        global_minimum_location,
        global_minimum_value,
        global_infimum_location,
        global_infimum_value,
        global_maximum_location,
        global_maximum_value,
        global_supremum_location,
        global_supremum_value,
    ] = parts;
    Extrema {
        global_minimum_location,
        global_minimum_value,
        global_infimum_location,
        global_infimum_value,
        global_maximum_location,
        global_maximum_value,
        global_supremum_location,
        global_supremum_value,
        minima,
        global_minimum: gmin,
        global_infimum: ginf,
        maxima,
        global_maximum: gmax,
        global_supremum: gsup,
    }
}

/// How an element of the function's table evaluates (ADR 0081): its
/// `symbolic`, `symbolicExpr`, `substitutePost`, `evalExpr`, `numInputs`
/// and `numOutputs`, for a function of `n` inputs and `m` outputs whose
/// numeric evaluation reads `eval` as its one piece.
struct Evaluates {
    symbolic: Wire,
    symbolic_expr: Wire,
    substitute_post: Wire,
    eval_expr: Wire,
    num_inputs: Wire,
    num_outputs: Wire,
}

impl Attrs {
    /// Whether it may be evaluated symbolically: always but where
    /// `symbolic` is written false. One a value gives decides as the
    /// document runs ([`Self::symbolic_wire`], #5836).
    fn may_be_symbolic(&self) -> bool {
        !matches!(self.symbolic, Some(Source::Leaf(Leaf::Given(v, _))) if v == 0.0)
    }

    /// Its `symbolic`: as written, or the value that gives it.
    fn symbolic_wire(&self) -> Wire {
        match &self.symbolic {
            Some(source) if !matches!(source, Source::Leaf(Leaf::Given(..))) => {
                source.clone().into()
            }
            _ => Wire::constant(if self.may_be_symbolic() { 1.0 } else { 0.0 }),
        }
    }
}

impl Evaluates {
    fn of(attrs: &Attrs, symbolic: bool, eval: Port, n: usize, m: usize) -> Self {
        let at = Props::PORTS;
        Evaluates {
            symbolic: match symbolic {
                true => attrs.symbolic_wire(),
                false => Wire::constant(0.0),
            },
            symbolic_expr: if symbolic {
                Wire::own(at.expr)
            } else {
                Wire::absent()
            },
            substitute_post: Wire::constant(substitute_post(attrs)),
            eval_expr: Wire::own(eval),
            num_inputs: Wire::constant(n as f64),
            num_outputs: Wire::constant(m as f64),
        }
    }
}

/// The count attribute `name` of a function gives as `v`, where it is a
/// whole number from 1 that `takes` holds of; else None, an error at the
/// attribute saying what it takes, `wanted`, and the function is made as if
/// it were not written (DIAGNOSTICS-2.8, #5422). The info of a count a
/// reader can change ([`info_settings_from_input`]) stands for the error.
fn settled_count(
    ctx: &mut PlanCtx<'_, '_>,
    name: &'static str,
    v: f64,
    wanted: Wanted,
    takes: impl Fn(usize) -> bool,
) -> Option<usize> {
    if v.fract() == 0.0 && v >= 1.0 && v <= MAX_FUNCTION_OUTPUTS as f64 && takes(v as usize) {
        return Some(v as usize);
    }
    if !ctx.attr_reads_an_input(name) {
        let text = ctx
            .written_attr_nodes(name)
            .and_then(|nodes| ctx.literal_text(&nodes))
            .map_or_else(|| v.to_string(), |t| t.trim().to_string());
        ctx.error_not_boxing(&Error::BadParameter {
            attr: name.into(),
            text,
            wanted,
        });
    }
    None
}

/// How many outputs a function gives.
struct Outputs {
    /// As many as it is planned with.
    planned: usize,
    /// Whether only its formula's value says how many: `numOutputs` is
    /// that value's count.
    live: bool,
}

/// How many outputs a function gives (ADR 0081): its formula's entries when
/// it is a tuple or a vector, else one (function.outputs). A `numOutputs`
/// of another count is an error at it (#5422). Where the formula holds a
/// reference that may bring entries, its value's count at each moment, the
/// one written being what it is planned with.
fn num_outputs(ctx: &mut PlanCtx<'_, '_>, attrs: &Attrs, toks: &[Token]) -> Result<Outputs> {
    let written = match attrs.numOutputs.clone() {
        Ok(m) if m.is_nan() => None,
        Ok(m) => Some(m),
        // From a value a reader can change: its formula's whatever it is,
        // and an info at load ([`info_settings_from_input`], #5422).
        Err(_) if ctx.attr_reads_an_input("numOutputs") => None,
        Err(error) => return Err(error),
    };
    let (own, known) = formula_outputs(ctx, toks);
    if known {
        if let Some(m) = written {
            settled_count(ctx, "numOutputs", m, Wanted::Outputs(own), |m| m == own);
        }
        return Ok(Outputs {
            planned: own,
            live: false,
        });
    }
    let takes = Wanted::Whole(1, MAX_FUNCTION_OUTPUTS);
    let written = written.and_then(|m| settled_count(ctx, "numOutputs", m, takes, |_| true));
    Ok(Outputs {
        planned: written.unwrap_or(own),
        live: true,
    })
}

/// How many outputs the formula `toks` gives as it is written, and whether
/// no reference in it may bring others.
pub(crate) fn formula_outputs(ctx: &mut PlanCtx<'_, '_>, toks: &[Token]) -> (usize, bool) {
    // A formula in parentheses, as an evaluation inlined is, is that formula
    // (#5834).
    let mut toks = toks;
    while let Some(inner) = crate::compile::ir::expr::unwrap_parens(toks)
        && vector_entries(toks).is_some_and(|entries| entries.len() == 1)
    {
        toks = inner;
    }
    let entries = vector_entries(toks);
    // An entry that is a list's reference is each of its items.
    let known = match &entries {
        Some(entries) => !entries.iter().any(|entry| match entry[..] {
            [Token::Cell(p)] => p == RefId::NONE || ctx.is_a_list_given(p),
            _ => false,
        }),
        // A tuple may be inside it, in a sum, or as the formula of a
        // function it evaluates (#5834).
        None => {
            !(toks.iter()).any(|t| matches!(t, Token::Cell(_) | Token::Opaque(_) | Token::Comma))
        }
    };
    (entries.map_or(1, |entries| entries.len().max(1)), known)
}

/// An info at load at each setting of a function that a reader can make
/// one it can't use (DIAGNOSTICS-2.9, #5180): a `numOutputs` read from
/// what they enter, or written beside a formula they type, whose number
/// of outputs is theirs to change, is read as not written while it isn't
/// the formula's count (function.outputs); an `xScale` or a `yScale` read
/// from what they enter is 1, as unwritten, while it is no number; a
/// slope of `throughSlopes` so is as if not given (function.through-slopes).
fn info_settings_from_input(ctx: &mut PlanCtx<'_, '_>) {
    use crate::diagnostics::{Meanwhile, meanwhile_args};
    if ctx.written_attr_nodes("numOutputs").is_some()
        && (ctx.attr_reads_an_input("numOutputs")
            || !ctx.content_refs_reading_an_input().is_empty())
    {
        ctx.info_at_attribute(
            Some("numOutputs"),
            "cells-setting-default",
            "`numOutputs` is read from what a reader enters, or beside a formula they enter: while it isn't the formula's count, it is read as not written",
            &meanwhile_args("numOutputs", Meanwhile::Unwritten),
        );
    }
    if ctx.attr_reads_an_input("numInputs") {
        ctx.info_at_attribute(
            Some("numInputs"),
            "cells-setting-default",
            &format!(
                "`numInputs` is read from what a reader enters: while that isn't a whole number from 1 to {LIVE_INPUTS_MOST}, the function takes no inputs, and an evaluation of it is a blank"
            ),
            &meanwhile_args("numInputs", Meanwhile::Blank),
        );
    }
    // A slider that gives only numbers gives no slope that isn't one.
    if ctx.position_reads_an_input(Some("throughSlopes")) {
        ctx.info_at_attribute(
            Some("throughSlopes"),
            "cells-setting-default",
            "`throughSlopes` is read from what a reader enters: while a slope there is no number, it is as if it weren't given",
            &meanwhile_args("throughSlopes", Meanwhile::Unwritten),
        );
    }
    for name in ["xScale", "yScale"] {
        ctx.info_if_reader_decides(
            name,
            Meanwhile::Default("1"),
            &format!(
                "`{name}` is read from what a reader enters: while that is no number, 1 is used"
            ),
        );
    }
}

/// A math cell `expr` and, as a curve, its samples over the x-range of
/// the graph it sits in, else [-10, 10], cut to its domain. Its formula
/// binds its variables: an evaluation inlined in it brings no free symbol
/// they would capture (ADR 0088).
fn plan(ctx: &mut PlanCtx<'_, '_>, &differentiated: &Differentiated) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    info_settings_from_input(ctx);
    // A derivative's attributes are no `<function>`'s: made without them,
    // as ones nothing reads (`types::ONE_TAGS_ATTRS`, which keeps them
    // out of its export).
    if differentiated == Differentiated::No {
        // A point it goes through read from what a reader enters
        // (DIAGNOSTICS-2.9, #5180).
        for name in ["through", "minima", "maxima", "extrema"] {
            crate::components::geometry::info_if_position_from_input(ctx, Some(name));
        }
        // Points at one x make no function (function.same-x, #5193).
        diagnose_one_x(ctx, None, &attrs)?;
        for (attr, written) in [
            ("derivVariables", &attrs.derivVariables),
            ("derivVariable", &attrs.derivVariable),
        ] {
            if !written.is_empty() {
                ctx.error_not_boxing(&Error::UnsupportedAttribute {
                    tag: ctx.component_type().tag().into(),
                    attr: attr.into(),
                });
            }
        }
    } else {
        // What makes a function from points says what a function is, which
        // what a derivative is of says already (ATTRIBUTES-2.5).
        for attr in FROM_POINTS {
            if ctx.written_attr_nodes(attr).is_some() {
                ctx.error_not_boxing(&Error::UnsupportedAttribute {
                    tag: ctx.component_type().tag().into(),
                    attr: attr.into(),
                });
            }
        }
    }
    let binds = formula_binds(&attrs);
    let was = ctx.set_formula_binds(Some(binds));
    // A function's formula is one value: a list outside brackets in it is
    // a type mismatch, a blank there (LISTS-1.7, #5208).
    let planned = match differentiated {
        Differentiated::No => ctx.reading_one_value(|ctx| plan_formula(ctx, differentiated)),
        _ => plan_formula(ctx, differentiated),
    };
    ctx.set_formula_binds(was);
    planned
}

/// The attributes that make a function from points.
const FROM_POINTS: [&str; 5] = ["through", "throughSlopes", "minima", "maxima", "extrema"];

/// The names a function's formula binds: its variables as written, the
/// current core's defaults (`x`, `y`, `z`) when it writes none, and
/// `None` when a reference gives them.
pub(crate) fn formula_binds(attrs: &Attrs) -> Option<Vec<String>> {
    let pieces = if attrs.variables.is_empty() {
        &attrs.variable
    } else {
        &attrs.variables
    };
    if pieces.is_empty() {
        return Some(vec!["x".into(), "y".into(), "z".into()]);
    }
    let mut names = Vec::new();
    for piece in pieces {
        let ListPiece::Text(text) = piece else {
            return None;
        };
        names.extend(
            text.split(|c: char| c.is_whitespace() || c == ',')
                .filter(|v| !v.is_empty())
                .map(str::to_string),
        );
    }
    Some(names)
}

/// A derivative of a function whose own `variables` (or `variable`),
/// `written`, leave out some of the function's, which are constants in it:
/// a warning at the derivative that names them, or an info where a value a
/// reader can change gives one (derivative.variables, #4859). None with
/// as many or more, for a copy or an extend that writes none of its own,
/// or where one written is no variable, which is an error.
fn diagnose_left_out_variables(
    ctx: &mut PlanCtx<'_, '_>,
    attrs: &Attrs,
    nodes: &[crate::dast::NodeId],
    written: &[Option<Variable>],
) -> Result<()> {
    let (name, pieces) = match attrs.variables.is_empty() {
        true => ("variable", &attrs.variable),
        false => ("variables", &attrs.variables),
    };
    let Some(source) = ctx.written_attr_source(name) else {
        return Ok(());
    };
    let Some(names) = inherited_variables(ctx, nodes)? else {
        return Ok(());
    };
    if written.is_empty()
        || written.len() >= names.len()
        || ctx.written_attr_nodes("numInputs").is_some()
    {
        return Ok(());
    }
    // Each as it is written, or starts as: one given by a reference to
    // what isn't known here is told of by the reference.
    let mut given: Vec<String> = Vec::new();
    for v in written {
        let Some(v) = v else { return Ok(()) };
        given.extend(v.name.clone());
    }
    for piece in pieces {
        if let ListPiece::Reference(p) = piece {
            given.push(match ctx.starts_as(*p) {
                Some(text) if is_variable_name(text.trim()) => text.trim().to_string(),
                Some(_) => return Ok(()),
                None => ctx.ref_shown(*p),
            });
        }
    }
    let quoted = |names: &[String]| -> Vec<String> {
        names.iter().map(|name| format!("`{name}`")).collect()
    };
    let left_out: Vec<String> = (names.iter())
        .filter(|name| !given.contains(name))
        .cloned()
        .collect();
    let Some(first) = given.first().filter(|_| !left_out.is_empty()) else {
        return Ok(());
    };
    let suggest = match attrs.derivVariables.is_empty() && attrs.derivVariable.is_empty() {
        true => "derivVariable",
        false => "leaveOut",
    };
    let attribute = format!("{name}=\"{}\"", source.trim());
    let (kept, dropped) = (quoted(&given), quoted(&left_out));
    let message = format!(
        "`{attribute}` makes this derivative a function of {} alone, dropping {}.",
        kept.join(" and "),
        dropped.join(" and ")
    );
    let args = [
        ("attribute", attribute),
        ("suggest", suggest.to_string()),
        ("first", first.clone()),
        ("name", name.to_string()),
    ];
    let lists = vec![("kept", kept), ("dropped", dropped)];
    if ctx.attr_reads_an_input(name) {
        ctx.info_listing("doenet-w0251", &message, &args, lists);
    } else {
        ctx.warn_listing(None, "doenet-w0251", &message, &args, lists);
    }
    Ok(())
}

/// What shows of a function's formula that applies another function, its
/// `evalExpr`.
fn unapplied() -> Wire {
    Wire::computed(OpSpec::Sym(SymKind::Unapplied), vec![Props::PORTS.evalExpr])
}

/// Have each evaluation in the formula `toks` read as it applies its
/// function ([`formula_math`]); whether there is one.
///
/// One in a `<math>` the formula holds (`<math>$$f(x)+1</math>`), which sets
/// nothing of its own, is too, the math's own text in its place, in
/// parentheses (function.domain, #4843).
pub(crate) fn read_as_applied(ctx: &mut PlanCtx<'_, '_>, toks: &mut Vec<Token>) -> Result<bool> {
    let mut any = false;
    let mut i = 0;
    while i < toks.len() {
        if let Token::Cell(p) = toks[i]
            && let Some(nodes) = ctx.ref_plain_math(p)
        {
            let (mut own, _) = ctx.math_tokens(&nodes)?;
            if read_as_applied(ctx, &mut own)? {
                own.insert(0, Token::LParen);
                own.push(Token::RParen);
                let n = own.len();
                toks.splice(i..=i, own);
                any = true;
                i += n;
                continue;
            }
        }
        i += 1;
    }
    for tok in toks {
        if let Token::Cell(p) = tok
            && ctx.ref_prop_name(*p).is_none()
            && ctx
                .reference_type(*p)?
                .is_some_and(|ty| ty.tag() == "evaluate")
        {
            *p = ctx.with_prop(*p, "applied")?;
            any = true;
        }
    }
    Ok(any)
}

/// Whether formula `toks` is an ODE system's solution alone
/// (`extend="$ode.numericalSolution"`, ADR 0118), which is evaluated as an
/// interpolated function is, numerically.
pub(crate) fn is_ode_solution(ctx: &PlanCtx<'_, '_>, toks: &[Token]) -> bool {
    matches!(toks, [Token::Cell(p)]
        if ctx.ref_prop_name(*p).is_some_and(|prop| prop.starts_with("numericalSolution")))
}

/// A function's formula `nodes`: an evaluation in it that is not inlined
/// (ADR 0088) read as it applies its function (`applied`), so one of a
/// function with no formula, at the formula's variable, has its value
/// wherever the formula is evaluated. With it, whether it has such an
/// evaluation.
fn formula_math(
    ctx: &mut PlanCtx<'_, '_>,
    nodes: &[crate::dast::NodeId],
    mt: &MathText,
) -> Result<(crate::compile::api::ExprId, bool)> {
    if !mt.tokens().iter().any(|t| matches!(t, Token::Cell(_))) {
        return Ok((ctx.sym_math(nodes, mt)?, false));
    }
    let (mut toks, _) = ctx.math_tokens(nodes)?;
    // An ODE system's solution has no formula to show either.
    if is_ode_solution(ctx, &toks) {
        return Ok((ctx.sym_math(nodes, mt)?, true));
    }
    let any = read_as_applied(ctx, &mut toks)?;
    let id = if any {
        ctx.sym_tokens_id(&toks)?
    } else {
        ctx.sym_math(nodes, mt)?
    };
    Ok((id, any))
}

/// The `xScale` or the `yScale` `given` (its attribute and what it is given):
/// 1 while that is no number (function.interpolated-shape, #5837); where none
/// is, `otherwise`, else 1.
fn scale(
    wiring: &mut ElemWiring,
    (a, given, otherwise): (crate::compile::ir::Attr, Option<Source>, Option<Source>),
) -> Wire {
    match Wire::attr(a, given) {
        Some(given) => {
            let given = wiring.hidden_wire(given);
            Source::computed_k(OpSpec::NanTo, given, 1.0).into()
        }
        None => otherwise.map_or_else(|| Wire::constant(1.0), Wire::from),
    }
}

/// [`plan`], once its formula's bindings are said.
fn plan_formula(ctx: &mut PlanCtx<'_, '_>, differentiated: Differentiated) -> Result<ElemWiring> {
    let component_type = ctx.component_type();
    let attrs = Attrs::of(ctx.record());
    let nodes = attrs.children.clone().unwrap_or_default();
    let at = Props::PORTS;
    let mt = ctx.formula_text(&nodes)?;
    let is_function = differentiated == Differentiated::No;
    // A function made from a function seeks its extrema as far as that one
    // does (#5349).
    let named = match attrs.xscale {
        None if is_function && !ctx.extends() => scale_named(ctx, &nodes)?,
        _ => None,
    };
    let scales = [
        (attr::xscale, attrs.xscale.clone(), named),
        (attr::yscale, attrs.yscale.clone(), None),
    ];
    // Given by points it passes through, maxima, minima or extrema: a
    // spline (ADR 0061).
    if is_function && is_interpolated(&attrs) {
        warn_formula_ignored(ctx, None, &attrs, &ctx.content_nodes_of(None));
        let mut wiring = ElemWiring::with_list(component_type, 1);
        let [xscale, yscale] = scales.map(|given| scale(&mut wiring, given));
        return plan_interpolated(ctx, wiring, attrs, xscale, yscale);
    }
    let domain_ports = [
        at.domainMin,
        at.domainMax,
        at.domainMinClosed,
        at.domainMaxClosed,
    ];
    let mut written = written_variables(ctx, &attrs)?;
    // Written in a curve, one that names none is in the variable the curve
    // gives its functions, as one with no name is (#5263).
    if written.is_empty()
        && !ctx.extends()
        && let Some(name) = ctx.variable_from_curve()
        && is_variable_name(&name)
    {
        written.push(Some(Variable::symbol(ctx, &name)));
    }
    // A derivative of a function of several variables that writes none
    // takes that function's, in their order, and is its formula's
    // derivative in them (#2998).
    let inherited = !is_function
        && written.is_empty()
        && match inherited_variables(ctx, &nodes)? {
            Some(names) if names.len() > 1 => {
                written = names
                    .iter()
                    .map(|name| Some(Variable::symbol(ctx, name)))
                    .collect();
                true
            }
            _ => false,
        };
    if !is_function && !inherited {
        diagnose_left_out_variables(ctx, &attrs, &nodes, &written)?;
    }
    // A function made of another takes its variables, in their order, where
    // either has several: those it adds come after them, and those it leaves
    // out are constants (function.from-function, #5206).
    let mut source_inputs = None;
    if is_function && let Some(names) = inherited_variables(ctx, &nodes)? {
        let count = ctx.attr_ref_written("numInputs").is_none();
        let given = attrs.numInputs.clone().ok().filter(|n| count && *n >= 1.0);
        source_inputs = Some(names.len());
        if written.is_empty() && (names.len() > 1 || given.is_some_and(|n| n > 1.0)) {
            written = (names.iter())
                .map(|name| Some(Variable::symbol(ctx, name)))
                .collect();
        }
    }
    // Of a function (`<function>$f</function>`, its derivative), evaluated
    // as that one is; in a variable it writes itself, by its formula.
    let of_evaluated = if written.iter().any(Option::is_some) {
        None
    } else {
        evaluated_as(ctx, &nodes)?
    };
    let numerically = of_evaluated.as_ref().is_some_and(|e| e.numerically);
    // Sampled and searched through what it is evaluated by.
    // Its formula, one that applies another function (`$$h(x)+1`) read as it
    // does: `evalExpr` holds it, and `expr` what of it shows.
    let applying = if is_function && of_evaluated.is_none() {
        let (id, applies) = formula_math(ctx, &nodes, &mt)?;
        applies.then(|| Source::sym_expr(id, Post::None))
    } else {
        None
    };
    // In a variable written, or beside more of them, what the other function
    // is evaluated by, where that is pieces, is its own in that variable
    // (#5204).
    let of_pieces = match is_function && written.iter().any(Option::is_some) {
        true => match ctx.math_tokens(&nodes)?.0[..] {
            [Token::Cell(p)] => evaluated_named(ctx, p)?,
            _ => None,
        },
        false => None,
    };
    let eval_port = if of_evaluated.is_some() || of_pieces.is_some() || applying.is_some() {
        at.evalExpr
    } else {
        at.expr
    };
    // A derivative's variables of differentiation as written, and the
    // function it is of, if any (else of its formula).
    let deriv = if is_function {
        Vec::new()
    } else {
        deriv_variables(ctx, &attrs)?
    };
    let of_function = if is_function || inherited {
        None
    } else {
        referenced_function(ctx, &nodes)?
    };
    let of_formula = !is_function && of_function.is_none();
    // A formula's derivative with no variables written is in those it
    // differentiates by, each once, as the current core's.
    // A count a value gives, which a reader may change (#5383): planned at
    // the count it has at load where that is known, its ports following it.
    let live = if is_function { live_count(ctx)? } else { None };
    let live_written = live.as_ref().map(|_| written.clone());
    let n = match &live {
        Some(_) => attrs
            .numInputs
            .clone()
            .ok()
            .map(crate::program::js_round)
            .filter(|n| (1.0..=LIVE_INPUTS_MOST as f64).contains(n))
            // Not known, at as many as it writes intervals of its domain.
            .map_or(
                written
                    .len()
                    .max(intervals_written(ctx, attrs.domain.as_deref())?),
                |n| n as usize,
            ),
        None if of_formula && written.is_empty() && !deriv.is_empty() => {
            num_inputs(ctx, &attrs, distinct(&deriv).len())?
        }
        None => num_inputs(ctx, &attrs, written.len())?,
    };
    // More variables named than it has inputs (function.several-inputs).
    if is_function
        && live.is_none()
        && written.len() > n
        && ctx.written_attr_nodes("variables").is_some()
    {
        let has = match n {
            1 => "1 input, the first".to_string(),
            n => format!("{n} inputs, the first {n}"),
        };
        ctx.warn_at_attribute(
            "variables",
            "cells-function-variables-past-inputs",
            &format!(
                "This `<function>` has {has} of its `variables`, and the others are constants in it. Write a larger `numInputs`, or leave the others out of `variables`."
            ),
            &[("inputs", n.to_string())],
        );
    }
    // Its one `variables` a list a reference names, where no count is
    // written: as many inputs as that holds, which may change (#5835).
    let listed = match (&written[..], &live) {
        (
            [
                Some(Variable {
                    name: None, wire, ..
                }),
            ],
            None,
        ) if is_function && attrs.numInputs.clone().is_ok_and(f64::is_nan) => Some(wire.clone()),
        _ => None,
    };
    let outputs = if is_function {
        let toks = ctx.math_tokens(&nodes)?.0;
        num_outputs(ctx, &attrs, &toks)?
    } else {
        Outputs {
            planned: 1,
            live: false,
        }
    };
    let (m, outputs_live) = (outputs.planned, outputs.live);
    // Its `variables`, one entry each (#5184): as many as it takes where
    // it is no curve, below, else its one variable.
    let several = (is_function || of_formula) && (n > 1 || m > 1);
    let mut wiring = ElemWiring::with_list(component_type, if several { n } else { 1 });
    let [xscale, yscale] = scales.map(|given| scale(&mut wiring, given));
    let f = one_piece(&mut wiring, eval_port, at.variable, domain_ports);
    let search = if numerically {
        Pieces::Piecewise
    } else {
        Pieces::One
    };
    let extrema = plan_extrema(&mut wiring, at.xscale, f, search);
    // What a derivative differentiates by, as its `derivVariables` reads.
    let mut deriv_expr = if is_function {
        Wire::absent()
    } else if deriv.is_empty() {
        Wire::own(at.variable)
    } else {
        variables_expr(ctx, &deriv, at.variable)
    };
    // A formula's derivative: by each variable of differentiation in
    // turn (`derivVariables`), else by its first variable.
    let formula_derivative = if of_formula {
        let written = if written.is_empty() {
            distinct(&deriv).into_iter().map(Some).collect()
        } else {
            written.clone()
        };
        let vars = n_variables(ctx, written, n);
        let by = if deriv.is_empty() {
            vec![vars[0].clone()]
        } else {
            deriv.clone()
        };
        let (id, applies) = formula_math(ctx, &nodes, &mt)?;
        let of = wiring.hidden(Source::sym_expr(id, Post::None));
        // Of what shows: a function with no formula has no derivative.
        let of = match applies {
            true => wiring.hidden(Source::computed(OpSpec::Sym(SymKind::Unapplied), vec![of])),
            false => of,
        };
        if deriv.is_empty() {
            deriv_expr = Wire::own(at.variable);
        }
        Some((differentiate(&mut wiring, of, &by), vars))
    } else {
        None
    };
    // While a conditional in it shows nothing, it is the function 0, as one
    // with nothing written (CHOICES-1.5, #5205).
    let shown = match is_function {
        true => match ctx.math_tokens(&nodes)?.0[..] {
            [Token::Cell(p)] if ctx.names_a_conditional_without_else(p) => Some(p),
            // Of what its case holds, read through it.
            [Token::Cell(p)] => ctx.may_show_none(p),
            _ => None,
        },
        false => None,
    };
    if several {
        // Not a curve: a function of several variables, or one returning
        // a tuple, is its formula in its variables, evaluated symbolically
        // or numerically by the one instruction its evaluations read
        // (ADR 0081), whose result is math either way, and iterated
        // (`plan_function_iterates` reads its text). Its domain is the
        // whole space.
        let live_port = live.clone().map(|count| wiring.hidden(count));
        let gated = match (live_port, attrs.domain.as_deref()) {
            (Some(k), Some(nodes)) => live_domains(ctx, &mut wiring, nodes, n, k)?,
            _ => None,
        };
        let domains = match gated {
            Some(domains) => domains,
            None => match (&attrs.domain, source_inputs) {
                (None, Some(of)) => shared_domains(ctx, &mut wiring, &nodes, of, n)?,
                _ => plan_domains(ctx, &mut wiring, attrs.domain.as_deref(), n)?.0,
            },
        };
        let mut ports = Vec::with_capacity(4 * n);
        for d in &domains[1..] {
            for w in d.clone() {
                ports.push(wiring.hidden_wire(w));
            }
        }
        let [d0, d1, d2, d3] = domains[0].clone();
        let mut all = vec![
            at.domainMin,
            at.domainMax,
            at.domainMinClosed,
            at.domainMaxClosed,
        ];
        all.extend(ports);
        let mut ev = Evaluates::of(&attrs, attrs.may_be_symbolic(), at.expr, n, m);
        if let Some(post) = live_substitute_post(ctx, &mut wiring, &attrs) {
            ev.substitute_post = post;
        }
        ev.symbolic_expr = Wire::own(at.expr);
        if outputs_live {
            ev.num_outputs = Wire::computed(OpSpec::Sym(SymKind::CoordCount), vec![eval_port]);
        }
        if let Some((_, parts, of)) = of_pieces.clone() {
            ev.eval_expr = pieces_in(&mut wiring, of.eval, parts.variable);
        }
        let applies = applying.is_some();
        let (expr, mut vars) = match (formula_derivative, applying) {
            (Some((expr, vars)), _) => (expr, vars),
            (None, Some(applying)) => {
                ev.eval_expr = applying.into();
                (unapplied(), n_variables(ctx, written, n))
            }
            // With nothing written, the function 0 (function.formula).
            (None, None) if nodes.is_empty() => (zero_formula(), n_variables(ctx, written, n)),
            (None, None) => {
                let id = ctx.sym_math(&nodes, &mt)?;
                let vars = n_variables(ctx, written, n);
                (Source::sym_expr(id, Post::None).into(), vars)
            }
        };
        let expr = match shown {
            Some(c) => {
                let shown = wiring.hidden(Source::reference(ctx.with_prop(c, "choice")?));
                let own = std::mem::replace(&mut ev.eval_expr, Wire::absent());
                ev.eval_expr = while_shown(&mut wiring, shown, own, Wire::own(at.expr));
                while_shown(&mut wiring, shown, expr, zero_formula())
            }
            None => expr,
        };
        // One variable and a pair, written as one (`(t^2, t)`): drawn as
        // the parametric curve of its entries, over -10 to 10 on its
        // domain, as the current core's (#5257).
        let pair = match is_function && n == 1 && m == 2 && !applies {
            true if !is_interpolated(&attrs) => {
                let (toks, _) = ctx.math_tokens(&nodes)?;
                match vector_entries(&toks).filter(|e| e.len() == 2) {
                    Some(entries) => {
                        let mut samples = Vec::with_capacity(2);
                        for entry in entries {
                            let expr = ctx.sym_tokens(&entry)?;
                            let expr = wiring.hidden(expr);
                            let mut inputs = vec![
                                wiring.hidden(Source::constant(-10.0)),
                                wiring.hidden(Source::constant(10.0)),
                            ];
                            for w in whole_line() {
                                inputs.push(wiring.hidden_wire(w));
                            }
                            inputs.extend([
                                expr,
                                at.variable,
                                at.domainMin,
                                at.domainMax,
                                at.domainMinClosed,
                                at.domainMaxClosed,
                            ]);
                            samples
                                .push(Wire::computed(OpSpec::Sym(SymKind::SampleFunction), inputs));
                        }
                        let ys = samples.pop();
                        samples.pop().zip(ys)
                    }
                    None => None,
                }
            }
            _ => None,
        };
        let mut variables = variables_expr(ctx, &vars, at.variable);
        if let (Some(count), Some(written)) = (live_port, live_written.clone()) {
            let (num, vars) = live_inputs(ctx, &mut wiring, count, written);
            (ev.num_inputs, variables) = (num, vars);
        }
        if let Some(list) = listed.clone() {
            ev.num_inputs = variables_held(&mut wiring, list);
        }
        wiring.set_sequence("variables", vars.iter().map(|v| v.wire.clone()).collect());
        let domain = match live_port.filter(|_| ctx.reads_prop("domain")) {
            Some(_) => live_domain(&mut wiring, at.numInputs, &all),
            None => domain_of(all.clone()),
        };
        wiring.set_planned(Planned {
            expr,
            variable: vars.remove(0).wire,
            domainMin: d0,
            domainMax: d1,
            domainMinClosed: d2,
            domainMaxClosed: d3,
            xmin: Wire::constant(-10.0),
            xmax: Wire::constant(10.0),
            curve: Wire::constant(0.0),
            parametric: Wire::constant(if pair.is_some() { 1.0 } else { 0.0 }),
            samplesX: pair
                .as_ref()
                .map_or_else(Wire::absent, |(xs, _)| xs.clone()),
            samples: pair.map_or_else(Wire::absent, |(_, ys)| ys),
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
            yscale,
            pieces: Wire::absent(),
            splineKnots: Wire::absent(),
            splineCoefficients: Wire::absent(),
            derivVariablesExpr: deriv_expr.clone(),
            symbolic: ev.symbolic,
            symbolicExpr: ev.symbolic_expr,
            substitutePost: ev.substitute_post,
            evalExpr: ev.eval_expr,
            numInputs: ev.num_inputs,
            numOutputs: ev.num_outputs,
            variablesExpr: variables,
            multiExpr: Wire::own(at.expr),
            domain,
            domainsExpr: domains_expr(all),
        });
        return Ok(wiring);
    }
    let (mut expr, mut parts) = if is_function {
        let wrote_variable = written.iter().any(Option::is_some);
        // Its children one function (`<function>$f</function>`): in that
        // function's variable and on its domain, unless it writes its own.
        let (of_expr, of) = match referenced_function(ctx, &nodes)? {
            Some((expr, parts)) => (Some(expr), Some(parts)),
            None => (None, None),
        };
        let var = n_variables(ctx, written, 1).remove(0);
        let (domain, has_domain) = plan_domain(ctx, &mut wiring, attrs.domain.as_deref())?;
        let parts = match of {
            Some(of) => FunctionParts {
                plain: false,
                variable: if wrote_variable {
                    var.wire
                } else {
                    of.variable
                },
                domain: if has_domain { domain } else { of.domain },
            },
            None => FunctionParts {
                plain: var.name.as_deref() == Some("x") && !has_domain,
                variable: var.wire,
                domain,
            },
        };
        // No formula written: 0, as the current core's default, state as
        // its essential formula is.
        let expr = if nodes.is_empty() {
            zero_formula()
        } else if numerically {
            // Of a function evaluated numerically: its formula, in its own
            // variable, which for a piecewise function is its cases and for
            // an interpolated one none (#5209).
            match of_expr {
                Some(expr) if !wrote_variable => Wire::from(expr),
                _ => Wire::missing(),
            }
        } else if applying.is_some() {
            unapplied()
        } else {
            Wire::from(Source::sym_expr(ctx.sym_math(&nodes, &mt)?, Post::None))
        };
        (expr, parts)
    } else {
        match (of_function, formula_derivative) {
            // A function's derivative: in its variable, or the one its
            // `variables` writes, on its domain.
            (Some((f, parts)), _) => {
                let f = wiring.hidden(f);
                let wrote = written.iter().any(Option::is_some);
                let variable = if wrote {
                    n_variables(ctx, written, 1).remove(0).wire
                } else {
                    parts.variable
                };
                let expr = if numerically {
                    Wire::missing()
                } else if deriv.is_empty() {
                    Wire::computed(OpSpec::Sym(SymKind::DerivativeBy), vec![f, at.variable])
                } else {
                    differentiate(&mut wiring, f, &deriv)
                };
                (expr, FunctionParts { variable, ..parts })
            }
            // A formula's, in its one variable, on the whole line.
            (None, Some((expr, mut vars))) => {
                let var = vars.remove(0);
                let plain = var.name.as_deref() == Some("x");
                (
                    expr,
                    FunctionParts {
                        variable: var.wire,
                        domain: whole_line(),
                        plain,
                    },
                )
            }
            (None, None) => unreachable!("a derivative is of a function or of its formula"),
        }
    };
    // A derivative's own `domain` stands for its function's.
    if !is_function {
        let (domain, given) = plan_domain(ctx, &mut wiring, attrs.domain.as_deref())?;
        if given {
            parts.domain = domain;
            parts.plain = false;
        }
    }
    let shown = match shown {
        Some(c) => Some(wiring.hidden(Source::reference(ctx.with_prop(c, "choice")?))),
        None => None,
    };
    if let Some(shown) = shown {
        expr = while_shown(&mut wiring, shown, expr, zero_formula());
        let x = Variable::symbol(ctx, "x").wire;
        parts.variable = while_shown(&mut wiring, shown, parts.variable, x);
        for (d, line) in parts.domain.iter_mut().zip(whole_line()) {
            *d = while_shown(&mut wiring, shown, d.clone(), line);
        }
    }
    let [xmin, xmax, samples] = function_curve(
        ctx,
        &mut wiring,
        parts.plain,
        [eval_port, at.variable],
        domain_ports,
        [at.xmin, at.xmax],
    );
    let [d0, d1, d2, d3] = parts.domain;
    let symbolic = attrs.may_be_symbolic()
        && !(applying.is_some() && {
            let (toks, _) = ctx.math_tokens(&nodes)?;
            is_ode_solution(ctx, &toks)
        });
    let mut ev = Evaluates::of(&attrs, symbolic, at.expr, 1, 1);
    if let Some(post) = live_substitute_post(ctx, &mut wiring, &attrs) {
        ev.substitute_post = post;
    }
    if outputs_live {
        ev.num_outputs = Wire::computed(OpSpec::Sym(SymKind::CoordCount), vec![eval_port]);
    }
    if let Some(applying) = applying {
        ev.eval_expr = applying.into();
        // One evaluated numerically may be a tuple, as what it applies may
        // give one: its value is math, a number or not (#5834).
        if !attrs.may_be_symbolic() {
            ev.symbolic_expr = Wire::own(at.expr);
        }
    }
    let mut spline = [Wire::absent(), Wire::absent()];
    if let Some((_, parts, of)) = of_pieces {
        ev.eval_expr = pieces_in(&mut wiring, of.eval, parts.variable);
        if symbolic {
            let by = wiring.hidden_wire(of.symbolic_expr);
            let none = wiring.hidden_wire(Wire::absent());
            ev.symbolic_expr = Source::held_by(by, at.expr, none).into();
        }
        if let Some(of) = of.spline {
            spline = of.map(Wire::from);
        }
    }
    if let Some(of) = of_evaluated {
        // Its `symbolic` is that function's unless it writes its own, as
        // the current core's.
        if attrs.may_be_symbolic() {
            ev.symbolic_expr = of.symbolic_expr;
            if attrs.symbolic.is_none()
                && let Some(symbolic) = of.symbolic
            {
                ev.symbolic = symbolic.into();
            }
        }
        if is_function && let Some(of) = of.spline {
            spline = of.map(Wire::from);
        }
        ev.eval_expr = if is_function {
            of.eval.into()
        } else if numerically {
            // The current core has no derivative of a function that is not
            // symbolic.
            Wire::absent()
        } else {
            let of = wiring.hidden(of.eval);
            if deriv.is_empty() {
                Wire::computed(OpSpec::Sym(SymKind::DerivativeBy), vec![of, at.variable])
            } else {
                differentiate(&mut wiring, of, &deriv)
            }
        };
    }
    if let Some(shown) = shown {
        let own = std::mem::replace(&mut ev.eval_expr, Wire::absent());
        ev.eval_expr = while_shown(&mut wiring, shown, own, Wire::own(at.expr));
        let symbolic = std::mem::replace(&mut ev.symbolic, Wire::absent());
        ev.symbolic = while_shown(&mut wiring, shown, symbolic, Wire::constant(1.0));
        let by = std::mem::replace(&mut ev.symbolic_expr, Wire::absent());
        ev.symbolic_expr = while_shown(&mut wiring, shown, by, Wire::own(at.expr));
    }
    let [knots, coefficients] = spline;
    wiring.set_sequence("variables", vec![Wire::own(at.variable)]);
    let mut single_variables = Wire::own(at.variable);
    let own_domain = [
        at.domainMin,
        at.domainMax,
        at.domainMinClosed,
        at.domainMaxClosed,
    ];
    let domain = match live.is_some() && ctx.reads_prop("domain") {
        true => live_domain(&mut wiring, at.numInputs, &own_domain),
        false => domain_of(own_domain.to_vec()),
    };
    if let (Some(count), Some(written)) = (live, live_written) {
        let count = wiring.hidden(count);
        let (num, vars) = live_inputs(ctx, &mut wiring, count, written);
        (ev.num_inputs, single_variables) = (num, vars);
    }
    if let Some(list) = listed {
        ev.num_inputs = variables_held(&mut wiring, list);
    }
    wiring.set_planned(Planned {
        expr,
        variable: parts.variable,
        domainMin: d0,
        domainMax: d1,
        domainMinClosed: d2,
        domainMaxClosed: d3,
        xmin,
        xmax,
        curve: Wire::constant(1.0),
        parametric: Wire::constant(0.0),
        samplesX: Wire::absent(),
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
        yscale,
        pieces: Wire::absent(),
        splineKnots: knots,
        splineCoefficients: coefficients,
        derivVariablesExpr: deriv_expr,
        symbolic: ev.symbolic,
        symbolicExpr: ev.symbolic_expr,
        substitutePost: ev.substitute_post,
        evalExpr: ev.eval_expr,
        numInputs: ev.num_inputs,
        numOutputs: ev.num_outputs,
        variablesExpr: single_variables,
        multiExpr: Wire::absent(),
        domain,
        domainsExpr: Wire::absent(),
    });
    Ok(wiring)
}

/// How the `x` of a point a function is given is set.
#[derive(Clone, Copy)]
enum GivenX {
    /// Written, for good.
    Fixed(f64),
    /// A coordinate read from reference `p`.
    Coord(RefId),
    /// A point named whole, as a reader can set its `x`.
    Point(crate::components::XSet),
    /// Not known at compile.
    Unknown,
}

/// The `x` of each point attribute nodes `nodes` give, as written.
fn given_xs(ctx: &mut PlanCtx<'_, '_>, nodes: &[crate::dast::NodeId]) -> Result<Vec<GivenX>> {
    let (toks, _) = ctx.math_tokens(nodes)?;
    let mut out = Vec::new();
    let mut i = 0;
    while i < toks.len() {
        match &toks[i] {
            Token::Cell(p) => {
                let p = *p;
                out.push(GivenX::Point(ctx.reader_sets_x(p, true, |_| true)));
                i += 1;
            }
            Token::LParen => {
                // Its first coordinate, up to the comma at its own depth.
                let mut depth = 0;
                let mut first = Vec::new();
                let mut in_first = true;
                while i < toks.len() {
                    match &toks[i] {
                        Token::LParen => depth += 1,
                        Token::RParen => depth -= 1,
                        Token::Comma if depth == 1 => in_first = false,
                        t if in_first && depth == 1 => first.push(t.clone()),
                        _ => {}
                    }
                    i += 1;
                    if depth == 0 {
                        break;
                    }
                }
                out.push(match first[..] {
                    [Token::Num(v)] => GivenX::Fixed(v),
                    [Token::Op('-'), Token::Num(v)] => GivenX::Fixed(-v),
                    [Token::Cell(p)] => GivenX::Coord(p),
                    _ => GivenX::Unknown,
                });
            }
            _ => i += 1,
        }
    }
    Ok(out)
}

/// Points a function is given at one `x` make no function: it is a blank
/// everywhere (function.interpolated). Written so, for good, a warning, at
/// the attribute that holds both, else at the function; where a reader
/// can bring them to one `x`, by typing, a slider, a button or a grid, or
/// they are at one `x` at load and a drag can part them, an info at load
/// (function.same-x, DIAGNOSTICS-2.9, #5193). Points only free drags could
/// bring together have none.
pub(crate) fn diagnose_one_x(
    ctx: &mut PlanCtx<'_, '_>,
    member: Option<crate::dast::NodeId>,
    attrs: &Attrs,
) -> Result<()> {
    use crate::components::XSet;
    let mut points: Vec<(&'static str, GivenX)> = Vec::new();
    for (nodes, kind) in given_kinds(attrs) {
        let Some(nodes) = nodes else { continue };
        let name = match kind {
            Kind::Maximum => "maxima",
            Kind::Minimum => "minima",
            Kind::Extremum => "extrema",
            Kind::Point => "through",
        };
        for x in given_xs(ctx, nodes)? {
            points.push((name, x));
        }
    }
    // Where each pair is decided: a warning, an info, or none.
    let mut warned: Option<Option<&str>> = None;
    let mut told: Option<Option<&str>> = None;
    let place = |a: &'static str, b: &'static str| (a == b).then_some(a);
    for i in 0..points.len() {
        for j in i + 1..points.len() {
            let ((a, x), (b, y)) = (points[i], points[j]);
            let at = place(a, b);
            let load = |x: GivenX| match x {
                GivenX::Fixed(v) | GivenX::Point(XSet::Drag(v)) => Some(v),
                _ => None,
            };
            let exact = |ctx: &mut PlanCtx<'_, '_>, x: GivenX, other: Option<f64>| match x {
                GivenX::Point(XSet::Exact) => true,
                GivenX::Coord(p) => {
                    let set = ctx.reader_sets_x(p, false, |v| Some(v) != other);
                    set == XSet::Exact
                }
                _ => false,
            };
            match (x, y) {
                (GivenX::Fixed(u), GivenX::Fixed(v)) if u == v => {
                    warned.get_or_insert(at);
                }
                _ if load(x).is_some() && load(x) == load(y) => {
                    told.get_or_insert(at);
                }
                _ if exact(ctx, x, load(y)) || exact(ctx, y, load(x)) => {
                    told.get_or_insert(at);
                }
                _ => {}
            }
        }
    }
    if let Some(at) = warned {
        const CODE: &str = "cells-function-points-one-x";
        let message = "Two points this `<function>` is given have the same x, so no function passes through them: it is a blank.";
        match (member, at) {
            (Some(node), _) => {
                ctx.warn_at_attribute_of(node, at, CODE, message, &[]);
            }
            (None, Some(name)) => {
                ctx.warn_at_attribute(name, CODE, message, &[]);
            }
            (None, None) => {
                ctx.warn(CODE, message);
            }
        }
    } else if let Some(at) = told {
        let message = "A reader can bring two points this `<function>` is given to the same x: while they are there, no function passes through them, and it is a blank.";
        let code = "cells-function-points-may-meet";
        match member {
            Some(node) => ctx.info_at_attribute_of(node, at, code, message, &[]),
            None => ctx.info_at_attribute(at, code, message, &[]),
        }
    }
    Ok(())
}

/// The kinds of point an interpolated function is given, each by the
/// attribute that gives it, in the order the current core reads them.
fn given_kinds(attrs: &Attrs) -> [(Option<&[crate::dast::NodeId]>, Kind); 4] {
    [
        (attrs.maxima.as_deref(), Kind::Maximum),
        (attrs.minima.as_deref(), Kind::Minimum),
        (attrs.extrema.as_deref(), Kind::Extremum),
        (attrs.through.as_deref(), Kind::Point),
    ]
}

/// What is left of the points a function can hold, for the lists of a live
/// length to share.
struct Room {
    points: usize,
    /// How many tuples it is given, a point each.
    tuples: usize,
    /// How many references outside a tuple are still to be read.
    refs: usize,
    /// Whether a point may give one coordinate alone, as an extremum may.
    halves: bool,
}

/// A point an attribute gives, or a place in a list of a live length.
struct GivenAt {
    /// Its coordinates, `None` one not given.
    at: [Option<Port>; 2],
    /// What its code has besides its kind and what is given of it: whether
    /// there is no point at its place ([`interpolate::NO_POINT`]).
    besides: Option<Port>,
}

/// The points an attribute gives (ADR 0061): a reference to a point is
/// one, one to a list, a repeat or a collect of them each of its points,
/// and a tuple is one, `(x, y)`, `(x, )` without its value, `( , y)`
/// or `(y)` without its location; each coordinate an expression of its
/// own, evaluated. A coordinate not given is `None`. `room` is how many
/// points can still be read, and how many tuples and references are to come.
fn given_points(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    toks: &[Token],
    room: &mut Room,
) -> Result<GivenPoints> {
    let coord = |ctx: &mut PlanCtx<'_, '_>,
                 wiring: &mut ElemWiring,
                 toks: &[Token]|
     -> Result<Option<Port>> {
        if toks.is_empty() {
            return Ok(None);
        }
        let held = wiring.hidden(ctx.sym_tokens(toks)?);
        Ok(Some(wiring.hidden(Source::value_of(held, held))))
    };
    let mut points = Vec::new();
    let (mut others, mut spatial) = (false, false);
    let mut i = 0;
    while i < toks.len() {
        match &toks[i] {
            Token::Cell(p) => {
                let held = points.len();
                let most = room.points.saturating_sub(room.tuples) / room.refs.max(1);
                named_points(ctx, wiring, *p, most.max(1), &mut points)?;
                room.points = room.points.saturating_sub(points.len() - held);
                room.refs -= 1;
                i += 1;
            }
            Token::LParen => {
                let start = i;
                let mut depth = 0;
                while i < toks.len() {
                    match toks[i] {
                        Token::LParen => depth += 1,
                        Token::RParen => depth -= 1,
                        _ => {}
                    }
                    i += 1;
                    if depth == 0 {
                        break;
                    }
                }
                let group = &toks[start..i];
                let inner = &group[1..group.len().saturating_sub(1)];
                let entries = tuple_entries(group).unwrap_or_else(|| vec![inner.to_vec()]);
                // A point to go through has both (function.points-not-numbers).
                let given = entries.iter().any(|e| !e.is_empty())
                    && (room.halves || entries.len() == 1 || entries.iter().all(|e| !e.is_empty()));
                let numbers = given && !entries.iter().any(|e| holds_a_symbol(e));
                others |= !numbers || entries.len() > 3;
                spatial |= numbers && entries.len() == 3;
                let at = match &entries[..] {
                    // As if it weren't given, its place kept for its slope.
                    _ if !numbers => [None, None],
                    [y] => [None, coord(ctx, wiring, y)?],
                    [x, y] => [coord(ctx, wiring, x)?, coord(ctx, wiring, y)?],
                    // Its third coordinate is dropped (DIAGNOSTICS-2.1).
                    [x, y, _] => [coord(ctx, wiring, x)?, coord(ctx, wiring, y)?],
                    // No point of a function's graph: none of its
                    // coordinates given, which the spline leaves out.
                    _ => [None, None],
                };
                points.push(GivenAt { at, besides: None });
            }
            tok => {
                others |= matches!(tok, Token::Ident(_) | Token::Num(_));
                i += 1;
            }
        }
    }
    Ok(GivenPoints {
        points,
        others,
        spatial,
    })
}

/// The points an attribute gives.
struct GivenPoints {
    points: Vec<GivenAt>,
    /// Whether it has an entry that is no point whose coordinates are
    /// numbers (function.points-not-numbers).
    others: bool,
    /// Whether it writes a point of three coordinates.
    spatial: bool,
}

/// Whether math text `toks` that names nothing has a letter that is no
/// constant (`a`, `5a`), and so is no number.
fn holds_a_symbol(toks: &[Token]) -> bool {
    use crate::compile::ir::expr::{is_a_letter, spelled};
    let symbol = |t: &Token| matches!(t, Token::Ident(w) if is_a_letter(w));
    let capital = |t: &Token| matches!(t, Token::Ident(w) if is_a_letter(w) && w.len() == 1);
    toks.iter().any(symbol)
        && !toks.iter().any(|t| matches!(t, Token::Cell(_)))
        && (toks.iter().any(capital) || constant_math(&spelled(toks)).is_none())
}

/// The most points of a list of a live length read where the load finds no
/// more.
const LEAST_LIVE: usize = 8;

/// The points reference `p` gives, onto `points`: at most `most` of a list
/// whose length a value gives, which grows no longer
/// ([`ElemWiring::caps`]).
fn named_points(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    p: RefId,
    most: usize,
    points: &mut Vec<GivenAt>,
) -> Result<()> {
    let cap = ctx.live_cap_up_to(LEAST_LIVE.min(most), most);
    let (count, at): (Port, Vec<[Port; 2]>) = if ctx.names_points_as_math(p) {
        let list = (ctx.entry_math(&ListEntry::Ref(p))).expect("a reference is math");
        let list = wiring.hidden(Source::sym_expr(list, crate::program::Post::None));
        let count = wiring.hidden(Source::computed(
            OpSpec::Sym(SymKind::ListCount),
            vec![list],
        ));
        let at = (1..=cap)
            .map(|k| {
                let k = wiring.hidden(Source::constant(k as f64));
                let sym = |wiring: &mut ElemWiring, kind, inputs| {
                    wiring.hidden(Source::computed(OpSpec::Sym(kind), inputs))
                };
                let point = sym(wiring, SymKind::ListItem, vec![list, k]);
                [1.0, 2.0].map(|j| {
                    let j = wiring.hidden(Source::constant(j));
                    let entry = sym(wiring, SymKind::Entry, vec![point, j]);
                    sym(wiring, SymKind::Evaluate, vec![entry])
                })
            })
            .collect();
        (count, at)
    } else {
        let Some((count, listed)) = ctx.listed_points(p, cap)? else {
            let at = [0, 1].map(|j| Some(wiring.hidden(Source::coord(p, j))));
            points.push(GivenAt { at, besides: None });
            return Ok(());
        };
        let at = (listed.iter())
            .map(|q| [0, 1].map(|j| wiring.hidden(q.coord(j))))
            .collect::<Vec<_>>();
        let Some(count) = count else {
            points.extend(at.into_iter().map(|at| GivenAt {
                at: at.map(Some),
                besides: None,
            }));
            return Ok(());
        };
        (count.port(wiring), at)
    };
    let read = at.len();
    wiring.caps(count, read, most);
    for (k, at) in at.into_iter().enumerate() {
        let place = Arg::Const((k + 1) as f64);
        let past = wiring.hidden(Source::op(OpSpec::Lt, vec![Arg::Own(count), place]));
        let besides = wiring.hidden(Source::computed_k(OpSpec::Mul, past, interpolate::NO_POINT));
        points.push(GivenAt {
            at: at.map(Some),
            besides: Some(besides),
        });
    }
    Ok(())
}

/// What a point constrained to the `<function>` of record `record` rides:
/// its graph, or, where it returns a pair, the parametric curve it is
/// drawn as (#5258).
fn function_target(
    ctx: &mut PlanCtx<'_, '_>,
    p: RefId,
    record: &crate::compile::ir::record::Record,
) -> Result<ConstrainTarget> {
    match tuple_coordinates(ctx, p, record)? {
        None => Ok(ConstrainTarget::Graph {
            expr: "expr",
            function: true,
            flipped: crate::components::Flipped::No,
        }),
        Some(entries) if entries.len() == 2 => Ok(ConstrainTarget::Parametric),
        Some(entries) => Err(Error::Unsupported(format!(
            "constrainTo a <function> returning {} values",
            entries.len()
        ))),
    }
}

/// The entries of the tuple the `<function>` `p` names, of record `record`, returns, its
/// formula written as `(a, b)`: each a coordinate of the curve its graph
/// draws (#5258). None for one returning one value, or given by points
/// (a spline).
pub(crate) fn tuple_coordinates(
    ctx: &mut PlanCtx<'_, '_>,
    p: RefId,
    record: &crate::compile::ir::record::Record,
) -> Result<Option<Vec<Vec<Token>>>> {
    let f = Attrs::of(record);
    if is_interpolated(&f) {
        return Ok(None);
    }
    let Some(nodes) = f.children.as_deref() else {
        return Ok(None);
    };
    let toks = ctx.target_tokens(p, nodes)?;
    Ok(vector_entries(&toks).filter(|e| e.len() > 1))
}

/// Whether a `<function>` is given by points it passes through, maxima,
/// minima or extrema: a spline (ADR 0061), whatever its content.
pub(crate) fn is_interpolated(attrs: &Attrs) -> bool {
    attrs.through.is_some()
        || attrs.minima.is_some()
        || attrs.maxima.is_some()
        || attrs.extrema.is_some()
}

/// A warning at a `<function>` given by points that writes a formula too,
/// which the points take the place of (function.interpolated,
/// DIAGNOSTICS-2.1, #5870): at `member` where a curve plans it, else at the
/// element. `content` is what the element itself writes: a formula it
/// shares with what it extends is that one's to tell of.
pub(crate) fn warn_formula_ignored(
    ctx: &mut PlanCtx<'_, '_>,
    member: Option<crate::dast::NodeId>,
    attrs: &Attrs,
    content: &[crate::dast::NodeId],
) {
    let formula = attrs.children.as_deref().unwrap_or_default();
    if !content.iter().any(|n| formula.contains(n)) {
        return;
    }
    let code = "cells-function-formula-ignored";
    let message = "The formula of this `<function>` is ignored: `through`, `minima`, `maxima` or `extrema` give its values. Remove the formula or those attributes.";
    match member {
        Some(node) => ctx.warn_at_attribute_of(node, None, code, message, &[]),
        None => {
            ctx.warn(code, message);
        }
    };
}

/// The ports of an interpolated function's spline: its pieces as one
/// value, which an evaluation reads, its knots, its coefficients, and each
/// piece's cells.
pub(crate) struct Spline {
    pub(crate) pieces: Port,
    pub(crate) knots: Port,
    pub(crate) coefficients: Port,
    outs: Vec<Port>,
}

/// The spline of the `<function>` of attributes `attrs`, given by points
/// ([`is_interpolated`]), of the ports `xscale`, `yscale` and `variable`.
pub(crate) fn plan_spline(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    attrs: &Attrs,
    [xscale, yscale, variable]: [Port; 3],
) -> Result<Spline> {
    let slopes = attrs.throughSlopes.clone();
    let mut inputs = vec![xscale, yscale, variable];
    let mut n = 0usize;
    let mut n_extrema = 0usize;
    let extrema = [&attrs.maxima, &attrs.minima, &attrs.extrema];
    let most = if extrema.iter().any(|a| a.is_some()) {
        MAX_GIVEN
    } else {
        MAX_THROUGH
    };
    let mut room = Room {
        points: most,
        tuples: 0,
        refs: 0,
        halves: false,
    };
    let mut given = Vec::new();
    for (nodes, kind) in given_kinds(attrs) {
        let Some(nodes) = nodes else {
            continue;
        };
        // Brackets that don't balance are ignored, which leaves no point to
        // read: an error at the attribute, read as not written (LISTS-1.6,
        // #4691).
        let name = match kind {
            Kind::Maximum => "maxima",
            Kind::Minimum => "minima",
            Kind::Extremum => "extrema",
            Kind::Point => "through",
        };
        if ctx.brackets_ignored(Some(name)) {
            let tag = ctx.component_type().tag();
            let message = format!(
                "the brackets in the `{name}` of `<{tag}>` don't all match, so it gives no points: write each in brackets of its own, as in `(1, 2) (3, 4)`"
            );
            ctx.unusable_parameters(
                "cells-bad-attribute-value",
                Some(name),
                &message,
                &crate::diagnostics::unbalanced(name),
            );
            continue;
        }
        let (toks, _) = ctx.math_tokens(nodes)?;
        let mut depth = 0;
        for tok in &toks {
            match tok {
                Token::LParen => {
                    room.tuples += usize::from(depth == 0);
                    depth += 1;
                }
                Token::RParen => depth -= 1,
                Token::Cell(_) if depth == 0 => room.refs += 1,
                _ => {}
            }
        }
        given.push((toks, kind, name));
    }
    for (toks, kind, name) in given {
        room.halves = kind != Kind::Point;
        let GivenPoints {
            points,
            others,
            spatial,
        } = given_points(ctx, wiring, &toks, &mut room)?;
        if spatial {
            let message = format!(
                "the third coordinate of `{name}` is dropped: a function's graph is in the plane"
            );
            let args = [
                ("reason", "attribute".to_string()),
                ("attribute", name.to_string()),
            ];
            let _ = ctx.warn_at_attribute(name, "cells-dropped-coordinate", &message, &args);
        }
        if others {
            let text = ctx
                .written_attr_source(name)
                .map_or_else(String::new, |t| t.trim().to_string());
            ctx.error_not_boxing(&Error::BadParameter {
                attr: name.into(),
                text,
                wanted: Wanted::Points,
            });
        }
        if kind != Kind::Point {
            n_extrema += points.len();
        } else if let Some(k) = points.iter().position(|p| p.besides.is_some())
            && points[k..].iter().any(|p| p.besides.is_none())
            && slopes.len() > k
        {
            // Which point a slope is of is what the run knows.
            return Err(crate::error::Error::Unsupported(
                "`throughSlopes` where points are written after a list whose length a value gives"
                    .into(),
            ));
        }
        for (
            k,
            GivenAt {
                at: [x, y],
                besides,
            },
        ) in points.into_iter().enumerate()
        {
            let slope = (kind == Kind::Point)
                .then(|| slopes.get(k).cloned())
                .flatten()
                .map(|s| wiring.hidden(s));
            let code = interpolate::code(kind, x.is_some(), y.is_some(), slope.is_some());
            let zero = || Wire::constant(0.0);
            inputs.push(match besides {
                Some(more) => wiring.hidden(Source::computed_k(OpSpec::Add, more, code)),
                None => wiring.hidden_wire(Wire::constant(code)),
            });
            for p in [x, y, slope] {
                inputs.push(match p {
                    Some(p) => p,
                    None => wiring.hidden_wire(zero()),
                });
            }
            n += 1;
        }
    }
    if n > most {
        return Err(crate::error::Error::Unsupported(if most == MAX_THROUGH {
            format!("a <function> through more than {most} points")
        } else {
            format!("a <function> through more than {most} points, maxima and minima")
        }));
    }
    let spec = OpSpec::Sym(SymKind::Interpolate {
        n: n as u8,
        pieces: interpolate::max_pieces(n, n_extrema) as u8,
    });
    let head = wiring.hidden(Source::computed(spec, inputs));
    let mut head_out = |k: u8| wiring.hidden(Source::Flow(Flow::VecOut(head, k)));
    let (knots, coefficients) = (head_out(1), head_out(2));
    let outs: Vec<Port> = (interpolate::HEAD_OUT..spec.n_out())
        .map(|k| {
            wiring.hidden(Source::Flow(Flow::VecOut(
                head,
                u8::try_from(k).expect("an instruction writes at most 255 cells"),
            )))
        })
        .collect();
    Ok(Spline {
        pieces: head,
        knots,
        coefficients,
        outs,
    })
}

/// A `<function>` given by points (ADR 0061): the spline through them,
/// its pieces made by one instruction (`SymKind::Interpolate`) from the
/// points given, each a coordinate or none, and sampled, evaluated and
/// searched for its extrema as a piecewise function's (ADR 0049). It has
/// no formula.
fn plan_interpolated(
    ctx: &mut PlanCtx<'_, '_>,
    mut wiring: ElemWiring,
    attrs: Attrs,
    xscale: Wire,
    yscale: Wire,
) -> Result<ElemWiring> {
    let at = Props::PORTS;
    let written = written_variables(ctx, &attrs)?;
    let var = n_variables(ctx, written, 1).remove(0);
    // One output, whatever is written.
    num_outputs(ctx, &attrs, &[])?;
    let (domain, _) = plan_domain(ctx, &mut wiring, attrs.domain.as_deref())?;
    let Spline {
        pieces: head,
        knots,
        coefficients,
        outs,
    } = plan_spline(
        ctx,
        &mut wiring,
        &attrs,
        [at.xscale, at.yscale, at.variable],
    )?;
    let domain_ports = [
        at.domainMin,
        at.domainMax,
        at.domainMinClosed,
        at.domainMaxClosed,
    ];
    let mut f = domain_ports.to_vec();
    for piece in outs.as_chunks::<{ interpolate::PIECE_OUT }>().0 {
        f.extend([piece[0], at.variable]);
        f.extend(&piece[1..]);
    }
    let extrema = plan_extrema(&mut wiring, at.xscale, f.clone(), Pieces::Spline);
    let [gxmin, gxmax] = graph_range(ctx);
    let gxmin = wiring.hidden_wire(gxmin);
    let gxmax = wiring.hidden_wire(gxmax);
    let range = wiring.hidden_vector(
        VecOp::DomainRange,
        vec![gxmin, gxmax, at.domainMin, at.domainMax],
    );
    let mut sampled = vec![at.xmin, at.xmax];
    sampled.extend(f);
    let [d0, d1, d2, d3] = domain;
    // No formula, a blank (VALUES-1.2): evaluated numerically only, through
    // its pieces, whatever its `symbolic` says.
    let mut ev = Evaluates::of(&attrs, false, at.pieces, 1, 1);
    if let Some(post) = live_substitute_post(ctx, &mut wiring, &attrs) {
        ev.substitute_post = post;
    }
    ev.symbolic = attrs.symbolic_wire();
    wiring.set_sequence("variables", vec![Wire::own(at.variable)]);
    wiring.set_planned(Planned {
        expr: Source::constant(crate::program::MISSING).into(),
        variable: var.wire,
        domainMin: d0,
        domainMax: d1,
        domainMinClosed: d2,
        domainMaxClosed: d3,
        xmin: Wire::own(range[0]),
        xmax: Wire::own(range[1]),
        curve: Wire::constant(1.0),
        parametric: Wire::constant(0.0),
        samplesX: Wire::absent(),
        samples: Wire::computed(OpSpec::Sym(SymKind::SampleFunction), sampled),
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
        yscale,
        pieces: Wire::own(head),
        splineKnots: Wire::own(knots),
        splineCoefficients: Wire::own(coefficients),
        derivVariablesExpr: Wire::absent(),
        symbolic: ev.symbolic,
        symbolicExpr: ev.symbolic_expr,
        substitutePost: ev.substitute_post,
        evalExpr: ev.eval_expr,
        numInputs: ev.num_inputs,
        numOutputs: ev.num_outputs,
        variablesExpr: Wire::own(at.variable),
        multiExpr: Wire::absent(),
        domain: domain_of(vec![
            at.domainMin,
            at.domainMax,
            at.domainMinClosed,
            at.domainMaxClosed,
        ]),
        domainsExpr: Wire::absent(),
    });
    Ok(wiring)
}

/// The most points an interpolated function may be given, extrema among
/// them: its pieces' cells are one instruction's outputs, at most 255.
const MAX_GIVEN: usize = 16;

/// The most where all are points it passes through, which make fewer
/// pieces.
const MAX_THROUGH: usize = 49;

const _: () = assert!(
    interpolate::HEAD_OUT + interpolate::PIECE_OUT * interpolate::max_pieces(MAX_GIVEN, 1) <= 255
        && interpolate::HEAD_OUT + interpolate::PIECE_OUT * interpolate::max_pieces(MAX_THROUGH, 0)
            <= 255
);

#[cfg(test)]
#[path = "curve.spec.rs"]
mod spec;
