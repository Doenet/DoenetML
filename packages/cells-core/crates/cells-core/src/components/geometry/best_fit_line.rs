//! `<bestFitLine>`: the least-squares line through its `data` points
//! (`VecOp::BestFitLine`), drawn as a line through two of its points. It
//! follows the data and cannot be dragged.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::limits::{MAX_VEC_IN, byte};
use crate::program::{SymKind, VecOp};

component! {
    /// `<bestFitLine data="$P1 $P2 $P3"/>`: the line `y = m x + k`
    /// fitting the points whose coordinates are numbers, as the current
    /// core fits it; with none, no line.
    tags: ["bestFitLine"],
    flags: [copyable],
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
        labelPosition: echo_choice(&["center", "upperright=upperRight", "upperleft=upperLeft", "lowerright=lowerRight", "lowerleft=lowerLeft", "top", "bottom", "left", "right"]),
        // Its points' coordinates: two, as its points' are here (#2989).
        numDimensions: computed(OpSpec::Copy, [(2.0)]),
        // It follows the data: never dragged, as the current core's.
        draggable: computed(OpSpec::Copy, [(0.0)]) { boolean },
        // Its equation `y = m x + k`, as the current core's, and its
        // variables.
        equation: by_planner { expr_of: equation },
        variables: by_planner,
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
            OpSpec::Sym(SymKind::MathText { latex: false, number: false, rounded: false }),
            [equation, equation, displayDigits, displayDecimals, displaySmallAsZero, padZeros,
                avoidScientificNotation, displayBlanks]
        ) { text, derived },
        latex: computed(
            OpSpec::Sym(SymKind::MathText { latex: true, number: false, rounded: false }),
            [equation, equation, displayDigits, displayDecimals, displaySmallAsZero, padZeros,
                avoidScientificNotation, displayBlanks]
        ) { text, derived },
    }
    list {
        names: [points],
        item: point,
        points: [[x1, y1], [x2, y2]],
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
    }
    children: None,
    planner: Plan(plan),
}

/// Plans the fit over the `data` points, at most `MAX_VEC_IN / 2` of
/// them, and the line's two points from its coefficients.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let at = Props::PORTS;
    let mut wiring = ElemWiring::of(ComponentType::BestFitLine);
    let (data, live) = live_data(ctx, Attrs::of(ctx.record()).data)?;
    let n = data.len();
    let [m, b, k] = if n == 0 {
        // No data: no line, as the current core's blank equation.
        [Wire::absent(), Wire::absent(), Wire::absent()]
    } else if 2 * n > MAX_VEC_IN {
        let w = ctx.warn(
            "cells-best-fit-line-too-many-points",
            &format!(
                "a best-fit line through more than {} points is not supported",
                MAX_VEC_IN / 2
            ),
        );
        [Wire::undefined(w), Wire::undefined(w), Wire::undefined(w)]
    } else {
        let args = data
            .iter()
            .enumerate()
            .flat_map(|(i, p)| wiring.hidden_point_of(p, attr::data, i))
            .collect();
        let fit = VecOp::BestFitLine { n: byte(n) };
        match live {
            None => ElemWiring::vector([at.coeffvar1, at.coeffvar2, at.coeff0], fit, args),
            // No points give no fit, as no data does, and more than are read
            // give none either, not one of the first ones: 0 added while
            // there are some and all are read, else a blank.
            Some((count, room)) => {
                let coefficients = wiring.hidden_vector(fit, args);
                let zero = wiring.hidden(Source::constant(0.0));
                let count = wiring.hidden(Source::reference(count));
                let all_read = wiring.hidden(Source::computed(
                    OpSpec::Vec(VecOp::Choose { n: byte(room) }),
                    std::iter::once(count)
                        .chain(std::iter::repeat_n(zero, room))
                        .collect(),
                ));
                [0, 1, 2].map(|k| Wire::computed(OpSpec::Add, vec![coefficients[k], all_read]))
            }
        }
    };
    let [x1, y1, x2, y2] = ElemWiring::vector(
        [at.x1, at.y1, at.x2, at.y2],
        VecOp::LinePointsFromCoeffs,
        vec![at.coeffvar1, at.coeffvar2, at.coeff0],
    );
    let (vx, vy) = (
        wiring.hidden(ctx.symbol("x")),
        wiring.hidden(ctx.symbol("y")),
    );
    // `y = m x + k`, as the current core writes the fit; blank with no
    // fit.
    let equation = Wire::computed(
        OpSpec::Sym(SymKind::SlopeIntercept),
        vec![at.coeffvar1, at.coeff0, vx, vy],
    );
    let none = wiring.hidden(Source::constant(super::NO_VALUE));
    let variables = Wire::computed(OpSpec::Sym(SymKind::ListOfMath), vec![vx, none, vy, none]);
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
        variables,
    });
    Ok(wiring)
}

/// The points of `data`, a collect whose count a build decides (points an
/// action adds) in the place of the points it may gather, as many as are
/// left of the most a fit reads; and then a reference to how many it
/// gathers, and how many are read. The missing points are no numbers, which
/// a fit leaves out.
#[allow(clippy::type_complexity)]
fn live_data(
    ctx: &mut PlanCtx<'_, '_>,
    data: Vec<GivenPoint>,
) -> Result<(Vec<GivenPoint>, Option<(RefId, usize)>)> {
    let room = (MAX_VEC_IN / 2 + 1).saturating_sub(data.len());
    let mut points = Vec::with_capacity(data.len());
    let mut live = None;
    for p in data {
        match p {
            GivenPoint::Ref(r) if let Some((count, items)) = ctx.live_points(r, room) => {
                if live.replace((count, room)).is_some() {
                    return Err(Error::Unsupported(
                        "a best-fit line through two collects of points whose counts change".into(),
                    ));
                }
                points.extend(items.into_iter().map(GivenPoint::Ref));
            }
            p => points.push(p),
        }
    }
    Ok((points, live))
}

#[cfg(all(test, feature = "testing"))]
#[path = "best_fit_line.spec.rs"]
mod spec;
