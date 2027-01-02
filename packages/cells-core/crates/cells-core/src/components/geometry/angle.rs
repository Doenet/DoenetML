//! `<angle>`: its definition and its planner. An angle is a measure, given
//! in radians or degrees, or the angle at the second of three points.
//!
//! A measure written as math text is an expression (`radians="pi/2"`,
//! `alpha`), simplified as the current core simplifies it (`degrees="60/2"`
//! is 30); one given by a reference is an expression when what it names
//! can be one (ADR 0043). The other unit is the engine's conversion of it,
//! simplified, and each unit's number evaluates its expression.

use crate::compile::api::*;
use crate::components::define::*;
use crate::components::operators::over_math::{self, Kind};
use crate::components::{ComponentType, OrRef};
use crate::dast::NodeId;
use crate::error::{Error, Result};
use crate::program::{Figure, Post, Reflex, SymKind, VecOp};
use std::f64::consts::PI;

component! {
    /// `<angle through="$A $B $C"/>`, `<angle radians="pi/4"/>`, `<angle
    /// degrees="45"/>` or `<angle>pi/4</angle>`: its measure in radians and
    /// in degrees, each a number, and an expression (`radiansExpr`,
    /// `degreesExpr`) when the measure is one. Shown in text as its
    /// measure; drawn in a graph as an arc at its vertex `(x2, y2)`, from
    /// the ray through its first point `(x1, y1)`, turning counterclockwise
    /// by its measure. Without `through` points the first point is `(1, 0)`
    /// and the vertex the origin, as in the current core.
    tags: ["angle"],
    flags: [copyable],
    text: Math(radiansExpr, radians),
    // An angle made from a value (REFERENCES-2.2): planned as one with
    // that measure written in it.
    extend_value: Children,
    default_prop: radians,
    props {
        radians: by_planner { rendered, expr_of: radiansExpr },
        degrees: by_planner { rendered, expr_of: degreesExpr },
        radiansExpr: by_planner { rendered, expr_of: radiansExpr },
        degreesExpr: by_planner { rendered, expr_of: degreesExpr },
        // Its three points, which the current core's has no name for.
        x1: by_planner { rendered, unnamed },
        y1: by_planner { rendered, unnamed },
        x2: by_planner { rendered, unnamed },
        y2: by_planner { rendered, unnamed },
        // The third point: the third `through` point, else the point a
        // unit from the vertex at the measure from the first ray, as the
        // current core has it. Drawn through by the PreFigure
        // conversion (CORE-REQUESTS row 220).
        x3: by_planner { rendered, unnamed },
        y3: by_planner { rendered, unnamed },
        // The radius of its arc, as given: math, kept as written as a
        // measure is (`radiusExpr` its expression), else 1; and whether a
        // right angle is drawn as a square, 0/1, else 1 (ADR 0107). Each
        // a given value a bound input may write, as the current core's.
        radius: by_planner { rendered, expr_of: radiusExpr },
        radiusExpr: by_planner { expr_of: radiusExpr },
        emphasizeRightAngle: by_planner { rendered, boolean },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        // Attributes read back as the current core shows them (ADR 0124).
        labelIsName: echo("false"),
        applyStyleToLabel: echo("false"),
        maskLabel: echo("false"),
        chooseReflexAngle: by_planner,
        inDegrees: echo("false"),
    }
    alternate_names {
        value: radians,
        angle: radians,
    }
    // How a renderer shows and draws it.
    presentation { inDegrees, fillOpacity, fillPatternOpacity, fillStyle, applyStyleToLabel, maskLabel }
    attributes {
        through: PlanarPoints,
        radians: Math,
        degrees: Math,
        chooseReflexAngle: ChoiceOrRef(&REFLEX),
        betweenLines: Entries,
        radius: Math,
        emphasizeRightAngle: Flag(true),
    }
    // A measure written as math: what a change wrote to it, and whether
    // one did (#5432).
    params { MEASURE, MEASURE_ENTERED }
    children: Math,
    planner: Plan(plan),
}

/// What `chooseReflexAngle` takes, the default first.
const REFLEX: [&str; 3] = ["never", "allowed", "always"];

/// What gives which of an angle's two measures it has: the word written,
/// or, where a reference gives it (ATTRIBUTES-1.2, #5428), its text and its
/// place among [`REFLEX`] from 1.
enum Chosen {
    Written(Reflex),
    Followed { place: Port },
}

