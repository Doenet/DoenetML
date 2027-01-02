//! `<vector>`: its definition and its planner. A vector is given by any two
//! of its tail, its head and its displacement (`pair.rs`); `(a, b)`
//! children are its displacement.

use super::pair::{PairGiven, plan_pair};
use crate::compile::api::*;
use crate::components::ComponentType;
use crate::components::define::*;
use crate::error::{Error, Result};
use crate::limits::MAX_POINT_DIMS;
use crate::program::{OpSpec, PairBy, VecOp};

component! {
    /// `<vector tail="(1,2)" head="(3,4)"/>`, `<vector>(2,2)</vector>`: its
    /// tail, its head, and the displacement `x`, `y` from the first to the
    /// second. Drawn as an arrow in a graph, and as its displacement
    /// elsewhere.
    tags: ["vector"],
    flags: [copyable, located],
    // It shows as its displacement, rounded by its settings (ADR 0107), as
    // many coordinates as it has (#2989).
    text: Coords(numDimensions, x, y, z, x4),
    // `<vector extend="$r.direction"/>`: the value is its displacement
    // (ADR 0073).
    extend_value: Attr(displacement),
    // A bare reference reads its displacement, as the current core's
    // vector adapts to its displacement's coordinates.
    default_prop: displacement,
    props {
        // A whole-vector drag requests both points; an end's drag, that
        // end and the other where it is.
        tailX: by_planner { interactive, rendered },
        tailY: by_planner { interactive, rendered },
        headX: by_planner { interactive, rendered },
        headY: by_planner { interactive, rendered },
        // The displacement, shown outside a graph.
        x: by_planner { rendered },
        y: by_planner { rendered },
        magnitude: by_planner,
        // What a drag may move (ADR 0070): the whole vector, its head
        // alone and its tail alone, 0/1 cells, each end's as given, else
        // the vector's.
        draggable: by_planner { rendered, boolean },
        headDraggable: by_planner { rendered, boolean },
        tailDraggable: by_planner { rendered, boolean },
        // Where its label sits (ADR 0089).
        labelPosition: choice(crate::components::LINE_LABEL_POSITIONS) { rendered },
        // The third coordinates, the blank for a vector of fewer (#2989).
        tailZ: by_planner { interactive, rendered },
        headZ: by_planner { interactive, rendered },
        z: by_planner { rendered },
        // How many coordinates it has, 1 to 4, fixed at the load; the
        // blank when its pieces disagree (#2989).
        numDimensions: by_planner { rendered },
        // Shown or not, a display setting (ADR 0071, #2982).
        hide: display,
        // Its label as text (INHERITANCE-1.9): planned after its planner
        // (`plan_label`), a reference reading a `<label>` child first.
        label: display { text },
        // Attributes read back as the current core shows them (ADR 0124).
        labelIsName: echo("false"),
        applyStyleToLabel: echo("false"),
        maskLabel: echo("false"),
        addControls: echo_choice(&["displacement", "headandtail", "headonly", "tailonly", "none", "true=displacement", "false=none"]),
        // Whether it shows as ⟨1, 2⟩, a 0/1 cell that may be bound
        // (#3428).
        displayWithAngleBrackets: by_planner { rendered, boolean },
        showCoordsWhenDragging: echo("true"),
        controlOrder: echo("0"),
        // The fourth coordinates, the blank for a vector of fewer: given by
        // its content alone (#4315).
        tailX4: by_planner { interactive, rendered },
        headX4: by_planner { interactive, rendered },
        x4: by_planner { rendered },
    }
    combined_props {
        // Each its first `numDimensions` (`TextKind::Coords`).
        tail: [tailX, tailY, tailZ, tailX4],
        head: [headX, headY, headZ, headX4],
        displacement: [x, y, z, x4],
        // The displacement's components, as a list (#2989).
        xs: [x, y, z, x4],
    }
    alternate_names {
        tailX1: tailX,
        tailX2: tailY,
        tailX3: tailZ,
        headX1: headX,
        headX2: headY,
        headX3: headZ,
        x1: x,
        x2: y,
        x3: z,
        // Its value is its displacement, as the current core's alias
        // (#5253).
        value: displacement,
    }
    // A point constrained to it is moved onto the segment from its tail
    // to its head (ADR 0080).
    // Its style overrides (ADR 0084), over its style's.
    presentation { lineStyle, lineWidth, applyStyleToLabel, maskLabel, showCoordsWhenDragging, addControls, controlOrder }
    constrain_target { ports: [tailX, tailY, headX, headY], shape: Segment }
    // One end dragged alone holds the other where it is, as the current
    // core's `moveVector` does, so the displacement follows (#3369); a
    // write through a reference to one end keeps the displacement.
    drag { anchors { tail: [head], head: [tail] } rule: drag_one_end }
    attributes {
        tail: Point,
        head: Point,
        displacement: Point,
        // The displacement's coordinates, as `xs="3 4"` or each alone,
        // as the current core reads them (ADR 0080).
        x: Scalar,
        y: Scalar,
        z: Scalar,
        xs: Scalars,
        draggable: Flag(true),
        headDraggable: OptFlag,
        tailDraggable: OptFlag,
        displayWithAngleBrackets: OptFlag,
    }
    // A click or a focus changes nothing of it; a button may wait on one
    // (`triggerWhenObjectsClicked`, ADR 0042).
    actions { vectorClicked: super::point::nothing [Click], vectorFocused: super::point::nothing [Focus] }
    params {
        // The tail and displacement when not given: (0, 0) and (1, 0).
        TAILX, TAILY, DISPLACEMENTX, DISPLACEMENTY,
    }
    children: Math,
    planner: Plan(plan),
}

/// Whether the piece `given` names is as not written at times (VALUES-1.7).
fn at_times(ctx: &PlanCtx<'_, '_>, given: Option<RefId>) -> bool {
    given.is_some_and(|p| ctx.gives_nothing_at_times(p))
}

/// Whether it shows in angle brackets: its `displayWithAngleBrackets`,
/// which may be bound, else that of the vector whose prop it extends
/// (`extend="$v.displacement"`), else not (#3428).
fn angle_brackets(ctx: &mut PlanCtx<'_, '_>) -> Wire {
    let id = GivenId::Attr(attr::displayWithAngleBrackets, 0);
    match Attrs::of(ctx.record()).displayWithAngleBrackets {
        Some(source) => Wire::scalar(source, id),
        None => match ctx.extend_prop("displayWithAngleBrackets") {
            Some(r) => Wire::from(Source::reference(r)),
            // Off, and nothing sets it: round for good.
            None if !ctx.names_part("displayWithAngleBrackets") => Wire::constant(0.0),
            None => Wire::given(id, 0.0),
        },
    }
}

