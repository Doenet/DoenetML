//! `<polygon>`: its definition and its planner. Its vertices are its list;
//! a rigid or similar polygon keeps its shape through one instruction that
//! owns every vertex. A triangle is planned here too.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::limits::{MAX_VEC_IN, byte};
use crate::program::{Pivot, RigidOpts, VecOp};
use crate::tick::snap::Shape;

component! {
    /// `<polygon vertices="...">`, optionally rigid: its vertices are its list
    /// up to `MAX_VERTICES`, or `MAX_RIGID_VERTICES` when rigid.
    tags: ["polygon"],
    flags: [copyable, located],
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
        allowReflection: by_planner { boolean },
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
        // The third coordinates of its points, a math tuple, in a shape in
        // space (ADR 0137); read by an index, never planned in the plane.
        zs: by_planner { unnamed },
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
    presentation { filled, lineStyle, lineWidth, fillOpacity, fillPatternOpacity, fillStyle, applyStyleToLabel, maskLabel, showCoordsWhenDragging, addControls, controlOrder }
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
        allowReflection: Bool(true),
        draggable: Flag(true),
        verticesDraggable: OptFlag,
    }
    // A click or a focus changes nothing of it; a button may wait on one
    // (`triggerWhenObjectsClicked`, ADR 0042).
    actions { polygonClicked: super::point::nothing [Click], polygonFocused: super::point::nothing [Focus] }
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
    let mut wiring = plan_vertices(ctx, ComponentType::Polygon, &[])?;
    let allowed = Attrs::of(ctx.record()).allowReflection;
    wiring.set_planned([(Props::PORTS.allowReflection, flag(allowed))]);
    Ok(wiring)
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
    // A vertex as given, else its default.
    let vertex = |k: usize| -> [Wire; 2] {
        match vertices.get(k) {
            Some(v) => Wire::point(v, attr::vertices, k),
            None => Wire::point_or_default(None, attr::vertices, k, defaults[k]),
        }
    };
    if n > super::MAX_VERTICES {
        return Err(Error::Unsupported(format!(
            "a polygon with more than {} vertices",
            super::MAX_VERTICES
        )));
    }
    // The vertices are the list (ADR 0016), as many as given.
    let mut wiring = ElemWiring::with_list(component_type, n);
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
            for k in 0..n {
                let [x, y] = match vertices.get(k) {
                    Some(v) => wiring.hidden_point_of(v, attr::vertices, k),
                    None => vertex(k).map(|w| wiring.hidden_wire(w)),
                };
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
        _ => (0..n).map(vertex).collect(),
    };
    // The center, and the perimeter and area: one `Centroid` and one
    // `PolygonMeasures` over the vertices, each reading at most
    // `MAX_VEC_IN` inputs.
    // With no vertices it has no center, and encloses nothing: a perimeter
    // and an area of 0, the current core's (#4140).
    let [cx, cy, perimeter, area] = if n == 0 {
        [
            Wire::absent(),
            Wire::absent(),
            Wire::constant(0.0),
            Wire::constant(0.0),
        ]
    } else if 2 * n > MAX_VEC_IN {
        let w = ctx.warn(
            "cells-polygon-center-unsupported",
            &format!(
                "the center, perimeter and area of a polygon of more than {} vertices are not supported",
                MAX_VEC_IN / 2
            ),
        );
        [(); 4].map(|_| Wire::undefined(w))
    } else {
        let vertices: Vec<Port> = wiring.items().flatten().collect();
        // A triangle's table is laid out as this one (`triangle.rs`).
        let ports = Props::PORTS;
        let [cx, cy] = ElemWiring::vector(
            [ports.cx, ports.cy],
            VecOp::Centroid { n: byte(n) },
            vertices.clone(),
        );
        let [perimeter, area] = if component_type == ComponentType::Polyline {
            [Wire::absent(), Wire::absent()]
        } else {
            ElemWiring::vector(
                [ports.perimeter, ports.area],
                VecOp::PolygonMeasures { n: byte(n) },
                vertices,
            )
        };
        [cx, cy, perimeter, area]
    };
    let [draggable, vertices_draggable] = super::drag::flags(
        ctx.draggable(attrs.draggable)?,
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
    // In space (ADR 0137): three coordinates, the third a tuple of its
    // own; the perimeter and area, which read pairs, are blank.
    let mut zs: Vec<Option<Source>> = vertices.iter().map(GivenPoint::z).collect();
    let spatial = zs.iter().any(Option::is_some);
    // A triangle's vertex not given is at its default, in the plane.
    zs.resize_with(zs.len().max(n), || Some(Source::constant(0.0)));
    let dims = match component_type {
        ComponentType::Polygon => Some((ports.numDimensions, ports.zs)),
        ComponentType::Polyline => {
            let p = super::polyline::Props::PORTS;
            Some((p.numDimensions, p.zs))
        }
        ComponentType::Triangle => {
            let p = super::triangle::Props::PORTS;
            Some((p.numDimensions, p.zs))
        }
        _ => None,
    };
    if let Some((num_dimensions, zs_at)) = dims {
        if spatial {
            let zs = z_tuple(&mut wiring, zs)?;
            wiring.set_planned([(num_dimensions, Wire::constant(3.0)), (zs_at, zs)]);
        } else {
            wiring.set_planned([
                (num_dimensions, Wire::constant(2.0)),
                (zs_at, Wire::absent()),
            ]);
        }
    }
    if component_type != ComponentType::Polyline {
        let [perimeter, area] = if spatial {
            [Wire::absent(), Wire::absent()]
        } else {
            [perimeter, area]
        };
        wiring.set_planned([(ports.perimeter, perimeter), (ports.area, area)]);
    }
    wiring.set_list(points);
    Ok(wiring)
}

/// Whether `rotateAround` names a point: as a flag (bare, or `true`) or as
/// the word `point`.
pub(super) fn rotates_about_point(rotate_around: &str) -> bool {
    let r = rotate_around.trim();
    r.is_empty() || r.eq_ignore_ascii_case("true") || r == "point"
}

/// What a rigid or similar shape turns and scales about: the vertex
/// `rotationVertex` (1-based, 1 when it is no count), the point
/// `rotationCenter` where one is given, else its centroid.
pub(super) fn pivot(rotate_around: &str, rotation_vertex: f64, has_point: bool) -> Pivot {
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

/// The third coordinates of a shape's points in space, `zs`, as one math
/// tuple (ADR 0137): a point given as a reference, or not given, has the
/// blank there.
pub(super) fn z_tuple(wiring: &mut ElemWiring, zs: Vec<Option<Source>>) -> Result<Wire> {
    // A tuple's inputs' kinds take two bits each.
    if zs.len() > 64 {
        return Err(Error::Unsupported(
            "a shape in space of more than 64 points".into(),
        ));
    }
    let ports: Vec<Port> = zs
        .into_iter()
        .map(|z| wiring.hidden(z.unwrap_or_else(Source::absent)))
        .collect();
    let n = byte(ports.len());
    Ok(Wire::computed(
        OpSpec::Sym(crate::program::SymKind::Tuple { n, kinds: 0 }),
        ports,
    ))
}

#[cfg(all(test, feature = "testing"))]
#[path = "polygon.spec.rs"]
mod spec;
