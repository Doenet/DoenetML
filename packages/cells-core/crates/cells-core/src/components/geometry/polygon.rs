//! `<polygon>`: its definition and its planner. Its vertices are its list;
//! a rigid or similar polygon keeps its shape through one instruction that
//! owns every vertex. A triangle is planned here too.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::limits::{MAX_VEC_IN, byte, two_bytes};
use crate::program::{Pivot, Post, RigidOpts, SymKind, VecOp};
use crate::tick::snap::Shape;

component! {
    /// `<polygon vertices="...">`, optionally rigid: its vertices are its list
    /// up to `MAX_VERTICES`, or `MAX_RIGID_VERTICES` when rigid.
    tags: ["polygon"],
    flags: [copyable, located, drawn_through_vertices],
    renders: InGraph,
    // Its vertices the points of a repeat's iterations (ADR 0075).
    over_iterations: PolygonOverIterations,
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
        // Its points' coordinates: two, or three where a vertex is written
        // with three (ADR 0137).
        numDimensions: by_planner,
        // How a drag may move it, as `rigid` decides them over what is
        // written (`plan_vertices`).
        preserveSimilarity: by_planner { boolean },
        allowDilation: by_planner { boolean },
        // Its points and its center in a shape in space, as math (ADR
        // 0137, amended); read by a reference to one whole or to its
        // third coordinate, never planned in the plane.
        inSpace: by_planner { unnamed },
        // What an answer records of it, written in a
        // `<considerAsResponses>`: the empty text, or the blank while a
        // vertex is missing (TYPES-2.2, as the current core records a
        // component with no value, #3680); absent anywhere else.
        responseText: by_planner { private, text },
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
        // A vertex drag requests one, a whole-polygon drag all; the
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
    // Whether the renderer fills it.
    presentation { filled, lineStyle, lineWidth, fillOpacity, fillPatternOpacity, fillStyle, applyStyleToLabel, maskLabel, showCoordsWhenDragging, addControls, controlOrder, rotationHandleVertices }
    sticky: Shape::Closed,
    // A point constrained to it is moved onto its nearest edge (ADR 0080).
    constrain_target { polygon: true }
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
        polygonClicked: super::point::nothing [Click],
        polygonFocused: super::point::nothing [Focus],
        reflectPolygon: reflect [Act, allowReflection],
        reflectPolyline: reflect [Act, allowReflection],
    }
    children: None,
    planner: Plan(plan),
}

/// The position of `numVertices`: how many vertices the polygon's list holds.
pub const NUM_VERTICES: usize = Props::AT.numVertices;
/// The position of `cx`: the x-coordinate of the mean of the vertices.
pub const CX: usize = Props::AT.cx;
/// The position of `cy`: the y-coordinate of the mean of the vertices.
pub const CY: usize = Props::AT.cy;

/// The position of `draggable`: whether a whole drag may move it.
pub const DRAGGABLE: usize = Props::AT.draggable;
/// The position of `verticesDraggable`: whether a vertex's drag may.
pub const VERTICES_DRAGGABLE: usize = Props::AT.verticesDraggable;
/// The position of `perimeter`.
pub const PERIMETER: usize = Props::AT.perimeter;
/// The position of `area`: the area the vertices enclose.
pub const AREA: usize = Props::AT.area;

/// Plans a polygon from its `vertices` and, when it is `rigid` or
/// `preserveSimilarity`, how a drag may move it.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    // A position read from what a reader enters (DIAGNOSTICS-2.9, #5180).
    super::info_if_position_from_input(ctx, Some("vertices"));

    let mut wiring = plan_vertices(ctx, ComponentType::Polygon, &[])?;
    let allowed = Attrs::of(ctx.record()).allowReflection;
    wiring.set_planned([(
        Props::PORTS.allowReflection,
        Wire::scalar(allowed, GivenId::Attr(attr::allowReflection, 0)),
    )]);
    Ok(wiring)
}

/// The reflect action: its vertices mirrored across the vertical line
/// through their mean (polygon.reflect).
pub(super) fn reflect(
    view: &crate::document::ActionView<'_>,
    _args: &[f64],
) -> Vec<crate::tick::Request> {
    view.mirror("vertices")
}

/// A flag as its constant cell: 1 when it holds.
pub(super) fn flag(on: bool) -> Wire {
    Wire::constant(if on { 1.0 } else { 0.0 })
}

