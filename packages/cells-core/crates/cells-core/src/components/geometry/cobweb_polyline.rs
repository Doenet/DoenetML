//! `<cobwebPolyline>`: a cobweb diagram of the function its `function`
//! names, as the current core's `CobwebPolyline.js`. Its vertices are a
//! capped list (ADR 0041 decision 2) whose live length is `numPoints`:
//! the first its initial point, each later one where the student placed
//! it (its essential original vertex, starting at `defaultPoint` or the
//! graph's center), attracted to where it belongs when within
//! `attractThreshold` of it (an odd vertex to `(x, f(x))` under the one
//! before, an even one to the diagonal `(y, y)` beside it), and always
//! there with `lockToSolution`.

use super::region_between_curves::function_props;
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::diagnostics::{LIMIT, limit_args};
use crate::error::{Error, Result};
use crate::limits::two_bytes;
use crate::program::{Reduction, SymKind, VecOp};

component! {
    /// `<cobwebPolyline function="$f" initialPoint="(1,0)" numPoints="5"/>`:
    /// the cobweb of iterating `f` from the initial point, its vertices
    /// draggable and attracted to where they belong.
    tags: ["cobwebPolyline"],
    flags: [copyable, located],
    renders: InGraph,
    props {
        // How many vertices it shows: the live length.
        numPoints: by_planner { rendered, no_location },
        // Within what distance a vertex is attracted.
        attractThreshold: by_planner { no_location },
        // Whether every vertex is where it belongs whatever the drag.
        lockToSolution: by_planner { boolean },
        // How many iterations a full credit asks for.
        numIterationsRequired: by_planner { no_location },
        // The initial point, the first vertex.
        initialPointX1: by_planner,
        initialPointX2: by_planner,
        // How many vertices after the first are graded, and are where
        // they belong, and their fraction (0 with none).
        numGradedVertices: by_planner,
        numCorrectVertices: by_planner,
        fractionCorrectVertices: by_planner,
        // As above, at least `2 numIterationsRequired - 1` graded.
        numGradedVerticesAdjusted: by_planner,
        fractionCorrectVerticesAdjusted: by_planner,
        // How many iterate values the vertices show: `ceil((n + 1) / 2)`.
        numIterateValues: by_planner,
        // Whether a vertex's drag may move it.
        draggable: by_planner { rendered, boolean },
        // 1 when the author hides it.
        hide: by_planner { rendered },
        // The symbol a renderer names the iterates by (`x_1`): its
        // `variable`, else its function's.
        variable: by_planner { rendered },
        // Its function's curve, drawn with it: 1 when it has a function,
        // and its samples over the graph's x-range cut to the function's
        // domain, as a function's curve (ADR 0049).
        curve: by_planner { rendered },
        xmin: by_planner { rendered },
        xmax: by_planner { rendered },
        samples: by_planner { rendered, sampled: curve },
        // A polyline's, as the current core's (`CobwebPolyline` extends
        // `Polyline`): a drag moves no vertex but the one dragged, so
        // these are its defaults. Its vertices are as draggable as it is,
        // unless `verticesDraggable` says otherwise: false stops every drag,
        // as no drag moves the whole.
        preserveSimilarity: by_planner { boolean },
        allowDilation: by_planner { boolean },
        verticesDraggable: by_planner { rendered, boolean },
        // Its length, the sum over its edges, and its center, the mean of
        // its vertices, each made only where read (ADR 0127).
        length: by_planner { derived },
        cx: by_planner { derived },
        cy: by_planner { derived },
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        // Attributes read back as the current core shows them (ADR 0124).
        labelIsName: echo("false"),
        applyStyleToLabel: echo("false"),
        maskLabel: echo("false"),
        showCoordsWhenDragging: echo("true"),
        // Its points' coordinates: two, as its points' are here (#2989).
        numDimensions: computed(OpSpec::Copy, [(2.0)]),
        // Not `rigid`, `allowRotation`, `allowTranslation` or
        // `allowReflection`, which nothing here reads.
    }
    combined_props {
        initialPoint: [initialPointX1, initialPointX2],
        center: [cx, cy],
    }
    list {
        names: [vertices],
        item: vertex,
        capped: [x, y], live: numPoints,
        // A vertex drag requests one; the renderer draws every one.
        interactive: true,
        rendered: true,
        // Whether vertex `k + 1` is where it belongs, entry `k`; the
        // iterate values, `x_0` the initial point's `x` and `x_k` vertex
        // `2 k - 1`'s `y`: each the missing value past its length.
        sequences: [correctVertices, iterateValues],
        // As many iterate values as `numIterateValues` says, and a flag
        // for each vertex graded.
        sequence_live: [correctVertices: numGradedVertices, iterateValues: numIterateValues],
    }
    alternate_names {
        numVertices: numPoints,
        centerX1: cx,
        centerX2: cy,
    }
    // Its style overrides (ADR 0084), over its style's.
    presentation { lineStyle, lineWidth, applyStyleToLabel, maskLabel, showCoordsWhenDragging }
    attributes {
        function: Ref,
        initialPoint: Point,
        numPoints: Scalar,
        attractThreshold: Scalar,
        lockToSolution: Flag(false),
        defaultPoint: Point,
        numIterationsRequired: Scalar,
        draggable: Flag(true),
        verticesDraggable: OptFlag,
        hide: Flag(false),
        variable: Math,
    }
    params {
        // The initial point's coordinates when no attribute gives it.
        INITIAL,
        // Vertex `k`'s coordinates as placed, `2 (k - 1) + j`.
        ORIGINAL,
    }
    children: None,
    planner: Plan(plan),
}