/// A drag of one end alone holds the other where it is (`vector.drag`):
/// its anchors, which a reader's point group holds in the plane, written
/// with it for a vector of one or three coordinates, whose end is no
/// point of the plane (#4851).
fn drag_one_end(
    prop: &dyn Fn(&str) -> Option<Vec<f64>>,
    asked: &[crate::components::Asked],
) -> Option<Vec<crate::components::Asked>> {
    let [one] = asked else {
        return None;
    };
    let other = match (one.prop.as_str(), one.index) {
        ("tail", None) => "head",
        ("head", None) => "tail",
        _ => return None,
    };
    // In the plane the reader's point group holds it; an end that may
    // not be dragged alone is refused by its own flag, as written.
    let flag = if other == "head" {
        "tailDraggable"
    } else {
        "headDraggable"
    };
    if prop(flag).is_some_and(|v| v.first() == Some(&0.0)) {
        return None;
    }
    let mut held = prop(other).filter(|v| v.len() != 2 && !v.is_empty())?;
    // A third coordinate the drag leaves where it is, as every drag in a
    // graph does, is not written: it may be a symbol, or have an exact form
    // a number would lose (`pi`, #5322, #5326).
    let now = prop(&one.prop);
    let third = |v: &[f64]| v.get(2).map(|x| x.to_bits());
    if held.len() > 2 && third(&one.value).is_none_or(|z| now.as_deref().and_then(third) == Some(z))
    {
        held.truncate(2);
    }
    if !held.iter().all(|x| x.is_finite()) {
        return None;
    }
    Some(vec![
        one.clone(),
        crate::components::Asked {
            prop: other.to_string(),
            index: None,
            value: held,
        },
    ])
}