/// [`Chosen`] of an angle's `chooseReflexAngle`, `given`, and its text.
fn chosen_reflex(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    given: Option<OrRef<&'static str>>,
) -> (Chosen, Wire) {
    const NAME: &str = "chooseReflexAngle";
    let p = match given {
        Some(OrRef::Ref(p)) => p,
        written => {
            let word = match written {
                Some(OrRef::Literal(word)) => word,
                _ => REFLEX[0],
            };
            let reflex = match word {
                "allowed" => Reflex::Allowed,
                "always" => Reflex::Always,
                _ => Reflex::Never,
            };
            let id = ctx.intern(word);
            let text = Wire::given_text(GivenId::Attr(attr::chooseReflexAngle, 0), id);
            return (Chosen::Written(reflex), text);
        }
    };
    ctx.info_if_reader_decides(
        NAME,
        crate::diagnostics::Meanwhile::Default(REFLEX[0]),
        "`chooseReflexAngle` is read from what a reader enters. While that is none of its words, it is `never`.",
    );
    let word = crate::components::values::math::word_of(ctx, wiring, NAME, p, &REFLEX);
    let word = wiring.hidden(word);
    let mut is = |k: usize| {
        let id = ctx.intern(REFLEX[k]);
        let one = wiring.hidden(Source::Leaf(Leaf::GivenText(Some(id))));
        let equals = OpSpec::Sym(SymKind::TextEquals {
            case_insensitive: false,
            matching: crate::program::TextMatch::Whole,
            blanks: true,
        });
        wiring.hidden(Source::computed(equals, vec![word, one]))
    };
    let (allowed, always) = (is(1), is(2));
    let always = wiring.hidden(Source::computed_k(OpSpec::Mul, always, 2.0));
    let place = wiring.hidden(Source::computed(OpSpec::Add, vec![allowed, always]));
    let place = wiring.hidden(Source::computed_k(OpSpec::Add, place, 1.0));
    (Chosen::Followed { place }, Wire::own(word))
}

/// A measure's expression, how it is kept, and whether it is written as
/// math rather than a reference.
type MeasureExpr = (ExprId, Kind, bool);

/// A measure written as `nodes`: its number, as a given leaf of `given`,
/// and, unless it is a number as written in radians, its expression and
/// what decides whether it is one: math text always is, and a reference is
/// one when what it names can be, and whether it is written as math, not
/// a reference. A number of degrees is an
/// expression, so the radians it converts to are a multiple of `pi`
/// (`degrees="90"` is `pi/2` radians), as the current core has them.
fn measure(
    ctx: &mut PlanCtx<'_, '_>,
    nodes: &[NodeId],
    given: GivenId,
    in_degrees: bool,
) -> Result<(Wire, Option<MeasureExpr>)> {
    let source = ctx.scalar_of(nodes)?;
    let mt = ctx.math_text(nodes)?;
    // `pi` is a number to the tokenizer: a measure of it is math text.
    let literal = |v: &f64| !in_degrees && *v != PI;
    let expr = match mt.tokens() {
        [Token::Num(v)] | [Token::Op('-'), Token::Num(v)] if literal(v) => None,
        // A reference in degrees is an expression too, a number of them
        // among them (`degrees="$d"` of a `<math>90</math>` is `pi/2`
        // radians), as the current core has it.
        // A text is read as math, as LaTeX where it is (a `<text isLatex>`,
        // VALUES-2.7, #4336), as a math written of it reads it.
        [Token::Cell(_)] if !names_a_text(ctx, &source) => ctx.operand_expr(&source).map(|id| {
            let kind = if in_degrees {
                Kind::Symbolic
            } else {
                Kind::ByOperands
            };
            (id, kind, false)
        }),
        _ => Some((ctx.sym_math(nodes, &mt)?, Kind::Symbolic, true)),
    };
    Ok((Wire::scalar(ctx.number_of_text(source), given), expr))
}

/// Whether `source` is one reference to a text.
fn names_a_text(ctx: &PlanCtx<'_, '_>, source: &Source) -> bool {
    matches!(source, Source::Flow(Flow::Alias(Arg::Ref(p, _)))
        if ctx.entry_kind(&ListEntry::Ref(*p)) == Some(ValueKind::Text))
}

