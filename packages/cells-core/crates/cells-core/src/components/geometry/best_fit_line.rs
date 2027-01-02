//! `<bestFitLine>`: the least-squares line through its `data` points
//! (`VecOp::BestFitLine`), drawn as a line through two of its points. It
//! follows the data and cannot be dragged.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::components::operators::sort::live_count;
use crate::components::values::curve;
use crate::diagnostics::{LIMIT, limit_args};
use crate::error::{Error, Result};
use crate::limits::{MAX_VEC_IN, byte};
use crate::program::{Post, SymKind, VecOp};

component! {
    /// `<bestFitLine data="$P1 $P2 $P3"/>`: the line `y = m x + k`
    /// fitting the points whose coordinates are numbers, as the current
    /// core fits it; with none, no line.
    tags: ["bestFitLine"],
    flags: [copyable, value_in_text],
    props {
        // Two points of the line, as a line's from its equation.
        x1: by_planner { rendered },
        y1: by_planner { rendered },
        x2: by_planner { rendered },
        y2: by_planner { rendered },
        slope: by_planner,
        xIntercept: by_planner,
        yIntercept: by_planner,
        // ax + by + c = 0 as the current core writes the fit: (m, -1, k).
        coeffvar1: by_planner,
        coeffvar2: by_planner,
        coeff0: by_planner,
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        // Attributes read back as the current core shows them (ADR 0124).
        labelIsName: echo("false"),
        applyStyleToLabel: echo("false"),
        maskLabel: echo("false"),
        labelPosition: choice(crate::components::LINE_LABEL_POSITIONS) { rendered },
        // Its points' coordinates: two, as its points' are here (#2989).
        numDimensions: computed(OpSpec::Copy, [(2.0)]),
        // It follows the data: never dragged, as the current core's.
        draggable: computed(OpSpec::Copy, [(0.0)]) { rendered, boolean },
        // Its equation `y = m x + k`, as the current core's.
        equation: by_planner { expr_of: equation },
        // Its data points, as one math (CORE-REQUESTS row 229): a list made
        // of it, or a reference drawn in a graph, has a point for each.
        data: by_planner { derived, expr_when: data },
        // How its equation's numbers show (ADR 0058), and its equation as
        // text and as LaTeX, rounded as they ask, derived (ADR 0127), as
        // a line's.
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        displayBlanks: display,
        text: computed(
            OpSpec::Sym(SymKind::MathText { latex: false, number: false, rounded: false, plain: false }),
            [equation, equation, displayDigits, displayDecimals, displaySmallAsZero, padZeros,
                avoidScientificNotation, displayBlanks]
        ) { text, derived },
        latex: computed(
            OpSpec::Sym(SymKind::MathText { latex: true, number: false, rounded: false, plain: false }),
            [equation, equation, displayDigits, displayDecimals, displaySmallAsZero, padZeros,
                avoidScientificNotation, displayBlanks]
        ) { text, derived },
    }
    list {
        names: [points],
        item: point,
        points: [[x1, y1], [x2, y2]],
        // Its equation's variables, as a line's.
        sequences: [variables],
    }
    // A point constrained to it is projected onto it.
    // Its style overrides (ADR 0084), over its style's.
    alternate_names {
        // As the current core spells them.
        coeffVar1: coeffvar1,
        coeffVar2: coeffvar2,
    }
    presentation { lineStyle, lineWidth, applyStyleToLabel, maskLabel }
    constrain_target { ports: [x1, y1, x2, y2], shape: Line }
    attributes {
        data: LivePoints,
        // Its equation's variables, each a symbol or a reference to a math
        // holding one, as a function's.
        variables: Entries,
        // The current core takes a line's here and follows neither: its
        // data place it. Taken, and said to do nothing.
        parallelTo: Written,
        perpendicularTo: Written,
    }
    // A click or a focus changes nothing of it; a button may wait on one
    // (`triggerWhenObjectsClicked`, ADR 0042), as on a line's.
    actions { lineClicked: super::point::nothing [Click], lineFocused: super::point::nothing [Focus] }
    children: None,
    planner: Plan(plan),
}