/// Plans a vector from any two of `tail`, `head` and `displacement` (or
/// its `(a, b)` children); given all three, `head` is ignored, as in the
/// current core.
pub(crate) fn plan(ctx: &mut PlanCtx<'_, '_>) -> Result<ElemWiring> {
    super::point::warn_xs_unused(ctx, "displacement");
    // A position read from what a reader enters (DIAGNOSTICS-2.9, #5180).
    super::info_if_position_from_input(ctx, Some("head"));
    super::info_if_position_from_input(ctx, Some("tail"));
    // Where `x` and `y` are written they give its components: neither
    // `displacement` nor the content does (values.md).
    let xy_written = ctx.written_attr_nodes("x").is_some() && ctx.written_attr_nodes("y").is_some();
    for attr in [Some("displacement"), None] {
        if ctx.position_reads_an_input(attr) && !xy_written {
            super::info_position_from_input(ctx, attr);
        }
    }
    // A `displacement` they override entirely now is an info at it, since
    // a value that can change decides it (values.md, DIAGNOSTICS-2.2,
    // #4071), as a point's `coords` is.
    if xy_written && ctx.position_reads_an_input(Some("displacement")) {
        ctx.info_at_attribute(
            Some("displacement"),
            "cells-coords-overridden-now",
            "`x` and `y` give every coordinate of this `<vector>` now, so `displacement`, which is read from what a reader enters, isn't used unless it gives more coordinates.",
            &[
                ("attribute", "displacement".to_string()),
                ("componentType", "vector".to_string()),
            ],
        );
    }

    let at = Props::PORTS;
    let attrs = Attrs::of(ctx.record());
    // Each piece's coordinates as given, one to three of them (#2989).
    let point = |ctx: &mut PlanCtx<'_, '_>,
                 p: Option<PointAttr>,
                 a: Attr|
     -> Result<Option<Vec<Wire>>> {
        Ok(match p {
            Some(PointAttr::OtherDims(coords, _)) => {
                Some(super::point::given_coords(coords, |j| {
                    GivenId::Attr(a, j as u32)
                }))
            }
            Some(PointAttr::Point(GivenPoint::Ref(p))) if let Some(three) = spatial(ctx, p)? => {
                Some(super::point::given_coords(three, |j| {
                    GivenId::Attr(a, j as u32)
                }))
            }
            Some(p) => Some(Wire::point(&p.point()?, a, 0).into()),
            None => None,
        })
    };
    // The pieces that are one reference to a point or a vector, by which of
    // them (#2989).
    let lone = |p: &Option<PointAttr>| match p {
        Some(PointAttr::Point(GivenPoint::Ref(p))) => Some(*p),
        _ => None,
    };
    let whole = [&attrs.displacement, &attrs.tail, &attrs.head].map(lone);
    let displaced = attrs.tail.is_none() && attrs.head.is_none();
    // The displacement: `displacement`, else `xs`, else the content, which
    // a copy then shares; `x`, `y` and `z` override each coordinate, as
    // a point's do (VALUES-2.6, #3432); and how the message of a mismatch
    // names it.
    let names = [attr::x, attr::y, attr::z];
    let y_z_written = (attrs.y.is_some(), attrs.z.is_some());
    let coordinate_attrs = [attrs.x, attrs.y, attrs.z];
    let coordinate_given = coordinate_attrs.each_ref().map(Option::is_some);
    let written: Vec<&str> = ["`x`", "`y`", "`z`"]
        .into_iter()
        .zip(&coordinate_attrs)
        .filter(|(_, a)| a.is_some())
        .map(|(n, _)| n)
        .collect();
    let has_content = attrs.children.as_ref().is_some_and(|n| !n.is_empty())
        && !ctx.content_nodes_of(None).is_empty();
    let (has_displacement, has_xs) = (attrs.displacement.is_some(), !attrs.xs.is_empty());
    // A piece written as an array, a set or an interval (#3327): its own
    // `doenet-i0053` explains the count it gives, so no `doenet-w0008`
    // (DIAGNOSTICS-2.4).
    let mut not_coords = false;
    let mut wiring = ElemWiring::of(ComponentType::Vector);
    // Content whose count follows a value: a list among its coordinates
    // (`($s, 7)`), a math of such, or a math input (#4315, #2989). A vector
    // that is its displacement alone has as many coordinates.
    let alone = attrs.tail.is_none() && attrs.head.is_none() && written.is_empty();
    let live = match &attrs.children {
        Some(nodes) if !has_displacement && !has_xs => {
            live_content(ctx, &mut wiring, nodes, alone)?
        }
        _ => None,
    };
    // The one reference its content is.
    let mut content = None;
    let (base, base_named) = if let Some(d) = attrs.displacement {
        (
            point(ctx, Some(d), attr::displacement)?,
            Named::Attr("displacement"),
        )
    } else if has_xs {
        let xs = ctx.coords_of_items(attrs.xs)?;
        let n = xs.len();
        if n > MAX_POINT_DIMS {
            return Err(Error::Unsupported(format!("a vector with {n} coordinates")));
        }
        (
            Some(super::point::given_coords(xs, |j| {
                GivenId::Attr(attr::xs, j as u32)
            })),
            Named::Attr("xs"),
        )
    } else if let Some((kind, suggestion, text)) = attrs
        .children
        .as_ref()
        .and_then(|nodes| ctx.written_text(nodes))
        .and_then(|text| super::point::not_coordinates(&text).map(|(k, s)| (k, s, text)))
    {
        // Content that isn't coordinates (`[1,2]`): one coordinate, the
        // blank, with `doenet-i0053`, which explains the count (#3327).
        // Said at the source, not again at a copy of it (#4855).
        if attrs
            .children
            .as_deref()
            .is_some_and(|n| ctx.writes_these(n))
        {
            super::point::warn_not_coordinates(
                ctx,
                ComponentType::Vector,
                None,
                &text,
                kind,
                suggestion,
            );
        }
        not_coords = true;
        (Some(vec![Wire::missing()]), Named::Content)
    } else if let Some(nodes) = &attrs.children
        && super::point::warn_valueless_content(ctx, ComponentType::Vector, nodes)?
    {
        (Some(vec![Wire::missing()]), Named::Content)
    } else if let Some(Live {
        coords: Some([x, y]),
        ..
    }) = &live
    {
        (
            Some(vec![x.clone().into(), y.clone().into()]),
            Named::Content,
        )
    } else if let Some(nodes) = &attrs.children {
        content = lone_cell(ctx, nodes).map(|p| super::case_shown(ctx, p));
        if let Some(p) = content {
            super::point::referent_not_coordinates(ctx, ComponentType::Vector, None, p)?;
        }
        let coords = match content {
            Some(p) if let Some(three) = spatial(ctx, p)? => three,
            // A point of one coordinate, or a `<math>` of one number: that
            // one, a coordinate it doesn't give the vector's own (#2989).
            Some(p) if let Some(one) = lone_coordinate(ctx, p)? => vec![one],
            Some(p) if ctx.names_live_math(p) => {
                // Made from it (`extend="$mi"`): missing while it is no
                // tuple.
                let made_from = ctx
                    .made_from(nodes)
                    .is_some()
                    .then(|| ctx.first_of_tuple(p))
                    .flatten();
                if made_from.is_some() {
                    super::point::info_no_tuple(ctx, ComponentType::Vector);
                }
                let x = made_from.unwrap_or(Source::coord(p, 0));
                vec![x, Source::coord(p, 1)]
            }
            _ => ctx.coords(nodes)?.0,
        };
        (
            Some(super::point::given_coords(coords, |j| {
                GivenId::Children(j as u32)
            })),
            Named::Content,
        )
    } else {
        (None, Named::Content)
    };
    // Content its attributes give every coordinate of isn't used: a
    // warning at the vector (VALUES-2.6, `doenet-w0202`).
    // Content that isn't coordinates is said once, by its `doenet-i0053`
    // (#4853).
    if has_content && !not_coords {
        // Content that is a math input's value, which starts as one
        // coordinate: an info where `x` overrides that (VALUES-2.6,
        // DIAGNOSTICS-2.2, #4608), said at the load and kept (ADR 0013).
        let content_dims = if has_displacement || has_xs {
            2
        } else if content.is_some_and(|p| super::point::input_starts_one_coordinate(ctx, p)) {
            1
        } else {
            base.as_ref().map_or(2, Vec::len)
        };
        let list = |names: &[&str]| match names {
            [] => String::new(),
            [one] => one.to_string(),
            [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
        };
        // A fourth coordinate no attribute names (#4315).
        let named = content_dims.min(3);
        // Every coordinate attribute written, as the current core names
        // them: `x` and `z` of `<vector x="3" z="7">5</vector>` (#4853).
        let covered: Vec<&str> = ["`x`", "`y`", "`z`"]
            .into_iter()
            .zip(&coordinate_attrs)
            .filter_map(|(name, a)| a.is_some().then_some(name))
            .collect();
        let unused = if has_displacement {
            Some(("displacement", "`displacement` gives this `<vector>` its whole value, so its content isn't used. Remove the content or `displacement`.".to_string(), None))
        } else if has_xs {
            Some(("xs", "`xs` gives every coordinate of this `<vector>`, so its content isn't used. Remove the content or `xs`.".to_string(), None))
        } else if content_dims == named && coordinate_attrs[..named].iter().all(Option::is_some) {
            let attributes = list(&covered);
            Some((
                "coordinates",
                format!(
                    "Every coordinate the content of this `<vector>` would give is given by {attributes}, so its content isn't used. Remove the content or {attributes}."
                ),
                Some(covered.iter().map(|s| s.to_string()).collect::<Vec<_>>()),
            ))
        } else {
            None
        };
        if let Some((reason, message, attributes)) = unused {
            let args = [
                ("componentType", "vector".to_string()),
                ("reason", reason.to_string()),
            ];
            // The attributes go as a list, which the caller joins and
            // counts (`attributesCount`) in its own language.
            let lists = attributes.map(|a| ("attributes", a)).into_iter().collect();
            if reason == "coordinates" {
                ctx.report_unused_content("doenet-w0202", &message, &args, lists);
            } else {
                ctx.warn_listing(None, "doenet-w0202", &message, &args, lists);
            }
        }
    }
    let last_given = coordinate_attrs
        .iter()
        .rposition(Option::is_some)
        .map_or(0, |j| j + 1);
    let (displacement, displacement_named) = match base {
        Some(b) => {
            let n = b.len().max(last_given);
            let mut b = b.into_iter();
            let mut coords: Vec<Wire> = coordinate_attrs
                .into_iter()
                .zip(names)
                .take(n)
                .map(|(s, a)| {
                    let from_base = b.next();
                    Wire::attr(a, s)
                        .or(from_base)
                        .unwrap_or_else(|| Wire::given_by(a, 0.0))
                })
                .collect();
            // The fourth, which no attribute names, its content's (#4315).
            coords.extend(b);
            // `z` written over a math input's value: a `y` the value doesn't
            // give is 0, as one nothing gives is, not the blank (#4608).
            if y_z_written == (false, true)
                && content.is_some_and(|p| ctx.names_live_math(p))
                && coords.len() > 1
            {
                let held = wiring.hidden_wire(coords[1].clone());
                coords[1] =
                    Source::op(OpSpec::BlankTo, vec![Arg::Own(held), Arg::Const(0.0)]).into();
            }
            (Some(coords), base_named)
        }
        None if last_given > 0 => {
            let n = last_given.max(2);
            let coords = coordinate_attrs
                .into_iter()
                .zip(names)
                .take(n)
                .map(|(s, a)| Wire::attr(a, s).unwrap_or_else(|| Wire::given_by(a, 0.0)))
                .collect();
            (Some(coords), Named::Coordinates)
        }
        None => (None, Named::Content),
    };
    // A tail that is one reference to a math input's value has the
    // value's dimension as the document runs (#2989).
    let tail_input = match &attrs.tail {
        Some(PointAttr::Point(GivenPoint::Ref(p)))
            if ctx.ref_kind(*p) == Some(ValueKind::Math)
                && ctx.reference_type(*p)? == Some(ComponentType::MathInput) =>
        {
            Some(*p)
        }
        _ => None,
    };
    // A `tail` or `head` written as an array or a set (`tail="[1,2]"`)
    // isn't coordinates: it gives nothing, and the record's error at it is
    // the one diagnostic (#5234); an interval, `doenet-i0053` at it (#3327).
    let mut piece =
        |name: &'static str, p: Option<PointAttr>, a: Attr| -> Result<Option<Vec<Wire>>> {
            if let Some(text) = ctx
                .written_attr_nodes(name)
                .and_then(|n| ctx.written_text(&n))
                && let Some((kind, suggestion)) = super::point::not_coordinates(&text)
            {
                if !matches!(kind, "array" | "set") {
                    super::point::warn_not_coordinates(
                        ctx,
                        ComponentType::Vector,
                        Some(name),
                        &text,
                        kind,
                        suggestion,
                    );
                }
                not_coords = true;
                return Ok(None);
            }
            point(ctx, p, a)
        };
    let tail = piece("tail", attrs.tail, attr::tail)?;
    let mut head = piece("head", attrs.head, attr::head)?;
    // A displacement or a head a conditional gives, while it shows nothing:
    // the vector's without it, (1, 0) from its tail (VALUES-1.7).
    let (mut displacement, unit) = (displacement, [1.0, 0.0]);
    match (&mut displacement, &mut head) {
        (Some(o), None) if has_displacement && at_times(ctx, whole[0]) => {
            for (o, v) in o.iter_mut().zip(unit) {
                let given = Arg::Own(wiring.hidden_wire(o.clone()));
                *o = Source::op(OpSpec::NanTo, vec![given, Arg::Const(v)]).into();
            }
        }
        (None, Some(e)) if at_times(ctx, whole[2]) => {
            for ((e, v), tail) in (e.iter_mut().zip(unit)).zip([at.tailX, at.tailY]) {
                let given = Arg::Own(wiring.hidden_wire(e.clone()));
                let end = Source::op(OpSpec::Add, vec![Arg::Own(tail), Arg::Const(v)]);
                let end = Arg::Own(wiring.hidden(end));
                *e = Source::op(OpSpec::NanTo, vec![given, end]).into();
            }
        }
        _ => {}
    }
    let len = |p: &Option<Vec<Wire>>| p.as_ref().map(Vec::len);
    // One of another dimension than what it goes with leaves the vector no
    // value: each coordinate is blank while the counts differ, with an info
    // at load, for what a reader may enter (`doenet-w0008`).
    let gate_by = match (tail_input, len(&displacement).or(len(&head)), len(&tail)) {
        (Some(p), Some(n), Some(t)) if t == n => {
            ctx.info_at_attribute(
                None,
                "doenet-w0008",
                &format!(
                    "`tail` is read from an input: while it gives this `<vector>` a number of coordinates other than {n}, the vector has no value."
                ),
                &[],
            );
            Some((p, n))
        }
        _ => None,
    };
    // Content that is one reference to a math whose tuple is known only as
    // the document runs, while it is wholly blank: the vector is the blank,
    // unless `x`, `y` and `z` give every coordinate (VALUES-1.2, #3444).
    let blank =
        if has_displacement || has_xs || coordinate_given[..last_given.max(2)].iter().all(|&g| g) {
            None
        } else {
            lone_blank(ctx, &mut wiring, attrs.children.as_deref(), last_given)?
        };
    // A tail or a head that has as many coordinates as a value gives, such as
    // a vertex of a shape in space (#2989, ADR 0137).
    let ends = match (&displacement, &tail, &head) {
        (Some(_), Some(_), _) => [whole[0], whole[1], None],
        _ => whole,
    };
    let mut lives: [Option<[Source; 2]>; 3] = [None, None, None];
    if live.is_none() && gate_by.is_none() && blank.is_none() && !coordinate_given.contains(&true) {
        let ends = [ends[0].or(content), ends[1], ends[2]];
        for (live, p) in lives.iter_mut().zip(ends) {
            // One that is its displacement alone follows a point it is (its
            // `follow_dims`), but a math only here.
            let Some(p) = p else { continue };
            if ctx.own_prop_named(p).is_none() && (!displaced || ctx.names_live_math(p)) {
                *live = ctx.live_point(p)?;
            } else if ctx.names_live_math(p) || ctx.names_entry_math(p) {
                *live = Some([Source::coord(p, 2), Source::dims(p)]);
            }
        }
    }
    let own_draggable = ctx.draggable(attrs.draggable.clone())?;
    let [draggable, head_draggable] = super::drag::flags(
        ctx,
        own_draggable,
        attr::draggable,
        attrs.headDraggable.clone(),
        attr::headDraggable,
        at.draggable,
    );
    let tail_draggable = ctx.or_default(attrs.tailDraggable.clone(), Arg::Own(at.draggable));
    let tail_draggable =
        Wire::attr(attr::tailDraggable, tail_draggable).unwrap_or_else(|| Wire::own(at.draggable));
    let flags = (draggable, head_draggable, tail_draggable);
    let draggable_flags = |_: &mut ElemWiring| flags.clone();
    if lives.iter().any(Option::is_some)
        && [&displacement, &tail, &head]
            .iter()
            .all(|p| len(p).is_none_or(|n| n == 2 || n == 3))
    {
        return plan_live(
            ctx,
            wiring,
            [displacement, tail, head],
            lives,
            draggable_flags,
        );
    }
    // Two pieces of different dimensions: no value, with a warning
    // (`doenet-w0008`), the first named as written.
    let mismatch = match (len(&displacement), len(&tail), len(&head)) {
        (Some(d), Some(t), _) if d != t => Some((displacement_named, d, "tail", t)),
        (Some(d), None, Some(h)) if d != h => Some((displacement_named, d, "head", h)),
        (None, Some(t), Some(h)) if t != h => Some((Named::Attr("tail"), t, "head", h)),
        _ => None,
    };
    // Each piece's coordinate times 1 while the input's count is `n`,
    // else blank.
    let (tail, displacement, head) = match gate_by {
        Some((p, n)) => {
            let dims = wiring.hidden(Source::dims(p));
            let same = wiring.hidden(Source::computed_k(OpSpec::Eq, dims, n as f64));
            let gate = wiring.hidden(Source::computed_k(
                OpSpec::ZeroTo,
                same,
                crate::program::MISSING,
            ));
            let mut gated = |ws: Option<Vec<Wire>>| {
                ws.map(|ws| {
                    ws.into_iter()
                        .map(|w| {
                            let port = wiring.hidden_wire(w);
                            Wire::from(Source::computed(OpSpec::Mul, vec![port, gate]))
                        })
                        .collect::<Vec<_>>()
                })
            };
            (gated(tail), gated(displacement), gated(head))
        }
        None => (tail, displacement, head),
    };
    // A displacement written from the vector's own head, or tail, the one
    // of them written: that end as written, which doesn't depend on the
    // displacement, so no cycle (#4387).
    let from_own = whole[0].and_then(|p| ctx.own_prop_named(p));
    let (tail, displacement, head) = match (from_own.as_deref(), tail, head) {
        (Some("head"), None, Some(head)) => {
            let [head, displacement] = twice(&mut wiring, head);
            (None, Some(displacement), Some(head))
        }
        (Some("tail"), Some(tail), None) => {
            let [tail, displacement] = twice(&mut wiring, tail);
            (Some(tail), Some(displacement), None)
        }
        (_, tail, head) => (tail, displacement, head),
    };
    if let Some((first, first_count, second, second_count)) = mismatch {
        // One cause, one diagnostic (DIAGNOSTICS-2.4): at the vector that
        // writes a piece, not at a copy or an extend sharing them.
        let writes_a_piece = has_content
            || ["tail", "head", "displacement", "xs", "x", "y", "z"]
                .iter()
                .any(|a| ctx.written_attr_nodes(a).is_some());
        if writes_a_piece && !not_coords {
            warn_mismatch(ctx, first, &written, first_count, second, second_count);
        }
        let (draggable, head_draggable, tail_draggable) = draggable_flags(&mut wiring);
        let angle_brackets = angle_brackets(ctx);
        wiring.set_planned(Planned {
            displayWithAngleBrackets: angle_brackets,
            tailX: Wire::missing(),
            tailY: Wire::missing(),
            headX: Wire::missing(),
            headY: Wire::missing(),
            x: Wire::missing(),
            y: Wire::missing(),
            magnitude: Wire::missing(),
            draggable,
            headDraggable: head_draggable,
            tailDraggable: tail_draggable,
            tailZ: Wire::missing(),
            headZ: Wire::missing(),
            z: Wire::missing(),
            numDimensions: Wire::missing(),
            tailX4: Wire::missing(),
            headX4: Wire::missing(),
            x4: Wire::missing(),
        });
        return Ok(wiring);
    }
    let n = len(&displacement)
        .or(len(&tail))
        .or(len(&head))
        .unwrap_or(2);
    if n != 2 {
        return plan_dims(
            ctx,
            wiring,
            n,
            (tail, head, displacement),
            draggable_flags,
            blank,
        );
    }
    // Planned with two coordinates: a piece that is a reference to one of
    // another count, or of as many as a value gives, is told apart once
    // that one is planned (#2989).
    let [given, tail_ref, head_ref] = whole;
    let alone = displaced && last_given == 0;
    // A head beside a tail and a displacement isn't used, and content whose
    // `x` and `y` are both given gives neither: what either lacks, such as
    // a blank point's count, is nothing to the vector (VALUES-2.6).
    let head_ref = head_ref.filter(|_| tail.is_none() || displacement.is_none());
    let given = given
        .or(content)
        .filter(|_| !coordinate_given[..2].iter().all(|&g| g));
    for (p, displacement) in [(given, true), (tail_ref, false), (head_ref, false)] {
        if let Some(p) = p.filter(|&p| ctx.ref_kind(p) == Some(ValueKind::Point)) {
            ctx.follow_dims(
                p,
                if displacement && alone {
                    Follow::Displacement
                } else {
                    Follow::Piece
                },
            );
        }
    }
    let two = |p: Option<Vec<Wire>>| {
        p.map(|p| match <[Wire; 2]>::try_from(p) {
            Ok(p) => p,
            Err(_) => unreachable!("every piece of a vector of two has two"),
        })
    };
    // A head beside a tail and a displacement isn't used, whatever its
    // count: one of another is still told of.
    let head = head.map(|head| match (&tail, &displacement) {
        (Some(_), Some(_)) if head.len() != 2 => vec![Wire::missing(), Wire::missing()],
        _ => head,
    });
    let given = PairGiven {
        start: two(tail),
        end: two(head),
        offset: two(displacement),
        start_default: Wire::point_or_default(
            None,
            attr::tail,
            0,
            ([param::TAILX, param::TAILY], [0.0, 0.0]),
        ),
        offset_default: Wire::point_or_default(
            None,
            attr::displacement,
            0,
            ([param::DISPLACEMENTX, param::DISPLACEMENTY], [1.0, 0.0]),
        ),
    };
    let [tx, ty, hx, hy, x, y] = match &live {
        // Each coordinate a pair of its own, so that one it lacks leaves
        // the others: the tail the origin, the head the displacement.
        Some(_) => {
            let [x, y] = given.offset.expect("a live content's coordinates");
            let [tx, ty] = given.start_default;
            let [tx, hx] = axis_pair(&mut wiring, tx, at.x);
            let [ty, hy] = axis_pair(&mut wiring, ty, at.y);
            [tx, ty, hx, hy, x, y]
        }
        None => plan_pair(
            ctx,
            &mut wiring,
            [at.tailX, at.tailY, at.headX, at.headY, at.x, at.y],
            given,
            OVERPRESCRIBED,
        ),
    };
    // The magnitude is a circle's radius about the tail through the head:
    // a request on it moves the head along the vector, and a negative one
    // is refused.
    let circle = wiring.hidden_vector(
        VecOp::CircleCenterPoint,
        vec![at.tailX, at.tailY, at.headX, at.headY],
    );
    let (draggable, head_draggable, tail_draggable) = draggable_flags(&mut wiring);
    // A third and a fourth coordinate, and a length, for the count the
    // content has.
    let (num_dims, [tail_z, head_z, z], [tail_x4, head_x4, x4], magnitude) = match live {
        Some(live) => {
            let num_dims = num_dimensions(&mut wiring, MAX_POINT_DIMS, Some(live.blank));
            let [tail_z, head_z] = axis_pair(&mut wiring, Wire::constant(0.0), at.z);
            let [tail_x4, head_x4] = axis_pair(&mut wiring, Wire::constant(0.0), at.x4);
            let magnitude = magnitude_of(at.numDimensions, &[at.x, at.y, at.z, at.x4]);
            (
                num_dims,
                [tail_z, head_z, live.third.into()],
                [tail_x4, head_x4, live.fourth.into()],
                magnitude.into(),
            )
        }
        None => (
            num_dimensions(&mut wiring, 2, blank),
            [Wire::missing(), Wire::missing(), Wire::missing()],
            [Wire::missing(), Wire::missing(), Wire::missing()],
            Source::computed(OpSpec::Length, vec![circle[2]]).into(),
        ),
    };
    let angle_brackets = angle_brackets(ctx);
    wiring.set_planned(Planned {
        displayWithAngleBrackets: angle_brackets,
        tailX: tx,
        tailY: ty,
        headX: hx,
        headY: hy,
        x,
        y,
        magnitude,
        draggable,
        headDraggable: head_draggable,
        tailDraggable: tail_draggable,
        // Missing for a vector of two coordinates (#2989).
        tailZ: tail_z,
        headZ: head_z,
        z,
        numDimensions: num_dims,
        tailX4: tail_x4,
        headX4: head_x4,
        x4,
    });
    Ok(wiring)
}

