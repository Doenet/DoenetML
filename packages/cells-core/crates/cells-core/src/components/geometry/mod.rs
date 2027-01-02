//! Point, circle, line, line segment, ray, vector, polygon, triangle,
//! rectangle, polyline and point list, and what is derived from them (a
//! best-fit line, an intersection, a parabola, an equilibrium point or
//! line, an endpoint), with what they share: the default
//! points of a line and a segment, a ray's and a vector's two points and
//! offset (`pair`), and the limits on a polygon's vertices.

use super::define::*;
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::error::{Error, Result};

/// What `p`, the one reference a point or a vector holds, names: where that
/// is a group of a conditional, the case shown, as the conditional named
/// itself is (LISTS-2.4, #4896).
fn case_shown(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> RefId {
    match ctx.ref_kind(p) {
        None => ctx.stand_in(p).unwrap_or(p),
        Some(_) => p,
    }
}

/// Whether reference `p` names a `<math>` or a `<coords>` whose content is
/// one number: as a point, one coordinate (#2989).
fn names_one_number(ctx: &PlanCtx<'_, '_>, p: RefId) -> bool {
    ctx.ref_kind(p) == Some(ValueKind::Math)
        && match ctx.ref_elem_type(p) {
            Some(ty) if ty.tag() == "coords" => true,
            Some(ty) => ty.tag() == "math" && !ctx.names_live_math(p),
            None => false,
        }
        && ctx.ref_content_one_number(p, Numbers::Lowered)
}

/// An error about a curve or a polygon that can never draw anything, as it
/// is given no points: at the tag, or at `attr` written empty. None in a
/// `<setup>`, where it may be there to be extended, nor where `attr` names
/// a list that is empty for now (curve.through, polygon.vertices, #6018).
fn error_if_never_drawn(ctx: &mut PlanCtx<'_, '_>, attr: &str) {
    let literal = ctx.written_attr_text(attr);
    // Points written in it are told of where they are (DIAGNOSTICS-2.3).
    let misplaced = ctx.content_nodes_of(None).into_iter().any(|n| {
        let tag = ctx.lone_element(&[n]);
        !matches!(
            tag.as_deref(),
            Some("label" | "shortDescription" | "description")
        )
    });
    if misplaced
        || ctx.within(|ty| ty == ComponentType::Setup)
        || ctx.attr_emptied(attr)
        || literal.is_none()
            && (ctx.written_attr_nodes(attr).is_some()
                || ctx.extend_attr_written(attr) && ctx.extend_attr_text(attr).is_none())
    {
        return;
    }
    ctx.error_not_boxing(&match literal {
        Some(_) => Error::EmptyAttribute { attr: attr.into() },
        None => Error::MissingAttribute {
            tag: ctx.component_type().tag().into(),
            attr: attr.into(),
            why: "it has no points to draw without it".into(),
        },
    });
}

/// An info at load where a position is read from what a reader enters,
/// at attribute `attr`, or the element's content with none: while that
/// isn't coordinates, the object isn't drawn (DIAGNOSTICS-2.9, #5180).
/// A point's `coords`, a line's `equation`, a circle's `center`, a
/// segment's `endpoints`, vertices, a vector's head, tail and
/// displacement, points a curve goes through.
pub(crate) fn info_if_position_from_input(ctx: &mut PlanCtx<'_, '_>, attr: Option<&str>) {
    if ctx.position_reads_an_input(attr) {
        info_position_from_input(ctx, attr);
    }
}

/// [`info_if_position_from_input`]'s info, where the position at `attr`
/// is known to read an input.
pub(crate) fn info_position_from_input(ctx: &mut PlanCtx<'_, '_>, attr: Option<&str>) {
    let tag = ctx.component_type().tag();
    let message = match attr {
        Some(name) => format!(
            "`{name}` is read from what a reader enters: while that isn't coordinates, this `<{tag}>` isn't drawn"
        ),
        None => format!(
            "This `<{tag}>`'s position is read from what a reader enters: while that isn't coordinates, it isn't drawn"
        ),
    };
    ctx.info_at_attribute(
        attr,
        "cells-position-from-input",
        &message,
        &[
            ("attribute", attr.unwrap_or("content").to_string()),
            ("componentType", tag.to_string()),
        ],
    );
}

/// An info at attribute `name`, at load, where its value `source` is read
/// from what a reader enters and they can clear it, or make it a value
/// `valid` refuses, which leaves the shape blank (DIAGNOSTICS-2.9, #5180):
/// a circle's `radius`, a line's `slope`, a grid's settings. `effect`
/// says what it does meanwhile. A slider of values `valid` takes gives
/// none.
fn info_if_reader_clears(
    ctx: &mut PlanCtx<'_, '_>,
    name: &str,
    source: Option<&Source>,
    valid: impl Fn(f64) -> bool,
    effect: &str,
) {
    let Some(source) = source else { return };
    if ctx.written_attr_nodes(name).is_some()
        && ctx.input_may_leave_invalid(source, valid).is_some()
    {
        let (message, args) = clears(name, effect);
        ctx.info_at_attribute(Some(name), "cells-setting-default", &message, &args);
    }
}

/// The info's message and arguments: `name` blank meanwhile, `effect`.
fn clears(name: &str, effect: &str) -> (String, Vec<(&'static str, String)>) {
    (
        format!("`{name}` is read from what a reader enters: while it is blank, {effect}"),
        crate::diagnostics::meanwhile_args(name, crate::diagnostics::Meanwhile::Blank),
    )
}

/// [`info_if_reader_clears`] at node `node`'s attribute `name`, written
/// with `source`: a member the element plans (a point's grid).
pub(crate) fn info_at_if_reader_clears(
    ctx: &mut PlanCtx<'_, '_>,
    node: crate::dast::NodeId,
    name: &str,
    source: &Source,
    valid: impl Fn(f64) -> bool,
    effect: &str,
) {
    if ctx.input_may_leave_invalid(source, valid).is_some() {
        let (message, args) = clears(name, effect);
        ctx.info_at_attribute_of(node, Some(name), "cells-setting-default", &message, &args);
    }
}

/// A warning at attribute `attr` where the points of one of `pairs` are
/// written at one place, which leaves the side between them no direction,
/// so the shape has no measure and isn't drawn (angle.degenerate,
/// regularPolygon.degenerate).
fn warn_if_one_place(ctx: &mut PlanCtx<'_, '_>, attr: &str, pairs: &[[&GivenPoint; 2]]) {
    let same = |[p, q]: &[&GivenPoint; 2]| matches!((p.literal(), q.literal()), (Some(p), Some(q)) if p == q);
    if !pairs.iter().any(same) {
        return;
    }
    let tag = ctx.component_type().tag();
    let message = match tag {
        "angle" => {
            "A point on a side of this `<angle>` is the same point as its vertex, so the angle has no measure and is not drawn."
        }
        _ => {
            "The two vertices this `<regularPolygon>` is given are the same point, so they do not make a polygon."
        }
    };
    let args = [("componentType", tag.to_string())];
    ctx.warn_at_attribute(attr, "cells-shape-points-coincide", message, &args);
}

/// The blank point that attribute `name` gives where a number is written
/// for it (`center="3"`), a point of one coordinate: an error at the
/// attribute, and the shape is made, not drawn (#4070). None for any other.
fn number_for_a_point(
    ctx: &mut PlanCtx<'_, '_>,
    name: &'static str,
    given: &Option<PointAttr>,
) -> Option<GivenPoint> {
    use crate::Error;
    let Some(PointAttr::OtherDims(coords, Error::BadMath { text, .. })) = given else {
        return None;
    };
    if coords.len() != 1 || text.trim().parse::<f64>().is_err() {
        return None;
    }
    let error = Error::BadMath {
        text: text.clone(),
        reason: crate::error::NO_POINT.into(),
    };
    ctx.error_not_boxing(&error.at_attr(name));
    // The blank, which shows as one (ADR 0046).
    let blank = || Source::constant(crate::program::MISSING);
    Some(GivenPoint::Tuple([blank(), blank()]))
}

/// The point `given` for attribute `name` of a shape drawn in the plane:
/// one of three coordinates, written or named by a reference, loses its
/// third, with a warning at the attribute (#2989, #4072).
fn in_plane(
    ctx: &mut PlanCtx<'_, '_>,
    name: &'static str,
    given: Option<PointAttr>,
) -> Result<Option<GivenPoint>> {
    let point = match given {
        Some(PointAttr::OtherDims(coords, _)) if coords.len() == 3 => {
            let mut coords = coords.into_iter();
            GivenPoint::Tuple([(); 2].map(|()| coords.next().expect("three coordinates")))
        }
        Some(PointAttr::Point(GivenPoint::Ref(p))) if ctx.names_three(p) => GivenPoint::Ref(p),
        Some(PointAttr::Point(GivenPoint::Ref(p))) if let Some(xy) = ctx.pair_of_a_triple(p) => {
            GivenPoint::Tuple(xy.map(Source::reference))
        }
        given => return given.map(PointAttr::point).transpose(),
    };
    let message = format!(
        "the third coordinate of `{name}` is dropped: a {} is in the plane",
        ctx.component_type().tag()
    );
    let args = [
        ("reason", "attribute".to_string()),
        ("attribute", name.to_string()),
    ];
    let _ = ctx.warn_at_attribute(name, "cells-dropped-coordinate", &message, &args);
    Ok(Some(point))
}

/// The points `pieces` give, as [`PlanCtx::point_entries`], at most `max`;
/// an entry written as an array or a set (`[3, 4]`) isn't coordinates: a
/// blank point, with a warning at the list naming it and the tuple to
/// write (DIAGNOSTICS-2.3, #3327, #4868).
fn list_points(
    ctx: &mut PlanCtx<'_, '_>,
    pieces: Vec<ListPiece>,
    max: f64,
) -> Result<Vec<GivenPoint>> {
    let mut out = Vec::with_capacity(pieces.len());
    let mut run = Vec::new();
    for piece in pieces {
        if let ListPiece::Text(text) = &piece
            && let Some((kind @ ("array" | "set"), suggestion)) = point::not_coordinates(text)
        {
            out.extend(ctx.point_entries(std::mem::take(&mut run), f64::INFINITY)?);
            // Named as written: `<list type="point">` a `<list>`.
            if let Some(ty) = ComponentType::from_tag(ctx.record().tag()) {
                point::warn_not_coordinates(ctx, ty, None, text, kind, suggestion);
            }
            let blank = || Source::constant(crate::program::MISSING);
            out.push(GivenPoint::Tuple([blank(), blank()]));
        } else {
            run.push(piece);
        }
    }
    out.extend(ctx.point_entries(run, f64::INFINITY)?);
    if max < out.len() as f64 {
        out.truncate(if max < 1.0 { 0 } else { max.floor() as usize });
    }
    Ok(out)
}

/// Warns, at a list of points or vectors of two coordinates each, that it
/// drops the third of those of three among `pieces`, elements written in
/// it or references (#2989): a list of literals and references of any
/// dimension keeps each its own (`settle_spatial_point_lists`).
fn warn_of_dropped_entries(ctx: &mut PlanCtx<'_, '_>, pieces: &[ListPiece]) {
    // An interval, written in the list or named whole, is no coordinates:
    // the entry it gives is blank, a type mix at it (VALUES-1.4, #3311).
    for piece in pieces {
        if let ListPiece::Reference(p) | ListPiece::Element(p) = *piece
            && ctx.ref_prop_name(p).is_none()
            && ctx.reference_type(p).ok().flatten() == Some(ComponentType::Interval)
        {
            let message = match ctx.text_written_at(p) {
                Some(written) => format!(
                    "{written} is an interval, which isn't coordinates, so it is a blank here"
                ),
                None => "an interval isn't coordinates, so it is a blank here".to_string(),
            };
            ctx.type_mix(Some(p), &message);
        }
    }
    let three = pieces.iter().any(
        |p| matches!(p, ListPiece::Reference(p) | ListPiece::Element(p) if ctx.names_three(*p)),
    );
    if three {
        ctx.warn_with(
            "cells-dropped-coordinate",
            "a point of this list has a third coordinate, which is dropped: this list reads two",
            &[("reason", "list".to_string())],
        );
    }
}

pub(crate) mod angle;
pub(crate) mod capped_point_list;
pub mod circle;
mod drag;
pub mod line;
mod pair;
pub mod point;
pub(crate) mod point_list;
pub(crate) mod point_list_entry;
pub mod polygon;
pub mod polyline;
pub(crate) mod ray;
pub(crate) mod rectangle;
pub(crate) mod regular_polygon;
pub mod segment;
pub(crate) mod triangle;
pub(crate) mod vector;
pub(crate) mod vector_list;

pub(crate) mod best_fit_line;
pub(crate) mod curve;
pub(crate) mod endpoint;
pub(crate) mod equilibrium_curve;
pub(crate) mod equilibrium_line;
pub(crate) mod equilibrium_point;
pub(crate) mod intersection;
pub(crate) mod over_iterations;
pub(crate) mod parabola;
// A slope field and a vector field (ADR 0092).
pub(crate) mod field;

// regions-geometry group
pub(crate) mod cobweb_polyline;
pub(crate) mod pegboard;
pub(crate) mod region_between_curve_x_axis;
pub(crate) mod region_between_curves;
pub(crate) mod region_half_plane;

/// The most vertices of a polygon, and of a rigid one.
pub use crate::limits::{MAX_RIGID_VERTICES, MAX_VERTICES};

/// A line's or segment's default points: a missing first point is (1, 0)
/// and a missing second one (0, 0); a direction-based line's first point
/// is the latter.
pub(crate) const DEFAULT_FIRST_POINT: [f64; 2] = [1.0, 0.0];
pub(crate) const DEFAULT_SECOND_POINT: [f64; 2] = [0.0, 0.0];

pub(crate) mod constrain_to {
    use super::*;

    component! {
        /// `<constrainTo>$c</constrainTo>` among a point's constraints: the
        /// point is projected onto what the reference names, or onto the
        /// nearest of several (`<constrainTo>$l1 $l2</constrainTo>`). Only
        /// ever a member of a point's `constraints` group (ADR 0080).
        tags: ["constrainTo"],
        flags: [owned],
        // Where it is named, its attributes read back (`named_in_owner`).
        props {
            relativeToGraphScales: by_planner { boolean },
        }
        attributes {
            relativeToGraphScales: Bool(false),
        }
        children: Value,
        owner: Point,
        planner: Plan(plan),
    }

    /// Its props, where it is named in its point.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let a = Attrs::of(ctx.record());
        let mut wiring = ElemWiring::of(ComponentType::ConstrainTo);
        wiring.set_planned(Planned {
            relativeToGraphScales: Wire::constant(f64::from(a.relativeToGraphScales)),
        });
        Ok(wiring)
    }
}

pub(crate) mod attract_to {
    use super::*;

    component! {
        /// `<attractTo threshold="0.5">$c</attractTo>` among a point's
        /// constraints: the point is projected onto what the reference
        /// names (the nearest of several) when it is within `threshold` of
        /// it, else left where it is. Only ever a member of a point's
        /// `constraints` group (ADR 0080).
        tags: ["attractTo"],
        flags: [owned],
        // Where it is named, its attributes read back, as the current
        // core's (`named_in_owner`): its threshold, as written, else a
        // fiftieth of the graph's scale when measured in it, else half a
        // unit, as its point reads it.
        props {
            threshold: by_planner,
            relativeToGraphScales: by_planner { boolean },
        }
        attributes {
            threshold: Scalar,
            relativeToGraphScales: Bool(false),
        }
        children: Value,
        owner: Point,
        planner: Plan(plan),
    }

    /// Its props, where it is named in its point.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let a = Attrs::of(ctx.record());
        let default = if a.relativeToGraphScales && ctx.parent_in_graph() {
            0.02
        } else {
            0.5
        };
        let mut wiring = ElemWiring::of(ComponentType::AttractTo);
        let threshold_t =
            super::read_back_threshold(&mut wiring, attr::threshold, a.threshold, default);
        wiring.set_planned(Planned {
            threshold: threshold_t,
            relativeToGraphScales: Wire::constant(f64::from(a.relativeToGraphScales)),
        });
        Ok(wiring)
    }
}

