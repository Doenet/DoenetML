//! `<curve>` and `<equilibriumCurve>` (ADR 0049): the graph of a function,
//! a parametric curve `(x(t), y(t))` for `t` from `parMin` to `parMax`, or
//! a Bézier spline through points.

use crate::compile::api::*;
use crate::components::define::*;
use crate::components::values::curve::{
    self as function, FunctionParts, evaluated_named, first_variable, function_curve,
    is_ode_solution, plan_domain, read_as_applied, whole_line,
};
use crate::components::values::math::{live_flag, written_flag};
use crate::components::{ComponentType, ConstrainTarget, Flipped, OrRef, PropDef};
use crate::dast::NodeId;
use crate::error::{Error, Result};
use crate::order::InOrder as _;
use crate::program::{BEZIER_POINT_CELLS, SymKind, VecOp, bezier_controls};

component! {
    /// `<curve>(5t^3, 3t^5)</curve>`, `<curve><function>x^2</function></curve>`
    /// or `<curve through="(1,2) (3,4) (-5,6)"/>`. `curveType` is
    /// `function` for a function's graph, `parameterization` for a
    /// parametric curve and `bezier` for a Bézier spline, the current
    /// core's words. Its curve is `SAMPLES` points: a function's values
    /// from `samples` on over `xmin` to `xmax`, the graph's range cut to the
    /// function's domain, or to a written `parMin` and `parMax` in place of
    /// its ends; otherwise their x-coordinates from `samplesX` on and their y-coordinates from `samples` on, at parameters spaced
    /// evenly from `parMin` to `parMax` (`parametric` is 1).
    tags: ["curve"],
    flags: [copyable, located],
    renders: InGraph,
    // Through points a value counts (#5262).
    over_iterations: CurveThroughLive,
    props {
        curveType: by_planner { rendered, text },
        parMin: by_planner { rendered },
        parMax: by_planner { rendered },
        xmin: by_planner { rendered },
        xmax: by_planner { rendered },
        // Always 1: it has a curve.
        curve: by_planner { rendered },
        parametric: by_planner { rendered },
        samples: by_planner { rendered, sampled: curve },
        samplesX: by_planner { rendered, sampled: parametric },
        // A function's graph's function (ADR 0087), as a function's own
        // (ADR 0049): its expression, its variable and its domain; a
        // parametric curve's first coordinate's (ADR 0092); no value for a
        // spline. The PreFigure drawing reads the domain, also where a
        // written `parMin` and `parMax` are drawn in its place.
        functionExpr: by_planner { rendered },
        variable: by_planner,
        domainMin: by_planner { rendered },
        domainMax: by_planner { rendered },
        domainMinClosed: by_planner { rendered },
        domainMaxClosed: by_planner { rendered },
        // 1 when its function's graph is drawn flipped, `x = f(y)` (ADR
        // 0092).
        flipFunction: by_planner { rendered },
        // The variable it gives its children's functions: `x`, unless
        // `variable` names another (ADR 0092).
        variableForChild: by_planner,
        // A spline's form (`centripetal`, `uniform`) and tension, as
        // written, a text and a number, whatever the curve (ADR 0100).
        splineForm: by_planner,
        splineTension: by_planner,
        // A parametric curve's second coordinate's function, as the props
        // above hold its first's (ADR 0092); no value for a function's
        // graph or a spline.
        functionExpr2: by_planner { rendered },
        variable2: by_planner,
        domainMin2: by_planner { rendered },
        domainMax2: by_planner { rendered },
        domainMinClosed2: by_planner { rendered },
        domainMaxClosed2: by_planner { rendered },
        // What an evaluation of its function reads, as the function's own
        // (`evalExpr`): the pieces of one with no formula, an interpolated
        // or a piecewise function, else its expression.
        evalExpr: by_planner { rendered },
        // The spline of an interpolated function it is the graph of, as the
        // function's own (`splineKnots`), what the PreFigure drawing reads
        // (CORE-REQUESTS row 191); then a parametric curve's second's.
        splineKnots: by_planner { rendered, private },
        splineCoefficients: by_planner { rendered, private },
        splineKnots2: by_planner { rendered, private },
        splineCoefficients2: by_planner { rendered, private },
        // 1 when its `<bezierControls>` writes `alwaysVisible`: its
        // controls drawn whether or not it is selected, which the
        // renderer reads (CORE-REQUESTS row 22).
        bezierControlsAlwaysVisible: by_planner { rendered },
        // Where its label sits (ADR 0089).
        labelPosition: choice(crate::components::POINT_LABEL_POSITIONS) { rendered },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        // Attributes read back as the current core shows them (ADR 0124).
        labelIsName: echo("false"),
        applyStyleToLabel: echo("false"),
        maskLabel: echo("false"),
        numDiscretizationPoints: echo("1000"),
        // Whether it is periodic, as written: read back only, as the
        // current core reads it only to find a constrained point's
        // nearest point, and a point is not constrained to a spline here
        // (ADR 0087).
        periodic: by_planner { boolean },
        // Whether a spline is drawn past its first and last through
        // points, as the current core's. Its samples run past them
        // (`SymKind::SampleBezier`).
        extrapolateBackward: by_planner { rendered, boolean },
        extrapolateForward: by_planner { rendered, boolean },
        showCoordsWhenDragging: echo("true"),
        // Its points' coordinates: two, as its points' are here (#2989).
        numDimensions: computed(OpSpec::Copy, [(2.0)]),
        // Whether a reader may drag it (ADR 0070): true unless written
        // false, or false on a container around it. Last, set by name
        // after the table's start is planned by position.
        draggable: by_planner { rendered, boolean },
        // Its analysis (made only where read, ADR 0127): where a spline's
        // x- or y-coordinate is critical (its tangent vertical or
        // horizontal), and where its curvature changes sign, each a list
        // of points and its count, as the current core's; empty for a
        // function's graph or a parametric curve.
        xCriticalPoints: by_planner { derived, expr_when: xCriticalPoints },
        numXCriticalPoints: by_planner { derived },
        yCriticalPoints: by_planner { derived, expr_when: yCriticalPoints },
        numYCriticalPoints: by_planner { derived },
        curvatureChangePoints: by_planner { derived, expr_when: curvatureChangePoints },
        numCurvatureChangePoints: by_planner { derived },
        // Every control vector, and every control point: each through
        // point's two sides in turn (ADR 0091, amended).
        controlVectors: by_planner { derived, expr_when: controlVectors },
        controlPoints: by_planner { derived, expr_when: controlPoints },
        // The same, each through point's two sides a pair, for a second
        // index that a value gives (`$c.controlVectors[2][$n]`, #5265).
        controlVectorSides: by_planner { derived, private, expr_when: controlVectors },
        controlPointSides: by_planner { derived, private, expr_when: controlPoints },
        // How a spline is drawn past its first and last through points,
        // as the current core's: "" where it is not, else `line`,
        // `parabolaVertical` or `parabolaHorizontal`.
        extrapolateBackwardMode: by_planner { text, derived },
        extrapolateForwardMode: by_planner { text, derived },
        // How many points it goes through: the live length of one whose
        // points a value counts ([`THROUGH_LIVE`]).
        numThroughPoints: by_planner { derived, unnamed },
    }
    list {
        names: [throughPoints, through],
        item: throughPoint,
        coords: [throughX, throughY],
        alternate_name: throughPointX,
        attribute: through,
        // A through point's drag requests it; the renderer draws each.
        interactive: true,
        rendered: true,
        // Each point's control direction, and its control vectors and
        // points, each side a list of points (ADR 0091), which a renderer
        // draws and drags as it does the points. `$c.controlVectors[k][j]`
        // is side `j`'s vector at point `k`, as the current core's.
        // Whether each point's controls are hidden: the `hide` of the
        // `<controlVectors>` that gives them.
        sequences: [vectorControlDirections, hiddenControls, controlDirectionWords],
        // The current core names only the groups.
        unnamed: [
            controlDirectionWords,
            previousControls,
            nextControls,
            previousControlPoints,
            nextControlPoints,
        ],
        point_sequences: [
            previousControls,
            nextControls,
            previousControlPoints,
            nextControlPoints,
        ],
        groups: [
            controlVectors: [previousControls, nextControls],
            controlPoints: [previousControlPoints, nextControlPoints],
        ],
    }
    // `$c.vectorControlDirections` reads each direction as its word, where
    // a renderer reads and writes its code.
    alternate_names { vectorControlDirections: controlDirectionWords }
    // Its style overrides (ADR 0084), over its style's.
    presentation { lineStyle, lineWidth, fillOpacity, fillPatternOpacity, fillStyle, applyStyleToLabel, maskLabel, showCoordsWhenDragging }
    // A point constrained to a function's graph rides it, as it rides the
    // function's (ADR 0049); constrained to a parametric curve or a
    // spline, it is refused (ADR 0087).
    constrain_target { by_element: constrain_target }
    attributes {
        // One whose count a value gives whole, one reference.
        through: LivePoints,
        parMin: Scalar,
        parMax: Scalar,
        variable: Math,
        splineTension: Scalar,
        splineForm: ChoiceOrRef(&FORMS),
        flipFunction: Flag(false),
        extrapolateBackward: OptFlag,
        extrapolateForward: OptFlag,
        periodic: Flag(false),
        // As its function's, unless written.
        nearestPointAsCurve: LiteralFlag,
        // Read back as written (its echo); sampled as the curve's own
        // `samples` say.
        numDiscretizationPoints: Text,
        draggable: Flag(true),
    }
    // A click or a focus changes nothing of it; a button may wait on one
    // (`triggerWhenObjectsClicked`, ADR 0042).
    actions { curveClicked: super::point::nothing [Click], curveFocused: super::point::nothing [Focus] }
    params {
        // Through point `k`'s own controls, `7 k + j`: its direction
        // (`j` 0), then its symmetric, previous and next vectors' two
        // coordinates each.
        CONTROL,
        // Through point `k`'s controls as written, `6 k + j`: its direction
        // (`j` 0), its first and second vectors' coordinates, its `hide`.
        WRITTEN,
    }
    children: Math { functions: [Function], controls: [BezierControls] },
    planner: Plan(plan),
}

/// A `<curve>` whose `through` ends with points whose count a value gives
/// (`$r` of a repeat of `$n`, a list, a collect; #5262): a curve whose list
/// is a capped one (ADR 0041, decision 2), its live length
/// `numThroughPoints`. Outlining makes an element one once names resolve.
pub(crate) const THROUGH_LIVE: crate::components::ComponentDef = {
    let mut def = DEFINITION.internal().list(crate::components::ListProp {
        live: Some("numThroughPoints"),
        sequence_lives: &[
            ("vectorControlDirections", "numThroughPoints"),
            ("hiddenControls", "numThroughPoints"),
            ("controlDirectionWords", "numThroughPoints"),
        ],
        ..match DEFINITION.list {
            Some(list) => list,
            None => panic!("a curve lists its points"),
        }
    });
    def.over_iterations = None;
    def.props = &LIVE_PROPS;
    def
};

/// [`THROUGH_LIVE`]'s table: a curve's, its count planned whatever the
/// document reads, as its list's text stops at it.
const LIVE_PROPS: [&PropDef; DEFINITION.props.len()] = {
    const COUNT: PropDef = {
        let mut count = *DEFINITION.props[Props::AT.numThroughPoints];
        count.derived = false;
        count
    };
    let mut props = [&COUNT; DEFINITION.props.len()];
    let mut i = 0;
    while i < props.len() {
        if i != Props::AT.numThroughPoints {
            props[i] = DEFINITION.props[i];
        }
        i += 1;
    }
    props
};