/// Plans the fit over the `data` points, at most `MAX_VEC_IN / 2` of
/// them, and the line's two points from its coefficients.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let at = Props::PORTS;
    let mut wiring = ElemWiring::with_list(ComponentType::BestFitLine, 2);
    let attrs = Attrs::of(ctx.record());
    let variables = variables(ctx, attrs.variables)?;
    for (name, written) in [
        ("parallelTo", attrs.parallelTo),
        ("perpendicularTo", attrs.perpendicularTo),
    ] {
        if written {
            ctx.warn_at_attribute(
                name,
                crate::diagnostics::IGNORED,
                &format!(
                    "the `{name}` attribute is ignored: a `<bestFitLine>` has the direction its `data` give it"
                ),
                &crate::diagnostics::ignored_beside(name, "data"),
            );
        }
    }
    // A point there whose coordinate a reader enters, which they can make
    // no number: left out of the fit meanwhile (DIAGNOSTICS-2.9, #5180).
    // A collect of points reaches an input only by how many it gathers,
    // which the fit follows: no info for it, beside points written as
    // numbers.
    let collects_only = attrs.data.iter().all(|p| match p {
        GivenPoint::Ref(r) => ctx.names_points_collect(*r),
        GivenPoint::Tuple(xy) => xy.iter().all(|c| matches!(c, Source::Leaf(_))),
        _ => false,
    });
    if !collects_only && ctx.position_reads_an_input(Some("data")) {
        ctx.info_at_attribute(
            Some("data"),
            "cells-fit-data-from-input",
            "`data` is read from what a reader enters. While a point there has a coordinate that is no number, it is left out of the fit.",
            &[],
        );
    }
    let data = attrs.data;
    // A point written with a coordinate that is no number (`(a, 5)`,
    // `(, 4)`) is left out of the fit (bestFitLine.not-points, #5463).
    let left_out = data.iter().any(|p| match p {
        // A symbol or a blank written there (a number alone is an error).
        GivenPoint::Tuple(xy) => xy
            .iter()
            .any(|c| matches!(c, Source::Flow(Flow::Symbol(_)))),
        _ => false,
    });
    if left_out {
        let _ = ctx.warn_at_attribute(
            "data",
            "cells-data-point-left-out",
            "a point in `data` with a coordinate that is not a number is left out of the fit",
            &[("attribute", "data".to_string())],
        );
    }
    if ctx.written_attr_nodes("data").is_none() && !ctx.extends() {
        return Err(Error::MissingAttribute {
            tag: ctx.component_type().tag().into(),
            attr: "data".into(),
            why: "it has no points to fit a line to without it".into(),
        });
    }
    let n = data.len();
    let reads_data = ctx.reads_prop("data");
    let mut points = None;
    // Which of them are a collect, or a repeat, whose count a build
    // decides, each as the port of its value, the list of its points.
    let mut counted = Vec::with_capacity(n);
    let cap = ctx.live_cap();
    for p in &data {
        counted.push(match p {
            GivenPoint::Ref(r) if ctx.names_points_collect(*r) => {
                Some(wiring.hidden(Source::reference(*r)))
            }
            // A repeat of several points an iteration, its first ones and
            // how many there are (#5464).
            GivenPoint::Ref(r)
                if let Some((count, items)) =
                    (ctx.repeated_points(*r, cap)).filter(|(count, _)| count.each > 1) =>
            {
                let n = items.len();
                let count = live_count(&mut wiring, n, 0, &[count]);
                let mut args = vec![count];
                for q in items {
                    args.extend([0, 1].map(|j| wiring.hidden(Source::coord(q, j))));
                }
                let list = SymKind::LiveList {
                    n: n as u16,
                    width: 2,
                    bracket: crate::sym::Bracketed::None,
                    kinds: 0,
                };
                Some(wiring.hidden(Source::computed(OpSpec::Sym(list), args)))
            }
            // A repeat of points (#5464), or a list input's.
            GivenPoint::Ref(r) if ctx.items_count(*r).is_some() || ctx.names_points_as_math(*r) => {
                let id =
                    crate::components::operators::over_math::entry_expr(ctx, &ListEntry::Ref(*r))?;
                Some(wiring.hidden(Source::sym_expr(id, Post::None)))
            }
            _ => None,
        });
    }
    if n > 0 && counted.iter().all(Option::is_some) && ctx.attr_points_may_be_none("data") {
        let tag = ctx.component_type().tag().to_string();
        ctx.info_at_attribute(
            Some("data"),
            "cells-items-may-be-none",
            "what `<bestFitLine>` computes from is read from what a reader enters: while it holds no items, `<bestFitLine>` is a blank",
            &[("component", tag), ("gives", "blank".to_string())],
        );
    }
    let [m, b, k] = if n == 0 {
        // No data: no line, as the current core's blank equation.
        [Wire::missing(), Wire::missing(), Wire::missing()]
    } else if counted.iter().any(Option::is_some) {
        let joined = joined_points(&mut wiring, &data, &counted)?;
        points = Some(joined);
        let head = wiring.hidden(Source::computed(
            OpSpec::Sym(SymKind::FitPoints),
            vec![joined],
        ));
        let made = wiring.outputs(head, 3);
        [0, 1, 2].map(|k| Wire::computed(OpSpec::Copy, vec![made[k]]))
    } else if 2 * n > MAX_VEC_IN {
        let w = ctx.warn_with(
            LIMIT,
            &format!(
                "a best-fit line through more than {} points is not supported",
                MAX_VEC_IN / 2
            ),
            &limit_args(ctx.component_type().tag(), Some(MAX_VEC_IN / 2)),
        );
        [Wire::undefined(w), Wire::undefined(w), Wire::undefined(w)]
    } else {
        let args = data
            .iter()
            .enumerate()
            .flat_map(|(i, p)| wiring.hidden_point_of(p, attr::data, i))
            .collect();
        ElemWiring::vector(
            [at.coeffvar1, at.coeffvar2, at.coeff0],
            VecOp::BestFitLine { n: byte(n) },
            args,
        )
    };
    let points = match points {
        None if reads_data => Some(joined_points(&mut wiring, &data, &counted)?),
        made => made,
    };
    let [x1, y1, x2, y2] = ElemWiring::vector(
        [at.x1, at.y1, at.x2, at.y2],
        VecOp::LinePointsFromCoeffs,
        vec![at.coeffvar1, at.coeffvar2, at.coeff0],
    );
    let [vx, vy] = variables.map(|v| wiring.hidden_wire(v));
    // `y = m x + k` in its variables, as the current core writes the fit; blank with no
    // fit.
    let equation = Wire::computed(
        OpSpec::Sym(SymKind::SlopeIntercept),
        vec![at.coeffvar1, at.coeff0, vx, vy],
    );
    wiring.set_sequence("variables", vec![Wire::own(vx), Wire::own(vy)]);
    // The x-intercept is where m x + k = 0.
    let xi = wiring.hidden(Source::computed(OpSpec::Div, vec![at.coeff0, at.coeffvar1]));
    wiring.set_planned(Planned {
        x1,
        y1,
        x2,
        y2,
        slope: Wire::own(at.coeffvar1),
        xIntercept: Wire::computed(OpSpec::Negate, vec![xi]),
        yIntercept: Wire::own(at.coeff0),
        coeffvar1: m,
        coeffvar2: b,
        coeff0: k,
        equation,
        data: points.map_or_else(Wire::absent, Wire::own),
    });
    Ok(wiring)
}

