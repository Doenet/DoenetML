//! `<rectangle>`: its definition and its planner. An axis-aligned rectangle
//! is two opposite corners, the first and third vertices, given as
//! vertices, or by a vertex or the center with the other or a size.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;
use crate::limits::byte;
use crate::program::{PairBy, RigidOpts, VecOp};

component! {
    /// `<rectangle vertices="(0,0) (4,2)"/>`, or by its `center`, `width`
    /// and `height`: four vertices counterclockwise from the first, the
    /// third opposite it. Drawn as a polygon.
    tags: ["rectangle"],
    flags: [copyable, located],
    renders: InGraph,
    props {
        numVertices: list_len { rendered },
        // The midpoint of the opposite corners; a request on it translates
        // the rectangle.
        cx: by_planner,
        cy: by_planner,
        width: by_planner,
        height: by_planner,
        area: computed(OpSpec::Mul, [width, height]),
        perimeter: by_planner,
        // Whether a whole drag, and a vertex's, may move it (ADR 0070).
        draggable: by_planner { rendered, boolean },
        verticesDraggable: by_planner { rendered, boolean },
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
        // Whether a drag keeps its shape, scaled: `rigid` keeps it too.
        preserveSimilarity: by_planner { boolean },
        allowDilation: echo("true"),
        allowReflection: echo("true"),
        addControls: echo_choice(&["centerwidthandheight=centerWidthAndHeight", "center", "widthandheight=widthAndHeight", "none", "true=centerWidthAndHeight", "false=none"]),
        filled: echo("false"),
        controlOrder: echo("0"),
        // Its points' coordinates: two, as its points' are here (#2989).
        numDimensions: computed(OpSpec::Copy, [(2.0)]),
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
        // A vertex drag requests one, a whole-rectangle drag all; the
        // renderer draws every one.
        interactive: true,
        rendered: true,
    }
    alternate_names {
        centerX1: cx,
        centerX2: cy,
        // A side for each vertex, as the current core counts them.
        numSides: numVertices,
    }
    // A point constrained to it is moved onto its nearest edge (ADR 0080).
    // Its style overrides (ADR 0084), over its style's.
    presentation { filled, lineStyle, lineWidth, fillOpacity, fillPatternOpacity, fillStyle, applyStyleToLabel, maskLabel, showCoordsWhenDragging, addControls, controlOrder, rotationHandleVertices }
    constrain_target { polygon: true, vertices: 4 }
    attributes {
        vertices: PlanarPoints,
        center: Point,
        width: Scalar,
        height: Scalar,
        draggable: Flag(true),
        verticesDraggable: OptFlag,
        // A drag of a rigid rectangle translates it, of a similar one
        // scales it too, about `rotateAround`'s pivot and no smaller than
        // `minShrink` (#4063). Never turned: it stays axis-aligned.
        rigid: Bool(false),
        preserveSimilarity: Bool(false),
        rotationCenter: Point,
        rotateAround: Text,
        rotationVertex: Number(1.0),
        minShrink: Number(0.1),
        allowDilation: Bool(true),
        allowTranslation: Bool(true),
        // Read as the current core reads them on a rectangle: not at all,
        // since its drag never turns or reflects it.
        allowRotation: Bool(true),
        allowReflection: Bool(true),
    }
    // A click or a focus changes nothing of it; a button may wait on one
    // (`triggerWhenObjectsClicked`, ADR 0042).
    actions { polygonClicked: super::point::nothing [Click], polygonFocused: super::point::nothing [Focus] }
    params {
        // The first vertex when neither it nor the center is given.
        ESS1X, ESS1Y,
    }
    children: None,
    planner: Plan(plan),
}

