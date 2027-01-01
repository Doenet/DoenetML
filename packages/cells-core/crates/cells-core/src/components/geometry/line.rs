//! `<line>`: its definition and its planner. A line is given by an
//! equation, by two points, or by a point and a slope or direction.

use super::{DEFAULT_FIRST_POINT, DEFAULT_SECOND_POINT};
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::program::{MISSING, Post, SymKind, VecOp};
use crate::sym::LineMath;

component! {
    /// `<line>`: its own two points are derived cells; slope,
    /// intercepts and coefficients follow from them or from the equation.
    /// Drawn in a graph, and in text as its equation, which a renderer
    /// writes from its two points.
    tags: ["line"],
    flags: [copyable, located, value_in_text],
    props {
        // The first four props are the line's own points (ADR 0006).
        // `basedOnDirection` is 1 when the second point is derived from a slope or
        // direction, so a renderer drags only the first.
        x1: by_planner { rendered },
        y1: by_planner { rendered },
        x2: by_planner { rendered },
        y2: by_planner { rendered },
        slope: by_planner,
        xIntercept: by_planner,
        yIntercept: by_planner,
        coeffvar1: by_planner,
        coeffvar2: by_planner,
        coeff0: by_planner,
        basedOnDirection: by_planner { rendered },
        // Its equation, `0 = a x + b y + c` in its variables (REFERENCES-2.2), which
        // it stands in as for a math; one-way.
        equation: by_planner { expr_of: equation },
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
        // Its points' coordinates: two, or three where a point it goes
        // through is written with three (ADR 0137).
        numDimensions: by_planner,
        // Whether a reader may drag it (ADR 0070): true unless written
        // false, or false on a container around it. Last, set by name
        // after the table's start is planned by position.
        draggable: by_planner { rendered, boolean },
        // How its equation's numbers show (ADR 0058), and its equation as
        // text and as LaTeX, rounded as they ask, derived (ADR 0127).
        displayDigits: display,
        displayDecimals: display,
        displaySmallAsZero: display,
        padZeros: display,
        avoidScientificNotation: display,
        displayBlanks: display,
        text: computed(
            OpSpec::Sym(SymKind::MathText { latex: false, number: false, rounded: false, plain: false }),
            [equation, equation, displayDigits, displayDecimals, displaySmallAsZero, padZeros,
                avoidScientificNotation, displayBlanks]
        ) { text, derived },
        latex: computed(
            OpSpec::Sym(SymKind::MathText { latex: true, number: false, rounded: false, plain: false }),
            [equation, equation, displayDigits, displayDecimals, displaySmallAsZero, padZeros,
                avoidScientificNotation, displayBlanks]
        ) { text, derived },
        // Its points and its center in a shape in space, as math (ADR
        // 0137, amended); read by a reference to one whole or to its
        // third coordinate, never planned in the plane.
        inSpace: by_planner { unnamed },
    }
    list {
        names: [points, endpoints],
        item: point,
        points: [[x1, y1], [x2, y2]],
        // A whole-line drag requests both points.
        interactive: true,
        // Its equation's variables, as `variables` names them, `x` and
        // `y` unless two are written.
        sequences: [variables],
    }
    // A point constrained to a line is projected onto it.
    // Its style overrides (ADR 0084), over its style's.
    alternate_names {
        // As the current core spells them.
        coeffVar1: coeffvar1,
        coeffVar2: coeffvar2,
    }
    presentation { lineStyle, lineWidth, applyStyleToLabel, maskLabel }
    constrain_target { ports: [x1, y1, x2, y2], shape: Line }
    // A whole drag of a line given by a point and a slope or direction
    // moves its first point (ADR 0125).
    drag { rule: drag_by_first_point }
    attributes {
        through: FirstPoints(2),
        slope: Scalar,
        parallelTo: Point,
        perpendicularTo: Point,
        equation: Math,
        variables: Text,
        draggable: Flag(true),
    }
    // A click or a focus changes nothing of it; a button may wait on one
    // (`triggerWhenObjectsClicked`, ADR 0042).
    actions { lineClicked: super::point::nothing [Click], lineFocused: super::point::nothing [Focus] }
    params {
        // The second point's distance along a slope or direction.
        DIST,
        // A missing point's coordinates.
        ESS1X, ESS1Y, ESS2X, ESS2Y,
    }
    children: Math,
    planner: Plan(plan),
}

