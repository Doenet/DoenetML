//! `<circle>`: its definition and its planner, which decides from which of
//! `center`, `radius` and `through` the author gave which props are
//! essential state and which are derived.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::limits::byte;
use crate::program::VecOp;
use std::f64::consts::TAU;

component! {
    /// `<circle>`: `cx`, `cy`, `radius` are the numerical center and radius,
    /// derived or essential depending on which of `center`, `radius` and
    /// `through` the author gave. The through points are its list, after
    /// these props.
    tags: ["circle"],
    flags: [copyable, located, center_in_numbers],
    renders: InGraph,
    props {
        // A whole-circle drag requests the center.
        cx: by_planner { interactive, rendered },
        cy: by_planner { interactive, rendered },
        // The graph controls' radius field requests it, as the current
        // core's `changeRadius` writes it (CORE-REQUESTS row 30).
        radius: by_planner { interactive, rendered },
        diameter: computed(OpSpec::MulCoord, [radius, (2.0)]),
        circumference: computed(OpSpec::MulCoord, [radius, (TAU)]),
        area: by_planner,
        // The center as a *reference*: the prescribed center when there is
        // one (so a point extending `$c.center` drags that point alone, as
        // in the current core), else the derived center.
        centerX: by_planner,
        centerY: by_planner,
        numThroughPoints: by_planner,
        // Whether a reader may drag it (ADR 0070): true unless written
        // false, or false on a container around it.
        draggable: by_planner { rendered, boolean },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        // Attributes read back as the current core shows them (ADR 0124).
        labelIsName: echo("false"),
        applyStyleToLabel: echo("false"),
        maskLabel: echo("false"),
        labelPosition: choice(crate::components::POINT_LABEL_POSITIONS) { rendered },
        flipFunction: echo("false"),
        numDiscretizationPoints: echo("1000"),
        periodic: echo("false"),
        splineTension: echo("0.8"),
        extrapolateBackward: echo("false"),
        extrapolateForward: echo("false"),
        splineForm: echo_choice(&["centripetal", "uniform"]),
        showCoordsWhenDragging: echo("true"),
        // Whether the renderer leaves out the mark at the graph's edge
        // that points to it while it is off the graph, as written. A
        // graph's `hideOffGraphIndicators` isn't read yet.
        hideOffGraphIndicator: echo("false"),
        addControls: echo_choice(&["centerandradius", "center", "radius", "none", "true=centerandradius", "false=none"]),
        filled: echo("false"),
        controlOrder: echo("0"),
        // A curve's parameter range, which a circle has none of: the
        // blank, where the current core's is NaN (a constant is never NaN
        // here).
        parMin: by_planner,
        parMax: by_planner,
    }
    combined_props {
        center: [centerX, centerY],
        numericalCenter: [cx, cy],
    }
    list {
        names: [throughPoints],
        item: throughPoint,
        coords: [throughX, throughY],
        alternate_name: throughPointX,
        attribute: through,
        max: 3,
        // The center's request moves them.
        interactive: true,
    }
    alternate_names {
        centerX1: centerX,
        centerX2: centerY,
    }
    // A point constrained to a circle is projected onto it.
    // Whether the renderer fills it.
    presentation { filled, lineStyle, lineWidth, fillOpacity, fillPatternOpacity, fillStyle, applyStyleToLabel, maskLabel, showCoordsWhenDragging, hideOffGraphIndicator, addControls, controlOrder }
    constrain_target { ports: [cx, cy, radius], shape: Circle }
    // A drag of its center, the center as a reference, moves the circle:
    // its numerical center (ADR 0125).
    drag { renames { center: numericalCenter } }
    attributes {
        center: Point,
        radius: Scalar,
        through: PlanarPoints(3),
        draggable: Flag(true),
        // Read back as written (their echoes); a circle is drawn as one
        // whatever they say.
        flipFunction: Text,
        numDiscretizationPoints: Text,
        splineTension: Text,
        splineForm: Text,
        periodic: Text,
        extrapolateBackward: Text,
        extrapolateForward: Text,
        nearestPointAsCurve: Text,
    }
    // A click or a focus changes nothing of it; a button may wait on one
    // (`triggerWhenObjectsClicked`, ADR 0042).
    actions { circleClicked: super::point::nothing [Click], circleFocused: super::point::nothing [Focus] }
    children: None,
    planner: Plan(plan),
}

