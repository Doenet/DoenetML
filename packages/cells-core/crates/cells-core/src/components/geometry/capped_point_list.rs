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
        // 1 for one of a spreadsheet's places, each of which may hold no
        // point: the blank, where a point of blank coordinates (a cobweb's
        // vertex computed from a blank) shows them (#2970).
        ofPlaces: by_planner { rendered, private },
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

/// The most points, or places of a list of a live length, after one of a
/// live length: what one choice among them and the list's own point reads.
const MAX_AFTER: usize = crate::limits::MAX_WIDE_VEC_IN - 2;

/// Plans the points as a point list's, those of each list of a live length
/// as many as it has, whatever is written after it next.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let attrs = Attrs::of(ctx.record());
    let (max, followed) = match attrs.maxNumber? {
        Limit::Written(max) => (max, None),
        Limit::Live(source) => (f64::INFINITY, Some(source)),
    };
    let named = |piece: &ListPiece| match piece {
        ListPiece::Reference(p) | ListPiece::Element(p) => Some(*p),
        _ => None,
    };
    // Each point hides with what gives it, and shows by its settings after
    // the list's (LISTS-1.5).
    ctx.piece_rows(&attrs.children);
    let cap = ctx.live_cap();
    // The points in runs: those written together, and those of each list
    // of a live length, with its count.
    let mut runs: Vec<(Vec<GivenPoint>, Option<LiveCount>)> = Vec::new();
    let mut together = Vec::new();
    let mut pieces = attrs.children.into_iter();
    let grid_line = ctx.indexed_grid_line();
    let of_places = grid_line.is_some();
    if let Some((count, n)) = grid_line {
        let places = pieces.by_ref().take(n).collect();
        runs.push((super::list_points(ctx, places, f64::INFINITY)?, Some(count)));
    }
    for piece in pieces {
        let repeated = named(&piece).and_then(|p| ctx.repeated_points(p, cap));
        let live = named(&piece).filter(|&p| repeated.is_none() && ctx.names_live_points(p));
        if repeated.is_none() && live.is_none() {
            together.push(piece);
            continue;
        }
        let written = std::mem::take(&mut together);
        runs.push((super::list_points(ctx, written, f64::INFINITY)?, None));
        let Some((count, items)) = repeated.or_else(|| ctx.capped_items(live?, cap)) else {
            return Err(Error::Internal("a list of a live length has none".into()));
        };
        let items = items.into_iter().map(GivenPoint::Ref).collect();
        runs.push((items, Some(count)));
    }
    // One of points alone has a live length for its `maxNumber`'s, or for
    // what names it by an index only the run knows.
    runs.push((super::list_points(ctx, together, f64::INFINITY)?, None));
    let counts: Vec<LiveCount> = runs.iter().filter_map(|(_, count)| *count).collect();
    let n = runs.iter().map(|(points, _)| points.len()).sum();
    let mut wiring = ElemWiring::with_list(ComponentType::CappedPointList, n);
    let mut given: Vec<[Wire; 2]> = Vec::with_capacity(n);
    // Of the places, how many are surely held, and how many past those.
    let mut held: Option<(usize, Port)> = None;
    let mut written = 0;
    for (points, count) in runs {
        if points.is_empty() {
            continue;
        }
        let first = given.len();
        let points: Vec<[Wire; 2]> = (points.iter().enumerate())
            .map(|(k, p)| Wire::point_given(p, |j| GivenId::Children((2 * (first + k) + j) as u32)))
            .collect();
        let more = match count {
            Some(count) => count.port(&mut wiring),
            None => {
                written += points.len();
                wiring.hidden(Source::constant(points.len() as f64))
            }
        };
        held = match held {
            None => {
                given.extend(points);
                count.map(|_| (first, more))
            }
            Some((before, past)) => {
                if points.len() > MAX_AFTER {
                    return Err(Error::Unsupported(format!(
                        "more than {MAX_AFTER} points after a list of points whose length a value gives"
                    )));
                }
                given = after_live(&mut wiring, given, before, points, past);
                let past = wiring.hidden(Source::computed(OpSpec::Add, vec![past, more]));
                Some((before, past))
            }
        };
    }
    let mut list = Vec::with_capacity(n);
    for [x, y] in given {
        let [x, y, _] = super::point::constrain(ctx, &mut wiring, [x, y], &attrs.constraints)?;
        list.push([x, y]);
    }
    let mut live = live_count(&mut wiring, cap, written, &counts);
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
    let of_places = Wire::constant(f64::from(u8::from(of_places)));
    wiring.set_planned([(Props::PORTS.ofPlaces, of_places)]);
    Ok(wiring)
}

/// The points of a list whose places `given` hold `before` points and
/// `past` more, a count the run knows, with the points `after` them: each
/// place past those holds the next of `after`, so a write to it is that
/// point's.
fn after_live(
    wiring: &mut ElemWiring,
    given: Vec<[Wire; 2]>,
    before: usize,
    after: Vec<[Wire; 2]>,
    past: Port,
) -> Vec<[Wire; 2]> {
    let after: Vec<[Port; 2]> = after
        .into_iter()
        .map(|p| p.map(|w| wiring.hidden_wire(w)))
        .collect();
    let total = given.len() + after.len();
    let mut held = given.into_iter();
    let mut out: Vec<[Wire; 2]> = held.by_ref().take(before).collect();
    for k in before..total {
        let item = held.next().map(|p| p.map(|w| wiring.hidden_wire(w)));
        // How far past the points held place `k` is, 0 at one of them.
        let beyond = wiring.hidden(Source::op(
            OpSpec::Sub,
            vec![Arg::Const((k - before + 1) as f64), Arg::Own(past)],
        ));
        let beyond = wiring.hidden(Source::computed_k(OpSpec::Max, beyond, 0.0));
        let pick = wiring.hidden(Source::computed_k(OpSpec::Add, beyond, 1.0));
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