/// Plans an element of `component_type`, which declares the polygon's
/// list and attributes, from its `vertices`. With `defaults`, it has as many
/// vertices as they hold: one past those the author gave is essential
/// state at its default, and one given past them is not read. Without, it
/// has as many as were given.
pub(super) fn plan_vertices(
    ctx: &mut PlanCtx<'_, '_>,
    component_type: ComponentType,
    defaults: &[DefaultPoint],
) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let mut vertices = attrs.vertices;
    if !defaults.is_empty() {
        vertices.truncate(defaults.len());
    }
    let n = vertices.len().max(defaults.len());
    if n == 0 {
        super::error_if_never_drawn(ctx, "vertices");
    }
    if n > super::MAX_VERTICES {
        return Err(Error::Unsupported(format!(
            "a polygon with more than {} vertices",
            super::MAX_VERTICES
        )));
    }
    // The vertices are the list (ADR 0016), as many as given.
    let mut wiring = ElemWiring::with_list(component_type, n);
    // A vertex as given, else its default, which one of an iteration is too
    // while there is no such iteration.
    let mut points = Vec::with_capacity(n);
    for k in 0..n {
        points.push(match (vertices.get(k), defaults.get(k)) {
            (Some(GivenPoint::Iteration(_)) | None, Some(&default)) => {
                let end = super::line::end_or_default;
                end(
                    ctx,
                    &mut wiring,
                    vertices.get(k),
                    attr::vertices,
                    k,
                    default,
                )?
            }
            (Some(v), _) => Wire::point(v, attr::vertices, k),
            (None, None) => unreachable!("as many vertices as given or as defaults"),
        });
    }
    let rigid = attrs.rigid;
    let similar = attrs.preserveSimilarity;
    let rotate_around = attrs.rotateAround.unwrap_or_default();
    let pivot_point = match attrs.rotationCenter {
        Some(p) if rotates_about_point(&rotate_around) => Some(p.point()?),
        _ => None,
    };
    // How far a pure dilation may shrink the shape: the `Shape`
    // instruction's last input.
    let min_shrink = attrs.minShrink;
    let rigid_opts = if rigid || similar {
        let pivot = pivot(&rotate_around, attrs.rotationVertex, pivot_point.is_some());
        Some(RigidOpts {
            // `rigid` forbids dilation; `preserveSimilarity` allows it
            // unless `allowDilation` says otherwise.
            dilate: !rigid && attrs.allowDilation,
            rotate: attrs.allowRotation,
            translate: attrs.allowTranslation,
            pivot,
            counted: false,
        })
    } else {
        None
    };
    if rigid_opts.is_some() && n > super::MAX_RIGID_VERTICES {
        return Err(Error::Unsupported(format!(
            "a rigid polygon with more than {} vertices",
            super::MAX_RIGID_VERTICES
        )));
    }
    let points: Vec<[Wire; 2]> = match rigid_opts {
        // Rigid: the document declares the coupling, so one instruction
        // owns every vertex.
        Some(opts) if n > 0 => {
            let mut args = Vec::with_capacity(2 * n + 2);
            for xy in points {
                let [x, y] = xy.map(|w| wiring.hidden_wire(w));
                args.push(x);
                args.push(y);
            }
            // The pivot point rides along as two more inputs, NaN when
            // the shape rotates about a centroid or vertex.
            match &pivot_point {
                Some(pp) => {
                    let [x, y] = wiring.hidden_point(pp);
                    args.push(x);
                    args.push(y);
                }
                None => {
                    args.push(wiring.hidden(Source::absent()));
                    args.push(wiring.hidden(Source::absent()));
                }
            }
            let [first, _] = wiring.item(0);
            let mut outputs = ElemWiring::vector_from(
                first,
                VecOp::Shape { n: byte(n), opts },
                args,
                &[min_shrink],
            )
            .into_iter();
            (0..n)
                .map(|_| [outputs.next().unwrap(), outputs.next().unwrap()])
                .collect()
        }
        // Free: the vertices are the points; a vertex may be defined
        // from its siblings without a cycle.
        _ => points,
    };
    // The center, and the perimeter and area: one `Centroid` and one
    // `PolygonMeasures` over all the vertices (#3016).
    // With no vertices it has no center, and encloses nothing: a perimeter
    // and an area of 0, the current core's (#4140).
    let [cx, cy, perimeter, area] = if n == 0 {
        [
            Wire::absent(),
            Wire::absent(),
            Wire::constant(0.0),
            Wire::constant(0.0),
        ]
    } else {
        let vertices: Vec<Port> = wiring.items().flatten().collect();
        // A triangle's table is laid out as this one (`triangle.rs`).
        let ports = Props::PORTS;
        let [cx, cy] = ElemWiring::vector(
            [ports.cx, ports.cy],
            VecOp::Centroid { n: two_bytes(n) },
            vertices.clone(),
        );
        let [perimeter, area] = if component_type == ComponentType::Polyline {
            [Wire::absent(), Wire::absent()]
        } else {
            ElemWiring::vector(
                [ports.perimeter, ports.area],
                VecOp::PolygonMeasures {
                    n: two_bytes(n),
                    closed: true,
                },
                vertices,
            )
        };
        [cx, cy, perimeter, area]
    };
    let own_draggable = ctx.draggable(attrs.draggable)?;
    let [draggable, vertices_draggable] = super::drag::flags(
        ctx,
        own_draggable,
        attr::draggable,
        attrs.verticesDraggable,
        attr::verticesDraggable,
        Props::PORTS.draggable,
    );
    // A triangle's and a polyline's tables are laid out as this one
    // (`triangle.rs`, `polyline.rs`) up to the measures, which only a
    // closed shape has.
    // `rigid` keeps the shape, so it is similar and not dilated, whatever
    // is written of those (the current core's `preserveSimilarity` and
    // `allowDilation`).
    let [similar_at, dilate_at] = match component_type {
        ComponentType::Triangle => {
            let p = super::triangle::Props::PORTS;
            [p.preserveSimilarity, p.allowDilation]
        }
        ComponentType::Polyline => {
            let p = super::polyline::Props::PORTS;
            [p.preserveSimilarity, p.allowDilation]
        }
        ComponentType::Polygon => [Props::PORTS.preserveSimilarity, Props::PORTS.allowDilation],
        _ => unreachable!("`plan_vertices` plans a polygon, a triangle or a polyline"),
    };
    wiring.set_planned([
        (similar_at, flag(rigid || similar)),
        (dilate_at, flag(!rigid && attrs.allowDilation)),
    ]);
    let ports = Props::PORTS;
    wiring.set_planned([
        (ports.cx, cx),
        (ports.cy, cy),
        (ports.draggable, draggable),
        (ports.verticesDraggable, vertices_draggable),
    ]);
    // In space (ADR 0137): three coordinates, its points and its center
    // held as math; the perimeter and area, which read pairs, are blank.
    let vertex_ports: Vec<[Port; 2]> = wiring.items().collect();
    let space = in_space(
        ctx,
        &mut wiring,
        &vertices,
        &vertex_ports,
        Some([ports.cx, ports.cy]),
        None,
    )?;
    let dims = match component_type {
        ComponentType::Polygon => (ports.numDimensions, ports.inSpace),
        ComponentType::Polyline => {
            let p = super::polyline::Props::PORTS;
            (p.numDimensions, p.inSpace)
        }
        _ => {
            let p = super::triangle::Props::PORTS;
            (p.numDimensions, p.inSpace)
        }
    };
    if component_type != ComponentType::Polyline {
        let [perimeter, area] = match &space {
            None => [perimeter, area],
            Some(Space { planar: None, .. }) => [Wire::missing(), Wire::missing()],
            // Its dimension a value's: blank while it is three.
            Some(Space {
                planar: Some(planar),
                ..
            }) => {
                let corners: Vec<Port> = vertex_ports.iter().flatten().copied().collect();
                let measures = wiring.hidden_vector(
                    VecOp::PolygonMeasures {
                        n: two_bytes(n),
                        closed: true,
                    },
                    corners,
                );
                [measures[0], measures[1]]
                    .map(|m| Wire::computed(OpSpec::Vec(VecOp::Choose { n: 1 }), vec![*planar, m]))
            }
        };
        wiring.set_planned([(ports.perimeter, perimeter), (ports.area, area)]);
    }
    if component_type == ComponentType::Polygon {
        let text = if ctx.within(|ty| ty == ComponentType::ConsiderAsResponses) {
            response_text(ctx, &mut wiring, (n > 0).then_some(ports.cx))
        } else {
            Wire::absent()
        };
        wiring.set_planned([(ports.responseText, text)]);
    }
    let (num_dimensions, points_in_space) = Space::wires(space);
    wiring.set_planned([(dims.0, num_dimensions), (dims.1, points_in_space)]);
    wiring.set_list(points);
    Ok(wiring)
}