/// `<bezierControls>`: a `<curve>`'s control vectors, one per through point
/// in order: written as vectors `(3,1) (-1,5)`, each the point's control
/// vector toward the previous point (the one toward the next is its
/// opposite), or as `<controlVectors>`.
pub(crate) mod bezier_controls_tag {
    use super::*;

    component! {
        /// `<bezierControls>(3,1) (-1,5)</bezierControls>`.
        tags: ["bezierControls"],
        flags: [owned, owner_reads_hide],
        // Its controls drawn even when the curve is not selected: its
        // curve's `bezierControlsAlwaysVisible` (CORE-REQUESTS row 22).
        // Read back where it is named (`named_in_owner`).
        props {
            alwaysVisible: by_planner { boolean },
        }
        attributes { alwaysVisible: LiteralFlag }
        // A `<point>` it doesn't take, a warning (`given_controls`).
        children: Math { entries: [ControlVectors], vectors: [Vector, Math, Point] },
        owner: Curve,
        planner: Plan(plan),
    }

    /// Its props, where it is named in its curve.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let always = Attrs::of(ctx.record()).alwaysVisible.flatten() == Some(true);
        let mut wiring = ElemWiring::of(ComponentType::BezierControls);
        wiring.set_planned(Planned {
            alwaysVisible: Wire::constant(f64::from(always)),
        });
        Ok(wiring)
    }
}

/// `<controlVectors direction="both">(-1,5) (4,2)</controlVectors>`: a
/// through point's control vectors: with `direction` `symmetric` (the
/// default with one vector) the one toward the previous point and its
/// opposite, `both` (the default with two) each, `previous` or `next` one
/// side, the other from the spline, `none` both from the spline;
/// `pointNumber` names the point, else the next after the last named.
pub(crate) mod control_vectors_tag {
    use super::*;

    component! {
        /// `<controlVectors>`.
        tags: ["controlVectors"],
        flags: [owned, owner_reads_hide],
        // Where it is named, its attributes read back, as the current
        // core's (`named_in_owner`, CORE-REQUESTS row 233).
        props {
            direction: by_planner { text },
            pointNumber: by_planner,
            // How many vectors it is given.
            numItems: by_planner,
            numDimensions: computed(OpSpec::Copy, [(2.0)]),
        }
        // The current core's names for its count (`numVectors`, its
        // `numComponents`, and a value list's `numValues`).
        alternate_names { numVectors: numItems, numComponents: numItems, numValues: numItems }
        attributes {
            direction: ChoiceOrRef(&DIRECTIONS),
            pointNumber: Scalar,
            hide: Flag(false),
        }
        children: Math { vectors: [Vector] },
        owner: BezierControls,
        planner: Plan(plan),
    }

    /// Its props, where it is named in its curve.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let a = Attrs::of(ctx.record());
        let mut wiring = ElemWiring::of(ComponentType::ControlVectors);
        // Those of its text, as its curve reads them, then its `<vector>`s.
        let written = match a.children.as_deref() {
            Some(nodes) => vectors_in(ctx, nodes)?.len(),
            None => 0,
        };
        // `symmetric` unless it says, as its curve reads it.
        let direction = match a.direction {
            Some(OrRef::Ref(p)) => {
                let text = crate::components::values::text::text_of(ctx, &mut wiring, p);
                let text = wiring.hidden(text);
                let code = wiring.hidden(Source::computed(
                    OpSpec::Sym(SymKind::DirectionCode),
                    vec![text],
                ));
                Wire::computed(OpSpec::Sym(SymKind::DirectionWord), vec![code])
            }
            given => {
                // Its curve's at the point it is for, which a change to it
                // writes and a reload keeps (#5266).
                let point = match &a.pointNumber {
                    Some(k) => literal_of(k).filter(|k| k.is_finite() && *k >= 1.0),
                    None => point_it_is_for(ctx),
                };
                let curve = |ty: ComponentType| {
                    matches!(
                        ty,
                        ComponentType::Curve
                            | ComponentType::CurveThroughLive
                            | ComponentType::EquilibriumCurve
                    )
                };
                let word = match given {
                    Some(OrRef::Literal(word)) => word,
                    _ => "symmetric",
                };
                match point
                    .and_then(|k| ctx.ancestor_entry(curve, "vectorControlDirections", k as i64))
                {
                    // Its code, read as its word; its own for a point the
                    // curve doesn't have.
                    Some(code) => {
                        let code = wiring.hidden(code);
                        let own = bezier_controls::code(word).unwrap_or(bezier_controls::SYMMETRIC);
                        let code = wiring.hidden(Source::computed_k(OpSpec::BlankTo, code, own));
                        Wire::computed(OpSpec::Sym(SymKind::DirectionWord), vec![code])
                    }
                    None => Wire::from(Source::Leaf(Leaf::GivenText(Some(ctx.intern(word))))),
                }
            }
        };
        wiring.set_planned(Planned {
            direction,
            // As written; none where that is no number (#5336).
            pointNumber: match a.pointNumber {
                Some(k) => match literal_of(&k) {
                    Some(k) if !k.is_nan() => Wire::constant(k),
                    Some(_) => Wire::absent(),
                    None => Wire::from(k),
                },
                None => Wire::absent(),
            },
            numItems: Wire::constant((written + a.vectors.len()) as f64),
        });
        Ok(wiring)
    }
}

/// The point, from 1, that the `<controlVectors>` planned is for, by the
/// ones before it, as [`given_controls`] places them: what `pointNumber`
/// names, else the next after the last. None beside vectors written
/// alone.
fn point_it_is_for(ctx: &PlanCtx<'_, '_>) -> Option<f64> {
    let named = |n: NodeId| {
        let (text, _) = ctx.attr_fixed_text_of(n, "pointNumber")?;
        crate::compile::constant_math(text.trim())
            .filter(|k| k.is_finite() && *k >= 1.0 && k.fract() == 0.0)
    };
    (ctx.written_up_to_it()?.into_iter())
        .try_fold(0.0, |last, n| Some(named(n).unwrap_or(last + 1.0)))
}

/// The point a `<controlVectors>` at `node` names with `pointNumber`,
/// from 0; none where it names none. One that isn't a positive whole
/// number is an error at it, and names none, so the vector is for the
/// point it would be with none written (DIAGNOSTICS-2.8, #3072). One a
/// reader decides is followed (#5336).
fn point_number(ctx: &mut PlanCtx<'_, '_>, node: NodeId, read: Option<Source>) -> Result<Place> {
    const NAME: &str = "pointNumber";
    let Some((text, literal)) = ctx.attr_fixed_text_of(node, NAME) else {
        return Ok(read.map_or(Place::Next, Place::Follows));
    };
    let text = text.trim();
    match crate::compile::constant_math(text) {
        Some(k) if k.is_finite() && k >= 1.0 && k.fract() == 0.0 => Ok(Place::At(k as usize - 1)),
        _ => {
            let message = format!(
                "`pointNumber` can't be `{text}`, so it is ignored. It takes a positive whole number."
            );
            let args = [
                ("attribute", NAME.to_string()),
                ("value", text.to_string()),
                ("wanted", "positiveInteger".to_string()),
            ];
            let code = "cells-bad-attribute-value";
            if literal {
                ctx.error_at_attribute_of(node, Some(NAME), code, &message, &args);
            } else {
                ctx.warn_at_attribute_of(node, Some(NAME), code, &message, &args);
            }
            Ok(Place::Next)
        }
    }
}

/// A curve's named sequences of points, one point per through point (ADR
/// 0091): its control vectors (toward the previous point, then the next)
/// and its control points, the point plus each.
const CONTROL_SEQUENCES: [&str; 4] = [
    "previousControls",
    "nextControls",
    "previousControlPoints",
    "nextControlPoints",
];

/// The directions a `<controlVectors>` takes.
const DIRECTIONS: [&str; 5] = bezier_controls::WORDS;

/// A spline's tension: 0.8 unless given, held from 0 to 1 as the current
/// core's attribute is.
fn spline_tension(wiring: &mut ElemWiring, given: Option<Source>) -> Port {
    let given = match given {
        None => return wiring.hidden(Source::constant(0.8)),
        Some(given @ Source::Leaf(Leaf::Given(..) | Leaf::Const(_))) => wiring.hidden(given),
        // One that is no number now is read as not written.
        Some(given) => {
            let given = wiring.hidden(given);
            wiring.hidden(Source::computed_k(OpSpec::FiniteTo, given, 0.8))
        }
    };
    let [lo, hi] = [0.0, 1.0].map(|v| wiring.hidden(Source::constant(v)));
    wiring.hidden(Source::vector(VecOp::Clamp, vec![given, lo, hi]))
}

/// The form of a spline that `p` names (`splineForm="$t"`, #3010), as any
/// setting of words reads a reference (ATTRIBUTES-1.4): its text, and its
/// place among [`FORMS`] from 1.
fn followed_form(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, p: RefId) -> [Port; 2] {
    use crate::components::values::math::word_of;
    let form = word_of(ctx, wiring, "splineForm", p, &FORMS);
    let form = wiring.hidden(form);
    let id = ctx.intern(FORMS[1]);
    let last = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(id))));
    let equals = OpSpec::Sym(SymKind::TextEquals {
        case_insensitive: false,
        matching: crate::program::TextMatch::Whole,
        blanks: true,
    });
    let uniform = wiring.hidden(Source::computed(equals, vec![form, last]));
    [
        form,
        wiring.hidden(Source::computed_k(OpSpec::Add, uniform, 1.0)),
    ]
}

/// The forms of a spline (`splineForm`), the default first.
pub(super) const FORMS: [&str; 2] = ["centripetal", "uniform"];

/// An info at load at a `splineForm` or a `splineTension` read from what a
/// reader enters, which can be none it takes (DIAGNOSTICS-2.9, #3010).
fn told_spline(ctx: &mut PlanCtx<'_, '_>) {
    use crate::diagnostics::Meanwhile;
    ctx.info_if_reader_decides(
        "splineForm",
        Meanwhile::Default("centripetal"),
        "`splineForm` is read from what a reader enters. While that is no form of a spline, it is `centripetal`.",
    );
    ctx.info_if_reader_decides(
        "splineTension",
        Meanwhile::Default("0.8"),
        "`splineTension` is read from what a reader enters. While that is no number, it is 0.8.",
    );
}

/// How a parametric or function curve's pieces were given: their
/// expressions and parts, and what an evaluation of a function with no
/// formula reads, its pieces, with its spline (`evalExpr`,
/// [`EvaluatedAs`](function::EvaluatedAs)); none for its expression.
type Coordinate = (Source, FunctionParts, Option<Evaluated>);

/// What an evaluation of a named function reads, and its spline.
type Evaluated = (Wire, [Wire; 2]);

/// The function `$f` that the math tokens `toks` are, as a coordinate: none
/// for what is no reference to a function.
fn named_coordinate(ctx: &mut PlanCtx<'_, '_>, toks: &[Token]) -> Result<Option<Coordinate>> {
    // A function returning a pair, named or applied, is no one coordinate:
    // read as one it would draw no curve and hold no point (#5258). One
    // named alone, written with no reference, is read as its pair
    // (`pair_coordinates`) before this.
    for t in toks {
        if let Token::Cell(p) = t
            && returns_pair(ctx, *p)?
        {
            return Err(Error::Unsupported(
                "a <curve> of a <function> returning a pair written with a reference, or among other coordinates: write the pair in the curve, `(t^2, t)`, or each coordinate's <function> in it".into(),
            ));
        }
    }
    let [Token::Cell(p)] = toks else {
        return Ok(None);
    };
    Ok(evaluated_named(ctx, *p)?.map(|(expr, parts, e)| {
        let spline = e.spline.map_or_else(no_spline, |s| s.map(Wire::from));
        (expr, parts, Some((Wire::from(e.eval), spline)))
    }))
}