/// Plans an angle from its `radians`, its `degrees`, its children (a
/// measure in radians), or its three `through` points; with fewer points
/// and no measure nothing gives its measure, which is a blank (VALUES-2.3).
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    let at = Props::PORTS;
    refuse_own_measure(ctx)?;
    // A measure read from what a reader enters can be blank, and a radius
    // no number, which leaves it a blank (a measure that is a symbol is
    // kept): an info at it, at load (DIAGNOSTICS-2.9, #5180).
    for (name, when, what) in [
        ("radians", "blank", "the angle's measure"),
        ("degrees", "blank", "the angle's measure"),
        ("radius", "no number", "its radius"),
    ] {
        // An entry of a list (`$l[$i]`) has its own.
        if ctx.attr_ref_written(name).is_some_and(|r| r.contains('[')) {
            continue;
        }
        ctx.info_if_reader_decides(
            name,
            crate::diagnostics::Meanwhile::Blank,
            &format!("`{name}` is read from what a reader enters: while that is {when}, {what} is a blank"),
        );
    }
    super::info_if_position_from_input(ctx, Some("through"));
    let attrs = Attrs::of(ctx.record());
    let mut wiring = ElemWiring::of(ComponentType::Angle);
    let (reflex, reflex_text) = chosen_reflex(ctx, &mut wiring, attrs.chooseReflexAngle);
    // An extend is its source's angle, placed by what it writes itself
    // (angle.extend, #5659): see [`Extending`].
    let extending = ctx.extended_whole().map(|(p, ty)| extending(ctx, p, ty));
    if extending.is_none() {
        warn_unused(
            ctx,
            attrs.through.len(),
            attrs.betweenLines.len(),
            attrs.children.is_some(),
        );
    }
    let mut attrs = attrs;
    let mut source_place = None;
    let mut source_radians = None;
    if let Some(e) = extending.as_ref() {
        // A third point or a second line written on it only places it:
        // the rest are ignored, with a warning at the attribute.
        let mut extra = |name: &str, count: usize, most: usize, what: &str| {
            if count > most {
                let mut args = crate::diagnostics::ignored(name, "extendPlaces");
                args.push(("used", most.to_string()));
                ctx.warn_at_attribute(
                    name,
                    crate::diagnostics::IGNORED,
                    &format!("Only the first {what} written in `{name}` {used}: an extend is its source's angle, which {they} only place{s}. The rest are ignored.",
                        used = if most == 1 { "is used" } else { "are used" },
                        they = if most == 1 { "it" } else { "they" },
                        s = if most == 1 { "s" } else { "" }),
                    &args,
                );
            }
        };
        if e.own_through {
            extra("through", attrs.through.len(), 2, "2 points");
            attrs.through.truncate(2);
            attrs.betweenLines.clear();
        } else if e.own_lines {
            extra("betweenLines", attrs.betweenLines.len(), 1, "line");
            attrs.through.clear();
            attrs.betweenLines.truncate(1);
        } else {
            attrs.through.clear();
            attrs.betweenLines.clear();
            source_place = e.place.clone().map(|place| place.map(|s| wiring.hidden(s)));
        }
        source_radians = e.radians.clone().map(|s| wiring.hidden(s));
    }
    // A measure written on a copy replaces its source's, whichever way
    // each is written: radians, degrees or content are one measure
    // (COPIES-1.9, COPIES-2.3, #5636).
    // Its own content is what gives a measure, not a `<label>`.
    let content = ctx.content_nodes_of(None);
    let own = [
        ctx.written_attr_nodes("radians").is_some(),
        ctx.written_attr_nodes("degrees").is_some(),
        (attrs.children.iter().flatten()).any(|n| content.contains(n)),
    ];
    if own.contains(&true) {
        if !own[0] {
            attrs.radians = None;
        }
        if !own[1] {
            attrs.degrees = None;
        }
        if !own[2] {
            attrs.children = None;
        }
    }
    // The points of a repeat whose count a value gives: its first three,
    // each blank while there are fewer, so no angle then (#5456).
    if let [GivenPoint::Ref(p)] = attrs.through[..]
        && ctx.ref_kind(p) != Some(ValueKind::Point)
        && let Some(points) = (1..=3)
            .map(|k| ctx.item_ref(p, k).map(GivenPoint::Ref))
            .collect()
    {
        if ctx.attr_points_may_be_none("through") {
            super::info_position_from_input(ctx, Some("through"));
        }
        attrs.through = points;
    }
    // Points written on a copy replace its source's lines, as lines do its
    // points, and three points or two lines, which give a measure, its
    // source's measure (angle.extend, #5684).
    if extending.is_none() && ctx.extends() {
        let points = written(ctx, "through");
        let lines = written(ctx, "betweenLines");
        if points && !lines {
            attrs.betweenLines.clear();
        }
        let measured =
            lines && attrs.betweenLines.len() >= 2 || points && !lines && attrs.through.len() >= 3;
        if measured && !own.contains(&true) {
            (attrs.radians, attrs.degrees, attrs.children) = (None, None, None);
        }
    }
    let lines = between_lines(ctx, &mut wiring, &attrs.betweenLines)?;
    // The first point and the vertex, when `through` gives them; the
    // vertex is the origin when it gives one point, as in the current core.
    let [x1, y1, x2, y2] = match attrs.through.as_slice() {
        _ if let Some(place) = source_place => place.map(Wire::own),
        _ if lines.is_some() => {
            let [x1, y1, x2, y2] = lines.as_ref().unwrap().points;
            [x1, y1, x2, y2].map(Wire::own)
        }
        [p1, v, ..] => {
            let [x1, y1] = Wire::point(p1, attr::through, 0);
            let [x2, y2] = Wire::point(v, attr::through, 1);
            [x1, y1, x2, y2]
        }
        [p1] => {
            let [x1, y1] = Wire::point(p1, attr::through, 0);
            [x1, y1, Wire::constant(0.0), Wire::constant(0.0)]
        }
        [] => [1.0, 0.0, 0.0, 0.0].map(Wire::constant),
    };
    // The third point, when `through` gives it, whatever gives the measure.
    let third = match attrs.through.as_slice() {
        _ if extending.is_some() => None,
        _ if lines.is_some() => lines.as_ref().unwrap().third,
        [_, _, p3, ..] => Some(wiring.hidden_point_of(p3, attr::through, 2)),
        _ => None,
    };
    // The measure's unit, its number and its expression; or a number in
    // radians.
    let (in_degrees, number, expr) = if let Some(r) = &attrs.radians {
        let (n, e) = measure(ctx, r, GivenId::Attr(attr::radians, 0), false)?;
        (false, n, e)
    } else if let Some(d) = &attrs.degrees {
        let (n, e) = measure(ctx, d, GivenId::Attr(attr::degrees, 0), true)?;
        (true, n, e)
    } else if let Some(nodes) = &attrs.children {
        let (n, e) = measure(ctx, nodes, GivenId::Children(0), false)?;
        (false, n, e)
    } else if let Some(radians) = source_radians {
        (false, Wire::own(radians), None)
    } else if let Some(p3) = third {
        if let (None, [first, vertex, other, ..]) = (&lines, &attrs.through[..]) {
            super::warn_if_one_place(ctx, "through", &[[first, vertex], [other, vertex]]);
        }
        let mut args = vec![at.x1, at.y1, at.x2, at.y2];
        args.extend(p3);
        let radians = match reflex {
            Chosen::Written(reflex) => {
                let [radians] = ElemWiring::vector([at.radians], VecOp::AngleAt { reflex }, args);
                radians
            }
            Chosen::Followed { place } => {
                let mut among = vec![place];
                for reflex in [Reflex::Never, Reflex::Allowed, Reflex::Always] {
                    among.extend(wiring.hidden_vector(VecOp::AngleAt { reflex }, args.clone()));
                }
                Source::vector(VecOp::Choose { n: 3 }, among).into()
            }
        };
        (false, radians, None)
    } else {
        // Nothing gives the measure: a blank (VALUES-2.3), where the
        // current core puts the missing third point a right angle from the
        // first ray.
        (
            false,
            Source::constant(crate::program::MISSING).into(),
            None,
        )
    };
    // One made from a value that measures no angle is missing
    // (REFERENCES-2.2, #4515).
    let made_from = ctx.made_from(attrs.children.as_deref().unwrap_or(&[]));
    if let Some(p) = made_from {
        info_no_measure(ctx, p);
    }
    let post = match made_from {
        Some(_) => Post::Measure,
        None => Post::Simplify,
    };
    // The other unit's expression: the engine's conversion, simplified.
    let other_unit = |t: &[String]| {
        if in_degrees {
            format!("pi {} / 180", t[0])
        } else {
            format!("180 {} / pi", t[0])
        }
    };
    let (own_expr, other_expr) = match expr {
        // Written as math: as written until a change is written to it in
        // either unit, then that, saved (ATTRIBUTES-2.1, #5432); the other
        // unit is solved for it.
        Some((id, kind, true)) if made_from.is_none() => {
            let entered =
                wiring.hidden_wire(Wire::given(GivenId::Param(param::MEASURE_ENTERED), 0.0));
            let followed = wiring.hidden(kind.expr(Some(id), post).source);
            let held = wiring.hidden_wire(Wire::given_math(GivenId::Param(param::MEASURE), None));
            let own = wiring.hidden(Source::vector(VecOp::Follow, vec![entered, followed, held]));
            let leaf = ctx.own_port_leaf(own);
            let other = ctx.operator_expr(&[leaf], other_unit);
            (Wire::own(own), kind.expr(Some(other), post))
        }
        Some((id, kind, _)) => {
            let other = ctx.operator_expr(&[id], other_unit);
            (kind.expr(Some(id), post), kind.expr(Some(other), post))
        }
        None => (Wire::absent(), Wire::absent()),
    };
    let (radians, degrees, radians_expr, degrees_expr) = if in_degrees {
        let to_radians = Source::computed_k(OpSpec::Mul, at.degrees, PI / 180.0).into();
        (
            over_math::value(&mut wiring, at.radiansExpr, to_radians),
            over_math::value(&mut wiring, at.degreesExpr, number),
            other_expr,
            own_expr,
        )
    } else {
        let to_degrees = Source::computed_k(OpSpec::Mul, at.radians, 180.0 / PI).into();
        (
            over_math::value(&mut wiring, at.radiansExpr, number),
            over_math::value(&mut wiring, at.degreesExpr, to_degrees),
            own_expr,
            other_expr,
        )
    };
    let [x3, y3] = third.map(|p| p.map(Wire::own)).unwrap_or_else(|| {
        ElemWiring::vector(
            [at.x3, at.y3],
            VecOp::Turn,
            vec![at.x1, at.y1, at.x2, at.y2, at.radians],
        )
    });
    // The arc's radius: as given, kept as written as a measure is.
    let (radius, radius_expr) = match &attrs.radius {
        // 1 while a conditional shows nothing (VALUES-1.7).
        Some(nodes)
            if let source @ Source::Flow(Flow::Alias(Arg::Ref(p, _))) = ctx.scalar_of(nodes)?
                && ctx.shows_nothing_at_times(p) =>
        {
            let radius = ctx.or_default(Some(source), Arg::Const(1.0));
            (radius.map_or_else(Wire::absent, Wire::from), Wire::absent())
        }
        Some(nodes) => {
            let (n, e) = measure(ctx, nodes, GivenId::Attr(attr::radius, 0), false)?;
            let expr = e.map_or_else(Wire::absent, |(id, kind, _)| {
                kind.expr(Some(id), Post::None)
            });
            (over_math::value(&mut wiring, at.radiusExpr, n), expr)
        }
        None => (Wire::given_by(attr::radius, 1.0), Wire::absent()),
    };
    let emphasize = Wire::scalar(
        attrs.emphasizeRightAngle,
        GivenId::Attr(attr::emphasizeRightAngle, 0),
    );
    wiring.set_planned(Planned {
        radius,
        radiusExpr: radius_expr,
        emphasizeRightAngle: emphasize,
        chooseReflexAngle: reflex_text,
        x3,
        y3,
        radians,
        degrees,
        radiansExpr: radians_expr,
        degreesExpr: degrees_expr,
        x1,
        y1,
        x2,
        y2,
    });
    Ok(wiring)
}

