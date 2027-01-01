//! `<point>`: its definition and its planner. Its coordinates
//! come from `coords`, from `xs`, from `x` and `y`, or from `(a, b)`
//! children; its constraints apply to them in order (ADR 0080).

use crate::compile::api::*;
use crate::components::define::*;
use crate::components::{ComponentType, Flipped};
use crate::error::{Error, Result};
use crate::limits::MAX_POINT_DIMS;
use crate::program::constrain::code;
use crate::program::{SymKind, VecOp};
use crate::tick::snap::Shape;

component! {
    /// `<point>`. `coords` combines `x` and `y`.
    tags: ["point"],
    flags: [copyable, located],
    roles: [ListPoint],
    // Its coordinates, as many as it has (#2989).
    text: Coords(numDimensions, x, y, z, x4),
    extend_value: Point(props_of),
    default_prop: coords,
    props {
        x: by_planner { interactive, rendered },
        y: by_planner { interactive, rendered },
        // A boolean in the current core; here a 0/1 cell.
        hide: by_planner { rendered },
        // Whether any of its constraints applied (ADR 0080), a boolean
        // (#3320).
        constraintUsed: by_planner { boolean },
        // Whether a drag may move it (ADR 0070), 0/1.
        draggable: by_planner { rendered, boolean },
        // Where its label sits (ADR 0089).
        labelPosition: choice(crate::components::POINT_LABEL_POSITIONS) { rendered },
        // Its third coordinate, the blank for a point of fewer (#2989).
        z: by_planner { interactive, rendered },
        // How many coordinates it has, 1 to 3, fixed at the load (#2989):
        // what its `coords` reads, so always computed.
        numDimensions: by_planner { rendered },
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        // Its fourth coordinate, the blank for a point of fewer: given by
        // its content alone (#4315).
        x4: by_planner { interactive, rendered },
        // Whether it is drawn open, as an endpoint is: a row of a list of
        // points an `<endpoint>` gives (#5308); 0 for any other. Not a
        // property: drawn only, and sent only when 1, so a style's
        // unfilled marker still draws it.
        open: by_planner { rendered, private },
    }
    combined_props {
        // Its first `numDimensions` (`TextKind::Coords`).
        coords: [x, y, z, x4],
        // The same, as a list (#2989).
        xs: [x, y, z, x4],
    }
    // The current core's names of its coordinates.
    alternate_names {
        x1: x,
        x2: y,
        x3: z,
        // Its value is its coordinates (#4544).
        value: coords,
        // The current core's alias.
        numDimensionsForConstraints: numDimensions,
    }
    // How the renderer draws it.
    presentation { markerStyle, markerSize, markerFilled, applyStyleToLabel, maskLabel, showCoordsWhenDragging, hideOffGraphIndicator, addControls, controlOrder }
    // What gives its value besides its `(a, b)` content.
    value_attributes { coords, xs, x, y, z }
    sticky: Shape::Point,
    // A point constrained or attracted to a point is moved onto it: the
    // projection onto a line through it twice.
    constrain_target { ports: [x, y], shape: Point }
    attributes {
        coords: Point,
        x: Scalar,
        y: Scalar,
        hide: Flag(false),
        draggable: Flag(true),
        xs: Scalars,
        z: Scalar,
    }
    // A click or a focus changes nothing of it; a button may wait on one
    // (`triggerWhenObjectsClicked`, ADR 0042).
    actions { pointClicked: nothing [Click], pointFocused: nothing [Focus] }
    children: Math {
        constraints: [
            ConstrainTo,
            ConstrainToGrid,
            AttractTo,
            AttractToGrid,
            ConstrainToGraph,
            ConstrainToInterior,
            ConstrainToAngles,
            AttractToAngles,
            // regions-geometry group
            AttractToConstraint,
            ConstraintUnion,
        ],
    },
    planner: Plan(plan),
}

/// `pointClicked` and `pointFocused`, and any other click or focus (a
/// text's, a number's, a label's, an image's): no request; what waits on
/// it acts.
pub(crate) fn nothing(
    _view: &crate::document::ActionView<'_>,
    _args: &[f64],
) -> Vec<crate::tick::Request> {
    Vec::new()
}

/// The position of `x`: the point's first coordinate.
pub const X: usize = Props::AT.x;
/// The position of `y`: the point's second coordinate, right after `x`.
pub const Y: usize = Props::AT.y;
/// The position of `hide`: 1 when the point is hidden.
pub const HIDE: usize = Props::AT.hide;
// A sticky group reads a member's points as (x, y) pairs from the
// position its layout names (`sticky`, `document/sticky.rs`).
const _: () = assert!(Y == X + 1, "a point's y must follow its x");

/// A point's props from its two coordinates, as a `<math>` that is a pair
/// or a copy of a point's coordinates has them; `hide` is the default.
pub(crate) fn props_of(x: Source, y: Source) -> Vec<Source> {
    wiring_of(x, y).finish().0
}

/// A point's wiring from its two coordinates (`props_of`).
fn wiring_of(x: Source, y: Source) -> ElemWiring {
    let mut wiring = ElemWiring::of(ComponentType::Point);
    let hide = ComponentType::Point.prop_defs()[HIDE].default;
    wiring.set_planned(Planned {
        x: x.into(),
        y: y.into(),
        hide: Source::given(hide).into(),
        constraintUsed: Wire::constant(0.0),
        draggable: Wire::constant(1.0),
        z: Wire::missing(),
        numDimensions: Wire::constant(2.0),
        x4: Wire::missing(),
        open: Wire::constant(0.0),
    });
    wiring
}

/// Plans a point: coordinates from `coords`, from `xs`, or from `(a, b)`
/// children, each overridden by `x` or `y`; its constraints, applied in
/// order, make what it shows of them (ADR 0080).
/// Whether content `nodes` of a `component_type` (a point, a vector) is
/// one reference to a component with no value it reads (a `<line>`, an
/// `<atom>`): a type mix, warned at the reference, which the caller makes
/// the blank (#3263).
pub(super) fn warn_valueless_content(
    ctx: &mut PlanCtx<'_, '_>,
    component_type: ComponentType,
    nodes: &[crate::dast::NodeId],
) -> Result<bool> {
    let Some((toks, _)) = ctx.math_tokens(nodes).ok() else {
        return Ok(false);
    };
    let [Token::Cell(p)] = toks[..] else {
        return Ok(false);
    };
    // A boolean, which the math text warned of and made a blank (#4541).
    if ctx.is_nothing(p) {
        return Ok(true);
    }
    let Some(ty) = ctx
        .reference_type(p)?
        .filter(|&ty| crate::components::values::boolean::valueless_but_in_math(ty))
    else {
        return Ok(false);
    };
    let shown = ctx.ref_shown(p);
    ctx.type_mix(
        Some(p),
        &format!(
            "{shown} is a <{}>, which has no value a <{}> can read. To read one of its properties, name it, as {shown}.prop",
            ty.tag(),
            component_type.tag()
        ),
    );
    Ok(true)
}

pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    // A position read from what a reader enters (DIAGNOSTICS-2.9, #5180),
    // unless a `<constrainTo>` places it: a blank coordinate is then where
    // the point is on what it is constrained to (function.md).
    // Most points read no input: only then are the attributes looked at.
    let reading: Vec<Option<&str>> = [Some("coords"), Some("x"), Some("y"), Some("z"), None]
        .into_iter()
        .filter(|&a| ctx.position_reads_an_input(a))
        .collect();
    if !reading.is_empty() {
        let attrs = Attrs::of(ctx.record());
        // Only a function's graph places a blank coordinate (its `x` is
        // where it is on it); a region, a shape, leaves it blank.
        let placed = attrs.constraints.iter().any(|c| {
            c.component_type == ComponentType::ConstrainTo && {
                let children = super::constrain_to::Attrs::of(&c.record).children;
                match targets(ctx, &children, c.component_type.tag()) {
                    Ok(Targets { fixed, cases: None }) => fixed.into_iter().all(|p| {
                        matches!(
                            ctx.constrain_target(p),
                            Ok(ConstrainTarget::Graph { .. }) | Err(_)
                        )
                    }),
                    _ => true,
                }
            }
        });
        // Where `x` and `y` are written they place it: `coords` or the
        // content gives no coordinate it is drawn by (values.md). A
        // `coords` they override entirely now is an info at it instead,
        // since a value that can change decides it (point.attribute-order,
        // DIAGNOSTICS-2.2).
        let xy_written = attrs.x.is_some() && attrs.y.is_some();
        let overridden = |attr: Option<&str>| xy_written && matches!(attr, Some("coords") | None);
        if xy_written && !placed && reading.contains(&Some("coords")) {
            let tag = ctx.component_type().tag();
            ctx.info_at_attribute(
                Some("coords"),
                "cells-coords-overridden-now",
                &format!(
                    "`x` and `y` give every coordinate of this `<{tag}>` now, so `coords`, which is read from what a reader enters, isn't used unless it gives more coordinates."
                ),
                &[
                    ("attribute", "coords".to_string()),
                    ("componentType", tag.to_string()),
                ],
            );
        }
        for attr in reading.into_iter().filter(|&a| !placed && !overridden(a)) {
            // A coordinate read whole from a slider that gives only
            // numbers is always one.
            let source = match attr {
                Some("x") => attrs.x.as_ref(),
                Some("y") => attrs.y.as_ref(),
                Some("z") => attrs.z.as_ref(),
                _ => None,
            };
            let always_a_number = source.is_some_and(|s| {
                ctx.input_read_by(s).is_some()
                    && ctx.input_may_leave_invalid(s, f64::is_finite).is_none()
            });
            if !always_a_number {
                super::info_position_from_input(ctx, attr);
            }
        }
    }

    warn_xs_unused(ctx, "coords");
    plan_as(ctx, ComponentType::Point, Vec::new())
}

/// A warning at an `xs` written on the element that isn't used
/// (DIAGNOSTICS-2.8, `cells-attribute-ignored`, #4071): `whole`
/// (a point's `coords`, a vector's `displacement`) written too, which
/// takes its place whichever is written first; or `x`, `y` and `z` written
/// for every coordinate it lists (point.attribute-order).
pub(super) fn warn_xs_unused(ctx: &mut PlanCtx<'_, '_>, whole: &str) {
    let has_xs = ctx.written_attr_nodes("xs").is_some();
    let has_whole = ctx.written_attr_nodes(whole).is_some();
    if has_xs && has_whole {
        ctx.warn_at_attribute(
            "xs",
            crate::diagnostics::IGNORED,
            &format!("The `xs` attribute is ignored, because `{whole}` takes its place."),
            &crate::diagnostics::ignored_beside("xs", whole),
        );
    }
    // The one of the two used, written as text: how many coordinates it
    // lists, `xs` by spaces, `coords` as a tuple.
    let (name, count) = if has_whole {
        let count = ctx.written_attr_text(whole).and_then(|t| tuple_count(&t));
        (whole, count)
    } else if has_xs {
        let count = ctx
            .written_attr_text("xs")
            .map(|t| t.split_whitespace().count());
        ("xs", count)
    } else {
        return;
    };
    let Some(count) = count else {
        return;
    };
    let written = ["x", "y", "z"].map(|a| ctx.written_attr_nodes(a).map(|_| ()));
    if count == 0 || count > 3 || !written[..count].iter().all(Option::is_some) {
        return;
    }
    let names = written_coordinates(&written);
    let attributes = match &names[..] {
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
        [] => String::new(),
    };
    ctx.warn_listing_at_attribute(
        name,
        crate::diagnostics::IGNORED,
        &format!(
            "The `{name}` attribute is ignored, because {attributes} give every coordinate it lists."
        ),
        &crate::diagnostics::ignored(name, "coordinates"),
        vec![(
            "attributes",
            names.into_iter().map(str::to_string).collect(),
        )],
    );
}

/// How many entries a tuple written as text has (`(1,2)` two, `⟨1,2,3⟩`
/// three), by its commas outside inner brackets; None for text that is no
/// tuple in brackets.
fn tuple_count(text: &str) -> Option<usize> {
    let inner = text
        .trim()
        .strip_prefix(['(', '⟨'])?
        .strip_suffix([')', '⟩'])?;
    let mut depth = 0i32;
    let mut count = 1;
    for c in inner.chars() {
        match c {
            '(' | '[' | '{' | '⟨' => depth += 1,
            ')' | ']' | '}' | '⟩' => depth -= 1,
            ',' if depth == 0 => count += 1,
            _ => {}
        }
        if depth < 0 {
            return None;
        }
    }
    (depth == 0 && !inner.trim().is_empty()).then_some(count)
}

