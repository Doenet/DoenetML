//! `<intersection>`: where the two figures its children name meet (lines,
//! segments, circles, polygons; `VecOp::Intersect`), as a capped list of
//! points (ADR 0041, decision 2, a dynamic sequence). The current core's
//! intersection is a composite that becomes as many points as there are
//! meetings; here it is as many points as the two figures can meet at
//! (their cap: one for two lines, two for a circle and a line or a
//! circle, a polygon's as many as its edges'), those past how many they
//! do meet at (`numPoints`, the live length) the missing value, each a
//! row (ADR 0041, decision 4) hidden past the live length.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::diagnostics::{LIMIT, limit_args};
use crate::error::Result;
use crate::program::{Figure, VecOp};

component! {
    /// `<intersection>$c1 $c2</intersection>`: the points where two lines,
    /// segments, circles, polygons or polylines meet, a capped list
    /// `points` whose live length is `numPoints`.
    tags: ["intersection"],
    flags: [copyable],
    default_prop: points,
    props {
        // How many points the figures meet at: the live length.
        numPoints: by_planner { rendered },
        // 1 when the author hides it.
        hide: by_planner { rendered },
    }
    list {
        names: [points],
        item: point,
        capped: [x, y], live: numPoints,
        rendered: true,
    }
    alternate_names {
        numComponents: numPoints,
    }
    // Whether a renderer shows the points separated by commas.
    presentation { asList }
    attributes {
        hide: Flag(false),
    }
    children: List,
    planner: Plan(plan),
}

/// The warning of the current core for more than two items.
const TOO_MANY: (&str, &str) = (
    "doenet-w0055",
    "Haven't implemented intersection for more than two items",
);

/// The props of the figures an intersection reads: a line's or segment's
/// two points, a circle's center and radius.
const LINE_PROPS: [&str; 4] = ["x1", "y1", "x2", "y2"];
const CIRCLE_PROPS: [&str; 3] = ["cx", "cy", "radius"];
/// A regular polygon's center, first vertex and count.
const REGULAR_PROPS: [&str; 5] = ["cx", "cy", "firstVertexX", "firstVertexY", "numVertices"];

/// The most edges of a regular polygon there is room for with a circle:
/// two points each and how many there are, among an operator's outputs.
const MAX_REGULAR_EDGES: u8 = ((crate::limits::MAX_VEC_IN - 1) / 4) as u8;

/// A child of an intersection read as a figure, with its cells; or what
/// it is instead.
fn figure(
    ctx: &mut PlanCtx<'_, '_>,
    piece: &ListPiece,
) -> Result<std::result::Result<(Figure, Vec<Source>), String>> {
    let r = match piece {
        ListPiece::Reference(r) | ListPiece::Element(r) => *r,
        ListPiece::Text(t) => return Ok(Err(format!("`{t}`"))),
        ListPiece::Math(_) => return Ok(Err("math text".to_string())),
    };
    figure_of(ctx, r, None)
}

