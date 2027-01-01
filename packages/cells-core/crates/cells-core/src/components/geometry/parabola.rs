//! `<parabola>`: `y = a x² + b x + c` through 0 to 3 points, or with a
//! vertex and at most one point (`VecOp::Parabola`), drawn as a curve
//! through its samples over the graph's x-range (`SymKind::SampleQuadratic`),
//! as a `<function>`'s curve is.

use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::Result;
use crate::limits::byte;
use crate::program::{Post, SimplifyLevel, SymKind, VecOp};

component! {
    /// `<parabola through="(1,2) (3,4)"/>`, `<parabola vertex="(1,2)"/>`:
    /// its coefficients and vertex, as the current core finds them; with
    /// nothing given, `y = x²`. A request on the coefficients or the
    /// vertex moves the points onto the parabola asked for.
    tags: ["parabola"],
    // Its coefficients, equation and vertex are its location, which
    // `fixLocation` holds (INHERITANCE-2.1, #4959). Outside a graph it is
    // drawn as its equation, as a line is (REFERENCES-1.3, #5247).
    flags: [copyable, located, value_in_text],
    props {
        a: by_planner,
        b: by_planner,
        c: by_planner,
        vertexX: by_planner,
        vertexY: by_planner,
        xmin: by_planner { rendered },
        xmax: by_planner { rendered },
        // Always 1: the bridge draws it as a `<function>`'s curve.
        curve: by_planner { rendered },
        samples: by_planner { rendered, sampled: curve },
        // `y = a x² + b x + c`, its numbers folded where they stand, as
        // the current core's `equation`.
        equation: by_planner,
        // Whether a reader may drag it (ADR 0070): true unless written
        // false, or false on a container around it.
        draggable: by_planner { rendered, boolean },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        // Attributes read back as the current core shows them (ADR 0124).
        labelIsName: echo("false"),
        applyStyleToLabel: echo("false"),
        maskLabel: echo("false"),
        labelPosition: choice(crate::components::POINT_LABEL_POSITIONS) { rendered },
        numDiscretizationPoints: echo("1000"),
        periodic: echo("false"),
        splineTension: echo("0.8"),
        extrapolateBackward: echo("false"),
        extrapolateForward: echo("false"),
        splineForm: echo_choice(&["centripetal", "uniform"]),
        showCoordsWhenDragging: echo("true"),
        // Its parameter's range, as the current core gives it: the whole line.
        parMin: computed(OpSpec::Copy, [(f64::NEG_INFINITY)]),
        parMax: computed(OpSpec::Copy, [(f64::INFINITY)]),
    }
    combined_props {
        vertex: [vertexX, vertexY],
    }
    // Its through points as given, which a request moves, and the
    // parabola with them (`$p.throughPoint2`, `$p.throughPointX2_1`).
    list {
        names: [throughPoints],
        item: throughPoint,
        coords: [throughX, throughY],
        alternate_name: throughPointX,
        attribute: through,
    }
    alternate_names {
        vertexX1: vertexX,
        vertexX2: vertexY,
    }
    // Its style overrides (ADR 0084), over its style's.
    presentation { lineStyle, lineWidth, applyStyleToLabel, maskLabel, showCoordsWhenDragging }
    // A point constrained to it goes to its nearest point (ADR 0100).
    constrain_target { ports: [a, b, c], shape: Parabola }
    attributes {
        through: PlanarPoints(3),
        vertex: Point,
        draggable: Flag(true),
        // Read back as written (their echoes); drawn as a function's
        // curve is, whatever they say. No `flipFunction`: a parabola has
        // none (parabola.no-flip-function).
        numDiscretizationPoints: Text,
        splineTension: Text,
        splineForm: Text,
        periodic: Text,
        extrapolateBackward: Text,
        extrapolateForward: Text,
        nearestPointAsCurve: Text,
    }
    // Drawn in a graph, a click or a focus changes nothing of it; a button
    // may wait on one (`triggerWhenObjectsClicked`, #3346).
    actions {
        curveClicked: super::point::nothing [Click],
        curveFocused: super::point::nothing [Focus],
    }
    params {
        // The leading coefficient where the points leave it free, and,
        // through no point, the other two.
        A, B, C,
    }
    children: None,
    planner: Plan(plan),
}