/// Through points past what a circle can use, and what it can use then:
/// warning code and message (#4167).
const TOO_MANY_THROUGH: (&str, &str) = (
    "doenet-w0028",
    "a circle goes through at most 3 points: the points after the third are ignored",
);
const RADIUS_CENTER_AND_THROUGH: (&str, &str) = (
    "doenet-w0029",
    "a circle with a center and a radius goes through no point it is given: the through points are ignored",
);
const CENTER_AND_THROUGH_POINTS: (&str, &str) = (
    "doenet-w0030",
    "a circle with a center goes through one point it is given: the points after the first are ignored",
);
const RADIUS_AND_THROUGH_POINTS: (&str, &str) = (
    "doenet-w0032",
    "a circle with a radius goes through at most two points it is given: the points after the second are ignored",
);
const INVALID_CENTER: (&str, &str) = (
    "doenet-w0033",
    "Invalid center or through points of circle.",
);

/// An info at load at a `radius` that reads the circle's own center or
/// through points, where a reader can drag the circle (DIAGNOSTICS-2.9,
/// circle.definition, circle.degenerate, #5180): a drag can make it
/// negative, read as not written meanwhile, and, with points to go
/// through, too small for them, which makes no circle. Neither takes an
/// exact coincidence of drags.
fn info_if_radius_follows_drag(ctx: &mut PlanCtx<'_, '_>) {
    let Some(name) = ctx.written_attr_text("name") else {
        return;
    };
    let Some(written) = ctx.attr_ref_written("radius") else {
        return;
    };
    let mut path = written.trim_start_matches('$').split('.');
    let reads_own_position = path.next().is_some_and(|n| n.trim() == name.trim())
        && path.next().is_some_and(|p| {
            ["center", "throughPoints"].contains(&p.split('[').next().unwrap_or("").trim())
        });
    let set = |attr: &str| {
        ctx.written_attr_text(attr)
            .map(|v| !v.trim().eq_ignore_ascii_case("false"))
    };
    let held = set("fixed") == Some(true)
        || set("fixLocation") == Some(true)
        || ctx
            .written_attr_text("draggable")
            .is_some_and(|v| v.trim().eq_ignore_ascii_case("false"));
    if !reads_own_position || held {
        return;
    }
    let through = ctx.written_attr_nodes("through").is_some();
    ctx.info_at_attribute(
        Some("radius"),
        "cells-radius-follows-drag",
        if through {
            "`radius` is read from where a reader can drag this circle: while that makes it negative, it is read as not written, and while it is too small for the points the circle goes through, there is no circle"
        } else {
            "`radius` is read from where a reader can drag this circle: while that makes it negative, it is read as not written"
        },
        &[("through", through.to_string())],
    );
}