/// A pair-valued function's entries, and its variable when it names one.
type PairCoordinates = (Vec<Vec<Token>>, Option<Wire>);

/// The coordinates of the `<function>` math `toks` names alone, when its
/// formula is a pair written with no reference (`<curve>$f</curve>` of
/// `(t^2, t)`): each entry, in the function's first variable, else `x`
/// (curve.md, #5258). None otherwise.
fn pair_coordinates(ctx: &mut PlanCtx<'_, '_>, toks: &[Token]) -> Result<Option<PairCoordinates>> {
    let [Token::Cell(p)] = toks else {
        return Ok(None);
    };
    if ctx.ref_prop_name(*p).is_some() || ctx.reference_type(*p)? != Some(ComponentType::Function) {
        return Ok(None);
    }
    let Some((_, record)) = ctx.target_record(*p)? else {
        return Ok(None);
    };
    let Some(entries) = crate::components::values::curve::tuple_coordinates(ctx, *p, &record)?
    else {
        return Ok(None);
    };
    if entries.len() < 2
        || entries
            .iter()
            .flatten()
            .any(|t| matches!(t, Token::Cell(_)))
    {
        return Ok(None);
    }
    let f = function::Attrs::of(&record);
    // Its name, a symbol here: the wire is the function's own.
    let variable = first_variable(ctx, &f)?
        .and_then(|v| v.name)
        .map(|name| Wire::from(ctx.symbol(&name)));
    Ok(Some((entries, variable)))
}