/// A constraint's attribute read back as a prop where it is named in its
/// point (`named_in_owner`): as written, else `default`; a change of it is
/// kept, which its point reads (ATTRIBUTES-2.1, #5625).
fn read_back(id: Attr, source: Option<Source>, default: f64) -> Wire {
    Wire::attr(id, source).unwrap_or_else(|| Wire::given_by(id, default))
}

/// A threshold read back as [`read_back`] does, a negative one read as not
/// written, and one asked for refused (INTERACTION-2.5, #5605).
fn read_back_threshold(
    wiring: &mut ElemWiring,
    id: Attr,
    source: Option<Source>,
    default: f64,
) -> Wire {
    let p = wiring.hidden_wire(read_back(id, source, default));
    Source::computed_k(OpSpec::NonNegTo, p, default).into()
}

/// What a setting of a drawing takes (#5234): a finite number, one other
/// than 0 (a spacing, `dx`), or one not below 0 (a count, `numPoints`).
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Takes {
    /// A finite number.
    Number,
    /// A number, infinite too (a curve's `parMin`).
    Extended,
    /// A number other than 0.
    NonZero,
    /// A finite number, 0 or more.
    NotNegative,
}

impl Takes {
    /// Whether `v` is one it takes.
    fn takes(self, v: f64) -> bool {
        match self {
            Takes::Number => v.is_finite(),
            Takes::Extended => !v.is_nan(),
            Takes::NonZero => v.is_finite() && v != 0.0,
            Takes::NotNegative => v.is_finite() && v >= 0.0,
        }
    }
}