/// `doenet-i0053` at an angle made from `p`, a math or a text written as
/// what measures no angle (`(1,2)`): decided at the load (REFERENCES-2.2).
fn info_no_measure(ctx: &mut PlanCtx<'_, '_>, p: RefId) {
    let Some(text) = ctx.made_from_text(p) else {
        return;
    };
    let value = text.trim();
    if !has_entries(value) {
        return;
    }
    let tag = ComponentType::Angle.tag();
    let source = ctx.ref_written(p);
    let message = format!(
        "A `<{tag}>` can't be made from `{source}` while its value, {value}, isn't the measure of an angle, so it is missing until it is."
    );
    let args = [
        ("componentType", tag.to_string()),
        ("valueCheck", "measure".to_string()),
        ("value", value.to_string()),
        ("source", source),
        ("sourceType", "math".to_string()),
    ];
    ctx.info_at_attribute(None, "doenet-i0053", &message, &args);
}

/// Whether `text` is one value of entries or an interval, all of it in one
/// pair of brackets: `(1,2)`, `(1,2]`, `{1}`, not `(1,2)+(3,4)` or `(1)`.
fn has_entries(text: &str) -> bool {
    let (mut depth, mut commas) = (0, 0);
    let last = text.chars().count();
    for (i, c) in text.chars().enumerate() {
        match c {
            '(' | '[' | '{' | '⟨' => depth += 1,
            ')' | ']' | '}' | '⟩' => depth -= 1,
            ',' if depth == 1 => commas += 1,
            _ => {}
        }
        if depth == 0 && i + 1 < last {
            return false;
        }
    }
    commas > 0 || text.starts_with('{')
}

