//! `<lineSegment>`: its definition and its planner. Its two endpoints are
//! its own state, or the points `endpoints` names; a missing endpoint is
//! essential state at its default. With fewer than two endpoints, a
//! `midpoint`, `slope` or `length` places it instead, as the current core
//! does; its midpoint, slope and length are props a request may set.

use super::{DEFAULT_FIRST_POINT, DEFAULT_SECOND_POINT};
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;
use crate::program::VecOp;
use crate::tick::snap::Shape;

component! {
    /// `<lineSegment endpoints="$a $b">`.
    tags: ["lineSegment"],
    flags: [copyable, located],
    renders: InGraph,
    props {
        x1: by_planner { rendered },
        y1: by_planner { rendered },
        x2: by_planner { rendered },
        y2: by_planner { rendered },
        // Its midpoint (a request translates it), slope (a request turns it
        // about its midpoint) and length (a request scales it about its
        // midpoint).
        mx: by_planner,
        my: by_planner,
        slope: by_planner,
        length: by_planner,
        // Whether a whole drag, and an endpoint's, may move it (ADR 0070).
        draggable: by_planner { rendered, boolean },
        endpointsDraggable: by_planner { rendered, boolean },
        // 1 when a midpoint, slope or length places it, so a renderer's
        // drag of one end asks for the other where it is, as the current
        // core's moveLineSegment does.
        basedOnSlopeOrMidpoint: by_planner { rendered },
        // How many coordinates its endpoints have: two, or three where one
        // is written with three (ADR 0137).
        numDimensions: by_planner,
        // Where its label sits (ADR 0089).
        labelPosition: choice(crate::components::LINE_LABEL_POSITIONS) { rendered },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        // Attributes read back as the current core shows them (ADR 0124).
        labelIsName: echo("false"),
        applyStyleToLabel: echo("false"),
        maskLabel: echo("false"),
        addControls: echo_choice(&["endpoints", "none", "true=endpoints", "false=none"]),
        showCoordsWhenDragging: echo("true"),
        controlOrder: echo("0"),
        // Its points and its center in a shape in space, as math (ADR
        // 0137, amended); read by a reference to one whole or to its
        // third coordinate, never planned in the plane.
        inSpace: by_planner { unnamed },
    }
    combined_props {
        midpoint: [mx, my],
        // The current core's names of its two points.
        endpoint1: [x1, y1],
        endpoint2: [x2, y2],
    }
    list {
        names: [points, endpoints],
        item: point,
        points: [[x1, y1], [x2, y2]],
        // An endpoint drag requests one, a whole-segment drag both.
        interactive: true,
    }
    // Its style overrides (ADR 0084), over its style's.
    presentation { lineStyle, lineWidth, applyStyleToLabel, maskLabel, showCoordsWhenDragging, addControls, controlOrder }
    sticky: Shape::Open,
    // A point constrained to a segment is projected onto its line (as
    // the current core's segment is not yet clamped here).
    constrain_target { ports: [x1, y1, x2, y2], shape: Segment }
    attributes {
        endpoints: FirstPoints(2),
        midpoint: Point,
        slope: Scalar,
        length: Scalar,
        midpointOffset: Scalar,
        draggable: Flag(true),
        endpointsDraggable: OptFlag,
    }
    // A click or a focus changes nothing of it; a button may wait on one
    // (`triggerWhenObjectsClicked`, ADR 0042).
    actions { lineSegmentClicked: super::point::nothing [Click], lineSegmentFocused: super::point::nothing [Focus] }
    params {
        // A missing endpoint's coordinates.
        ESS1X, ESS1Y, ESS2X, ESS2Y,
        // The slope and signed length that place it when no attribute
        // gives them.
        SLOPE, LENGTH,
    }
    children: None,
    planner: Plan(plan),
}

/// The position of `x1`: the first endpoint's x-coordinate.
pub const X1: usize = Props::AT.x1;
/// The position of `y1`: the first endpoint's y-coordinate.
pub const Y1: usize = Props::AT.y1;
/// The position of `x2`: the second endpoint's x-coordinate.
pub const X2: usize = Props::AT.x2;
/// The position of `y2`: the second endpoint's y-coordinate.
pub const Y2: usize = Props::AT.y2;
// Read as (x, y) pairs by a sticky group, like a point's.
const _: () = assert!(
    Y1 == X1 + 1 && X2 == X1 + 2 && Y2 == X1 + 3,
    "a segment's endpoints must be x1 y1 x2 y2"
);