/// The magnitude of a vector of `dims` coordinates, the first of `coords`
/// it has: a request on it scales them along the vector (#5313).
fn magnitude_of(dims: Port, coords: &[Port]) -> Source {
    let coords = (0..MAX_POINT_DIMS).map(|j| match coords.get(j) {
        Some(&port) => Arg::Own(port),
        None => Arg::Const(crate::program::MISSING),
    });
    let args = std::iter::once(Arg::Own(dims)).chain(coords).collect();
    Source::op(OpSpec::Vec(VecOp::Magnitude), args)
}

/// One coordinate of a vector's tail and head: the tail as `start` gives
/// it, the head the displacement `offset` from it. Both are missing where
/// the displacement is.
fn axis_pair(wiring: &mut ElemWiring, start: Wire, offset: Port) -> [Wire; 2] {
    let start = wiring.hidden_wire(start);
    let by = PairBy::Offset;
    let ends = wiring.hidden_vector(VecOp::Pair { by, dim: 1 }, vec![start, offset]);
    [Wire::own(ends[0]), Wire::own(ends[1])]
}

/// A vector's content whose count of coordinates follows a value.
struct Live {
    /// Its first two coordinates; none where `ctx.coords` reads them.
    coords: Option<[Source; 2]>,
    /// Its third, the blank while it has fewer.
    third: Source,
    /// Its fourth, likewise (#4315).
    fourth: Source,
    /// Whether it is wholly blank, and its count ([`num_dimensions`]).
    blank: [Port; 2],
}

