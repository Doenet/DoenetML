//! What a `$ref` child naming a list of points whole shows as where the
//! list has a live length of its own (`$cw.vertices` of a cobweb), and what
//! a list of points holding one is: as a capped number list
//! ([`capped_number_list`](crate::components::values)) is for numbers (ADR
//! 0041, decision 2; ADR 0129).

use crate::compile::api::LiveCount;
use crate::compile::api::*;
use crate::components::define::*;
use crate::components::operators::sort::live_count;
use crate::components::values::{kept, limit_followed};
use crate::components::{ComponentType, Limit};
use crate::error::{Error, Result};
use crate::program::{OpSpec, VecOp};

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

/// The most points written after a list of a live length: what one choice
/// among them and the list's own point reads.
const MAX_AFTER: usize = crate::limits::MAX_VEC_IN - 2;

/// Plans the points as a point list's, those of the one list of a live
/// length as many as it has, then the points written after it.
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
    // Points before it are counted by the source; after it, they follow
    // its count.
    let at = pieces
        .iter()
        .position(|piece| live_piece(ctx, piece).is_some());
    let after = at.map_or(Vec::new(), |at| pieces.split_off(at + 1));
    let last = at
        .and_then(|_| pieces.pop())
        .and_then(|piece| live_piece(ctx, &piece));
    // One of points alone has a live length for its `maxNumber`'s.
    let alone = last.is_none() && followed.is_none();
    if alone || after.iter().any(|p| live_piece(ctx, p).is_some()) {
        return Err(Error::Unsupported(
            "several lists of points whose length a value gives in one list of points: write one"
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
    let own = points.len();
    let after = ctx.point_entries(after, f64::INFINITY)?;
    if after.len() > MAX_AFTER {
        return Err(Error::Unsupported(format!(
            "more than {MAX_AFTER} points after a list of points whose length a value gives"
        )));
    }
    let n_after = after.len();
    points.extend(after);
    let mut wiring = ElemWiring::with_list(ComponentType::CappedPointList, points.len());
    let mut given: Vec<[Wire; 2]> = points
        .iter()
        .enumerate()
        .map(|(k, p)| Wire::point_given(p, |j| GivenId::Children((2 * k + j) as u32)))
        .collect();
    if n_after > 0 {
        given = after_live(&mut wiring, given, before, own, count[0]);
    }
    let mut list = Vec::with_capacity(points.len());
    for [x, y] in given {
        let [x, y, _] = super::point::constrain(ctx, &mut wiring, [x, y], &attrs.constraints)?;
        list.push([x, y]);
    }
    let mut live = live_count(&mut wiring, cap, before, &count);
    if n_after > 0 {
        live = wiring.hidden(Source::computed_k(OpSpec::Add, live, n_after as f64));
    }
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

/// The points of a list whose points `given[before..own]` are those a list
/// of a live length, `count`, has places for, and `given[own..]` those
/// written after it: each place past `count` holds the next of them, so a
/// write to it is that point's.
fn after_live(
    wiring: &mut ElemWiring,
    mut given: Vec<[Wire; 2]>,
    before: usize,
    own: usize,
    count: LiveCount,
) -> Vec<[Wire; 2]> {
    let after: Vec<[Port; 2]> = given
        .split_off(own)
        .into_iter()
        .map(|p| p.map(|w| wiring.hidden_wire(w)))
        .collect();
    let count = count.port(wiring);
    let total = own + after.len();
    let mut held = given.into_iter();
    let mut out: Vec<[Wire; 2]> = held.by_ref().take(before).collect();
    for k in before..total {
        let item = held.next().map(|p| p.map(|w| wiring.hidden_wire(w)));
        // How far past the live points place `k` is, 0 at one of them.
        let past = wiring.hidden(Source::op(
            OpSpec::Sub,
            vec![Arg::Const((k - before + 1) as f64), Arg::Own(count)],
        ));
        let past = wiring.hidden(Source::computed_k(OpSpec::Max, past, 0.0));
        let pick = wiring.hidden(Source::computed_k(OpSpec::Add, past, 1.0));
        out.push(std::array::from_fn(|j| {
            let own = item.map_or_else(|| wiring.hidden_wire(Wire::absent()), |p| p[j]);
            let mut inputs = vec![pick, own];
            inputs.extend(after.iter().map(|p| p[j]));
            Wire::from(Source::vector(
                VecOp::Choose {
                    n: (inputs.len() - 1) as u8,
                },
                inputs,
            ))
        }));
    }
    out
}