/// A polygon's `responseText`: the empty text, or the missing text while
/// any vertex is blank (a coordinate NaN), which `cx`, their mean, then is
/// too; none for a polygon of no vertices.
fn response_text(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, cx: Option<Port>) -> Wire {
    let empty = Source::Leaf(Leaf::GivenText(Some(ctx.intern("")))).into();
    let Some(cx) = cx else {
        return empty;
    };
    let zero = wiring.hidden(Source::constant(0.0));
    let one = wiring.hidden(Source::constant(1.0));
    let none = wiring.hidden(Source::computed(OpSpec::Mul, vec![cx, zero]));
    let blank = wiring.hidden(Source::computed(OpSpec::NanTo, vec![none, one]));
    let pick = wiring.hidden(Source::computed(OpSpec::Add, vec![blank, one]));
    let empty = wiring.hidden_wire(empty);
    let missing = wiring.hidden(Source::Leaf(Leaf::missing_text()));
    Wire::computed(
        OpSpec::Vec(VecOp::Choose { n: 2 }),
        vec![pick, empty, missing],
    )
}

/// Whether `rotateAround` names a point: as a flag (bare, or `true`) or as
/// the word `point`.
pub(crate) fn rotates_about_point(rotate_around: &str) -> bool {
    let r = rotate_around.trim();
    r.is_empty() || r.eq_ignore_ascii_case("true") || r == "point"
}

