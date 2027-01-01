//! `<regularPolygon>`: its definition, its planner and its vertex. Its
//! vertices turn about its center from its first vertex, which come from
//! the center and a vertex, two adjacent vertices, or one of the two and
//! a size. How many it has is a structural count (ADR 0091): the
//! vertices are its iterations' points, so a change of the count rebuilds
//! the document, as a `<sequence to="$n">`'s does (ADR 0041, step 4).

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;
use crate::limits::MAX_PLACED_VERTICES;
use crate::program::{RegularBy, VecOp};

component! {
    /// `<regularPolygon numVertices="5" center="(1,2)" circumRadius="3"/>`:
    /// its vertices, counterclockwise from the first, its center and its
    /// sizes. Its number of vertices is state, the literal written only
    /// its first value (ADR 0091): a structural count, its vertices one
    /// point per iteration, which a change rebuilds. Drawn as a polygon.
    tags: ["regularPolygon"],
    flags: [copyable, located, derived_items],
    renders: InGraph,
    structure: Repeat { count: numVertices },
    // A vertex per iteration, turned about the center from the first.
    item: Point(vertex),
    items_named { names: [vertices], one: vertex }
    props {
        // A whole number from 0 to the most vertices a polygon has.
        numVertices: by_planner { rendered },
        // Its center and its first vertex, from which every vertex turns;
        // a request on the center translates it, and a whole drag asks for
        // the center and the first vertex (the bridge's movePolygon).
        cx: by_planner { interactive },
        cy: by_planner { interactive },
        firstVertexX: by_planner,
        firstVertexY: by_planner,
        circumradius: by_planner,
        inradius: by_planner,
        sideLength: by_planner,
        perimeter: by_planner,
        area: by_planner,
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
        allowReflection: echo("true"),
        // A drag keeps its shape, scaled: always (the current core's).
        preserveSimilarity: computed(OpSpec::Copy, [(1.0)]) { boolean },
        allowDilation: echo("true"),
        addControls: echo_choice(&["centerandradius=centerAndRadius", "center", "radius", "none", "true=centerAndRadius", "false=none"]),
        filled: echo("false"),
        controlOrder: echo("0"),
        // Its points' coordinates: two, as its points' are here (#2989).
        numDimensions: computed(OpSpec::Copy, [(2.0)]),
    }
    combined_props {
        center: [cx, cy],
    }
    alternate_names {
        centerX1: cx,
        centerX2: cy,
        numSides: numVertices,
        radius: circumradius,
        apothem: inradius,
        circumRadius: circumradius,
        inRadius: inradius,
    }
    // Its style overrides (ADR 0084), over its style's.
    presentation { filled, lineStyle, lineWidth, fillOpacity, fillPatternOpacity, fillStyle, applyStyleToLabel, maskLabel, showCoordsWhenDragging, addControls, controlOrder }
    attributes {
        vertices: PlanarPoints,
        center: Point,
        numVertices: Scalar,
        numSides: Scalar,
        circumradius: Scalar,
        radius: Scalar,
        inradius: Scalar,
        apothem: Scalar,
        sideLength: Scalar,
        perimeter: Scalar,
        area: Scalar,
        draggable: Flag(true),
        verticesDraggable: OptFlag,
        // A polygon's drag settings, read as the current core reads them on
        // a regular polygon: not at all, since a drag of a vertex always
        // turns and scales it about its center, and a whole drag moves it.
        rigid: Bool(false),
        rotationHandleVertices: Text,
        rotateAround: Text,
        rotationCenter: Point,
        rotationVertex: Number(1.0),
        allowRotation: Bool(true),
        allowTranslation: Bool(true),
        allowDilation: Bool(true),
        minShrink: Number(0.1),
        allowReflection: Bool(true),
    }
    // A click or a focus changes nothing of it; a button may wait on one
    // (`triggerWhenObjectsClicked`, ADR 0042).
    actions { polygonClicked: super::point::nothing [Click], polygonFocused: super::point::nothing [Focus] }
    params {
        // The number of vertices when none is written; the center when
        // not given, the direction from it (or, given a vertex, toward it)
        // of the first vertex, and the circumradius when no size is given.
        NUM_VERTICES, ESSCX, ESSCY, DIRX, DIRY, CIRCUMRADIUS,
    }
    children: None,
    planner: Plan(plan),
}

/// Which output of `VecOp::RegularSizes` each size attribute gives, after
/// the circumradius's two spellings.
const SIZES: [(Attr, u8); 5] = [
    (attr::inradius, 0),
    (attr::apothem, 0),
    (attr::sideLength, 1),
    (attr::perimeter, 2),
    (attr::area, 3),
];