/// Plans a rectangle from its first two `vertices` (its first and third),
/// or one vertex and the `center`, or one vertex or the center and the
/// `width` and `height` (each 1 by default), as the current core does. A
/// size given with two corners is not used.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let at = Props::PORTS;
    let attrs = Attrs::of(ctx.record());
    let vertices = attrs.vertices;
    // What the DoenetML shows is ignored, a warning at it (DIAGNOSTICS-2.8,
    // #4071): beside two corners, the center and the size; beside a
    // corner and the center, the size; corners past the second.
    let ignored: &[(&str, bool)] = match (vertices.len(), attrs.center.is_some()) {
        (2.., _) => &[
            ("center", attrs.center.is_some()),
            ("width", attrs.width.is_some()),
            ("height", attrs.height.is_some()),
        ],
        (1, true) => &[
            ("width", attrs.width.is_some()),
            ("height", attrs.height.is_some()),
        ],
        _ => &[],
    };
    // Only what the element writes itself: one an extend takes from its
    // referent is no attribute written here.
    let written: Vec<&str> = ignored
        .iter()
        .filter(|&&(name, on)| on && ctx.written_attr_nodes(name).is_some())
        .map(|&(name, _)| name)
        .collect();
    for name in written {
        ctx.warn_at_attribute(
            name,
            crate::diagnostics::IGNORED,
            &format!("{name} is ignored: the corners and center written place the rectangle"),
            &crate::diagnostics::ignored(name, "corners"),
        );
    }
    if vertices.len() > 2 {
        ctx.warn_at_attribute(
            "vertices",
            crate::diagnostics::IGNORED,
            "only the first two vertices are used: they are the rectangle's opposite corners",
            &crate::diagnostics::past_the("vertices", 2),
        );
    }
    let center = super::in_plane(ctx, "center", attrs.center)?;
    let mut wiring = ElemWiring::with_list(ComponentType::Rectangle, 4);
    let size = |wiring: &mut ElemWiring| -> [Port; 2] {
        let side = |source: Option<Source>, a: Attr| {
            Wire::attr(a, source).unwrap_or_else(|| Wire::given_by(a, 1.0))
        };
        [
            wiring.hidden_wire(side(attrs.width.clone(), attr::width)),
            wiring.hidden_wire(side(attrs.height.clone(), attr::height)),
        ]
    };
    // The two opposite corners, `[px, py, qx, qy]`.
    let corners: [Port; 4] = if let [v1, v3, ..] = vertices.as_slice() {
        let [px, py] = wiring.hidden_point_of(v1, attr::vertices, 0);
        let [qx, qy] = wiring.hidden_point_of(v3, attr::vertices, 1);
        // One group, so a whole drag against a constrained corner moves
        // the other with it, as the current core's movePolygon does.
        let by = PairBy::Points;
        let ports = wiring.hidden_vector(VecOp::Pair { by, dim: 2 }, vec![px, py, qx, qy]);
        [ports[0], ports[1], ports[2], ports[3]]
    } else {
        let (p, by) = match (vertices.first(), &center) {
            (Some(v), Some(c)) => {
                let [px, py] = wiring.hidden_point_of(v, attr::vertices, 0);
                let [cx, cy] = wiring.hidden_point_of(c, attr::center, 0);
                ([px, py, cx, cy], PairBy::CornerMirror)
            }
            (Some(v), None) => {
                let [px, py] = wiring.hidden_point_of(v, attr::vertices, 0);
                let [w, h] = size(&mut wiring);
                ([px, py, w, h], square(ctx))
            }
            (None, Some(c)) => {
                let [cx, cy] = wiring.hidden_point_of(c, attr::center, 0);
                let [w, h] = size(&mut wiring);
                let by = match square(ctx) {
                    PairBy::Square => PairBy::SquareCenter,
                    _ => PairBy::Center,
                };
                ([cx, cy, w, h], by)
            }
            (None, None) => {
                let [px, py] = Wire::point_or_default(
                    None,
                    attr::vertices,
                    0,
                    ([param::ESS1X, param::ESS1Y], [0.0, 0.0]),
                )
                .map(|w| wiring.hidden_wire(w));
                let [w, h] = size(&mut wiring);
                ([px, py, w, h], square(ctx))
            }
        };
        if matches!(by, PairBy::Square | PairBy::SquareCenter) {
            // One side, the one the other size reads (#5285).
            let [px, py, w, h] = p;
            let side = if reads_size(ctx, "width", "height") {
                h
            } else {
                w
            };
            let ports = wiring.hidden_vector(VecOp::Pair { by, dim: 2 }, vec![px, py, side, side]);
            [ports[0], ports[1], ports[2], ports[3]]
        } else if by == PairBy::CornerMirror {
            let ports = wiring.hidden_vector(VecOp::Pair { by, dim: 2 }, p.to_vec());
            [ports[0], ports[1], ports[2], ports[3]]
        } else {
            // A point and a size: each axis apart, so that one size may
            // read the other (`height="$R.width"`) without a loop.
            let [px, py, w, h] = p;
            let x = wiring.hidden_vector(VecOp::Pair { by, dim: 1 }, vec![px, w]);
            let y = wiring.hidden_vector(VecOp::Pair { by, dim: 1 }, vec![py, h]);
            [x[0], y[0], x[1], y[1]]
        }
    };
    let [px, py, qx, qy] = corners;
    let [cx, cy] = ElemWiring::vector([at.cx, at.cy], VecOp::Centroid { n: 2 }, corners.to_vec());
    // Blanks where a corner's coordinate isn't a number
    // (rectangle.properties, #5838).
    let missing = crate::program::MISSING;
    let mut extent = |p: Port, q: Port| {
        let size = wiring.hidden_vector(VecOp::Extent, vec![p, q])[0];
        Wire::from(Source::computed_k(OpSpec::NanTo, size, missing))
    };
    let (width, height) = (extent(px, qx), extent(py, qy));
    let own_draggable = ctx.draggable(attrs.draggable.clone())?;
    let [draggable, vertices_draggable] = super::drag::flags(
        ctx,
        own_draggable,
        attr::draggable,
        attrs.verticesDraggable.clone(),
        attr::verticesDraggable,
        at.draggable,
    );
    let half_perimeter = wiring.hidden(Source::computed(OpSpec::Add, vec![at.width, at.height]));
    wiring.set_planned(Planned {
        cx,
        cy,
        width,
        height,
        perimeter: Source::computed_k(OpSpec::Mul, half_perimeter, 2.0).into(),
        draggable,
        verticesDraggable: vertices_draggable,
        preserveSimilarity: Wire::constant(f64::from(u8::from(
            attrs.rigid || attrs.preserveSimilarity,
        ))),
    });
    let corners = [(px, py), (qx, py), (qx, qy), (px, qy)];
    let (rigid, similar) = (attrs.rigid, attrs.preserveSimilarity);
    if !(rigid || similar) {
        let corner = |(x, y): (Port, Port)| [Wire::own(x), Wire::own(y)];
        wiring.set_list(corners.map(corner).to_vec());
        return Ok(wiring);
    }
    // Rigid or similar: one instruction owns the four vertices, as a
    // rigid polygon's does, and writes back to the corners they come from.
    let rotate_around = attrs.rotateAround.unwrap_or_default();
    let pivot_point = match attrs.rotationCenter {
        Some(p) if super::polygon::rotates_about_point(&rotate_around) => Some(p.point()?),
        _ => None,
    };
    let opts = RigidOpts {
        dilate: !rigid && attrs.allowDilation,
        rotate: false,
        translate: attrs.allowTranslation,
        pivot: super::polygon::pivot(&rotate_around, attrs.rotationVertex, pivot_point.is_some()),
        counted: false,
    };
    let mut args: Vec<Port> = corners.iter().flat_map(|&(x, y)| [x, y]).collect();
    match &pivot_point {
        Some(pp) => args.extend(wiring.hidden_point(pp)),
        None => {
            args.push(wiring.hidden(Source::absent()));
            args.push(wiring.hidden(Source::absent()));
        }
    }
    let [first, _] = wiring.item(0);
    let mut outputs = ElemWiring::vector_from(
        first,
        VecOp::Shape { n: byte(4), opts },
        args,
        &[attrs.minShrink],
    )
    .into_iter();
    wiring.set_list(
        (0..4)
            .map(|_| [outputs.next().unwrap(), outputs.next().unwrap()])
            .collect(),
    );
    Ok(wiring)
}

