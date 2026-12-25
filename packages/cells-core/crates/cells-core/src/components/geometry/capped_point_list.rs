//! What a `$ref` child naming a list of points whole shows as where the
//! list has a live length of its own (`$cw.vertices` of a cobweb), and what
//! a list of points holding one is: as a capped number list
//! ([`capped_number_list`](crate::components::values)) is for numbers (ADR
//! 0041, decision 2; ADR 0129).

use crate::compile::api::*;
use crate::components::define::*;
use crate::components::operators::sort::live_count;
use crate::components::values::{kept, limit_followed};
use crate::components::{ComponentType, Limit};
use crate::error::{Error, Result};
use crate::program::OpSpec;

component! {
    /// A point list whose live length, `numPoints`, is a cell: made by the
    /// build for a reference, or what a `<list type="point">` holding such
    /// a list settles as.
    tags: ["pointList"],
    flags: [copyable, located, internal, generated, lends_owned],
    roles: [CappedPointValues],
    default_prop: points,
    props {
        // The live length.
        numPoints: by_planner { rendered },
        // Shown or not, a display setting (ADR 0071).
        hide: display,
    }
    list {
        names: [points],
        item: point,
        capped: [x, y], live: numPoints,
        interactive: true,
        rendered: true,
    }
    alternate_names {
        numComponents: numPoints,
        numValues: numPoints,
        numItems: numPoints,
    }
    // Whether a renderer shows the entries separated by commas.
    presentation { asList }
    attributes {
        maxNumber: Limit,
    }
    // As a point list's (#4255).
    children: List {
        constraints: [
            ConstrainTo,
            ConstrainToGrid,
            AttractTo,
            AttractToGrid,
            ConstrainToGraph,
            ConstrainToInterior,
            ConstrainToAngles,
            AttractToAngles,
            AttractToConstraint,
            ConstraintUnion,
        ],
    },
    planner: Plan(plan),
}

/// Plans the points as a point list's, those of the one list of a live
/// length last, as many as it has.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let (max, followed) = match attrs.maxNumber? {
        Limit::Written(max) => (max, None),
        Limit::Live(source) => (f64::INFINITY, Some(source)),
    };
    let mut pieces = attrs.children;
    let live_piece = |ctx: &PlanCtx<'_, '_>, piece: &ListPiece| match piece {
        ListPiece::Reference(p) | ListPiece::Element(p) if ctx.names_live_points(*p) => Some(*p),
        _ => None,
    };
    // Points before it are counted by the source; after it, or another
    // such list, they would follow its count.
    let last = pieces.last().and_then(|piece| live_piece(ctx, piece));
    if last.is_some() {
        pieces.pop();
    }
    // One of points alone has a live length for its `maxNumber`'s.
    let alone = last.is_none() && followed.is_none();
    if alone || pieces.iter().any(|p| live_piece(ctx, p).is_some()) {
        return Err(Error::Unsupported(
            "a list of points whose length a value gives before other items of a list of points: write one, last"
                .into(),
        ));
    }
    let cap = ctx.live_cap();
    let (count, items) = match last {
        Some(last) => {
            let Some((count, items)) = ctx.capped_items(last, cap) else {
                return Err(Error::Internal("a list of a live length has none".into()));
            };
            (vec![count], items)
        }
        None => (Vec::new(), Vec::new()),
    };
    let mut points = ctx.point_entries(pieces, f64::INFINITY)?;
    let before = points.len();
    points.extend(items.into_iter().map(GivenPoint::Ref));
    let mut wiring = ElemWiring::with_list(ComponentType::CappedPointList, points.len());
    let mut list = Vec::with_capacity(points.len());
    for (k, p) in points.iter().enumerate() {
        let [x, y] = Wire::point_given(p, |j| GivenId::Children((2 * k + j) as u32));
        let [x, y, _] = super::point::constrain(ctx, &mut wiring, [x, y], &attrs.constraints)?;
        list.push([x, y]);
    }
    let mut live = live_count(&mut wiring, cap, before, &count);
    let most = match followed {
        Some(source) => Some(limit_followed(&mut wiring, source).1),
        None if max.is_finite() => Some(wiring.hidden(Source::constant(max.max(0.0).floor()))),
        None => None,
    };
    if let Some(most) = most {
        live = wiring.hidden(Source::computed(OpSpec::Min, vec![live, most]));
        let coords = kept(&mut wiring, live, list.into_iter().flatten().collect(), 2);
        list = Vec::with_capacity(coords.len() / 2);
        let mut coords = coords.into_iter();
        while let (Some(x), Some(y)) = (coords.next(), coords.next()) {
            list.push([x, y]);
        }
    }
    wiring.set_list(list);
    wiring.set_live(live);
    Ok(wiring)
}