/// Whether setting `name` holds for good a value it doesn't [`Takes`]:
/// then an error where written, a warning where a reference gives it
/// (DIAGNOSTICS-2.8, #5234). One written empty has its warning already.
pub(crate) fn refuse_untaken(ctx: &mut PlanCtx<'_, '_>, name: &str, takes: Takes) -> bool {
    let Some(text) = ctx.attr_fixed_text(name) else {
        return false;
    };
    if !text.trim().is_empty()
        && !crate::compile::constant_math(text.trim()).is_some_and(|v| takes.takes(v))
    {
        let literal = ctx
            .written_attr_nodes(name)
            .is_some_and(|nodes| ctx.literal_text(&nodes).is_some());
        let (wants, wanted) = match takes {
            Takes::Number | Takes::Extended => ("a number", "number"),
            Takes::NonZero => ("a number other than 0", "nonZero"),
            Takes::NotNegative => ("a number 0 or more", "notNegative"),
        };
        let message = format!(
            "`{name}` can't be `{}`, so it is ignored. It takes {wants}.",
            text.trim()
        );
        let args = [
            ("attribute", name.to_string()),
            ("value", text.trim().to_string()),
            ("wanted", wanted.to_string()),
        ];
        let code = "cells-bad-attribute-value";
        if literal {
            ctx.error_at_attribute(name, code, &message, &args);
        } else {
            ctx.warn_at_attribute(name, code, &message, &args);
        }
        return true;
    }
    false
}