/// What an `extend` of an angle uses (angle.extend, #5659): its measure is
/// its source's, the source's own `radians` where that is an angle (one a
/// measure gives has it in the attributes the extend takes); and its place
/// is what it writes itself, one or two points of `through` or one line of
/// `betweenLines`, or, with neither, where its source is.
struct Extending {
    radians: Option<Source>,
    place: Option<[Source; 4]>,
    own_through: bool,
    own_lines: bool,
}

/// Whether attribute `name` is written on the element, and not empty: an
/// empty one is as if not written (angle.empty-attribute).
fn written(ctx: &PlanCtx<'_, '_>, name: &str) -> bool {
    ctx.written_attr_nodes(name)
        .is_some_and(|nodes| !nodes.is_empty())
        && ctx
            .written_attr_text(name)
            .is_none_or(|t| !t.trim().is_empty())
}

/// A warning at what an angle, not an extend, of `points` points and
/// `lines` lines doesn't use (angle.overspecified, DIAGNOSTICS-2.8, #4071):
/// points past the third; lines past the second (#5433); `degrees` beside `radians`; `through` beside
/// `betweenLines`; and the second side three points or two lines give,
/// beside a measure, which gives it instead; and `chooseReflexAngle`
/// beside a measure written, in an attribute or as its `content`.
fn warn_unused(ctx: &mut PlanCtx<'_, '_>, points: usize, lines: usize, content: bool) {
    use crate::diagnostics::{IGNORED, ignored, ignored_beside};
    let has_radians = written(ctx, "radians");
    let measure = if has_radians {
        Some("radians")
    } else if written(ctx, "degrees") {
        Some("degrees")
    } else {
        None
    };
    // A measure written is kept as it is: `chooseReflexAngle` beside it
    // does nothing (angle.reflex).
    if (measure.is_some() || content) && ctx.written_attr_nodes("chooseReflexAngle").is_some() {
        ctx.warn_at_attribute(
            "chooseReflexAngle",
            IGNORED,
            "The `chooseReflexAngle` attribute is ignored, because the angle's measure is written, which is kept as it is.",
            &ignored("chooseReflexAngle", "measureWritten"),
        );
    }
    // Its content is the measure an attribute gives (#5483).
    if let Some(measure) = measure
        && !ctx.content_nodes_of(None).is_empty()
    {
        ctx.warn_listing(
            None,
            crate::diagnostics::UNUSED,
            &format!(
                "The content of this `<angle>` isn't used, because `{measure}` gives its measure. Remove the content or `{measure}`."
            ),
            &[
                ("reason", "angleContent".to_string()),
                ("attribute", measure.to_string()),
            ],
            Vec::new(),
        );
    }
    if has_radians && written(ctx, "degrees") {
        ctx.warn_at_attribute(
            "degrees",
            IGNORED,
            "The `degrees` attribute is ignored, because `radians` takes its place.",
            &ignored_beside("degrees", "radians"),
        );
    }
    let has_lines = written(ctx, "betweenLines");
    let has_points = written(ctx, "through");
    if has_lines && lines > 2 {
        let mut args = ignored("betweenLines", "extra");
        args.push(("used", "2".to_string()));
        ctx.warn_at_attribute(
            "betweenLines",
            IGNORED,
            "Only the first 2 lines written in `betweenLines` are used. The rest are ignored.",
            &args,
        );
    }
    if has_lines && has_points {
        ctx.warn_at_attribute(
            "through",
            IGNORED,
            "The `through` attribute is ignored, because `betweenLines` takes its place.",
            &ignored_beside("through", "betweenLines"),
        );
    } else if has_points && points > 3 {
        let mut args = ignored("through", "extra");
        args.push(("used", "3".to_string()));
        ctx.warn_at_attribute(
            "through",
            IGNORED,
            "Only the first 3 points written in `through` are used. The rest are ignored.",
            &args,
        );
    }
    // The side a measure gives in place of the one the points or the lines
    // would (angle.partly-placed).
    let side = match (has_lines, has_points) {
        (true, _) if lines >= 2 => Some("betweenLines"),
        (false, true) if points >= 3 => Some("through"),
        _ => None,
    };
    if let (Some(name), Some(by)) = (side, measure) {
        let mut args = ignored(name, "measureGiven");
        args.push(("because", by.to_string()));
        ctx.warn_at_attribute(
            name,
            IGNORED,
            &format!("Only the first side `{name}` gives is used, because `{by}` gives the measure, which places the second. The rest is ignored."),
            &args,
        );
    }
}