/// What a rigid or similar shape turns and scales about: the vertex
/// `rotationVertex` (1-based, 1 when it is no count), the point
/// `rotationCenter` where one is given, else its centroid.
pub(crate) fn pivot(rotate_around: &str, rotation_vertex: f64, has_point: bool) -> Pivot {
    match rotate_around.trim() {
        "vertex" => {
            let k = if rotation_vertex.is_finite() && rotation_vertex >= 1.0 {
                rotation_vertex as usize
            } else {
                1
            };
            Pivot::Vertex(byte(k.saturating_sub(1)))
        }
        "point" if has_point => Pivot::Point,
        _ => Pivot::Centroid,
    }
}

/// What a shape whose points may have three coordinates holds of them
/// (ADR 0137, amended).
pub(super) struct Space {
    /// How many coordinates its points have.
    dims: Wire,
    /// Its points, a list, and its center, blank for a shape with none:
    /// each as many coordinates as the shape has.
    held: Wire,
    /// Its points' third coordinates, 0 for a point of two.
    pub(super) zs: Vec<Port>,
    /// 1 while its points have two coordinates, 0 while they have three,
    /// where a value decides; none for a shape always in space.
    pub(super) planar: Option<Port>,
}

impl Space {
    /// A shape's `numDimensions` and `inSpace`, one in the plane having
    /// two and nothing.
    pub(super) fn wires(space: Option<Space>) -> (Wire, Wire) {
        match space {
            Some(s) => (s.dims, s.held),
            None => (Wire::constant(2.0), Wire::absent()),
        }
    }
}

/// The props `ports` of a shape that only one in the plane has (a line's
/// slope and equation): blank while it is in `space`.
pub(super) fn only_in_the_plane<const N: usize>(
    wiring: &mut ElemWiring,
    space: Option<&Space>,
    ports: [Port; N],
) {
    let Some(space) = space else { return };
    for port in ports {
        let planned = wiring.take_prop(port).unwrap_or_else(Source::absent);
        let wire = match space.planar {
            None => Wire::missing(),
            Some(planar) => {
                let planned = wiring.hidden(planned);
                Wire::computed(OpSpec::Vec(VecOp::Choose { n: 1 }), vec![planar, planned])
            }
        };
        wiring.set_prop(port, wire);
    }
}

/// The third coordinate, 0 while it has two, of a point whose dimension is
/// a value's, by its `z` and its count of coordinates; and whether it has
/// three, 1 or 0.
pub(super) fn live_third(wiring: &mut ElemWiring, [z, dims]: [Source; 2]) -> [Port; 2] {
    let dims = wiring.hidden(dims);
    let three = wiring.hidden(Source::constant(3.0));
    let three = wiring.hidden(Source::computed(OpSpec::Eq, vec![dims, three]));
    // The number it is: a vertex of another shape holds it as math.
    let held = wiring.hidden(z);
    let z = wiring.hidden(Source::value_of(held, held));
    let zero = wiring.hidden(Source::constant(0.0));
    let which = wiring.hidden(Source::computed_k(OpSpec::Add, three, 1.0));
    let z = wiring.hidden(Source::vector(VecOp::Choose { n: 2 }, vec![which, zero, z]));
    [z, three]
}

/// A point as math, of three coordinates, or of as many as `count` holds.
pub(super) fn held_point(
    wiring: &mut ElemWiring,
    count: Option<Port>,
    [x, y]: [Port; 2],
    z: Port,
) -> Port {
    let point = match count {
        None => Source::computed(
            OpSpec::Sym(SymKind::Tuple { n: 3, kinds: 0 }),
            vec![x, y, z],
        ),
        Some(count) => Source::computed(
            OpSpec::Sym(SymKind::LiveList {
                n: 3,
                width: 1,
                bracket: crate::sym::Bracketed::Alone(crate::sym::Shape::Tuple),
                kinds: 0,
            }),
            vec![count, x, y, z],
        ),
    };
    wiring.hidden(point)
}