/// A setting `name` of a drawing written as `written`, as the drawing
/// uses it: the value where it [`Takes`] it, else `default`, the default
/// when none is written; a reader's value too, read as not written while
/// it is one it doesn't take (DIAGNOSTICS-2.8, #5234). One the DoenetML
/// fixes that it doesn't take is an error where written, a warning where
/// a reference gives it; one written empty has its warning already.
pub(crate) fn setting(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    name: &str,
    written: Option<Source>,
    default: f64,
    takes: Takes,
) -> Wire {
    let Some(written) = written else {
        return Wire::constant(default);
    };
    refuse_untaken(ctx, name, takes);
    // Each step inverts, so a change asked of the setting writes what it
    // reads, a value it takes.
    let x = wiring.hidden(written);
    let x = match takes {
        Takes::Number | Takes::Extended => x,
        Takes::NonZero => wiring.hidden(Source::computed_k(OpSpec::ZeroTo, x, default)),
        Takes::NotNegative => {
            let finite = wiring.hidden(Source::computed_k(OpSpec::FiniteTo, x, default));
            wiring.hidden(Source::computed_k(OpSpec::NonNegTo, finite, default))
        }
    };
    Source::computed_k(OpSpec::FiniteTo, x, default).into()
}

/// The diagnostics of threshold `name` of node `node`, a point's
/// constraint or a member the element plans, written with `source`: one
/// the DoenetML fixes negative, an error where written, a warning where a
/// reference gives it; one a reader can make negative, an info at load
/// (INTERACTION-2.5, DIAGNOSTICS-2.9, #5605). Either way it is read as not
/// written while it is negative. `reader_info` is false where the
/// attribute has its info already, as one a reader may leave blank.
pub(crate) fn threshold_checks(
    ctx: &mut PlanCtx<'_, '_>,
    node: Option<crate::dast::NodeId>,
    name: &str,
    source: Option<&Source>,
    reader_info: bool,
) {
    let Some(source) = source else { return };
    let fixed = match node {
        Some(node) => ctx.attr_fixed_text_of(node, name),
        None => ctx.attr_fixed_text(name).map(|text| {
            let literal = ctx
                .written_attr_nodes(name)
                .is_some_and(|nodes| ctx.literal_text(&nodes).is_some());
            (text, literal)
        }),
    };
    if let Some((text, literal)) = fixed
        && let Some(v) = crate::compile::constant_math(text.trim())
    {
        if v < 0.0 {
            let message = format!(
                "`{name}` can't be `{}`, so it is ignored. It takes a number 0 or more.",
                text.trim()
            );
            let args = [
                ("attribute", name.to_string()),
                ("value", text.trim().to_string()),
                ("wanted", "notNegative".to_string()),
            ];
            let code = "cells-bad-attribute-value";
            match (node, literal) {
                (Some(node), true) => {
                    ctx.error_at_attribute_of(node, Some(name), code, &message, &args)
                }
                (Some(node), false) => {
                    ctx.warn_at_attribute_of(node, Some(name), code, &message, &args)
                }
                (None, true) => ctx.error_at_attribute(name, code, &message, &args),
                (None, false) => {
                    ctx.warn_at_attribute(name, code, &message, &args);
                }
            }
        }
        return;
    }
    if reader_info && ctx.input_may_leave_invalid(source, |r| r >= 0.0).is_some() {
        let message = format!(
            "`{name}` is read from what a reader enters: while it is negative, it is read as not written"
        );
        let args =
            crate::diagnostics::meanwhile_args(name, crate::diagnostics::Meanwhile::Unwritten);
        let code = "cells-setting-default";
        match node {
            Some(node) => ctx.info_at_attribute_of(node, Some(name), code, &message, &args),
            None => ctx.info_at_attribute(Some(name), code, &message, &args),
        }
    }
}