/// An extend given a measure of its own, in `radians` or `degrees`: an error
/// at each, whatever its value, as its measure is its source's
/// (angle.extend, #5635).
fn refuse_own_measure(ctx: &PlanCtx<'_, '_>) -> Result<()> {
    let Some(referent) = ctx.extend_shown() else {
        return Ok(());
    };
    let mut errors: Vec<Error> = ["radians", "degrees"]
        .into_iter()
        .filter(|name| ctx.written_attr_nodes(name).is_some())
        .map(|name| Error::AtAttr {
            attr: name.to_string(),
            error: Box::new(Error::ExtendAttributeChangesContent {
                attribute: name.to_string(),
                referent: referent.clone(),
                tag: "angle".to_string(),
                source_is_list: None,
            }),
        })
        .collect();
    match errors.len() {
        0 => Ok(()),
        1 => Err(errors.remove(0)),
        _ => Err(Error::Several(errors)),
    }
}

/// [`Extending`] for an extend of `p`, of type `ty`, with a warning at what
/// it writes that it doesn't use (DIAGNOSTICS-2.8): a third point, a second
/// line, and `chooseReflexAngle`, as its source has chosen.
fn extending(ctx: &mut PlanCtx<'_, '_>, p: RefId, ty: Option<ComponentType>) -> Extending {
    use crate::diagnostics::{IGNORED, ignored};
    let written = written;
    if ctx.written_attr_nodes("chooseReflexAngle").is_some() {
        ctx.warn_at_attribute(
            "chooseReflexAngle",
            IGNORED,
            "The `chooseReflexAngle` attribute is ignored: an extend is its source's angle, as its source has chosen it. Write a `copy` for an angle of its own.",
            &ignored("chooseReflexAngle", "extendedAngle"),
        );
    }
    let own_through = written(ctx, "through");
    let own_lines = !own_through && written(ctx, "betweenLines");
    let mut out = Extending {
        radians: None,
        place: None,
        own_through,
        own_lines,
    };
    if ty == Some(ComponentType::Angle) {
        // Its points are no properties of it (angle.properties, #5471).
        let mut prop = |name: &'static str| {
            (ctx.with_prop(p, name).ok())
                .or_else(|| ctx.with_private_prop(p, ComponentType::Angle, name))
                .map(Source::reference)
        };
        if let (Some(r), Some(x1), Some(y1), Some(x2), Some(y2)) = (
            prop("radians"),
            prop("x1"),
            prop("y1"),
            prop("x2"),
            prop("y2"),
        ) {
            out.radians = Some(r);
            out.place = Some([x1, y1, x2, y2]);
        }
    }
    out
}