/// The most vertices a cobweb holds: each takes about a dozen
/// ports of an element's (`MAX_PORTS`). A `numPoints` that is no literal
/// makes a cobweb of [`LIVE_VERTICES`], or as many as the load finds it asks
/// for.
pub(crate) const MAX_VERTICES: usize = crate::limits::MAX_PLACED_VERTICES;

/// How many vertices one whose count only the run knows holds unless more
/// are asked for: its places are planned whether they show or not.
const LIVE_VERTICES: usize = 18;

/// The warning for a point attribute that is no point.
const INVALID_POINT: (&str, &str) = (
    "cells-cobweb-point",
    "The `initialPoint` or `defaultPoint` of this `<cobwebPolyline>` is not a point, so it is undefined.",
);

/// How many vertices a `numPoints` of `v` asks for: it rounded, and one,
/// as with none written, where it is below 0 or no number
/// (`cobwebPolyline.vertices`).
fn vertex_count(v: f64) -> f64 {
    if v.is_finite() && v >= 0.0 {
        v.round()
    } else {
        1.0
    }
}

/// A point attribute's coordinates, undefined with a warning when it is
/// no point; None when not given.
fn point_attr(ctx: &mut PlanCtx<'_, '_>, p: Option<PointAttr>) -> Result<Option<GivenPoint>> {
    Ok(match p {
        Some(
            PointAttr::NotAPoint(crate::error::Error::BadMath { .. })
            | PointAttr::OtherDims(_, crate::error::Error::BadMath { .. }),
        ) => {
            let w = ctx.warn(INVALID_POINT.0, INVALID_POINT.1);
            Some(GivenPoint::Tuple([
                Source::undefined(w),
                Source::undefined(w),
            ]))
        }
        Some(p) => Some(p.point()?),
        None => None,
    })
}

/// `v` where the choice `gate` is 1, else missing: a vertex a live count may
/// hide, which stays a symbol where it is one (a `defaultPoint` of `(a,b)`).
fn gated(gate: Port, v: Port) -> Source {
    Source::vector(VecOp::Choose { n: 1 }, vec![gate, v])
}

/// The sum of `ports`, 0 of none, as many at a time as an operator reads.
fn sum(wiring: &mut ElemWiring, ports: &[Port]) -> Port {
    let mut total: Option<Port> = None;
    for chunk in ports.chunks(crate::limits::MAX_VEC_IN) {
        let part = wiring.hidden(Source::vector(
            VecOp::Reduce {
                op: Reduction::Sum,
                n: chunk.len() as u8,
            },
            chunk.to_vec(),
        ));
        total = Some(match total {
            None => part,
            Some(t) => wiring.hidden(Source::computed(OpSpec::Add, vec![t, part])),
        });
    }
    total.unwrap_or_else(|| wiring.hidden_wire(Wire::constant(0.0)))
}