pub(crate) mod constrain_to_grid {
    use super::*;

    component! {
        /// `<constrainToGrid dx dy xoffset yoffset>` among a point's
        /// constraints: the point snaps to the grid. Only ever a member of a
        /// point's `constraints` group (ADR 0080).
        tags: ["constrainToGrid"],
        flags: [owned],
        // Where it is named, its attributes read back (`named_in_owner`).
        props {
            dx: by_planner,
            dy: by_planner,
            dz: by_planner,
            xOffset: by_planner,
            yOffset: by_planner,
            zOffset: by_planner,
        }
        attributes {
            dx: Scalar,
            dy: Scalar,
            dz: Scalar,
            xoffset: Scalar,
            yoffset: Scalar,
            zoffset: Scalar,
        }
        owner: Point,
        planner: Plan(plan),
    }

    /// Its props, where it is named in its point.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let g = Attrs::of(ctx.record());
        let mut wiring = ElemWiring::of(ComponentType::ConstrainToGrid);
        wiring.set_planned(Planned {
            dx: super::read_back(attr::dx, g.dx, 1.0),
            dy: super::read_back(attr::dy, g.dy, 1.0),
            dz: super::read_back(attr::dz, g.dz, 1.0),
            xOffset: super::read_back(attr::xoffset, g.xoffset, 0.0),
            yOffset: super::read_back(attr::yoffset, g.yoffset, 0.0),
            zOffset: super::read_back(attr::zoffset, g.zoffset, 0.0),
        });
        Ok(wiring)
    }
}