/// What `betweenLines` makes of an angle's points, as the current core
/// makes them: the first point and the vertex, and the third point when it
/// is given.
struct BetweenLines {
    points: [Port; 4],
    third: Option<[Port; 2]>,
}

/// The points `betweenLines` gives, None without it. Between two lines
/// the vertex is where they meet, and the first and third points are a
/// step along each line from it; along one line the vertex is its point
/// nearest the origin and the first point a unit along it, the measure
/// turning the third from it. Lines past the second are not used
/// ([`warn_unused`]).
fn between_lines(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    pieces: &[ListPiece],
) -> Result<Option<BetweenLines>> {
    if pieces.is_empty() {
        return Ok(None);
    }
    let lines = pieces
        .iter()
        .map(|piece| match piece {
            ListPiece::Reference(p) => {
                let ports = ["x1", "y1", "x2", "y2"]
                    .into_iter()
                    .map(|prop| Ok(wiring.hidden(Source::reference(ctx.with_prop(*p, prop)?))))
                    .collect::<Result<Vec<Port>>>()?;
                Ok([ports[0], ports[1], ports[2], ports[3]])
            }
            _ => Err(Error::Unsupported(
                "an angle's `betweenLines` that is not references to lines".into(),
            )),
        })
        .collect::<Result<Vec<[Port; 4]>>>()?;
    // A line's step from its first point to its second, from `at`.
    let step = |wiring: &mut ElemWiring, at: [Port; 2], [a1, a2, b1, b2]: [Port; 4]| -> [Port; 2] {
        let dx = wiring.hidden(Source::computed(OpSpec::Sub, vec![b1, a1]));
        let dy = wiring.hidden(Source::computed(OpSpec::Sub, vec![b2, a2]));
        [
            wiring.hidden(Source::computed(OpSpec::Add, vec![at[0], dx])),
            wiring.hidden(Source::computed(OpSpec::Add, vec![at[1], dy])),
        ]
    };
    Ok(Some(match lines.as_slice() {
        [line] => {
            // The point nearest the origin from the line's coefficients,
            // `-(a c, b c) / (a² + b²)`, as the current core's
            // `nearestPoint` computes it, so a line `y = 2x + 1` meets it
            // at (-0.4, 0.2) exactly (ADR 0083).
            let ListPiece::Reference(p) = &pieces[0] else {
                unreachable!("a line is a reference")
            };
            let [a, b, c] = ["coeffvar1", "coeffvar2", "coeff0"]
                .map(|prop| ctx.with_prop(*p, prop).map(Source::reference));
            let [a, b, c] = [wiring.hidden(a?), wiring.hidden(b?), wiring.hidden(c?)];
            let op = |wiring: &mut ElemWiring, op, args| wiring.hidden(Source::computed(op, args));
            let aa = op(wiring, OpSpec::Mul, vec![a, a]);
            let bb = op(wiring, OpSpec::Mul, vec![b, b]);
            let denom = op(wiring, OpSpec::Add, vec![aa, bb]);
            let ac = op(wiring, OpSpec::Mul, vec![a, c]);
            let bc = op(wiring, OpSpec::Mul, vec![b, c]);
            let x = op(wiring, OpSpec::Div, vec![ac, denom]);
            let y = op(wiring, OpSpec::Div, vec![bc, denom]);
            let v = [
                op(wiring, OpSpec::Negate, vec![x]),
                op(wiring, OpSpec::Negate, vec![y]),
            ];
            let toward = step(wiring, [v[0], v[1]], *line);
            // A unit from the vertex toward that step: the turn of nothing.
            let first = wiring.hidden_vector_args(
                VecOp::Turn,
                vec![
                    Arg::Own(toward[0]),
                    Arg::Own(toward[1]),
                    Arg::Own(v[0]),
                    Arg::Own(v[1]),
                    Arg::Const(0.0),
                ],
            );
            BetweenLines {
                points: [first[0], first[1], v[0], v[1]],
                third: None,
            }
        }
        [l1, l2, ..] => {
            let line = Figure::Line { segment: false };
            let mut args: Vec<Port> = l1.to_vec();
            args.extend(l2);
            let meet = wiring.hidden_vector(VecOp::Intersect { a: line, b: line }, args);
            let vertex = [meet[0], meet[1]];
            let first = step(wiring, vertex, *l1);
            let third = step(wiring, vertex, *l2);
            BetweenLines {
                points: [first[0], first[1], vertex[0], vertex[1]],
                third: Some(third),
            }
        }
        [] => unreachable!("there is a piece"),
    }))
}

#[cfg(all(test, feature = "testing"))]
#[path = "angle.spec.rs"]
mod spec;