/// A warning at each attribute written on the element that its placement
/// doesn't use (regularPolygon.overspecified, DIAGNOSTICS-2.8, #4071), of
/// `vertices` points given, `center` given or not: `numSides` beside
/// `numVertices`; points of `vertices` past those used, one with a center,
/// else two; every measure where those points size it, else each after the
/// first of them in [`MEASURES`]' order.
fn warn_unused(ctx: &mut PlanCtx<'_, '_>, vertices: usize, center: bool) {
    use crate::diagnostics::{IGNORED, ignored, ignored_beside};
    // Written empty is as if not written (regularPolygon.overspecified).
    let written = |ctx: &PlanCtx<'_, '_>, name: &str| {
        ctx.written_attr_nodes(name).is_some_and(|n| !n.is_empty())
            && ctx
                .written_attr_text(name)
                .is_none_or(|t| !t.trim().is_empty())
    };
    if written(ctx, "numVertices") && written(ctx, "numSides") {
        ctx.warn_at_attribute(
            "numSides",
            IGNORED,
            "The `numSides` attribute is ignored, because `numVertices` takes its place.",
            &ignored_beside("numSides", "numVertices"),
        );
    }
    let used = if center { 1 } else { 2 };
    if vertices > used && written(ctx, "vertices") {
        let mut args = ignored("vertices", "extra");
        args.push(("used", used.to_string()));
        ctx.warn_at_attribute(
            "vertices",
            IGNORED,
            &format!(
                "Only the first {used} points written in `vertices` are used. The rest are ignored."
            ),
            &args,
        );
    }
    let sized = vertices >= used;
    let mut first: Option<&str> = None;
    for name in MEASURES {
        if !written(ctx, name) {
            continue;
        }
        if sized {
            ctx.warn_at_attribute(
                name,
                IGNORED,
                &format!("The `{name}` attribute is ignored, because the points written already place and size the polygon."),
                &ignored(name, "sized"),
            );
        } else if let Some(first) = first {
            ctx.warn_at_attribute(
                name,
                IGNORED,
                &format!("The `{name}` attribute is ignored, because `{first}` takes its place."),
                &ignored_beside(name, first),
            );
        } else {
            first = Some(name);
        }
    }
}

/// A regular polygon's measures, in the order the first written is used.
const MEASURES: [&str; 7] = [
    "circumRadius",
    "radius",
    "inRadius",
    "apothem",
    "sideLength",
    "perimeter",
    "area",
];

