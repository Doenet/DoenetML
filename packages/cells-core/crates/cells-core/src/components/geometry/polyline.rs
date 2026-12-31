//! `<polyline>`: an open polygon, planned as the polygon is (its vertices
//! its list, rigid or similar as a polygon may be), with its `length`, the
//! sum of its edges'.

use super::polygon::plan_vertices;
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;
use crate::tick::snap::Shape;

component! {
    /// `<polyline vertices="...">`, as a polygon whose last vertex is not
    /// joined to its first.
    tags: ["polyline"],
    flags: [copyable, located],
    renders: InGraph,
    // Its vertices the points of a repeat's iterations (ADR 0075).
    over_iterations: PolylineOverIterations,
    props {
        numVertices: list_len { rendered },
        // The mean of the vertices, as a polygon's.
        cx: by_planner { interactive },
        cy: by_planner { interactive },
        // Whether a whole drag, and a vertex's, may move it (ADR 0070).
        draggable: by_planner { rendered, boolean },
        verticesDraggable: by_planner { rendered, boolean },
        // The sum of its edges' lengths.
        length: by_planner,
        // Whether its reflect action may reflect it (ADR 0107).
        allowReflection: by_planner { boolean, read_by_action },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        // Attributes read back as the current core shows them (ADR 0124).
        labelIsName: echo("false"),
        applyStyleToLabel: echo("false"),
        maskLabel: echo("false"),
        showCoordsWhenDragging: echo("true"),
        rigid: echo("false"),
        allowRotation: echo("true"),
        allowTranslation: echo("true"),
        // Its points' coordinates: two, or three where a vertex is written with three (ADR 0137).
        numDimensions: by_planner,
        // How a drag may move it, as `rigid` decides them over what is
        // written (`plan_vertices`).
        preserveSimilarity: by_planner { boolean },
        allowDilation: by_planner { boolean },
        // Its points and its center in a shape in space, as math (ADR
        // 0137, amended); read by a reference to one whole or to its
        // third coordinate, never planned in the plane.
        inSpace: by_planner { unnamed },
    }
    combined_props {
        center: [cx, cy],
    }
    list {
        names: [vertices],
        item: vertex,
        coords: [x, y],
        alternate_name: vertexX,
        attribute: vertices,
        // A vertex drag requests one, a whole drag all; the renderer
        // draws every one.
        interactive: true,
        rendered: true,
    }
    alternate_names {
        centerX1: cx,
        centerX2: cy,
    }
    // Its style overrides (ADR 0084), over its style's.
    presentation { lineStyle, lineWidth, applyStyleToLabel, maskLabel, showCoordsWhenDragging, rotationHandleVertices }
    sticky: Shape::Open,
    // A point constrained to it is moved onto its nearest edge (ADR 0080).
    constrain_target { polygon: false }
    attributes {
        vertices: SpatialPoints,
        rigid: Bool(false),
        preserveSimilarity: Bool(false),
        rotationCenter: Point,
        rotateAround: Text,
        rotationVertex: Number(1.0),
        minShrink: Number(0.1),
        allowDilation: Bool(true),
        allowRotation: Bool(true),
        allowTranslation: Bool(true),
        allowReflection: Flag(true),
        draggable: Flag(true),
        verticesDraggable: OptFlag,
    }
    // A click or a focus changes nothing of it; a button may wait on one
    // (`triggerWhenObjectsClicked`, ADR 0042).
    actions {
        polylineClicked: super::point::nothing [Click],
        polylineFocused: super::point::nothing [Focus],
        reflectPolyline: super::polygon::reflect [Act, allowReflection],
    }
    children: None,
    planner: Plan(plan),
}

// Planned as a polygon, whose table it shares up to `length`.
const _: () = assert!(
    Props::AT.numVertices == super::polygon::NUM_VERTICES
        && Props::AT.cx == super::polygon::CX
        && Props::AT.cy == super::polygon::CY
        && Props::AT.draggable == super::polygon::DRAGGABLE
        && Props::AT.verticesDraggable == super::polygon::VERTICES_DRAGGABLE,
    "a polyline's props must be laid out as a polygon's"
);

/// Plans a polyline as a polygon, then its length: the sum over its edges
/// of `sqrt(dx^2 + dy^2)`, 0 with no vertex or one (#4140).
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    // A position read from what a reader enters (DIAGNOSTICS-2.9, #5180).
    super::info_if_position_from_input(ctx, Some("vertices"));

    let mut wiring = plan_vertices(ctx, ComponentType::Polyline, &[])?;
    let vertices: Vec<[Port; 2]> = wiring.items().collect();
    // In space its length, over pairs here, is blank (ADR 0137).
    let spatial = Attrs::of(ctx.record())
        .vertices
        .iter()
        .any(|v| v.z().is_some());
    let length = match &vertices[..] {
        _ if spatial => Wire::absent(),
        [] | [_] => Wire::constant(0.0),
        _ => {
            let mut total = None;
            for pair in vertices.windows(2) {
                let [[x1, y1], [x2, y2]] = [pair[0], pair[1]];
                let dx = wiring.hidden(Source::computed(OpSpec::Sub, vec![x2, x1]));
                let dy = wiring.hidden(Source::computed(OpSpec::Sub, vec![y2, y1]));
                let dx2 = wiring.hidden(Source::computed(OpSpec::Mul, vec![dx, dx]));
                let dy2 = wiring.hidden(Source::computed(OpSpec::Mul, vec![dy, dy]));
                let sq = wiring.hidden(Source::computed(OpSpec::Add, vec![dx2, dy2]));
                let edge = wiring.hidden(Source::computed(OpSpec::Sqrt, vec![sq]));
                total = Some(match total {
                    None => edge,
                    Some(t) => wiring.hidden(Source::computed(OpSpec::Add, vec![t, edge])),
                });
            }
            Wire::from(Source::own(total.expect("an edge")))
        }
    };
    let allowed = Attrs::of(ctx.record()).allowReflection;
    wiring.set_planned([
        (Props::PORTS.length, length),
        (
            Props::PORTS.allowReflection,
            Wire::scalar(allowed, GivenId::Attr(attr::allowReflection, 0)),
        ),
    ]);
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "polyline.spec.rs"]
mod spec;