/// The points of a shape in space: `points` as given, whose first two
/// coordinates its ports `xy` hold (more than `points` when some are at
/// their defaults, in the plane), and the ports of its `center`. None when
/// the DoenetML gives every point two coordinates. A point of a list over a
/// value has as many as that value's entry, so the shape's dimension
/// follows it (#2989). A point at its default is `rise` above the first,
/// where that is given, else at 0.
pub(super) fn in_space(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    points: &[GivenPoint],
    xy: &[[Port; 2]],
    center: Option<[Port; 2]>,
    rise: Option<Port>,
) -> Result<Option<Space>> {
    let spatial = points.iter().any(|p| p.z().is_some());
    let mut follows = false;
    for p in points {
        if let GivenPoint::Ref(p) = p {
            follows |= ctx.live_point(*p)?.is_some();
        }
    }
    if !spatial && !follows {
        return Ok(None);
    }
    let mut live = Vec::new();
    let mut zs = Vec::with_capacity(xy.len());
    for k in 0..xy.len() {
        let z = match points.get(k) {
            Some(p) if let Some(z) = p.z() => wiring.hidden(z),
            Some(GivenPoint::Ref(p)) if let Some(third) = ctx.live_point(*p)? => {
                let [z, three] = live_third(wiring, third);
                live.push(three);
                z
            }
            _ => match (rise, zs.first()) {
                (Some(rise), Some(&first)) if k >= points.len() => {
                    wiring.hidden(Source::computed(OpSpec::Add, vec![first, rise]))
                }
                _ => wiring.hidden(Source::constant(0.0)),
            },
        };
        zs.push(z);
    }
    // A list's inputs' kinds take two bits each.
    if xy.len() > 64 {
        return Err(Error::Unsupported(
            "a shape in space of more than 64 points".into(),
        ));
    }
    let count = (!spatial).then(|| {
        let any = live
            .into_iter()
            .reduce(|a, b| wiring.hidden(Source::computed(OpSpec::Max, vec![a, b])))
            .expect("a point whose dimension is a value's: checked above");
        wiring.hidden(Source::computed_k(OpSpec::Add, any, 2.0))
    });
    // A point that is one math is read whole, so a write of the points
    // reaches the math once.
    let mut held = Vec::with_capacity(xy.len());
    for (k, (&xy, &z)) in xy.iter().zip(&zs).enumerate() {
        let math = match points.get(k) {
            Some(GivenPoint::Ref(p)) if ctx.live_point(*p)?.is_some() => ctx.point_math(*p),
            _ => None,
        };
        held.push(match math {
            Some(p) => {
                let id = ctx
                    .entry_math(&ListEntry::Ref(p))
                    .expect("a reference is math");
                let whole = wiring.hidden(Source::sym_expr(id, Post::None));
                let dims = count.unwrap_or_else(|| wiring.hidden(Source::constant(3.0)));
                wiring.hidden(Source::computed(
                    OpSpec::Sym(SymKind::PointInSpace),
                    vec![whole, dims],
                ))
            }
            None => held_point(wiring, count, xy, z),
        });
    }
    let list = wiring.hidden(Source::computed(
        OpSpec::Sym(SymKind::ListOf {
            n: byte(held.len()),
            kinds: 0,
        }),
        held,
    ));
    let center = match center {
        Some(center) if 2 * zs.len() <= MAX_VEC_IN => {
            let pairs: Vec<Port> = zs.iter().flat_map(|&z| [z, z]).collect();
            let z = wiring.hidden_vector(
                VecOp::Centroid {
                    n: two_bytes(zs.len()),
                },
                pairs,
            )[0];
            held_point(wiring, count, center, z)
        }
        _ => wiring.hidden(Source::absent()),
    };
    let planar = count.map(|c| {
        let three = wiring.hidden(Source::constant(3.0));
        wiring.hidden(Source::computed(OpSpec::Lt, vec![c, three]))
    });
    Ok(Some(Space {
        dims: count.map_or_else(|| Wire::constant(3.0), Wire::own),
        held: Wire::computed(
            OpSpec::Sym(SymKind::Tuple { n: 2, kinds: 0 }),
            vec![list, center],
        ),
        zs,
        planar,
    }))
}

#[cfg(all(test, feature = "testing"))]
#[path = "polygon.spec.rs"]
mod spec;