/// The content `nodes` when its count follows a value and the vector has
/// no other piece (`alone`). Beside another piece, whose count is fixed, a
/// list among its coordinates is refused; a math input is read as the two
/// coordinates it is taken to have.
fn live_content(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    nodes: &[crate::dast::NodeId],
    alone: bool,
) -> Result<Option<Live>> {
    use crate::program::SymKind;
    let refused = || {
        Err(Error::Unsupported(
            "a list among a vector's coordinates whose count follows a value, beside its tail, head or another coordinate"
                .into(),
        ))
    };
    if let Some(([x, y, third, fourth], expr)) = ctx.live_coords(nodes, wiring)? {
        if !alone {
            return refused();
        }
        let blank = wiring.hidden(Source::computed(
            OpSpec::Sym(SymKind::IsBlank { matrix: false }),
            vec![expr],
        ));
        let dims = wiring.hidden(Source::computed(OpSpec::Sym(SymKind::Count), vec![expr]));
        return Ok(Some(Live {
            coords: Some([x, y]),
            third,
            fourth,
            blank: [blank, dims],
        }));
    }
    let Some(p) = lone_cell(ctx, nodes) else {
        return Ok(None);
    };
    let listed = ctx.names_a_listed_tuple(p);
    if !listed
        && (ctx.ref_kind(p) != Some(ValueKind::Math)
            // A math input, or a value that is no component's own (a list's
            // entry, a property).
            || (ctx.reference_type(p)?).is_some_and(|ty| ty != ComponentType::MathInput))
    {
        return Ok(None);
    }
    if !alone {
        return if listed { refused() } else { Ok(None) };
    }
    let Some(id) = ctx.operand_expr(&Source::reference(p)) else {
        return Ok(None);
    };
    let expr = wiring.hidden(Source::Flow(Flow::MathHandle(
        id,
        crate::program::Post::None,
    )));
    let blank = wiring.hidden(Source::computed(
        OpSpec::Sym(SymKind::IsBlank { matrix: false }),
        vec![expr],
    ));
    let dims = wiring.hidden(Source::dims(p));
    Ok(Some(Live {
        coords: listed.then(|| [Source::coord(p, 0), Source::coord(p, 1)]),
        third: Source::coord(p, 2),
        fourth: Source::coord(p, 3),
        blank: [blank, dims],
    }))
}

