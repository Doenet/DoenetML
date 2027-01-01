//! `<triangle>`: a polygon of three vertices, planned as the polygon is. A
//! vertex the author does not give is essential state at its default: the
//! first (0, 1), the second (1, 0), the third (0, 0); a fourth given is not
//! read.

use super::polygon::plan_vertices;
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;
use crate::tick::snap::Shape;

component! {
    /// `<triangle vertices="...">`, optionally rigid, as a polygon.
    tags: ["triangle"],
    flags: [copyable, located],
    renders: InGraph,
    props {
        numVertices: list_len { rendered },
        // The mean of the vertices; the renderer's center handle requests
        // it, and it translates every vertex. The vertices follow, as the
        // list.
        cx: by_planner { interactive },
        cy: by_planner { interactive },
        // Whether a whole drag, and a vertex's, may move it (ADR 0070).
        draggable: by_planner { rendered, boolean },
        verticesDraggable: by_planner { rendered, boolean },
        // Its perimeter and the area it encloses, from its vertices (ADR
        // 0107).
        perimeter: by_planner,
        area: by_planner,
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
        addControls: echo_choice(&["center", "none", "true=center", "false=none"]),
        filled: echo("false"),
        controlOrder: echo("0"),
        // Its points' coordinates: two, or three where a vertex is given
        // with three (ADR 0137).
        numDimensions: by_planner,
        // How a drag may move it, as `rigid` decides them over what is
        // written (`plan_vertices`).
        preserveSimilarity: by_planner { boolean },
        allowDilation: by_planner { boolean },
        // The third coordinates of its vertices, as a polygon's (ADR 0137).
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
        interactive: true,
        rendered: true,
    }
    alternate_names {
        centerX1: cx,
        centerX2: cy,
        // A side for each vertex, as the current core counts them.
        numSides: numVertices,
    }
    // Its style overrides (ADR 0084), over its style's.
    presentation { filled, lineStyle, lineWidth, fillOpacity, fillPatternOpacity, fillStyle, applyStyleToLabel, maskLabel, showCoordsWhenDragging, addControls, controlOrder, rotationHandleVertices }
    sticky: Shape::Closed,
    // A point constrained to it is moved onto its nearest edge (ADR 0080).
    constrain_target { polygon: true, vertices: 3 }
    attributes {
        vertices: FirstPoints(3),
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
        polygonClicked: super::point::nothing [Click],
        polygonFocused: super::point::nothing [Focus],
        reflectPolygon: super::polygon::reflect [Act, allowReflection],
        reflectPolyline: super::polygon::reflect [Act, allowReflection],
    }
    params {
        // A missing vertex's coordinates.
        ESS1X, ESS1Y, ESS2X, ESS2Y, ESS3X, ESS3Y,
    }
    children: None,
    planner: Plan(plan),
}

// Planned as a polygon, whose table it shares.
const _: () = assert!(
    Props::AT.numVertices == super::polygon::NUM_VERTICES
        && Props::AT.cx == super::polygon::CX
        && Props::AT.cy == super::polygon::CY
        && Props::AT.draggable == super::polygon::DRAGGABLE
        && Props::AT.verticesDraggable == super::polygon::VERTICES_DRAGGABLE
        && Props::AT.perimeter == super::polygon::PERIMETER
        && Props::AT.area == super::polygon::AREA,
    "a triangle's props must be laid out as a polygon's"
);

/// Plans a triangle: a polygon whose three vertices have defaults.
/// Vertices past the third are ignored, a warning at `vertices`
/// (triangle.overspecified, #4071).
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    use param::*;
    if Attrs::of(ctx.record()).vertices.len() > 3 {
        ctx.warn_at_attribute(
            "vertices",
            crate::diagnostics::IGNORED,
            "only the first three vertices are used: a triangle has three",
            &crate::diagnostics::past_the("vertices", 3),
        );
    }
    let mut wiring = plan_vertices(
        ctx,
        ComponentType::Triangle,
        &[
            ([ESS1X, ESS1Y], [0.0, 1.0]),
            ([ESS2X, ESS2Y], [1.0, 0.0]),
            ([ESS3X, ESS3Y], [0.0, 0.0]),
        ],
    )?;
    let allowed = Attrs::of(ctx.record()).allowReflection;
    wiring.set_planned([(
        Props::PORTS.allowReflection,
        Wire::scalar(allowed, GivenId::Attr(attr::allowReflection, 0)),
    )]);
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "triangle.spec.rs"]
mod spec;