/// Its length, the sum over its edges of their lengths (its closed
/// perimeter less the closing edge), and its center, the mean of its
/// vertices, each only where read (ADR 0127). Over every vertex it holds,
/// so for a literal `numPoints`, whose live length is its cap; for
/// another, whose live length only a build knows, they are refused with a
/// warning, as they would count the hidden ones.
fn measures(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    attrs: &Attrs,
    items: &[[Port; 2]],
) -> [Wire; 3] {
    let wanted = ["length", "cx", "cy"].map(|name| ctx.reads_prop(name));
    if !wanted.contains(&true) {
        return [(); 3].map(|_| Wire::absent());
    }
    match &attrs.numPoints {
        // No vertex: a length of 0, and no center.
        Some(Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v))) if *v <= 0.0 => {
            return [Wire::constant(0.0), Wire::absent(), Wire::absent()];
        }
        Some(Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v))) if v.is_finite() => {}
        None => {}
        Some(_) => {
            let w = ctx.warn_with(
                LIMIT,
                "the length and center of a cobweb whose numPoints is not a number written in it are not supported",
                &limit_args(ctx.component_type().tag(), None),
            );
            return [(); 3].map(|_| Wire::undefined(w));
        }
    }
    let n = items.len();
    let vertices: Vec<Port> = items.iter().flatten().copied().collect();
    // Each coordinate's mean, which a request does not reach (a center
    // that moves it would move vertices computed from the function).
    let [cx, cy] = [0, 1].map(|j| {
        if wanted[1 + j] {
            let along: Vec<Port> = items.iter().map(|v| v[j]).collect();
            let total = sum(wiring, &along);
            let n = wiring.hidden_wire(Wire::constant(n as f64));
            Wire::computed(OpSpec::Div, vec![total, n])
        } else {
            Wire::absent()
        }
    });
    let length = if !wanted[0] {
        Wire::absent()
    } else if n < 2 {
        Wire::constant(0.0)
    } else {
        let perimeter = wiring.hidden_vector(
            VecOp::PolygonMeasures {
                n: two_bytes(n),
                closed: true,
            },
            vertices,
        )[0];
        let ([x1, y1], [x2, y2]) = (items[0], items[n - 1]);
        let dx = wiring.hidden(Source::computed(OpSpec::Sub, vec![x2, x1]));
        let dy = wiring.hidden(Source::computed(OpSpec::Sub, vec![y2, y1]));
        let dx2 = wiring.hidden(Source::computed(OpSpec::Mul, vec![dx, dx]));
        let dy2 = wiring.hidden(Source::computed(OpSpec::Mul, vec![dy, dy]));
        let sq = wiring.hidden(Source::computed(OpSpec::Add, vec![dx2, dy2]));
        let closing = wiring.hidden(Source::computed(OpSpec::Sqrt, vec![sq]));
        Wire::computed(OpSpec::Sub, vec![perimeter, closing])
    };
    [length, cx, cy]
}

/// An info at load at each setting read from what a reader enters, which
/// they can leave no value (DIAGNOSTICS-2.9, #5180): a `numPoints` that is
/// none is read as not written, one vertex; an `initialPoint` that is no
/// point makes every vertex blank; an `attractThreshold` that is none
/// attracts nothing, so only a vertex placed exactly is right.
fn info_from_input(ctx: &mut PlanCtx<'_, '_>, attrs: &Attrs) {
    use crate::diagnostics::{Meanwhile, meanwhile_args};
    let numbers = [
        (
            "numPoints",
            attrs.numPoints.as_ref(),
            Meanwhile::Unwritten,
            "`numPoints` is read from what a reader enters: while that is no number or is below 0, it is read as not written, one vertex",
        ),
        (
            "attractThreshold",
            attrs.attractThreshold.as_ref(),
            Meanwhile::Default("0"),
            "`attractThreshold` is read from what a reader enters: while that is no number, it is 0, and only a vertex placed exactly where it belongs is right",
        ),
    ];
    for (name, source, meanwhile, message) in numbers {
        // A negative `attractThreshold` has its own info.
        let least = match name {
            "numPoints" => 0.0,
            _ => f64::NEG_INFINITY,
        };
        if let Some(source) = source
            && ctx
                .input_may_leave_invalid(source, |v| v.is_finite() && v >= least)
                .is_some()
        {
            ctx.info_at_attribute(
                Some(name),
                "cells-setting-default",
                message,
                &meanwhile_args(name, meanwhile),
            );
        }
    }
    ctx.info_if_reader_decides(
        "initialPoint",
        Meanwhile::Blank,
        "`initialPoint` is read from what a reader enters: while that is no point, every vertex is blank",
    );
}