/// Whether size `attr` reads the rectangle's own `other`, as written
/// (`height="$R.width"`).
fn reads_size(ctx: &PlanCtx<'_, '_>, attr: &str, other: &str) -> bool {
    let name = ctx.written_attr_text("name");
    let text = ctx.written_attr_source(attr);
    matches!((name, text), (Some(n), Some(t)) if t.trim() == format!("${}.{other}", n.trim()))
}

/// How a corner and a size pair: as a square's where one size reads the
/// other, or both read one reference (`width="$l" height="$l"`), so that
/// a corner drag's two writes to one side don't fight (rectangle.drag,
/// #5285); else as any rectangle's.
fn square(ctx: &PlanCtx<'_, '_>) -> PairBy {
    let one_ref = match (
        ctx.written_attr_source("width"),
        ctx.written_attr_source("height"),
    ) {
        (Some(w), Some(h)) => {
            let w = w.trim();
            w == h.trim()
                && w.strip_prefix('$').is_some_and(|r| {
                    !r.is_empty() && r.chars().all(|c| c.is_alphanumeric() || "_.".contains(c))
                })
        }
        _ => false,
    };
    if one_ref || reads_size(ctx, "width", "height") || reads_size(ctx, "height", "width") {
        PairBy::Square
    } else {
        PairBy::Corner
    }
}

#[cfg(all(test, feature = "testing"))]
#[path = "rectangle.spec.rs"]
mod spec;