/// Variable names of the equation (`variables="(s,t)"` or `"s t"`), `x`
/// and `y` unless exactly two are given.
pub(crate) fn variables(written: Option<&str>) -> (String, String) {
    let names: Vec<String> = written
        .map(|text| {
            text.split(|c: char| !c.is_alphanumeric())
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    match <[String; 2]>::try_from(names) {
        Ok([vx, vy]) => (vx, vy),
        Err(_) => ("x".into(), "y".into()),
    }
}

/// A whole drag of a line given by a point and a slope or direction
/// (`basedOnDirection`) writes its first point only, so the line translates
/// and keeps its slope, as the current core's `moveLine` does (ADR 0125).
/// A line through two points writes what is asked.
fn drag_by_first_point(
    prop: &dyn Fn(&str) -> Option<Vec<f64>>,
    asked: &[crate::components::Asked],
) -> Option<Vec<crate::components::Asked>> {
    if prop("basedOnDirection")?.first() != Some(&1.0) {
        return None;
    }
    let whole = asked
        .iter()
        .find(|a| a.index.is_none() && matches!(a.prop.as_str(), "points" | "endpoints"))?;
    let first = whole.value.get(..2)?.to_vec();
    Some(vec![crate::components::Asked {
        prop: whole.prop.clone(),
        index: Some(1),
        value: first,
    }])
}

/// Its equation from its two points, in its variables (REFERENCES-2.2): what it is
/// made into as a math, and shows in text.
fn equation_of(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, attrs: &Attrs) -> Wire {
    let at = Props::PORTS;
    let (vx, vy) = variables(attrs.variables.as_deref());
    let vx = wiring.hidden(ctx.symbol(&vx));
    let vy = wiring.hidden(ctx.symbol(&vy));
    Wire::computed(
        OpSpec::Sym(SymKind::LineEquation { coeffs: false }),
        vec![at.x1, at.y1, at.x2, at.y2, vx, vy],
    )
}

/// Its variables, a list of two symbols: `variables`'s, else `x` and `y`.
/// A line's, and an equilibrium line's.
fn plan_variables(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring) {
    let (vx, vy) = variables(Attrs::of(ctx.record()).variables.as_deref());
    let symbols = [vx, vy].map(|name| ctx.symbol(&name).into());
    wiring.set_sequence("variables", symbols.to_vec());
}

/// Plans a line from its equation, or its `through` points and a
/// `slope`, `parallelTo` or `perpendicularTo`.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    // A position read from what a reader enters (DIAGNOSTICS-2.9, #5180).
    super::info_if_position_from_input(ctx, Some("through"));
    super::info_if_position_from_input(ctx, Some("equation"));
    super::info_if_position_from_input(ctx, Some("parallelTo"));
    super::info_if_position_from_input(ctx, Some("perpendicularTo"));
    super::info_if_position_from_input(ctx, None);

    let draggable = Attrs::of(ctx.record()).draggable;
    let draggable = Wire::scalar(ctx.draggable(draggable)?, GivenId::Attr(attr::draggable, 0));
    let (mut wiring, rise) = plan_as(ctx, ComponentType::Line, Vec::new())?;
    wiring.set_prop(Props::PORTS.draggable, draggable);
    // In space (ADR 0137): three coordinates, its points held as math.
    let through = Attrs::of(ctx.record()).through;
    let at = Props::PORTS;
    let xy = [[at.x1, at.y1], [at.x2, at.y2]];
    let given = &through[..through.len().min(2)];
    let space = super::polygon::in_space(ctx, &mut wiring, given, &xy, None, rise)?;
    // Its equation, slope and intercepts are a line's in the plane
    // (line.dimensions).
    super::polygon::only_in_the_plane(
        &mut wiring,
        space.as_ref(),
        [
            at.slope,
            at.xIntercept,
            at.yIntercept,
            at.coeffvar1,
            at.coeffvar2,
            at.coeff0,
            at.equation,
        ],
    );
    let (num_dimensions, in_space) = super::polygon::Space::wires(space);
    wiring.set_prop(at.numDimensions, num_dimensions);
    wiring.set_prop(at.inSpace, in_space);
    Ok(wiring)
}

/// Plans an element of `component_type`, whose table starts as a line's
/// and whose attributes, parameters and children start as a line's declare
/// them (an `<equilibriumLine>`), as a line; `extra` plans the props its
/// table has after a line's. With it, how much higher its second point is
/// than its first in space, where a slope or a direction gives that one.
pub(super) fn plan_as(
    ctx: &mut PlanCtx<'_, '_>,
    component_type: ComponentType,
    // A Vec, not a generic, so one copy serves every caller.
    extra: Vec<Wire>,
) -> Result<(ElemWiring, Option<Port>)> {
    let at = Props::PORTS;
    // Two variables, in the ports after its table's.
    let mut wiring = ElemWiring::with_list(component_type, 2);
    plan_variables(ctx, &mut wiring);
    let attrs = Attrs::of(ctx.record());
    let through = attrs.through.clone();
    let by_direction =
        attrs.slope.is_some() || attrs.parallelTo.is_some() || attrs.perpendicularTo.is_some();
    // The equation is the attribute, or the children's math (the
    // element's own, or its referent's) when nothing else says how the
    // line is made.
    let equation = attrs.equation.clone().or_else(|| {
        (through.is_empty() && !by_direction)
            .then(|| attrs.children.clone())
            .flatten()
    });
    // What the DoenetML shows is ignored, a warning at it (DIAGNOSTICS-2.8,
    // #4071): an equation wins over `through` and `slope`, two points over
    // `slope`; points in `through` past the second are not used.
    let ignore = |ctx: &mut PlanCtx<'_, '_>, name: &str, why: &str, because: &str| {
        ctx.warn_at_attribute(
            name,
            crate::diagnostics::IGNORED,
            &format!("{name} is ignored: {why}"),
            &crate::diagnostics::ignored_beside(name, because),
        );
    };
    if attrs.equation.is_some() {
        if !through.is_empty() {
            ignore(ctx, "through", "the equation places the line", "equation");
        }
        if attrs.slope.is_some() {
            ignore(ctx, "slope", "the equation places the line", "equation");
        }
    } else if through.len() >= 2 && attrs.slope.is_some() {
        ignore(ctx, "slope", "two points place the line", "through");
    } else {
        super::info_if_reader_clears(
            ctx,
            "slope",
            attrs.slope.as_ref(),
            |m| !m.is_nan(),
            "the line is blank",
        );
    }
    if through.len() > 2 {
        ctx.warn_at_attribute(
            "through",
            crate::diagnostics::IGNORED,
            "only the first two points are used: two points place a line",
            &crate::diagnostics::past_the("through", 2),
        );
    }
    // One point written twice makes no line: a warning at `through`, and
    // the line is blank (DIAGNOSTICS-2.1, #4168).
    if equation.is_none()
        && let [p, q, ..] = &through[..]
        && let (Some(p), Some(q)) = (p.literal(), q.literal())
        && p == q
    {
        ctx.warn_at_attribute(
            "through",
            "cells-line-one-point",
            "The two points this `<line>` goes through are the same point, so they do not make a line.",
            &[],
        );
    }

    if let Some(equation) = equation {
        // Equation mode: coefficients are the state, points follow.
        let (vx, vy) = variables(attrs.variables.as_deref());
        // Math that doesn't parse, or is no equation: the line is blank, a
        // warning where it is written (DIAGNOSTICS-2.1, #4170).
        let value = match ctx.equation_value(&equation, &vx, &vy) {
            Err(Error::BadMath { .. }) => None,
            value => value?,
        };
        // One written with no reference in it is held as math, so a write
        // replaces it as the current core's does (#4102).
        let given = if attrs.equation.is_some() {
            GivenId::Attr(attr::equation, 0)
        } else {
            GivenId::Children(0)
        };
        let line = match value {
            Some(_) => LineEquation::Symbolic,
            None => match ctx.linear_equation(&equation, &vx, &vy) {
                Err(Error::BadMath { .. }) => LineEquation::NoLine,
                line => line?,
            },
        };
        let is_line = !matches!(line, LineEquation::NoLine);
        // Whether a coefficient may be math, for a symbol written or given
        // (`y = m x + b`, #4066).
        let (coeffs, may_be_math) = match line {
            LineEquation::Coeffs { of, math } => (Some(of), math),
            LineEquation::Symbolic => (None, true),
            LineEquation::NoLine => (None, false),
        };
        let written = match &value {
            Some(_) => None,
            None => match ctx.lenient_math(&equation) {
                Err(Error::BadMath { .. }) => None,
                math => Some(math?),
            },
        };
        let value: Option<[Wire; 3]> = match (value, written) {
            (Some([eq, x, y]), _) => Some([eq.into(), x.into(), y.into()]),
            // Whether or not anything reads `equation`: what a drag is
            // saved under is the same whatever reads the line.
            (None, Some(id)) if is_line && ctx.expr_reads_nothing(id) => Some([
                Wire::given_as(given, Source::Flow(Flow::MathHandle(id, Post::None))),
                ctx.symbol(&vx).into(),
                ctx.symbol(&vy).into(),
            ]),
            // With a symbol of its own beside what it reads, `y = $m x + b`.
            (None, Some(id)) if is_line && coeffs.is_none() => Some([
                Source::sym_expr(id, Post::None).into(),
                ctx.symbol(&vx).into(),
                ctx.symbol(&vy).into(),
            ]),
            _ => None,
        };
        let mut held = None;
        let read = match value {
            // An equation that is a math value (`$mathInput`): its
            // coefficients read in the tick (ADR 0083).
            Some(wires) => {
                let [eq, x, y] = wires;
                held = Some(eq);
                let [x, y] = [x, y].map(|w| wiring.hidden_wire(w));
                let head = wiring.hidden(Source::computed(
                    OpSpec::Sym(SymKind::LineCoeffs),
                    vec![at.equation, x, y],
                ));
                let b = wiring.hidden(Source::Flow(Flow::VecOut(head, 1)));
                let c = wiring.hidden(Source::Flow(Flow::VecOut(head, 2)));
                Some([Source::own(head), Source::own(b), Source::own(c)])
            }
            None => coeffs,
        };
        let [a, b, c] = match read {
            Some(coeffs) => coeffs,
            // A symbolic or nonlinear equation is not a line here.
            None => {
                let message =
                    format!("Invalid format for equation of line in variables {vx} and {vy}.");
                let args = [("variable1", vx.to_string()), ("variable2", vy.to_string())];
                // Written in `equation`, an error at it, read as not
                // written (DIAGNOSTICS-2.8, #5234); as content, a warning.
                if attrs.equation.is_some() {
                    ctx.error_at_attribute("equation", "doenet-w0004", &message, &args);
                } else {
                    ctx.warn_with("doenet-w0004", &message, &args);
                }
                [MISSING; 3].map(Source::constant)
            }
        };
        // Read as numbers, each is its math where that gives none, where the
        // document names what comes of it.
        let named = [
            "slope",
            "xIntercept",
            "yIntercept",
            "coeffvar1",
            "coeffvar2",
            "coeff0",
        ];
        let points_named = may_be_math
            && ["points", "point1", "point2"]
                .iter()
                .any(|n| ctx.names_part(n));
        let [a, b, c] = match written {
            Some(id)
                if may_be_math
                    && held.is_none()
                    && (points_named || named.iter().any(|n| ctx.names_part(n))) =>
            {
                let equation = wiring.hidden(Source::sym_expr(id, Post::None));
                let [x, y] = [&vx, &vy].map(|name| ctx.symbol(name));
                let [x, y] = [x, y].map(|s| wiring.hidden(s));
                let head = wiring.hidden(Source::computed(
                    OpSpec::Sym(SymKind::LineCoeffs),
                    vec![equation, x, y],
                ));
                let maths = [
                    head,
                    wiring.hidden(Source::Flow(Flow::VecOut(head, 1))),
                    wiring.hidden(Source::Flow(Flow::VecOut(head, 2))),
                ];
                let mut maths = maths.into_iter();
                [a, b, c].map(|number| {
                    let math = maths.next().expect("three of them");
                    // One that is a number as written stays the prop's own
                    // value, saved as such: a drag gives a line written
                    // with no constant one (line.drag).
                    if matches!(number, Source::Leaf(_)) {
                        return number;
                    }
                    let number = wiring.hidden(number);
                    Source::computed(OpSpec::NumberOrMath, vec![number, math])
                })
            }
            _ => [a, b, c],
        };
        let [x1, y1, x2, y2] = ElemWiring::vector(
            [at.x1, at.y1, at.x2, at.y2],
            VecOp::LinePointsFromCoeffs,
            vec![at.coeffvar1, at.coeffvar2, at.coeff0],
        );
        // Each its math too, where a reference names them.
        let points = [
            (x1, false, false),
            (y1, false, true),
            (x2, true, false),
            (y2, true, true),
        ];
        let [x1, y1, x2, y2] = match points_named {
            false => points.map(|(number, ..)| number),
            true => {
                let numbers = wiring.hidden_vector(
                    VecOp::LinePointsFromCoeffs,
                    vec![at.coeffvar1, at.coeffvar2, at.coeff0],
                );
                let mut numbers = numbers.into_iter();
                points.map(|(_, second, y)| {
                    let of = LineMath::Point { second, y };
                    let math = wiring.hidden(Source::computed(
                        OpSpec::Sym(SymKind::LineMath { of, coeffs: true }),
                        vec![at.coeffvar1, at.coeffvar2, at.coeff0],
                    ));
                    let number = numbers.next().expect("four of them");
                    Wire::computed(OpSpec::NumberOrMath, vec![number, math])
                })
            }
        };
        let q = wiring.hidden(Source::computed(
            OpSpec::Div,
            vec![at.coeffvar1, at.coeffvar2],
        ));
        let equation = match held {
            // The equation it reads, which a write goes to.
            Some(held) => held,
            // From its coefficients, which keep the scale it was written
            // in; as written while they are those it was written with (a
            // reference's follow it), as the current core's is.
            None => {
                let [vx, vy] = [&vx, &vy].map(|name| ctx.symbol(name));
                let [vx, vy] = [vx, vy].map(|s| wiring.hidden(s));
                let [a0, b0, c0] = [a.clone(), b.clone(), c.clone()].map(|s| wiring.hidden(s));
                let written = wiring.hidden(match written {
                    Some(id) => Source::sym_expr(id, Post::None),
                    None => Source::constant(MISSING),
                });
                Wire::computed(
                    OpSpec::Sym(SymKind::LineEquation { coeffs: true }),
                    vec![
                        at.coeffvar1,
                        at.coeffvar2,
                        at.coeff0,
                        vx,
                        vy,
                        written,
                        a0,
                        b0,
                        c0,
                    ],
                )
            }
        };
        let xi = wiring.hidden(Source::computed(OpSpec::Div, vec![at.coeff0, at.coeffvar1]));
        let yi = wiring.hidden(Source::computed(OpSpec::Div, vec![at.coeff0, at.coeffvar2]));
        // Shown only, as the current core's: each reads the equation along
        // two paths, so a request could not land where it asks.
        let [slope, x_intercept, y_intercept] = [
            (OpSpec::NegSlope, q, "slope", LineMath::Slope),
            (OpSpec::Negate, xi, "xIntercept", LineMath::XIntercept),
            (OpSpec::Negate, yi, "yIntercept", LineMath::YIntercept),
        ]
        .map(|(op, from, name, of)| {
            let value = wiring.hidden(Source::computed(op, vec![from]));
            if !(may_be_math && ctx.names_part(name)) {
                return Wire::computed(OpSpec::Shown, vec![value]);
            }
            let number = wiring.hidden(Source::computed(OpSpec::Shown, vec![value]));
            let math = wiring.hidden(Source::computed(
                OpSpec::Sym(SymKind::LineMath { of, coeffs: true }),
                vec![at.coeffvar1, at.coeffvar2, at.coeff0],
            ));
            Wire::computed(OpSpec::NumberOrMath, vec![number, math])
        });
        wiring.set_public(
            Props {
                hide: Wire::absent(),
                x1,
                y1,
                x2,
                y2,
                slope,
                xIntercept: x_intercept,
                yIntercept: y_intercept,
                coeffvar1: a.into(),
                coeffvar2: b.into(),
                coeff0: c.into(),
                basedOnDirection: Wire::constant(0.0),
                equation,
                // Planned after (`plan_display`).
                labelPosition: Wire::absent(),
                label: Wire::absent(),
                labelIsName: Wire::absent(),
                applyStyleToLabel: Wire::absent(),
                maskLabel: Wire::absent(),
                numDimensions: Wire::absent(),
                draggable: Wire::absent(),
                displayDigits: Wire::absent(),
                displayDecimals: Wire::absent(),
                displaySmallAsZero: Wire::absent(),
                padZeros: Wire::absent(),
                avoidScientificNotation: Wire::absent(),
                displayBlanks: Wire::absent(),
                text: Wire::absent(),
                latex: Wire::absent(),
                inSpace: Wire::absent(),
            }
            .into_iter()
            .enumerate()
            // A type planned as this one without a label position of its
            // own (an equilibrium point) has its own props there; the echoes
            // (ADR 0124) are planned after, as display settings.
            // Its `hide` is planned after (`plan_display`), at the type's
            // own place for it, which a type planned as this one has
            // elsewhere.
            .filter(|&(i, _)| {
                i != Props::AT.hide
                    && (i != Props::AT.labelPosition
                        || component_type.prop_index("labelPosition") == Some(i))
                    && (i != Props::AT.label || component_type.prop_index("label") == Some(i))
                    && i < Props::AT.labelIsName
            })
            .map(|(_, w)| w)
            .chain(extra),
        );
        return Ok((wiring, None));
    }

    let first_default = ([param::ESS1X, param::ESS1Y], DEFAULT_FIRST_POINT);
    let second_default = ([param::ESS2X, param::ESS2Y], DEFAULT_SECOND_POINT);
    // First point: a through point or the essential default, which the
    // current core takes as (1, 0) for a two-point line and (0, 0) when a
    // slope or direction gives the second point.
    let direction_mode = through.len() < 2 && by_direction;
    let mut rise = None;
    let [x1, y1, x2, y2, based_on_direction] = if direction_mode {
        let [x1, y1] = Wire::point_or_default(through.first(), attr::through, 0, second_default);
        let dist = wiring.param(param::DIST, 1.0);
        // As high as its first point, unless its direction rises.
        let level = wiring.hidden(Source::constant(0.0));
        rise = Some(level);
        let [x2, y2] = if let Some(m) = attrs.slope.clone() {
            // A literal slope holds what a drag of the second point writes,
            // saved by the attribute (SAVING-2.1).
            let m = wiring.hidden_wire(Wire::scalar(m, GivenId::Attr(attr::slope, 0)));
            ElemWiring::vector(
                [at.x2, at.y2],
                VecOp::PolarSlope,
                vec![at.x1, at.y1, m, dist],
            )
        } else {
            let (given, perpendicular) = match (&attrs.parallelTo, &attrs.perpendicularTo) {
                (Some(p), _) => (p.clone(), false),
                (None, Some(p)) => (p.clone(), true),
                (None, None) => unreachable!("a direction attribute is given"),
            };
            let given = match given {
                PointAttr::OtherDims(xyz, error) => match <[Source; 3]>::try_from(xyz) {
                    Ok(xyz) => GivenPoint::Tuple3(xyz),
                    Err(_) => return Err(error),
                },
                given => given.point()?,
            };
            let third = third_of(ctx, &mut wiring, &given)?;
            let by = if perpendicular {
                attr::perpendicularTo
            } else {
                attr::parallelTo
            };
            let [ux, uy] = direction(ctx, given, by, &mut wiring)?;
            let in_space = component_type == ComponentType::Line
                && through.first().is_some_and(|p| p.z().is_some());
            match third {
                Some((uz, _)) if in_space && !perpendicular => {
                    // One unit along it, each coordinate a share.
                    let squares = [ux, uy, uz]
                        .map(|u| wiring.hidden(Source::computed(OpSpec::Mul, vec![u, u])));
                    let sum = (squares.into_iter())
                        .reduce(|a, b| wiring.hidden(Source::computed(OpSpec::Add, vec![a, b])))
                        .expect("three of them");
                    let length = wiring.hidden(Source::computed(OpSpec::Sqrt, vec![sum]));
                    let step = wiring.hidden(Source::computed(OpSpec::Div, vec![dist, length]));
                    let [dx, dy, dz] = [ux, uy, uz]
                        .map(|u| wiring.hidden(Source::computed(OpSpec::Mul, vec![u, step])));
                    rise = Some(dz);
                    // Shown only: its first point is what a drag moves.
                    [[at.x1, dx], [at.y1, dy]].map(|args| {
                        let sum = wiring.hidden(Source::computed(OpSpec::Add, args.to_vec()));
                        Wire::computed(OpSpec::Shown, vec![sum])
                    })
                }
                Some((_, None)) => {
                    return Err(Error::Unsupported(
                        "a line's direction in space, but for a `parallelTo` beside a `through` point of three coordinates"
                            .into(),
                    ));
                }
                third => {
                    // One a value gives has no direction in the plane while
                    // it has three coordinates: none of them is dropped.
                    let [ux, uy] = match third {
                        Some((_, Some(three))) => {
                            let one = wiring.hidden(Source::constant(1.0));
                            let planar =
                                wiring.hidden(Source::computed(OpSpec::Sub, vec![one, three]));
                            [ux, uy].map(|u| {
                                wiring
                                    .hidden(Source::vector(VecOp::Choose { n: 1 }, vec![planar, u]))
                            })
                        }
                        _ => [ux, uy],
                    };
                    ElemWiring::vector(
                        [at.x2, at.y2],
                        VecOp::PolarDirection { perpendicular },
                        vec![at.x1, at.y1, ux, uy, dist],
                    )
                }
            }
        };
        [x1, y1, x2, y2, Wire::constant(1.0)]
    } else {
        // The line's points are the through points (or essential
        // defaults) themselves; a whole-line drag is a point group.
        let (p, q) = (through.first(), through.get(1));
        let [x1, y1] = end_or_default(ctx, &mut wiring, p, attr::through, 0, first_default)?;
        let [x2, y2] = end_or_default(ctx, &mut wiring, q, attr::through, 1, second_default)?;
        [x1, y1, x2, y2, Wire::constant(0.0)]
    };
    // slope, intercepts and coefficients from the two points, as the
    // current core gives them: a = y1 - y2, b = x2 - x1,
    // c = -(a x1 + b y1) = x1 y2 - x2 y1. The slope is the
    // points' ratio even for a slope-based line, as in the current core
    // (NaN when the points coincide).
    let dy = wiring.hidden(Source::computed(OpSpec::Sub, vec![at.y2, at.y1]));
    let dx = wiring.hidden(Source::computed(OpSpec::Sub, vec![at.x2, at.x1]));
    let q = wiring.hidden(Source::computed(OpSpec::Div, vec![at.y1, at.slope]));
    let mx = wiring.hidden(Source::computed(OpSpec::Mul, vec![at.slope, at.x1]));
    let ax = wiring.hidden(Source::computed(OpSpec::Mul, vec![at.coeffvar1, at.x1]));
    let by = wiring.hidden(Source::computed(OpSpec::Mul, vec![at.coeffvar2, at.y1]));
    let xi = wiring.hidden(Source::computed(OpSpec::Sub, vec![at.x1, q]));
    let yi = wiring.hidden(Source::computed(OpSpec::Sub, vec![at.y1, mx]));
    let sum = wiring.hidden(Source::computed(OpSpec::Add, vec![ax, by]));
    let equation = equation_of(ctx, &mut wiring, &attrs);
    // Each of a line through a point with a symbol (`(a,b)`) is math, as
    // the current core's is, where the document names it.
    let mut or_math = |name: &str, of: LineMath, number: Source| {
        if !ctx.names_part(name) {
            return Wire::from(number);
        }
        let number = wiring.hidden(number);
        let points = vec![at.x1, at.y1, at.x2, at.y2];
        let math = Source::computed(OpSpec::Sym(SymKind::LineMath { of, coeffs: false }), points);
        let math = wiring.hidden(math);
        Wire::computed(OpSpec::NumberOrMath, vec![number, math])
    };
    let slope = Source::computed(OpSpec::Slope, vec![dy, dx]);
    let slope = or_math("slope", LineMath::Slope, slope);
    // Shown only, as in the current core: each reads the first
    // point along two paths (through the slope too), so a request
    // could not land where it asks (CORE-REQUESTS row 35).
    let x_intercept = Source::computed(OpSpec::Shown, vec![xi]);
    let x_intercept = or_math("xIntercept", LineMath::XIntercept, x_intercept);
    let y_intercept = Source::computed(OpSpec::Shown, vec![yi]);
    let y_intercept = or_math("yIntercept", LineMath::YIntercept, y_intercept);
    let a = Source::computed(OpSpec::Sub, vec![at.y1, at.y2]);
    let a = or_math("coeffvar1", LineMath::A, a);
    let b = or_math("coeffvar2", LineMath::B, Source::own(dx));
    let c = Source::computed(OpSpec::Negate, vec![sum]);
    let c = or_math("coeff0", LineMath::C, c);
    wiring.set_public(
        Props {
            hide: Wire::absent(),
            x1,
            y1,
            x2,
            y2,
            slope,
            xIntercept: x_intercept,
            yIntercept: y_intercept,
            coeffvar1: a,
            coeffvar2: b,
            coeff0: c,
            basedOnDirection: based_on_direction,
            equation,
            labelPosition: Wire::absent(),
            label: Wire::absent(),
            labelIsName: Wire::absent(),
            applyStyleToLabel: Wire::absent(),
            maskLabel: Wire::absent(),
            numDimensions: Wire::absent(),
            draggable: Wire::absent(),
            displayDigits: Wire::absent(),
            displayDecimals: Wire::absent(),
            displaySmallAsZero: Wire::absent(),
            padZeros: Wire::absent(),
            avoidScientificNotation: Wire::absent(),
            displayBlanks: Wire::absent(),
            text: Wire::absent(),
            latex: Wire::absent(),
            inSpace: Wire::absent(),
        }
        .into_iter()
        .enumerate()
        // A type planned as this one without a label position of its
        // own (an equilibrium point) has its own props there; the echoes
        // (ADR 0124) are planned after, as display settings.
        // Its `hide` is planned after (`plan_display`), at the type's own
        // place for it, which a type planned as this one has elsewhere.
        .filter(|&(i, _)| {
            i != Props::AT.hide
                && (i != Props::AT.labelPosition
                    || component_type.prop_index("labelPosition") == Some(i))
                && (i != Props::AT.label || component_type.prop_index("label") == Some(i))
                && i < Props::AT.labelIsName
        })
        .map(|(_, w)| w)
        .chain(extra),
    );
    Ok((wiring, rise))
}

/// The coordinates of end `k` of a line or a segment: of the point `p` that
/// `attr` gives, else `default`'s, state. One an iteration of a repeat gives is
/// the default's while there is no such iteration (LISTS-2.2, #5777).
pub(super) fn end_or_default(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    p: Option<&GivenPoint>,
    attr: Attr,
    k: usize,
    default: DefaultPoint,
) -> Result<[Wire; 2]> {
    let Some(GivenPoint::Iteration(r)) = p else {
        return Ok(Wire::point_or_default(p, attr, k, default));
    };
    let pick = pick_of_iteration(ctx, wiring, *r)?;
    let own = Wire::point_or_default(None, attr, k, default).map(|w| wiring.hidden_wire(w));
    let given = [0, 1].map(|j| wiring.hidden(Source::coord(*r, j)));
    Ok([0, 1].map(|j| or_given(pick, own[j], given[j]).into()))
}

/// 2 while the iteration whose point `r` names is there, else 1.
pub(super) fn pick_of_iteration(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    r: RefId,
) -> Result<Port> {
    // A point there has a number of coordinates, and nothing has none.
    // An entry of a list input is a blank while there are fewer (#5779).
    if ctx.ref_kind(r) == Some(ValueKind::Math) {
        let entry = wiring.hidden(Source::reference(r));
        let blank = OpSpec::Sym(SymKind::IsBlank { matrix: false });
        let blank = wiring.hidden(Source::computed(blank, vec![entry]));
        return Ok(wiring.hidden(Source::op(
            OpSpec::Sub,
            vec![Arg::Const(2.0), Arg::Own(blank)],
        )));
    }
    let dims = wiring.hidden(Source::reference(ctx.with_prop(r, "numDimensions")?));
    let there = wiring.hidden(Source::computed(OpSpec::Truthy, vec![dims]));
    Ok(wiring.hidden(Source::computed_k(OpSpec::Add, there, 1.0)))
}

/// `given` where `pick` ([`pick_of_iteration`]) is 2, else `own`.
pub(super) fn or_given(pick: Port, own: Port, given: Port) -> Source {
    Source::vector(VecOp::Choose { n: 2 }, vec![pick, own, given])
}

/// The third coordinate of the direction `p` gives a line, and, where a
/// value gives how many it has, whether it has one, 1 or 0; None for a
/// direction in the plane.
fn third_of(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    p: &GivenPoint,
) -> Result<Option<(Port, Option<Port>)>> {
    use super::polygon::live_third;
    let r = match p {
        GivenPoint::Tuple3([_, _, z]) => {
            return Ok(Some((wiring.hidden(z.clone()), None)));
        }
        GivenPoint::Ref(r) => *r,
        _ => return Ok(None),
    };
    if matches!(
        ctx.reference_type(r)?,
        Some(ComponentType::Line | ComponentType::LineSegment)
    ) {
        let ends = [ctx.with_prop(r, "point1")?, ctx.with_prop(r, "point2")?];
        let live = ctx.names_live_shape(ends[0]);
        let (Some(a), Some(b)) = (ctx.live_point(ends[0])?, ctx.live_point(ends[1])?) else {
            return Ok(None);
        };
        let [[za, three], [zb, _]] = [a, b].map(|third| live_third(wiring, third));
        let dz = wiring.hidden(Source::computed(OpSpec::Sub, vec![zb, za]));
        return Ok(Some((dz, live.then_some(three))));
    }
    if ctx.names_three(r) {
        let z = Source::reference(ctx.with_prop(r, "z")?);
        return Ok(Some((wiring.hidden(z), None)));
    }
    Ok(match ctx.live_point(r)? {
        Some(third) => {
            let [z, three] = live_third(wiring, third);
            Some((z, Some(three)))
        }
        None => None,
    })
}

/// Two hidden ports holding a direction: a point or tuple's coordinates,
/// or another line's or segment's `point2 - point1`.
fn direction(
    ctx: &mut PlanCtx<'_, '_>,
    p: GivenPoint,
    by: Attr,
    wiring: &mut ElemWiring,
) -> Result<[Port; 2]> {
    if let GivenPoint::Ref(r) = p
        && matches!(
            ctx.reference_type(r)?,
            Some(ComponentType::Line | ComponentType::LineSegment)
        )
    {
        let [x1, y1, x2, y2] = [
            ctx.reference_prop(r, "x1")?,
            ctx.reference_prop(r, "y1")?,
            ctx.reference_prop(r, "x2")?,
            ctx.reference_prop(r, "y2")?,
        ];
        let ux = wiring.hidden(Source::op(OpSpec::Sub, vec![x2, x1]));
        let uy = wiring.hidden(Source::op(OpSpec::Sub, vec![y2, y1]));
        return Ok([ux, uy]);
    }
    // A ray's direction (#5794), which a drag of the second point turns.
    if let GivenPoint::Ref(r) = p
        && ctx.reference_type(r)? == Some(ComponentType::Ray)
    {
        let [ux, uy] = [
            ctx.with_prop(r, "directionX")?,
            ctx.with_prop(r, "directionY")?,
        ]
        .map(|u| wiring.hidden(Source::reference(u)));
        return Ok([ux, uy]);
    }
    // A literal direction holds what a drag of the second point writes,
    // saved by the attribute (SAVING-2.1).
    Ok(wiring.hidden_point_of(&p, by, 0))
}

#[cfg(all(test, feature = "testing"))]
#[path = "line.spec.rs"]
mod spec;