pub(crate) mod attract_to_grid {
    use super::*;

    component! {
        /// `<attractToGrid dx dy xoffset yoffset xThreshold yThreshold
        /// includeGridlines>` among a point's constraints: the point snaps
        /// to a grid point when both coordinates are within their
        /// thresholds of it, or each coordinate to a grid line with
        /// `includeGridlines`. Only ever a member of a point's
        /// `constraints` group (ADR 0080).
        tags: ["attractToGrid"],
        flags: [owned],
        // Where it is named, its attributes read back, as the current
        // core's (`named_in_owner`), with its point's defaults.
        props {
            dx: by_planner,
            dy: by_planner,
            dz: by_planner,
            xOffset: by_planner,
            yOffset: by_planner,
            zOffset: by_planner,
            xThreshold: by_planner,
            yThreshold: by_planner,
            zThreshold: by_planner,
            includeGridlines: by_planner { boolean },
        }
        attributes {
            dx: Scalar,
            dy: Scalar,
            dz: Scalar,
            xoffset: Scalar,
            yoffset: Scalar,
            zoffset: Scalar,
            xthreshold: Scalar,
            ythreshold: Scalar,
            zthreshold: Scalar,
            includeGridlines: Flag(false),
        }
        owner: Point,
        planner: Plan(plan),
    }