/// What reference `r` names, read as a figure, with its cells: as one of
/// type `ty` where that is known only so (a collect's item).
fn figure_of(
    ctx: &mut PlanCtx<'_, '_>,
    r: RefId,
    ty: Option<ComponentType>,
) -> Result<std::result::Result<(Figure, Vec<Source>), String>> {
    let props = |ctx: &mut PlanCtx<'_, '_>, names: &[&'static str]| -> Result<Vec<Source>> {
        names
            .iter()
            .map(|name| Ok(Source::reference(ctx.with_prop(r, name)?)))
            .collect()
    };
    // A polygon's vertices, a static sequence: as many as it is given, a
    // triangle's three and a rectangle's four however they are given.
    let (fixed, closed) = match ty.map_or_else(|| ctx.reference_type(r), |t| Ok(Some(t)))? {
        Some(ComponentType::Line | ComponentType::BestFitLine) => {
            return Ok(Ok((
                Figure::Line { segment: false },
                props(ctx, &LINE_PROPS)?,
            )));
        }
        Some(ComponentType::LineSegment) => {
            return Ok(Ok((
                Figure::Line { segment: true },
                props(ctx, &LINE_PROPS)?,
            )));
        }
        Some(ComponentType::Circle) => {
            return Ok(Ok((Figure::Circle, props(ctx, &CIRCLE_PROPS)?)));
        }
        // Its count may change, so its edges are found from it as it is
        // read (ADR 0091); written as a number, it says how many meetings
        // with a circle to make room for.
        Some(ComponentType::RegularPolygon) => {
            let count = ["numVertices", "numSides"]
                .into_iter()
                .find_map(|name| ctx.ref_written_text(r, name));
            let edges = count
                .and_then(|n| n.parse().ok())
                .filter(|n| (1..=MAX_REGULAR_EDGES).contains(n))
                .unwrap_or(MAX_REGULAR_EDGES);
            return Ok(Ok((Figure::Regular { edges }, props(ctx, &REGULAR_PROPS)?)));
        }
        Some(ComponentType::Polygon) => (None, true),
        Some(ComponentType::Polyline) => (None, false),
        Some(ComponentType::Triangle) => (Some(3), true),
        Some(ComponentType::Rectangle) => (Some(4), true),
        Some(t) => return Ok(Err(format!("<{}>", t.tag()))),
        None => return Ok(Err("what it holds".to_string())),
    };
    let vertices = ctx.with_prop(r, "vertices")?;
    let points: Vec<GivenPoint> = match fixed {
        Some(n) => (0..n).map(|k| GivenPoint::Item(vertices, k)).collect(),
        None => ctx.point_entries(vec![ListPiece::Reference(vertices)], f64::INFINITY)?,
    };
    let n = points.len();
    if n < 2 || 2 * n > crate::limits::MAX_VEC_IN / 2 {
        let what = if closed { "polygon" } else { "polyline" };
        return Ok(Err(format!("a {what} of {n} vertices")));
    }
    let cells = points
        .iter()
        .flat_map(|p| [p.coord(0), p.coord(1)])
        .collect();
    Ok(Ok((Figure::Poly { n: n as u8, closed }, cells)))
}

/// An object an intersection holds: one it names, or one of a group or a
/// repeat it names (`within`), of type `ty` where only that says it; the
/// first of a collection whose count a value decides; or one a
/// conditional shows at times, of type `ty`, with its `choice`, 0 while
/// it shows none.
enum Object {
    One {
        r: RefId,
        within: Option<RefId>,
        ty: Option<ComponentType>,
    },
    Live {
        count: RefId,
        items: Vec<RefId>,
        ty: Option<ComponentType>,
    },
    AtTimes {
        r: RefId,
        ty: ComponentType,
        choice: RefId,
    },
}

/// The info where how many objects it holds can change.
const VARIES: &str = "cells-intersection-objects-vary";
const VARIES_MESSAGE: &str =
    "How many objects this intersection holds can change: while it is not two, it has no points.";

/// The objects reference `r` names: the components of a group, of a list,
/// of a repeat or of a collect, or the one it names.
fn objects_of(ctx: &mut PlanCtx<'_, '_>, r: RefId) -> Result<Vec<Object>> {
    let one = |r, within, ty| Object::One { r, within, ty };
    if ctx.reference_type(r)?.is_some_and(is_figure) {
        return Ok(vec![one(r, None, None)]);
    }
    // One a conditional with no else shows, the type its cases share.
    if let Some(ty) = ctx.chosen_type(r).filter(|&t| is_figure(t)) {
        let choice = match ctx.may_show_none(r) {
            Some(c) => Some(ctx.with_prop(c, "choice")?),
            None => None,
        };
        return Ok(vec![match choice {
            Some(choice) => Object::AtTimes { r, ty, choice },
            None => one(r, None, Some(ty)),
        }]);
    }
    // A group's or a list's, each of which may be one of its own.
    if let Some(held) = ctx.components_held(r) {
        let mut objects = Vec::new();
        for q in held {
            objects.extend(objects_of(ctx, q)?.into_iter().map(|object| match object {
                Object::One { r: q, ty, .. } => one(q, Some(r), ty),
                other => other,
            }));
        }
        return Ok(objects);
    }
    if let Some((n, _)) = ctx.held_by_group(r) {
        return Ok((1..=n)
            .map(|k| match ctx.item_ref(r, k) {
                Some(q) => one(q, Some(r), None),
                None => one(r, None, None),
            })
            .collect());
    }
    if let Some((ty, Some(items))) = ctx.repeat_objects(r, MOST) {
        return Ok(items
            .into_iter()
            .map(|q| one(q, Some(r), Some(ty)))
            .collect());
    }
    if let Some((count, items)) = ctx.live_repeat_objects(r, 2) {
        let ty = ctx.repeat_objects(r, MOST).map(|(ty, _)| ty);
        return Ok(vec![Object::Live { count, items, ty }]);
    }
    // A collect's count is its source's, a value; of the type it names.
    let collected = ctx
        .ref_written_text(r, "componentType")
        .and_then(|t| ComponentType::from_tag(t.trim()));
    if let Some(ty) = collected
        && let Some(count) = ctx.items_count(r)
        && let Some(items) = (1..=2)
            .map(|k| ctx.item_ref(r, k))
            .collect::<Option<Vec<_>>>()
    {
        return Ok(vec![Object::Live {
            count,
            items,
            ty: Some(ty),
        }]);
    }
    Ok(vec![one(r, None, None)])
}

