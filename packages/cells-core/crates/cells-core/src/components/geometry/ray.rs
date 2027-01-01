//! `<ray>`: its definition and its planner. A ray is given by any two of
//! its endpoint, a point it passes through and its direction (`pair.rs`).

use super::pair::{PairGiven, plan_pair};
use super::polygon::{held_point, live_third};
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::program::{SymKind, VecOp};

component! {
    /// `<ray endpoint="(1,2)" through="(3,4)"/>`, or with a `direction`:
    /// its endpoint, a point it passes through, and the direction from the
    /// first to the second.
    tags: ["ray"],
    flags: [copyable, located],
    renders: InGraph,
    props {
        // A whole-ray drag requests both points.
        endpointX: by_planner { interactive, rendered },
        endpointY: by_planner { interactive, rendered },
        throughX: by_planner { interactive, rendered },
        throughY: by_planner { interactive, rendered },
        directionX: by_planner,
        directionY: by_planner,
        // Where its label sits (ADR 0089).
        labelPosition: choice(crate::components::LINE_LABEL_POSITIONS) { rendered },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        // Attributes read back as the current core shows them (ADR 0124).
        labelIsName: echo("false"),
        applyStyleToLabel: echo("false"),
        maskLabel: echo("false"),
        // How many coordinates its points have, a constant in the plane;
        // three for a ray given by points of three (ADR 0137).
        // Rendered: a ray with none has no value and isn't drawn.
        numDimensions: by_planner { rendered },
        // Whether a reader may drag it (ADR 0070): true unless written
        // false, or false on a container around it.
        draggable: by_planner { rendered, boolean },
        // Its endpoint, its through point and its direction in space, as
        // math (ADR 0137, amended); read by a reference to one whole or to
        // its third coordinate, never planned in the plane.
        inSpace: by_planner { unnamed },
    }
    combined_props {
        endpoint: [endpointX, endpointY],
        through: [throughX, throughY],
        direction: [directionX, directionY],
    }
    alternate_names {
        endpointX1: endpointX,
        endpointX2: endpointY,
        throughX1: throughX,
        throughX2: throughY,
        directionX1: directionX,
        directionX2: directionY,
    }
    // A point constrained to it is moved onto it (ADR 0080).
    // Its style overrides (ADR 0084), over its style's.
    presentation { lineStyle, lineWidth, applyStyleToLabel, maskLabel }
    constrain_target { ports: [endpointX, endpointY, throughX, throughY], shape: Ray }
    // One point dragged alone holds the other where it is, as the current
    // core's `moveRay` does, so a ray given by a direction turns about the
    // point not moved (ADR 0125).
    drag { anchors { endpoint: [through], through: [endpoint] } }
    attributes {
        endpoint: Point,
        through: Point,
        direction: Point,
        draggable: Flag(true),
    }
    // A click or a focus changes nothing of it; a button may wait on one
    // (`triggerWhenObjectsClicked`, ADR 0042).
    actions { rayClicked: super::point::nothing [Click], rayFocused: super::point::nothing [Focus] }
    params {
        // The endpoint and direction when not given: (0, 0) and (1, 0).
        ENDPOINTX, ENDPOINTY, DIRECTIONX, DIRECTIONY,
    }
    children: None,
    planner: Plan(plan),
}