    /// Its props, where it is named in its point.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let g = Attrs::of(ctx.record());
        let mut wiring = ElemWiring::of(ComponentType::AttractToGrid);
        let xthreshold_t =
            super::read_back_threshold(&mut wiring, attr::xthreshold, g.xthreshold, 0.2);
        let ythreshold_t =
            super::read_back_threshold(&mut wiring, attr::ythreshold, g.ythreshold, 0.2);
        let zthreshold_t =
            super::read_back_threshold(&mut wiring, attr::zthreshold, g.zthreshold, 0.2);
        wiring.set_planned(Planned {
            dx: super::read_back(attr::dx, g.dx, 1.0),
            dy: super::read_back(attr::dy, g.dy, 1.0),
            dz: super::read_back(attr::dz, g.dz, 1.0),
            xOffset: super::read_back(attr::xoffset, g.xoffset, 0.0),
            yOffset: super::read_back(attr::yoffset, g.yoffset, 0.0),
            zOffset: super::read_back(attr::zoffset, g.zoffset, 0.0),
            xThreshold: xthreshold_t,
            yThreshold: ythreshold_t,
            zThreshold: zthreshold_t,
            includeGridlines: g.includeGridlines.into(),
        });
        Ok(wiring)
    }
}

pub(crate) mod constrain_to_graph {
    use super::*;

    component! {
        /// `<constrainToGraph buffer="0.01"/>` among a point's constraints:
        /// the point is held inside the graph it is in, `buffer` of the
        /// graph's width and height in from its edges. Only ever a member
        /// of a point's `constraints` group (ADR 0080).
        tags: ["constrainToGraph"],
        flags: [owned],
        // Where it is named, its attributes read back (`named_in_owner`).
        props {
            buffer: by_planner,
        }
        attributes {
            buffer: Scalar,
        }
        owner: Point,
        planner: Plan(plan),
    }

    /// Its props, where it is named in its point.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let a = Attrs::of(ctx.record());
        let mut wiring = ElemWiring::of(ComponentType::ConstrainToGraph);
        wiring.set_planned(Planned {
            buffer: super::read_back(attr::buffer, a.buffer, 0.01),
        });
        Ok(wiring)
    }
}

pub(crate) mod constrain_to_interior {
    use super::*;

    component! {
        /// `<constrainToInterior>$c</constrainToInterior>` among a point's
        /// constraints: the point stays where it is inside what the
        /// reference names (a circle, a polygon), and is moved onto its
        /// edge from outside. Only ever a member of a point's
        /// `constraints` group (ADR 0080).
        tags: ["constrainToInterior"],
        flags: [owned],
        // Where it is named, its attribute read back, as `<constrainTo>`'s.
        props {
            relativeToGraphScales: by_planner { boolean },
        }
        attributes {
            relativeToGraphScales: Bool(false),
        }
        children: Value,
        owner: Point,
        planner: Plan(plan),
    }

    /// Its props, where it is named in its point.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let a = Attrs::of(ctx.record());
        let mut wiring = ElemWiring::of(ComponentType::ConstrainToInterior);
        wiring.set_planned(Planned {
            relativeToGraphScales: Wire::constant(f64::from(a.relativeToGraphScales)),
        });
        Ok(wiring)
    }
}

pub(crate) mod constrain_to_angles {
    use super::*;