/// Plans a circle from any combination of `center`, `radius` and
/// `through`.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    // A position read from what a reader enters (DIAGNOSTICS-2.9, #5180).
    super::info_if_position_from_input(ctx, Some("center"));
    super::info_if_position_from_input(ctx, Some("through"));

    let at = Props::PORTS;
    let attrs = Attrs::of(ctx.record());
    let center = match attrs.center {
        // A number (`center="3"`) is no center, and the circle is made
        // (#4070).
        ref given if let Some(blank) = super::number_for_a_point(ctx, "center", given) => {
            Some(blank)
        }
        // One of three coordinates loses its third.
        ref given @ Some(PointAttr::OtherDims(ref coords, _)) if coords.len() == 3 => {
            super::in_plane(ctx, "center", given.clone())?
        }
        // A symbol or another math that is no point (`center="A"`) keeps its
        // math, and isn't drawn (#4070).
        Some(PointAttr::OtherDims(ref coords, Error::BadMath { .. }))
            if let [x @ Source::Flow(Flow::Symbol(_))] = &coords[..] =>
        {
            Some(GivenPoint::Tuple([
                x.clone(),
                Source::constant(crate::program::WHOLE),
            ]))
        }
        // Not a point (`center="[1,2]"`): no center.
        Some(
            PointAttr::NotAPoint(Error::BadMath { .. })
            | PointAttr::OtherDims(_, Error::BadMath { .. }),
        ) => {
            let w = ctx.warn(INVALID_CENTER.0, INVALID_CENTER.1);
            Some(GivenPoint::Tuple([
                Source::undefined(w),
                Source::undefined(w),
            ]))
        }
        given => super::in_plane(ctx, "center", given)?,
    };
    let radius = attrs.radius;
    super::info_if_reader_clears(
        ctx,
        "radius",
        radius.as_ref(),
        |r| r.is_finite() && r >= 0.0,
        "the circle is blank",
    );
    info_if_radius_follows_drag(ctx);
    // A negative radius the DoenetML fixes: an error where written, a
    // warning where a reference gives it (circle.definition, #5486).
    if let Some(text) = ctx.attr_fixed_text("radius")
        && let Some(r) = crate::compile::constant_math(text.trim())
        && r < 0.0
    {
        let literal = ctx
            .written_attr_nodes("radius")
            .is_some_and(|nodes| ctx.literal_text(&nodes).is_some());
        let message = format!(
            "`radius` can't be `{}`, so it is ignored. It takes a number 0 or more.",
            text.trim()
        );
        let args = [
            ("attribute", "radius".to_string()),
            ("value", text.trim().to_string()),
            ("wanted", "notNegative".to_string()),
        ];
        if literal {
            ctx.error_at_attribute("radius", "cells-bad-attribute-value", &message, &args);
        } else {
            ctx.warn_at_attribute("radius", "cells-bad-attribute-value", &message, &args);
        }
    }
    let through = attrs.through;
    let n = through.len();
    // Points of a repeat whose count a value gives, each there or not.
    let live = through
        .iter()
        .any(|p| matches!(p, GivenPoint::Iteration(_)));
    let (hc, hr) = (center.is_some(), radius.is_some());
    // The list holds the points given, up to three; more is an error
    // of the author's, warned about below.
    let mut wiring = ElemWiring::with_list(ComponentType::Circle, n.min(3));
    // The area goes through a hidden square.
    let r2 = wiring.hidden(Source::computed(
        OpSpec::MulCoord,
        vec![at.radius, at.radius],
    ));
    // The radius shown is never negative; the prescribed radius, or an
    // essential one (1 by default), behind it receives the clamped value
    // (projection, ADR 0003).
    let radius_wire = |wiring: &mut ElemWiring| -> Wire {
        let pres = wiring.hidden_wire(
            Wire::attr(attr::radius, radius.clone())
                .unwrap_or_else(|| Wire::given_by(attr::radius, 1.0)),
        );
        // A negative radius is read as not written (circle.definition,
        // #5486), and one asked for is refused.
        Wire::from(Source::computed_k(OpSpec::NonNegTo, pres, 1.0))
    };
    // Through points and the center-as-reference, for `$c.throughPoint1`
    // and `<point extend="$c.center">`. The prescribed center lives on
    // `centerX`/`centerY` and the cases read it from there; without one
    // they alias the derived center.
    let through_points: Vec<[Wire; 2]> = through
        .iter()
        .take(3)
        .enumerate()
        .map(|(i, p)| {
            // A coordinate written as a letter keeps its math
            // (circle.point-not-a-point): no request moves it, so one on
            // the circle made from it lands nowhere, a warning at an input
            // bound to it (#5299).
            let mut xy = Wire::point(p, attr::through, i);
            if let GivenPoint::Tuple(coords) = p
                && coords
                    .iter()
                    .any(|c| matches!(c, Source::Flow(Flow::Symbol(_))))
            {
                for (j, c) in coords.iter().enumerate() {
                    let held = wiring.hidden(c.clone());
                    xy[j] = Wire::computed(OpSpec::Shown, vec![held]);
                }
            }
            xy
        })
        .collect();
    // Coordinate `j` of through point `k` (0-based): a port of the list.
    let tps: Vec<[Port; 2]> = wiring.items().collect();
    let tp = |k: usize, j: usize| tps[k][j];
    let [center_x, center_y] = match &center {
        // The current core holds a center as numbers, `1/2` as 0.5.
        Some(c) => Wire::point(c, attr::center, 0).map(Wire::inexact),
        None => [Wire::own(at.cx), Wire::own(at.cy)],
    };
    // The through points the circle can use; more are ignored, with a
    // warning at `through` (#4167).
    let (usable, over) = match (hc, hr) {
        (true, true) => (0, RADIUS_CENTER_AND_THROUGH),
        (true, false) => (1, CENTER_AND_THROUGH_POINTS),
        (false, true) => (2, RADIUS_AND_THROUGH_POINTS),
        (false, false) => (3, TOO_MANY_THROUGH),
    };
    if n > usable && !live {
        let _ = ctx.warn_at_attribute("through", over.0, over.1, &[]);
    }
    // Points written that make no circle: a warning at `through`, and the
    // circle is blank (DIAGNOSTICS-2.1, #4168).
    let literal: Option<Vec<[f64; 2]>> = through.iter().take(usable).map(|p| p.literal()).collect();
    match (hc, hr, literal.as_deref()) {
        (false, false, Some(&[[x1, y1], [x2, y2], [x3, y3]]))
            // Two the same make one through the others (`center_of_points`).
            if (x2 - x1) * (y3 - y1) == (y2 - y1) * (x3 - x1)
                && [x1, y1] != [x2, y2]
                && [x1, y1] != [x3, y3]
                && [x2, y2] != [x3, y3] =>
        {
            ctx.warn_at_attribute(
                "through",
                "cells-circle-points-in-a-line",
                "No circle goes through three points that lie on one line.",
                &[],
            );
        }
        (false, true, Some(&[[x1, y1], [x2, y2]])) => {
            let r = radius.as_ref().and_then(Source::literal);
            let d2 = (x1 - x2).powi(2) + (y1 - y2).powi(2);
            if let Some(r) = r
                && (r < 0.0 || 4.0 * r * r < d2)
            {
                // As the current core words it (`Circle.js`).
                let dist = (d2.sqrt() * 100.0).round() / 100.0;
                ctx.warn_at_attribute(
                    "through",
                    "doenet-w0031",
                    &format!(
                        "Cannot calculate circle: given that the distance between the two points is {dist}, the specified radius {r} is too small."
                    ),
                    &[("distance", dist.to_string()), ("radius", r.to_string())],
                );
            }
        }
        _ => {}
    }
    let mut num_through = Wire::constant(n as f64);
    let [cx, cy, radius] = match (hc, hr, n.min(usable)) {
        (_, _, used @ 1..) if live => {
            let (points, count) = points_there(ctx, &mut wiring, &through, &tps)?;
            num_through = count;
            let own = radius_wire(&mut wiring);
            live_circle(&mut wiring, hc, hr, own, &points[..used])
        }
        (_, _, 0) => {
            let [cx, cy] = if hc {
                [Wire::own(at.centerX), Wire::own(at.centerY)]
            } else {
                [
                    Wire::given(GivenId::Attr(attr::center, 0), 0.0),
                    Wire::given(GivenId::Attr(attr::center, 1), 0.0),
                ]
            };
            [cx, cy, radius_wire(&mut wiring)]
        }
        (true, false, 1) => ElemWiring::vector(
            [at.cx, at.cy, at.radius],
            VecOp::CircleCenterPoint,
            vec![at.centerX, at.centerY, tp(0, 0), tp(0, 1)],
        ),
        // One through point sits on top of the circle, as two at one place
        // do: one operator, whose radius may read the point (#5774).
        (false, _, 1) | (false, true, 2) => {
            let (p, q) = (tps[0], tps[n.min(usable) - 1]);
            let radius = radius_wire(&mut wiring);
            let [cx, cy] = ElemWiring::vector(
                [at.cx, at.cy],
                VecOp::CircleTwoPointsRadius,
                vec![p[0], p[1], q[0], q[1], at.radius],
            );
            [cx, cy, radius]
        }
        (false, false, n) => ElemWiring::vector(
            [at.cx, at.cy, at.radius],
            VecOp::CirclePoints { n: byte(n) },
            (0..n).flat_map(|k| [tp(k, 0), tp(k, 1)]).collect(),
        ),
        // No more points than `usable`.
        _ => unreachable!("a circle uses no more through points than it can"),
    };
    // Two points and a radius may make no circle: its area is then blank
    // (circle.degenerate, #4168); an ask still writes the radius.
    let area = if (hc, hr, n.min(usable)) == (false, true, 2) {
        let area = wiring.hidden(Source::computed_k(
            OpSpec::MulCoord,
            r2,
            std::f64::consts::PI,
        ));
        let zero = wiring.hidden(Source::constant(0.0));
        let made = wiring.hidden(Source::computed(OpSpec::BlankWith, vec![at.cx, zero]));
        Source::computed(OpSpec::Add, vec![area, made]).into()
    } else {
        Source::computed_k(OpSpec::MulCoord, r2, std::f64::consts::PI).into()
    };
    wiring.set_planned(Planned {
        cx,
        cy,
        radius,
        area,
        centerX: center_x,
        centerY: center_y,
        numThroughPoints: num_through,
        draggable: Wire::scalar(
            ctx.draggable(attrs.draggable)?,
            GivenId::Attr(attr::draggable, 0),
        ),
        parMin: Wire::absent(),
        parMax: Wire::absent(),
    });
    wiring.set_list(through_points);
    Ok(wiring)
}