/// Plans an element of `component_type`, whose table starts as a point's
/// and whose attributes and children start as a point's declare them (an
/// `<equilibriumPoint>`, an `<endpoint>`), as a point; `extra` plans the
/// props its table has after a point's.
pub(super) fn plan_as(
    ctx: &mut PlanCtx<'_, '_>,
    component_type: ComponentType,
    // A Vec, not a generic, so one copy serves every caller.
    extra: Vec<Wire>,
) -> Result<ElemWiring> {
    let mut wiring = ElemWiring::of(component_type);
    let attrs = Attrs::of(ctx.record());
    // An endpoint, planned as this one, has two coordinates (#2989), its
    // `z` the blank its planner gives it.
    let any_dims = matches!(
        component_type,
        ComponentType::Point | ComponentType::EquilibriumPoint
    );
    // What gives every coordinate, as the current core reads them:
    // `coords`, else `xs`, else the content, which a copy then shares;
    // `x`, `y` and `z` override each. A point has as many coordinates as
    // that gives, one to three (#2989), and at least as many as the last
    // of `x`, `y` and `z` given; two when nothing gives them.
    let children_leaf = |j: usize| GivenId::Children(j as u32);
    let (has_coords, has_xs) = (attrs.coords.is_some(), !attrs.xs.is_empty());
    // Coordinates (`coords`, else the content) that are one reference to a
    // math input's value: the point's
    // dimension is the value's as the document runs (1 while it is blank,
    // so the point shows its one coordinate, the blank), and its third
    // coordinate the value's third entry (#2989).
    let lone = match (&attrs.coords, &attrs.children) {
        (Some(PointAttr::Point(GivenPoint::Ref(p))), _) => Some(*p),
        (None, Some(nodes)) if !has_xs => match ctx.math_tokens(nodes).ok() {
            Some((toks, _)) => match toks[..] {
                [Token::Cell(p)] => Some(p),
                _ => None,
            },
            None => None,
        },
        _ => None,
    };
    let lone = lone.map(|p| super::case_shown(ctx, p));
    let follows = match lone {
        Some(p)
            if any_dims
                && ctx.ref_kind(p) == Some(ValueKind::Math)
                && !super::names_one_number(ctx, p)
                && (matches!(
                    ctx.reference_type(p)?,
                    Some(ComponentType::MathInput | ComponentType::MathChoiceInput)
                ) || ctx.names_live_math(p)
                    || ctx.names_a_listed_tuple(p)
                    || (ctx.reference_type(p)?.is_none()
                        && ctx.referent_dims(p, component_type).is_none())) =>
        {
            Some(p)
        }
        _ => None,
    };
    // A math written as a tuple, whole: the point has as many coordinates
    // as it is given (INTERACTION-1.6, #3444).
    let held = lone
        .filter(|_| any_dims && follows.is_none())
        .and_then(|p| ctx.held_tuple(p));
    let follows = follows.or(held);
    if let Some(p) = lone {
        let attribute = attrs.coords.as_ref().map(|_| "coords");
        referent_not_coordinates(ctx, component_type, attribute, p)?;
    }
    // Coordinates with a list among them whose count follows a value
    // (`($s, 7)`, #4315): as many as the math they make has in the tick.
    let live = match (&attrs.coords, &attrs.children) {
        (None, Some(nodes)) if any_dims && !has_xs => ctx.live_coords(nodes, &mut wiring)?,
        _ => None,
    };
    let (mut live, live_expr) = live.map_or((None, None), |(c, e)| (Some(c), Some(e)));
    // Made from a value (`extend="$mi"`), missing while that is no tuple.
    let made_from = follows
        .filter(|_| (attrs.children.as_deref()).is_some_and(|n| ctx.made_from(n).is_some()))
        .and_then(|p| ctx.first_of_tuple(p));
    let is_made_from = made_from.is_some();
    if is_made_from && !has_coords && !has_xs {
        info_no_tuple(ctx, component_type);
    }
    // Content that isn't coordinates (`[5,6]`) is said once, by its
    // `doenet-i0053`: no warning that attributes override it (#4853).
    let mut not_coords = false;
    // The maths arithmetic in the content reads as pairs.
    let mut summed = Vec::new();
    let base: Option<Vec<Wire>> = if let Some(p) = held {
        Some(vec![Source::coord(p, 0).into(), Source::coord(p, 1).into()])
    } else if let Some(coords) = attrs.coords {
        match coords {
            PointAttr::OtherDims(coords, _) if any_dims => Some(given_coords(coords, |j| {
                GivenId::Attr(attr::coords, j as u32)
            })),
            // A math of one number (`coords="$c"`): one coordinate.
            PointAttr::Point(GivenPoint::Ref(p)) if any_dims && super::names_one_number(ctx, p) => {
                Some(given_coords(vec![Source::reference(p)], |j| {
                    GivenId::Attr(attr::coords, j as u32)
                }))
            }
            coords => {
                let p = coords.point()?;
                // A list in place of coordinates is one blank coordinate.
                match &p {
                    GivenPoint::Tuple([blank, _]) if any_dims && blank.is_blank_constant() => {
                        Some(vec![Wire::missing()])
                    }
                    _ => Some(Wire::point(&p, attr::coords, 0).into()),
                }
            }
        }
    } else if !attrs.xs.is_empty() {
        let xs = ctx.coords_of_items(attrs.xs)?;
        let n = xs.len();
        if n > if any_dims { MAX_POINT_DIMS } else { 2 } || (!any_dims && n != 2) {
            return Err(Error::Unsupported(format!("a point with {n} coordinates")));
        }
        Some(given_coords(xs, |j| GivenId::Attr(attr::xs, j as u32)))
    } else if let Some(nodes) = &attrs.children
        && let Some(p) = ctx.made_from(nodes)
        && ctx.ref_kind(p) == Some(ValueKind::Number)
    {
        // Made from a number, which is no tuple: missing, with an info
        // (REFERENCES-1.1, #3444, #4480).
        info_made_from_number(ctx, component_type, p);
        Some(vec![Wire::missing()])
    } else if let Some(nodes) = &attrs.children
        && warn_valueless_content(ctx, component_type, nodes)?
    {
        Some(vec![Wire::missing()])
    } else if let Some((kind, suggestion, text)) = attrs
        .children
        .as_ref()
        .and_then(|nodes| ctx.written_text(nodes))
        .and_then(|text| not_coordinates(&text).map(|(k, s)| (k, s, text)))
    {
        // Content that isn't coordinates (`[5,6]`): one coordinate, the
        // blank, with `doenet-i0053` (#3327).
        // Said at the source, not again at a copy of it (#4855).
        if attrs
            .children
            .as_deref()
            .is_some_and(|n| ctx.writes_these(n))
        {
            warn_not_coordinates(ctx, component_type, None, &text, kind, suggestion);
        }
        not_coords = true;
        Some(vec![Wire::missing()])
    } else if let (Some(x), Some(p)) = (made_from, follows) {
        Some(vec![x.into(), Source::coord(p, 1).into()])
    } else if let Some([x, y, ..]) = &live {
        Some(vec![x.clone().into(), y.clone().into()])
    } else if let Some(p) =
        follows.filter(|&p| ctx.names_a_listed_tuple(p) || ctx.names_live_math(p))
    {
        Some(vec![Source::coord(p, 0).into(), Source::coord(p, 1).into()])
    } else if let Some(nodes) = &attrs.children {
        // One reference to a point (or a `<point>` written there) of one
        // or three coordinates, fixed at the load: those (#2989); a
        // coordinate it doesn't give, the point's own.
        // So is a `<math>` or a `<coords>` of one number: one coordinate,
        // the math.
        let other = match lone {
            Some(p) if any_dims && ctx.ref_kind(p) == Some(ValueKind::Point) => {
                match ctx.referent_dims(p, component_type) {
                    Some(n @ (1 | 3 | 4)) => Some((p, n)),
                    _ => None,
                }
            }
            Some(p) if any_dims && super::names_one_number(ctx, p) => Some((p, 0)),
            // A number, written there or named whole: one coordinate, the
            // number, as on the tag written alone (COPIES-1.10, #4969).
            Some(p)
                if any_dims
                    && ctx.ref_kind(p) == Some(ValueKind::Number)
                    && ctx.ref_prop_name(p).is_none() =>
            {
                Some((p, 0))
            }
            _ => None,
        };
        let coords: Vec<Source> = if let Some((p, 0)) = other {
            vec![Source::reference(p)]
        } else if let Some((p, n)) = other {
            let mut out = Vec::with_capacity(n);
            for name in &["x", "y", "z", "x4"][..n] {
                out.push(Source::reference(ctx.with_prop(p, name)?));
            }
            out
        } else if any_dims {
            let (coords, pairs) = ctx.coords(nodes)?;
            summed = pairs;
            ctx.warn_of_missing_operand(nodes);
            coords
        } else {
            ctx.tuple(nodes)?.into()
        };
        let coords = coords
            .into_iter()
            .map(|c| as_coordinate(ctx, &mut wiring, c))
            .collect();
        Some(given_coords(coords, children_leaf))
    } else {
        None
    };
    let attrs_y_z = (attrs.y.is_some(), attrs.z.is_some());
    let overrides = [attrs.x, attrs.y, attrs.z];
    let last_given = overrides
        .iter()
        .rposition(Option::is_some)
        .map_or(0, |j| j + 1);
    let n = match &base {
        Some(b) => b.len().max(last_given),
        None => last_given.max(2),
    };
    // Content its attributes give every coordinate of isn't used: a
    // warning at the point (VALUES-2.6, `doenet-w0202`).
    // Read as the element writes them: an extend's own, not its referent's.
    let one_coordinate = follows.is_some_and(|p| input_starts_one_coordinate(ctx, p));
    let writes = |name: &str| ctx.written_attr_nodes(name).is_some();
    if !not_coords
        && attrs.children.as_ref().is_some_and(|n| !n.is_empty())
        && !ctx.content_nodes_of(None).is_empty()
    {
        let tag = component_type.tag();
        // Content that is a math input's value, which starts as one
        // coordinate: an info where `x` overrides that (VALUES-2.6,
        // DIAGNOSTICS-2.2, #4608), said at the load and kept (ADR 0013).
        let content_dims = if has_coords || has_xs {
            2
        } else if one_coordinate {
            1
        } else {
            base.as_ref().map_or(2, Vec::len)
        };
        // A fourth coordinate no attribute names (#4315).
        let overridden = content_dims <= overrides.len()
            && overrides[..content_dims].iter().all(Option::is_some);
        let unused = if writes("coords") {
            Some((
                "coords",
                format!(
                    "`coords` gives every coordinate of this `<{tag}>`, so its content isn't used. Remove the content or `coords`."
                ),
            ))
        } else if has_xs {
            Some((
                "xs",
                format!(
                    "`xs` gives every coordinate of this `<{tag}>`, so its content isn't used. Remove the content or `xs`."
                ),
            ))
        } else if overridden {
            // Every coordinate attribute written, as the current core
            // names them: `x` and `z` of `<point x="3" z="7">5</point>`
            // (#4853).
            let names = written_coordinates(&overrides);
            let attributes = match &names[..] {
                [one] => one.to_string(),
                [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
                [] => String::new(),
            };
            Some((
                "coordinates",
                format!(
                    "Every coordinate the content of this `<{tag}>` would give is given by {attributes}, so its content isn't used. Remove the content or {attributes}."
                ),
            ))
        } else {
            None
        };
        if let Some((reason, message)) = unused {
            let args = [
                ("componentType", tag.to_string()),
                ("reason", reason.to_string()),
            ];
            // The attributes go as a list, which the caller joins and
            // counts (`attributesCount`) in its own language.
            let mut lists = Vec::new();
            if reason == "coordinates" {
                let names = written_coordinates(&overrides).into_iter();
                lists.push(("attributes", names.map(str::to_string).collect()));
            }
            if reason == "coordinates" {
                ctx.report_unused_content("doenet-w0202", &message, &args, lists);
            } else {
                ctx.warn_listing(None, "doenet-w0202", &message, &args, lists);
            }
        }
    }
    // A coordinate nothing gives is the element's own state at 0; one past
    // the point's dimension is the blank.
    let mut base = base.unwrap_or_default().into_iter();
    let names = [attr::x, attr::y, attr::z];
    let mut coord = |j: usize, source: Option<Source>| -> Wire {
        let from_base = base.next();
        if j >= n {
            return Wire::missing();
        }
        // The fourth, which no attribute names, only its content gives
        // (#4315).
        let Some(&name) = names.get(j) else {
            return from_base.unwrap_or_else(Wire::missing);
        };
        Wire::attr(name, source)
            .or(from_base)
            .unwrap_or_else(|| Wire::given_by(name, 0.0))
    };
    let overrides_given = overrides.each_ref().map(Option::is_some);
    // Coordinates that are one reference to a point: its dimension, and its
    // third coordinate (#2989).
    if let Some(p) = lone.filter(|_| any_dims && follows.is_none() && n == last_given.max(2))
        && ctx.ref_kind(p) == Some(ValueKind::Point)
    {
        let z_given = overrides_given[2];
        ctx.follow_dims(
            p,
            Follow::Point {
                last_given,
                z_given,
            },
        );
    }
    let [ox, oy, oz] = overrides.map(|o| o.map(|o| as_coordinate(ctx, &mut wiring, o)));
    let (x, y, z) = (coord(0, ox), coord(1, oy), coord(2, oz));
    // `z` written over content whose size a value decides: a `y` the
    // value doesn't give is 0, as one nothing gives is, not the blank
    // (`<point x="3" z="7">$m</point>` while `$m` is `5`: (3, 0, 7), #4608).
    let y = if (follows.is_some() || live.is_some()) && attrs_y_z == (false, true) {
        let held = wiring.hidden_wire(y);
        Source::op(OpSpec::BlankTo, vec![Arg::Own(held), Arg::Const(0.0)]).into()
    } else {
        y
    };
    let mut x4 = coord(3, None);
    let (z, num_dimensions) = match follows {
        Some(p) => {
            // At least as many as the last of `x`, `y` and `z` given; and
            // while the content is wholly blank, the blank, unless they
            // give every coordinate (VALUES-1.2, #3444).
            let held = wiring.hidden(Source::dims(p));
            let dims = wiring.hidden(Source::computed_k(OpSpec::Max, held, last_given as f64));
            let num_dimensions = match ctx.operand_expr(&Source::reference(p)) {
                Some(id) => {
                    let expr = wiring.hidden(Source::Flow(Flow::MathHandle(
                        id,
                        crate::program::Post::None,
                    )));
                    let blank = wiring.hidden(Source::computed(
                        OpSpec::Sym(SymKind::IsBlank { matrix: false }),
                        vec![expr],
                    ));
                    let shown = wiring.hidden(match is_made_from {
                        true => Source::op(OpSpec::Lt, vec![Arg::Const(1.0), Arg::Own(held)]),
                        false => Source::computed(OpSpec::Not, vec![blank]),
                    });
                    let kept = wiring.hidden(Source::computed(OpSpec::Mul, vec![shown, dims]));
                    let every = last_given.max(2);
                    let given = (0..every).all(|j| overrides_given[j]);
                    let fallback = if given {
                        every as f64
                    } else {
                        crate::program::MISSING
                    };
                    Source::op(OpSpec::ZeroTo, vec![Arg::Own(kept), Arg::Const(fallback)]).into()
                }
                None => Wire::own(dims),
            };
            let z = if overrides_given[2] {
                // Read all the same: a triple is read at its three.
                wiring.hidden(Source::coord(p, 2));
                z
            } else {
                Wire::from(Source::coord(p, 2))
            };
            x4 = Wire::from(Source::coord(p, 3));
            (z, num_dimensions)
        }
        None => match (live.take(), live_expr) {
            (Some([_, _, third, fourth]), Some(expr)) => {
                let dims = wiring.hidden(Source::computed(OpSpec::Sym(SymKind::Count), vec![expr]));
                let num_dimensions = Source::computed_k(OpSpec::Max, dims, last_given as f64);
                let z = if overrides_given[2] { z } else { third.into() };
                x4 = fourth.into();
                (z, num_dimensions.into())
            }
            _ => (z, Wire::constant(n as f64)),
        },
    };
    // One made whole from what is no point written with coordinates (a
    // list's entry, a choice's value, a spreadsheet's place) has none, and
    // is the blank, while that has none (VALUES-1.3, #4592).
    let num_dimensions = match lone {
        Some(p)
            if any_dims
                && follows.is_none()
                && live_expr.is_none()
                && (n, last_given) == (2, 0)
                && ctx.may_have_no_coords(p) =>
        {
            let coords = vec![Props::PORTS.x, Props::PORTS.y];
            let either = wiring.hidden(Source::computed(OpSpec::BlankTo, coords));
            Source::computed_k(OpSpec::BlankWith, either, 2.0).into()
        }
        _ => num_dimensions,
    };
    // Content that is arithmetic over a math a value gives (`(1,2)+$i`):
    // the blank while that math is no pair (VALUES-2.3, #5868).
    let num_dimensions = if summed.is_empty() || last_given > 0 {
        num_dimensions
    } else {
        let mut all = wiring.hidden(Source::constant(1.0));
        for p in summed {
            let dims = wiring.hidden(Source::dims(p));
            let pair = wiring.hidden(Source::computed_k(OpSpec::Eq, dims, 2.0));
            all = wiring.hidden(Source::computed(OpSpec::Mul, vec![all, pair]));
        }
        let count = wiring.hidden(Source::computed_k(OpSpec::Mul, all, 2.0));
        Source::computed_k(OpSpec::ZeroTo, count, crate::program::MISSING).into()
    };
    // `hide` is a 0/1 cell: a bare or literal flag, or a bound cell; a
    // copy inherits the original's.
    // Or a condition (`hide="not $b"`, ATTRIBUTES-1.3).
    let hide = match ctx.condition_attr_nodes("hide") {
        Some(nodes) => Wire::own(ctx.condition(&nodes, &mut wiring)?),
        None => Wire::scalar(attrs.hide, GivenId::Attr(attr::hide, 0)),
    };
    let draggable = Wire::scalar(
        ctx.draggable(attrs.draggable)?,
        GivenId::Attr(attr::draggable, 0),
    );
    // Constraints sit directly under the point, the element's own or, when it has none, its referent's. They are made for
    // two coordinates: a point of one keeps its coordinate; the third of a
    // point of three is `constrain_third`'s.
    // Angles about a center are of a point in the plane: a point of
    // three isn't constrained by them (#2962).
    let constraints: Vec<Member> = attrs
        .constraints
        .iter()
        .filter(|c| {
            n != 3
                || !matches!(
                    c.component_type,
                    ComponentType::ConstrainToAngles | ComponentType::AttractToAngles
                )
        })
        .cloned()
        .collect();
    let (mut z, mut lines) = (z, None);
    let constraints = if n == 3 && !constraints.is_empty() {
        let raw = wiring.hidden_wire(z);
        z = Wire::own(raw);
        let kept = in_space(ctx, constraints)?;
        // An attraction to a grid's points takes the three coordinates or
        // none: the plane's two only while the third is near its own.
        if let [c] = &kept[..]
            && let Some(near) = near_third(ctx, &mut wiring, raw, c)?
        {
            lines = Some(near);
        }
        kept
    } else {
        constraints
    };
    let [x, y, constraint_used] = if n == 1 {
        [x, y, Wire::constant(0.0)]
    } else {
        constrain_near(ctx, &mut wiring, [x, y], &constraints, lines)?
    };
    let constraint_used = if n == 3 && !constraints.is_empty() {
        let [third, used] = constrain_third(ctx, &mut wiring, z, constraint_used, &constraints)?;
        z = third;
        used
    } else {
        constraint_used
    };
    let own = Props {
        x,
        y,
        hide,
        constraintUsed: constraint_used,
        draggable,
        // Planned after (`plan_display`).
        labelPosition: Wire::absent(),
        z,
        numDimensions: num_dimensions,
        label: Wire::absent(),
        x4,
        open: Wire::constant(0.0),
    };
    wiring.set_public(
        own.into_iter()
            .enumerate()
            // A type planned as this one without a label position, a label
            // or a third coordinate of its own (an endpoint) has its own
            // props there.
            .filter(|&(i, _)| {
                (i != Props::AT.labelPosition
                    || component_type.prop_index("labelPosition") == Some(i))
                    && (i != Props::AT.label || component_type.prop_index("label") == Some(i))
                    && (i != Props::AT.z
                        && i != Props::AT.numDimensions
                        && i != Props::AT.x4
                        && i != Props::AT.open
                        || any_dims)
            })
            .map(|(_, w)| w)
            .chain(extra),
    );
    Ok(wiring)
}

/// A coordinate that is one reference, as the number it is: a list's entry
/// (`($ml[1], 2)`), whose cell may hold math, the number that math is, or
/// the math itself when it is none, as a `<math>`'s is (LISTS-1.2, #4440);
/// a text, the math it writes.
fn as_coordinate(ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, coord: Source) -> Source {
    match coord {
        Source::Flow(Flow::Alias(Arg::Ref(p, crate::compile::ir::Sel::Whole)))
            if ctx.blank_label(p) =>
        {
            Source::constant(crate::program::MISSING)
        }
        Source::Flow(Flow::Alias(arg @ Arg::Ref(p, crate::compile::ir::Sel::Whole)))
            if matches!(
                ctx.entry_kind(&ListEntry::Ref(p)),
                None | Some(ValueKind::Math)
            ) =>
        {
            Source::op(OpSpec::Sym(SymKind::Coordinate), vec![arg, arg])
        }
        coord => ctx.as_number(wiring, coord),
    }
}

/// A point's coordinates, a literal coordinate a given leaf whose identity
/// `id` names by coordinate (as `Wire::point_given`'s).
/// What written text isn't coordinates (LISTS-2.9: `( )` make a tuple):
/// an array (`[5,6]`), a set (`{5,6}`) or an interval (`[5,6)`). Its
/// kind, and the tuple of its entries to write instead, when it has any.
pub(crate) fn not_coordinates(text: &str) -> Option<(&'static str, Option<String>)> {
    let t = text.trim();
    let (first, last) = (t.chars().next()?, t.chars().last()?);
    let kind = match (first, last) {
        ('[', ']') => "array",
        ('{', '}') => "set",
        ('[', ')') | ('(', ']') => "interval",
        _ => return None,
    };
    let inner = t[first.len_utf8()..t.len() - last.len_utf8()].trim();
    let entries: Vec<&str> = inner
        .split(',')
        .map(str::trim)
        .filter(|e| !e.is_empty())
        .collect();
    let suggestion = (!entries.is_empty()).then(|| format!("({})", entries.join(", ")));
    Some((kind, suggestion))
}

/// `doenet-i0053` for written text `text` that isn't coordinates
/// ([`not_coordinates`]): at the element (its content) or at its attribute
/// `attribute`. The coordinate it gives is blank.
pub(super) fn warn_not_coordinates(
    ctx: &mut PlanCtx<'_, '_>,
    component_type: ComponentType,
    attribute: Option<&str>,
    text: &str,
    kind: &'static str,
    suggestion: Option<String>,
) {
    let (message, args) = says_not_coordinates(component_type, attribute, text, kind, suggestion);
    match attribute {
        Some(a) => {
            ctx.warn_at_attribute(a, "doenet-i0053", &message, &args);
        }
        None => {
            ctx.warn_decided("doenet-i0053", &message, &args);
        }
    }
}

/// What `doenet-i0053` says, and its arguments.
pub(crate) fn says_not_coordinates(
    component_type: ComponentType,
    attribute: Option<&str>,
    text: &str,
    kind: &'static str,
    suggestion: Option<String>,
) -> (String, [(&'static str, String); 8]) {
    let tag = component_type.tag();
    let value = text.trim();
    let what = match kind {
        "set" => "a set",
        "interval" => "an interval",
        _ => "an array",
    };
    let tail = match &suggestion {
        Some(s) => format!(", such as {s}."),
        None => ".".into(),
    };
    let message = match attribute {
        Some(a) => format!(
            "`{a}` reads {value}, {what}, which isn't coordinates, so the coordinate it gives is blank. For coordinates, write a tuple in parentheses{tail}"
        ),
        None => format!(
            "This `<{tag}>` reads {value}, {what}, which isn't coordinates, so the coordinate it gives is blank. For coordinates, write a tuple in parentheses{tail}"
        ),
    };
    let args = [
        ("componentType", tag.to_string()),
        (
            "valueCheck",
            if attribute.is_some() {
                "arrayInAttribute"
            } else {
                "arrayInContent"
            }
            .to_string(),
        ),
        ("kind", kind.to_string()),
        ("value", value.to_string()),
        ("hasSuggestion", suggestion.is_some().to_string()),
        ("suggestion", suggestion.clone().unwrap_or_default()),
        ("source", attribute.unwrap_or_default().to_string()),
        ("sourceType", "math".to_string()),
    ];
    (message, args)
}

/// `doenet-i0053` as an info, where `p`, all that gives the coordinates,
/// names a math or a math input that is written as what isn't coordinates
/// (`prefill="[5,6]"`): said at the load, since a value decides it
/// (DIAGNOSTICS-2.2, #3371).
pub(super) fn referent_not_coordinates(
    ctx: &mut PlanCtx<'_, '_>,
    component_type: ComponentType,
    attribute: Option<&str>,
    p: RefId,
) -> Result<()> {
    if matches!(
        ctx.reference_type(p)?,
        Some(ComponentType::MathInput | ComponentType::Math)
    ) && ctx.ref_kind(p) == Some(ValueKind::Math)
        && let Some(text) = ctx.text_written_at(p)
        && let Some((kind, suggestion)) = not_coordinates(&text)
    {
        let (message, args) =
            says_not_coordinates(component_type, attribute, &text, kind, suggestion);
        ctx.info_at_attribute(attribute, "doenet-i0053", &message, &args);
    }
    Ok(())
}

/// The info at a point or a vector made from a value (`extend="$mi"`) that
/// is written as no tuple, so it is missing until it is one: `doenet-i0053`;
/// and from a choice input with nothing chosen, `doenet-i0061`. Said at the
/// load, of what is written there (ADR 0013, #4480).
pub(super) fn info_no_tuple(ctx: &mut PlanCtx<'_, '_>, component_type: ComponentType) {
    let tag = component_type.tag();
    let Some((p, source, source_type)) = ctx.extended_value() else {
        // A conditional, whichever case is shown: missing where no case
        // may be a tuple (#4957).
        if let Some((source, starts)) = ctx.extended_case_starts()
            && !starts.iter().any(|text| may_be_tuple(text))
        {
            let mut values: Vec<&str> = Vec::new();
            for text in &starts {
                let value = match text.trim() {
                    "" => "\u{ff3f}",
                    written => written,
                };
                if !values.contains(&value) {
                    values.push(value);
                }
            }
            say_no_tuple(ctx, tag, source, ComponentType::Math, &values.join(" or "));
        }
        return;
    };
    if crate::components::is_choice_input(source_type) && ctx.nothing_chosen(p) {
        let message = format!(
            "`{source}` holds no value now, so this `<{tag}>` is missing until it holds one."
        );
        let args = [
            ("componentType", tag.to_string()),
            ("source", source),
            ("count", "0".to_string()),
            ("holds", "none".to_string()),
        ];
        ctx.info_at_attribute(None, "doenet-i0061", &message, &args);
        return;
    }
    let starts = match crate::components::is_choice_input(source_type) {
        true => ctx.chosen_at_load(p),
        false => ctx.starts_as(p),
    };
    let Some(text) = starts else {
        return;
    };
    say_no_tuple(ctx, tag, source, source_type, &text);
}

/// [`info_no_tuple`] of a point or a vector made from an entry of a list
/// whose pieces are each a math input or a math (`extend="$l[1]"`), which
/// is planned from the entry (#4480).
pub(crate) fn info_no_tuple_entry(ctx: &mut PlanCtx<'_, '_>, component_type: ComponentType) {
    if let Some((source, source_type, text)) = ctx.extended_entry_start() {
        say_no_tuple(ctx, component_type.tag(), source, source_type, &text);
    }
}

/// Whether a value that starts as `text` may be a tuple once read: one in
/// brackets of any kind, or LaTeX.
fn may_be_tuple(text: &str) -> bool {
    let brackets = |c| matches!(c, '(' | '[' | '{' | '⟨' | '\\' | ',');
    text.contains(brackets) && crate::compile::tuple_dims(text) != Some(1)
}

/// `doenet-i0053` at a point or a vector made from `source`, which starts
/// as `text`, unless that may be a tuple once read: one in brackets of
/// any kind, or LaTeX.
fn say_no_tuple(
    ctx: &mut PlanCtx<'_, '_>,
    tag: &str,
    source: String,
    source_type: ComponentType,
    text: &str,
) {
    if may_be_tuple(text) {
        return;
    }
    let value = match text.trim() {
        "" => "\u{ff3f}",
        written => written,
    };
    let message = format!(
        "A `<{tag}>` can't be made from `{source}` while its value, {value}, isn't a tuple of coordinates, so it is missing until it is."
    );
    let args = [
        ("componentType", tag.to_string()),
        ("valueCheck", "tuple".to_string()),
        ("value", value.to_string()),
        ("source", source),
        ("sourceType", source_type.tag().to_string()),
    ];
    ctx.info_at_attribute(None, "doenet-i0053", &message, &args);
}

/// The info at a point made from a number (`extend="$P.x"`), which is no
/// tuple of coordinates, so the point is missing: `doenet-i0053`, said at
/// the load (ADR 0013).
fn info_made_from_number(ctx: &mut PlanCtx<'_, '_>, component_type: ComponentType, p: RefId) {
    let source = ctx.ref_written(p);
    let tag = component_type.tag();
    let message = format!(
        "A `<{tag}>` can't be made from `{source}` while its value, a number, isn't a tuple of coordinates, so it is missing until it is."
    );
    let args = [
        ("componentType", tag.to_string()),
        ("valueCheck", "tuple".to_string()),
        ("value", "a number".to_string()),
        ("source", source),
        ("sourceType", "number".to_string()),
    ];
    ctx.info_at_attribute(None, "doenet-i0053", &message, &args);
}

pub(super) fn given_coords(coords: Vec<Source>, id: impl Fn(usize) -> GivenId) -> Vec<Wire> {
    coords
        .into_iter()
        .enumerate()
        .map(|(j, s)| Wire::scalar(s, id(j)))
        .collect()
}

/// The point's coordinates as its constraints make them, and whether any
/// applied (ADR 0080). What was planned so far moves to hidden raw ports,
/// with their shared state; the public `x`, `y` are one operator's
/// outputs, every constraint applied in order, a request on them writing
/// the raw ports constrained. A point that rides a function's graph is the
/// one constraint that is no such operator: it stands alone.
pub(crate) fn constrain(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    [x, y]: [Wire; 2],
    constraints: &[Member],
) -> Result<[Wire; 3]> {
    constrain_near(ctx, wiring, [x, y], constraints, None)
}

/// Of the constraints of a point of three coordinates, those that say
/// where all three go, as the current core's do: a grid and a graph's
/// bounds, which hold each coordinate apart, and a `<constrainTo>`
/// objects in the plane, where the third is 0. Another is an error at it,
/// and the point is made without it (DIAGNOSTICS-2.5).
fn in_space(ctx: &mut PlanCtx<'_, '_>, constraints: Vec<Member>) -> Result<Vec<Member>> {
    let alone = constraints.len() == 1;
    let mut kept = Vec::with_capacity(constraints.len());
    for c in constraints {
        let fits = c.cases.is_empty()
            && match c.component_type {
                ComponentType::ConstrainToGrid | ComponentType::ConstrainToGraph => true,
                ComponentType::AttractToGrid => {
                    let lines = super::attract_to_grid::Attrs::of(&c.record).includeGridlines;
                    lines.literal().is_some() && (alone || with_gridlines(&c))
                }
                ComponentType::ConstrainTo => {
                    let children = super::constrain_to::Attrs::of(&c.record).children;
                    match targets(ctx, &children, c.component_type.tag()) {
                        Ok(Targets { fixed, cases: None }) => {
                            let mut plane = true;
                            for p in fixed {
                                plane &= matches!(
                                    ctx.constrain_target(p),
                                    Ok(ConstrainTarget::Graph { .. }
                                        | ConstrainTarget::Parametric
                                        | ConstrainTarget::Spline { .. }
                                        | ConstrainTarget::Polygon { .. })
                                ) || matches!(
                                    ctx.constrain_target(p),
                                    Ok(ConstrainTarget::Project { shape, .. })
                                        if shape != crate::program::Target::Point
                                );
                            }
                            plane
                        }
                        Ok(_) => false,
                        // Its own error, where the plane's two are planned.
                        Err(_) => true,
                    }
                }
                _ => false,
            };
        if fits {
            kept.push(c);
        } else {
            let error = Error::Unsupported(format!(
                "<{}> here on a point of three coordinates",
                c.component_type.tag()
            ));
            ctx.error_at_member(&c, &error);
        }
    }
    Ok(kept)
}

/// Whether an `<attractToGrid>` holds each coordinate apart, as written.
fn with_gridlines(c: &Member) -> bool {
    matches!(
        super::attract_to_grid::Attrs::of(&c.record).includeGridlines.literal(),
        Some(v) if v != 0.0
    )
}

/// The third coordinate's part of a grid constraint, as a program of one
/// coordinate.
fn third_of_grid(
    ctx: &PlanCtx<'_, '_>,
    program: &mut Program,
    wiring: &mut ElemWiring,
    c: &Member,
) {
    if c.component_type == ComponentType::ConstrainToGrid {
        let g = super::constrain_to_grid::Attrs::of(&c.record);
        program.code(code::GRID);
        program.scalar(ctx, wiring, (c, "dz"), g.dz, 1.0);
        program.code(1.0);
        program.scalar(ctx, wiring, (c, "zOffset"), g.zoffset, 0.0);
        program.code(0.0);
    } else {
        let g = super::attract_to_grid::Attrs::of(&c.record);
        program.code(code::ATTRACT_GRID);
        program.scalar(ctx, wiring, (c, "dz"), g.dz, 1.0);
        program.code(1.0);
        program.scalar(ctx, wiring, (c, "zOffset"), g.zoffset, 0.0);
        program.code(0.0);
        program.threshold(ctx, wiring, (c, "zThreshold"), g.zthreshold, 0.2);
        program.code(0.0);
        // Alone: whether the others are near is asked apart.
        program.code(1.0);
    }
}

/// For an `<attractToGrid>` of a point of three without its gridlines,
/// whether the third coordinate `z` is near the grid's; None for another
/// constraint.
fn near_third(
    ctx: &PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    z: Port,
    c: &Member,
) -> Result<Option<Port>> {
    if c.component_type != ComponentType::AttractToGrid || with_gridlines(c) {
        return Ok(None);
    }
    let mut program = Program::at(None);
    third_of_grid(ctx, &mut program, wiring, c);
    let mut args = vec![Arg::Own(z), Arg::Const(NO_VALUE)];
    args.extend(program.args);
    Ok(Some(constrained(wiring, args, 1)?[2]))
}

/// The third coordinate `z` of a point as `constraints` ([`in_space`]'s)
/// make it, each applied in order, and whether any applied to the point,
/// whose first two it applied to when `used`: a grid's own third
/// coordinate, and 0 on an object in the plane.
fn constrain_third(
    ctx: &PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    z: Wire,
    used: Wire,
    constraints: &[Member],
) -> Result<[Wire; 2]> {
    let plane = wiring.hidden_wire(used);
    let mut z = wiring.hidden_wire(z);
    let mut any = plane;
    for c in constraints {
        match c.component_type {
            ComponentType::ConstrainToGrid | ComponentType::AttractToGrid => {
                let mut inner = Program::at(None);
                third_of_grid(ctx, &mut inner, wiring, c);
                let mut program = Program::at(None);
                if c.component_type == ComponentType::AttractToGrid && !with_gridlines(c) {
                    // Only while the other two are drawn to it.
                    program.code(code::CASES);
                    program.args.push(Arg::Own(plane));
                    program.code(1.0);
                    program.hold(Program::at(None));
                    program.hold(inner);
                } else {
                    program = inner;
                }
                let mut args = vec![Arg::Own(z), Arg::Const(NO_VALUE)];
                args.extend(program.args);
                let out = constrained(wiring, args, 1)?;
                z = out[0];
                any = wiring.hidden(Source::computed(OpSpec::Max, vec![any, out[2]]));
            }
            ComponentType::ConstrainTo => {
                let one = wiring.hidden(Source::constant(1.0));
                let off = wiring.hidden(Source::computed(OpSpec::Sub, vec![one, plane]));
                z = wiring.hidden(Source::computed(OpSpec::Mul, vec![z, off]));
            }
            _ => {}
        }
    }
    Ok([Wire::own(z), Wire::own(any)])
}

/// [`constrain`], an `<attractToGrid>` among `constraints` drawing the
/// point only while `near` is 1, when given.
fn constrain_near(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    [x, y]: [Wire; 2],
    constraints: &[Member],
    near: Option<Port>,
) -> Result<[Wire; 3]> {
    if constraints.is_empty() {
        return Ok([x, y, Wire::constant(0.0)]);
    }
    let raw_x = wiring.hidden_wire(x);
    let raw_y = wiring.hidden_wire(y);
    // A constraint with nothing it can use (no object, or one that is no
    // object) is an error at it, and the point is made without it
    // (DIAGNOSTICS-2.5, #4240).
    // One whose object is in error of its own is made without it, the
    // error reported once, at its cause (DIAGNOSTICS-2.5, #5077).
    let dropped = |ctx: &mut PlanCtx<'_, '_>, c: &Member, error: Error| match error {
        Error::Internal(_) => Err(error),
        Error::BoxedReferent(_) => Ok(()),
        error => {
            ctx.error_at_member(c, &error);
            Ok(())
        }
    };
    if let [c] = constraints {
        match ride_graph(ctx, wiring, [raw_x, raw_y], c) {
            Ok(Some(on_graph)) => return Ok(on_graph),
            Ok(None) => {}
            Err(error) => {
                dropped(ctx, c, error)?;
                return Ok([Wire::own(raw_x), Wire::own(raw_y), Wire::constant(0.0)]);
            }
        }
    }
    let mut program = Program::at(Some([raw_x, raw_y]));
    let mut args = vec![Arg::Own(raw_x), Arg::Own(raw_y)];
    if let Some(near) = near {
        // The case shown of one: the constraints, while it is 1.
        for c in constraints {
            if let Err(error) = program.push(ctx, wiring, c) {
                dropped(ctx, c, error)?;
            }
        }
        let mut gated = Program::at(None);
        gated.code(code::CASES);
        gated.args.push(Arg::Own(near));
        gated.code(1.0);
        gated.hold(Program::at(None));
        gated.hold(program);
        args.append(&mut gated.args);
        let out = constrained(wiring, args, 0)?;
        return Ok([Wire::own(out[0]), Wire::own(out[1]), Wire::own(out[2])]);
    }
    // Whether a target of the program follows the point (`Program::follows`).
    let mut follows = false;
    // Whether each program before the last applied.
    let mut applied = Vec::new();
    for c in constraints {
        let mut pushed = program.push(ctx, wiring, c);
        if pushed.is_err() && program.split && args.len() > 2 {
            // It reads a place that follows the point as the constraints
            // before it leave it: a program of its own, after theirs.
            let axis = if follows { 3 } else { 0 };
            let out = constrained(wiring, std::mem::take(&mut args), axis)?;
            applied.push(Wire::own(out[2]));
            args = vec![Arg::Own(out[0]), Arg::Own(out[1])];
            follows = false;
            program = Program::at(Some([out[0], out[1]]));
            pushed = program.push(ctx, wiring, c);
        }
        match pushed {
            Ok(()) => {
                follows |= program.follows;
                args.append(&mut program.args);
            }
            Err(error) => dropped(ctx, c, error)?,
        }
        program = Program::at(if args.len() > 2 { None } else { program.point });
    }
    // Constraints that each hold a coordinate apart (a grid, a graph's
    // bounds): each coordinate constrained alone, the other missing, which
    // they leave alone, so neither reads the other, as in the current
    // core: `(1, $Q.x)` with `<constrainToGraph/>` (CORE-REQUESTS row 175).
    let apart = constraints.iter().all(|c| {
        c.cases.is_empty()
            && matches!(
                c.component_type,
                ComponentType::ConstrainToGrid | ComponentType::ConstrainToGraph
            )
    });
    if args.len() == 2 && applied.is_empty() {
        return Ok([Wire::own(raw_x), Wire::own(raw_y), Wire::constant(0.0)]);
    }
    if apart {
        let mut xs = args.clone();
        xs[1] = Arg::Const(NO_VALUE);
        let mut ys = args;
        ys[0] = Arg::Const(NO_VALUE);
        let ox = constrained(wiring, xs, 1)?;
        let oy = constrained(wiring, ys, 2)?;
        let used = Wire::computed(OpSpec::Max, vec![ox[2], oy[2]]);
        return Ok([Wire::own(ox[0]), Wire::own(oy[1]), used]);
    }
    let out = constrained(wiring, args, if follows { 3 } else { 0 })?;
    let used = applied.into_iter().fold(Wire::own(out[2]), |used, before| {
        let args = vec![wiring.hidden_wire(used), wiring.hidden_wire(before)];
        Wire::computed(OpSpec::Max, args)
    });
    Ok([Wire::own(out[0]), Wire::own(out[1]), used])
}

/// The constraint program `args`, the point's coordinates first: the
/// point constrained and whether any applied. `axis` as
/// [`VecOp::Constrain`] says.
fn constrained(wiring: &mut ElemWiring, args: Vec<Arg>, axis: u8) -> Result<Vec<Port>> {
    let n_in = args.len();
    if n_in > crate::limits::MAX_WIDE_VEC_IN {
        return Err(Error::Unsupported(format!(
            "constraints on a point reading {n_in} values, more than {}",
            crate::limits::MAX_WIDE_VEC_IN
        )));
    }
    let n_in = n_in as u8;
    Ok(wiring.hidden_vector_args(VecOp::Constrain { n_in, axis }, args))
}

/// The most iterations of a repeat of objects written in a constraint
/// (#3380): forty lines read 200 values, within a program's cap
/// (`MAX_WIDE_VEC_IN`). A count above this is refused.
const REPEAT_OBJECTS: usize = 40;

/// A constraint program's inputs as planned so far
/// (`program/constrain.rs`), after the point's coordinates: each
/// constraint's code and operands.
struct Program {
    args: Vec<Arg>,
    /// The point as the next constraint finds it: what a place on a
    /// function's graph is found from. None after another constraint of
    /// this program, whose result no port holds.
    point: Option<[Port; 2]>,
    /// A target of it follows the point: its place on a graph.
    follows: bool,
    /// One was refused for having no `point`.
    split: bool,
    /// The scales its last constraint to objects measures in.
    scales: [Arg; 2],
}

impl Program {
    fn at(point: Option<[Port; 2]>) -> Program {
        Program {
            args: Vec::new(),
            point,
            follows: false,
            split: false,
            scales: [Arg::Const(1.0); 2],
        }
    }

    /// Program `inner` as one operand: its length, then its values.
    fn hold(&mut self, inner: Program) {
        self.follows |= inner.follows;
        self.code(inner.args.len() as f64);
        self.args.extend(inner.args);
    }

    fn code(&mut self, code: f64) {
        self.args.push(Arg::Const(code));
    }

    /// A scalar operand, setting `name` of constraint `c`: its prop where it
    /// is one a reference names, which a change of it writes
    /// (ATTRIBUTES-2.1, #5625); else what the attribute gives, `source`,
    /// or `default`.
    fn scalar(
        &mut self,
        ctx: &PlanCtx<'_, '_>,
        wiring: &mut ElemWiring,
        (c, name): (&Member, &str),
        source: Option<Source>,
        default: f64,
    ) {
        let named = ctx.member_prop(c, name);
        match named.or(source) {
            Some(s) => self.args.push(Arg::Own(wiring.hidden(s))),
            None => self.args.push(Arg::Const(default)),
        }
    }

    /// A threshold, as [`Self::scalar`]: read as not written while it is
    /// negative (INTERACTION-2.5, #5605), as its prop is.
    fn threshold(
        &mut self,
        ctx: &PlanCtx<'_, '_>,
        wiring: &mut ElemWiring,
        (c, name): (&Member, &str),
        source: Option<Source>,
        default: f64,
    ) {
        if let Some(s) = ctx.member_prop(c, name) {
            self.args.push(Arg::Own(wiring.hidden(s)));
            return;
        }
        match source {
            Some(s) => {
                let p = wiring.hidden(s);
                let t = wiring.hidden(Source::computed_k(OpSpec::NonNegTo, p, default));
                self.args.push(Arg::Own(t));
            }
            None => self.args.push(Arg::Const(default)),
        }
    }

    /// Constraint `c`'s code and operands.
    fn push(
        &mut self,
        ctx: &mut PlanCtx<'_, '_>,
        wiring: &mut ElemWiring,
        c: &Member,
    ) -> Result<()> {
        match c.component_type {
            // A `<conditionalContent>` of constraints: those of the case
            // shown, none while it shows none.
            _ if !c.cases.is_empty() => {
                let (shown, branches) = ctx.case_shown(c.node)?;
                if branches.len() != c.cases.len() {
                    return Err(Error::Internal(format!(
                        "a <conditionalContent> of {} cases outlined with {}",
                        c.cases.len(),
                        branches.len()
                    )));
                }
                self.code(code::CASES);
                self.args
                    .push(Arg::Own(wiring.hidden(Source::reference(shown))));
                self.code(c.cases.len() as f64);
                self.nested(ctx, wiring, &[])?;
                for case in &c.cases {
                    self.nested(ctx, wiring, case)?;
                }
            }
            ComponentType::ConstrainToGrid => {
                let g = super::constrain_to_grid::Attrs::of(&c.record);
                grid_infos(
                    ctx,
                    c.node,
                    &[
                        ("dx", &g.dx),
                        ("dy", &g.dy),
                        ("xOffset", &g.xoffset),
                        ("yOffset", &g.yoffset),
                    ],
                );
                self.code(code::GRID);
                self.scalar(ctx, wiring, (c, "dx"), g.dx, 1.0);
                self.scalar(ctx, wiring, (c, "dy"), g.dy, 1.0);
                self.scalar(ctx, wiring, (c, "xOffset"), g.xoffset, 0.0);
                self.scalar(ctx, wiring, (c, "yOffset"), g.yoffset, 0.0);
            }
            ComponentType::AttractToGrid => {
                let g = super::attract_to_grid::Attrs::of(&c.record);
                grid_infos(
                    ctx,
                    c.node,
                    &[
                        ("dx", &g.dx),
                        ("dy", &g.dy),
                        ("xOffset", &g.xoffset),
                        ("yOffset", &g.yoffset),
                        ("xThreshold", &g.xthreshold),
                        ("yThreshold", &g.ythreshold),
                    ],
                );
                for (name, t) in [
                    ("xThreshold", &g.xthreshold),
                    ("yThreshold", &g.ythreshold),
                    ("zThreshold", &g.zthreshold),
                ] {
                    // The blank info of x and y is theirs already (`grid_infos`).
                    let info = name == "zThreshold";
                    super::threshold_checks(ctx, Some(c.node), name, t.as_ref(), info);
                }
                self.code(code::ATTRACT_GRID);
                self.scalar(ctx, wiring, (c, "dx"), g.dx, 1.0);
                self.scalar(ctx, wiring, (c, "dy"), g.dy, 1.0);
                self.scalar(ctx, wiring, (c, "xOffset"), g.xoffset, 0.0);
                self.scalar(ctx, wiring, (c, "yOffset"), g.yoffset, 0.0);
                self.threshold(ctx, wiring, (c, "xThreshold"), g.xthreshold, 0.2);
                self.threshold(ctx, wiring, (c, "yThreshold"), g.ythreshold, 0.2);
                self.scalar(
                    ctx,
                    wiring,
                    (c, "includeGridlines"),
                    Some(g.includeGridlines),
                    0.0,
                );
            }
            ComponentType::ConstrainToGraph => {
                let g = super::constrain_to_graph::Attrs::of(&c.record);
                // Outside a graph it holds nothing, as in the current core.
                let Some(bounds) = graph_props(ctx, ["xmin", "xmax", "ymin", "ymax"]) else {
                    return Ok(());
                };
                self.code(code::BOUNDS);
                for b in bounds {
                    self.args.push(Arg::Own(wiring.hidden(b)));
                }
                self.scalar(ctx, wiring, (c, "buffer"), g.buffer, 0.01);
            }
            ComponentType::ConstrainTo
            | ComponentType::ConstrainToInterior
            | ComponentType::AttractTo => {
                let children = match c.component_type {
                    ComponentType::ConstrainTo => {
                        super::constrain_to::Attrs::of(&c.record).children
                    }
                    ComponentType::ConstrainToInterior => {
                        super::constrain_to_interior::Attrs::of(&c.record).children
                    }
                    _ => super::attract_to::Attrs::of(&c.record).children,
                };
                // Objects a repeat makes as many of as a reader enters: an
                // info at load, there for good, as the constraint holds
                // nothing while there are none (DIAGNOSTICS-2.2, #3798).
                if ctx.content_count_read(c.node) {
                    let tag = c.component_type.tag();
                    ctx.info_at_attribute_of(
                        c.node,
                        None,
                        "cells-constraint-may-have-no-object",
                        &format!(
                            "What this `<{tag}>` constrains to is made as many times as a reader enters. While that makes none, it does nothing."
                        ),
                        &[("componentType", tag.into())],
                    );
                }
                // Once for the constraint, not for each case it holds.
                if c.component_type == ComponentType::AttractTo {
                    let a = super::attract_to::Attrs::of(&c.record);
                    super::threshold_checks(
                        ctx,
                        Some(c.node),
                        "threshold",
                        a.threshold.as_ref(),
                        true,
                    );
                }
                let Targets { fixed, cases } = targets(ctx, &children, c.component_type.tag())?;
                let Some((shown, cases)) = cases else {
                    return self.objects(ctx, wiring, c, &fixed);
                };
                // Objects in a `<conditionalContent>`: the constraint to
                // those of the case shown, and those beside the choice.
                self.code(code::CASES);
                self.args
                    .push(Arg::Own(wiring.hidden(Source::reference(shown))));
                self.code(cases.len() as f64);
                for case in std::iter::once(Vec::new()).chain(cases) {
                    let objects: Vec<RefId> = fixed.iter().copied().chain(case).collect();
                    let mut inner = Program::at(self.point);
                    let pushed = inner.objects(ctx, wiring, c, &objects);
                    self.split |= inner.split;
                    pushed?;
                    self.hold(inner);
                }
            }
            ComponentType::ConstrainToAngles | ComponentType::AttractToAngles => {
                let (center, children, threshold) =
                    if c.component_type == ComponentType::ConstrainToAngles {
                        let a = super::constrain_to_angles::Attrs::of(&c.record);
                        (a.center, a.children, None)
                    } else {
                        let a = super::attract_to_angles::Attrs::of(&c.record);
                        (a.center, a.children, Some(a.threshold))
                    };
                let angles = angles(ctx, wiring, children, c)?;
                self.code(code::ANGLES);
                // The origin unless given; one that is no number holds
                // nothing, as in the current core.
                match center {
                    Some(center) => {
                        let center = center.point()?;
                        let mut read = false;
                        for j in 0..2 {
                            let coord = center.coord(j);
                            read |= ctx.input_read_by(&coord).is_some();
                            self.args.push(Arg::Own(wiring.hidden(coord)));
                        }
                        // Without one, its point isn't held (DIAGNOSTICS-2.9,
                        // #5180). One an extend shares is its source's to tell.
                        if read && ctx.content_nodes_of(None).contains(&c.node) {
                            let tag = c.component_type.tag();
                            ctx.info_at_attribute_of(
                                c.node,
                                Some("center"),
                                "cells-constraint-center-from-input",
                                &format!("`center` is read from what a reader enters: while that isn't coordinates, this `<{tag}>` does nothing."),
                                &[("componentType", tag.to_string())],
                            );
                        }
                    }
                    None => {
                        self.code(0.0);
                        self.code(0.0);
                    }
                }
                match threshold {
                    Some(t) => {
                        super::threshold_checks(ctx, Some(c.node), "threshold", t.as_ref(), true);
                        self.threshold(ctx, wiring, (c, "threshold"), t, 0.3)
                    }
                    None => self.code(f64::INFINITY),
                }
                self.code(angles.len() as f64);
                self.args.extend(angles);
            }
            ComponentType::AttractToConstraint => {
                let a = super::attract_to_constraint::Attrs::of(&c.record);
                // It wraps one constraint, as the current core reads its
                // first; another would do nothing, so it is refused.
                let [inner] = &a.constraints[..] else {
                    return Err(Error::Unsupported(format!(
                        "<attractToConstraint> around {} constraints: it takes one",
                        a.constraints.len()
                    )));
                };
                super::threshold_checks(ctx, Some(c.node), "threshold", a.threshold.as_ref(), true);
                self.code(code::ATTRACT_CONSTRAINT);
                self.threshold(ctx, wiring, (c, "threshold"), a.threshold, 0.5);
                self.nested(ctx, wiring, std::slice::from_ref(inner))?;
            }
            ComponentType::ConstraintUnion => {
                let u = super::constraint_union::Attrs::of(&c.record);
                self.code(code::UNION);
                self.code(u.constraints.len() as f64);
                for m in &u.constraints {
                    self.nested(ctx, wiring, std::slice::from_ref(m))?;
                }
            }
            other => {
                return Err(Error::Unsupported(format!(
                    "<{}> among a point's constraints",
                    other.tag()
                )));
            }
        }
        Ok(())
    }

    /// Constraint `c` (a `<constrainTo>`, a `<constrainToInterior>` or an
    /// `<attractTo>`) to `objects`: its code and operands.
    fn objects(
        &mut self,
        ctx: &mut PlanCtx<'_, '_>,
        wiring: &mut ElemWiring,
        c: &Member,
        objects: &[RefId],
    ) -> Result<()> {
        match c.component_type {
            ComponentType::ConstrainTo | ComponentType::ConstrainToInterior => {
                let relative = if c.component_type == ComponentType::ConstrainTo {
                    super::constrain_to::Attrs::of(&c.record).relativeToGraphScales
                } else {
                    super::constrain_to_interior::Attrs::of(&c.record).relativeToGraphScales
                };
                self.code(if c.component_type == ComponentType::ConstrainTo {
                    code::NEAREST
                } else {
                    code::INTERIOR
                });
                self.scales(ctx, wiring, relative);
            }
            _ => {
                let a = super::attract_to::Attrs::of(&c.record);
                self.code(code::ATTRACT);
                let in_graph = self.scales(ctx, wiring, a.relativeToGraphScales);
                // The default threshold is a fiftieth of the graph's scale
                // when measured in it, else half a unit, as in the current
                // core.
                let default = if a.relativeToGraphScales && in_graph {
                    0.02
                } else {
                    0.5
                };
                self.threshold(ctx, wiring, (c, "threshold"), a.threshold, default);
            }
        }
        self.targets(ctx, wiring, objects)
    }

    /// The program of `members`, each applied in order, as one operand of
    /// a constraint that holds them: its length, then its values.
    fn nested(
        &mut self,
        ctx: &mut PlanCtx<'_, '_>,
        wiring: &mut ElemWiring,
        members: &[Member],
    ) -> Result<()> {
        let mut inner = Program::at(self.point);
        for m in members {
            let pushed = inner.push(ctx, wiring, m);
            self.split |= inner.split;
            pushed?;
            if !inner.args.is_empty() {
                inner.point = None;
            }
        }
        self.hold(inner);
        Ok(())
    }

    /// The graph's scales when `relative` and the point is in a graph,
    /// else 1 and 1; whether they are the graph's.
    fn scales(
        &mut self,
        ctx: &mut PlanCtx<'_, '_>,
        wiring: &mut ElemWiring,
        relative: bool,
    ) -> bool {
        let bounds = relative
            .then(|| graph_props(ctx, ["xmin", "xmax", "ymin", "ymax"]))
            .flatten();
        let Some([xmin, xmax, ymin, ymax]) = bounds else {
            self.scales = [Arg::Const(1.0); 2];
            self.args.extend(self.scales);
            return false;
        };
        self.scales = [(xmin, xmax), (ymin, ymax)].map(|(lo, hi)| {
            let lo = wiring.hidden(lo);
            let hi = wiring.hidden(hi);
            Arg::Own(wiring.hidden(Source::computed(OpSpec::Sub, vec![hi, lo])))
        });
        self.args.extend(self.scales);
        true
    }

    /// How many targets, then each target's code and its props.
    fn targets(
        &mut self,
        ctx: &mut PlanCtx<'_, '_>,
        wiring: &mut ElemWiring,
        targets: &[RefId],
    ) -> Result<()> {
        // A target that is no constraint target itself but stands for
        // points (a repeat of them, `$points`): each of its points is a
        // target (unit-circle's `<constrainTo>$points</constrainTo>`).
        enum Resolved {
            Target(RefId, ConstrainTarget),
            Points(Vec<GivenPoint>),
        }
        let mut resolved = Vec::with_capacity(targets.len());
        for &p in targets {
            // A group of one object, or a choice's case of one, stands in
            // as that object (ADR 0076 §5).
            let p = match ctx.constrain_target(p) {
                Err(Error::Unsupported(_)) => ctx.stand_in(p).unwrap_or(p),
                _ => p,
            };
            match ctx.constrain_target(p) {
                Ok(target) => resolved.push(Resolved::Target(p, target)),
                // A list of points of a live length (an `<intersection>`):
                // each point it holds a target, the nearest one winning, and
                // a place past its end none.
                Err(Error::Unsupported(_))
                    if ctx.names_live_points(p)
                        && let read = ctx.live_cap()
                        && let Some((count, items)) = ctx.capped_items(p, read) =>
                {
                    let count = count.port(wiring);
                    let most = crate::components::operators::sort::MAX_READ_ITEMS;
                    wiring.caps(count, read, most);
                    let points = items.into_iter().map(GivenPoint::Ref).collect();
                    resolved.push(Resolved::Points(points));
                }
                Err(error @ Error::Unsupported(_)) => {
                    let points = ctx
                        .point_entries(vec![ListPiece::Reference(p)], f64::INFINITY)
                        .unwrap_or_default();
                    // Spliced: each a point of an iteration, not the
                    // reference itself back.
                    let spliced = !points.is_empty()
                        && points
                            .iter()
                            .all(|pt| matches!(*pt, GivenPoint::Ref(q) if q != p));
                    // Or one point of a shape or of a list (`$i[2]`,
                    // `$s.vertices[1]`).
                    let one = matches!(points[..], [GivenPoint::Ref(_)])
                        && ctx.ref_kind(p) == Some(ValueKind::Point);
                    if spliced || one {
                        resolved.push(Resolved::Points(points));
                        continue;
                    }
                    // A repeat of objects (`<repeatForSequence to="3"><line
                    // …/></repeatForSequence>`, #3380): each iteration's
                    // object a target. Of one whose count follows a value,
                    // as many as it may have, one past its count no target.
                    let Some((ty, objects)) = ctx.repeat_objects(p, REPEAT_OBJECTS) else {
                        return Err(no_target(error));
                    };
                    let objects = match objects {
                        Some(objects) => objects,
                        None => {
                            let read = ctx.live_cap().min(REPEAT_OBJECTS);
                            let Some((count, objects)) = ctx.live_repeat_objects(p, read) else {
                                return Err(no_target(error));
                            };
                            let count = wiring.hidden(Source::reference(count));
                            wiring.caps(count, read, REPEAT_OBJECTS);
                            objects
                        }
                    };
                    let Some(target) = ty
                        .def()
                        .constrain_target
                        .filter(|t| !matches!(t, ConstrainTarget::ByElement(_)))
                    else {
                        return Err(no_target(error));
                    };
                    resolved.extend(objects.into_iter().map(|q| Resolved::Target(q, target)));
                }
                Err(error) => return Err(error),
            }
        }
        self.code(resolved.len() as f64);
        for item in resolved {
            let (p, target) = match item {
                Resolved::Target(p, target) => (p, target),
                Resolved::Points(points) => {
                    self.code(code::POINTS);
                    self.code(points.len() as f64);
                    for point in points {
                        for j in 0..2 {
                            self.args.push(Arg::Own(wiring.hidden(point.coord(j))));
                        }
                    }
                    continue;
                }
            };
            match target {
                ConstrainTarget::Project { props, shape } => {
                    self.code(shape.code());
                    for pr in props {
                        let r = ctx.with_prop(p, pr)?;
                        self.args
                            .push(Arg::Own(wiring.hidden(Source::reference(r))));
                    }
                }
                ConstrainTarget::Polygon { closed, vertices } => {
                    let list = ctx.with_prop(p, "vertices")?;
                    let n = match vertices {
                        Some(n) => n,
                        None => ctx
                            .point_entries(vec![ListPiece::Reference(list)], f64::INFINITY)?
                            .len(),
                    };
                    self.code(if closed {
                        code::POLYGON
                    } else {
                        code::POLYLINE
                    });
                    self.code(n as f64);
                    for k in 0..n {
                        let at = GivenPoint::Item(list, k);
                        for j in 0..2 {
                            self.args.push(Arg::Own(wiring.hidden(at.coord(j))));
                        }
                    }
                }
                // The place on its graph the point is over, a point.
                ConstrainTarget::Graph { .. } => {
                    let Some(point) = self.point else {
                        self.split = true;
                        return Err(Error::Unsupported(
                            "a constraint to a graph after another in one <case>".into(),
                        ));
                    };
                    self.follows = true;
                    self.code(code::POINT);
                    let scales = nearest_as_curve(ctx, p)?.then_some(self.scales);
                    for at in on_graph(ctx, wiring, point, p, target, scales)? {
                        self.args.push(Arg::Own(wiring.hidden_wire(at)));
                    }
                }
                // Its point nearest the point, in the graph's scales where
                // the constraint says so (#5258).
                ConstrainTarget::Parametric => {
                    let Some(point) = self.point else {
                        self.split = true;
                        return Err(Error::Unsupported(
                            "a constraint to a curve after another in one <case>".into(),
                        ));
                    };
                    self.follows = true;
                    self.code(code::POINT);
                    for at in on_parametric(ctx, wiring, point, p, self.scales)? {
                        self.args.push(Arg::Own(wiring.hidden_wire(at)));
                    }
                }
                ConstrainTarget::Spline { n, uniform } => {
                    let Some(point) = self.point else {
                        self.split = true;
                        return Err(Error::Unsupported(
                            "a constraint to a curve after another in one <case>".into(),
                        ));
                    };
                    self.follows = true;
                    self.code(code::POINT);
                    for at in on_spline(ctx, wiring, point, p, self.scales, n, uniform)? {
                        self.args.push(Arg::Own(wiring.hidden_wire(at)));
                    }
                }
                ConstrainTarget::Region { .. } => {
                    return Err(Error::Unsupported(
                        "a point constrained to a region among other constraints or targets".into(),
                    ));
                }
                ConstrainTarget::ByElement(_) => {
                    unreachable!("`constrain_target` decides an element's target")
                }
            }
        }
        Ok(())
    }
}

/// The props `names` of the graph the element sits in, None outside one.
fn graph_props<const N: usize>(ctx: &mut PlanCtx<'_, '_>, names: [&str; N]) -> Option<[Source; N]> {
    let mut out = Vec::with_capacity(N);
    for name in names {
        out.push(ctx.ancestor_prop(|ty| ty.graph_bounds().is_some(), name)??);
    }
    out.try_into().ok()
}

/// The angles of a `<constrainToAngles>` or an `<attractToAngles>`, its
/// children read as a list (LISTS-1.6), each an operand: a number, math
/// text evaluated, or a reference read as a number (a list's, one per
/// entry). A piece of text that is no math (the `/` of `3 pi / 4`, which
/// is 3, π and 4) is dropped, with `doenet-w0222`; one with no numerical
/// value is NaN, which the constraint skips, with that warning where it is
/// written so (`t`, #4612), and an info where a reader can enter it
/// (#2962).
fn angles(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    children: Vec<ListPiece>,
    member: &Member,
) -> Result<Vec<Arg>> {
    let tag = member.component_type.tag();
    let mut out = Vec::new();
    let mut dropped = Vec::new();
    let mut entered = false;
    for entry in ctx.list_entries(children, f64::INFINITY)? {
        if let ListEntry::Text(_, text) = &entry
            && !text.trim().is_empty()
            && ctx.entry_math(&entry).is_some()
            && !crate::compile::constant_math(text).is_some_and(f64::is_finite)
            && crate::sym::Engine::new().number_of_text(text).is_nan()
        {
            dropped.push(format!("`{}`", text.trim()));
        }
        let source = match &entry {
            ListEntry::Ref(p) => ctx.entry_number(wiring, *p),
            _ => match ctx.entry_math(&entry) {
                Some(id) => ctx.plan_expr(id),
                None => {
                    if let ListEntry::Text(_, text) = &entry
                        && !text.trim().is_empty()
                    {
                        dropped.push(format!("`{}`", text.trim()));
                    }
                    continue;
                }
            },
        };
        entered |= match &entry {
            ListEntry::Ref(p) => ctx.input_read_by(&Source::reference(*p)).is_some(),
            _ => ctx.input_read_by(&source).is_some(),
        };
        out.push(Arg::Own(wiring.hidden(source)));
    }
    // One an extend shares is its source's to tell.
    if entered && ctx.content_nodes_of(None).contains(&member.node) {
        ctx.info_at_attribute_of(
            member.node,
            None,
            "cells-constraint-angle-from-input",
            &format!("An angle of this `<{tag}>` is read from what a reader enters: while that isn't a number, it is ignored."),
            &[("componentType", tag.to_string())],
        );
    }
    if !dropped.is_empty() {
        let (one, verb) = if dropped.len() == 1 {
            ("it", "is not a number")
        } else {
            ("them", "are not numbers")
        };
        let message = format!(
            "{} {verb}, so the `<{tag}>` ignores {one}. Angles written as text are separated by commas, or by spaces when there is no comma, so write one angle without spaces, such as `3pi/4` or `45deg`, separate angles with commas, or write an angle as an `<angle>` or a `<math>`.",
            dropped.join(", ")
        );
        // What is dropped goes as a list, which the caller joins and
        // counts (`droppedCount`) in its own language.
        ctx.warn_listing(
            Some(member),
            "doenet-w0222",
            &message,
            &[
                ("componentType", tag.to_string()),
                ("reason", "text".to_string()),
            ],
            vec![("dropped", dropped.iter().map(|s| s.to_string()).collect())],
        );
    }
    Ok(out)
}

/// What a constraint's children name: the objects written beside any
/// choice, and, for a `<conditionalContent>` among them, the case it shows
/// and each case's objects.
struct Targets {
    fixed: Vec<RefId>,
    cases: Option<(RefId, Vec<Vec<RefId>>)>,
}

/// What a constraint's children name: one reference, or several written
/// apart (`<constrainTo>$l1 $l2</constrainTo>`), or elements written in it
/// (`<constrainTo><line>y=x</line></constrainTo>`), each read as a
/// reference to it (ADR 0113); or a `<conditionalContent>` of references
/// (`<constrainTo><conditionalContent><case condition="$b">$l</case>
/// </conditionalContent></constrainTo>`), beside any of those.
fn targets(ctx: &mut PlanCtx<'_, '_>, children: &ValueChildren, tag: &str) -> Result<Targets> {
    let unsupported = || Error::Unsupported(format!("<{tag}> without a reference"));
    if let Some((rest, shown, cases)) = ctx.case_objects(&children.nodes)? {
        let fixed = ctx.object_refs(&rest, false)?.ok_or_else(unsupported)?;
        return Ok(Targets {
            fixed,
            cases: Some((shown, cases)),
        });
    }
    let fixed = match children.value {
        ChildValue::Blank => Err(Error::NoConstraintObject(tag.to_string())),
        // One element or reference (an element is read as a reference
        // to it, ADR 0113), unless it is a `<group>`, looked through
        // (PLACEMENT-1.2).
        ChildValue::Reference(p) => Ok(ctx.object_refs(&children.nodes, true)?.unwrap_or(vec![p])),
        // Elements and references, each a target, and those in a group.
        ChildValue::Math if children.element.is_some() => ctx
            .object_refs(&children.nodes, false)?
            .ok_or_else(unsupported),
        ChildValue::Math if children.element.is_none() && children.references > 1 => {
            let (toks, _) = ctx.math_tokens(&children.nodes)?;
            toks.iter()
                .map(|t| match t {
                    Token::Cell(p) => Ok(*p),
                    _ => Err(unsupported()),
                })
                .collect()
        }
        _ => Err(unsupported()),
    }?;
    Ok(Targets { fixed, cases: None })
}

/// A point riding the graph of what its one `<constrainTo>` (or
/// `<constrainToInterior>`) names, when
/// that is a function or a curve given by one (`constrain_target { graph:
/// expr }`): `x` is what was asked and `y` the expression there (a
/// function's, held in its domain, ADR 0049; the other way round for a
/// flipped curve's, ADR 0092). None for any other constraint.
fn ride_graph(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    [raw_x, raw_y]: [Port; 2],
    c: &Member,
) -> Result<Option<[Wire; 3]>> {
    let (p, attract) = match c.component_type {
        ComponentType::ConstrainTo => {
            let a = super::constrain_to::Attrs::of(&c.record);
            match a.children.value {
                ChildValue::Reference(p) => (p, false),
                _ => return Ok(None),
            }
        }
        // In a region, or at a graph, which has no inside, as
        // `<constrainTo>` holds it, as in the current core.
        ComponentType::ConstrainToInterior => {
            let a = super::constrain_to_interior::Attrs::of(&c.record);
            match a.children.value {
                ChildValue::Reference(p) => (p, false),
                _ => return Ok(None),
            }
        }
        ComponentType::AttractTo => {
            let a = super::attract_to::Attrs::of(&c.record);
            match a.children.value {
                ChildValue::Reference(p) => (p, true),
                _ => return Ok(None),
            }
        }
        _ => return Ok(None),
    };
    // A target that is no constraint target itself (a repeat of points)
    // rides no graph: the constraint program reads its points.
    let target = match ctx.constrain_target(p) {
        Ok(target) => target,
        Err(Error::Unsupported(_)) => return Ok(None),
        Err(error) => return Err(error),
    };
    match target {
        ConstrainTarget::Graph { .. } => {}
        // Held in a region by its own wiring, as a graph is ridden.
        ConstrainTarget::Region { x_axis, flipped } => {
            if attract {
                return Err(Error::Unsupported("<attractTo> a region".into()));
            }
            return super::region_between_curves::ride_region(
                ctx,
                wiring,
                [raw_x, raw_y],
                p,
                x_axis,
                flipped,
            )
            .map(Some);
        }
        _ => return Ok(None),
    }
    // Attracted to it, or to its nearest point: a constraint among others
    // (`Program::targets`).
    if attract || nearest_as_curve(ctx, p)? {
        return Ok(None);
    }
    let [x, y] = on_graph(ctx, wiring, [raw_x, raw_y], p, target, None)?;
    Ok(Some([x, y, Wire::constant(1.0)]))
}

/// Whether a point constrained to the function or curve `p` names goes to
/// the nearest point of its graph (`nearestPointAsCurve`), not the one it
/// is over: as written on it, else, of a curve, on its function.
fn nearest_as_curve(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Result<bool> {
    use crate::components::geometry::curve as plain;
    use crate::components::values::{curve as function, function_operators, piecewise_function};
    let Some((ty, record)) = ctx.target_record(p)? else {
        return Ok(false);
    };
    let of_function = |ty: ComponentType, record: &Record| match ty {
        ComponentType::Function | ComponentType::Derivative => {
            function::Attrs::of(record).nearestPointAsCurve
        }
        ComponentType::PiecewiseFunction => {
            piecewise_function::Attrs::of(record).nearestPointAsCurve
        }
        ComponentType::ClampFunction | ComponentType::WrapFunctionPeriodic => {
            function_operators::Attrs::of(record).nearestPointAsCurve
        }
        _ => None,
    };
    let written = match ty {
        ComponentType::Curve
        | ComponentType::CurveThroughLive
        | ComponentType::EquilibriumCurve => {
            let attrs = plain::Attrs::of(&record);
            match (&attrs.nearestPointAsCurve, attrs.functions.first()) {
                (None, Some(member)) => of_function(member.component_type, &member.record),
                (None, None) => {
                    let nodes = attrs.children.unwrap_or_default();
                    let toks = ctx.target_tokens(p, &nodes)?;
                    return match toks[..] {
                        [Token::Cell(f)] if f != p => nearest_as_curve(ctx, f),
                        _ => Ok(false),
                    };
                }
                (written, _) => *written,
            }
        }
        _ => of_function(ty, &record),
    };
    match written {
        None => Ok(false),
        Some(Some(on)) => Ok(on),
        Some(None) => Err(Error::Unsupported(
            "constrainTo what has a `nearestPointAsCurve` that is no literal: it decides how the point is held"
                .into(),
        )),
    }
}

/// The place on the graph of `target`, what `p` names, that is nearest a
/// point at `[raw_x, raw_y]` in `scales`, when given, else that it is over: `x` as it is and `y` the expression there (a
/// function's, held in its domain, ADR 0049; the other way round for a
/// flipped curve's, ADR 0092), as the current core's `nearestPoint` of a
/// function has it.
fn on_graph(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    [raw_x, raw_y]: [Port; 2],
    p: RefId,
    target: ConstrainTarget,
    scales: Option<[Arg; 2]>,
) -> Result<[Wire; 2]> {
    let ConstrainTarget::Graph {
        expr,
        function,
        flipped,
    } = target
    else {
        return Err(Error::Internal("a place on what is no graph".into()));
    };
    // As the curve's `flipFunction` says (#3010): the place on each graph,
    // the one of what it says.
    let flipped = match flipped {
        Flipped::No => false,
        Flipped::Yes => true,
        Flipped::AsSaid => {
            let on = Source::reference(ctx.with_prop(p, "flipFunction")?);
            let on = wiring.hidden(on);
            let mut place = |wiring: &mut ElemWiring, flipped: Flipped| {
                let target = ConstrainTarget::Graph {
                    expr,
                    function,
                    flipped,
                };
                on_graph(ctx, wiring, [raw_x, raw_y], p, target, scales)
            };
            let across = place(wiring, Flipped::No)?.map(|w| wiring.hidden_wire(w));
            let along = place(wiring, Flipped::Yes)?.map(|w| wiring.hidden_wire(w));
            return Ok(
                [0, 1].map(|j| Wire::own(super::curve::chosen(wiring, on, [across[j], along[j]])))
            );
        }
    };
    // What an evaluation of a function reads: its formula, or an
    // interpolated function's pieces (`evalExpr`, ADR 0095).
    let evaluated = match ctx.reference_type(p)? {
        Some(ty) if function && ty.prop_index("evalExpr").is_some() => "evalExpr",
        _ => expr,
    };
    let mut refs = |wiring: &mut ElemWiring, props: &[&'static str]| -> Result<Vec<Port>> {
        props
            .iter()
            .map(|pr| Ok(wiring.hidden(Source::reference(ctx.with_prop(p, pr)?))))
            .collect()
    };
    if !function {
        // Riding the target's graph: `x` is what was asked and `y` the
        // target's expression there.
        let f = refs(wiring, &[expr])?;
        return Ok([
            Wire::own(raw_x),
            Wire::computed(OpSpec::Sym(SymKind::EvalAt), vec![f[0], raw_x]),
        ]);
    }
    // A function's (ADR 0049): `x` held in its domain, `y` the function
    // there, as an evaluation of it reads it.
    let mut props = vec![evaluated];
    props.extend(crate::components::FUNCTION_PROPS);
    let f = refs(wiring, &props)?;
    // A curve's, held to what is drawn: from its written `parMin` to its
    // written `parMax` (curve.constraint-target, #5302).
    let mut ends = [None; 2];
    if matches!(
        ctx.target_record(p)?,
        Some((
            ComponentType::Curve
                | ComponentType::CurveThroughLive
                | ComponentType::EquilibriumCurve,
            _
        ))
    ) {
        for (end, name) in ends.iter_mut().zip(["parMin", "parMax"]) {
            if ctx.target_writes_number(p, name) {
                let port = Source::reference(ctx.with_prop(p, name)?);
                *end = Some(wiring.hidden(port));
            }
        }
    }
    let domain = super::curve::drawn_domain(wiring, [f[2], f[3], f[4], f[5]], ends);
    // Flipped (ADR 0092), the function is of `y`: `y` is what was asked,
    // held in the domain, and `x` the function there.
    let of = crate::components::values::curve::one_piece(wiring, f[0], f[1], domain);
    let mut args = vec![Arg::Own(raw_x), Arg::Own(raw_y)];
    args.extend(scales.unwrap_or([Arg::Const(1.0); 2]));
    let range = if flipped {
        ["ymin", "ymax"]
    } else {
        ["xmin", "xmax"]
    };
    match graph_props(ctx, range) {
        Some(range) => args.extend(range.map(|s| Arg::Own(wiring.hidden(s)))),
        None => args.extend([Arg::Const(NO_VALUE); 2]),
    }
    args.extend(of.iter().map(|&port| Arg::Own(port)));
    // Over the point asked, where the function has a value there.
    if scales.is_none() {
        let on = OpSpec::Sym(SymKind::OnFunction { flipped });
        let x = wiring.hidden(Source::op(on, args));
        return Ok([
            Wire::own(x),
            Wire::own(wiring.hidden(Source::Flow(Flow::VecOut(x, 1)))),
        ]);
    }
    let along = wiring.hidden(Source::op(
        OpSpec::Sym(SymKind::NearestAlong { flipped }),
        args,
    ));
    let mut eval = vec![along];
    eval.extend(of);
    let across = Wire::computed(OpSpec::Sym(SymKind::EvalFunction), eval);
    let along = Wire::own(along);
    Ok(if flipped {
        [across, along]
    } else {
        [along, across]
    })
}

/// The point of the parametric curve `p` names nearest the point asked,
/// `[raw_x, raw_y]`, distances in `scales` (#5258): its x and y, over its
/// parameter from `parMin` to `parMax`, each coordinate its function's
/// value there (ADR 0092).
fn on_parametric(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    [raw_x, raw_y]: [Port; 2],
    p: RefId,
    scales: [Arg; 2],
) -> Result<[Wire; 2]> {
    let port = |ctx: &mut PlanCtx<'_, '_>, wiring: &mut ElemWiring, name: &'static str| {
        Ok::<_, Error>(wiring.hidden(Source::reference(ctx.with_prop(p, name)?)))
    };
    let mut args = vec![Arg::Own(raw_x), Arg::Own(raw_y)];
    args.extend(scales);
    // A function returning a pair: its graph a curve from -10 to 10, as a
    // curve's parameter runs where none is written, each coordinate an
    // entry of its formula in its variable and over its domain.
    if ctx.reference_type(p)? == Some(ComponentType::Function) {
        let entries = match ctx.target_record(p)? {
            Some((_, record)) => {
                crate::components::values::curve::tuple_coordinates(ctx, p, &record)?
            }
            None => None,
        };
        let Some(entries) = entries.filter(|e| e.len() == 2) else {
            return Err(Error::Unsupported("constrainTo this <function>".into()));
        };
        args.extend([Arg::Const(-10.0), Arg::Const(10.0)]);
        let var = wiring.hidden(Source::reference(ctx.with_prop(p, "variable")?));
        let mut domain = Vec::with_capacity(4);
        for name in &crate::components::FUNCTION_PROPS[1..] {
            domain.push(wiring.hidden(Source::reference(ctx.with_prop(p, name)?)));
        }
        let domain: [Port; 4] = domain.try_into().expect("four domain props");
        for entry in entries {
            // Its formula read here: a reference in it would be read from
            // where the point is, so one is refused.
            if entry.iter().any(|t| matches!(t, Token::Cell(_))) {
                return Err(Error::Unsupported(
                    "constrainTo a <function> of a pair whose formula holds a reference".into(),
                ));
            }
            let expr = ctx.sym_tokens(&entry)?;
            let expr = wiring.hidden(expr);
            let of = crate::components::values::curve::one_piece(wiring, expr, var, domain);
            args.extend(of.into_iter().map(Arg::Own));
        }
        let at = wiring.hidden(Source::op(OpSpec::Sym(SymKind::NearestOnCurve), args));
        return Ok([
            Wire::own(at),
            Wire::own(wiring.hidden(Source::Flow(Flow::VecOut(at, 1)))),
        ]);
    }
    for name in ["parMin", "parMax"] {
        args.push(Arg::Own(port(ctx, wiring, name)?));
    }
    // Each coordinate's function: its expression, variable and domain.
    const FUNCTIONS: [[&str; 6]; 2] = [
        [
            "functionExpr",
            "variable",
            "domainMin",
            "domainMax",
            "domainMinClosed",
            "domainMaxClosed",
        ],
        [
            "functionExpr2",
            "variable2",
            "domainMin2",
            "domainMax2",
            "domainMinClosed2",
            "domainMaxClosed2",
        ],
    ];
    for [expr, var, lo, hi, lo_closed, hi_closed] in FUNCTIONS {
        let (expr, var) = (port(ctx, wiring, expr)?, port(ctx, wiring, var)?);
        let domain = [
            port(ctx, wiring, lo)?,
            port(ctx, wiring, hi)?,
            port(ctx, wiring, lo_closed)?,
            port(ctx, wiring, hi_closed)?,
        ];
        let of = crate::components::values::curve::one_piece(wiring, expr, var, domain);
        args.extend(of.into_iter().map(Arg::Own));
    }
    let at = wiring.hidden(Source::op(OpSpec::Sym(SymKind::NearestOnCurve), args));
    Ok([
        Wire::own(at),
        Wire::own(wiring.hidden(Source::Flow(Flow::VecOut(at, 1)))),
    ])
}

/// The point of the spline of the `<curve>` `p` names, of `n` through
/// points, nearest the point asked, `[raw_x, raw_y]`, distances in
/// `scales` (#5258): its x and y, over its parameter from `parMin` to
/// `parMax`, past an end where it is extrapolated, as it is drawn
/// ([`SymKind::SampleBezier`]).
fn on_spline(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    [raw_x, raw_y]: [Port; 2],
    p: RefId,
    scales: [Arg; 2],
    n: usize,
    uniform: bool,
) -> Result<[Wire; 2]> {
    let mut port = |ctx: &mut PlanCtx<'_, '_>, name: &'static str| -> Result<Port> {
        Ok(wiring.hidden(Source::reference(ctx.with_prop(p, name)?)))
    };
    let mut args = vec![Arg::Own(raw_x), Arg::Own(raw_y)];
    args.extend(scales);
    for name in ["parMin", "parMax", "splineTension"] {
        args.push(Arg::Own(port(ctx, name)?));
    }
    // Each through point, then its control vectors, toward the previous
    // point and toward the next (ADR 0091).
    let through = ctx.with_prop(p, "throughPoints")?;
    let ty = ctx.reference_type(p)?.unwrap_or(ComponentType::Curve);
    let mut sides = Vec::with_capacity(2);
    for name in ["previousControls", "nextControls"] {
        let Some(side) = ctx.with_sequence(p, ty, name) else {
            return Err(Error::Unsupported(format!(
                "a constraint to a <{}>",
                ty.tag()
            )));
        };
        sides.push(side);
    }
    // Of points a value counts, the first `n`, those past the count none of
    // the spline's (#5262).
    let live = ty.live_len().and_then(|i| {
        let count = ctx.with_private_prop(p, ty, ty.prop_defs()[i].name)?;
        Some(wiring.hidden(Source::reference(count)))
    });
    if let Some(live) = live {
        wiring.caps(live, n, super::curve::MOST_LIVE);
    }
    for k in 0..n {
        let points = [
            GivenPoint::Item(through, k),
            GivenPoint::Item(sides[0], k),
            GivenPoint::Item(sides[1], k),
        ];
        for at in points {
            for j in 0..2 {
                args.push(Arg::Own(wiring.hidden(at.coord(j))));
            }
        }
        args.push(match live {
            None => Arg::Const(crate::program::bezier_controls::BOTH),
            Some(live) => Arg::Own(super::curve::within_live(wiring, k, live)),
        });
    }
    let flags = ["extrapolateBackward", "extrapolateForward"];
    for name in flags {
        let r = ctx.with_prop(p, name)?;
        args.push(Arg::Own(wiring.hidden(Source::reference(r))));
    }
    // The graph's edges, where a parabola past an end turns back.
    match graph_props(ctx, ["xmin", "xmax", "ymin", "ymax"]) {
        Some(bounds) => args.extend(bounds.map(|b| Arg::Own(wiring.hidden(b)))),
        None => args.extend([Arg::Const(NO_VALUE); 4]),
    }
    let at = wiring.hidden(Source::op(
        OpSpec::Sym(SymKind::NearestOnSpline { uniform }),
        args,
    ));
    Ok([
        Wire::own(at),
        Wire::own(wiring.hidden(Source::Flow(Flow::VecOut(at, 1)))),
    ])
}

#[cfg(all(test, feature = "testing"))]
#[path = "point.spec.rs"]
mod spec;

/// The error of a constraint whose target holds no point: one that advises.
fn no_target(error: Error) -> Error {
    match error {
        Error::Unsupported(message) => Error::UnsupportedFor {
            reason: "constrainTarget",
            message,
        },
        other => other,
    }
}

/// The coordinate attributes of `overrides` that are written, as a
/// message names them (`x`, `y`, `z`).
fn written_coordinates<T>(overrides: &[Option<T>]) -> Vec<&'static str> {
    ["`x`", "`y`", "`z`"]
        .into_iter()
        .zip(overrides)
        .filter_map(|(name, a)| a.is_some().then_some(name))
        .collect()
}

/// Whether `p` names a math input whose starting value, as written, is one
/// coordinate: not blank, and no tuple or vector (`5`, not `(4,5)`); or an
/// entry an input picks of a list of maths, one of which is one.
pub(super) fn input_starts_one_coordinate(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> bool {
    matches!(ctx.reference_type(p), Ok(Some(ComponentType::MathInput)))
        && ctx
            .input_start_text(p)
            .is_some_and(|t| !t.trim().is_empty() && !t.contains(','))
        // An entry of a list an input picks, which may be one (#4608).
        || ctx.entry_may_be_one_coordinate(p)
}

/// An info at each of a grid's settings a reader can clear, at the
/// constraint `node`: the point isn't held to the grid meanwhile
/// (point.md, DIAGNOSTICS-2.9, #5180).
fn grid_infos(
    ctx: &mut PlanCtx<'_, '_>,
    node: crate::dast::NodeId,
    named: &[(&str, &Option<Source>)],
) {
    for &(name, source) in named {
        if let Some(source) = source {
            super::info_at_if_reader_clears(
                ctx,
                node,
                name,
                source,
                f64::is_finite,
                "the point isn't held to the grid",
            );
        }
    }
}