/// Plans a ray from any two of `endpoint`, `through` and `direction`;
/// given all three, `through` is ignored, as in the current core.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let at = Props::PORTS;
    // A part read from what a reader enters can be no point, which leaves
    // the ray blank: an info at it, at load (DIAGNOSTICS-2.9, #5180). An
    // entry of a list (`$l[1]`) has its own (ADR 0137).
    for name in ["endpoint", "through", "direction"] {
        if ctx.attr_ref_written(name).is_some_and(|r| r.contains('[')) {
            continue;
        }
        // What a case holds is no value a reader enters: that it may show
        // none is told at the reference (VALUES-1.2).
        if !ctx.position_reads_an_input(Some(name)) {
            continue;
        }
        ctx.info_if_reader_decides(
            name,
            crate::diagnostics::Meanwhile::Blank,
            &format!("`{name}` is read from what a reader enters: while that is no point, the ray is blank"),
        );
    }
    let attrs = Attrs::of(ctx.record());
    let points = [attrs.endpoint, attrs.through, attrs.direction].map(|p| {
        p.map(|p| match p {
            // A symbol or another math that is no point (`endpoint="B"`)
            // keeps its math, and the ray isn't drawn (ray.not-numbers).
            PointAttr::OtherDims(ref coords, Error::BadMath { .. })
                if let [x @ Source::Flow(Flow::Symbol(_))] = &coords[..] =>
            {
                Ok(GivenPoint::Tuple([
                    x.clone(),
                    Source::constant(crate::program::WHOLE),
                ]))
            }
            PointAttr::OtherDims(coords, e) => match <[Source; 3]>::try_from(coords) {
                Ok(three) => Ok(GivenPoint::Tuple3(three)),
                Err(_) => Err(e),
            },
            p => p.point(),
        })
        .transpose()
    });
    let [endpoint, through, direction] = points;
    let points = [endpoint?, through?, direction?];
    let mut wiring = ElemWiring::of(ComponentType::Ray);
    let thirds = thirds(ctx, &mut wiring, &points)?;
    let mismatch = mismatch(ctx, &thirds);
    let point = |k: usize, a| points[k].as_ref().map(|p| Wire::point(p, a, 0));
    // A direction written from the ray's own endpoint, or through point, the
    // one of them written: that part as written, which doesn't depend on the
    // direction, so no cycle, as a vector's displacement is (#5439).
    let own = match &points[2] {
        Some(GivenPoint::Ref(p)) => ctx.own_prop_named(*p),
        _ => None,
    };
    let mut start = point(0, attr::endpoint);
    let mut end = point(1, attr::through);
    let mut offset = point(2, attr::direction);
    let from = match own.as_deref() {
        Some("endpoint") => Some(&mut start),
        Some("through") if points[0].is_none() => Some(&mut end),
        _ => None,
    };
    if let Some(Some(part)) = from {
        let held = part.clone().map(|w| wiring.hidden_wire(w));
        *part = held.map(Wire::own);
        offset = Some(held.map(Wire::own));
    }
    let given = PairGiven {
        start,
        end,
        offset,
        start_default: Wire::point_or_default(
            None,
            attr::endpoint,
            0,
            ([param::ENDPOINTX, param::ENDPOINTY], [0.0, 0.0]),
        ),
        offset_default: Wire::point_or_default(
            None,
            attr::direction,
            0,
            ([param::DIRECTIONX, param::DIRECTIONY], [1.0, 0.0]),
        ),
    };
    let mut planned = plan_pair(
        ctx,
        &mut wiring,
        [
            at.endpointX,
            at.endpointY,
            at.throughX,
            at.throughY,
            at.directionX,
            at.directionY,
        ],
        given,
        (
            "doenet-w0005",
            "Ray is prescribed by through, endpoint, and direction.  Ignoring specified through.",
            "through",
        ),
    );
    // Between two symbols the direction is the math of both, no pair.
    let symbol = |k: usize| {
        matches!(&points[k], Some(GivenPoint::Tuple([_, Source::Leaf(Leaf::Const(y))]))
            if y.to_bits() == crate::program::WHOLE.to_bits())
    };
    if points[2].is_none() && symbol(0) && symbol(1) {
        planned[5] = Source::constant(crate::program::WHOLE).into();
    }
    // Two that disagree on their coordinates leave the third of the three
    // blank, and each given one as it is.
    if let Some((first, second)) = mismatch {
        let attr = [attr::endpoint, attr::through, attr::direction];
        let of = |k: usize| match &points[k] {
            Some(p) if k == first || k == second => Wire::point(p, attr[k], 0),
            _ => [Wire::missing(), Wire::missing()],
        };
        let [[ex, ey], [tx, ty], [dx, dy]] = [0, 1, 2].map(of);
        planned = [ex, ey, tx, ty, dx, dy];
    }
    let [ex, ey, tx, ty, dx, dy] = planned;
    let (num_dimensions, in_space) = in_space(&mut wiring, thirds, mismatch.is_some());
    wiring.set_planned(Planned {
        numDimensions: num_dimensions,
        inSpace: in_space,
        endpointX: ex,
        endpointY: ey,
        throughX: tx,
        throughY: ty,
        directionX: dx,
        directionY: dy,
        draggable: Wire::scalar(
            ctx.draggable(attrs.draggable)?,
            GivenId::Attr(attr::draggable, 0),
        ),
    });
    Ok(wiring)
}

/// What a point of the ray has for a third coordinate.
enum Third {
    /// None: it is in the plane.
    None,
    /// The one the DoenetML gives.
    Given(Source),
    /// A list input's: 0 while its point has two, and whether it has three.
    Live([Port; 2]),
}

/// What the ray's endpoint, through point and direction, as given, have for
/// a third coordinate; None for one not given, or ignored (a through point
/// beside the other two).
fn thirds(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    points: &[Option<GivenPoint>; 3],
) -> Result<[Option<Third>; 3]> {
    let mut thirds = [None, None, None];
    let ignored = points[0].is_some() && points[2].is_some();
    for (k, p) in points.iter().enumerate() {
        let Some(p) = p else { continue };
        if k == 1 && ignored {
            continue;
        }
        thirds[k] = Some(match p {
            GivenPoint::Tuple3([_, _, z]) => Third::Given(z.clone()),
            GivenPoint::Ref(p) if ctx.names_three(*p) => {
                Third::Given(Source::reference(ctx.with_prop(*p, "z")?))
            }
            GivenPoint::Ref(p) if let Some(third) = ctx.live_point(*p)? => {
                Third::Live(live_third(wiring, third))
            }
            _ => Third::None,
        });
    }
    Ok(thirds)
}