/// The most objects of a repeat read: past two it has no points.
const MOST: usize = 8;

/// No points, where how many objects it holds varies in a way not read:
/// a warning.
fn varying(ctx: &mut PlanCtx<'_, '_>, author_hide: Wire) -> ElemWiring {
    ctx.warn_with(
        LIMIT,
        "an intersection of objects whose number varies, beside others, is not supported",
        &limit_args(ctx.component_type().tag(), None),
    );
    let mut wiring = ElemWiring::with_list(ComponentType::Intersection, 0);
    wiring.set_list(Vec::new());
    wiring.set_hides(Vec::new());
    wiring.set_planned(Planned {
        numPoints: Wire::constant(0.0),
        hide: author_hide,
    });
    wiring
}

/// Whether an intersection reads a component of type `t` as a figure.
fn is_figure(t: ComponentType) -> bool {
    matches!(
        t,
        ComponentType::Line
            | ComponentType::BestFitLine
            | ComponentType::LineSegment
            | ComponentType::Circle
            | ComponentType::RegularPolygon
            | ComponentType::Polygon
            | ComponentType::Polyline
            | ComponentType::Triangle
            | ComponentType::Rectangle
    )
}

/// Plans where the two figures its children name meet: none (no points)
/// when they name fewer than two, and, with a warning, when they name
/// more or something that is no figure.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let author_hide = Wire::scalar(attrs.hide, GivenId::Attr(attr::hide, 0));
    let none = |hide: Wire| -> ElemWiring {
        let mut wiring = ElemWiring::with_list(ComponentType::Intersection, 0);
        wiring.set_list(Vec::new());
        wiring.set_hides(Vec::new());
        wiring.set_planned(Planned {
            numPoints: Wire::constant(0.0),
            hide,
        });
        wiring
    };
    // The objects: those it names, and those of a group, a repeat or a
    // collect it names, in order (intersection.items).
    let mut objects: Vec<Object> = Vec::new();
    for piece in &attrs.children {
        let r = match piece {
            ListPiece::Reference(r) | ListPiece::Element(r) => *r,
            _ => {
                let Err(what) = figure(ctx, piece)? else {
                    unreachable!("text is no figure")
                };
                ctx.warn_with(
                    LIMIT,
                    &format!(
                        "an intersection of {what} is not supported: only of two lines, \
                         line segments, circles, polygons or polylines"
                    ),
                    &limit_args(ctx.component_type().tag(), None),
                );
                return Ok(none(author_hide));
            }
        };
        objects.extend(objects_of(ctx, r)?);
    }
    let mut figures = Vec::with_capacity(2);
    let mut found = 0;
    let mut live = None;
    let mut unread = None;
    let mut at_times = Vec::new();
    // Whether a tag it can't use has its warning, the one for what it then
    // lacks (DIAGNOSTICS-2.4).
    let mut told = false;
    for object in objects {
        let (r, within, ty) = match object {
            Object::One { r, within, ty } => (r, within, ty),
            Object::AtTimes { r, ty, choice } => {
                at_times.push((r, ty, choice));
                continue;
            }
            Object::Live { count, items, ty } => {
                if live.is_some() || found > 0 {
                    return Ok(varying(ctx, author_hide));
                }
                for r in items {
                    match figure_of(ctx, r, ty)? {
                        Ok(f) => figures.push(f),
                        Err(_) => return Ok(varying(ctx, author_hide)),
                    }
                }
                live = Some(count);
                continue;
            }
        };
        if live.is_some() {
            return Ok(varying(ctx, author_hide));
        }
        match figure_of(ctx, r, ty)? {
            Ok(f) => {
                found += 1;
                figures.push(f);
            }
            // An object whose type isn't told (one a conditional shows):
            // counted, and none is read.
            Err(what) if ty.is_none() && ctx.reference_type(r)?.is_none() => {
                found += 1;
                unread = Some(what);
            }
            // Another tag does nothing, a warning at it or at the
            // reference to it (DIAGNOSTICS-2.1).
            Err(what) => {
                told = true;
                let at = ctx.piece_written(within.unwrap_or(r)).map(|w| w.0);
                let message = format!(
                    "Invalid children for `<intersection>`: Found invalid children: {what}"
                );
                let args = [
                    ("componentType", "intersection".to_string()),
                    ("children", what.clone()),
                    ("rowOfTabular", "false".to_string()),
                ];
                match at {
                    Some(node) => {
                        ctx.warn_at_attribute_of(node, None, "doenet-w0107", &message, &args);
                    }
                    None => {
                        ctx.warn_with("doenet-w0107", &message, &args);
                    }
                }
            }
        }
    }
    if live.is_some() && !at_times.is_empty() {
        return Ok(varying(ctx, author_hide));
    }
    // Two objects as a collection's count a reader's values decide, or
    // while no conditional shows one, is (intersection.items): an info at
    // load at it, and at each such object (DIAGNOSTICS-2.9).
    if live.is_some() && !ctx.content_refs_reading_an_input().is_empty() || !at_times.is_empty() {
        ctx.info_at_attribute(None, VARIES, VARIES_MESSAGE, &[]);
    }
    for &(r, _, _) in &at_times {
        if let Some((node, _)) = ctx.piece_written(r) {
            ctx.info_at_attribute_of(node, None, VARIES, VARIES_MESSAGE, &[]);
        }
    }
    // With two others, it has points while none of these shows; with
    // fewer, these are read as figures too, in the order written.
    let mut shown_choices = Vec::new();
    if found >= 2 {
        shown_choices = at_times.iter().map(|&(_, _, c)| c).collect();
    } else if !at_times.is_empty() {
        return Ok(varying(ctx, author_hide));
    }
    if found > 2 {
        ctx.warn(TOO_MANY.0, TOO_MANY.1);
        return Ok(none(author_hide));
    }
    if let Some(what) = unread {
        ctx.warn_with(
            LIMIT,
            &format!(
                "an intersection of {what} is not supported: only of two lines, \
                 line segments, circles, polygons or polylines"
            ),
            &limit_args(ctx.component_type().tag(), None),
        );
        return Ok(none(author_hide));
    }
    // Fewer than two items: no intersection, as in the current core.
    let Ok([(a, ca), (b, cb)]) = <[_; 2]>::try_from(figures) else {
        if live.is_none() && !told {
            ctx.warn_content_needed(
                "twoObjects",
                "`<intersection>` is of two objects, and this one has fewer, so it has no points. Write or refer to two in it.",
            );
        }
        return Ok(none(author_hide));
    };
    let op = VecOp::Intersect { a, b };
    let cap = Figure::cap(a, b);
    if op.n_in() > crate::limits::MAX_VEC_IN || op.n_out() > crate::limits::MAX_VEC_IN {
        ctx.warn_with(
            LIMIT,
            "an intersection of figures this large is not supported",
            &limit_args(ctx.component_type().tag(), None),
        );
        return Ok(none(author_hide));
    }
    let mut wiring = ElemWiring::with_list(ComponentType::Intersection, cap);
    // A condition (`hide="not $b"`) hides its points too.
    let author_hide = match ctx.condition_attr_nodes("hide") {
        Some(nodes) => ctx.condition(&nodes, &mut wiring)?,
        None => wiring.hidden_wire(author_hide),
    };
    let args = ca.into_iter().chain(cb).map(|s| wiring.hidden(s)).collect();
    let out = wiring.hidden_vector(op, args);
    let mut count = out[2 * cap];
    // While a collection holds other than two objects, or a conditional
    // shows a third, there are no points.
    if let Some(n) = live {
        let n = wiring.hidden(Source::reference(n));
        let two = wiring.hidden(Source::computed_k(OpSpec::Eq, n, 2.0));
        count = wiring.hidden(Source::computed(OpSpec::Mul, vec![count, two]));
    }
    for choice in shown_choices {
        let c = wiring.hidden(Source::reference(choice));
        let none = wiring.hidden(Source::computed_k(OpSpec::Eq, c, 0.0));
        count = wiring.hidden(Source::computed(OpSpec::Mul, vec![count, none]));
    }
    wiring.set_list(
        (0..cap)
            .map(|k| [Wire::own(out[2 * k]), Wire::own(out[2 * k + 1])])
            .collect(),
    );
    // Entry `k`'s row hides past the live length, or with the list.
    wiring.hide_past(count, Some(author_hide));
    wiring.set_planned(Planned {
        numPoints: Wire::own(count),
        hide: Wire::own(author_hide),
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "intersection.spec.rs"]
mod spec;
