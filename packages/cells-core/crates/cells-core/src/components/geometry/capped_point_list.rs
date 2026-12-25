//! What a `$ref` child naming a list of points whole shows as where the
//! list has a live length of its own (`$cw.vertices` of a cobweb), and what
//! a list of points holding one is: as a capped number list
//! ([`capped_number_list`](crate::components::values)) is for numbers (ADR
//! 0041, decision 2; ADR 0129).

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::components::operators::sort::live_count;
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
        maxNumber: Literal(f64::INFINITY),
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
    let max = attrs.maxNumber?;
    let mut pieces = attrs.children;
    let live_piece = |ctx: &PlanCtx<'_, '_>, piece: &ListPiece| match piece {
        ListPiece::Reference(p) | ListPiece::Element(p) if ctx.names_live_points(*p) => Some(*p),
        _ => None,
    };
    // Points before it are counted by the source; after it, or another
    // such list, they would follow its count.
    let last = pieces.pop().and_then(|piece| live_piece(ctx, &piece));
    let (Some(last), false) = (last, pieces.iter().any(|p| live_piece(ctx, p).is_some())) else {
        return Err(Error::Unsupported(
            "a list of points whose length a value gives before other items of a list of points: write one, last"
                .into(),
        ));
    };
    let cap = ctx.live_cap();
    let Some((count, items)) = ctx.capped_items(last, cap) else {
        return Err(Error::Internal("a list of a live length has none".into()));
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
    wiring.set_list(list);
    let mut live = live_count(&mut wiring, cap, before, &[count]);
    if max.is_finite() {
        live = wiring.hidden(Source::computed_k(OpSpec::Min, live, max.max(0.0).floor()));
    }
    wiring.set_live(live);
    Ok(wiring)
}