/// Warns at each placing attribute the segment does not use, which the
/// DoenetML shows is ignored (DIAGNOSTICS-2.8, #4071): `slope`, `length`,
/// `midpoint` and `midpointOffset` beside two endpoints, `slope` and
/// `length` beside one endpoint and a midpoint, a `midpointOffset` with
/// no midpoint, and endpoints past the second.
fn ignored_attributes(ctx: &mut PlanCtx<'_, '_>, attrs: &Attrs) {
    let (n_ends, midpoint) = (attrs.endpoints.len(), attrs.midpoint.is_some());
    let (slope, length) = (attrs.slope.is_some(), attrs.length.is_some());
    let offset = attrs.midpointOffset.is_some();
    // The current core's codes: its message names the attributes as a
    // list, here each one at its own attribute (CORE-REQUESTS row 153).
    let (ignored, code, when): (Vec<&'static str>, &'static str, &str) =
        if (slope || length || midpoint) && n_ends >= 2 {
            (
                [
                    ("slope", slope),
                    ("length", length),
                    ("midpoint", midpoint),
                    ("midpointOffset", offset),
                ]
                .iter()
                .filter(|(_, on)| *on)
                .map(|(n, _)| *n)
                .collect(),
                "doenet-i0001",
                "is ignored when two endpoints are specified",
            )
        } else if !midpoint && offset {
            (
                vec!["midpointOffset"],
                "doenet-i0002",
                "has no effect without a midpoint",
            )
        } else if n_ends == 1 && midpoint && (slope || length) {
            (
                [("slope", slope), ("length", length)]
                    .iter()
                    .filter(|(_, on)| *on)
                    .map(|(n, _)| *n)
                    .collect(),
                "doenet-i0003",
                "is ignored when an endpoint and a midpoint are both specified",
            )
        } else {
            (Vec::new(), "", "")
        };
    for name in ignored {
        ctx.warn_listing_at_attribute(
            name,
            code,
            &format!("{name} {when}"),
            &[],
            vec![("attributes", vec![name.to_string()])],
        );
    }
    if n_ends > 2 {
        ctx.warn_at_attribute(
            "endpoints",
            crate::diagnostics::IGNORED,
            "only the first two endpoints are used: a segment has two",
            &crate::diagnostics::past_the("endpoints", 2),
        );
    }
}