const OVERPRESCRIBED: (&str, &str, &str) = (
    "doenet-w0007",
    "Vector is prescribed by head, tail, and displacement.  Ignoring specified head.",
    "head",
);

/// How a mismatch's message names the displacement: as its attribute, as
/// the content, or as the coordinate attributes written.
#[derive(Clone, Copy)]
enum Named {
    Attr(&'static str),
    Content,
    Coordinates,
}

/// `doenet-w0008`, an error (a warning where one is the content): two
/// pieces of the vector have different numbers of
/// coordinates, the first named as written; with coordinate attributes
/// that give fewer than the second, the ones to add (#2737).
fn warn_mismatch(
    ctx: &mut PlanCtx<'_, '_>,
    first: Named,
    written: &[&str],
    first_count: usize,
    second: &str,
    second_count: usize,
) {
    let list = |names: &[&str]| match names {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    };
    let (first_name, first_names) = match first {
        Named::Attr(a) => (format!("`{a}`"), 1),
        Named::Content => ("content".to_string(), 1),
        Named::Coordinates => (list(written), written.len()),
    };
    let (mut add, mut remove) = ("none".to_string(), "none".to_string());
    let mut add_list: Vec<String> = Vec::new();
    if let Named::Coordinates = first {
        if first_count < second_count && second_count <= MAX_POINT_DIMS {
            let missing: Vec<&str> = ["`x`", "`y`", "`z`"][first_count..second_count]
                .iter()
                .copied()
                .filter(|n| !written.contains(n))
                .collect();
            add = list(&missing);
            add_list = missing.iter().map(|s| s.to_string()).collect();
        } else if second_count < 2 {
            remove = first_name.clone();
        }
    }
    let shown_first = match first {
        Named::Content => format!(
            "The content of this `<vector>` gives it {first_count} coordinate{}",
            if first_count == 1 { "" } else { "s" }
        ),
        _ => format!(
            "{first_name} give{} this `<vector>` {first_count} coordinate{}",
            if first_names == 1 { "s" } else { "" },
            if first_count == 1 { "" } else { "s" }
        ),
    };
    let fix = if remove != "none" {
        format!("Give its `{second}` {first_count} coordinates, or remove {remove}.")
    } else if add != "none" {
        format!("Write {add} too, so that both have {second_count}.")
    } else {
        "Give them the same number of coordinates.".to_string()
    };
    let message = format!(
        "{shown_first}, and its `{second}` has {second_count}, so the vector has no value. {fix}"
    );
    let first_arg = match first {
        Named::Content => "content".to_string(),
        _ => first_name,
    };
    // What to add goes as a list, which the caller joins in its own
    // language; `none` selects no fix of that kind. `first` stays a
    // text: its count is of coordinates, not of names.
    let mut args = vec![
        ("first", first_arg),
        ("firstNames", first_names.to_string()),
        ("firstCount", first_count.to_string()),
        ("second", second.to_string()),
        ("secondCount", second_count.to_string()),
        ("remove", remove),
    ];
    let mut lists = Vec::new();
    if add_list.is_empty() {
        args.push(("add", add));
    } else {
        lists.push(("add", add_list));
    }
    // Pieces written as attributes are an error at the vector; one that is
    // its content, a warning (DIAGNOSTICS-2.8, #5234).
    match first {
        Named::Content => {
            ctx.warn_listing(None, "doenet-w0008", &message, &args, lists);
        }
        _ => ctx.error_listing("doenet-w0008", &message, &args, lists),
    }
}

/// Plans a vector of `n` coordinates, one or three (#2989), as `plan_pair`
/// plans one of two: its tail and head one `Pair` instruction of `n`
/// coordinates, hidden, which the public coordinates alias.
/// A vector's tail, head and displacement, each as given.
type Pieces = (Option<Vec<Wire>>, Option<Vec<Wire>>, Option<Vec<Wire>>);

fn plan_dims(
    ctx: &mut PlanCtx<'_, '_>,
    mut wiring: ElemWiring,
    n: usize,
    (tail, head, displacement): Pieces,
    draggable_flags: impl Fn(&mut ElemWiring) -> (Wire, Wire, Wire),
    blank: Option<[Port; 2]>,
) -> Result<ElemWiring> {
    let at = Props::PORTS;
    let tail_ports = [at.tailX, at.tailY, at.tailZ, at.tailX4];
    let head_ports = [at.headX, at.headY, at.headZ, at.headX4];
    let offset_ports = [at.x, at.y, at.z, at.x4];
    let default = |param: Param, v: &[f64]| -> Vec<Wire> {
        (0..n)
            .map(|j| {
                Wire::given(
                    GivenId::ParamAt(param, j as u32),
                    v.get(j).copied().unwrap_or(0.0),
                )
            })
            .collect()
    };
    let start_default = default(param::TAILX, &[0.0]);
    let offset_default = default(param::DISPLACEMENTX, &[1.0]);
    let dim = crate::limits::byte(n);
    let pair = |wiring: &mut ElemWiring, p: Vec<Wire>, by: PairBy| -> Vec<Wire> {
        let mut args: Vec<Port> = p.into_iter().map(|w| wiring.hidden_wire(w)).collect();
        args.extend_from_slice(&offset_ports[..n]);
        wiring
            .hidden_vector(VecOp::Pair { by, dim }, args)
            .into_iter()
            .map(Wire::own)
            .collect()
    };
    let (points, offset) = match (displacement, tail, head) {
        (Some(o), Some(s), end) => {
            if end.is_some() {
                let (code, message, attr) = OVERPRESCRIBED;
                let _ = if ctx.written_attr_nodes(attr).is_some() {
                    ctx.warn_at_attribute(attr, code, message, &[])
                } else {
                    ctx.warn(code, message)
                };
            }
            (pair(&mut wiring, s, PairBy::Offset), o)
        }
        (Some(o), None, Some(e)) => (pair(&mut wiring, e, PairBy::Back), o),
        (Some(o), None, None) => (pair(&mut wiring, start_default, PairBy::Offset), o),
        // Both points are what was given; the offset is their difference,
        // and a request on it moves the end.
        (None, s, Some(e)) => {
            let mut points = s.unwrap_or(start_default);
            points.extend(e);
            let offset = (0..n)
                .map(|j| Wire::computed(OpSpec::SubCoord, vec![head_ports[j], tail_ports[j]]))
                .collect();
            (points, offset)
        }
        (None, s, None) => (
            pair(&mut wiring, s.unwrap_or(start_default), PairBy::Offset),
            offset_default,
        ),
    };
    let coords = |from: &[Wire]| -> [Wire; MAX_POINT_DIMS] {
        std::array::from_fn(|j| from.get(j).cloned().unwrap_or_else(Wire::missing))
    };
    let [tx, ty, tz, tx4] = coords(&points[..n]);
    let [hx, hy, hz, hx4] = coords(&points[n..]);
    let [x, y, z, x4] = coords(&offset);
    let (draggable, head_draggable, tail_draggable) = draggable_flags(&mut wiring);
    let num_dims = num_dimensions(&mut wiring, n, blank);
    let magnitude = magnitude_of(at.numDimensions, &offset_ports[..n]);
    let angle_brackets = angle_brackets(ctx);
    wiring.set_planned(Planned {
        displayWithAngleBrackets: angle_brackets,
        tailX: tx,
        tailY: ty,
        headX: hx,
        headY: hy,
        x,
        y,
        magnitude: magnitude.into(),
        draggable,
        headDraggable: head_draggable,
        tailDraggable: tail_draggable,
        tailZ: tz,
        headZ: hz,
        z,
        numDimensions: num_dims,
        tailX4: tx4,
        headX4: hx4,
        x4,
    });
    Ok(wiring)
}

/// Plans a vector of which one of its `pieces` (its displacement, tail and
/// head) has as many coordinates as a value gives, its third and its count
/// in `lives` (#2989): two coordinates as `plan_pair` plans them, a third
/// while each piece has three, and no count, so no value, while they differ.
fn plan_live(
    ctx: &mut PlanCtx<'_, '_>,
    mut wiring: ElemWiring,
    pieces: [Option<Vec<Wire>>; 3],
    lives: [Option<[Source; 2]>; 3],
    draggable_flags: impl Fn(&mut ElemWiring) -> (Wire, Wire, Wire),
) -> Result<ElemWiring> {
    use crate::program::SymKind;
    const BLANK: f64 = crate::program::MISSING;
    let at = Props::PORTS;
    // A head beside a tail and a displacement isn't used.
    let unused_head = pieces[0].is_some() && pieces[1].is_some();
    let mut thirds: [Option<Port>; 3] = [None; 3];
    let mut counts = Vec::new();
    let mut pairs: [Option<[Wire; 2]>; 3] = [None, None, None];
    for (k, (piece, live)) in pieces.into_iter().zip(lives).enumerate() {
        let Some(piece) = piece else { continue };
        let mut coords = piece.into_iter();
        pairs[k] = coords.next().zip(coords.next()).map(|(x, y)| [x, y]);
        if k == 2 && unused_head {
            continue;
        }
        let (third, count) = match (live, coords.next()) {
            (Some([z, dims]), _) => {
                let count = wiring.hidden(dims.clone());
                (super::polygon::live_third(&mut wiring, [z, dims])[0], count)
            }
            (None, Some(z)) => (wiring.hidden_wire(z), wiring.hidden(Source::constant(3.0))),
            (None, None) => (
                wiring.hidden(Source::constant(0.0)),
                wiring.hidden(Source::constant(2.0)),
            ),
        };
        thirds[k] = Some(third);
        counts.push(count);
    }
    // Two or three, as many as every piece has; else none.
    let [blank, two, three] = [BLANK, 2.0, 3.0].map(|v| wiring.hidden(Source::constant(v)));
    let mut num_dims = wiring.hidden(Source::vector(
        VecOp::Choose { n: 3 },
        vec![counts[0], blank, two, three],
    ));
    for &count in &counts[1..] {
        let same = wiring.hidden(Source::computed(OpSpec::Eq, vec![counts[0], count]));
        let gate = wiring.hidden(Source::computed_k(OpSpec::ZeroTo, same, BLANK));
        num_dims = wiring.hidden(Source::computed(OpSpec::Mul, vec![num_dims, gate]));
    }
    let [offset, start, end] = pairs;
    let default = |a, x: Param, y: Param, v| Wire::point_or_default(None, a, 0, ([x, y], v));
    let given = PairGiven {
        start,
        end,
        offset,
        start_default: default(attr::tail, param::TAILX, param::TAILY, [0.0, 0.0]),
        offset_default: default(
            attr::displacement,
            param::DISPLACEMENTX,
            param::DISPLACEMENTY,
            [1.0, 0.0],
        ),
    };
    let [tx, ty, hx, hy, x, y] = plan_pair(
        ctx,
        &mut wiring,
        [at.tailX, at.tailY, at.headX, at.headY, at.x, at.y],
        given,
        OVERPRESCRIBED,
    );
    // The third coordinates likewise, 0 where nothing gives one.
    let zero = wiring.hidden(Source::constant(0.0));
    let [offset, start, end] = thirds;
    let mut pair =
        |by, from, offset| wiring.hidden_vector(VecOp::Pair { by, dim: 1 }, vec![from, offset]);
    let [tail_z, head_z, z] = match (offset, start, end) {
        (Some(o), None, Some(e)) => {
            let ends = pair(PairBy::Back, e, o);
            [ends[0], ends[1], o]
        }
        (None, start, Some(e)) => {
            let start = start.unwrap_or(zero);
            [
                start,
                e,
                wiring.hidden(Source::computed(OpSpec::SubCoord, vec![e, start])),
            ]
        }
        (offset, start, _) => {
            let offset = offset.unwrap_or(zero);
            let ends = pair(PairBy::Offset, start.unwrap_or(zero), offset);
            [ends[0], ends[1], offset]
        }
    };
    let has_third = wiring.hidden(Source::computed(OpSpec::Eq, vec![num_dims, three]));
    // A change of one writes the coordinate, never the count.
    let [tail_z, head_z, z] = [tail_z, head_z, z].map(|c| {
        let shown = wiring.hidden(Source::vector(VecOp::Choose { n: 1 }, vec![has_third, c]));
        // With the symbol that shows it, one of a math (`(a, b, c)`).
        let as_math = SymKind::NumberAsMath {
            writes: true,
            symbolic: true,
        };
        let math = wiring.hidden(Source::computed(OpSpec::Sym(as_math), vec![shown]));
        Wire::from(Source::computed(
            OpSpec::Sym(SymKind::Coordinate),
            vec![math],
        ))
    });
    let magnitude = magnitude_of(num_dims, &[at.x, at.y, at.z]);
    let (draggable, head_draggable, tail_draggable) = draggable_flags(&mut wiring);
    let angle_brackets = angle_brackets(ctx);
    wiring.set_planned(Planned {
        displayWithAngleBrackets: angle_brackets,
        tailX: tx,
        tailY: ty,
        headX: hx,
        headY: hy,
        x,
        y,
        magnitude: magnitude.into(),
        draggable,
        headDraggable: head_draggable,
        tailDraggable: tail_draggable,
        tailZ: tail_z,
        headZ: head_z,
        z,
        numDimensions: Wire::own(num_dims),
        // A piece of four beside another isn't planned here.
        tailX4: Wire::missing(),
        headX4: Wire::missing(),
        x4: Wire::missing(),
    });
    Ok(wiring)
}

/// `n`, or with content of a size known only as the document runs, its
/// count, at least the last coordinate attribute given and at most `n`,
/// and the blank while it is wholly blank (`blank`: that flag and that
/// count).
fn num_dimensions(wiring: &mut ElemWiring, n: usize, blank: Option<[Port; 2]>) -> Wire {
    match blank {
        Some([b, dims]) => {
            let dims = wiring.hidden(Source::computed_k(OpSpec::Min, dims, n as f64));
            let shown = wiring.hidden(Source::computed(OpSpec::Not, vec![b]));
            let kept = wiring.hidden(Source::computed(OpSpec::Mul, vec![shown, dims]));
            Source::computed_k(OpSpec::ZeroTo, kept, crate::program::MISSING).into()
        }
        None => Wire::constant(n as f64),
    }
}

/// Coordinates `wires` held at ports of their own, read twice.
fn twice(wiring: &mut ElemWiring, wires: Vec<Wire>) -> [Vec<Wire>; 2] {
    let ports: Vec<Port> = wires.into_iter().map(|w| wiring.hidden_wire(w)).collect();
    [0, 1].map(|_| ports.iter().map(|&p| Wire::own(p)).collect())
}

/// The one reference content `nodes` is, if it is one.
fn lone_cell(ctx: &mut PlanCtx<'_, '_>, nodes: &[crate::dast::NodeId]) -> Option<RefId> {
    match ctx.math_tokens(nodes).ok()?.0[..] {
        [Token::Cell(p)] => Some(p),
        _ => None,
    }
}

/// The coordinates of the point or the vector reference `p` names whole,
/// where it has three, fixed at the load (#2989).
fn spatial(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Result<Option<Vec<Source>>> {
    if ctx.ref_kind(p) != Some(ValueKind::Point)
        || ctx.referent_dims(p, ComponentType::Vector) != Some(3) && !ctx.names_three(p)
    {
        return Ok(None);
    }
    let three = ["x", "y", "z"].map(|name| Ok(Source::reference(ctx.with_prop(p, name)?)));
    three.into_iter().collect::<Result<_>>().map(Some)
}

/// The one coordinate the point or the vector reference `p` names whole
/// has, fixed at the load, or the `<math>` of one number it names (#2989).
fn lone_coordinate(ctx: &mut PlanCtx<'_, '_>, p: RefId) -> Result<Option<Source>> {
    match ctx.ref_kind(p) {
        Some(ValueKind::Point) if ctx.referent_dims(p, ComponentType::Vector) == Some(1) => {
            Ok(Some(Source::reference(ctx.with_prop(p, "x")?)))
        }
        _ if super::names_one_number(ctx, p) => Ok(Some(Source::reference(p))),
        _ => Ok(None),
    }
}

/// Whether the content, one reference to a math whose tuple is known only
/// as the document runs (a list's entry), is wholly blank, a 0/1 port, and
/// its count, at least `last_given`. None for any other content.
fn lone_blank(
    ctx: &mut PlanCtx<'_, '_>,
    wiring: &mut ElemWiring,
    nodes: Option<&[crate::dast::NodeId]>,
    last_given: usize,
) -> Result<Option<[Port; 2]>> {
    let Some(nodes) = nodes else {
        return Ok(None);
    };
    let Some(p) = lone_cell(ctx, nodes) else {
        return Ok(None);
    };
    // A math input's value too, beside a coordinate attribute: one
    // coordinate while it is one (#4608).
    if ctx.ref_kind(p) != Some(ValueKind::Math)
        || !matches!(
            ctx.reference_type(p)?,
            None | Some(ComponentType::MathInput)
        )
        || ctx.referent_dims(p, ComponentType::Vector).is_some()
    {
        return Ok(None);
    }
    let Some(id) = ctx.operand_expr(&Source::reference(p)) else {
        return Ok(None);
    };
    let expr = wiring.hidden(Source::Flow(Flow::MathHandle(
        id,
        crate::program::Post::None,
    )));
    let blank = wiring.hidden(Source::computed(
        OpSpec::Sym(crate::program::SymKind::IsBlank { matrix: false }),
        vec![expr],
    ));
    let dims = wiring.hidden(Source::dims(p));
    let dims = wiring.hidden(Source::computed_k(OpSpec::Max, dims, last_given as f64));
    Ok(Some([blank, dims]))
}

#[cfg(all(test, feature = "testing"))]
#[path = "vector.spec.rs"]
mod spec;