/// Plans a regular polygon of `numVertices` (or `numSides`, 3 by default)
/// vertices, as the current core does: from two adjacent `vertices`; from
/// the `center` and the first vertex; or from the first vertex or the
/// center (the origin by default) and a size, the first of
/// `circumradius`, `radius`, `inradius`, `apothem`, `sideLength`,
/// `perimeter` and `area` given (a circumradius of 1 by default), its first
/// vertex to the right of the center. What the way it is given leaves out
/// is not used. Its count is state (the written value is its first), so a
/// size given keeps that size when the count changes, as the current core
/// keeps it; its vertices are its iterations' ([`vertex`]).
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let at = Props::PORTS;
    // A count or a measure read from what a reader enters can be no
    // number, which leaves the polygon blank: an info at it, at load
    // (DIAGNOSTICS-2.9, #5180).
    // A count that is none is read as not written instead
    // (regularPolygon.count).
    for name in ["numVertices", "numSides"] {
        ctx.info_if_reader_decides(
            name,
            crate::diagnostics::Meanwhile::Unwritten,
            &format!("`{name}` is read from what a reader enters: while that is no number, or is negative, it is read as not written"),
        );
    }
    for name in MEASURES {
        ctx.info_if_reader_decides(
            name,
            crate::diagnostics::Meanwhile::Blank,
            &format!("`{name}` is read from what a reader enters: while that is no number, the polygon is blank"),
        );
    }
    super::info_if_position_from_input(ctx, Some("vertices"));
    super::info_if_position_from_input(ctx, Some("center"));
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ComponentType::RegularPolygon);
    // The count: what `numVertices` (else `numSides`) gives, else 3, a
    // student's to change; rounded, and held to the most vertices.
    let given = match (attrs.numVertices.clone(), attrs.numSides.clone()) {
        (Some(s), _) => Wire::scalar(s, GivenId::Attr(attr::numVertices, 0)),
        (None, Some(s)) => Wire::scalar(s, GivenId::Attr(attr::numSides, 0)),
        (None, None) => Wire::param(param::NUM_VERTICES, 3.0),
    };
    // One that is no number, or is negative, is read as not written
    // (regularPolygon.count, #5448).
    for (name, source) in [
        ("numVertices", &attrs.numVertices),
        ("numSides", &attrs.numSides),
    ] {
        if source.is_some() && !super::refuse_untaken(ctx, name, super::Takes::Extended) {
            super::threshold_checks(ctx, None, name, source.as_ref(), false);
        }
    }
    let given = wiring.hidden_wire(given);
    let given = wiring.hidden(Source::computed_k(OpSpec::NanTo, given, 3.0));
    let given = wiring.hidden(Source::computed_k(OpSpec::NonNegTo, given, 3.0));
    let rounded = wiring.hidden(Source::computed(OpSpec::Round, vec![given]));
    let rounded = match attrs.numVertices.as_ref().or(attrs.numSides.as_ref()) {
        None => rounded,
        Some(Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v))) => {
            if v.round() > MAX_PLACED_VERTICES as f64 {
                super::past_most(ctx, MAX_PLACED_VERTICES);
            }
            rounded
        }
        Some(_) => {
            super::places(ctx, MAX_PLACED_VERTICES, MAX_PLACED_VERTICES);
            super::count_read(
                ctx,
                &mut wiring,
                rounded,
                MAX_PLACED_VERTICES,
                MAX_PLACED_VERTICES,
            )
        }
    };
    let lo = wiring.hidden(Source::constant(0.0));
    let hi = wiring.hidden(Source::constant(MAX_PLACED_VERTICES as f64));
    let num_vertices = Wire::computed(OpSpec::Vec(VecOp::Clamp), vec![rounded, lo, hi]);
    let n = at.numVertices;
    let own_draggable = ctx.draggable(attrs.draggable.clone())?;
    let [draggable, vertices_draggable] = super::drag::flags(
        ctx,
        own_draggable,
        attr::draggable,
        attrs.verticesDraggable.clone(),
        attr::verticesDraggable,
        at.draggable,
    );
    warn_unused(ctx, attrs.vertices.len(), attrs.center.is_some());
    let center = match super::number_for_a_point(ctx, "center", &attrs.center) {
        Some(blank) => Some(blank),
        None => super::in_plane(ctx, "center", attrs.center)?,
    };
    // A negative measure is read as not written (regularPolygon.placement,
    // #5485).
    for (name, source) in [
        ("circumRadius", &attrs.circumradius),
        ("radius", &attrs.radius),
        ("inRadius", &attrs.inradius),
        ("apothem", &attrs.apothem),
        ("sideLength", &attrs.sideLength),
        ("perimeter", &attrs.perimeter),
        ("area", &attrs.area),
    ] {
        super::threshold_checks(ctx, None, name, source.as_ref(), false);
    }
    let vertices = attrs.vertices;
    if let (None, [v1, v2, ..]) = (&center, &vertices[..]) {
        super::warn_if_one_place(ctx, "vertices", &[[v1, v2]]);
    }
    // The circumradius from the first size given.
    let circumradius = |wiring: &mut ElemWiring| -> Port {
        for (size, a) in [
            (attrs.circumradius.clone(), attr::circumradius),
            (attrs.radius.clone(), attr::radius),
        ] {
            if let Some(s) = size {
                let given = wiring.hidden_wire(Wire::scalar(s, GivenId::Attr(a, 0)));
                return wiring.hidden(Source::computed_k(OpSpec::NonNegTo, given, 1.0));
            }
        }
        let given = [
            attrs.inradius.clone(),
            attrs.apothem.clone(),
            attrs.sideLength.clone(),
            attrs.perimeter.clone(),
            attrs.area.clone(),
        ];
        for (size, (a, from)) in given.into_iter().zip(SIZES) {
            if let Some(s) = size {
                let given = wiring.hidden_wire(Wire::scalar(s, GivenId::Attr(a, 0)));
                let r = wiring.hidden_vector(VecOp::RegularRadius { from }, vec![given, n])[0];
                return wiring.hidden(Source::computed_k(OpSpec::NonNegTo, r, 1.0));
            }
        }
        wiring.param(param::CIRCUMRADIUS, 1.0)
    };
    // The offset from the center to the first vertex (or back), the
    // circumradius along a direction.
    let offset = |wiring: &mut ElemWiring, toward: f64| -> Vec<Port> {
        let r = circumradius(wiring);
        let zero = wiring.hidden(Source::constant(0.0));
        let ux = wiring.param(param::DIRX, toward);
        let uy = wiring.param(param::DIRY, 0.0);
        wiring.hidden_vector(
            VecOp::PolarDirection {
                perpendicular: false,
            },
            vec![zero, zero, ux, uy, r],
        )
    };
    let point = |wiring: &mut ElemWiring, p: &GivenPoint, a: Attr, k: usize| -> Vec<Port> {
        wiring.hidden_point_of(p, a, k).to_vec()
    };
    let (by, mut args) = match (vertices.as_slice(), &center) {
        ([v1, ..], Some(c)) => {
            let mut args = point(&mut wiring, c, attr::center, 0);
            args.extend(point(&mut wiring, v1, attr::vertices, 0));
            (RegularBy::CenterVertex, args)
        }
        ([v1, v2, ..], None) => {
            let mut args = point(&mut wiring, v1, attr::vertices, 0);
            args.extend(point(&mut wiring, v2, attr::vertices, 1));
            (RegularBy::Adjacent, args)
        }
        // The center is the circumradius to the left of the vertex.
        ([v1], None) => {
            let mut args = point(&mut wiring, v1, attr::vertices, 0);
            args.extend(offset(&mut wiring, -1.0));
            (RegularBy::VertexOffset, args)
        }
        ([], c) => {
            let mut args = match c {
                Some(c) => point(&mut wiring, c, attr::center, 0),
                None => Wire::point_or_default(
                    None,
                    attr::center,
                    0,
                    ([param::ESSCX, param::ESSCY], [0.0, 0.0]),
                )
                .map(|w| wiring.hidden_wire(w))
                .to_vec(),
            };
            args.extend(offset(&mut wiring, 1.0));
            (RegularBy::CenterOffset, args)
        }
    };
    args.push(n);
    // Its center and first vertex, one instruction a request on either
    // inverts (a vertex's lands on the first vertex, `vertex`).
    let [cx, cy, first_x, first_y] = ElemWiring::vector(
        [at.cx, at.cy, at.firstVertexX, at.firstVertexY],
        VecOp::RegularFrame { by },
        args,
    );
    // The circumradius, a circle's about the center through the first
    // vertex, which a request scales; the other sizes from it.
    let circle = wiring.hidden_vector(
        VecOp::CircleCenterPoint,
        vec![at.cx, at.cy, at.firstVertexX, at.firstVertexY],
    );
    let [inradius, side_length, perimeter, area] = ElemWiring::vector(
        [at.inradius, at.sideLength, at.perimeter, at.area],
        VecOp::RegularSizes,
        vec![at.circumradius, n],
    );
    // A blank where its points are no numbers, not math of them; a negative
    // one asked for is refused (regularPolygon.change, #5485).
    let radius = wiring.hidden(Source::computed_k(
        OpSpec::NanTo,
        circle[2],
        crate::program::MISSING,
    ));
    wiring.set_planned(Planned {
        numVertices: num_vertices,
        cx,
        cy,
        firstVertexX: first_x,
        firstVertexY: first_y,
        circumradius: Wire::from(Source::computed_k(OpSpec::NonNegTo, radius, 1.0)),
        inradius,
        sideLength: side_length,
        perimeter,
        area,
        draggable,
        verticesDraggable: vertices_draggable,
    });
    Ok(wiring)
}