/// Plans a segment from its `endpoints`: the first two points it names,
/// each defaulted when missing. With fewer than two, a `midpoint`,
/// `slope` or `length` places it, as the current core's cases do: one
/// endpoint and the midpoint (`SegmentMirror`); else an anchor, the
/// endpoint, the midpoint or the origin, and a slope (0 by default) and
/// signed length (1) from it (`SegmentPolar`). `midpointOffset` says where
/// along the segment, from -1 at the first end to 1 at the second, the
/// given midpoint sits.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    // A position read from what a reader enters (DIAGNOSTICS-2.9, #5180).
    super::info_if_position_from_input(ctx, Some("endpoints"));

    let at = Props::PORTS;
    let attrs = Attrs::of(ctx.record());
    ignored_attributes(ctx, &attrs);
    let ends = attrs.endpoints;
    // Its ends' third coordinates, where the DoenetML gives one of them, or
    // its midpoint, three.
    let first_z = ends.first().and_then(GivenPoint::z);
    let mut placed_zs: Option<[Source; 2]> = None;
    let mut wiring = ElemWiring::of(ComponentType::LineSegment);
    let midpoint = attrs.midpoint.map(PointAttr::point).transpose()?;
    let placed = midpoint.is_some() || attrs.slope.is_some() || attrs.length.is_some();
    // Where the given midpoint sits along it, from 0 at the first end:
    // `(1 + midpointOffset) / 2`, the offset held in [-1, 1].
    let along = |wiring: &mut ElemWiring| -> Port {
        let Some(offset) = Wire::attr(attr::midpointOffset, attrs.midpointOffset.clone()) else {
            return wiring.hidden(Source::constant(0.5));
        };
        let offset = wiring.hidden_wire(offset);
        let low = wiring.hidden(Source::computed_k(OpSpec::Max, offset, -1.0));
        let held = wiring.hidden(Source::computed_k(OpSpec::Min, low, 1.0));
        let shifted = wiring.hidden(Source::computed_k(OpSpec::Add, held, 1.0));
        wiring.hidden(Source::computed_k(OpSpec::Mul, shifted, 0.5))
    };
    let placed = placed && ends.len() < 2;
    // An offset read from what a reader enters can be no number, which
    // leaves the segment blank, and with one endpoint -1, which leaves its
    // second blank: an info at it, at load (DIAGNOSTICS-2.9, #5180).
    if placed
        && midpoint.is_some()
        && let Some(source) = attrs.midpointOffset.as_ref()
    {
        let one_end = ends.len() == 1;
        let valid = move |v: f64| v.is_finite() && !(one_end && v <= -1.0);
        if ctx.input_may_leave_invalid(source, valid).is_some() {
            ctx.info_at_attribute(
                Some("midpointOffset"),
                "cells-setting-default",
                "`midpointOffset` is read from what a reader enters: while that is no number, the segment is blank",
                &crate::diagnostics::meanwhile_args(
                    "midpointOffset",
                    crate::diagnostics::Meanwhile::Blank,
                ),
            );
        }
    }
    let [x1, y1, x2, y2] = match (ends.as_slice(), &midpoint) {
        (ends, _) if !placed => {
            let first = ([param::ESS1X, param::ESS1Y], DEFAULT_FIRST_POINT);
            let second = ([param::ESS2X, param::ESS2Y], DEFAULT_SECOND_POINT);
            let (p, q) = (ends.first(), ends.get(1));
            let end = super::line::end_or_default;
            let [x1, y1] = end(ctx, &mut wiring, p, attr::endpoints, 0, first)?;
            let [x2, y2] = end(ctx, &mut wiring, q, attr::endpoints, 1, second)?;
            [x1, y1, x2, y2]
        }
        ([e1], Some(m)) => {
            let mut args = wiring.hidden_point_of(e1, attr::endpoints, 0).to_vec();
            args.extend(wiring.hidden_point_of(m, attr::midpoint, 0));
            let t = along(&mut wiring);
            args.push(t);
            // In space, the second end's third coordinate is where the
            // midpoint's sits along it too; one of two coordinates is
            // padded with 0, as an endpoint is (#2989).
            let mid_z = match m {
                GivenPoint::Ref(p) if ctx.names_three(*p) => Some(Source::coord(*p, 2)),
                _ => None,
            };
            if first_z.is_some() || mid_z.is_some() {
                let (name, padded) = match &first_z {
                    None => ("endpoints", true),
                    Some(_) => ("midpoint", mid_z.is_none()),
                };
                if padded {
                    ctx.warn_at_attribute(
                        name,
                        "cells-padded-coordinate",
                        &format!(
                            "a point of `{name}` has two coordinates beside one of three: its third is 0"
                        ),
                        &[("attribute", name.to_string())],
                    );
                }
                let mut z =
                    |z: Option<Source>| wiring.hidden(z.unwrap_or_else(|| Source::constant(0.0)));
                let (z1, mz) = (z(first_z), z(mid_z));
                let rise = wiring.hidden(Source::computed(OpSpec::Sub, vec![mz, z1]));
                let rise = wiring.hidden(Source::computed(OpSpec::Div, vec![rise, t]));
                placed_zs = Some([
                    Source::own(z1),
                    Source::computed(OpSpec::Add, vec![z1, rise]),
                ]);
            }
            ends_of(VecOp::SegmentMirror, args)
        }
        (ends, m) => {
            let (anchor, t) = match (ends.first(), m) {
                (Some(e1), _) => (wiring.hidden_point_of(e1, attr::endpoints, 0), None),
                (None, Some(m)) => (wiring.hidden_point_of(m, attr::midpoint, 0), Some(())),
                (None, None) => {
                    let origin = ([param::ESS1X, param::ESS1Y], [0.0, 0.0]);
                    let p = Wire::point_or_default(None, attr::endpoints, 0, origin);
                    (p.map(|w| wiring.hidden_wire(w)), None)
                }
            };
            // A slope and a length place it in the plane.
            let third = |p: &GivenPoint| {
                p.z().is_some() || matches!(p, GivenPoint::Ref(p) if ctx.names_three(*p))
            };
            let name = if ends.is_empty() {
                "midpoint"
            } else {
                "endpoints"
            };
            if ends.first().or(m.as_ref()).is_some_and(third) {
                ctx.warn_at_attribute(
                    name,
                    "cells-dropped-coordinate",
                    &format!(
                        "a point of `{name}` has a third coordinate, which is dropped: a slope and a length place the segment in the plane"
                    ),
                    &[
                        ("reason", "slope".to_string()),
                        ("attribute", name.to_string()),
                    ],
                );
            }
            let slope_written = attrs.slope.is_some();
            let slope = Wire::attr(attr::slope, attrs.slope.clone())
                .unwrap_or_else(|| Wire::param(param::SLOPE, 0.0));
            let length = Wire::attr(attr::length, attrs.length.clone())
                .unwrap_or_else(|| Wire::param(param::LENGTH, 1.0));
            let mut args = anchor.to_vec();
            args.push(wiring.hidden_wire(slope));
            args.push(wiring.hidden_wire(length));
            // An end is the anchor at 0; a midpoint sits where its offset
            // says.
            let t = match t {
                Some(()) => along(&mut wiring),
                None => wiring.hidden(Source::constant(0.0)),
            };
            args.push(t);
            ends_of(VecOp::SegmentPolar { slope_written }, args)
        }
    };
    // The points it is in space by: its ends as written, or as placed.
    let given: Vec<GivenPoint> = match placed_zs {
        Some([z1, z2]) => vec![
            GivenPoint::Tuple3([Source::own(at.x1), Source::own(at.y1), z1]),
            GivenPoint::Tuple3([Source::own(at.x2), Source::own(at.y2), z2]),
        ],
        None if placed => Vec::new(),
        None => ends.into_iter().take(2).collect(),
    };
    let ends = vec![at.x1, at.y1, at.x2, at.y2];
    let [mx, my] = ElemWiring::vector([at.mx, at.my], VecOp::Centroid { n: 2 }, ends.clone());
    let [mut slope, mut length] =
        ElemWiring::vector([at.slope, at.length], VecOp::SegmentMeasures, ends);
    // In space (ADR 0137): three coordinates, its ends and its midpoint
    // held as math, and its length over all three.
    let xy = [[at.x1, at.y1], [at.x2, at.y2]];
    let space =
        super::polygon::in_space(ctx, &mut wiring, &given, &xy, Some([at.mx, at.my]), None)?;
    if let Some(space) = &space {
        let (z1, z2) = (space.zs[0], space.zs[1]);
        let mut sum = None;
        for (a, b) in [(at.x1, at.x2), (at.y1, at.y2), (z1, z2)] {
            let d = wiring.hidden(Source::computed(OpSpec::Sub, vec![b, a]));
            let d2 = wiring.hidden(Source::computed(OpSpec::Mul, vec![d, d]));
            sum = Some(match sum {
                None => d2,
                Some(s) => wiring.hidden(Source::computed(OpSpec::Add, vec![s, d2])),
            });
        }
        length = Wire::computed(OpSpec::Sqrt, vec![sum.expect("three coordinates")]);
        // Its slope is one in the plane, as a line's is.
        slope = match space.planar {
            None => Wire::missing(),
            Some(planar) => {
                let ends = vec![at.x1, at.y1, at.x2, at.y2];
                let measures = wiring.hidden_vector(VecOp::SegmentMeasures, ends);
                Wire::computed(
                    OpSpec::Vec(VecOp::Choose { n: 1 }),
                    vec![planar, measures[0]],
                )
            }
        };
    }
    let (num_dimensions, in_space) = super::polygon::Space::wires(space);
    let own_draggable = ctx.draggable(attrs.draggable)?;
    let [draggable, endpoints_draggable] = super::drag::flags(
        ctx,
        own_draggable,
        attr::draggable,
        attrs.endpointsDraggable,
        attr::endpointsDraggable,
        at.draggable,
    );
    wiring.set_planned(Planned {
        x1,
        y1,
        x2,
        y2,
        mx,
        my,
        slope,
        length,
        draggable,
        endpointsDraggable: endpoints_draggable,
        basedOnSlopeOrMidpoint: Wire::constant(if placed { 1.0 } else { 0.0 }),
        numDimensions: num_dimensions,
        inSpace: in_space,
    });
    Ok(wiring)
}

/// The segment's two ends as the outputs of `op` over `args`, at its own
/// endpoint ports.
fn ends_of(op: VecOp, args: Vec<Port>) -> [Wire; 4] {
    let at = Props::PORTS;
    ElemWiring::vector([at.x1, at.y1, at.x2, at.y2], op, args)
}

#[cfg(all(test, feature = "testing"))]
#[path = "segment.spec.rs"]
mod spec;