    component! {
        /// `<constrainToAngles center="(1,1)">0, pi/2</constrainToAngles>`
        /// among a point's constraints: the point moves to the nearest of
        /// the angles (radians) about the center, the origin unless given,
        /// keeping its distance from it, as the current core's
        /// `ConstrainToAngles.js`. Its angles are a list (LISTS-1.6): split
        /// by commas, else by spaces; a reference to a list gives one per
        /// entry. Only ever a member of a point's `constraints` group, or
        /// of another constraint's (ADR 0080).
        tags: ["constrainToAngles"],
        flags: [owned],
        attributes {
            center: Point,
        }
        children: List,
        owner: Point,
    }
}

pub(crate) mod attract_to_angles {
    use super::*;

    component! {
        /// `<attractToAngles threshold="0.3">` among a point's constraints:
        /// [`constrain_to_angles`] only when
        /// that moves the point less than `threshold`, as the current
        /// core's `AttractToAngles.js`.
        tags: ["attractToAngles"],
        flags: [owned],
        attributes {
            center: Point,
            threshold: Scalar,
        }
        children: List,
        owner: Point,
    }
}

// regions-geometry group

pub(crate) mod attract_to_constraint {
    use super::*;

    component! {
        /// `<attractToConstraint threshold="0.5">` around one constraint
        /// among a point's constraints: that constraint's result when it
        /// applied within `threshold` of the point, else the point as it
        /// was, as the current core's `AttractToConstraint.js`. Only ever a
        /// member of a point's `constraints` group, or of another
        /// constraint's (ADR 0080).
        tags: ["attractToConstraint"],
        flags: [owned],
        // Where it is named, its threshold read back, as the current
        // core's (`named_in_owner`): as written, else half a unit.
        props {
            threshold: by_planner,
        }
        attributes {
            threshold: Scalar,
        }
        children: None {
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
        owner: Point,
        planner: Plan(plan),
    }

    /// Its props, where it is named in its point.
    fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
        let a = Attrs::of(ctx.record());
        let mut wiring = ElemWiring::of(ComponentType::AttractToConstraint);
        let threshold_t =
            super::read_back_threshold(&mut wiring, attr::threshold, a.threshold, 0.5);
        wiring.set_planned(Planned {
            threshold: threshold_t,
        });
        Ok(wiring)
    }
}

pub(crate) mod constraint_union {
    use super::*;

    component! {
        /// `<constraintUnion>` of constraints among a point's constraints:
        /// the result nearest the point among those of its constraints that
        /// applied, as the current core's `ConstraintUnion.js`. Only ever a
        /// member of a point's `constraints` group, or of another
        /// constraint's (ADR 0080).
        tags: ["constraintUnion"],
        flags: [owned],
        children: None {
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
        owner: Point,
    }
}

/// How many of the points a shape's count asks for, where a value gives it,
/// the shape is planned with: `least`, or as many as the load finds it asks
/// for, up to `most`; past those it is drawn with `most`, and a warning says
/// so. [`count_read`] says what the count is.
pub(crate) fn places(ctx: &mut PlanCtx<'_, '_>, least: usize, most: usize) -> usize {
    let asked = ctx.live_cap_from(least);
    if asked > most {
        past_most(ctx, most);
    }
    asked.min(most)
}

/// Warns that the shape is drawn with the first `most` of the points it asks
/// for.
pub(crate) fn past_most(ctx: &mut PlanCtx<'_, '_>, most: usize) {
    let tag = ctx.component_type().tag();
    ctx.warn_with(
        crate::diagnostics::LIMIT,
        &format!(
            "a <{tag}> of more than {most} points is not supported: it shows the first {most}"
        ),
        &crate::diagnostics::limit_args(tag, Some(most)),
    );
}

/// Port `count` holds the count [`places`] planned `least` or more places
/// for, `most` at most. One past the most is all the load is asked for, to
/// know that it is. Returns the count so held, which the shape's own must
/// read: a load leaves out what nothing reads.
pub(crate) fn count_read(
    ctx: &PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    count: Port,
    least: usize,
    most: usize,
) -> Port {
    let asked = wiring.hidden(Source::computed_k(OpSpec::Min, count, (most + 1) as f64));
    wiring.caps(asked, ctx.live_cap_from(least).min(most + 1), most + 1);
    asked
}