/// A vertex, an iteration's point: the first vertex turned about the
/// center by the iteration's share of a turn. A request on it turns and
/// scales the polygon about its center (`VecOp::RegularVertex`).
fn vertex(ctx: &mut ItemCtx<'_>) -> crate::components::prop::point::Planned {
    let at = Props::PORTS;
    let pt = crate::components::prop::point::Props::PORTS;
    let args = vec![
        ctx.owner(at.cx),
        ctx.owner(at.cy),
        ctx.owner(at.firstVertexX),
        ctx.owner(at.firstVertexY),
        ctx.owner(at.numVertices),
        ctx.index_from_zero(),
    ];
    let [x, y] = ElemWiring::vector([pt.x, pt.y], VecOp::RegularVertex, args);
    crate::components::prop::point::Planned {
        x,
        y,
        // Not hidden: a reference to it shows its coordinates. The polygon
        // draws it as its vertex, none of its children.
        hide: Wire::constant(0.0),
        // Unconstrained and draggable (ADR 0080, ADR 0070): the polygon's
        // flags gate a drag.
        constraintUsed: Wire::constant(0.0),
        draggable: Wire::constant(1.0),
        // A point of two coordinates (#2989).
        z: Wire::missing(),
        numDimensions: Wire::constant(2.0),
        x4: Wire::missing(),
        open: Wire::constant(0.0),
    }
}

#[cfg(all(test, feature = "testing"))]
#[path = "regular_polygon.spec.rs"]
mod spec;