/// Plans the coefficients and vertex from `through` and `vertex`, and the
/// curve's samples over the x-range of the graph it sits in, else
/// [-10, 10].
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    // A position read from what a reader enters (DIAGNOSTICS-2.9, #5180).
    super::info_if_position_from_input(ctx, Some("vertex"));

    let at = Props::PORTS;
    let attrs = Attrs::of(ctx.record());
    let through = attrs.through;
    // The through points are the list (ADR 0016), the coefficients
    // planned over its ports, so a request on either reaches the other.
    let mut wiring = ElemWiring::with_list(ComponentType::Parabola, through.len());
    wiring.set_list(
        through
            .iter()
            .enumerate()
            .map(|(k, p)| Wire::point(p, attr::through, k))
            .collect(),
    );
    let through_ports: Vec<[Port; 2]> = wiring.items().collect();
    // A `vertex` that isn't a point is an error at it, and the parabola is
    // made as if it weren't written (DIAGNOSTICS-2.8, #5234).
    let vertex = match attrs.vertex {
        Some(PointAttr::NotAPoint(error)) => {
            ctx.error_not_boxing(&crate::error::Error::AtAttr {
                attr: "vertex".into(),
                error: Box::new(error),
            });
            None
        }
        // Three coordinates are a point in space, its third dropped.
        Some(PointAttr::OtherDims(coords, error)) if coords.len() != 3 => {
            ctx.error_not_boxing(&crate::error::Error::AtAttr {
                attr: "vertex".into(),
                error: Box::new(error),
            });
            None
        }
        given => super::in_plane(ctx, "vertex", given)?,
    };
    // A parabola is fixed by three points, or by its vertex and one: past
    // that, the first are used, and the rest are a warning at `through`
    // (parabola.vertex, DIAGNOSTICS-2.1, #5247). They stay its through
    // points, which a reader can still name and move.
    let most = if vertex.is_some() { 1 } else { 3 };
    // Points of a repeat whose count a value gives, each there or not.
    let live = (through.iter()).any(|p| matches!(p, GivenPoint::Iteration(_)));
    if through.len() > most && !live {
        let message = if vertex.is_some() {
            format!(
                "A `<parabola>` with a vertex goes through one more point, and this one is given {}: only the first is used.",
                through.len()
            )
        } else {
            format!(
                "A `<parabola>` goes through at most three points, and this one is given {}: only the first three are used.",
                through.len()
            )
        };
        ctx.warn_at_attribute(
            "through",
            "cells-parabola-too-many-points",
            &message,
            &[
                ("count", through.len().to_string()),
                ("withVertex", vertex.is_some().to_string()),
            ],
        );
    }
    let used = through.len().min(most);
    // Written points above one another, or a point above the vertex, lie
    // on no parabola: a warning at `through`, and the values are blank
    // (VALUES-1.2, DIAGNOSTICS-2.1, #5121). Points whose coordinates a
    // reader enters can come to be so: an info at `through`, at load
    // (parabola.no-parabola, DIAGNOSTICS-2.9, #5180). Points only free
    // drags move have one only where they stand so at the load.
    let above = |p: &[f64; 2], q: &[f64; 2]| p[0] == q[0] && p[1] != q[1];
    let any_above = |points: &[[f64; 2]]| {
        (points.iter().enumerate()).any(|(i, p)| points[i + 1..].iter().any(|q| above(p, q)))
    };
    // Whether a reader can drag some of them, and where all start.
    let mut dragged = false;
    let starts: Vec<[f64; 2]> = (vertex.iter().chain(&through[..used]))
        .filter_map(|p| match p {
            GivenPoint::Ref(p) => ctx.dragged_from(*p).inspect(|_| dragged = true),
            p => p.literal(),
        })
        .collect();
    if vertex.iter().count() + used > 1
        && (ctx.attr_reads_an_input("through")
            || ctx.attr_reads_an_input("vertex")
            || dragged && any_above(&starts))
    {
        ctx.info_at_attribute(
            Some("through"),
            "cells-parabola-may-be-above",
            "A reader can set where this `<parabola>`'s points are: while two of them stand one above the other, no parabola goes through them, and it is blank.",
            &[],
        );
    }
    {
        let written: Option<Vec<[f64; 2]>> = vertex
            .iter()
            .chain(&through[..used])
            .map(GivenPoint::literal)
            .collect();
        if written.is_some_and(|points| any_above(&points)) {
            ctx.warn_at_attribute(
                "through",
                "cells-parabola-above",
                "Two points this `<parabola>` is given stand one above the other, so no parabola goes through them.",
                &[],
            );
        }
    }
    let [a, b, c, vertex_x, vertex_y] = {
        let mut args = vec![wiring.param(param::A, 1.0)];
        match &vertex {
            Some(v) => args.extend(wiring.hidden_point_of(v, attr::vertex, 0)),
            None if through.is_empty() => {
                args.push(wiring.param(param::B, 0.0));
                args.push(wiring.param(param::C, 0.0));
            }
            None => {}
        }
        if live {
            let own = match args[1..] {
                [x, y] => [x, y],
                _ => [0, 1].map(|_| wiring.hidden(Source::constant(0.0))),
            };
            args.extend(points_there(ctx, &mut wiring, &through, used, own)?);
        } else {
            args.extend(through_ports[..used].iter().flatten());
        }
        let op = VecOp::Parabola {
            through: byte(used),
            vertex: vertex.is_some(),
        };
        ElemWiring::vector([at.a, at.b, at.c, at.vertexX, at.vertexY], op, args)
    };
    // As a function's curve is sampled (CORE-REQUESTS row 29).
    let [xmin, xmax] = crate::components::values::curve::graph_range(ctx);
    let draggable = Wire::scalar(
        ctx.draggable(attrs.draggable)?,
        GivenId::Attr(attr::draggable, 0),
    );
    // Blank where there is no parabola (VALUES-1.2, #5121).
    let written = ctx.own_ports_expr(
        &[at.a, at.b, at.c],
        |n| format!("y = {} x^2 + {} x + {}", n[0], n[1], n[2]),
        Post::Level {
            level: SimplifyLevel::NumbersPreserveOrder,
            expand: false,
        },
    );
    let written = wiring.hidden(written);
    let finite = wiring.hidden(Source::computed(OpSpec::IsFinite, vec![at.a]));
    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, finite, 1.0));
    let none = wiring.hidden(Source::constant(crate::program::MISSING));
    let equation = Wire::from(Source::vector(
        VecOp::Choose { n: 2 },
        vec![pick, none, written],
    ));
    wiring.set_planned(Planned {
        draggable,
        a,
        b,
        c,
        vertexX: vertex_x,
        vertexY: vertex_y,
        xmin,
        xmax,
        curve: Wire::constant(1.0),
        samples: Wire::computed(
            OpSpec::Sym(SymKind::SampleQuadratic),
            vec![at.a, at.b, at.c, at.xmin, at.xmax],
        ),
        equation,
    });
    Ok(wiring)
}

/// The first `used` of `through`, one that isn't there at one that is, or at
/// `own` where none is: points that coincide count once.
fn points_there(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    through: &[GivenPoint],
    used: usize,
    own: [Port; 2],
) -> Result<Vec<Port>> {
    let mut points: Vec<[Port; 2]> = wiring.items().take(used).collect();
    let mut picks = Vec::with_capacity(used);
    for p in &through[..used] {
        picks.push(match p {
            GivenPoint::Iteration(r) => Some(super::line::pick_of_iteration(ctx, wiring, *r)?),
            _ => None,
        });
    }
    let mut or = |k: usize, other: [Port; 2], p: [Port; 2]| match picks[k] {
        Some(pick) => [0, 1].map(|j| wiring.hidden(super::line::or_given(pick, other[j], p[j]))),
        None => p,
    };
    points[0] = (0..used).rev().fold(own, |at, k| or(k, at, points[k]));
    for k in 1..used {
        points[k] = or(k, points[k - 1], points[k]);
    }
    Ok(points.into_iter().flatten().collect())
}

#[cfg(all(test, feature = "testing"))]
#[path = "parabola.spec.rs"]
mod spec;