/// Whether reference `p` names a `<function>` whose formula is a pair.
fn returns_pair(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Result<bool> {
    // An evaluation of one (`$$g(t)`): the function it applies.
    if ctx.reference_type(p)? == Some(ComponentType::Evaluate)
        && let Some((_, record)) = ctx.target_record(p)?
        && let Some(f) = crate::components::values::evaluate::Attrs::of(&record).function
    {
        return returns_pair(ctx, f);
    }
    if ctx.reference_type(p)? != Some(ComponentType::Function) {
        return Ok(false);
    }
    Ok(match ctx.target_record(p)? {
        Some((_, record)) => crate::components::values::curve::tuple_coordinates(ctx, p, &record)?
            .is_some_and(|e| e.len() >= 2),
        None => false,
    })
}

/// The variable a curve gives its children (`variableForChild`): `x`,
/// unless `variable` names a symbol or a math.
fn curve_variable(ctx: &mut PlanCtx<'_, '_>, attrs: &Attrs) -> Result<Source> {
    Ok(match attrs.variable.as_deref() {
        None => ctx.symbol("x"),
        Some(nodes) => {
            let (toks, _) = ctx.math_tokens(nodes)?;
            match &toks[..] {
                [Token::Ident(v)] => ctx.symbol(v),
                [Token::Cell(p)] => Source::reference(ctx.with_prop(*p, "expr")?),
                _ => {
                    return Err(Error::Unsupported(
                        "a curve's `variable` that is no symbol".into(),
                    ));
                }
            }
        }
    })
}

/// The coordinates the children give: a function's, or each entry of a
/// tuple written as math in `variable`.
fn coordinates(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    attrs: &Attrs,
    variable: &Source,
) -> Result<Vec<Coordinate>> {
    let variable = variable.clone();
    let in_variable = |variable: &Source| FunctionParts {
        variable: variable.clone().into(),
        domain: whole_line(),
        plain: false,
    };
    // Each written function a coordinate, in the order written: a
    // `<function>` member's, and a `<piecewiseFunction>`'s, which comes as
    // math, as the current core's (`<curve><piecewiseFunction>..
    // <piecewiseFunction>..</curve>` is parametric, CORE-REQUESTS row 197).
    let mut written: Vec<(NodeId, Vec<Coordinate>)> = Vec::new();
    if let Some(nodes) = attrs.children.as_deref() {
        let pieces = function_children(ctx, nodes, |ctx, n| Ok(ctx.math_tokens(&[n])?.0))?;
        if pieces.len() + attrs.functions.len() < 2 || pieces.is_empty() {
            return children_coordinates(ctx, wiring, nodes, &variable, in_variable);
        }
        for n in pieces {
            let (toks, _) = ctx.math_tokens(&[n])?;
            // A function with a name or an `extend`, as a reference to it
            // is read (#5263, #5539), and a reference to one (#5417).
            if ctx.lone_element(&[n]).as_deref() != Some("piecewiseFunction")
                && let Some(f) = named_coordinate(ctx, &toks)?
            {
                written.push((n, vec![f]));
                continue;
            }
            written.push((
                n,
                vec![(ctx.sym_tokens(&toks)?, in_variable(&variable), None)],
            ));
        }
    }
    for member in &attrs.functions {
        let f = function::Attrs::of(&member.record);
        let nodes = f.children.clone().unwrap_or_default();
        let (toks, _) = ctx.math_tokens(&nodes)?;
        if let Some(f) = named_coordinate(ctx, &toks)? {
            written.push((member.node, vec![f]));
            continue;
        }
        let var: Wire = match first_variable(ctx, &f)? {
            Some(v) => v.wire,
            None => variable.clone().into(),
        };
        let (domain, _) = plan_domain(ctx, wiring, f.domain.as_deref())?;
        if function::is_interpolated(&f) {
            // No formula, as the function's own table (ADR 0061).
            let given = [
                f.xscale.clone().map_or(Wire::constant(1.0), Wire::from),
                f.yscale.clone().map_or(Wire::constant(1.0), Wire::from),
                var.clone(),
            ]
            .map(|w| wiring.hidden_wire(w));
            function::diagnose_one_x(ctx, Some(member.node), &f)?;
            let content = ctx.content_nodes_of(Some(member.node));
            function::warn_formula_ignored(ctx, Some(member.node), &f, &content);
            let spline = function::plan_spline(ctx, wiring, &f, given)?;
            written.push((
                member.node,
                vec![(
                    Source::constant(crate::program::MISSING),
                    FunctionParts {
                        variable: var,
                        domain,
                        plain: false,
                    },
                    Some((
                        Wire::own(spline.pieces),
                        [Wire::own(spline.knots), Wire::own(spline.coefficients)],
                    )),
                )],
            ));
            continue;
        }
        // A function returning a tuple gives both coordinates.
        let entries = tuple_entries(&toks).unwrap_or_else(|| vec![toks.clone()]);
        let mut out = Vec::new();
        for entry in entries {
            let (expr, eval) = formula(ctx, wiring, entry)?;
            out.push((
                expr,
                FunctionParts {
                    variable: var.clone(),
                    domain: domain.clone(),
                    plain: false,
                },
                eval,
            ));
        }
        written.push((member.node, out));
    }
    written.order_by_key(|&(n, _)| n);
    Ok(written.into_iter().flat_map(|(_, c)| c).collect())
}

/// The `<piecewiseFunction>` elements a curve's math children are, and the
/// functions of their own (a name, an `extend`) and references to
/// functions among them (`$f $g` is two functions, not their product,
/// #5417), blank text aside: none when anything else is among them.
/// `tokens` reads a node as math.
fn function_children(
    ctx: &mut PlanCtx<'_, '_>,
    nodes: &[NodeId],
    tokens: impl Fn(&mut PlanCtx<'_, '_>, NodeId) -> Result<Vec<Token>>,
) -> Result<Vec<NodeId>> {
    let mut out = Vec::new();
    for &n in nodes {
        match ctx.literal_text(&[n]) {
            Some(t) if t.trim().is_empty() => {}
            Some(_) => return Ok(Vec::new()),
            None if matches!(
                ctx.lone_element(&[n]).as_deref(),
                Some("piecewiseFunction" | "function" | "clampFunction" | "wrapFunctionPeriodic")
            ) =>
            {
                out.push(n);
            }
            None => match tokens(ctx, n)?[..] {
                [Token::Cell(p)] if names_function(ctx, p)? => out.push(n),
                _ => return Ok(Vec::new()),
            },
        }
    }
    Ok(out)
}

/// Whether reference `p` names a function itself, or an ODE system's
/// solution, which is one, not another prop or an evaluation.
fn names_function(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Result<bool> {
    if is_ode_solution(ctx, &[Token::Cell(p)]) {
        return Ok(true);
    }
    Ok(ctx.ref_prop_name(p).is_none()
        && matches!(
            ctx.reference_type(p)?,
            Some(
                ComponentType::Function
                    | ComponentType::PiecewiseFunction
                    | ComponentType::ClampFunction
                    | ComponentType::WrapFunctionPeriodic
            )
        ))
}

/// The coordinates a curve's math children give: the function `$f`
/// names, or each entry of a tuple written as math in `variable`.
fn children_coordinates(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    nodes: &[NodeId],
    variable: &Source,
    in_variable: impl Fn(&Source) -> FunctionParts,
) -> Result<Vec<Coordinate>> {
    let mut out = Vec::new();
    {
        // The function each entry names, `$f` alone or in `($f, $g)`, else
        // its formula.
        let (toks, _) = ctx.math_tokens(nodes)?;
        if let Some((entries, var)) = pair_coordinates(ctx, &toks)? {
            for entry in entries {
                let mut parts = in_variable(variable);
                if let Some(var) = &var {
                    parts.variable = var.clone();
                }
                out.push((ctx.sym_tokens(&entry)?, parts, None));
            }
            return Ok(out);
        }
        let entries = tuple_entries(unwrapped(&toks)).unwrap_or_else(|| vec![toks.clone()]);
        for entry in entries {
            out.push(match named_coordinate(ctx, &entry)? {
                Some(f) => f,
                None => {
                    let (expr, eval) = formula(ctx, wiring, entry)?;
                    (expr, in_variable(variable), eval)
                }
            });
        }
    }
    Ok(out)
}

/// Math `toks` without parentheses that wrap all of it: an evaluation
/// inlined is wrapped in its own (`$$g(t)` of a pair is `((t^2, t))`),
/// and is a pair all the same (#5258).
fn unwrapped(toks: &[Token]) -> &[Token] {
    let mut inner = toks;
    while let [Token::LParen, rest @ .., Token::RParen] = inner
        && tuple_entries(inner).is_none_or(|e| e.len() == 1)
        && wraps_all(rest)
    {
        inner = rest;
    }
    inner
}

/// Whether `toks` is balanced: the parentheses around it close only at
/// its end.
fn wraps_all(toks: &[Token]) -> bool {
    let mut depth = 0i32;
    for t in toks {
        if t.opens() {
            depth += 1;
        } else if t.closes() {
            depth -= 1;
            if depth < 0 {
                return false;
            }
        }
    }
    depth == 0
}

/// A coordinate's formula `toks`, and what an evaluation of it reads where
/// it applies a function (`$$h(x)+1`), as a `<function>` holds one.
fn formula(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    mut toks: Vec<Token>,
) -> Result<(Source, Option<Evaluated>)> {
    if !read_as_applied(ctx, &mut toks)? {
        return Ok((ctx.sym_tokens(&toks)?, None));
    }
    let applied = ctx.sym_tokens(&toks)?;
    let port = wiring.hidden(applied.clone());
    let shown = Source::computed(OpSpec::Sym(SymKind::Unapplied), vec![port]);
    Ok((shown, Some((applied.into(), no_spline()))))
}

/// Where what control vectors whose point a value gives is saved starts:
/// past what every point's is.
const FOLLOWING: u32 = 1 << 20;

/// The number written as `source`, where it is one.
fn literal_of(source: &Source) -> Option<f64> {
    match source {
        Source::Leaf(Leaf::Given(v, _) | Leaf::Const(v)) => Some(*v),
        _ => None,
    }
}

/// The point, from 0, control vectors are for.
enum Place {
    /// The one after the last, as they name none.
    Next,
    At(usize),
    /// The one a value numbers, from 1, as the document runs (#5336).
    Follows(Source),
}

/// Control vectors as written: the point they are for, their
/// direction (when given), the vectors, and their `hide` (none for vectors
/// not in a `<controlVectors>`).
type Written = (
    Place,
    Option<OrRef<&'static str>>,
    Vec<[Source; 2]>,
    Option<Source>,
);

/// What `<bezierControls>` gives a through point (ADR 0091): its
/// direction and the vectors `VecOp::BezierControl` reads by it, each a
/// pair of ports: the symmetric one `S`, the previous side's `A`, the next
/// side's `N` (`next`) and `B` (`both`). The first vector of its
/// `<controlVectors>` is `S`, `A` and `N`, one pair of ports, so a drag
/// of any writes it; its second is `B`. A vector not written is state of
/// its own, 1 by each coordinate, as the current core's essential
/// controls: `S` one, `A` another, `N` and `B` a third.
struct PointControls {
    dir: Port,
    sym: [Port; 2],
    prev: [Port; 2],
    next: [Port; 2],
    second: [Port; 2],
    /// Whether they are hidden: none where nothing hides them.
    hide: Option<Port>,
    /// Whether a coordinate written for one reads the curve itself, as
    /// another control's (`($c.controlVectors[3][1][2],4)`): each
    /// coordinate is then found alone (#5278).
    alone: bool,
}

/// The controls `<bezierControls>` gives each of `n` through points (ADR
/// 0091), each its own state: a point with no `<controlVectors>` has
/// direction `none` and its vectors 1 by each coordinate, a student's to
/// change; one with them its direction (`symmetric` unless it says) and
/// its vectors as written. With no `<bezierControls>`, every direction is
/// `none`, which nothing changes.
fn given_controls(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    attrs: &Attrs,
    n: usize,
) -> Result<Vec<PointControls>> {
    let have = attrs.controls.first();
    // Each control a student can change is saved by the point it is for
    // and its place there (SAVING-2.1).
    let state = |wiring: &mut ElemWiring, id: u32, v: f64| match have {
        Some(_) => wiring.hidden_wire(Wire::given(GivenId::ParamAt(param::CONTROL, id), v)),
        None => wiring.hidden(Source::constant(v)),
    };
    // A vector of its own: 1 by each coordinate, state with controls.
    let own = |wiring: &mut ElemWiring, at: u32| -> [Port; 2] {
        std::array::from_fn(|j| state(wiring, at + j as u32, 1.0))
    };
    let mut out = Vec::with_capacity(n);
    for k in 0..n {
        let at = 7 * k as u32;
        let dir = state(wiring, at, bezier_controls::NONE);
        let (sym, prev, next) = (
            own(wiring, at + 1),
            own(wiring, at + 3),
            own(wiring, at + 5),
        );
        out.push(PointControls {
            dir,
            sym,
            prev,
            next,
            second: next,
            hide: None,
            alone: false,
        });
    }
    let Some(controls) = have else {
        return Ok(out);
    };
    let controls_attrs = bezier_controls_tag::Attrs::of(&controls.record);
    // Written as vectors, in text, as a `<vector>` or as a `<math>`, in
    // the order written: each symmetric.
    let mut written: Vec<Written> = Vec::new();
    if controls_attrs.vectors.is_empty() && controls_attrs.entries.is_empty() {
        if let Some(nodes) = controls_attrs.children.as_deref() {
            for v in vectors_in(ctx, nodes)? {
                written.push((Place::Next, None, vec![v], None));
            }
        }
    } else {
        let member = |n: NodeId| controls_attrs.vectors.iter().find(|m| m.node == n);
        let entry = |n: NodeId| controls_attrs.entries.iter().find(|m| m.node == n);
        let mut run: Vec<NodeId> = Vec::new();
        // Siblings are numbered in the order written.
        let mut kids: Vec<NodeId> = controls_attrs
            .children
            .as_deref()
            .unwrap_or_default()
            .to_vec();
        kids.extend(controls_attrs.vectors.iter().map(|m| m.node));
        kids.extend(controls_attrs.entries.iter().map(|m| m.node));
        kids.order();
        for n in kids.into_iter().map(Some).chain([None]) {
            let m = n.and_then(member);
            let cv = n.and_then(entry);
            if let (Some(n), None, None) = (n, m, cv) {
                run.push(n);
                continue;
            }
            if !run.is_empty() {
                for v in vectors_in(ctx, &run)? {
                    written.push((Place::Next, None, vec![v], None));
                }
                run.clear();
            }
            if let Some(cv) = cv {
                written.push(control_vectors(ctx, cv)?);
                continue;
            }
            let Some(m) = m else { continue };
            // A point does nothing, a warning at it (DIAGNOSTICS-2.1,
            // #4967, #5232).
            if m.component_type == ComponentType::Point {
                let children = "`<point>`".to_string();
                ctx.warn_at_attribute_of(
                    n.expect("a member is a node"),
                    None,
                    "doenet-w0107",
                    &format!(
                        "Invalid children for `<bezierControls>`: Found invalid children: {children}"
                    ),
                    &[
                        ("componentType", "bezierControls".into()),
                        ("children", children.clone()),
                        ("rowOfTabular", "false".into()),
                    ],
                );
                continue;
            }
            let v = if m.component_type == ComponentType::Vector {
                vector_element(ctx, &m.record)?
            } else {
                let math = crate::components::values::math::Attrs::of(&m.record);
                ctx.tuple(math.children.as_deref().unwrap_or_default())?
            };
            written.push((Place::Next, None, vec![v], None));
        }
    }
    // The point the next is for: from 0, or, after one a value places, the
    // cell of its number, from 1.
    let mut next = 0;
    let mut next_follows: Option<Port> = None;
    for (at, (place, direction, vs, hide)) in written.into_iter().enumerate() {
        let (k, number) = match place {
            Place::At(k) => (k, None),
            Place::Next => match next_follows {
                None => (next, None),
                Some(number) => (0, Some(number)),
            },
            // While it is no positive whole number, the one it would be for
            // with none written.
            Place::Follows(number) => {
                let number = wiring.hidden(number);
                let whole = wiring.hidden(Source::computed(OpSpec::IsInteger, vec![number]));
                let above = Source::op(OpSpec::Lt, vec![Arg::Const(0.0), Arg::Own(number)]);
                let above = wiring.hidden(above);
                let good = wiring.hidden(Source::computed(OpSpec::Mul, vec![whole, above]));
                let other = next_follows
                    .unwrap_or_else(|| wiring.hidden(Source::constant(next as f64 + 1.0)));
                (0, Some(chosen(wiring, good, [other, number])))
            }
        };
        match number {
            None => (next, next_follows) = (k + 1, None),
            Some(number) => {
                next_follows = Some(wiring.hidden(Source::computed_k(OpSpec::Add, number, 1.0)));
            }
        }
        if k >= n {
            continue;
        }
        // `symmetric` unless it says, as the current core's default.
        let dir = match direction {
            None => Source::given(bezier_controls::SYMMETRIC),
            Some(OrRef::Literal(word)) => Source::given(
                bezier_controls::code(word).expect("one of the directions, as the kind reads it"),
            ),
            // Read as the document runs, any other text `symmetric`.
            Some(OrRef::Ref(p)) => {
                let text = crate::components::values::text::text_of(ctx, wiring, p);
                let text = wiring.hidden(text);
                Source::computed(OpSpec::Sym(SymKind::DirectionCode), vec![text])
            }
        };
        let alone = vs.iter().flatten().any(|c| ctx.reads_itself(c, false));
        // What is written as a value is saved by its place: its point, or,
        // where a value gives that, which of them it is.
        let saved = match number {
            None => 6 * k as u32,
            Some(_) => FOLLOWING + 6 * at as u32,
        };
        let id = |j: u32| GivenId::ParamAt(param::WRITTEN, saved + j);
        let dir = wiring.hidden_wire(Wire::scalar(dir, id(0)));
        let hide = hide.map(|hide| wiring.hidden_wire(Wire::scalar(hide, id(5))));
        let mut vs = vs.into_iter();
        let vector = |wiring: &mut ElemWiring, [x, y]: [Source; 2], at: u32| {
            [(x, at), (y, at + 1)].map(|(c, j)| wiring.hidden_wire(Wire::scalar(c, id(j))))
        };
        let first = vs.next().map(|v| vector(wiring, v, 1));
        let second = vs.next().map(|v| vector(wiring, v, 3));
        let Some(number) = number else {
            let point = &mut out[k];
            (point.alone, point.dir, point.hide) = (alone, dir, hide);
            if let Some(first) = first {
                (point.sym, point.prev, point.next) = (first, first, first);
            }
            if let Some(second) = second {
                point.second = second;
            }
            continue;
        };
        // Each point reads it while it is the one numbered, else what it
        // had.
        let shown = wiring.hidden(Source::constant(0.0));
        for (k, point) in out.iter_mut().enumerate() {
            let on = wiring.hidden(Source::computed_k(OpSpec::Eq, number, k as f64 + 1.0));
            let mut pick = |was: Port, now: Port| chosen(wiring, on, [was, now]);
            point.alone |= alone;
            point.dir = pick(point.dir, dir);
            point.hide = match (point.hide, hide) {
                (None, None) => None,
                (was, now) => Some(pick(was.unwrap_or(shown), now.unwrap_or(shown))),
            };
            for j in 0..2 {
                if let Some(first) = first {
                    point.sym[j] = pick(point.sym[j], first[j]);
                    point.prev[j] = pick(point.prev[j], first[j]);
                    point.next[j] = pick(point.next[j], first[j]);
                }
                if let Some(second) = second {
                    point.second[j] = pick(point.second[j], second[j]);
                }
            }
        }
    }
    Ok(out)
}

/// What the `<controlVectors>` `member` writes for its point.
fn control_vectors(ctx: &mut PlanCtx<'_, '_>, member: &Member) -> Result<Written> {
    let cv = control_vectors_tag::Attrs::of(&member.record);
    let mut vs = match cv.children.as_deref() {
        Some(nodes) => vectors_in(ctx, nodes)?,
        None => Vec::new(),
    };
    for v in &cv.vectors {
        vs.push(vector_element(ctx, &v.record)?);
    }
    let k = point_number(ctx, member.node, cv.pointNumber)?;
    Ok((k, cv.direction, vs, Some(cv.hide)))
}

/// A `<vector>` in a `<controlVectors>` as its two coordinates: its
/// displacement, `xs`, or its content, `x` and `y` over them (CORE-REQUESTS
/// row 233).
fn vector_element(ctx: &mut PlanCtx<'_, '_>, record: &Record) -> Result<[Source; 2]> {
    let v = crate::components::geometry::vector::Attrs::of(record);
    if v.tail.is_some() || v.head.is_some() {
        return Err(Error::Unsupported(
            "a control vector given by its `tail` or `head`".into(),
        ));
    }
    let given: Option<Vec<Source>> = if let Some(d) = v.displacement {
        let d = d.point()?;
        Some([d.coord(0), d.coord(1)].into_iter().chain(d.z()).collect())
    } else if !v.xs.is_empty() {
        Some(v.xs)
    } else {
        match v.children {
            Some(nodes) if !nodes.is_empty() => Some(ctx.tuple(&nodes)?.into()),
            _ => None,
        }
    };
    let dims = given.as_ref().map_or(2, Vec::len);
    if dims != 2 || v.z.is_some() {
        return Err(Error::Unsupported(
            "a control vector that is not (a, b)".into(),
        ));
    }
    let mut given = given.into_iter().flatten();
    // A coordinate not written is 0, as a `<vector>`'s.
    let mut coord = |over: Option<Source>| {
        let base = given.next();
        over.or(base).unwrap_or_else(|| Source::given(0.0))
    };
    Ok([coord(v.x), coord(v.y)])
}

/// The vectors `nodes` write, each as any vector of a list of them is:
/// `(3,1) (-1,5)`, a sum or a multiple (`2(2,-3)+(3,4)`, `3$P`), a formula
/// in a coordinate, and a reference to one (`$c.controlVectors[1][2]`, ADR
/// 0091) or to several (#5260). With brackets that don't balance, which are
/// ignored (LISTS-1.6), those in the pairs that close.
fn vectors_in(ctx: &mut PlanCtx<'_, '_>, nodes: &[NodeId]) -> Result<Vec<[Source; 2]>> {
    let mut out = Vec::new();
    let (toks, _) = ctx.math_tokens(nodes)?;
    let mut depth = 0;
    let balanced = toks.iter().all(|t| {
        depth += match t {
            Token::LParen => 1,
            Token::RParen => -1,
            _ => 0,
        };
        depth >= 0
    });
    if !balanced || depth != 0 {
        return closed_pairs(&toks).into_iter().map(vector).collect();
    }
    for piece in ctx.list_pieces(nodes)? {
        // Text with no coordinates (`5`) is no vector, and is passed over.
        let stray = matches!(&piece, ListPiece::Text(text) if !text.contains('('));
        match ctx.point_entries(vec![piece], f64::INFINITY) {
            Err(Error::BadMath { .. }) if stray => {}
            vectors => out.extend(vectors?.iter().map(|v| [v.coord(0), v.coord(1)])),
        }
    }
    Ok(out)
}

/// Each run of `toks` from a parenthesis to the one that closes it, outside
/// any other, and each reference outside them.
fn closed_pairs(toks: &[Token]) -> Vec<&[Token]> {
    let mut out = Vec::new();
    let (mut depth, mut start) = (0, 0);
    for (i, t) in toks.iter().enumerate() {
        match t {
            Token::Cell(_) if depth == 0 => out.push(&toks[i..=i]),
            Token::LParen => {
                if depth == 0 {
                    start = i;
                }
                depth += 1;
            }
            Token::RParen if depth > 0 => {
                depth -= 1;
                if depth == 0 {
                    out.push(&toks[start..=i]);
                }
            }
            _ => {}
        }
    }
    out
}

/// A vector `(a, b)` as its two coordinates, numbers or references, or a
/// reference to one as its referent's two.
fn vector(toks: &[Token]) -> Result<[Source; 2]> {
    if let [Token::Cell(p)] = toks {
        return Ok([Source::coord(*p, 0), Source::coord(*p, 1)]);
    }
    let coord = |e: &[Token]| match e {
        [Token::Num(v)] => Some(Source::given(*v)),
        [Token::Op('-'), Token::Num(v)] => Some(Source::given(-v)),
        [Token::Cell(p)] => Some(Source::reference(*p)),
        _ => None,
    };
    match tuple_entries(toks).as_deref() {
        Some([x, y]) => Some([coord(x), coord(y)]),
        _ => None,
    }
    .and_then(|[x, y]| Some([x?, y?]))
    .ok_or_else(|| Error::Unsupported("a control vector that is not (a, b)".into()))
}

/// What a `<constrainTo>` naming a curve of record `record` makes of it
/// (ADR 0087): its function's graph, ridden, when it is the graph of one
/// function; else its nearest point, of a parametric curve or a spline
/// (#5258). Told from what the author wrote, as the planner tells it:
/// through points make a spline, two coordinates a parametric curve.
pub(crate) fn constrain_target(
    ctx: &mut PlanCtx<'_, '_>,
    p: RefId,
    record: &Record,
) -> Result<ConstrainTarget> {
    let attrs = Attrs::of(record);
    if !attrs.through.is_empty() {
        let uniform = match &attrs.splineForm {
            // Its control vectors say it (`plan_curve`), whichever it is.
            None | Some(OrRef::Ref(_)) => false,
            Some(OrRef::Literal(form)) => *form == FORMS[1],
        };
        // Of a count a value gives, as many as are read of them now: the
        // curve reads at least as many (`on_spline`).
        let live = ctx.ref_elem_type(p) == Some(ComponentType::CurveThroughLive);
        return Ok(ConstrainTarget::Spline {
            n: if live {
                ctx.live_cap_up_to(LEAST_LIVE, MOST_LIVE)
            } else {
                attrs.through.len()
            },
            uniform,
        });
    }
    let mut n = 0;
    let mut count = |ctx: &mut PlanCtx<'_, '_>, nodes: &[crate::dast::NodeId]| -> Result<()> {
        // As the planner reads them (`children_coordinates`).
        let toks = &ctx.target_tokens(p, nodes)?[..];
        if let Some((entries, _)) = pair_coordinates(ctx, toks)? {
            n += entries.len();
            return Ok(());
        }
        n += tuple_entries(unwrapped(toks)).map_or(usize::from(!toks.is_empty()), |e| e.len());
        Ok(())
    };
    if let Some(nodes) = attrs.children.as_deref() {
        let tokens = |ctx: &mut PlanCtx<'_, '_>, n| ctx.target_tokens(p, &[n]);
        match function_children(ctx, nodes, tokens)? {
            pieces if pieces.is_empty() => count(ctx, nodes)?,
            pieces => {
                for piece in pieces {
                    count(ctx, &[piece])?;
                }
            }
        }
    }
    for member in &attrs.functions {
        let f = function::Attrs::of(&member.record);
        count(ctx, f.children.as_deref().unwrap_or_default())?;
    }
    match n {
        1 => Ok(ConstrainTarget::Graph {
            expr: "functionExpr",
            function: true,
            // Drawn `x = f(y)`, it is ridden so (ADR 0092).
            flipped: flipped(&attrs.flipFunction),
        }),
        2 => Ok(ConstrainTarget::Parametric),
        _ => Err(Error::Unsupported(
            "constrainTo a <curve> that is not one function's graph".into(),
        )),
    }
}

/// The wires of a curve's table, in order, and its through points.
pub(crate) struct CurveWires {
    props: [Wire; 30],
    points: Vec<[Wire; 2]>,
    /// A spline's [`SymKind::SampleBezier`] inputs and form; none for
    /// another curve.
    pub(crate) spline: Option<(Vec<Port>, bool)>,
    /// A spline that may be extrapolated past an end: its
    /// [`SymKind::SampleBezier`] inputs with `ends` (its flags then the
    /// graph's bounds last) and its form.
    pub(crate) ends: Option<(Vec<Port>, bool)>,
    /// A spline's `controlVectors` and `controlPoints`, each where the
    /// document reads it: x and y of each through point's two sides.
    pub(crate) controls: [Vec<Port>; 2],
    /// How many points a spline goes through, where a value gives it.
    live: Option<Port>,
}

/// The points reference `p`, last in the `through` of the curve planned,
/// gives, whose count a value does (#5262), after `before` others: their
/// count, the first of them, past it a missing value each, and the most it
/// could read.
fn live_points(
    ctx: &mut PlanCtx<'_, '_>,
    p: RefId,
    before: usize,
) -> Result<(LiveCount, Vec<GivenPoint>, usize)> {
    let most = MOST_LIVE.saturating_sub(before).max(1);
    let cap = ctx.live_cap_up_to(LEAST_LIVE.min(most), most);
    let Some((Some(count), points)) = ctx.listed_points(p, cap)? else {
        return Err(Error::Unsupported(
            "a curve's `through` naming points whose count a value gives this way".into(),
        ));
    };
    Ok((count, points, most))
}

/// How point `k` of a spline through `live` points gives its control
/// vectors: both of them, or, past that many, that it is none of its points.
pub(super) fn within_live(wiring: &mut ElemWiring, k: usize, live: Port) -> Port {
    use bezier_controls::{BOTH, NO_POINT};
    let place = Arg::Const(k as f64);
    let there = wiring.hidden(Source::op(OpSpec::Lt, vec![place, Arg::Own(live)]));
    let code = wiring.hidden(Source::computed_k(OpSpec::Mul, there, BOTH - NO_POINT));
    wiring.hidden(Source::computed_k(OpSpec::Add, code, NO_POINT))
}

/// The most points a value counts that a curve reads where the load finds
/// no more.
const LEAST_LIVE: usize = 8;

/// The most points a curve goes through, where a value counts them.
pub(super) const MOST_LIVE: usize = (crate::limits::MAX_VEC_IN * 4 - 1) / BEZIER_POINT_CELLS;

/// The cells of a curve's `extrapolateBackward` and `extrapolateForward`,
/// when it writes either.
fn extrapolate_flags(attrs: &Attrs, wiring: &mut ElemWiring) -> Option<[Port; 2]> {
    if attrs.extrapolateBackward.is_none() && attrs.extrapolateForward.is_none() {
        return None;
    }
    let flag = |wiring: &mut ElemWiring, source: &Option<Source>, name| match source {
        Some(s) => wiring.hidden_wire(Wire::scalar(s.clone(), GivenId::Attr(name, 0))),
        None => wiring.hidden_wire(Wire::constant(0.0)),
    };
    Some([
        flag(
            wiring,
            &attrs.extrapolateBackward,
            attr::extrapolateBackward,
        ),
        flag(wiring, &attrs.extrapolateForward, attr::extrapolateForward),
    ])
}

/// The part of its function's `domain` a function's graph draws, each end
/// `ends` writes (`parMin`, `parMax`) in place of the domain's, cut to it.
pub(crate) fn drawn_domain(
    wiring: &mut ElemWiring,
    domain: [Port; 4],
    ends: [Option<Port>; 2],
) -> [Port; 4] {
    let mut drawn = domain;
    for (j, port) in ends.into_iter().enumerate() {
        let Some(port) = port else { continue };
        let (cut, inside) = if j == 0 {
            (OpSpec::Max, vec![domain[0], port])
        } else {
            (OpSpec::Min, vec![port, domain[1]])
        };
        drawn[j] = wiring.hidden(Source::computed(cut, vec![domain[j], port]));
        let inside = wiring.hidden(Source::computed(OpSpec::Lt, inside));
        drawn[j + 2] = wiring.hidden(Source::computed(OpSpec::Max, vec![domain[j + 2], inside]));
    }
    drawn
}

/// A function's graph's `parMin` and `parMax` (curve.function-range,
/// CORE-REQUESTS row 189): the written attribute; else the function's
/// domain cut to the graph's x-range (y-range when flipped), with nothing
/// added to it (#4778); outside a graph, the domain. Only a written one
/// changes what is drawn.
fn function_par_range(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    attrs: &Attrs,
    flip: bool,
    domain: [Port; 4],
) -> [Wire; 2] {
    let graph = if flip {
        crate::components::prop::graph::Props::PORTS.ymin
    } else {
        crate::components::prop::graph::Props::PORTS.xmin
    };
    let graph_max = if flip {
        crate::components::prop::graph::Props::PORTS.ymax
    } else {
        crate::components::prop::graph::Props::PORTS.xmax
    };
    let range = match (
        ctx.enclosing_graph_prop(graph),
        ctx.enclosing_graph_prop(graph_max),
    ) {
        // From the smaller to the larger, up a reversed axis too
        // (graph.crossed-bounds).
        (Some(from), Some(to)) => {
            let ends = vec![wiring.hidden(from), wiring.hidden(to)];
            Some([
                wiring.hidden(Source::computed(OpSpec::Min, ends.clone())),
                wiring.hidden(Source::computed(OpSpec::Max, ends)),
            ])
        }
        _ => None,
    };
    let written = [
        (attrs.parMin.clone(), attr::parMin),
        (attrs.parMax.clone(), attr::parMax),
    ];
    let mut out = [0, 1].map(|_| Wire::absent());
    for (j, (source, a)) in written.into_iter().enumerate() {
        out[j] = match Wire::attr(a, source) {
            Some(w) => w,
            None => match range {
                Some(r) => Wire::computed(
                    if j == 0 { OpSpec::Max } else { OpSpec::Min },
                    vec![domain[j], r[j]],
                ),
                None => Wire::own(domain[j]),
            },
        };
    }
    out
}

/// A curve's kind as the current core's `curveType` names it.
fn kind_text(ctx: &mut PlanCtx<'_, '_>, kind: &str) -> Wire {
    Wire::from(Source::Leaf(Leaf::GivenText(Some(ctx.intern(kind)))))
}

/// No function: the props a parametric curve and a spline leave without a
/// value.
fn no_function() -> [Wire; 6] {
    std::array::from_fn(|_| Wire::absent())
}

/// No spline: what a coordinate no interpolated function gives has.
fn no_spline() -> [Wire; 2] {
    [Wire::absent(), Wire::absent()]
}

/// The port an evaluation of the coordinate of expression `expr` reads,
/// and its spline.
fn evaluated_by(wiring: &mut ElemWiring, expr: Port, eval: Option<Evaluated>) -> (Port, [Wire; 2]) {
    let Some((eval, spline)) = eval else {
        return (expr, no_spline());
    };
    (wiring.hidden_wire(eval), spline)
}

/// A curve's table: its first nine props, then its function's (a
/// parametric curve's first coordinate's), then whether it is flipped,
/// its children's variable, its spline form and tension, and a parametric
/// curve's second coordinate's function, then what an evaluation of the
/// one it is the graph of reads, and each coordinate's spline.
fn table(
    first: [Wire; 9],
    function: [Wire; 6],
    extra: [Wire; 4],
    second: [Wire; 6],
    eval: Wire,
    splines: [[Wire; 2]; 2],
) -> [Wire; 30] {
    let mut all = first
        .into_iter()
        .chain(function)
        .chain(extra)
        .chain(second)
        .chain([eval])
        .chain(splines.into_iter().flatten());
    std::array::from_fn(|_| all.next().expect("thirty props"))
}

/// Whether a curve whose `flipFunction` is `flag` is drawn flipped.
fn flipped(flag: &Source) -> Flipped {
    match flag {
        _ if written_flag(flag) => Flipped::Yes,
        Source::Flow(_) => Flipped::AsSaid,
        _ => Flipped::No,
    }
}

/// The second of `sides` while `on` is true, else the first.
pub(super) fn chosen(wiring: &mut ElemWiring, on: Port, sides: [Port; 2]) -> Port {
    let pick = wiring.hidden(Source::computed_k(OpSpec::Add, on, 1.0));
    let choose = OpSpec::Vec(VecOp::Choose { n: 2 });
    wiring.hidden(Source::computed(choose, vec![pick, sides[0], sides[1]]))
}

/// The graph's y-range, as [`function::graph_range`] its x-range: what a
/// flipped function's graph is sampled over.
fn graph_y_range(ctx: &PlanCtx<'_, '_>) -> [Wire; 2] {
    match (
        ctx.enclosing_graph_prop(crate::components::prop::graph::Props::PORTS.curveYmin),
        ctx.enclosing_graph_prop(crate::components::prop::graph::Props::PORTS.curveYmax),
    ) {
        (Some(ymin), Some(ymax)) => [ymin.into(), ymax.into()],
        _ => [Wire::constant(-10.0), Wire::constant(10.0)],
    }
}

/// What a curve has written in it and doesn't use, a warning (#5305,
/// DIAGNOSTICS-2.1): with `through`, a function or a formula, at it, or at
/// the curve where it is loose text; without, `<bezierControls>`. Only what
/// is written in this curve: an extend that writes its own `through` leaves
/// its source's function in use there.
fn warn_unused_content(ctx: &mut PlanCtx<'_, '_>, attrs: &Attrs) -> Result<()> {
    const CODE: &str = "cells-curve-content-ignored";
    let own = ctx.content_nodes_of(None);
    if attrs.through.is_empty() {
        for controls in attrs.controls.iter().filter(|c| own.contains(&c.node)) {
            ctx.warn_at_attribute_of(
                controls.node,
                None,
                CODE,
                "`<bezierControls>` is ignored: it shapes a curve that goes through points, and this `<curve>` has no `through`. Remove it, or write `through`.",
                &[("reason", "controls".into())],
            );
        }
        return Ok(());
    }
    const MESSAGE: &str = "This function or formula is ignored: `through` gives the points of this `<curve>`. Remove it, or remove `through`.";
    let args = [("reason", "function".to_string())];
    let mut at: Vec<NodeId> = attrs.functions.iter().map(|f| f.node).collect();
    let mut loose = false;
    for &n in attrs.children.as_deref().unwrap_or_default() {
        if !own.contains(&n) {
            continue;
        }
        // A `<piecewiseFunction>` comes as math.
        if ctx.lone_element(&[n]).is_some() {
            at.push(n);
            continue;
        }
        match ctx.list_pieces(&[n])?.first() {
            Some(ListPiece::Text(_)) => loose = true,
            // No function or formula.
            Some(ListPiece::Reference(p))
                if ctx.reference_type(*p)? == Some(ComponentType::Label) => {}
            Some(_) => at.push(n),
            None => {}
        }
    }
    for n in at.into_iter().filter(|n| own.contains(n)) {
        ctx.warn_at_attribute_of(n, None, CODE, MESSAGE, &args);
    }
    if loose {
        ctx.warn_with(CODE, MESSAGE, &args);
    }
    Ok(())
}

/// Plans a curve of type `component_type`, whose table starts as a
/// `<curve>`'s.
pub(crate) fn plan_curve(
    ctx: &mut PlanCtx<'_, '_>,
    component_type: ComponentType,
) -> Result<(ElemWiring, CurveWires)> {
    let mut attrs = Attrs::of(ctx.record());
    // A parameter range that is no number: an error at it, and the curve
    // drawn as if it weren't written (DIAGNOSTICS-2.8, #5234).
    use super::{Takes, refuse_untaken};
    if refuse_untaken(ctx, "parMin", Takes::Extended) {
        attrs.parMin = None;
    }
    if refuse_untaken(ctx, "parMax", Takes::Extended) {
        attrs.parMax = None;
    }
    let at = Props::PORTS;
    // Those a value counts, last among them.
    let mut counted = None;
    if component_type.live_len().is_some()
        && let Some(&GivenPoint::Ref(p)) = attrs.through.last()
    {
        attrs.through.pop();
        let before = attrs.through.len();
        let (count, points, most) = live_points(ctx, p, before)?;
        counted = Some((count, before, points.len(), most));
        attrs.through.extend(points);
    }
    for (k, p) in attrs.through.iter().enumerate() {
        let others = counted.is_none_or(|(_, before, ..)| k < before);
        if let &GivenPoint::Ref(p) = p
            && others
            && (ctx.repeated_points(p, 1).is_some()
                || ctx.names_live_points(p)
                || ctx.names_points_collect(p))
        {
            return Err(repeat_beside_points("through"));
        }
    }
    let n = attrs.through.len();
    warn_unused_content(ctx, &attrs)?;
    let mut wiring = ElemWiring::with_list(component_type, n);
    let live = counted.map(|(count, before, read, most)| {
        let count = count.port(&mut wiring);
        wiring.caps(count, read, most);
        let all = match before {
            0 => count,
            k => wiring.hidden(Source::computed_k(OpSpec::Add, count, k as f64)),
        };
        // Held to those read, until it is compiled to read more.
        wiring.hidden(Source::computed_k(OpSpec::Min, all, (before + read) as f64))
    });
    let constant = Wire::constant;
    // A value of another type is an error at it, read as not written.
    let flip = match flipped(&attrs.flipFunction) {
        Flipped::AsSaid if live_flag(ctx, &attrs.flipFunction).is_none() => Flipped::No,
        flip => flip,
    };
    // Whether it is, where a reference says so (#3010).
    let flips = (flip == Flipped::AsSaid).then(|| wiring.hidden(attrs.flipFunction.clone()));
    let variable = curve_variable(ctx, &attrs)?;
    // A form that is none of a spline's is refused only on a spline.
    told_spline(ctx);
    let (followed, form) = match attrs.splineForm.take() {
        Some(OrRef::Ref(p)) => (Some(followed_form(ctx, &mut wiring, p)), FORMS[0]),
        Some(OrRef::Literal(form)) => (None, form),
        None => (None, FORMS[0]),
    };
    let form_text = ctx.intern(form);
    let tension = spline_tension(&mut wiring, attrs.splineTension.clone());
    let extra = |wiring: &mut ElemWiring| {
        [
            match flips {
                Some(on) => Wire::own(on),
                None => constant(f64::from(flip == Flipped::Yes)),
            },
            Wire::own(wiring.hidden(variable.clone())),
            match followed {
                Some([form, _]) => Wire::own(form),
                None => Wire::given_text(GivenId::Attr(attr::splineForm, 0), form_text),
            },
            Wire::own(tension),
        ]
    };
    if n > 0 {
        // A Bézier spline through the points.
        if 1 + n * BEZIER_POINT_CELLS > crate::limits::MAX_VEC_IN * 4 {
            return Err(Error::Unsupported("a curve through so many points".into()));
        }
        let points: Vec<[Wire; 2]> = attrs
            .through
            .iter()
            .enumerate()
            .map(|(k, p)| Wire::point(p, attr::through, k))
            .collect();
        let uniform = form == FORMS[1];
        let controls = given_controls(ctx, &mut wiring, &attrs, n)?;
        let both = wiring.hidden_wire(constant(bezier_controls::BOTH));
        let mut inputs = vec![tension];
        // Each point's control vectors by its direction (ADR 0091), and
        // its control points, the point plus each.
        let mut directions = Vec::with_capacity(n);
        let mut hidden = Vec::with_capacity(n);
        let mut sequences: [Vec<Wire>; 4] = std::array::from_fn(|_| Vec::with_capacity(2 * n));
        for (k, c) in controls.into_iter().enumerate() {
            let [x, y] = wiring.item(k);
            let [px, py] = wiring.item(k.saturating_sub(1));
            let [nx, ny] = wiring.item((k + 1).min(n - 1));
            let mut args = vec![tension, px, py, x, y, nx, ny, c.dir];
            args.extend(c.sym);
            args.extend(c.prev);
            args.extend(c.next);
            args.extend(c.second);
            let first = k == 0;
            // Whether another is after it, of those a value counts (#5262).
            let more = live.filter(|_| k + 1 < n).map(|live| {
                let place = Arg::Const((k + 1) as f64);
                wiring.hidden(Source::op(OpSpec::Lt, vec![place, Arg::Own(live)]))
            });
            let given = |wiring: &mut ElemWiring, last: bool, uniform: bool| {
                if !c.alone {
                    let op = VecOp::BezierControl {
                        first,
                        last,
                        uniform,
                    };
                    let mut args = args.clone();
                    if last {
                        // Its neighbor is none of the spline's, unread, and
                        // one past a live count is blank.
                        (args[5], args[6]) = (x, y);
                    }
                    return wiring.hidden_vector(op, args).to_vec();
                }
                (0..4)
                    .map(|part| {
                        let j = part % 2;
                        let given = if part < 2 {
                            [c.sym[j], c.prev[j], c.prev[j]]
                        } else {
                            [c.sym[j], c.next[j], c.second[j]]
                        };
                        let op = VecOp::BezierCoordinate {
                            first,
                            last,
                            uniform,
                            part: part as u8,
                        };
                        let mut args: Vec<Port> = args[..8].iter().copied().chain(given).collect();
                        if last {
                            (args[5], args[6]) = (x, y);
                        }
                        wiring.hidden(Source::vector(op, args))
                    })
                    .collect::<Vec<_>>()
            };
            // As the last's or as one's before another, whichever it is now.
            let vectors = |wiring: &mut ElemWiring, uniform: bool| match more {
                None => given(wiring, k + 1 == n, uniform),
                Some(more) => {
                    let ways = [true, false].map(|last| given(wiring, last, uniform));
                    let pick = |j| chosen(wiring, more, [ways[0][j], ways[1][j]]);
                    (0..4).map(pick).collect()
                }
            };
            let cv: Vec<Port> = match followed {
                None => vectors(&mut wiring, uniform),
                // As each form gives them, the one the text names now; what
                // reads them reads no form.
                Some([_, pick]) => {
                    let forms = [false, true].map(|form| vectors(&mut wiring, form));
                    (0..4)
                        .map(|j| {
                            let args = vec![pick, forms[0][j], forms[1][j]];
                            wiring.hidden(Source::vector(VecOp::Choose { n: 2 }, args))
                        })
                        .collect()
                }
            };
            // One past the count is none of the spline's.
            let how = match live {
                None => both,
                Some(live) => within_live(&mut wiring, k, live),
            };
            inputs.extend([x, y, cv[0], cv[1], cv[2], cv[3], how]);
            let at = [x, y, x, y];
            directions.push(c.dir);
            hidden.push(c.hide.map_or(Wire::constant(0.0), Wire::own));
            // Each side's vector, x then y, and its point.
            for j in 0..4 {
                sequences[j / 2].push(Wire::own(cv[j]));
                sequences[2 + j / 2].push(Wire::computed(OpSpec::Add, vec![cv[j], at[j]]));
            }
        }
        // A reference reads each as its word.
        let words = directions
            .iter()
            .map(|&c| Wire::computed(OpSpec::Sym(SymKind::DirectionWord), vec![c]))
            .collect();
        wiring.set_sequence("controlDirectionWords", words);
        wiring.set_sequence("hiddenControls", hidden);
        wiring.set_sequence(
            "vectorControlDirections",
            directions.into_iter().map(Wire::own).collect(),
        );
        let controls = ["controlVectors", "controlPoints"].map(|name| {
            if !ctx.reads_prop(name) {
                return Vec::new();
            }
            let at = 2 * usize::from(name == "controlPoints");
            let sides = sequences[at].chunks(2).zip(sequences[at + 1].chunks(2));
            let both = sides.flat_map(|(previous, next)| previous.iter().chain(next));
            both.map(|w| wiring.hidden_wire(w.clone())).collect()
        });
        for (name, wires) in CONTROL_SEQUENCES.into_iter().zip(sequences) {
            wiring.set_sequence(name, wires);
        }
        let flags = extrapolate_flags(&attrs, &mut wiring);
        let ends = flags.is_some();
        // Past an end, drawn to the graph's edge (none outside a graph).
        let mut sampled = inputs.clone();
        if let Some(flags) = flags {
            sampled.extend(flags);
            let graph = crate::components::prop::graph::Props::PORTS;
            for bound in [graph.xmin, graph.xmax, graph.ymin, graph.ymax] {
                let wire = match ctx.enclosing_graph_prop(bound) {
                    Some(b) => Wire::own(wiring.hidden(b)),
                    None => Wire::absent(),
                };
                sampled.push(wiring.hidden_wire(wire));
            }
        }
        let sample = |coord: u8| {
            Wire::computed(
                OpSpec::Sym(SymKind::SampleBezier {
                    coord,
                    uniform,
                    ends,
                }),
                sampled.clone(),
            )
        };
        // Its parameter runs past an end it extrapolates by as much again.
        let (par_min, par_max) = match (flags, live) {
            (None, None) => (constant(0.0), constant((n - 1) as f64)),
            (None, Some(live)) => (
                constant(0.0),
                Source::computed_k(OpSpec::Add, live, -1.0).into(),
            ),
            (Some([backward, forward]), None) => {
                let len = (n - 1) as f64;
                let more = wiring.hidden(Source::computed_k(OpSpec::Mul, forward, len));
                (
                    Source::computed_k(OpSpec::Mul, backward, -len).into(),
                    Source::computed_k(OpSpec::Add, more, len).into(),
                )
            }
            (Some([backward, forward]), Some(live)) => {
                let len = wiring.hidden(Source::computed_k(OpSpec::Add, live, -1.0));
                let more = wiring.hidden(Source::computed(OpSpec::Mul, vec![forward, len]));
                let less = wiring.hidden(Source::computed(OpSpec::Mul, vec![backward, len]));
                (
                    Source::computed_k(OpSpec::Mul, less, -1.0).into(),
                    Source::computed(OpSpec::Add, vec![more, len]).into(),
                )
            }
        };
        let props = table(
            [
                kind_text(ctx, "bezier"),
                par_min,
                par_max,
                Wire::absent(),
                Wire::absent(),
                constant(1.0),
                constant(1.0),
                sample(1),
                sample(0),
            ],
            no_function(),
            extra(&mut wiring),
            no_function(),
            Wire::absent(),
            [no_spline(), no_spline()],
        );
        return Ok((
            wiring,
            CurveWires {
                props,
                points,
                spline: Some((inputs, uniform)),
                controls,
                ends: ends.then_some((sampled, uniform)),
                live,
            },
        ));
    }
    let mut coords = coordinates(ctx, &mut wiring, &attrs, &variable)?;
    if coords.is_empty() {
        // Nothing drawn: the graph of a function with no value anywhere.
        super::error_if_never_drawn(ctx, "through");
        let blank = FunctionParts {
            variable: variable.clone().into(),
            domain: whole_line(),
            plain: false,
        };
        coords.push((Source::constant(crate::program::MISSING), blank, None));
    }
    if flip != Flipped::No && coords.len() != 1 {
        return Err(Error::Unsupported(
            "'flipFunction' on a <curve> that is not one function's graph".into(),
        ));
    }
    match coords.len() {
        // A function's graph.
        1 => {
            let (expr, parts, eval) = coords.into_iter().next().unwrap();
            let expr = wiring.hidden(expr);
            let (eval, spline) = evaluated_by(&mut wiring, expr, eval);
            let variable = wiring.hidden_wire(parts.variable);
            let domain = parts.domain.map(|w| wiring.hidden_wire(w));
            let [lo, hi, lo_closed, hi_closed] = domain;
            let function = [
                Wire::own(expr),
                Wire::own(variable),
                Wire::own(lo),
                Wire::own(hi),
                Wire::own(lo_closed),
                Wire::own(hi_closed),
            ];
            // What is drawn: the domain, a written `parMin` or `parMax` in
            // place of its end, cut to the domain (curve.function-domain,
            // #4778): a curve stops where its function is defined. An end
            // written inside the domain is drawn closed; one at or past it
            // is the domain's.
            let drawn = drawn_domain(
                &mut wiring,
                domain,
                [
                    attrs.parMin.is_some().then_some(at.parMin),
                    attrs.parMax.is_some().then_some(at.parMax),
                ],
            );
            let first = if flip != Flipped::No {
                // Drawn as `x = f(y)` (ADR 0092): sampled as the parametric
                // curve `(f(t), t)` over the graph's y-range cut to what is
                // drawn. Where a reference says whether it is flipped, each
                // part is the one of what it says: not flipped, `y` is the
                // function over the x-range.
                let across = function::graph_range(ctx);
                let along = graph_y_range(ctx);
                let [gmin, gmax] = [0, 1].map(|j| match flips {
                    Some(on) => {
                        let sides = [&across[j], &along[j]].map(|w| wiring.hidden_wire(w.clone()));
                        chosen(&mut wiring, on, sides)
                    }
                    None => wiring.hidden_wire(along[j].clone()),
                });
                let range =
                    wiring.hidden_vector(VecOp::DomainRange, vec![gmin, gmax, drawn[0], drawn[1]]);
                let second = match flips {
                    Some(on) => chosen(&mut wiring, on, [eval, variable]),
                    None => variable,
                };
                let mut sample = |piece: Port| {
                    let mut inputs = vec![at.xmin, at.xmax];
                    inputs.extend(function::one_piece(&mut wiring, piece, variable, drawn));
                    Wire::computed(OpSpec::Sym(SymKind::SampleFunction), inputs)
                };
                let (xs, ys) = (sample(eval), sample(second));
                let along = function_par_range(ctx, &mut wiring, &attrs, true, domain);
                let [par_min, par_max] = match flips {
                    Some(on) => {
                        let across = function_par_range(ctx, &mut wiring, &attrs, false, domain);
                        // Which one is written is the same whatever is said.
                        let written = [attrs.parMin.is_some(), attrs.parMax.is_some()];
                        [0, 1].map(|j| {
                            if written[j] {
                                return along[j].clone();
                            }
                            let sides =
                                [&across[j], &along[j]].map(|w| wiring.hidden_wire(w.clone()));
                            Wire::own(chosen(&mut wiring, on, sides))
                        })
                    }
                    None => along,
                };
                [
                    kind_text(ctx, "function"),
                    par_min,
                    par_max,
                    Wire::own(range[0]),
                    Wire::own(range[1]),
                    constant(1.0),
                    flips.map_or(constant(1.0), Wire::own),
                    ys,
                    xs,
                ]
            } else {
                let [xmin, xmax, samples] = function_curve(
                    ctx,
                    &mut wiring,
                    false,
                    [eval, variable],
                    drawn,
                    [at.xmin, at.xmax],
                );
                let [par_min, par_max] =
                    function_par_range(ctx, &mut wiring, &attrs, false, domain);
                [
                    kind_text(ctx, "function"),
                    par_min,
                    par_max,
                    xmin,
                    xmax,
                    constant(1.0),
                    constant(0.0),
                    samples,
                    Wire::absent(),
                ]
            };
            let props = table(
                first,
                function,
                extra(&mut wiring),
                no_function(),
                Wire::own(eval),
                [spline, no_spline()],
            );
            Ok((
                wiring,
                CurveWires {
                    props,
                    points: Vec::new(),
                    spline: None,
                    controls: Default::default(),
                    ends: None,
                    live: None,
                },
            ))
        }
        // A parametric curve.
        2 => {
            let range = |source: Option<Source>, a: Attr, default: f64| {
                Wire::attr(a, source).unwrap_or_else(|| constant(default))
            };
            // Each coordinate's samples, and its function as its props hold
            // it (ADR 0092).
            let mut sample = |(expr, parts, eval): Coordinate| {
                let expr = wiring.hidden(expr);
                let (eval, spline) = evaluated_by(&mut wiring, expr, eval);
                let variable = wiring.hidden_wire(parts.variable);
                let domain = parts.domain.map(|w| wiring.hidden_wire(w));
                let mut inputs = vec![at.parMin, at.parMax];
                for w in whole_line() {
                    inputs.push(wiring.hidden_wire(w));
                }
                inputs.extend([eval, variable]);
                inputs.extend(domain);
                let function: [Wire; 6] =
                    [expr, variable, domain[0], domain[1], domain[2], domain[3]].map(Wire::own);
                (
                    Wire::computed(OpSpec::Sym(SymKind::SampleFunction), inputs),
                    function,
                    spline,
                )
            };
            let mut coords = coords.into_iter();
            let (x, y) = (coords.next().unwrap(), coords.next().unwrap());
            let ((xs, fx, sx), (ys, fy, sy)) = (sample(x), sample(y));
            let extra = extra(&mut wiring);
            let props = table(
                [
                    kind_text(ctx, "parameterization"),
                    range(attrs.parMin, attr::parMin, -10.0),
                    range(attrs.parMax, attr::parMax, 10.0),
                    Wire::absent(),
                    Wire::absent(),
                    constant(1.0),
                    constant(1.0),
                    ys,
                    xs,
                ],
                fx,
                extra,
                fy,
                Wire::absent(),
                [sx, sy],
            );
            Ok((
                wiring,
                CurveWires {
                    props,
                    points: Vec::new(),
                    spline: None,
                    controls: Default::default(),
                    ends: None,
                    live: None,
                },
            ))
        }
        k => Err(Error::Unsupported(format!(
            "a curve of {k} coordinates: give one function, two, or `through` points"
        ))),
    }
}

/// Plans a curve.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    // A position read from what a reader enters (DIAGNOSTICS-2.9, #5180).
    super::info_if_position_from_input(ctx, Some("through"));
    // A parameter range a reader may leave no number draws no curve
    // meanwhile (DIAGNOSTICS-2.9, #5180).
    for name in ["parMin", "parMax"] {
        ctx.info_if_reader_decides(
            name,
            crate::diagnostics::Meanwhile::Blank,
            &format!(
                "`{name}` is read from what a reader enters: while that is no number, the curve isn't drawn"
            ),
        );
    }

    let always = match Attrs::of(ctx.record()).controls.first() {
        Some(controls) => match bezier_controls_tag::Attrs::of(&controls.record).alwaysVisible {
            None => false,
            Some(Some(on)) => on,
            Some(None) => {
                return Err(Error::Unsupported(
                    "'alwaysVisible' on a <bezierControls> must be a literal: it decides how the curve is drawn"
                        .into(),
                ));
            }
        },
        None => false,
    };
    let draggable = Attrs::of(ctx.record()).draggable;
    let draggable = Wire::scalar(ctx.draggable(draggable)?, GivenId::Attr(attr::draggable, 0));
    let (mut wiring, mut wires) = plan_curve(ctx, ctx.component_type())?;
    let at = Props::PORTS;
    let (live, n) = (wires.live, wires.points.len());
    plan_controls(
        ctx,
        &mut wiring,
        &mut wires.controls,
        [
            at.controlVectors,
            at.controlPoints,
            at.controlVectorSides,
            at.controlPointSides,
        ],
        live,
    );
    let ends = wires.ends.take();
    plan_spline_extras(
        ctx,
        &mut wiring,
        wires.spline.take(),
        ends.clone(),
        [
            at.xCriticalPoints,
            at.numXCriticalPoints,
            at.yCriticalPoints,
            at.numYCriticalPoints,
            at.curvatureChangePoints,
            at.numCurvatureChangePoints,
            at.extrapolateBackwardMode,
            at.extrapolateForwardMode,
        ],
    );
    // Whether its controls always show, then its label position and its
    // label, planned after (`plan_display`, `plan_label`).
    wires.finish(
        &mut wiring,
        [
            Wire::constant(f64::from(always)),
            Wire::absent(),
            Wire::absent(),
        ],
    );
    wiring.set_prop(at.draggable, draggable);
    match live {
        Some(live) => wiring.set_live(live),
        None => wiring.set_prop(at.numThroughPoints, Wire::constant(n as f64)),
    }
    plan_flags(
        ctx,
        &mut wiring,
        &ends,
        [at.extrapolateBackward, at.extrapolateForward, at.periodic],
    );
    Ok(wiring)
}

/// A curve's and an equilibrium curve's `extrapolateBackward`,
/// `extrapolateForward` and `periodic`, by their ports: the cells its
/// samples read (the last six of `ends` start with them), else false; and
/// whether it is periodic, as written.
pub(crate) fn plan_flags(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    ends: &Option<(Vec<Port>, bool)>,
    [backward, forward, periodic]: [Port; 3],
) {
    let flags = match ends {
        Some((inputs, _)) => {
            let at = inputs.len() - 6;
            [Wire::own(inputs[at]), Wire::own(inputs[at + 1])]
        }
        None => [Wire::constant(0.0), Wire::constant(0.0)],
    };
    for (port, flag) in [backward, forward].into_iter().zip(flags) {
        wiring.set_prop(port, flag);
    }
    let written = Attrs::of(ctx.record()).periodic;
    wiring.set_prop(
        periodic,
        Wire::scalar(written, GivenId::Attr(attr::periodic, 0)),
    );
}

/// Every control vector or control point of a curve, as one math: the
/// list of `cells`, two each; none for a curve that is no spline, and where
/// the document reads none. Then the same with each through point's two
/// sides a pair.
pub(crate) fn plan_controls(
    ctx: &PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    controls: &mut [Vec<Port>; 2],
    at: [Port; 4],
    live: Option<Port>,
) {
    let count = |n: usize| u8::try_from(n).expect("a curve is through far fewer points");
    // Changed through an entry of it, as `<math>($x,$y)</math>` is.
    let tuple = |args: Vec<Port>| {
        let n = count(args.len());
        Wire::computed(OpSpec::Sym(SymKind::Tuple { n, kinds: 0 }), args)
    };
    let (flat, paired) = at.split_at(2);
    for (k, cells) in controls.iter_mut().enumerate() {
        let reads = ctx.reads_prop(["controlVectors", "controlPoints"][k]);
        let args = std::mem::take(cells);
        // A private one, read by a second index that a value gives alone.
        let sides = if ctx.reads_prop(["controlVectorSides", "controlPointSides"][k]) {
            let sides = (args.chunks(2))
                .map(|xy| wiring.hidden_wire(tuple(xy.to_vec())))
                .collect::<Vec<_>>();
            let points = (sides.chunks(2))
                .map(|both| wiring.hidden_wire(tuple(both.to_vec())))
                .collect::<Vec<_>>();
            match points.is_empty() {
                true => Wire::absent(),
                false => tuple(points),
            }
        } else {
            Wire::absent()
        };
        wiring.set_prop(paired[k], sides);
        let wire = if args.is_empty() && !reads {
            Wire::absent()
        } else if args.is_empty() {
            // No points of a spline of none.
            let none = wiring.hidden_wire(Wire::constant(0.0));
            let points = SymKind::BezierPoints {
                kind: 0,
                uniform: false,
            };
            Wire::computed(OpSpec::Sym(points), vec![none])
        } else {
            let n = count(args.len() / 2);
            let mut args = args;
            // Two a point, of as many points as a value counts (#5262).
            let count = match live {
                Some(live) => Source::computed_k(OpSpec::Mul, live, 2.0),
                None => Source::constant(f64::from(n)),
            };
            args.insert(0, wiring.hidden(count));
            let list = SymKind::LiveList {
                n: n.into(),
                width: 2,
                bracket: crate::sym::Bracketed::None,
                kinds: 0,
            };
            Wire::computed(OpSpec::Sym(list), args)
        };
        wiring.set_prop(flat[k], wire);
    }
}

/// What a curve and an equilibrium curve hold beyond the table they
/// share, by their ports: its analysis, each list and its count made only
/// where the document reads it (ADR 0127): where a spline's x- or
/// y-coordinate is critical, and where its curvature changes sign, as the
/// current core's; none for another curve, as the current core's are
/// empty. Then its extrapolate modes and its hidden controls.
pub(crate) fn plan_spline_extras(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    spline: Option<(Vec<Port>, bool)>,
    ends: Option<(Vec<Port>, bool)>,
    [x, num_x, y, num_y, change, num_change, backward, forward]: [Port; 8],
) {
    // How it is drawn past each end: where it is not, the current core's
    // "", else the mode `SymKind::BezierEnds` gives, as its text, made
    // only where read (ADR 0127).
    for (forward_end, mode, name) in [
        (false, backward, "extrapolateBackwardMode"),
        (true, forward, "extrapolateForwardMode"),
    ] {
        let none = Source::Leaf(Leaf::GivenText(Some(ctx.intern(""))));
        let wire = match &ends {
            Some((inputs, uniform)) if ctx.reads_prop(name) => {
                let code = wiring.hidden(Source::computed(
                    OpSpec::Sym(SymKind::BezierEnds {
                        forward: forward_end,
                        uniform: *uniform,
                    }),
                    inputs.clone(),
                ));
                let mut args = vec![code, wiring.hidden(none)];
                for text in ["line", "parabolaVertical", "parabolaHorizontal"] {
                    let id = ctx.intern(text);
                    args.push(wiring.hidden(Source::Leaf(Leaf::GivenText(Some(id)))));
                }
                Wire::computed(OpSpec::Vec(VecOp::Choose { n: 4 }), args)
            }
            _ => Wire::from(none),
        };
        wiring.set_prop(mode, wire);
    }
    let mut spline = spline;
    let kinds = [
        (x, num_x, "xCriticalPoints", "numXCriticalPoints"),
        (y, num_y, "yCriticalPoints", "numYCriticalPoints"),
        (
            change,
            num_change,
            "curvatureChangePoints",
            "numCurvatureChangePoints",
        ),
    ];
    for (kind, (list, count, list_name, count_name)) in kinds.into_iter().enumerate() {
        let (reads_list, reads_count) = (ctx.reads_prop(list_name), ctx.reads_prop(count_name));
        wiring.set_prop(list, Wire::absent());
        wiring.set_prop(count, Wire::absent());
        if !reads_list && !reads_count {
            continue;
        }
        // No spline: its tension alone, through no points.
        let (inputs, uniform) = spline
            .get_or_insert_with(|| (vec![wiring.hidden_wire(Wire::constant(0.0))], false))
            .clone();
        let points = Wire::computed(
            OpSpec::Sym(SymKind::BezierPoints {
                kind: kind as u8,
                uniform,
            }),
            inputs.clone(),
        );
        let points = wiring.hidden_wire(points);
        if reads_list {
            wiring.set_prop(list, Wire::own(points));
        }
        if reads_count {
            wiring.set_prop(
                count,
                Wire::computed(OpSpec::Sym(SymKind::Count), vec![points]),
            );
        }
    }
}

impl CurveWires {
    /// Its table's wires, then `extra`, and its through points, into
    /// `wiring`: for a type whose table starts as a `<curve>`'s.
    pub(crate) fn finish(self, wiring: &mut ElemWiring, extra: impl IntoIterator<Item = Wire>) {
        wiring.set_public(self.props.into_iter().chain(extra));
        wiring.set_list(self.points);
    }
}

#[cfg(all(test, feature = "testing"))]
#[path = "curve.spec.rs"]
mod spec;