/// Plans the vertices, each from the one before (see the module's
/// documentation), and the grades the current core gives them.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let mut attrs = Attrs::of(ctx.record());
    info_from_input(ctx, &attrs);
    // One the DoenetML fixes below 0, or that is no number, is an error at
    // it (DIAGNOSTICS-2.8, #5534). A written one is replaced by the count
    // it asks for; one a value gives is held to a count as the run goes.
    super::refuse_untaken(ctx, "numPoints", super::Takes::NotNegative);
    if let Some(Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v))) = attrs.numPoints
        && vertex_count(v) != v
    {
        attrs.numPoints = Some(Source::constant(vertex_count(v)));
    }
    // Its cap: a literal `numPoints`'s, else the most it holds.
    // Whether its count is a cell, not a number written.
    let live_count = !matches!(
        &attrs.numPoints,
        None | Some(Source::Leaf(Leaf::Given(..) | Leaf::Const(_)))
    );
    let cap = match &attrs.numPoints {
        Some(Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v))) => {
            let n = v.max(1.0) as usize;
            if n > MAX_VERTICES {
                super::past_most(ctx, MAX_VERTICES);
            }
            n.min(MAX_VERTICES)
        }
        Some(_) => super::places(ctx, LIVE_VERTICES, MAX_VERTICES),
        None => 1,
    };
    let initial = point_attr(ctx, attrs.initialPoint.clone())?;
    let default_point = point_attr(ctx, attrs.defaultPoint.clone())?;
    let mut wiring = ElemWiring::with_list(ComponentType::CobwebPolyline, cap);
    // Whether it is locked: as written, or a cell where a value that can
    // change decides (`lockToSolution="$L"`, #3010).
    let lock = matches!(
        &attrs.lockToSolution,
        Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v)) if *v != 0.0
    );
    let given_lock = match ctx.condition_attr_nodes("lockToSolution") {
        Some(nodes) => Some(ctx.condition(&nodes, &mut wiring)?),
        None => match &attrs.lockToSolution {
            Source::Leaf(Leaf::Given(..) | Leaf::Const(_)) => None,
            live => Some(wiring.hidden(live.clone())),
        },
    };
    // Which of a vertex as placed and as locked it is, from 1.
    let locked_pick = given_lock.map(|l| wiring.hidden(Source::computed_k(OpSpec::Add, l, 1.0)));

    // The live length: `numPoints` (1 by default) held in `[0, cap]`.
    let given_n = wiring.hidden_wire(
        Wire::attr(attr::numPoints, attrs.numPoints.clone()).unwrap_or_else(|| Wire::constant(1.0)),
    );
    let given_n = if live_count {
        // Rounded (ATTRIBUTES-1.1), and one where it is below 0 or has no
        // value, as a blank one of an empty input (#5589).
        let finite = wiring.hidden(Source::computed_k(OpSpec::FiniteTo, given_n, 1.0));
        let counted = wiring.hidden(Source::computed_k(OpSpec::NonNegTo, finite, 1.0));
        let given_n = wiring.hidden(Source::computed(OpSpec::Round, vec![counted]));
        super::count_read(ctx, &mut wiring, given_n, LIVE_VERTICES, MAX_VERTICES)
    } else {
        given_n
    };
    let live = wiring.hidden(Source::computed_k(OpSpec::Min, given_n, cap as f64));
    // A negative threshold is read as not written, and one asked for
    // refused (INTERACTION-2.5, #5605).
    super::threshold_checks(
        ctx,
        None,
        "attractThreshold",
        attrs.attractThreshold.as_ref(),
        // Its blank info is its own already.
        false,
    );
    let threshold = match Wire::attr(attr::attractThreshold, attrs.attractThreshold.clone()) {
        Some(w) => {
            let given = wiring.hidden_wire(w);
            wiring.hidden(Source::computed_k(OpSpec::NonNegTo, given, 0.5))
        }
        None => wiring.hidden_wire(Wire::constant(0.5)),
    };

    // The function as an evaluation reads it: its domain and one piece;
    // and its curve, sampled over the graph's x-range cut to its domain.
    let mut function_curve = [
        Wire::absent(),
        Wire::constant(0.0),
        Wire::absent(),
        Wire::absent(),
        Wire::absent(),
    ];
    // None written: an attribute it can't work without
    // (cobwebPolyline.function-missing, #5533).
    if attrs.function.is_none() && ctx.written_attr_nodes("function").is_none() {
        return Err(Error::MissingAttribute {
            tag: "cobwebPolyline".into(),
            attr: "function".into(),
            why: "with no function, there is nothing to iterate".into(),
        });
    }
    let f: Option<Vec<Port>> = match attrs.function {
        Some(p) => {
            let (props, _) = function_props(ctx, &mut wiring, p)?;
            let [e, v, lo, hi, loc, hic] = props.map(|w| wiring.hidden_wire(w));
            let f =
                crate::components::values::curve::one_piece(&mut wiring, e, v, [lo, hi, loc, hic]);
            // Over the graph alone: the current core draws a cobweb's
            // function as JSXGraph's function graph, over the board.
            let graph = crate::components::prop::graph::Props::PORTS;
            let [gxmin, gxmax] = match (
                ctx.enclosing_graph_prop(graph.xmin),
                ctx.enclosing_graph_prop(graph.xmax),
            ) {
                (Some(lo), Some(hi)) => [Wire::from(lo), Wire::from(hi)],
                _ => [Wire::constant(-10.0), Wire::constant(10.0)],
            }
            .map(|w| wiring.hidden_wire(w));
            let range = wiring.hidden_vector(VecOp::DomainRange, vec![gxmin, gxmax, lo, hi]);
            let mut inputs = vec![range[0], range[1]];
            inputs.extend(f.iter().copied());
            function_curve = [
                Wire::own(v),
                Wire::constant(1.0),
                Wire::own(range[0]),
                Wire::own(range[1]),
                Wire::computed(OpSpec::Sym(SymKind::SampleFunction), inputs),
            ];
            Some(f)
        }
        None => None,
    };

    // The symbol the iterates are named by: `variable` when written,
    // which changes nothing iterated, else the function's.
    if let Some(nodes) = attrs.variable.as_deref() {
        let mt = ctx.math_text(nodes)?;
        let id = ctx.sym_math(nodes, &mt)?;
        function_curve[0] = Wire::from(Source::sym_expr(id, crate::program::Post::None));
    }

    // Where a vertex not yet placed starts: `defaultPoint`, else the
    // graph's center, else the origin.
    let start: [Port; 2] = match &default_point {
        Some(p) => wiring.hidden_point(p),
        None => {
            let bounds: Option<Vec<Source>> = ["xmin", "xmax", "ymin", "ymax"]
                .iter()
                .map(|name| ctx.ancestor_prop(|ty| ty.graph_bounds().is_some(), name)?)
                .collect();
            match bounds {
                Some(b) => {
                    let b: Vec<Port> = b.into_iter().map(|s| wiring.hidden(s)).collect();
                    let mut mid = |lo: Port, hi: Port| {
                        let sum = wiring.hidden(Source::computed(OpSpec::Add, vec![lo, hi]));
                        wiring.hidden(Source::computed_k(OpSpec::Mul, sum, 0.5))
                    };
                    [mid(b[0], b[1]), mid(b[2], b[3])]
                }
                None => {
                    let zero = wiring.hidden_wire(Wire::constant(0.0));
                    [zero, zero]
                }
            }
        }
    };

    // Vertex 0: the initial point, given or its own.
    let items: Vec<[Port; 2]> = wiring.items().collect();
    let mut points: Vec<[Wire; 2]> = Vec::with_capacity(cap);
    points.push(match &initial {
        // A math (`initialPoint="$x0"` of a math input): its entries, a
        // scalar's `y` 0, as the current core's `x2` of a point of one
        // coordinate.
        Some(GivenPoint::Ref(r)) if ctx.ref_kind(*r) == Some(ValueKind::Math) => {
            // An input's expression, which holds a tuple, where its value
            // may be a number.
            let has_expr = ctx
                .reference_type(*r)?
                .is_some_and(|t| t.prop_index("expr").is_some());
            let expr = match ctx.ref_of_elem(*r) {
                Some(e) if has_expr && ctx.ref_cells(*r).is_none() => {
                    Some(ctx.with_prop(e, "expr")?)
                }
                _ => None,
            };
            match expr {
                Some(r) => {
                    let m = wiring.hidden(Source::reference(r));
                    let [x, y] = [1.0, 2.0].map(|k| {
                        let k = wiring.hidden_wire(Wire::constant(k));
                        let e = wiring
                            .hidden(Source::computed(OpSpec::Sym(SymKind::Entry), vec![m, k]));
                        Source::value_of(e, e)
                    });
                    let y = wiring.hidden(y);
                    [
                        Wire::from(x),
                        Wire::from(Source::computed_k(OpSpec::BlankTo, y, 0.0)),
                    ]
                }
                // Another math: its value, `y` 0.
                None => {
                    let m = wiring.hidden(Source::reference(*r));
                    [Source::value_of(m, m).into(), Wire::constant(0.0)]
                }
            }
        }
        Some(p) => Wire::point(p, attr::initialPoint, 0),
        None => {
            std::array::from_fn(|j| Wire::given(GivenId::ParamAt(param::INITIAL, j as u32), 0.0))
        }
    });
    // Whether each vertex after the first is correct, 0 past a live count;
    // and each one's gate, for the flags shown.
    let mut correct: Vec<Port> = Vec::with_capacity(cap);
    let mut gates: Vec<Option<Port>> = Vec::with_capacity(cap);
    for (k, &[x, y]) in items.iter().enumerate().skip(1) {
        let [px, py] = items[k - 1];
        // Where vertex `k` belongs: under the one before on the graph, or
        // beside it on the diagonal; from a blank `x`, a blank (VALUES-2.3).
        let (ax, ay) = if k % 2 == 1 {
            let ay = match &f {
                Some(f) => {
                    let mut eval = vec![px];
                    eval.extend(f.iter().copied());
                    wiring.hidden(Source::computed(OpSpec::Sym(SymKind::EvalFunction), eval))
                }
                None => wiring.hidden_wire(Wire::absent()),
            };
            (px, ay)
        } else {
            (py, py)
        };
        // Whether vertex `k` is shown, and so graded.
        let shown = Source::op(OpSpec::Lt, vec![Arg::Const(k as f64), Arg::Own(live)]);
        // Past a live count a vertex is the missing value, its place kept
        // for when the count shows it again: 1 where shown, else missing.
        let gate = live_count.then(|| {
            let shown = wiring.hidden(shown.clone());
            wiring.hidden(Source::computed_k(OpSpec::ChoiceIndex, shown, 1.0))
        });
        gates.push(gate);
        if lock {
            // Always where it belongs; a drag is dropped, where the current
            // core's writes the original vertex, which then shows nowhere.
            points.push([ax, ay].map(|a| {
                let a = match gate {
                    Some(gate) => wiring.hidden(Source::computed(OpSpec::Mul, vec![a, gate])),
                    None => a,
                };
                Wire::computed(OpSpec::Shown, vec![a])
            }));
            correct.push(wiring.hidden(shown));
        } else {
            // Where the student placed it, from where a new vertex starts;
            // attracted when within the threshold of where it belongs.
            let original: [Port; 2] = std::array::from_fn(|j| {
                wiring.hidden_wire(Wire::seeded(
                    GivenId::ParamAt(param::ORIGINAL, (2 * (k - 1) + j) as u32),
                    Arg::Own(start[j]),
                ))
            });
            let attraction = vec![original[0], original[1], ax, ay, threshold];
            points.push(match (locked_pick, gate) {
                // Where it belongs while the lock holds, where a drag is
                // dropped, else as placed.
                (Some(pick), gate) => {
                    let placed = wiring.hidden_vector(VecOp::Attract, attraction);
                    let mut j = 0;
                    [ax, ay].map(|a| {
                        let held = wiring.hidden(Source::computed(OpSpec::Shown, vec![a]));
                        let args = vec![pick, placed[j], held];
                        j += 1;
                        match gate {
                            Some(gate) => {
                                let at =
                                    wiring.hidden(Source::vector(VecOp::Choose { n: 2 }, args));
                                gated(gate, at).into()
                            }
                            None => Source::vector(VecOp::Choose { n: 2 }, args).into(),
                        }
                    })
                }
                (None, Some(gate)) => {
                    let placed = wiring.hidden_vector(VecOp::Attract, attraction);
                    [placed[0], placed[1]].map(|v| Wire::from(gated(gate, v)))
                }
                (None, None) => {
                    let Ok(point) = <[Wire; 2]>::try_from(ElemWiring::vector_from(
                        x,
                        VecOp::Attract,
                        attraction,
                        &[],
                    )) else {
                        unreachable!("an attraction is a point")
                    };
                    point
                }
            });
            // Correct when attracted, so where it belongs, and shown.
            let mut ex = wiring.hidden(Source::computed(OpSpec::Eq, vec![x, ax]));
            let mut ey = wiring.hidden(Source::computed(OpSpec::Eq, vec![y, ay]));
            // A locked one is, though the function has no value there.
            if let Some(lock) = given_lock {
                ex = wiring.hidden(Source::computed(OpSpec::Max, vec![ex, lock]));
                ey = wiring.hidden(Source::computed(OpSpec::Max, vec![ey, lock]));
            }
            if live_count {
                // One not shown is not correct, wherever it is: its place
                // is behind a branch not picked, so moving a vertex before
                // it changes no credit (row 218).
                let right = wiring.hidden(Source::computed(OpSpec::Mul, vec![ex, ey]));
                let zero = wiring.hidden_wire(Wire::constant(0.0));
                let shown = wiring.hidden(shown);
                let pick = wiring.hidden(Source::computed_k(OpSpec::Add, shown, 1.0));
                correct.push(wiring.hidden(Source::vector(
                    VecOp::Choose { n: 2 },
                    vec![pick, zero, right],
                )));
                continue;
            }
            let shown = wiring.hidden(shown);
            correct.push(wiring.hidden(Source::vector(
                VecOp::Reduce {
                    op: Reduction::Product,
                    n: 3,
                },
                vec![ex, ey, shown],
            )));
        }
    }
    wiring.set_list(points);
    let v0 = items[0];

    // Whether vertex `k + 1` is correct, entry `k`; missing past the
    // graded.
    let mut flags: Vec<Wire> = correct
        .iter()
        .zip(&gates)
        .map(|(&c, gate)| match *gate {
            Some(gate) => Wire::computed(OpSpec::Mul, vec![c, gate]),
            None => Wire::own(c),
        })
        .collect();
    flags.push(Wire::absent());
    wiring.set_sequence("correctVertices", flags);
    let count = sum(&mut wiring, &correct);
    let graded = wiring.hidden(Source::computed_k(OpSpec::Sub, live, 1.0));
    let graded = wiring.hidden(Source::computed_k(OpSpec::Max, graded, 0.0));
    // `count / of`, 0 with none graded.
    let fraction = |wiring: &mut ElemWiring, of: Port| {
        let q = wiring.hidden(Source::computed(OpSpec::Div, vec![count, of]));
        Wire::from(Source::computed_k(OpSpec::NanTo, q, 0.0))
    };
    let fraction_correct = fraction(&mut wiring, graded);
    let required = wiring.hidden_wire(
        Wire::attr(
            attr::numIterationsRequired,
            attrs.numIterationsRequired.clone(),
        )
        .unwrap_or_else(|| Wire::constant(0.0)),
    );
    // `2 r - 1` vertices for `r > 0` iterations, else none.
    let twice = wiring.hidden(Source::computed_k(OpSpec::Mul, required, 2.0));
    let less = wiring.hidden(Source::computed_k(OpSpec::Sub, twice, 1.0));
    let adjusted = wiring.hidden(Source::computed(OpSpec::Max, vec![graded, less]));
    let fraction_adjusted = fraction(&mut wiring, adjusted);

    // The iterate values: `x_0` the initial point's `x`, `x_i` vertex
    // `2 i - 1`'s `y`, as many as `ceil((n + 1) / 2)`; past those, a
    // hidden vertex's or the missing value.
    let iterates: Vec<Wire> = (0..cap)
        .map(|i| {
            let at = if i == 0 {
                Some(v0[0])
            } else {
                items.get(2 * i - 1).map(|v| v[1])
            };
            match at {
                Some(v) => Wire::computed(OpSpec::Shown, vec![v]),
                None => Wire::absent(),
            }
        })
        .collect();
    wiring.set_sequence("iterateValues", iterates);
    let n1 = wiring.hidden(Source::computed_k(OpSpec::Add, live, 1.0));
    let halved = wiring.hidden(Source::computed_k(OpSpec::Mul, n1, 0.5));
    let counted = wiring.hidden(Source::computed(OpSpec::Ceil, vec![halved]));
    // None with no vertex (#5569).
    let some = wiring.hidden(Source::computed(OpSpec::Truthy, vec![live]));
    let n_iterates = Wire::computed(OpSpec::Mul, vec![counted, some]);

    // A row past the live length hides, and every row with the cobweb.
    let author_hide = match ctx.condition_attr_nodes("hide") {
        Some(nodes) => ctx.condition(&nodes, &mut wiring)?,
        None => wiring.hidden_wire(Wire::scalar(
            attrs.hide.clone(),
            GivenId::Attr(attr::hide, 0),
        )),
    };
    let not_hidden = wiring.hidden(Source::computed(OpSpec::Not, vec![author_hide]));
    let rows = wiring.hidden(Source::computed(OpSpec::Mul, vec![live, not_hidden]));
    wiring.set_hides(
        (1..=cap)
            .map(|k| Source::computed_k(OpSpec::Lt, rows, k as f64).into())
            .collect(),
    );
    let [variable, curve, xmin, xmax, samples] = function_curve;
    let [length, cx, cy] = measures(ctx, &mut wiring, &attrs, &items);
    let own_draggable = ctx.draggable(attrs.draggable)?;
    let [draggable, vertices_draggable] = super::drag::flags(
        ctx,
        own_draggable,
        attr::draggable,
        attrs.verticesDraggable,
        attr::verticesDraggable,
        Props::PORTS.draggable,
    );
    wiring.set_planned(Planned {
        numPoints: Wire::own(live),
        attractThreshold: Wire::own(threshold),
        lockToSolution: match given_lock {
            Some(l) => Wire::own(l),
            None => Wire::constant(f64::from(lock)),
        },
        numIterationsRequired: Wire::own(required),
        initialPointX1: Wire::own(v0[0]),
        initialPointX2: Wire::own(v0[1]),
        numGradedVertices: Wire::own(graded),
        numCorrectVertices: Wire::own(count),
        fractionCorrectVertices: fraction_correct,
        numGradedVerticesAdjusted: Wire::own(adjusted),
        fractionCorrectVerticesAdjusted: fraction_adjusted,
        numIterateValues: n_iterates,
        draggable,
        preserveSimilarity: Wire::constant(0.0),
        allowDilation: Wire::constant(1.0),
        verticesDraggable: vertices_draggable,
        length,
        cx,
        cy,
        hide: Wire::own(author_hide),
        variable,
        curve,
        xmin,
        xmax,
        samples,
    });
    Ok(wiring)
}

#[cfg(all(test, feature = "testing"))]
#[path = "cobweb_polyline.spec.rs"]
mod spec;