/// The two of the ray's `thirds` the DoenetML gives different numbers of
/// coordinates, so it has no value, with an error at it (`doenet-w0006`,
/// DIAGNOSTICS-2.8, #5234), as a vector (ADR 0137).
fn mismatch(ctx: &mut PlanCtx<'_, '_>, thirds: &[Option<Third>; 3]) -> Option<(usize, usize)> {
    let (first, second) = if thirds[2].is_some() {
        (2, if thirds[0].is_some() { 0 } else { 1 })
    } else {
        (0, 1)
    };
    let count = |k: usize| match thirds[k] {
        Some(Third::None) => Some(2),
        Some(Third::Given(_)) => Some(3),
        _ => None,
    };
    let (a, b) = (count(first)?, count(second)?);
    if a == b {
        return None;
    }
    let names = ["endpoint", "through", "direction"];
    let message = format!(
        "`{}` gives this `<ray>` {a} coordinates, and its `{}` has {b}, so the ray has no value. Give them the same number of coordinates.",
        names[first], names[second]
    );
    let args = [
        ("first", names[first].to_string()),
        ("firstCount", a.to_string()),
        ("second", names[second].to_string()),
        ("secondCount", b.to_string()),
    ];
    ctx.error_listing("doenet-w0006", &message, &args, Vec::new());
    Some((first, second))
}

/// The ray's `numDimensions` and `inSpace` (ADR 0137): in the plane, two
/// and nothing. Those that give it its value have as many coordinates each,
/// or it has none.
fn in_space(wiring: &mut ElemWiring, thirds: [Option<Third>; 3], mismatched: bool) -> (Wire, Wire) {
    let at = Props::PORTS;
    if !thirds.iter().flatten().any(|t| !matches!(t, Third::None)) {
        return (Wire::constant(2.0), Wire::absent());
    }
    let xy = [
        [at.endpointX, at.endpointY],
        [at.throughX, at.throughY],
        [at.directionX, at.directionY],
    ];
    let whole =
        |held: Vec<Port>| Wire::computed(OpSpec::Sym(SymKind::Tuple { n: 4, kinds: 0 }), held);
    if mismatched {
        let mut held = vec![wiring.hidden(Source::absent())];
        for (xy, third) in xy.into_iter().zip(thirds) {
            held.push(match third {
                Some(Third::Given(z)) => {
                    let z = wiring.hidden(z);
                    held_point(wiring, None, xy, z)
                }
                Some(_) => wiring.hidden(Source::computed(
                    OpSpec::Sym(SymKind::Tuple { n: 2, kinds: 0 }),
                    xy.to_vec(),
                )),
                None => wiring.hidden_wire(Wire::missing()),
            });
        }
        return (Wire::missing(), whole(held));
    }
    // Whether each that gives it its value has three coordinates.
    let mut threes = Vec::new();
    let mut zs = [None; 3];
    for (k, third) in thirds.into_iter().enumerate() {
        let Some(third) = third else { continue };
        let [z, three] = match third {
            Third::None => [0.0, 0.0].map(|v| wiring.hidden(Source::constant(v))),
            Third::Given(z) => [wiring.hidden(z), wiring.hidden(Source::constant(1.0))],
            Third::Live(third) => third,
        };
        zs[k] = Some(z);
        threes.push(three);
    }
    // Two, three, or no value while they disagree.
    let n = threes.len() as f64;
    let sum = threes
        .into_iter()
        .reduce(|a, b| wiring.hidden(Source::computed(OpSpec::Add, vec![a, b])))
        .expect("a point in space: checked above");
    let [none, all] = [0.0, n].map(|v| {
        let v = wiring.hidden(Source::constant(v));
        wiring.hidden(Source::computed(OpSpec::Eq, vec![sum, v]))
    });
    let all = wiring.hidden(Source::computed(OpSpec::Add, vec![all, all]));
    let which = wiring.hidden(Source::computed(OpSpec::Add, vec![none, all]));
    let dims = [2.0, 3.0].map(|v| wiring.hidden(Source::constant(v)));
    let count = wiring.hidden(Source::vector(
        VecOp::Choose { n: 2 },
        vec![which, dims[0], dims[1]],
    ));
    // The third of each, from two as the first two are (`plan_pair`).
    let zero = wiring.hidden(Source::constant(0.0));
    let mut by = |op, a, b| wiring.hidden(Source::computed(op, vec![a, b]));
    let zs = match zs {
        [_, Some(t), Some(d)] => [by(OpSpec::Sub, t, d), t, d],
        [e, _, Some(d)] => {
            let e = e.unwrap_or(zero);
            [e, by(OpSpec::Add, e, d), d]
        }
        [e, Some(t), None] => {
            let e = e.unwrap_or(zero);
            [e, t, by(OpSpec::Sub, t, e)]
        }
        [e, None, None] => {
            let e = e.unwrap_or(zero);
            [e, e, zero]
        }
    };
    let mut held = vec![wiring.hidden(Source::absent())];
    for (xy, z) in xy.into_iter().zip(zs) {
        held.push(held_point(wiring, Some(count), xy, z));
    }
    (Wire::own(count), whole(held))
}

#[cfg(all(test, feature = "testing"))]
#[path = "ray.spec.rs"]
mod spec;