/// Its equation's two variables, the horizontal one first: those of
/// `variables`, a missing one the usual name. With an entry that is no symbol,
/// an error at the attribute, all of it is read as not written
/// (bestFitLine.variables, DIAGNOSTICS-2.8, #5465). One a reader enters may
/// be no symbol: an info at load (DIAGNOSTICS-2.9).
fn variables(ctx: &mut PlanCtx<'_, '_>, pieces: Vec<ListPiece>) -> Result<[Wire; 2]> {
    let (mut written, input) = curve::variables_and_input(ctx, "variables", pieces)?;
    if let Some(reference) = input {
        let message = format!(
            "`variables` is read from `{reference}`, which a reader enters: while what they enter is not a symbol, the line's equation has its usual variable, `x` or `y`, in its place"
        );
        let args = [("reference", reference)];
        ctx.info_at_attribute(
            Some("variables"),
            "cells-fit-variables-from-input",
            &message,
            &args,
        );
    }
    let empty = |text: &str| text.trim().is_empty();
    if written.is_empty()
        && ctx
            .written_attr_text("variables")
            .is_some_and(|t| empty(&t))
    {
        ctx.error_not_boxing(&Error::BadVariable {
            attr: "variables".to_string(),
            text: String::new(),
        });
    }
    if written.iter().any(Option::is_none) {
        written.clear();
    }
    let [x, y] = <[_; 2]>::try_from(curve::n_variables(ctx, written, 2))
        .unwrap_or_else(|_| unreachable!("two variables were asked for"));
    Ok([x.wire, y.wire])
}

/// The points of `data` as one list of math, a collect among it whose
/// count a build decides (points an action adds), the port of whose value
/// `counted` holds, giving every point of the list its value is, however
/// many.
fn joined_points(
    wiring: &mut ElemWiring,
    data: &[GivenPoint],
    counted: &[Option<Port>],
) -> Result<Port> {
    /// The parts a join takes: a bit of `lists` each.
    const MOST: usize = 64;
    if data.len() > MOST {
        return Err(Error::Unsupported(format!(
            "the data of a best-fit line of more than {MOST} points, read or gathered as the document runs"
        )));
    }
    let mut lists = 0;
    let mut parts = Vec::with_capacity(data.len());
    for (k, p) in data.iter().enumerate() {
        parts.push(match counted[k] {
            Some(list) => {
                lists |= 1 << k;
                list
            }
            None => {
                let xy = wiring.hidden_point_of(p, attr::data, k).to_vec();
                wiring.hidden(Source::computed(
                    OpSpec::Sym(SymKind::Tuple { n: 2, kinds: 0 }),
                    xy,
                ))
            }
        });
    }
    Ok(wiring.hidden(Source::computed(
        OpSpec::Sym(SymKind::ListJoin {
            n: byte(parts.len()),
            lists,
            kinds: 0,
            writes: false,
        }),
        parts,
    )))
}

#[cfg(all(test, feature = "testing"))]
#[path = "best_fit_line.spec.rs"]
mod spec;