/// A through point, and 2 while it is there, else 1.
type PointThere = ([Port; 2], Port);

/// Each of `through`, at ports `at`, and how many are there.
fn points_there(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    through: &[GivenPoint],
    at: &[[Port; 2]],
) -> Result<(Vec<PointThere>, Wire)> {
    let mut points = Vec::with_capacity(at.len());
    for (p, &xy) in through.iter().zip(at) {
        let pick = match p {
            GivenPoint::Iteration(r) => super::line::pick_of_iteration(ctx, wiring, *r)?,
            _ => wiring.hidden(Source::constant(2.0)),
        };
        points.push((xy, pick));
    }
    let mut count = wiring.hidden(Source::constant(-(points.len() as f64)));
    for &(_, pick) in &points {
        count = wiring.hidden(Source::computed(OpSpec::Add, vec![count, pick]));
    }
    Ok((points, Wire::own(count)))
}

/// The center and radius of a circle through those of `points` that are
/// there, as one through as many written is (LISTS-2.2, #5777): `hc` and `hr`
/// say whether it has a center and a radius, and `own` is that radius, or
/// its state.
fn live_circle(
    wiring: &mut ElemWiring,
    hc: bool,
    hr: bool,
    own: Wire,
    points: &[PointThere],
) -> [Wire; 3] {
    let or_given = super::line::or_given;
    let at = Props::PORTS;
    let own = wiring.hidden_wire(own);
    let ((p, there), rest) = (points[0], &points[1..]);
    if hc {
        let inputs = vec![at.centerX, at.centerY, p[0], p[1]];
        let made = wiring.hidden_vector(VecOp::CircleCenterPoint, inputs);
        let alone = [at.centerX, at.centerY, own];
        return std::array::from_fn(|i| or_given(there, alone[i], made[i]).into());
    }
    // With none there, its center is its own, and with one, under the point.
    let [x, y] =
        [0, 1].map(|j| wiring.hidden_wire(Wire::given(GivenId::Attr(attr::center, j), 0.0)));
    let top = wiring.hidden(Source::computed(OpSpec::Add, vec![y, own]));
    let mut all = vec![
        wiring.hidden(or_given(there, x, p[0])),
        wiring.hidden(or_given(there, top, p[1])),
    ];
    let first = [all[0], all[1]];
    // One that isn't there is at the one before.
    for &(q, there) in rest {
        for q in q {
            let before = all[all.len() - 2];
            all.push(wiring.hidden(or_given(there, before, q)));
        }
    }
    let on_radius = |wiring: &mut ElemWiring, q: [Port; 2]| {
        let inputs = vec![first[0], first[1], q[0], q[1], own];
        wiring.hidden_vector(VecOp::CircleTwoPointsRadius, inputs)
    };
    let n = points.len();
    if hr || n == 1 {
        let c = on_radius(wiring, [all[2 * n - 2], all[2 * n - 1]]);
        return [c[0], c[1], own].map(Wire::own);
    }
    let c = on_radius(wiring, first);
    let one = [c[0], c[1], own];
    let more = wiring.hidden_vector(VecOp::CirclePoints { n: byte(n) }, all);
    let two = rest[0].1;
    std::array::from_fn(|i| or_given(two, one[i], more[i]).into())
}

#[cfg(all(test, feature = "testing"))]
#[path = "circle.spec.rs"]
mod spec;
