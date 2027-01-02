//! Copies, as planned: `extend` with a prop path, container copies, the
//! clone elements themselves, and the copy rules around a [`Planner::Plan`]
//! type's planner: a bare copy aliases every prop, and a copy with its own
//! attributes keeps the shared state they supply and shares the rest, its
//! load-time draw among it unless it gives what the draw depends on (ADR
//! 0059).

use super::remap::Remap;
use super::{PlanCtx, Planner, Planning};
use crate::compile::api::ListPiece;
use crate::compile::read::WrittenAt;
use crate::compile::*;
use crate::components::{AggOp, AttrKind, ChildrenKind, Collection, HOLD_PROPS};
use crate::program::TextRead;

/// The attribute, and the prop, that says which symbol a value is written
/// in.
const SYMBOL: &str = "variable";

/// Planning, copies: `extend` with a prop path, container copies, clones, and
/// the copy rules around a `Plan` type's planner. Reads the referent's record
/// and type, never its plan (ADR 0029).
/// What prop `pi` of an element made from one value holds, besides that
/// value: what its table computes where read of its other props (a math's
/// `text`, a boolean's), else nothing.
fn computed_or_absent(ty: ComponentType, pi: usize) -> Source {
    let def = ty.prop_defs()[pi];
    match def.from {
        crate::components::PropFrom::Computed { .. } => {
            Wire::from_table(ty, Port::table(pi)).source
        }
        _ => Source::absent(),
    }
}

/// The prop of a `ty` a value it is made from gives, where `value` is the
/// prop it shows: the one its children give, when `value` is computed from
/// it (an `<integer>`'s before it is rounded).
fn given_value(ty: ComponentType, value: usize) -> usize {
    use crate::components::PropFrom;
    let defs = ty.prop_defs();
    let children = || {
        defs.iter()
            .position(|d| matches!(d.from, PropFrom::Children))
    };
    match defs[value].from {
        PropFrom::Computed { .. } => children().unwrap_or(value),
        _ => value,
    }
}

impl<'a> Planning<'a> {
    /// Where element `e` of template `t` is written: a clone an unlinked
    /// copy holds, as what it was cloned from is (#4438).
    pub(super) fn written_at(&self, mut t: TemplateId, mut e: ElemId) -> (TemplateId, ElemId) {
        while let row = self.rd.referent_row(t, e)
            && row.node == NodeId::NONE
            && row.cloned
            && row.copy.unlinked()
            && let Some((of, _)) = self.clones.origin(t, e)
            && of != (t, e)
        {
            (t, e) = of;
        }
        (t, e)
    }

    /// Whether reference `p` names an answer's boolean response record
    /// (`$a.submittedResponse`, `$a.currentResponses.bi`), the answer's own
    /// or its input's, missing before the first submission (ANSWERS-1.2). Only a boolean one: any other
    /// is no boolean, a type mismatch (VALUES-1.2).
    pub(super) fn reads_response(&self, t: TemplateId, p: RefId) -> bool {
        self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Boolean)
            && self
                .rd
                .static_target(&self.ar, t, p)
                .is_some_and(|(rt, x)| {
                    let ty = self.rd.own_row(rt, x).component_type;
                    ty == crate::components::Role::Response.ty()
                        || (ty.def().machinery == Some(crate::components::Machinery::Answer)
                            && self.ar.refs[p.index()]
                                .prop
                                .is_none_or(|rp| rp.is("submitted")))
                })
    }

    /// Whether reference `p` reads what a conditional with no `<else>`
    /// shows, missing while no case is.
    pub(super) fn shows_nothing_at_times(&self, p: RefId) -> bool {
        self.ar.refs[p.index()].steps.iter().any(|s| {
            matches!(s, Step::Iface(cid, _) if {
                let def = self.rd.choice(*cid);
                def.reactive && def.conditions.last().is_some_and(|c| c.is_some())
            })
        })
    }

    /// Whether reference `p` may name nothing, so read as missing: by an
    /// index (`$b[$v]`), which may be past the end, or in a conditional
    /// that may show no case.
    pub(super) fn may_be_missing(&self, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        !plan.entries.is_empty()
            || plan
                .steps
                .iter()
                .any(|s| matches!(s, Step::Iter(_) | Step::Item(..) | Step::InOption(_)))
            || self.shows_nothing_at_times(p)
    }

    /// What a `<boolean>` made from reference `p` reads, `source` as
    /// read so far: an answer's response not yet submitted is missing,
    /// which a boolean is never (VALUES-1.3), so it reads as whether the
    /// response holds, false before the first submission (ANSWERS-1.2);
    /// one that may be missing as itself or false, so a write reaches it
    /// (#4455); any other reference as it is.
    fn boolean_read(
        &self,
        t: TemplateId,
        ty: ComponentType,
        p: RefId,
        source: Source,
        hidden: &mut Vec<Source>,
    ) -> Source {
        if !ty.plays(crate::components::Role::BooleanValue) {
            return source;
        }
        let response = self.reads_response(t, p);
        if !response && !self.may_be_missing(p) {
            return source;
        }
        let held = Port::table(ty.prop_defs().len() + hidden.len());
        hidden.push(source);
        if response {
            Source::computed(OpSpec::Truthy, vec![held])
        } else {
            Source::computed_k(OpSpec::BlankTo, held, 0.0)
        }
    }

    /// A `<boolean extend="$b">` whose value is its referent's, where that
    /// may name nothing, reads it as itself or false (VALUES-1.3, #4455),
    /// as one made from a boolean's value does ([`Self::boolean_read`]).
    pub(super) fn boolean_never_missing(&mut self, t: TemplateId, e: ElemId) {
        let row = self.rd.own_row(t, e);
        let ty = row.component_type;
        if !ty.plays(crate::components::Role::BooleanValue)
            || row.node == NodeId::NONE
            || self.rd.dast.kind(row.node) != NodeKind::Element
        {
            return;
        }
        let (Some(value), Some(p)) = (
            ty.prop_index("value"),
            self.tables[t.index()].plans[e.index()].extend,
        ) else {
            return;
        };
        if !self.may_be_missing(p) {
            return;
        }
        let props = &mut self.tables[t.index()].plans[e.index()].props;
        if let Some(Source::Flow(Flow::Alias(Arg::Ref(..)))) = props.get(value) {
            let held = Port::table(props.len());
            let read = std::mem::replace(
                &mut props[value],
                Source::computed_k(OpSpec::BlankTo, held, 0.0),
            );
            props.push(read);
        }
    }

    /// An attribute of a `<module>`, as written or as a copy of one, that
    /// gives the content of a number or a math its `<moduleAttributes>`
    /// declares and reads what a reader enters: an info at it, at load, as
    /// the value is a blank while that is none (ADR 0117, DIAGNOSTICS-2.9,
    /// #5180).
    pub(super) fn info_module_attr_from_input(&mut self, t: TemplateId, e: ElemId) {
        let row = self.rd.own_row(t, e);
        let (d, node) = (self.rd.dast, row.node);
        if node == NodeId::NONE
            || d.kind(node) != NodeKind::Element
            || d.str(node) != "module"
            || self.rd.is_extend_elem(t, e)
        {
            return;
        }
        let scope = row.name_scope;
        let attrs: Vec<AttrId> = d.attrs(node).collect();
        for a in attrs {
            let name = d.attr_name(a).to_string();
            let Some(declared) = self.rd.module_declared(&self.ar, t, e, &name) else {
                continue;
            };
            let ty = self.rd.own_row(t, declared).component_type;
            // An answer's response is what was submitted, compared as a
            // blank until then (VALUES-1.3): no info.
            let names_answer = d.attr_children(a).iter().any(|&m| {
                d.kind(m) == NodeKind::Macro
                    && d.macro_path(m).first().is_some_and(|&id| {
                        let name = d.strings.get(id).trim();
                        NodeId::below(d.len()).any(|x| {
                            d.kind(x) == NodeKind::Element
                                && d.str(x) == "answer"
                                && d.attr_peek(x, "name").is_some_and(|n| {
                                    matches!(d.attr_children(n), &[k]
                                        if d.kind(k) == NodeKind::Text && d.str(k).trim() == name)
                                })
                        })
                    })
            });
            if names_answer
                || !matches!(ty.tag(), "number" | "integer" | "math")
                || !self.rd.names_what_is_entered(t, scope, d.attr_children(a))
            {
                continue;
            }
            let mut diag = crate::diagnostics::Diagnostic::info(
                "cells-setting-default",
                Some(node),
                format!(
                    "`{name}` is read from what a reader enters: while that is no value it takes, the result is a blank"
                ),
            );
            diag.args = crate::diagnostics::texts(crate::diagnostics::meanwhile_args(
                &name,
                crate::diagnostics::Meanwhile::Blank,
            ));
            diag.attribute = Some(name);
            self.ar.report(diag);
        }
    }

    /// `extend="$c.prop"`: the element's value props alias the named prop.
    pub(super) fn plan_extend_prop(&mut self, t: TemplateId, e: ElemId, p: RefId) -> Result<()> {
        let component_type = self.rd.own_row(t, e).component_type;
        // One value can't be made from a property that is a list, whatever
        // its count (`<math extend="$P.xs"/>`, a tally's `categories`,
        // LISTS-1.3, #4735).
        let plan = &self.ar.refs[p.index()];
        if matches!(
            component_type.def().extend_value,
            Some(ExtendValue::Point(_) | ExtendValue::Expr(_))
        ) && plan.entries.is_empty()
            && plan.then.is_none()
            && plan.prop.is_some_and(|rp| {
                rp.sel.is_list_parts()
                    || matches!(rp.sel, PropSel::At(PropAt::List) | PropSel::TableList)
                    || rp.is_points_as_math()
                    // A named sequence the reference writes (a tally's
                    // `categories`), not one a point reads a math by.
                    || matches!(rp.sel, PropSel::At(PropAt::Sequence(_)))
                        && plan.node != NodeId::NONE
                        && self.rd.dast.macro_path(plan.node).last().is_some_and(|&last| {
                            rp.name().eq_ignore_ascii_case(self.rd.dast.strings.get(last))
                        })
            })
        {
            return Err(Error::ExtendsSeveral {
                referent: self.ar.ref_display(self.rd.dast, p).to_string(),
                kind: "property".into(),
                component_type: component_type.tag().into(),
            });
        }
        // Nor from a choice input that chooses several, named whole: its
        // value is the list of what is chosen, whatever is (LISTS-1.3,
        // #5021).
        let plan = &self.ar.refs[p.index()];
        if matches!(
            component_type.def().extend_value,
            Some(ExtendValue::Point(_) | ExtendValue::Expr(_))
        ) && plan.entries.is_empty()
            && plan.then.is_none()
            && plan.node != NodeId::NONE
            && self.rd.dast.macro_path(plan.node).len() == 1
            && let Some((rt, x)) = self.rd.static_target(&self.ar, t, p)
            && let target = self.rd.referent_row(rt, x)
            && target.component_type.tag().ends_with("hoiceInput")
            && target.written() != NodeId::NONE
            && self
                .rd
                .dast
                .attr_peek(target.written(), "selectMultiple")
                .is_some_and(|a| {
                    let d = self.rd.dast;
                    !matches!(d.attr_children(a), &[k]
                    if d.kind(k) == NodeKind::Text && d.str(k).trim().eq_ignore_ascii_case("false"))
                })
        {
            return Err(Error::ExtendsSeveral {
                // Its list, whose entry the hint names.
                referent: format!("{}.selectedValues", self.rd.dast.macro_written(plan.node)),
                kind: "`<choiceInput selectMultiple>`".into(),
                component_type: component_type.tag().into(),
            });
        }
        // A text can't be made from a point (TYPES-2.1): a point-valued
        // prop (`$c.center`) is no text.
        if let Some(ExtendValue::Scalar(value)) = component_type.def().extend_value
            && component_type
                .prop_defs()
                .get(value)
                .is_some_and(|d| d.text)
            && self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Point)
        {
            return Err(Error::ExtendTypeMismatch {
                referent: self.ar.ref_display(self.rd.dast, p).to_string(),
                referent_type: "point".into(),
                component_type: component_type.tag().into(),
            });
        }
        // A point or a vector made from an entry of a list of math inputs
        // or maths: missing, with an info, while it starts as no tuple
        // (#4480).
        let coords = matches!(
            component_type.text_kind(),
            Some(crate::components::TextKind::Coords(..))
        );
        if coords && self.ar.refs[p.index()].entries.len() == 1 {
            let record = self.parsed.record(t, e)?;
            let mut ctx = PlanCtx::new(self, t, e, record, Vec::new(), None);
            crate::components::geometry::point::info_no_tuple_entry(&mut ctx, component_type);
        }
        // From an answer's submitted responses, which hold none until a
        // submission: missing, with an info, until they hold one (#4480).
        let plan = &self.ar.refs[p.index()];
        if coords
            && plan.entries.is_empty()
            && plan.node != NodeId::NONE
            && plan.prop.is_some()
            && (self.rd.dast.macro_path(plan.node).last())
                .is_some_and(|&s| self.rd.dast.strings.get(s).trim() == "submittedResponses")
        {
            let source = format!("${}", self.rd.dast.macro_written(plan.node));
            let tag = component_type.tag();
            let message = format!(
                "`{source}` holds no value now, so this `<{tag}>` is missing until it holds one."
            );
            let args = [
                ("componentType", tag.to_string()),
                ("source", source),
                ("count", "0".to_string()),
                ("holds", "none".to_string()),
            ];
            let record = self.parsed.record(t, e)?;
            let mut ctx = PlanCtx::new(self, t, e, record, Vec::new(), None);
            ctx.info_at_attribute(None, "doenet-i0061", &message, &args);
        }
        // Of a component whose content holds a reference, which stays live
        // in the copy (COPIES-1.6): as an extend, but for a coordinate
        // written with none, the copy's own.
        let live = self.live_in_a_copy(t, e, p);
        // A math of any number of entries as a point or a vector: one with
        // the reference as its content (#2989).
        let plan = &self.ar.refs[p.index()];
        if matches!(live, None | Some([true, true]))
            && component_type.def().children.kind == ChildrenKind::Math
            && matches!(
                component_type.text_kind(),
                Some(crate::components::TextKind::Coords(..))
            )
            && plan.node != NodeId::NONE
            // Not of the case a copy holds (COPIES-1.1): its `$cc` written
            // again would name the conditional, which follows its case.
            && !matches!(plan.steps.last(), Some(Step::Iface(cid, _)) if self.rd.choice(*cid).follow_held)
            && (plan.entries.is_empty()
                && (plan
                    .prop
                    .is_some_and(|rp| {
                        Some(rp.sel) == rp.of.resolve_prop("expr")
                            // An iterate's entries, a tuple (#4287).
                            || rp.of.plays(Role::Item)
                                && Some(rp.sel) == rp.of.resolve_prop("value")
                    })
                    // Or a value that is a math (a math input's).
                    || self.rd.names_live_math(&self.ar, t, p))
                // Or any math, for a type with no way of its own to take
                // one.
                || matches!(component_type.def().extend_value, Some(ExtendValue::Attr(_)))
                    && self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Math))
        {
            self.plan_extend_prop_as_children(t, e, p)?;
            if self.rd.own_row(t, e).copy.unlinked() && live.is_none() {
                self.seed_what_reads(t, e, p);
            }
            return Ok(());
        }
        // A point can't be made from a text either (TYPES-2.2): a text
        // response (`$a.currentResponses.ti`), a text choice's value.
        if matches!(
            component_type.def().extend_value,
            Some(ExtendValue::Point(_))
        ) && self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Text)
        {
            return Err(Error::ExtendTypeMismatch {
                referent: self.ar.ref_display(self.rd.dast, p).to_string(),
                referent_type: "text".into(),
                component_type: component_type.tag().into(),
            });
        }
        // Nor a boolean from a number, a math or a point (REFERENCES-2.2):
        // `<boolean extend="$m[1]"/>`. An answer's response, whose type the
        // submission tells, may be one.
        let response = self
            .rd
            .static_target(&self.ar, t, p)
            .is_some_and(|(rt, x)| {
                let ty = self.rd.own_row(rt, x).component_type;
                ty == crate::components::Role::Response.ty() || ty.tag() == "answer"
            });
        if component_type.plays(crate::components::Role::BooleanValue)
            && !response
            && let Some(kind) = self.rd.ref_value_kind(&self.ar, t, p)
            && let Some(referent_type) = match kind {
                ValueKind::Number => Some("number"),
                ValueKind::Math => Some("math"),
                ValueKind::Point => Some("point"),
                _ => None,
            }
        {
            let d = self.rd.dast;
            let node = self.ar.refs[p.index()].node;
            let referent = if node != NodeId::NONE && d.kind(node) == NodeKind::Macro {
                d.macro_written(node)
            } else {
                self.ar.ref_display(d, p).to_string()
            };
            let hint = if kind == ValueKind::Point {
                String::new()
            } else {
                format!(". To test it, write <boolean>${referent} != 0</boolean>")
            };
            return Err(Error::ExtendNotA {
                referent,
                referent_type: referent_type.into(),
                component_type: component_type.tag().into(),
                hint,
            });
        }
        // A text made from a value (REFERENCES-2.2), by an extend or a copy
        // (COPIES-1.8): planned as one with the value written in it, which
        // shows it, and reads its words and characters (#2988). A linked
        // extend of a text's own value too; a copy of one is a seed below.
        if let Some(ExtendValue::Scalar(value)) = component_type.def().extend_value
            && component_type
                .prop_defs()
                .get(value)
                .is_some_and(|d| d.text)
            && match self.rd.ref_value_kind(&self.ar, t, p) {
                None => false,
                Some(ValueKind::Text) => !self.rd.own_row(t, e).copy.unlinked(),
                Some(_) => true,
            }
            && component_type.def().children.kind == ChildrenKind::Value
        {
            self.plan_extend_prop_as_children(t, e, p)?;
            if self.rd.own_row(t, e).copy.unlinked() && !self.stays_live_in_a_copy(t, p) {
                self.hold_text(t, e, given_value(component_type, value));
            }
            return Ok(());
        }
        if let Some(live @ ([true, false] | [false, true])) = live {
            let [x, y] = live_coords(p, live);
            match component_type.def().extend_value {
                Some(ExtendValue::Point(wire)) => {
                    self.tables[t.index()].plans[e.index()].props = wire(x, y);
                    return Ok(());
                }
                Some(ExtendValue::Attr(name))
                    if let Some(i) =
                        (component_type.def().attributes.iter()).position(|d| d.name == name) =>
                {
                    let point = record::PointAttr::Point(GivenPoint::Tuple([x, y]));
                    let record =
                        (self.parsed.record(t, e)?).given_attr(i, record::AttrValue::Point(point));
                    return self.plan_record(t, e, component_type, record, None);
                }
                _ => {}
            }
        }
        // A copy of a prop holds the value the prop has when the copy is
        // made (COPIES-1.5, ADR 0056): a seed of its value.
        if self.rd.own_row(t, e).copy.unlinked() && live.is_none() {
            // A math of a number (`<math copy="$P.x"/>`) holds it as a
            // numeric math does: in its value (COPIES-1.5).
            let as_number = matches!(
                component_type.def().extend_value,
                Some(ExtendValue::Expr(_))
            ) && self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Number);
            let scalar = match component_type.def().extend_value {
                Some(ExtendValue::Scalar(value)) => Some(given_value(component_type, value)),
                _ if as_number => component_type.prop_index("value"),
                _ => None,
            };
            // A list's copy of a point's or a vector's coordinates as a
            // list (`<list copy="$P.xs"/>`, #2989): an entry per
            // coordinate, as an extend makes, each holding its value when
            // the copy is made.
            if scalar.is_none()
                && matches!(
                    component_type.def().extend_value,
                    Some(ExtendValue::Children)
                )
                && component_type.def().children.kind == ChildrenKind::List
                && self.ar.refs[p.index()]
                    .prop
                    .is_some_and(|rp| rp.sel.is_list_parts())
                && self.ar.refs[p.index()].entries.is_empty()
            {
                self.plan_prop_as_children(t, e, p)?;
                self.hold_what_reads(t, e, &[self.ar.refs[p.index()].node], &[]);
                return Ok(());
            }
            // A list of points copied from a property that is a list of
            // them (`<list copy="$poly.vertices"/>`, #4439): its points, as
            // an extend makes them, each holding its value when the copy is
            // made (COPIES-1.5).
            if scalar.is_none()
                && matches!(component_type.def().extend_value, Some(ExtendValue::List))
                && component_type.lists_points()
                && self.ar.refs[p.index()].prop.is_some()
                && matches!(self.rd.array_items_of_plan(&self.ar, t, p), Ok(Some(_)))
                && !self.adds_or_cuts_entries(t, e)
            {
                self.plan_extend_prop_as_children(t, e, p)?;
                self.hold_what_reads(t, e, &[self.ar.refs[p.index()].node], &[]);
                return Ok(());
            }
            // A math of a math (`<math copy="$m.value"/>`, `$l[2]` of a list
            // of maths) holds the expression it is when the copy is made
            // (COPIES-1.5, #3477): what an extend would show, its value.
            // A copy of a whole component of another type (`copy="$t"` of a
            // text) is of its DoenetML, whose references stay live
            // (COPIES-1.6): still refused, not held.
            let of_value = self.made_from_a_value(t, p);
            // A point's coordinates are a math's tuple (REFERENCES-2.2): a
            // math copied from a point holds them, as one copied from its
            // `coords` (#5001).
            let of_point = self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Point);
            // So does one copied from an input, of the value the reader
            // gave it (REFERENCES-1.1, #3694).
            let of_input = (self.ar.refs[p.index()].prop)
                .is_none_or(|rp| rp.of.default_sel() == Some(rp.sel))
                && self.ar.refs[p.index()].entries.is_empty()
                && self
                    .rd
                    .ref_target_type(&self.ar, t, p)
                    .ok()
                    .flatten()
                    .is_some_and(|ty| ty.response().is_some());
            if scalar.is_none()
                && matches!(
                    component_type.def().extend_value,
                    Some(ExtendValue::Expr(_))
                )
                && (self.rd.own_row(t, e).copy == crate::dast::CopyKind::CopyWithState
                    || !self.names_a_component(p)
                    || self.names_collected(p)
                    || self.names_a_live_iteration(p)
                    || of_value
                    || of_point
                    || of_input)
                && let Some(expr) = component_type.prop_index("expr")
                && let Some(value) = component_type.prop_index("value")
            {
                let mut props = self.extended_expr(t, e, p)?;
                let id = props.iter().find_map(|s| match s {
                    Source::Flow(Flow::MathHandle(id, post)) => Some((*id, *post)),
                    _ => None,
                });
                if let Some((id, post)) = id {
                    let held = Port::table(props.len());
                    props.push(Source::sym_expr(id, post));
                    props[expr] = Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(Arg::Own(held))));
                    props[value] = Source::computed(
                        OpSpec::Sym(crate::program::SymKind::Evaluate),
                        vec![Port::table(expr)],
                    );
                    if let Some(written) = component_type.prop_index("written") {
                        props[written] = Source::absent();
                    }
                    // How the math was simplified and expanded when it was
                    // copied is the copy's, where it writes neither.
                    let plan = &self.ar.refs[p.index()];
                    let of = plan
                        .prop
                        .filter(|rp| {
                            plan.entries.is_empty()
                                && plan.then.is_none()
                                && rp.of.default_sel() == Some(rp.sel)
                        })
                        .map(|rp| rp.of);
                    for name in ["simplify", "expand"] {
                        if let Some(k) = component_type.prop_index(name)
                            && !crate::compile::unread_derived(component_type.prop_defs()[k])
                            && let Some(of) = of
                            && of
                                .prop_index(name)
                                .is_some_and(|i| of.prop_defs()[i].echo.is_some())
                        {
                            let q = self.rd.plan_with_prop(&mut self.ar, t, p, name)?;
                            props[k] = Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(Arg::Ref(
                                q,
                                Sel::Whole,
                            ))));
                        }
                    }
                    self.tables[t.index()].plans[e.index()].props = props;
                    return Ok(());
                }
            }
            // A point of a prop that is one (`<point copy="$s.vertices[2]"/>`,
            // `copy="$c.center"`): each coordinate holds what it is when
            // the copy is made. One of a value's dimension that is no
            // shape's point is refused, as its third is not read here.
            if let Some(ExtendValue::Point(wire)) = component_type.def().extend_value
                && self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Point)
                && let vertex = self.rd.live_vertex(&mut self.ar, t, p, 0)
                && (vertex.is_some()
                    || !self.rd.names_three(&mut self.ar, t, p, 0)
                        && !self.rd.names_live_entry(&mut self.ar, t, p, 0))
            {
                // Coordinates written in the copy replace its (COPIES-1.5).
                let (d, node) = (self.rd.dast, self.rd.own_row(t, e).node);
                let writes = |name| node != NodeId::NONE && d.attr_peek(node, name).is_some();
                let content = node != NodeId::NONE
                    && d.children(node).iter().any(|&n| {
                        !self.rd.is_not_content(n)
                            && (d.kind(n) != NodeKind::Text || !d.str(n).trim().is_empty())
                    });
                if content || writes("coords") || writes("xs") {
                    let record = self.parsed.record(t, e)?;
                    return self.plan_record(t, e, component_type, record, None);
                }
                // One beside the others it copied: planned as a point with
                // that alone, the others held.
                let given = ["x", "y", "z"].map(writes);
                let seed = |arg| Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(arg)));
                let [x, y] = [0, 1].map(|j| seed(Arg::Ref(p, Sel::Coord(j))));
                let may_be_none = self.names_a_live_iteration(p);
                let mut props = if given.contains(&true) {
                    let record = self.parsed.record(t, e)?;
                    self.plan_record(t, e, component_type, record, None)?;
                    let mut props = self.tables[t.index()].plans[e.index()].props.clone();
                    for (name, value, given) in [("x", x, given[0]), ("y", y, given[1])] {
                        if let Some(k) = component_type.prop_index(name).filter(|_| !given) {
                            props[k] = value;
                        }
                    }
                    props
                } else {
                    wire(x, y)
                };
                if let Some([third, dims]) = vertex.filter(|_| !given[2])
                    && let Some(z) = component_type.prop_index("z")
                    && let Some(n) = component_type.prop_index("numDimensions")
                {
                    // The third, held as math, as the number it is.
                    props.push(Source::reference(third));
                    let held = Port::table(props.len() - 1);
                    props.push(Source::value_of(held, held));
                    props[z] = seed(Arg::Own(Port::table(props.len() - 1)));
                    props[n] = seed(Arg::Ref(dims, Sel::Whole));
                }
                // One copied while there was none is the blank (VALUES-1.3).
                else if may_be_none
                    && !given.contains(&true)
                    && let Some(n) = component_type.prop_index("numDimensions")
                    && let (Some(x), Some(y)) = (
                        component_type.prop_index("x"),
                        component_type.prop_index("y"),
                    )
                {
                    props.push(Source::computed(
                        OpSpec::BlankTo,
                        vec![Port::table(x), Port::table(y)],
                    ));
                    let either = Port::table(props.len() - 1);
                    props[n] = Source::computed_k(OpSpec::BlankWith, either, 2.0);
                }
                self.tables[t.index()].plans[e.index()].props = props;
                return Ok(());
            }
            // A vector of an entry of a list of vectors that is a value: its
            // displacement and its tail, each held as it is when the copy is
            // made, so it moves on its own (COPIES-1.5, #5310).
            if let Some(ExtendValue::Attr("displacement")) = component_type.def().extend_value
                && let Some(CopiedEntry::Value) = self.copied_entry(t, p)
                && let decls = component_type.def().attributes
                && let Some(di) = decls.iter().position(|d| d.name == "displacement")
                && let Some(ti) = decls.iter().position(|d| d.name == "tail")
                && let Some(tail_prop) = RefProp::named(component_type, "tail")
            {
                let mut tail = self.ar.refs[p.index()].clone();
                tail.prop = Some(tail_prop);
                let tail = self.ar.push_ref(tail);
                let seed = |q, j| {
                    Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(Arg::Ref(q, Sel::Coord(j)))))
                };
                let point = |q| {
                    record::AttrValue::Point(record::PointAttr::Point(GivenPoint::Tuple([
                        seed(q, 0),
                        seed(q, 1),
                    ])))
                };
                let record = self
                    .parsed
                    .record(t, e)?
                    .given_attr(di, point(p))
                    .given_attr(ti, point(tail));
                return self.plan_record(t, e, component_type, record, None);
            }
            // A vector of a point (`<vector copy="$P"/>`): its displacement
            // the point's coordinates, each held as it is when the copy is
            // made (REFERENCES-2.2, COPIES-1.5, #5001).
            if let Some(ExtendValue::Attr(name)) = component_type.def().extend_value
                && let Some(i) = component_type
                    .def()
                    .attributes
                    .iter()
                    .position(|d| d.name == name && matches!(d.kind, AttrKind::Point))
                && self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Point)
                // A point, or a property that is one: an entry (of a sort
                // of vectors), and a whole one of another type, are not.
                && self.ar.refs[p.index()].entries.is_empty()
                && (self.ar.refs[p.index()].prop.is_some()
                    || self.rd.ref_target_type(&self.ar, t, p).ok().flatten().is_some_and(|ty| {
                        matches!(ty.def().extend_value, Some(ExtendValue::Point(_)))
                    }))
                && !self.rd.names_three(&mut self.ar, t, p, 0)
                && !self.rd.names_live_entry(&mut self.ar, t, p, 0)
            {
                // Content or coordinates written in the copy replace its
                // value (COPIES-1.5).
                let (d, node) = (self.rd.dast, self.rd.own_row(t, e).node);
                let writes = |name| node != NodeId::NONE && d.attr_peek(node, name).is_some();
                let content = node != NodeId::NONE
                    && d.children(node).iter().any(|&n| {
                        !self.rd.is_not_content(n)
                            && (d.kind(n) != NodeKind::Text || !d.str(n).trim().is_empty())
                    });
                if content || ["head", "tail", "displacement"].into_iter().any(writes) {
                    let record = self.parsed.record(t, e)?;
                    return self.plan_record(t, e, component_type, record, None);
                }
                let seed =
                    |j| Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(Arg::Ref(p, Sel::Coord(j)))));
                let point = GivenPoint::Tuple([seed(0), seed(1)]);
                let value = record::AttrValue::Point(record::PointAttr::Point(point));
                let record = self.parsed.record(t, e)?.given_attr(i, value);
                return self.plan_record(t, e, component_type, record, None);
            }
            // An entry of a sort of vectors: the vector it is, with the
            // tail of its operand, held as made (COPIES-1.5, #4917).
            if let Some(ExtendValue::Attr(_)) = component_type.def().extend_value
                && let Some(planned) = self.sorted_vector_ends(t, e, p)
            {
                planned?;
                self.seed_what_reads(t, e, p);
                return Ok(());
            }
            let Some(value) = scalar else {
                return Err(self.copies_no_value(p, component_type));
            };
            // A seed is the value as it is held: a number's seed from a text
            // would be the text's string id read as the number, so that copy
            // is refused until a seed of the converted value is made. (A
            // text's copy of a value is planned above, COPIES-1.8.)
            let text = component_type
                .prop_defs()
                .get(value)
                .is_some_and(|d| d.text);
            // A number's copy of a text seeds from the number the text
            // reads as, as its extend reads it (COPIES-1.8), below.
            let of_text = !text && self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Text);
            if let Some(kind) = self.rd.ref_value_kind(&self.ar, t, p)
                && text != (kind == ValueKind::Text)
                && !of_text
            {
                return Err(Error::Unsupported(format!(
                    "a copy of '${}', which is no {}, as a <{}>: the copy of its value as one is not made yet",
                    self.ar.ref_display(self.rd.dast, p),
                    if text { "text" } else { "value but a text" },
                    component_type.tag()
                )));
            }
            // A text's words, characters and math are read of its value:
            // planned as one holding the reference, its value a seed.
            if text && component_type.def().children.kind == ChildrenKind::Value {
                self.plan_extend_prop_as_children(t, e, p)?;
                if !(self.names_a_component(p) && self.reads_a_reference(t, p) == Some(true)) {
                    self.hold_text(t, e, value);
                }
                return Ok(());
            }
            // A number's seed from a math is the number the math is, its
            // handle being none: read through hidden ports, as a linked
            // one reads it.
            let whole = Arg::Ref(p, Sel::Whole);
            let mut hidden = Vec::new();
            let read = match self.read_as_number(
                t,
                component_type,
                value,
                Source::reference(p),
                &mut hidden,
                false,
            ) {
                Source::Flow(Flow::Alias(_)) if of_text => {
                    return Err(Error::Unsupported(format!(
                        "a copy of '${}', which is no value but a text, as a <{}>: the copy of its value as one is not made yet",
                        self.ar.ref_display(self.rd.dast, p),
                        component_type.tag()
                    )));
                }
                Source::Flow(Flow::Alias(_)) => whole,
                read => {
                    hidden.push(read);
                    let n = component_type.prop_defs().len() + hidden.len();
                    Arg::Own(Port::table(n - 1))
                }
            };
            // Of a text whose value its content makes (`<text>$ti</text>`),
            // no input: the copy is that content again, read live
            // (COPIES-1.6); an input's value is held (COPIES-2.2).
            let node = self.rd.own_row(t, e).node;
            let written_bare = node != NodeId::NONE
                && crate::dast::EXTEND_ATTRS
                    .iter()
                    .find_map(|a| self.rd.dast.attr_peek(node, a))
                    .and_then(|a| self.rd.single_macro(a))
                    .is_some_and(|m| self.rd.dast.macro_parts(m).len() == 1);
            let live = of_text
                && written_bare
                && self
                    .rd
                    .static_target(&self.ar, t, p)
                    .is_some_and(|(rt, x)| !self.rd.own_row(rt, x).component_type.is_input());
            let mut props: Vec<Source> = (0..component_type.prop_defs().len())
                .map(|pi| {
                    if pi == value && live {
                        match read {
                            Arg::Own(q) => Source::own(q),
                            r => Source::Flow(Flow::Alias(r)),
                        }
                    } else if pi == value {
                        Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(read)))
                    } else if as_number && component_type.prop_defs()[pi].name == "numDimensions" {
                        // Held in its value, a math of one entry.
                        Source::constant(1.0)
                    } else {
                        computed_or_absent(component_type, pi)
                    }
                })
                .collect();
            props.extend(hidden);
            self.tables[t.index()].plans[e.index()].props = props;
            return Ok(());
        }
        // A point from a coordinate of a point or a vector (`<point
        // extend="$P.x"/>`), one math, which is no tuple: one with the
        // reference as its content, missing, with an info (REFERENCES-1.1,
        // #3444, #4480). A number of another kind is no point (TYPES-2.1).
        let plan = &self.ar.refs[p.index()];
        let coordinate = plan.entries.is_empty()
            && plan.then.is_none()
            && plan.prop.is_some_and(|rp| {
                matches!(
                    rp.of.text_kind(),
                    Some(crate::components::TextKind::Coords(..))
                ) && matches!(rp.name().as_ref(), "x" | "y" | "z")
            });
        if matches!(
            component_type.def().extend_value,
            Some(ExtendValue::Point(_))
        ) && coordinate
            && self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Number)
            && self.ar.refs[p.index()].node != NodeId::NONE
            && self.rd.live_vertex(&mut self.ar, t, p, 0).is_none()
        {
            return self.plan_extend_prop_as_children(t, e, p);
        }
        let props = match component_type.def().extend_value {
            Some(ExtendValue::Scalar(value)) => {
                // A number reads what may be a math cell as its number.
                let value = given_value(component_type, value);
                let mut hidden = Vec::new();
                let read = self.read_as_number(
                    t,
                    component_type,
                    value,
                    Source::reference(p),
                    &mut hidden,
                    false,
                );
                let read = self.boolean_read(t, component_type, p, read, &mut hidden);
                let mut props: Vec<Source> = (0..component_type.prop_defs().len())
                    .map(|pi| {
                        if pi == value {
                            read.clone()
                        } else {
                            // A mathInput bound to a cell is a numeric input:
                            // no expression of its own.
                            computed_or_absent(component_type, pi)
                        }
                    })
                    .collect();
                props.extend(hidden);
                props
            }
            Some(ExtendValue::Point(wire)) => {
                // A vertex of a shape of a value's dimension gives it.
                if self.rd.live_vertex(&mut self.ar, t, p, 0).is_some() {
                    let how = super::Follow::Point {
                        last_given: 0,
                        z_given: false,
                    };
                    self.follow_dims
                        .push(super::FollowDims { at: (t, e), p, how });
                }
                let first = self.first_of_tuple(t, p);
                let of_math = first.is_some();
                let mut props = wire(first.unwrap_or(Source::coord(p, 0)), Source::coord(p, 1));
                // Of a math: its third, and as many as it has, while it has
                // more than one.
                if of_math
                    && let Some(n) = component_type.prop_index("numDimensions")
                    && let Some(z) = component_type.prop_index("z")
                {
                    props[z] = Source::coord(p, 2);
                    props.push(Source::dims(p));
                    let held = Port::table(props.len() - 1);
                    props.push(Source::op(
                        OpSpec::Lt,
                        vec![Arg::Const(1.0), Arg::Own(held)],
                    ));
                    let shown = Port::table(props.len() - 1);
                    props.push(Source::computed_k(
                        OpSpec::ZeroTo,
                        shown,
                        crate::program::MISSING,
                    ));
                    let gate = Port::table(props.len() - 1);
                    props[n] = Source::computed(OpSpec::Mul, vec![held, gate]);
                }
                // None while what it names has none.
                else if self.rd.may_have_no_coords(&mut self.ar, t, p)
                    && let Some(n) = component_type.prop_index("numDimensions")
                    && let (Some(x), Some(y)) = (
                        component_type.prop_index("x"),
                        component_type.prop_index("y"),
                    )
                {
                    let [x, y] = [x, y].map(Port::table);
                    props.push(Source::computed(OpSpec::BlankTo, vec![x, y]));
                    let either = Port::table(props.len() - 1);
                    props[n] = Source::computed_k(OpSpec::BlankWith, either, 2.0);
                }
                props
            }
            Some(ExtendValue::Expr(_)) => self.extended_expr(t, e, p)?,
            // The points of a list the source counts, as those of one
            // written with the reference: every reader finds them there. So
            // are those of one with entries or a `maxNumber` of its own,
            // refused where only a value says how many the source has.
            Some(ExtendValue::List)
                if matches!(self.rd.array_items_of_plan(&self.ar, t, p), Ok(Some(_)))
                    || self.adds_or_cuts_entries(t, e) =>
            {
                self.count_known(t, p)?;
                return self.plan_extend_prop_as_children(t, e, p);
            }
            // Its points are the list's, synthesized when built; its own
            // props are none.
            Some(ExtendValue::List) => {
                self.tables[t.index()].plans[e.index()].from = Some(p);
                let mut props = vec![Source::absent(); component_type.prop_defs().len()];
                // As many as that list has.
                let len_of = |ty: ComponentType| {
                    ty.prop_defs()
                        .iter()
                        .position(|d| matches!(d.from, crate::components::PropFrom::ListLen))
                };
                if let Some(rp) = self.ar.refs[p.index()].prop
                    && let Some(own) = len_of(component_type)
                {
                    if rp.sel == PropSel::TableList {
                        let n = rp.of.table_points().map_or(0, <[_]>::len);
                        props[own] = Source::constant(n as f64);
                    } else if let Some(count) = len_of(rp.of)
                        && rp.sel == PropSel::At(PropAt::List)
                    {
                        let name = rp.of.prop_defs()[count].name;
                        let count = self.rd.plan_with_prop(&mut self.ar, t, p, name)?;
                        props[own] = Source::reference(count);
                    }
                }
                props
            }
            // `<vector extend="$v.displacement"/>`, `<numberList
            // extend="$A.matrixSize"/>`: the value given as an attribute or
            // as the children, planned by the type's planner (ADR 0073).
            Some(ExtendValue::Attr(name)) => {
                if let Some(ends) = self.sorted_vector_ends(t, e, p) {
                    return ends;
                }
                return self.plan_extend_prop_as_attr(t, e, p, name);
            }
            Some(ExtendValue::Children) => return self.plan_extend_prop_as_children(t, e, p),
            None => return Err(Error::PathTooDeep(self.ar.ref_display(self.rd.dast, p))),
        };
        self.tables[t.index()].plans[e.index()].props = props;
        Ok(())
    }

    /// The `valueOnBlank` and `valueOnNaN` element `e` writes, given the
    /// value reference `p` names by its `extend` or `copy` (VALUES-2.5,
    /// #4491): the value, unless it would be `＿` or no number. A text, a
    /// boolean and a list are planned with the reference as their content,
    /// and read them there.
    pub(super) fn extended_on_blank(&mut self, t: TemplateId, e: ElemId, p: RefId) -> Result<()> {
        let d = self.rd.dast;
        let row = self.rd.own_row(t, e);
        let (ty, node, scope) = (row.component_type, row.node, row.name_scope);
        if node == NodeId::NONE {
            return Ok(());
        }
        for (name, number_op) in [
            ("valueOnBlank", OpSpec::BlankTo),
            ("valueOnNaN", OpSpec::NanTo),
        ] {
            let Some(a) = d
                .attr_peek(node, name)
                .filter(|_| ty.def().attributes.iter().any(|k| k.name == name))
            else {
                continue;
            };
            let nodes: Vec<NodeId> = d.attr_children(a).to_vec();
            let (at, fallback, op) = match ty.def().extend_value {
                Some(ExtendValue::Scalar(value))
                    if ty
                        .prop_type(ty.prop_defs()[value].name)
                        .is_some_and(crate::components::PropType::is_number) =>
                {
                    let read = self
                        .rd
                        .plan_value(&mut self.ar, t, scope, name, &nodes, None)?;
                    let read = self.rd.number_of_text_ref(&mut self.ar, t, read);
                    (given_value(ty, value), read, number_op)
                }
                Some(ExtendValue::Expr(_)) => {
                    let Some(expr) = ty.prop_index("expr") else {
                        continue;
                    };
                    let (toks, src) = self.rd.math_tokens(&mut self.ar, t, scope, &nodes)?;
                    let id = self.rd.parse_tokens(&mut self.ar, &toks, src)?;
                    self.ar
                        .sym_text
                        .insert(id, SymText::Spelled(crate::compile::read::spelled(&toks)));
                    (
                        expr,
                        Source::sym_expr(id, crate::program::Post::None),
                        OpSpec::Sym(crate::program::SymKind::MathOnBlank),
                    )
                }
                _ => continue,
            };
            d.attr(node, name);
            let may_be_nan = matches!(op, OpSpec::Sym(_)).then(|| {
                let math = self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Math);
                Source::constant(f64::from(u8::from(math)))
            });
            let props = &mut self.tables[t.index()].plans[e.index()].props;
            let mut args = vec![Port::table(props.len()), Port::table(props.len() + 1)];
            if may_be_nan.is_some() {
                args.push(Port::table(props.len() + 2));
            }
            let held = std::mem::replace(&mut props[at], Source::computed(op, args));
            props.push(held);
            props.push(fallback);
            props.extend(may_be_nan);
        }
        Ok(())
    }

    /// Makes text `e` of template `t`, planned to read what it copies, hold
    /// what that reads as when the copy is made: a seed of its value, the
    /// text made from it where one is (a number's, a label's, its math
    /// written as text, #5790).
    fn hold_text(&mut self, t: TemplateId, e: ElemId, value: usize) {
        let props = &mut self.tables[t.index()].plans[e.index()].props;
        let read = match &props[value] {
            Source::Flow(Flow::Alias(read @ Arg::Ref(_, Sel::Whole))) => *read,
            made => {
                let made = made.clone();
                props.push(made);
                Arg::Own(Port::table(props.len() - 1))
            }
        };
        props[value] = Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(read)));
    }

    /// Whether a text's copy of `p`, no text itself, reads it still: `p` is
    /// a component whose DoenetML holds a reference, which stays live in
    /// the copy (COPIES-1.6). One of a property, an entry (COPIES-1.5), an
    /// input or a component of literal content (COPIES-1.1) holds the value
    /// it has when the copy is made.
    fn stays_live_in_a_copy(&self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        plan.entries.is_empty()
            && !plan.steps.iter().any(|s| matches!(s, Step::Item(..)))
            && self.names_a_component(p)
            && self.reads_a_reference(t, p).unwrap_or(true)
    }

    /// Which coordinates of `e`, a copy of `p`, a component of another type,
    /// are written with a reference, both for a value that is one: they read
    /// what the reference names, as the source does. None where none is, or
    /// the copy writes its value itself, or holds what the source was made
    /// from (COPIES-1.5), or the reader's state (COPIES-1.2).
    pub(super) fn live_in_a_copy(&self, t: TemplateId, e: ElemId, p: RefId) -> Option<[bool; 2]> {
        let d = self.rd.dast;
        let row = self.rd.own_row(t, e);
        if row.copy != crate::dast::CopyKind::Copy
            || row.node == NodeId::NONE
            || !matches!(
                row.component_type.def().extend_value,
                Some(
                    ExtendValue::Scalar(_)
                        | ExtendValue::Point(_)
                        | ExtendValue::Expr(_)
                        | ExtendValue::Attr("displacement")
                )
            )
            || !self.ar.refs[p.index()].entries.is_empty()
            || self.ar.refs[p.index()].names_nothing()
            || self.reads_a_reference(t, p) != Some(true)
            || !(d.children(row.node).iter()).all(|&n| self.rd.is_not_content(n))
            || ([
                "coords",
                "xs",
                "x",
                "y",
                "z",
                "head",
                "tail",
                "displacement",
            ]
            .iter())
            .any(|name| d.attr_peek(row.node, name).is_some())
        {
            return None;
        }
        let (rt, x) = self.rd.static_target(&self.ar, t, p)?;
        let of = self.rd.own_row(rt, x);
        if of.node == NodeId::NONE
            || of.extend.is_some()
            || !matches!(
                d.str(of.node),
                "math" | "number" | "integer" | "text" | "boolean" | "point" | "vector"
            )
        {
            return None;
        }
        let refers = |n: &NodeId| match d.kind(*n) {
            NodeKind::Macro => true,
            NodeKind::Element => NodeId::below(d.len()).any(|m| d.is_macro(m) && d.holds(*n, m)),
            _ => false,
        };
        let written = |name| d.attr_peek(of.node, name).map(|a| d.attr_children(a));
        let live = match [written("x"), written("y")] {
            [None, None] => {
                let whole = (["coords", "displacement"].into_iter()).find_map(written);
                let held = whole.unwrap_or_else(|| d.children(of.node));
                // `(a, b)`: each side of its comma.
                let (mut depth, mut commas) = (0, 0);
                let mut live = [false; 2];
                for k in held {
                    if refers(k) {
                        live[commas.min(1)] = true;
                    } else if d.kind(*k) == NodeKind::Text {
                        for c in d.str(*k).chars() {
                            match c {
                                '(' | '[' | '{' => depth += 1,
                                ')' | ']' | '}' => depth -= 1,
                                ',' if depth == 1 => commas += 1,
                                _ => {}
                            }
                        }
                    }
                }
                match commas {
                    1 => live,
                    _ => [live[0] || live[1]; 2],
                }
            }
            xy => xy.map(|kids| kids.is_some_and(|kids| kids.iter().any(refers))),
        };
        (live != [false; 2]).then_some(live)
    }

    /// Whether the DoenetML of the component `p` names holds a reference, in
    /// its content or an attribute, and it is no input, which holds what a
    /// reader enters. None where the names alone don't say which it is.
    fn reads_a_reference(&self, t: TemplateId, p: RefId) -> Option<bool> {
        let (rt, x) = self.rd.static_target(&self.ar, t, p)?;
        let row = self.rd.own_row(rt, x);
        if row.node == NodeId::NONE {
            return None;
        }
        if row.component_type.is_input() {
            return Some(false);
        }
        let d = self.rd.dast;
        // A label read as what it labels has it (`$ti.label`) is a property.
        let written = self.ar.refs[p.index()].node;
        if written != NodeId::NONE && d.is_macro(written) {
            let name = d.attr_peek(row.node, "name").map(|a| d.attr_children(a));
            let named = matches!((name, d.macro_path(written).last()), (Some(&[n]), Some(&last))
                if d.kind(n) == NodeKind::Text
                    && d.str(n).trim() == d.strings.get(last).trim());
            if !named {
                return Some(false);
            }
        }
        let mut inside = vec![row.node];
        while let Some(n) = inside.pop() {
            match d.kind(n) {
                NodeKind::Macro => return Some(true),
                NodeKind::Element => {
                    inside.extend_from_slice(d.children(n));
                    for a in d.attrs(n) {
                        inside.extend_from_slice(d.attr_children(a));
                    }
                }
                _ => {}
            }
        }
        Some(false)
    }

    /// Whether reference `p`, which reads a prop, is written as the name of
    /// a component, whose value the prop is (`$t`, `$g.t`), not as a prop
    /// or an entry (`$t.value`, `$l[2]`).
    pub(super) fn names_a_component(&self, p: RefId) -> bool {
        let d = self.rd.dast;
        let plan = &self.ar.refs[p.index()];
        let Some(rp) = plan.prop else { return true };
        if !plan.entries.is_empty()
            || rp.of.default_sel() != Some(rp.sel)
            || plan.node == NodeId::NONE
            || !d.is_macro(plan.node)
        {
            return false;
        }
        let (Some(&name), Some(part)) = (
            d.macro_path(plan.node).last(),
            d.macro_parts(plan.node).last(),
        ) else {
            return false;
        };
        d.part_indices(part).next().is_none()
            && rp.of.resolve_prop(d.strings.get(name).trim()).is_none()
    }

    /// Whether `p` names an entry of a collect (`$c[2]`): a copy of it
    /// holds its value, as one of a list's entry does (COPIES-1.5).
    fn names_collected(&self, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        plan.prop.is_none()
            && matches!(
                plan.steps.last(),
                Some(Step::Item(crate::components::Collection::Gathered, _))
            )
    }

    /// Whether `p` names what an iteration holds by an index a value gives
    /// (`$r[$i]`): a copy of it holds the value it has when it is made, and
    /// follows the index no more (COPIES-1.5, #5858).
    fn names_a_live_iteration(&self, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        plan.prop.is_none()
            && matches!(plan.steps.last(), Some(Step::Iter(index)) if index.is_dynamic())
    }

    /// The value reference `p` names, as math `e` holds it.
    fn value_as_math(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
    ) -> crate::compile::ir::expr::ExprId {
        // A text is read as `e` says it reads math, the first to
        // (REFERENCES-1.9, #5970).
        let mut read = TextRead::default();
        if self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Text) {
            if let Some(opts) = self.read_opts_of(t, e) {
                read = self.ar.text_read(self.rd.dast, &opts);
            }
            let (d, node) = (self.rd.dast, self.rd.own_row(t, e).node);
            read.latex = node != NodeId::NONE
                && (d.attr(node, "format").and_then(|a| self.rd.attr_text(a)))
                    .is_some_and(|f| f.trim().eq_ignore_ascii_case("latex"));
        }
        // One read as LaTeX (a `.latex` property, a `<text isLatex>`) is
        // the math its LaTeX writes (VALUES-2.7, #4336), as one in a math
        // is.
        read.latex |= self.rd.reads_latex(&self.ar, t, p, false);
        if read != TextRead::default() {
            self.ar.text_reads.insert(p, read);
        }
        // A prop that is a point, two props of its table (`$m.anchor`): the
        // tuple of the two, a math whatever names it, as the current core's
        // point-valued prop is (row 68 of the viewer's core requests).
        let plan = &self.ar.refs[p.index()];
        if let Some(rp) = plan.prop
            && plan.entries.is_empty()
            && plan.then.is_none()
            && let PropSel::Parts { list: false, .. } = rp.sel
            && let &[x, y] = rp.sel.parts()
        {
            let mut names = Vec::with_capacity(2);
            let mut leaves = Vec::with_capacity(2);
            for pi in [x, y] {
                let mut one = self.ar.refs[p.index()].clone();
                one.prop = Some(RefProp::of(
                    rp.of,
                    PropSel::At(PropAt::Position(usize::from(pi))),
                ));
                let q = self.ar.push_ref(one);
                names.push(crate::sym::engine::leaf_name(q.get(), false));
                leaves.push(self.ar.arena.push(Expr::Cell(q)));
            }
            let id = self.ar.arena.push(Expr::Written(leaves));
            self.ar.sym_text.insert(
                id,
                SymText::Spelled(format!("(({}), ({}))", names[0], names[1])),
            );
            return id;
        }
        let id = self.ar.arena.push(Expr::Cell(p));
        self.ar.sym_text.insert(id, SymText::Leaf(p));
        id
    }

    /// The props of an element of a type made from an expression
    /// ([`ExtendValue::Expr`]) that `extend="$x.prop"` makes of the value
    /// `p` names.
    fn extended_expr(&mut self, t: TemplateId, e: ElemId, p: RefId) -> Result<Vec<Source>> {
        let component_type = self.rd.own_row(t, e).component_type;
        let Some(ExtendValue::Expr(wire)) = component_type.def().extend_value else {
            unreachable!("a type made from an expression");
        };
        let id = self.value_as_math(t, e, p);
        // Its own `simplify` and `expand`, as written.
        let node = self.rd.own_row(t, e).node;
        let written = |name: &str| {
            (node != NodeId::NONE)
                .then(|| self.rd.dast.attr_peek(node, name))
                .flatten()
                .map(|a| self.rd.attr_text(a).unwrap_or_default())
        };
        let expand = written("expand").is_some_and(|t| !t.trim().eq_ignore_ascii_case("false"));
        let on =
            |name: &str| written(name).is_some_and(|t| !t.trim().eq_ignore_ascii_case("false"));
        let (vectors, intervals) = (on("createVectors"), on("createIntervals"));
        let post =
            crate::components::values::math::level_post(written("simplify").as_deref(), expand)?
                .with_shapes(vectors, intervals);
        Ok(wire(id, post))
    }

    /// `<vector extend="$s[1]"/>` of a sort or a shuffle of vectors: its
    /// rows are the vectors' displacements alone, so the vector takes the
    /// tail of the operand the entry is, chosen by the list's
    /// `componentOrder`, beside the entry as its displacement (#4917). An
    /// error where it can't tell the operands' tails (an operand written
    /// in place, one of other than two coordinates): refused rather than
    /// shown from the origin. None where `p` is no entry of such a list, or
    /// the element writes where it is.
    fn sorted_vector_ends(&mut self, t: TemplateId, e: ElemId, p: RefId) -> Option<Result<()>> {
        let component_type = self.rd.own_row(t, e).component_type;
        let attrs = component_type.def().attributes;
        if !["tail", "head"]
            .iter()
            .all(|n| attrs.iter().any(|a| a.name == *n))
        {
            return None;
        }
        let node = self.rd.own_row(t, e).node;
        let d = self.rd.dast;
        if node == NodeId::NONE
            || ["tail", "head", "displacement"]
                .iter()
                .any(|a| d.attr_peek(node, a).is_some())
        {
            return None;
        }
        let mut list = self.ar.refs[p.index()].clone();
        if !matches!(&list.entries[..], [entry] if entry.width == 2) || list.then.is_some() {
            return None;
        }
        list.entries.clear();
        list.prop = None;
        let list = self.ar.push_ref(list);
        let (lt, le) = self.rd.static_target(&self.ar, t, list)?;
        (self.rd.own_row(lt, le).component_type)
            .resolve_prop("componentOrder")
            .is_some()
            .then_some(())?;
        let operands = self.rd.operands_type(&mut self.ar, lt, le)?;
        if operands != component_type {
            return None;
        }
        if let Some(tail) = self.sorted_operand_tail(t, (lt, le), list, p) {
            let decls = component_type.def().attributes;
            let at = |n: &str| decls.iter().position(|d| d.name == n);
            let (Some(di), Some(ti)) = (at("displacement"), at("tail")) else {
                return None;
            };
            let point = |g| record::AttrValue::Point(record::PointAttr::Point(g));
            let record = match self.parsed.record(t, e) {
                Ok(r) => r
                    .given_attr(di, point(GivenPoint::Ref(p)))
                    .given_attr(ti, point(tail)),
                Err(err) => return Some(Err(err)),
            };
            return Some(self.plan_record(t, e, component_type, record, None));
        }
        Some(Err(Error::Unsupported(format!(
            "an entry of a list that orders <{}>s as a <{}>: the list keeps their \
             displacements but not their tails and heads",
            operands.tag(),
            component_type.tag(),
        ))))
    }

    /// The tail of the operand entry `p` of ordered list `list`, element
    /// `le` of template `lt`, is: each coordinate chosen among its
    /// operands' by its `componentOrder` at the entry's index (#4917).
    /// None unless each operand is a reference to a vector of two
    /// coordinates, planned, in the copy's own template.
    fn sorted_operand_tail(
        &mut self,
        t: TemplateId,
        (lt, le): (TemplateId, ElemId),
        list: RefId,
        p: RefId,
    ) -> Option<GivenPoint> {
        if lt != t {
            return None;
        }
        let d = self.rd.dast;
        let row = self.rd.outlined_elem(lt, le).ok()?.clone();
        let mut tails = Vec::new();
        for &n in d.children(row.node) {
            match d.kind(n) {
                NodeKind::Text if d.str(n).trim().is_empty() => continue,
                NodeKind::Macro => {}
                _ => return None,
            }
            let q = self
                .rd
                .plan_ref_naming(&mut self.ar, t, row.name_scope, n)
                .ok()?;
            let (vt, ve) = self.rd.static_target(&self.ar, t, q)?;
            let vrow = self.rd.referent_row(vt, ve);
            let k = vrow.component_type.prop_index("numDimensions")?;
            let planned = self.tables[vt.index()]
                .plans
                .get(ve.index())?
                .props
                .get(k)?;
            if !matches!(planned, Source::Leaf(Leaf::Const(v)) if *v == 2.0) {
                return None;
            }
            tails.push(self.rd.plan_with_prop(&mut self.ar, t, q, "tail").ok()?);
        }
        if tails.is_empty() || tails.len() > usize::from(u8::MAX) {
            return None;
        }
        let order = self
            .rd
            .plan_with_prop(&mut self.ar, t, list, "componentOrder")
            .ok()?;
        let index = self.ar.refs[p.index()].entries.first()?.index.clone();
        self.ar.ref_mut(order).entries = vec![EntryIndex { index, width: 1 }];
        let n = crate::limits::byte(tails.len());
        let coord = |j: u8| {
            let mut args = vec![Arg::Ref(order, Sel::Whole)];
            args.extend(tails.iter().map(|&q| Arg::Ref(q, Sel::Coord(j))));
            Source::op(OpSpec::Vec(crate::program::VecOp::Choose { n }), args)
        };
        Some(GivenPoint::Tuple([coord(0), coord(1)]))
    }

    /// `extend="$x.prop"` on a type that reads the value as attribute
    /// `name` (`ExtendValue::Attr`): its record with the reference as that
    /// attribute, where the element wrote none, planned by its planner.
    fn plan_extend_prop_as_attr(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        name: &'static str,
    ) -> Result<()> {
        let component_type = self.rd.own_row(t, e).component_type;
        let decls = component_type.def().attributes;
        let i = decls
            .iter()
            .position(|d| d.name == name)
            .expect("an extend_value attribute the type declares");
        let value = match decls[i].kind {
            AttrKind::Point => {
                record::AttrValue::Point(record::PointAttr::Point(GivenPoint::Ref(p)))
            }
            AttrKind::Scalar | AttrKind::Value => record::AttrValue::Scalar(Source::reference(p)),
            _ => return Err(Error::PathTooDeep(self.ar.ref_display(self.rd.dast, p))),
        };
        let record = self.parsed.record(t, e)?.given_attr(i, value);
        self.plan_record(t, e, component_type, record, None)
    }

    /// The first coordinate of the value `p` names, all that the element is
    /// made from (`<point extend="$mi"/>`), as `$mi.x` reads it: a value
    /// that is no tuple has none, and the element is missing until it is
    /// one (REFERENCES-2.2, #4480), where one with that value as its
    /// content has the value as its one coordinate.
    pub(super) fn first_of_tuple(&mut self, t: TemplateId, p: RefId) -> Option<Source> {
        if self.rd.ref_value_kind(&self.ar, t, p) != Some(ValueKind::Math) {
            return None;
        }
        // Inside its expression, where it is a value that has one.
        let plan = &self.ar.refs[p.index()];
        let own = plan.entries.is_empty()
            && (plan.prop).is_none_or(|rp| Some(rp.sel) == rp.of.default_sel());
        let ty = self.rd.ref_target_type(&self.ar, t, p).ok()?;
        let handle = ty.filter(|ty| own && ty.handle_sel().is_some());
        let q = match handle {
            Some(ty) => self.rd.plan_entry_inside(&mut self.ar, (p, ty), &[1])?,
            None => {
                let mut plan = self.ar.refs[p.index()].clone();
                plan.entries.push(EntryIndex {
                    index: IndexPlan::constant(1),
                    width: EntryIndex::INSIDE,
                });
                self.ar.push_ref(plan)
            }
        };
        self.ar.ref_mut(q).entries.last_mut()?.width = EntryIndex::COORDINATE;
        let arg = Arg::Ref(q, Sel::Whole);
        Some(Source::op(OpSpec::Sym(SymKind::Coordinate), vec![arg, arg]))
    }

    /// The path to box `x` of the input `referent`, where that is in another
    /// template.
    fn box_path(&mut self, referent: Referent, x: ElemId) -> Option<RefId> {
        let Referent::Path(p, ..) = referent else {
            return None;
        };
        let mut plan = self.ar.refs[p.index()].clone();
        plan.entries.clear();
        plan.prop = None;
        plan.steps.push(Step::Elem(x));
        Some(self.ar.push_ref(plan))
    }

    /// The first `n` ports of each box of the fraction input that `p`, a
    /// reference in template `t`, names; None where the templates name none.
    pub(super) fn boxes_named(
        &mut self,
        t: TemplateId,
        p: RefId,
        n: usize,
    ) -> Option<Vec<Vec<Source>>> {
        let referent = self.extend_referent(t, p)?;
        let (rt, re) = match referent {
            Referent::Here(r) => (t, r),
            Referent::Path(_, rt, re) => (rt, re),
        };
        let boxes = boxes_of(&self.rd, rt, re);
        Some(
            (boxes.into_iter())
                .map(|x| match self.box_path(referent, x) {
                    None => (0..n)
                        .map(|i| Source::alias(Arg::Elem(x, Port::table(i))))
                        .collect(),
                    Some(q) => (0..n).map(|i| Source::port_of(q, i)).collect(),
                })
                .collect(),
        )
    }

    /// The boxes of `e`, a `copyWithState` of the fraction input `referent`
    /// (what its owner is worked by, `ComponentType::seeded_with_owner`),
    /// each start as its source's box is when the copy is made (COPIES-1.2,
    /// #4905), a box whose prefill the copy writes (`own_attrs`) aside. Each
    /// is an element of its own, planned with `e` as its source's was with
    /// it, so port for port the same.
    fn seed_boxes(&mut self, t: TemplateId, e: ElemId, referent: Referent, own_attrs: &[String]) {
        let (rt, re) = match referent {
            Referent::Here(r) => (t, r),
            Referent::Path(_, rt, re) => (rt, re),
        };
        let of = boxes_of(&self.rd, rt, re);
        let written = ["prefillNumerator", "prefillDenominator"]
            .map(|a| own_attrs.iter().any(|o| o.eq_ignore_ascii_case(a)));
        for (k, (x, rx)) in boxes_of(&self.rd, t, e).into_iter().zip(of).enumerate() {
            if written[k] {
                continue;
            }
            let at = self.box_path(referent, rx);
            // It starts with what is being typed in its source's box
            // entered, and none typed in its own (SAVING-2.4, #5820).
            let ty = self.rd.own_row(t, x).component_type;
            let (expr, immediate) = (ty.prop_index("expr"), ty.prop_index("immediateValue"));
            let props = &mut self.tables[t.index()].plans[x.index()].props;
            for (i, source) in props.iter_mut().enumerate() {
                if ty.prop_defs().get(i).is_some_and(|d| d.written_by_action) {
                    continue;
                }
                if super::attrs::is_seeded_leaf(source) {
                    let i = match immediate {
                        Some(typed) if Some(i) == expr => typed,
                        _ => i,
                    };
                    let arg = match at {
                        None => Arg::Elem(rx, Port::table(i)),
                        Some(q) => Arg::Ref(q, Sel::Port(i as u16)),
                    };
                    *source = Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(arg)));
                }
            }
        }
    }

    /// What the boxes of `e`, a `copyWithState` of the matrix input
    /// `referent`, start as: the matrix its source's boxes make when the
    /// copy is made, what is being typed in one entered (COPIES-1.2,
    /// SAVING-2.4, #5826), saved as state of the copy's. A box added to it
    /// later isn't there, so it starts as the default entry. Its size is
    /// seeded as a given value is. One bound to a value reads that value,
    /// and has no boxes of its own to start.
    pub(super) fn seed_matrix(&mut self, t: TemplateId, e: ElemId, referent: Referent) {
        let (rt, re) = match referent {
            Referent::Here(r) => (t, r),
            Referent::Path(_, rt, re) => (rt, re),
        };
        let ty = self.rd.own_row(t, e).component_type;
        let typed = self
            .rd
            .own_row(rt, re)
            .component_type
            .prop_index("immediateValue");
        let (Some(typed), Some(held)) = (typed, ty.prop_index("copiedEntries")) else {
            return;
        };
        let arg = match referent {
            Referent::Here(r) => Arg::Elem(r, Port::table(typed)),
            Referent::Path(p, ..) => Arg::Ref(p, Sel::Port(typed as u16)),
        };
        self.tables[t.index()].plans[e.index()].props[held] =
            Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(arg)));
        self.planned.given.entry((t, e)).or_default().insert(
            GivenId::Param(crate::components::inputs::matrix_input::param::COPIED_ENTRIES),
            Port::table(held),
        );
    }

    /// Each port of planned element `e` that reads reference `p`, a seed of
    /// what it reads: a copy holds what it is made with (COPIES-1.5). Not
    /// how it is held or shown, which follows as written (LISTS-1.4).
    pub(super) fn seed_what_reads(&mut self, t: TemplateId, e: ElemId, p: RefId) {
        let node = self.ar.refs[p.index()].node;
        self.seed_reads_of(t, e, &|q, n| q == p || n == node);
    }

    /// A value tag planned from its `initialValue` as its content: each
    /// port that reads a reference written there, a seed of what it reads,
    /// so the value is read once, when the tag is made, and then is its
    /// own, never written back (COPIES-1.7, #3244).
    pub(super) fn seed_initial_value(&mut self, t: TemplateId, e: ElemId) {
        let d = self.rd.dast;
        let row = self.rd.own_row(t, e);
        // A clone's, its source's (a copy of a module that holds it).
        let node = match row.node {
            NodeId::NONE => row.source(),
            node => node,
        };
        if node == NodeId::NONE || d.kind(node) != NodeKind::Element {
            return;
        }
        let Some(a) = d.attr(node, "initialValue") else {
            return;
        };
        if !(self.rd.own_row(t, e).component_type.def().attributes.iter())
            .any(|decl| decl.name == "initialValue")
        {
            return;
        }
        let mut macros = Vec::new();
        let mut stack = d.attr_children(a).to_vec();
        while let Some(n) = stack.pop() {
            match d.kind(n) {
                NodeKind::Macro => macros.push(n),
                NodeKind::Element => {
                    stack.extend_from_slice(d.children(n));
                    for at in d.attrs(n) {
                        stack.extend_from_slice(d.attr_children(at));
                    }
                }
                _ => {}
            }
        }
        if macros.is_empty() {
            return;
        }
        let named = |q: RefId| macros.contains(&self.ar.refs[q.index()].node);
        // A math held as a copy of a math's value is: its expression
        // seeded, and its value that expression's, so a change is its own
        // and reaches nothing it was read from.
        let ty = self.rd.own_row(t, e).component_type;
        if let (Some(expr), Some(value)) = (ty.prop_index("expr"), ty.prop_index("value")) {
            let props = &self.tables[t.index()].plans[e.index()].props;
            if let (
                Some(&Source::Flow(Flow::MathHandle(id, post))),
                Some(Source::Flow(Flow::MathValue(_))),
            ) = (props.get(expr), props.get(value))
            {
                let mut cells = Vec::new();
                self.ar.arena.cell_leaves(id, &mut cells);
                if cells.into_iter().any(named) {
                    let props = &mut self.tables[t.index()].plans[e.index()].props;
                    let held = Port::table(props.len());
                    props.push(Source::Flow(Flow::SymExpr(id, post)));
                    props[expr] = Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(Arg::Own(held))));
                    props[value] = Source::computed(
                        OpSpec::Sym(crate::program::SymKind::Evaluate),
                        vec![Port::table(expr)],
                    );
                    for p in props.iter_mut() {
                        if matches!(p, Source::Flow(Flow::MathWritten(..))) {
                            *p = Source::absent();
                        }
                    }
                }
                return;
            }
        }
        self.seed_reads_of(t, e, &|_, n| macros.contains(&n));
    }

    /// The references and elements element `x` of template `t`, a point or
    /// a vector, writes its value with, and those of what it extends: in
    /// its content but its label, and in the attributes that place it.
    fn value_nodes(&mut self, t: TemplateId, x: ElemId) -> Vec<NodeId> {
        let d = self.rd.dast;
        let mut found = Vec::new();
        let (mut t, mut x) = (t, x);
        for _ in 0..16 {
            let row = self.rd.referent_row(t, x);
            let (node, extend) = (row.node, row.extend);
            let decls = row.component_type.def().attributes;
            if node != NodeId::NONE && d.kind(node) == NodeKind::Element {
                let mut stack = d.children(node).to_vec();
                for decl in decls {
                    if matches!(decl.kind, AttrKind::Point) || is_coordinate(decl.name) {
                        let written = d.attr_peek(node, decl.name);
                        stack.extend(written.into_iter().flat_map(|a| d.attr_children(a)));
                    }
                }
                while let Some(n) = stack.pop() {
                    match d.kind(n) {
                        NodeKind::Macro => found.push(n),
                        NodeKind::Element if d.str(n) != "label" => {
                            found.push(n);
                            stack.extend_from_slice(d.children(n));
                        }
                        _ => {}
                    }
                }
            }
            let Some(p) = extend else { break };
            (t, x) = match self.extend_referent(t, p) {
                Some(Referent::Here(r)) => (t, r),
                Some(Referent::Path(_, rt, r)) => (rt, r),
                None => break,
            };
        }
        found
    }

    /// Each port of planned element `e` that reads a reference `names`
    /// picks, a seed of what it reads.
    fn seed_reads_of(&mut self, t: TemplateId, e: ElemId, names: &dyn Fn(RefId, NodeId) -> bool) {
        let refs = &self.ar.refs;
        let arena = &self.ar.arena;
        let named = |q: RefId| names(q, refs[q.index()].node);
        let of = |a: &Arg| matches!(*a, Arg::Ref(q, _) if named(q));
        let in_expr = |id: ExprId| {
            let mut cells = Vec::new();
            arena.cell_leaves(id, &mut cells);
            cells.into_iter().any(named)
        };
        let defs = self.rd.own_row(t, e).component_type.prop_defs();
        let props = &mut self.tables[t.index()].plans[e.index()].props;
        let n = props.len();
        let mut unnamed = Vec::new();
        for k in 0..n {
            if defs.get(k).is_some_and(|def| {
                matches!(
                    def.from,
                    PropFrom::Display | PropFrom::Hold | PropFrom::Style
                )
            }) {
                continue;
            }
            let reads = match &props[k] {
                Source::Flow(Flow::Alias(a)) => of(a),
                Source::Flow(Flow::Op(_, args)) => args.iter().any(of),
                Source::Flow(
                    Flow::MathHandle(id, _)
                    | Flow::SymExpr(id, _)
                    | Flow::MathWritten(id, _)
                    | Flow::Math(id),
                ) => in_expr(*id),
                // A math's value reads its own `expr`, which is seeded.
                _ => false,
            };
            if reads {
                let held = Port::table(props.len());
                let seed = Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(Arg::Own(held))));
                let read = std::mem::replace(&mut props[k], seed);
                props.push(read);
                if k >= defs.len() {
                    unnamed.push(Port::table(k));
                }
            }
        }
        // One held past the type's own properties is saved by a name of its
        // own (`GivenId::key`), where nothing written gives it one.
        if unnamed.is_empty() {
            return;
        }
        let given = self.planned.given.entry((t, e)).or_default();
        for (k, port) in (0..).zip(unnamed) {
            if !given.values().any(|&p| p == port) {
                given.insert(
                    GivenId::ParamAt(crate::compile::api::Param::declared("held"), k),
                    port,
                );
            }
        }
    }

    /// The error of a copy of prop `p` as a `ty` that can't hold it.
    fn copies_no_value(&self, p: RefId, ty: ComponentType) -> Error {
        Error::Unsupported(format!(
            "a copy of '${}', a prop that is not one value, as a <{}>",
            self.ar.ref_display(self.rd.dast, p),
            ty.tag()
        ))
    }

    /// Each entry of planned list `e` that reads a reference one of `nodes`
    /// writes, or an entry of a list among `lists`, a seed of its value: a
    /// copy holds what it is made with (COPIES-1.5).
    fn hold_what_reads(&mut self, t: TemplateId, e: ElemId, nodes: &[NodeId], lists: &[ElemId]) {
        // An entry reads its coordinate as it is (a number's) or
        // as a math of it (a math list's).
        let (arena, refs) = (&self.ar.arena, &self.ar.refs);
        for s in &mut self.tables[t.index()].plans[e.index()].props {
            let (q, sel) = match s {
                Source::Flow(Flow::Alias(Arg::Ref(q, Sel::Whole))) => (Some(*q), Sel::Whole),
                // A coordinate of a point (a list of points' entry).
                Source::Flow(Flow::Alias(Arg::Ref(q, sel @ Sel::Item(..)))) => (Some(*q), *sel),
                Source::Flow(Flow::SymExpr(id, _)) => match arena.get(*id) {
                    Expr::Cell(q) => (Some(*q), Sel::Whole),
                    _ => (None, Sel::Whole),
                },
                // A number as math (a coordinate in a math list).
                Source::Flow(Flow::Op(spec, args))
                    if matches!(
                        **spec,
                        OpSpec::Sym(crate::program::SymKind::NumberAsMath { .. })
                    ) =>
                {
                    match args[..] {
                        [Arg::Ref(q, Sel::Whole)] => (Some(q), Sel::Whole),
                        _ => (None, Sel::Whole),
                    }
                }
                _ => (None, Sel::Whole),
            };
            let held = |q: &RefId| {
                let r = &refs[q.index()];
                nodes.contains(&r.node)
                    || r.hops == 0
                        && matches!(r.steps.first(), Some(Step::Elem(x)) if lists.contains(x))
            };
            if let Some(q) = q.filter(held) {
                *s = Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(Arg::Ref(q, sel))));
            }
        }
    }

    /// `extend="$x.prop"` on a type that reads the value as its children
    /// (`ExtendValue::Children`): its record with the reference as its one
    /// child, where the element wrote none, planned by its planner.
    fn plan_extend_prop_as_children(&mut self, t: TemplateId, e: ElemId, p: RefId) -> Result<()> {
        self.plan_prop_as_children(t, e, p).map(|_| ())
    }

    /// An error where prop `p` of template `t`, which a list of points that
    /// adds entries or cuts them stands on, is points only a value counts.
    fn count_known(&self, t: TemplateId, p: RefId) -> Result<()> {
        match self.rd.array_items_of_plan(&self.ar, t, p) {
            Ok(Some(_)) => Ok(()),
            _ => Err(self.adds_to_live(p)),
        }
    }

    /// The error of [`Self::count_known`].
    pub(super) fn adds_to_live(&self, p: RefId) -> Error {
        Error::Unsupported(format!(
            "entries or a `maxNumber` on a list extending '${}', whose length a value gives",
            self.ar.ref_display(self.rd.dast, p)
        ))
    }

    /// Whether list `e` of template `t` writes entries or a `maxNumber`.
    pub(super) fn adds_or_cuts_entries(&self, t: TemplateId, e: ElemId) -> bool {
        let node = self.rd.own_row(t, e).node;
        node != NodeId::NONE
            && (self.rd.dast.attr_peek(node, "maxNumber").is_some() || self.writes_content(node))
    }

    /// `record`, element `e`'s of template `t`, with what prop `p`, which it
    /// extends, gives as its children, of kind `kind`: before the entries it
    /// writes, where it is a list (REFERENCES-1.6, REFERENCES-1.9), else
    /// where it writes none. With the references to the parts of a combined
    /// prop made its entries (none for one reference child).
    fn with_extended_prop(
        &mut self,
        (t, e): (TemplateId, ElemId),
        p: RefId,
        kind: ChildrenKind,
        record: record::Record,
    ) -> Result<(record::Record, Vec<RefId>)> {
        let adds = self.rd.own_row(t, e).component_type.lists_entries()
            && self.rd.module_attr(&self.ar, t, e).is_none();
        // A combined prop of a list (`$A.matrixSize`, `$v.displacement`)
        // is a fixed sequence of cells: an entry each, each a reference to
        // its part.
        let plan = &self.ar.refs[p.index()];
        let mut parts = match (kind, plan.prop) {
            (ChildrenKind::List, Some(rp)) if plan.entries.is_empty() => rp.sel.parts().to_vec(),
            _ => Vec::new(),
        };
        // A point's `xs`, as many as it has coordinates (#2989).
        if plan.prop.is_some_and(|rp| rp.sel.is_list_parts())
            && let Some(n) = self.static_entries(t, p)
        {
            parts.truncate(n);
        }
        if parts.is_empty() {
            let node = self.ar.refs[p.index()].node;
            let record = match kind {
                ChildrenKind::List if adds => {
                    record.with_entries_first(vec![record::ListPiece::Reference(p)])
                }
                _ => record
                    .given_child_reference(p, node, kind)
                    .ok_or_else(|| Error::PathTooDeep(self.ar.ref_display(self.rd.dast, p)))?,
            };
            return Ok((record, Vec::new()));
        }
        let mut made = Vec::new();
        let pieces = parts
            .into_iter()
            .map(|pi| {
                let mut part = self.ar.refs[p.index()].clone();
                let rp = part.prop.expect("a combined prop");
                part.prop = Some(RefProp::of(rp.of, PropSel::At(PropAt::Position(pi.into()))));
                let q = self.ar.push_ref(part);
                made.push(q);
                record::ListPiece::Reference(q)
            })
            .collect();
        let record = match adds {
            true => record.with_entries_first(pieces),
            false => record.given_children(pieces),
        };
        Ok((record, made))
    }

    /// [`Self::plan_extend_prop_as_children`], giving the references to
    /// the parts of a combined prop it made its entries (none for one
    /// reference child).
    pub(super) fn plan_prop_as_children(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
    ) -> Result<Vec<RefId>> {
        let component_type = self.rd.own_row(t, e).component_type;
        let kind = component_type.def().children.kind;
        let record = self.parsed.record(t, e)?;
        let writes = record.child_math().is_some();
        let (mut record, made) = self.with_extended_prop((t, e), p, kind, record)?;
        // The symbol its source is written in is its own, where it writes
        // none: an extend of an input in `t` is in `t`.
        if let Some(q) = self.symbol_of_extended(p)
            && let Some(i) = (component_type.def().attributes.iter())
                .position(|d| d.name == SYMBOL && matches!(d.kind, AttrKind::Content))
        {
            record = record.given_attr(
                i,
                record::AttrValue::Content(record::ValueChildren {
                    nodes: Box::default(),
                    value: record::ChildValue::Reference(q),
                    element: None,
                    references: 1,
                }),
            );
        }
        // Where the planner reads its math as parsed (a subset of the
        // reals), that math is the reference.
        let math = (kind == ChildrenKind::Math && !writes)
            .then(|| crate::compile::api::ParsedMath::Expr(self.value_as_math(t, e, p)));
        self.plan_record(t, e, component_type, record, math)?;
        Ok(made)
    }

    /// A reference to the symbol the element `p` names whole is written in
    /// (its `variable`), where it holds one: `p` is its value.
    fn symbol_of_extended(&mut self, p: RefId) -> Option<RefId> {
        let mut plan = self.ar.refs[p.index()].clone();
        let rp = plan.prop.filter(|_| plan.entries.is_empty())?;
        let value = rp.of.default_prop()?;
        let path = self.rd.dast.macro_path(plan.node);
        let named = path.last().map(|&s| self.rd.dast.strings.get(s).trim());
        if rp.name() != value || named == Some(value) {
            return None;
        }
        plan.prop = Some(RefProp::named(rp.of, SYMBOL)?);
        Some(self.ar.push_ref(plan))
    }

    /// Plans element `e` from `record` by its type's planner, as an element
    /// that extends nothing, `math` what it reads where it writes none.
    pub(super) fn plan_record(
        &mut self,
        t: TemplateId,
        e: ElemId,
        component_type: ComponentType,
        record: record::Record,
        math: Option<crate::compile::api::ParsedMath>,
    ) -> Result<()> {
        let Planner::Plan(plan) = Self::planner(component_type) else {
            unreachable!("a type that reads an extended value as given plans by a function")
        };
        let mut ctx = PlanCtx::new(self, t, e, record, Vec::new(), math);
        let wiring = plan(&mut ctx)?;
        let wiring = ctx.with_count_read(wiring)?;
        self.store_wiring(t, e, wiring);
        Ok(())
    }

    /// `<graph extend="$g" name="g2"/>`: the copy's props alias the
    /// original's, or, for a type planned by a function (a section), are
    /// planned with the copy rules around it. Its children, clones, it has
    /// from outlining.
    pub(super) fn plan_container_copy(&mut self, t: TemplateId, e: ElemId, p: RefId) -> Result<()> {
        // A label made from a value is an error (REFERENCES-2.2): from a
        // repeat's `$v`, whose type outlining doesn't know.
        let ty = self.rd.own_row(t, e).component_type;
        if ty.container()
            && ty.default_prop() == Some("value")
            && let Some(rt) = self.rd.ref_target_type(&self.ar, t, p)?
            && let referent = self.ar.ref_display(self.rd.dast, p).to_string()
            && let crate::components::types::ExtendAs::NotA(hint) =
                crate::components::types::extend_as(rt, ty, &referent)
        {
            // A value a list or a repeat makes is a math to an author.
            let made = rt.plays(Role::MathValue);
            let tag = if made { "math" } else { rt.tag() };
            return Err(Error::ExtendNotA {
                referent,
                referent_type: tag.into(),
                component_type: ty.tag().into(),
                hint: hint.map(|h| format!(". {h}")).unwrap_or_default(),
            });
        }
        let component_type = self.rd.own_row(t, e).planned_as;
        match Self::planner(component_type) {
            Planner::Plan(plan) => self.plan_with_extend(t, e, Some(p), plan),
            _ => self.plan_attrs(t, e, Some(p)),
        }
    }

    /// The type whose echoes an extend of element `e` aliases (ADR 0124):
    /// its referent's, which may be another's (a choice that stands in for
    /// its cases, ADR 0076), where the referent has an echo of the same
    /// name at the same port; one whose referent has none there is the
    /// copy's own default, planned with the display settings. None in a
    /// chain of extends that comes back to `e`, which holds no value of
    /// the echo to alias: the cycle is reported where the graph is built,
    /// and the echo is its default meanwhile.
    fn echo_referent_type(
        &self,
        t: TemplateId,
        e: ElemId,
        referent: Option<Referent>,
    ) -> Option<ComponentType> {
        if let Some(Referent::Here(mut r)) = referent {
            for _ in 0..self.tables[t.index()].plans.len() {
                let Some(next) = self.tables[t.index()].plans[r.index()]
                    .extend
                    .and_then(|p| self.rd.plan_elem_target(&self.ar, t, p))
                else {
                    break;
                };
                if next == e {
                    return None;
                }
                r = next;
            }
        }
        match referent? {
            Referent::Here(r) => Some(self.rd.referent_row(t, r).component_type),
            Referent::Path(_, rt, re) => Some(self.rd.referent_row(rt, re).component_type),
        }
    }

    /// Whether element `e` of template `t` is a repeat, or a list that
    /// extends one (through lists that extend each other), whose entries
    /// are its iterations'.
    fn of_a_repeat(&mut self, mut t: TemplateId, mut e: ElemId) -> bool {
        for _ in 0..16 {
            let row = self.rd.referent_row(t, e);
            if matches!(
                row.component_type.structure_kind(),
                Some(crate::components::StructureKind::Repeat { .. })
            ) {
                return true;
            }
            if !row.component_type.lists_entries() {
                return false;
            }
            // A list written with no content, made from a repeat, is read
            // as a list holding that reference (`list_of_a_repeat`): its
            // extend is that reference.
            let d = self.rd.dast;
            let (node, scope) = (row.node, row.name_scope);
            let p = match row.extend {
                Some(p) => Some(p),
                None if node != NodeId::NONE => (d.attr_peek(node, "extend"))
                    .or_else(|| d.attr_peek(node, "copy"))
                    .and_then(|a| self.rd.single_macro(a))
                    .and_then(|m| self.rd.plan_ref_naming(&mut self.ar, t, scope, m).ok()),
                None => None,
            };
            let Some((nt, ne)) = p.and_then(|p| self.rd.static_target(&self.ar, t, p)) else {
                return false;
            };
            (t, e) = (nt, ne);
        }
        false
    }

    /// Plan a bare copy (an `extend` with no attribute or child of its own,
    /// or a cloned child of one): every public prop aliases the referent's
    /// port of the same position, its aggregates planned as every
    /// element's are, and a list is as long as the referent's, which only
    /// the build knows.
    pub(super) fn plan_bare_copy(&mut self, t: TemplateId, e: ElemId) {
        let component_type = self.rd.own_row(t, e).component_type;
        let extend = self.tables[t.index()].plans[e.index()]
            .extend
            .expect("a bare copy extends");
        // A copy of a prop (`$p.vertex2`), no element, holds no
        // presentation setting written as a text: its own is its default
        // (ADR 0089).
        let referent = self.extend_referent(t, extend);
        let of_prop = self.ar.refs[extend.index()].prop.is_some()
            || match referent {
                None => true,
                // An extend of itself, which holds nothing either.
                Some(Referent::Here(r)) => r == e,
                Some(_) => false,
            };
        // An extend of an action is a new button: what presses its referent
        // does not press it (ACTIONS-1.1).
        let when = self.own_trigger(t, e);
        let echo_type = self.echo_referent_type(t, e, referent);
        let echoes_referent =
            |i: usize, name: &str| echo_type.is_some_and(|ty| ty.prop_index(name) == Some(i));
        // A referent of another type of its own: no composite or option,
        // which the build reads through to what it holds.
        // Told only along elements and iterations, whose types outlining
        // knows; a pick's are its option's, which the build reads.
        let plain_path = self.ar.refs[extend.index()]
            .steps
            .iter()
            .all(|s| matches!(s, Step::Elem(_) | Step::Iter(_)));
        // A list extending a whole repeat, whose iterations may hold lists,
        // is refused there too: a repeat stands for no one component.
        let list_of_repeat = component_type.entry_row().is_some()
            && self
                .rd
                .static_target(&self.ar, t, extend)
                .is_some_and(|(rt, x)| matches!(self.rd.own_row(rt, x).body, Body::Repeat { .. }));
        let other_type = (list_of_repeat
            || plain_path
                && matches!(self.rd.ref_target_type(&self.ar, t, extend), Ok(Some(ty)) if {
                    ty != component_type
                        && ty.structure_kind().is_none()
                        && ty.type_decl() != crate::components::TypeDecl::ByElement
                }))
            && !of_prop;
        // A referent typed from what is written in it that holds no
        // components (a `<selectFromSequence>`, a `<sort>`): its props are
        // its own table's, read by name; one it lacks is the missing value.
        let by_name = match self.rd.ref_target_type(&self.ar, t, extend) {
            Ok(Some(ty))
                if plain_path
                    && !of_prop
                    && ty != component_type
                    && ty.type_decl() == crate::components::TypeDecl::ByElement
                    && ty.structure_kind().is_none()
                    && !ty.container()
                    && !ty.plays(crate::components::Role::Group)
                    && !ty.prop_defs().is_empty() =>
            {
                Some(ty)
            }
            _ => None,
        };
        // A flag its referent took from where it sits, written on neither
        // it nor a source it extends, is not the copy's, which sits
        // elsewhere: not set (#2995).
        let referent_row = match referent {
            Some(Referent::Here(r)) => Some(self.rd.referent_row(t, r)),
            Some(Referent::Path(_, rt, re)) => Some(self.rd.referent_row(rt, re)),
            None => None,
        };
        // A clone in a copied container sits where its original does, in
        // the copy (an inline answer's choice input).
        let cloned = self.rd.own_row(t, e).cloned;
        // One the copy itself writes is that flag there (`<answer
        // extend="$a" inline/>`).
        let holder = cloned
            .then(|| self.rd.enclosing_row(t, e))
            .flatten()
            .map(|(_, _, row)| row.node)
            .filter(|&n| n != NodeId::NONE);
        let sited_written = |d: &crate::components::PropDef| {
            let n = holder.filter(|&n| d.sited && self.rd.dast.attr_peek(n, d.name).is_some())?;
            let own = referent_row.is_some_and(|row| {
                row.node != NodeId::NONE && self.rd.dast.attr_peek(row.node, d.name).is_some()
            });
            (!own).then(|| f64::from(u8::from(self.rd.attr_flag(n, d.name))))
        };
        let sited_default = |d: &crate::components::PropDef| {
            d.sited
                && !cloned
                && referent_row.is_some_and(|row| {
                    row.extend.is_none()
                        && (row.node == NodeId::NONE
                            || self.rd.dast.attr_peek(row.node, d.name).is_none())
                })
        };
        // Whether it selects several is as its source, which the DoenetML
        // decides: held as its own, by which a bare reference to it is the
        // list of the values chosen (`bare_sequence`, #3691).
        let several = (component_type.prop_index("selectMultiple"))
            .filter(|_| self.rd.chooses_several(&self.ar, t, e));
        // The flags that hold it are planned after, by name (ADR 0087).
        let mut props: Vec<Source> = component_type
            .prop_defs()
            .iter()
            .enumerate()
            .map(|(i, d)| match d.from {
                PropFrom::Hold | PropFrom::Style => Source::absent(),
                PropFrom::Display if (d.choices.is_some() || d.echo.is_some()) && of_prop => {
                    Source::absent()
                }
                PropFrom::Display if d.echo.is_some() && !echoes_referent(i, d.name) => {
                    Source::absent()
                }
                _ if when == Some(i) => Source::constant(0.0),
                _ if several == Some(i) => Source::constant(1.0),
                _ if sited_default(d) => Source::constant(0.0),
                _ if let Some(v) = sited_written(d) => Source::constant(v),
                // An extend of a component of another type is refused
                // (doenet-e0065): its ports are another type's, which no
                // prop aliases by position; each is the missing value
                // (#4579).
                _ if other_type => Source::constant(f64::NAN),
                // Nor is what is picked, perhaps a letter, a boolean: refused
                // there too.
                _ if by_name.is_some()
                    && component_type.prop_type(d.name)
                        == Some(crate::components::PropType::Is(
                            crate::components::Role::BooleanValue.ty(),
                        ))
                    && Some(d.name)
                        == component_type
                            .scalar_prop()
                            .and_then(|v| Some(component_type.prop_defs().get(v)?.name)) =>
                {
                    Source::constant(f64::NAN)
                }
                _ if let Some(ty) = by_name => match ty.prop_index(d.name) {
                    Some(j) => Source::port_of(extend, j),
                    None => Source::constant(f64::NAN),
                },
                _ => Source::port_of(extend, i),
            })
            .collect();
        mark_aggregates(component_type, &mut props);
        let plan = &mut self.tables[t.index()].plans[e.index()];
        plan.props = props;
        if component_type.has_list_ports() {
            plan.list = ListLen::AsReferent;
        }
        if !other_type && by_name.is_none() {
            self.number_where_shown(t, e, extend);
            if !of_prop || self.rd.copied_extend((t, e)).is_some() {
                self.correctness_where_shown(t, e);
            }
        }
    }

    /// The on/off setting `name` of an extend or a copy of an answer, as
    /// written nearest it: on itself, on what it is made from, and so on
    /// (INHERITANCE-1.5, REFERENCES-1.9). None where none writes it.
    pub(super) fn setting_on_copy(
        &mut self,
        t: TemplateId,
        e: ElemId,
        name: &str,
    ) -> Option<Source> {
        let d = self.rd.dast;
        let row = self.rd.own_row(t, e);
        let extend = row.extend?;
        let node = self.setting_node(t, e, name)?;
        let a = d.attr(node, name)?;
        if self.rd.attr_text(a).is_some() {
            return Some(Source::constant(f64::from(u8::from(
                self.rd.attr_flag(node, name),
            ))));
        }
        if self.own_setting_node(t, e, name) != Some(node) {
            let at = row.component_type.prop_index(name)?;
            return Some(Source::port_of(extend, at));
        }
        // One made of several has no port to compute it in.
        let source = match self.rd.single_macro(a) {
            Some(_) => self.echo_reference(t, e, a, name, Some(ValueKind::Boolean)),
            None => Err(Error::AttributeWrittenAsReference { attr: name.into() }),
        };
        source.map_err(|error| self.ar.error_at(node, &error)).ok()
    }

    /// Whether a bare extend of an answer, or of what holds answers, shows
    /// correctness and colors inputs: as its source writes, else as the
    /// container it sits in, not its source's (INHERITANCE-1.5).
    fn correctness_where_shown(&mut self, t: TemplateId, e: ElemId) {
        let ty = self.rd.own_row(t, e).component_type;
        let at = |name: &str| ty.prop_index(name);
        let (Some(show), Some(written), Some(color)) = (
            at("showCorrectness"),
            at("colorCorrectnessWritten"),
            at("colorCorrectness"),
        ) else {
            return;
        };
        // A hand-graded answer shows none wherever it is.
        let wrote = |name: &str| self.setting_node(t, e, name).is_some();
        if wrote("handGraded") {
            return;
        }
        let (wrote_show, wrote_color) = (wrote("showCorrectness"), wrote("colorCorrectness"));
        let answer = ty.def().machinery == Some(Machinery::Answer);
        let mut own = |name: &str| match answer {
            true => self.setting_on_copy(t, e, name),
            false => None,
        };
        let (own_show, own_color) = (own("showCorrectness"), own("colorCorrectness"));
        let own_label = answer
            && ["submitLabel", "submitLabelNoCorrectness"]
                .iter()
                .any(|name| self.own_setting_node(t, e, name).is_some());
        if wrote_show && wrote_color && own_show.is_none() && own_color.is_none() && !own_label {
            return;
        }
        let wrote_label = self.setting_node(t, e, "submitLabel").is_some()
            || self
                .setting_node(t, e, "submitLabelNoCorrectness")
                .is_some();
        let shows = own_show.is_some() || !wrote_show;
        if shows {
            let source = match own_show {
                _ if !self.host.show_correctness => Source::constant(0.0),
                Some(source) => source,
                None => self
                    .check_work_ancestor(t, e, "showCorrectness")
                    .unwrap_or(Source::constant(1.0)),
            };
            self.tables[t.index()].plans[e.index()].props[show] = source;
        }
        if let Some(label) = at("submitLabel").filter(|_| own_label || (shows && !wrote_label)) {
            let source = self.submit_label(t, e, false, None);
            self.tables[t.index()].plans[e.index()].props[label] = source;
        }
        if own_color.is_some() || !wrote_color {
            let source = own_color.unwrap_or_else(|| {
                self.check_work_ancestor(t, e, "colorCorrectnessWritten")
                    .unwrap_or(Source::constant(1.0))
            });
            self.tables[t.index()].plans[e.index()].props[written] = source;
        }
        // Read from what gives the two: a copy made whole reads no port of
        // its own (`own_settings`).
        let props = &mut self.tables[t.index()].plans[e.index()].props;
        let given = [show, written].map(|pi| match &props[pi] {
            Source::Flow(Flow::Alias(arg)) => Some(*arg),
            Source::Leaf(Leaf::Const(v)) => Some(Arg::Const(*v)),
            _ => None,
        });
        if let [Some(shown), Some(colored)] = given {
            props[color] = match (shown, colored) {
                (Arg::Const(a), Arg::Const(b)) => Source::constant(a.min(b)),
                (Arg::Const(1.0), other) | (other, Arg::Const(1.0)) => {
                    Source::Flow(Flow::Alias(other))
                }
                _ => Source::op(OpSpec::Min, vec![shown, colored]),
            };
        }
    }

    /// Whether answer `e` stops once a submission is correct: its own
    /// `disableAfterCorrect`, else the nearest container's that writes one
    /// (ANSWERS-1.4). One written with a reference is as not written.
    pub(super) fn stops_when_correct(&self, t: TemplateId, e: ElemId) -> bool {
        const AFTER_CORRECT: &str = "disableAfterCorrect";
        self.nearest_setting(t, e, AFTER_CORRECT).is_some_and(|n| {
            (self.rd.dast.attr_peek(n, AFTER_CORRECT))
                .is_some_and(|a| self.rd.attr_text(a).is_some())
                && self.rd.attr_flag(n, AFTER_CORRECT)
        })
    }

    /// The source of `e`, an answer made from a reference, where another
    /// `maxNumAttempts` or `disableAfterCorrect` applies than at that source
    /// (INHERITANCE-1.5, #3221).
    pub(super) fn attempts_elsewhere(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<(TemplateId, ElemId)> {
        const MAX: &str = "maxNumAttempts";
        let d = self.rd.dast;
        let row = self.rd.own_row(t, e);
        let (p, node) = (row.extend?, row.node);
        if self.ar.refs[p.index()].prop.is_some()
            || node == NodeId::NONE
            || d.str(node) != "answer"
            || d.copy_kind(node).is_none()
            // One planned on its own counts its own.
            || d.is_answer_copied_apart(node)
        {
            return None;
        }
        let (rt, re) = self.rd.static_target(&self.ar, t, p)?;
        ((rt, re) != (t, e)
            && (self.nearest_setting(t, e, MAX) != self.nearest_setting(rt, re, MAX)
                || self.stops_when_correct(t, e) != self.stops_when_correct(rt, re)))
        .then_some((rt, re))
    }

    /// An answer made from a reference, where another `maxNumAttempts` or
    /// `disableAfterCorrect` applies than at its source, stops at that one, and the two share
    /// one count ([`Self::attempts_elsewhere`]). Refused where more than
    /// the limit decides when it stops, or an action may write it: not a
    /// count that silently isn't its own.
    pub(super) fn attempts_where_shown(
        &mut self,
        t: TemplateId,
        e: ElemId,
        ty: ComponentType,
    ) -> Result<()> {
        let (Some(after), Some(factor), Some(credit)) = (
            ty.prop_index("disableAfterCorrect"),
            ty.prop_index("creditFactorUsed"),
            ty.prop_index("credit"),
        ) else {
            return Ok(());
        };
        let (Some(left), Some(max), Some(count), Some(closed), Some(disabled)) = (
            ty.prop_index("numAttemptsLeft"),
            ty.prop_index("maxNumAttempts"),
            ty.prop_index("numSubmissions"),
            ty.prop_index("closed"),
            ty.hold_prop(crate::components::DISABLED),
        ) else {
            return Ok(());
        };
        let Some((rt, re)) = self.attempts_elsewhere(t, e) else {
            return Ok(());
        };
        let d = self.rd.dast;
        let bare = self.tables[t.index()].plans[e.index()].list == ListLen::AsReferent;
        let written = NodeId::below(d.len()).any(|n| {
            d.kind(n) == NodeKind::Element
                && (d.attr_peek(n, "target").into_iter())
                    .flat_map(|a| d.attr_children(a))
                    .any(|&m| {
                        d.kind(m) == NodeKind::Macro
                            && (d.macro_path(m).last())
                                .is_some_and(|&l| d.is_named(l, "maxNumAttempts"))
                    })
        });
        let when_correct = self.stops_when_correct(t, e);
        let limited = when_correct
            && (self.nearest_setting(t, e, "maxNumAttempts").is_some()
                || self.host.max_num_attempts.is_some());
        let other = ["sectionWideCheckWork", "disabled"].iter().any(|a| {
            self.nearest_setting(t, e, a).is_some() || self.nearest_setting(rt, re, a).is_some()
        });
        if !bare || written || other || limited {
            return Err(Error::Unsupported(
                "an extend of an answer where another maxNumAttempts or disableAfterCorrect applies than at its source: \
                 its attempts would stop at its source's"
                    .into(),
            ));
        }
        let limit = match (self.passed_max_attempts(t, e), self.host.max_num_attempts) {
            (None, cap) => Source::constant(cap.unwrap_or(f64::INFINITY)),
            (Some(Source::Flow(Flow::Alias(passed))), Some(cap)) => {
                Source::op(OpSpec::Min, vec![passed, Arg::Const(cap)])
            }
            (Some(passed), _) => passed,
        };
        let own = |pi: usize| Arg::Elem(e, Port::table(pi));
        let props = &mut self.tables[t.index()].plans[e.index()].props;
        props[max] = limit;
        props[left] = Source::op(OpSpec::Left, vec![own(max), own(count)]);
        props[closed] = match when_correct {
            true => Source::op(OpSpec::Correct, vec![own(factor), own(credit)]),
            false => Source::op(OpSpec::Lt, vec![own(left), Arg::Const(1.0)]),
        };
        props[after] = match when_correct {
            true => Source::constant(1.0),
            false => Source::absent(),
        };
        props[disabled] = Source::alias(own(closed));
        let hold = self.plan_holds(t, e, true)?;
        self.tables[t.index()].plans[e.index()].hold = hold;
        Ok(())
    }

    /// A bare copy of an equation is numbered where it is shown, as a
    /// section is (PROPERTIES-2.2, #4811): it has its own place among the
    /// document's equations, so its `equationTag` says that number, not its
    /// source's. A copy of an `<mrow>` is numbered by the `number` its
    /// source writes, else by the display it sits in.
    fn number_where_shown(&mut self, t: TemplateId, e: ElemId, extend: RefId) {
        let ty = self.rd.own_row(t, e).component_type;
        if ty
            .aggregate_prop(AggOp::Count, Collection::Equations)
            .is_none()
        {
            return;
        }
        let (Some(tag), Some(number)) = (
            ty.prop_index("equationTag"),
            ty.prop_index("equationNumber"),
        ) else {
            return;
        };
        let mut on = true;
        if let Some(flag) = ty.prop_index("numbered") {
            on = match self.number_written(t, extend) {
                Some(Some(on)) => on,
                // A value decides it as the document runs: the copy's flag
                // is its source's, and its tag its own count's while on.
                Some(None) => {
                    let Some(counted) = ty.prop_index("countedTag") else {
                        return;
                    };
                    let (flag, counted_at) = (Port::table(flag), Port::table(counted));
                    let props = &mut self.tables[t.index()].plans[e.index()].props;
                    props[counted] = Source::computed(
                        crate::components::containers::equation::TAG,
                        vec![Port::table(number)],
                    );
                    props[tag] =
                        crate::components::containers::equation::tag_while(flag, counted_at);
                    return;
                }
                None => (self.enclosing_type(t, e)).is_some_and(|ty| ty.def().flags.numbers_rows),
            };
            self.tables[t.index()].plans[e.index()].props[flag] =
                Source::constant(f64::from(u8::from(on)));
        }
        let text = if on {
            Source::computed(
                crate::components::containers::equation::TAG,
                vec![Port::table(number)],
            )
        } else {
            // A row's is missing, as its own is; an `<odeSystem>`'s empty.
            match ty.prop_index("countedTag") {
                Some(_) => Source::constant(crate::program::MISSING),
                None => {
                    let empty = self.ar.intern_literal(self.rd.dast, "");
                    Source::Leaf(Leaf::GivenText(Some(empty)))
                }
            }
        };
        self.tables[t.index()].plans[e.index()].props[tag] = text;
    }

    /// The `number` written on the `<mrow>` reference `p` names, or on the
    /// nearest it extends that writes one: a literal's, or none within
    /// where a value gives it.
    pub(super) fn number_written(&mut self, t: TemplateId, p: RefId) -> Option<Option<bool>> {
        let mut p = p;
        // No more than a chain of references a cycle would not end.
        for _ in 0..16 {
            let (rt, x) = self.rd.static_target(&self.ar, t, p)?;
            let row = self.rd.own_row(rt, x);
            if row.node != NodeId::NONE
                && let Some(a) = self.rd.dast.attr_peek(row.node, "number")
            {
                let literal = self.rd.attr_text(a).is_some();
                return Some(literal.then(|| self.rd.attr_flag(row.node, "number")));
            }
            let mut plan = self.ar.refs[row.extend?.index()].clone();
            plan.hops += self.ar.refs[p.index()].hops;
            p = self.ar.push_ref(plan);
        }
        None
    }

    /// The type of the nearest element around element `e` of template `t`
    /// that is no structure.
    pub(super) fn enclosing_type(&self, t: TemplateId, e: ElemId) -> Option<ComponentType> {
        let (mut t, mut e) = (t, e);
        while let Some((at, ae, row)) = self.rd.enclosing_row(t, e) {
            let ty = row.component_type;
            if ty.structure_kind().is_none() {
                return Some(ty);
            }
            (t, e) = (at, ae);
        }
        None
    }

    /// What stands for a whole select's pick, or for the component of the
    /// case a conditional shows (`<text extend="$s"/>`, `<p extend="$s"/>`),
    /// and writes no `hide`, is hidden with the choice, else as what it is
    /// a copy of is (INHERITANCE-2.4, #3897).
    pub(super) fn hide_with_choice(&mut self, t: TemplateId, e: ElemId) {
        let row = self.rd.own_row(t, e);
        let (node, component_type) = (row.node, row.component_type);
        if node != NodeId::NONE && self.rd.dast.attr_peek(node, "hide").is_some() {
            return;
        }
        let plan = &self.tables[t.index()].plans[e.index()];
        let extend = plan.extend;
        let Some(p) = extend.or_else(|| self.rd.pick_copied(t, e)) else {
            return;
        };
        let Some(pi) = component_type
            .prop_index("hide")
            .filter(|&pi| pi < plan.props.len())
        else {
            return;
        };
        let Some(hide) = self.choice_hide(t, p) else {
            return;
        };
        let source = match extend {
            Some(q) => Source::op(
                OpSpec::ZeroTo,
                vec![
                    Arg::Ref(hide, Sel::Whole),
                    Arg::Ref(q, Sel::Port(u16::try_from(pi).unwrap_or(u16::MAX))),
                ],
            ),
            None => Source::reference(hide),
        };
        self.tables[t.index()].plans[e.index()].props[pi] = source;
    }

    /// The `hide` of the choice reference `p`, planned from template `t`,
    /// names whole: a select read as its one pick, or a conditional as the
    /// component of its case shown. What hides the choice hides what stands
    /// for it. An entry of it (`$s[1]`), a name in it (`$s.x`) and a
    /// property are parts, shown (INHERITANCE-2.4).
    fn choice_hide(&mut self, t: TemplateId, p: RefId) -> Option<RefId> {
        let plan = &self.ar.refs[p.index()];
        let (last, path) = plan.steps.split_last()?;
        let whole = match last {
            Step::Item(crate::components::Collection::Picks, _) => {
                plan.node == NodeId::NONE || !self.rd.dast.macro_ends_in_index(plan.node)
            }
            Step::Iface(_, names) => names.is_empty(),
            _ => false,
        };
        if !whole || plan.prop.is_some() {
            return None;
        }
        let steps = path.to_vec();
        let hops = plan.hops;
        let choice = self.ar.push_ref(RefPlan::made(
            hops,
            steps,
            None,
            RefDisplay::Spelled("(the choice's hide)".into()),
        ));
        let (rt, x) = self.rd.ref_target(&self.ar, t, choice).ok()?.1?;
        let row = self.rd.referent_row(rt, x);
        if !matches!(row.body, Body::Choice(_)) {
            return None;
        }
        // One that writes no `hide`, made from none, is never hidden by
        // its own.
        let d = self.rd.dast;
        let written = |n: NodeId| n != NodeId::NONE && d.attr_peek(n, "hide").is_some();
        if !written(row.node) && !written(row.source()) && row.extend.is_none() {
            return None;
        }
        let ty = row.component_type;
        let sel = ty.resolve_prop("hide")?;
        self.ar.ref_mut(choice).prop = Some(RefProp::of(ty, sel));
        Some(choice)
    }

    /// The prop whose rise presses element `e` of template `t`, an extend
    /// written in the source (not a clone in a copied container), when its
    /// type is pressed by one (`triggerWhen`, ADR 0042).
    fn own_trigger(&self, t: TemplateId, e: ElemId) -> Option<usize> {
        let row = self.rd.own_row(t, e);
        if row.cloned || row.node == NodeId::NONE {
            return None;
        }
        row.component_type.def().triggers.map(|tr| tr.when)
    }

    /// Whether the polygon that `p`, read from template `t`, names, nor any
    /// it is made from, writes `vertices`.
    fn extends_no_vertices(&self, mut t: TemplateId, mut p: RefId) -> bool {
        let d = self.rd.dast;
        for _ in 0..32 {
            let Some((rt, re)) = self.rd.static_target(&self.ar, t, p) else {
                return false;
            };
            let row = self.rd.referent_row(rt, re);
            if row.node.is_none()
                || (d.attr_peek(row.node, "vertices")).is_some_and(|a| !d.attr_is_blank(a))
            {
                return false;
            }
            let Some(next) = row.extend else { return true };
            (t, p) = (rt, next);
        }
        false
    }

    /// The referent of `extend` `p` of an element of template `t`, when
    /// the templates name one element: in this template, or in another
    /// reached by the path, with the path to rebase its record through.
    pub(super) fn extend_referent(&mut self, t: TemplateId, p: RefId) -> Option<Referent> {
        if let Some(r) = self.rd.plan_elem_target(&self.ar, t, p) {
            return (self.rd.referent_row(t, r).node != NodeId::NONE).then_some(Referent::Here(r));
        }
        let (ty, last) = self.rd.ref_target(&self.ar, t, p).ok()?;
        let (rt, re) = last?;
        // The path ends at the element (not at a collect an index steps
        // into), which is one the author wrote.
        let plan = &self.ar.refs[p.index()];
        let ends_at_elem = matches!(plan.steps.last(), Some(Step::Elem(_))) && plan.prop.is_none();
        (ends_at_elem
            && ty.is_some()
            && self.rd.referent_row(rt, re).node != NodeId::NONE
            && (rt != t || true))
            .then_some(Referent::Path(p, rt, re))
    }

    /// Whether element `e`, an extend of the curve `p` names (a function,
    /// a parabola: what has samples), is sampled over another x-range than
    /// its referent: it sits in another graph, or in one where the
    /// referent sits in none. A bare copy would alias the referent's
    /// samples, over the referent's range; it is planned instead, so its
    /// curve spans the graph it is drawn in.
    pub(super) fn samples_in_another_graph(&mut self, t: TemplateId, e: ElemId, p: RefId) -> bool {
        let ty = self.rd.own_row(t, e).component_type;
        if ty.prop_index("samples").is_none() || self.ar.refs[p.index()].prop.is_some() {
            return false;
        }
        let Some(own) = self.rd.in_graph(t, e) else {
            return false;
        };
        match self.extend_referent(t, p) {
            Some(Referent::Here(r)) => self.rd.in_graph(t, r) != Some(own),
            Some(Referent::Path(_, rt, re)) => rt != t || self.rd.in_graph(rt, re) != Some(own),
            None => false,
        }
    }

    /// [`Self::extend_referent`] of an element made as `copy` says: for an
    /// unlinked copy, a clone in a copied container too (`$h.m`, `h` a
    /// copied paragraph), which is read through to what it was cloned from,
    /// so the copy holds a value of its own (COPIES-1.1, #4438).
    fn copied_referent(&mut self, t: TemplateId, copy: CopyKind, p: RefId) -> Option<Referent> {
        self.extend_referent(t, p)
            .or_else(|| copy.unlinked().then(|| self.clone_referent(t, p)).flatten())
            .or_else(
                || match copy.unlinked().then(|| self.copied_entry(t, p)).flatten() {
                    Some(CopiedEntry::Element(x)) => Some(Referent::Here(x)),
                    _ => None,
                },
            )
            // An entry of a collect the source alone says is a component
            // written here: a copy of it keeps all its source wrote
            // (COPIES-1.9, #5241).
            .or_else(|| {
                copy.unlinked()
                    .then(|| self.collected_written_at(t, p))
                    .flatten()
                    .map(Referent::Here)
            })
    }

    /// The component written in template `t` that reference `p`, an entry
    /// of a collect by a literal index (`$c[1]`), names, where the source
    /// alone says which, no reference itself and holding none: a copy of
    /// the entry is a copy of it, keeping all it writes (COPIES-1.9,
    /// #5241). Any other holds its value as made.
    pub(super) fn collected_written_at(&mut self, t: TemplateId, p: RefId) -> Option<ElemId> {
        if !self.names_collected(p) {
            return None;
        }
        let x = self.entry_written_at(t, p)?;
        let row = self.rd.own_row(t, x);
        // Its content is text alone: one that reads a reference is held
        // as the value it is when the copy is made (COPIES-1.5).
        let d = self.rd.dast;
        let literal = d
            .children(row.node)
            .iter()
            .all(|&n| d.kind(n) == NodeKind::Text);
        (row.extend.is_none() && !row.cloned && literal).then_some(x)
    }

    /// What entry `p` (`$pl[2]`, a literal index) of a list of points or
    /// vectors written in template `t` is: an element, written there or
    /// where a reference written there leads, or a value. A copy of it is a
    /// copy of that element that holds its value, or holds the value as
    /// made, and moves on its own (COPIES-1.5, #5310).
    fn copied_entry(&mut self, t: TemplateId, p: RefId) -> Option<CopiedEntry> {
        let plan = &self.ar.refs[p.index()];
        let (Some(Step::Item(Collection::ListPoints, ix)), None, true) = (
            plan.steps.last(),
            plan.prop.as_ref(),
            plan.entries.is_empty() && plan.then.is_none(),
        ) else {
            return None;
        };
        let k = usize::try_from(ix.constant_value()?).ok()?.checked_sub(1)?;
        let mut list = plan.clone();
        list.steps.pop();
        let list = self.ar.push_ref(list);
        let (lt, le) = self.rd.static_target(&self.ar, t, list)?;
        let ty = self.rd.own_row(lt, le).component_type;
        let two = ty.entry_row().is_some_and(|r| r.entry_ports().len() == 2);
        if lt != t || !two || ty.live_len().is_some() {
            return None;
        }
        let pieces = self.parsed.record_ref(lt, le)?.list_pieces().to_vec();
        let mut at = 0;
        for piece in pieces {
            let here = at == k;
            match piece {
                ListPiece::Text(_) | ListPiece::Math(_) if here => return Some(CopiedEntry::Value),
                ListPiece::Element(q) if here => {
                    let x = self.rd.plan_elem_target(&self.ar, lt, q)?;
                    return Some(CopiedEntry::Element(x));
                }
                ListPiece::Text(_) | ListPiece::Math(_) | ListPiece::Element(_) => at += 1,
                // A reference can be to a list of several.
                ListPiece::Reference(_) => break,
            }
        }
        // One a reference puts there, through any other list: the component
        // written where it leads, else the value it is.
        let written = self
            .entry_by_literal(p)
            .and_then(|(list, k)| self.written_entry_ref(t, list, k, 0))
            .and_then(|q| self.rd.plan_elem_target(&self.ar, t, q));
        Some(written.map_or(CopiedEntry::Value, CopiedEntry::Element))
    }

    /// Plan element `e` of template `t`, an extend of an entry of a list of
    /// points or vectors written as text (`$vl[2]`), that writes only
    /// attributes `own`: the entry again, with what can be dragged, its
    /// hold, its label name and its style its own (REFERENCES-1.5, #5311). False for
    /// any other attribute.
    fn plan_entry_extended(&mut self, t: TemplateId, e: ElemId, own: &[String]) -> bool {
        const DRAGS: [&str; 3] = ["draggable", "headDraggable", "tailDraggable"];
        let row = self.rd.own_row(t, e);
        let (ty, node) = (row.component_type, row.node);
        let d = self.rd.dast;
        let drags: Vec<&str> = (DRAGS.iter().copied())
            .filter(|n| own.iter().any(|o| o.eq_ignore_ascii_case(n)))
            .collect();
        // One written with a reference is read by the type's planner.
        let literal = |n: &&str| {
            d.attr(node, n)
                .is_none_or(|a| self.rd.attr_text(a).is_some())
        };
        if !drags.iter().all(literal)
            || !own.iter().all(|o| {
                DRAGS.iter().any(|n| o.eq_ignore_ascii_case(n))
                    || o.eq_ignore_ascii_case("labelIsName")
                    // Held, as a bare extend of an element is (#4557).
                    || (o.eq_ignore_ascii_case("fixed") || o.eq_ignore_ascii_case("fixLocation"))
                        && self.rd.attr_flag(node, o)
                        && (HOLD_PROPS.iter().position(|h| h.eq_ignore_ascii_case(o)))
                            .is_some_and(|k| !self.flags_named[k])
                    || ty.prop_defs().iter().any(|def| {
                        matches!(def.from, PropFrom::Display | PropFrom::Style)
                            && def.name.eq_ignore_ascii_case(o)
                    })
            })
        {
            return false;
        }
        let set: Vec<(usize, bool)> = DRAGS
            .iter()
            .filter_map(|n| {
                // The head and the tail go as the whole does.
                let by = if drags.contains(n) { n } else { &DRAGS[0] };
                (drags.contains(by))
                    .then(|| Some((ty.prop_index(n)?, self.rd.attr_flag(node, by))))?
            })
            .collect();
        self.plan_bare_copy(t, e);
        let props = &mut self.tables[t.index()].plans[e.index()].props;
        for (pi, on) in set {
            props[pi] = Source::constant(if on { 1.0 } else { 0.0 });
        }
        true
    }

    /// The clone in a copied container that reference `p` of template `t`
    /// names, where it was cloned from an element the author wrote: in `t`,
    /// or along a path to another template (a `<case>` or an iteration in
    /// the copied container, #5033).
    fn clone_referent(&self, t: TemplateId, p: RefId) -> Option<Referent> {
        let written = |rt: TemplateId, r: ElemId| {
            self.clones
                .origin(rt, r)
                .is_some_and(|((wt, w), _)| self.rd.own_row(wt, w).node != NodeId::NONE)
        };
        if let Some(r) = self.rd.plan_elem_target(&self.ar, t, p) {
            return written(t, r).then_some(Referent::Here(r));
        }
        let plan = &self.ar.refs[p.index()];
        if !matches!(plan.steps.last(), Some(Step::Elem(_))) || plan.prop.is_some() {
            return None;
        }
        let (Some(_), Some((rt, re))) = self.rd.ref_target(&self.ar, t, p).ok()? else {
            return None;
        };
        written(rt, re).then_some(Referent::Path(p, rt, re))
    }

    /// Whether `extend` `p` of an element of template `t` leads, through any
    /// number of clones, to one element written in the source, whose tag
    /// says what is numbered: not a name a select's pick or a conditional's
    /// case gives, which only the build knows.
    pub(super) fn extends_a_written_tag(&mut self, t: TemplateId, p: RefId) -> bool {
        let (mut t, mut p) = (t, p);
        for _ in 0..16 {
            let referent = self
                .extend_referent(t, p)
                .or_else(|| self.clone_referent(t, p));
            let (rt, re) = match referent {
                Some(Referent::Here(re)) => (t, re),
                Some(Referent::Path(_, rt, re)) => (rt, re),
                None => return false,
            };
            let row = self.rd.referent_row(rt, re);
            if row.node != NodeId::NONE {
                return true;
            }
            let Some(next) = row.extend else {
                return false;
            };
            (t, p) = (rt, next);
        }
        false
    }

    /// What copy `e` copies, where that is a clone in a copied container
    /// (`<number copy="$h.n"/>`, `h` a copied paragraph), in this template
    /// or along a path in another, and `e` writes nothing of its own: the
    /// clone. None for one a module's attribute
    /// gives content, itself or in what it extends, which its original
    /// doesn't write.
    pub(super) fn copied_clone(&mut self, t: TemplateId, e: ElemId) -> Option<Referent> {
        let own = self.rd.own_row(t, e);
        if !own.copy.unlinked()
            || own.cloned
            || own.component_type.container()
            || own.component_type.def().flags.tags_rows
            || !self.writes_nothing_of_its_own(t, e)
        {
            return None;
        }
        let referent = self.clone_referent(t, own.extend?)?;
        let (rt, r) = match referent {
            Referent::Here(r) => (t, r),
            Referent::Path(_, rt, r) => (rt, r),
        };
        // One of an extend's is a copy of what that extends.
        if self.clone_of_an_extend(rt, r).is_some() {
            return None;
        }
        let row = self.rd.referent_row(rt, r);
        (row.node == NodeId::NONE
            && row.cloned
            && row.planned_as == own.planned_as
            && self.rd.module_attr(&self.ar, rt, r).is_none()
            && self.given_upstream(rt, r).is_none())
        .then_some(referent)
    }

    /// Where clone `r` of template `t` is of an extend (`<number
    /// extend="$m"/>` in a copied section), whose copy is unlinked from what
    /// it extends too (COPIES-1.1): whether that is an element of its type,
    /// and not a value its copy holds as made (COPIES-1.5).
    fn clone_of_an_extend(&mut self, t: TemplateId, r: ElemId) -> Option<bool> {
        let ((wt, w), _) = self.clones.origin(t, r)?;
        let row = self.rd.own_row(wt, w);
        let (ty, copy) = (row.planned_as, row.copy);
        let p = row.extend.filter(|_| copy == CopyKind::Extend)?;
        Some(match self.extend_referent(wt, p) {
            Some(Referent::Here(x)) => self.rd.own_row(wt, x).planned_as == ty,
            Some(Referent::Path(_, xt, x)) => self.rd.own_row(xt, x).planned_as == ty,
            None => false,
        })
    }

    /// Plan copy `e` of clone `referent` ([`Self::copied_clone`]) as what
    /// that was cloned from is, through the copies on the way, so the copy
    /// holds a value of its own (COPIES-1.1, #4438).
    pub(super) fn plan_copy_of_clone(&mut self, t: TemplateId, e: ElemId, referent: Referent) {
        let (path, rt, r) = match referent {
            Referent::Here(r) => (None, t, r),
            Referent::Path(p, rt, r) => (Some(p), rt, r),
        };
        let Some((w, maps)) = self.clones.origin(rt, r) else {
            return;
        };
        let mut maps: Vec<CopyMap> = maps.into_iter().cloned().collect();
        maps.push(match self.clones.maps.get(&(t, e)) {
            Some(own) => own.clone(),
            None => CopyMap {
                from: rt,
                to: t,
                path,
                unlinked: true,
                elems: HashMap::from_iter([(r, e)]),
                around: None,
            },
        });
        self.plan_unlinked_clone(t, e, w, maps);
    }

    /// Whether what `extend` `p` of an element of template `t` names is
    /// itself made, through any number of extends, from a name a
    /// conditional's cases declare (`<number name="b" extend="$a"/>`): its
    /// value is written at no one place.
    fn made_from_a_case(&mut self, t: TemplateId, p: RefId) -> bool {
        let (mut t, mut p) = (t, p);
        for _ in 0..16 {
            let (rt, re) = match self.extend_referent(t, p) {
                Some(Referent::Here(re)) => (t, re),
                Some(Referent::Path(_, rt, re)) => (rt, re),
                None => return false,
            };
            let Some(next) = self.rd.referent_row(rt, re).extend else {
                return false;
            };
            let plan = &self.ar.refs[next.index()];
            if plan.prop.is_some() {
                return false;
            }
            if matches!(plan.steps.last(), Some(Step::Iface(..))) {
                return true;
            }
            (t, p) = (rt, next);
        }
        false
    }

    /// Whether what `extend` `p` of an element of template `t` names is
    /// itself made, through any number of extends, from a value and from
    /// no component of its own type (`<point name="P" extend="$mi"/>`,
    /// `<math extend="$P.x"/>`): a copy of it holds that value, as one of
    /// the value itself does (COPIES-1.5, COPIES-2.1).
    fn made_from_a_value(&mut self, t: TemplateId, p: RefId) -> bool {
        let (mut t, mut p) = (t, p);
        for depth in 0..16 {
            let (rt, re) = match self.extend_referent(t, p) {
                Some(Referent::Here(re)) => (t, re),
                Some(Referent::Path(_, rt, re)) => (rt, re),
                None => return depth > 0 && !self.ar.refs[p.index()].names_nothing(),
            };
            let row = self.rd.referent_row(rt, re);
            let (node, extend) = (row.node, row.extend);
            // Its own content is its value.
            if node != NodeId::NONE && self.writes_content(node) {
                return false;
            }
            let Some(next) = extend else {
                return false;
            };
            (t, p) = (rt, next);
        }
        false
    }

    /// What element `e` copies, when that is one value and no element
    /// written in the source: an iteration's `valueName`, a sequence's
    /// entry. Such a copy holds the value it has when the copy is made, as
    /// a copy of a prop does (COPIES-1.5, #3803). None too for a copy whose
    /// own attributes or children say more than how it is shown or held,
    /// which its planner reads.
    pub(super) fn copied_value(&mut self, t: TemplateId, e: ElemId) -> Option<RefId> {
        let row = self.rd.own_row(t, e);
        if !row.copy.unlinked() || row.cloned || row.node == NodeId::NONE {
            return None;
        }
        let (p, ty) = (row.extend?, row.component_type);
        // An entry of a list of points or vectors written as text: the
        // value as made (#5310).
        if matches!(
            ty.def().extend_value,
            Some(ExtendValue::Point(_) | ExtendValue::Attr("displacement"))
        ) && let Some(CopiedEntry::Value) = self.copied_entry(t, p)
        {
            return Some(p);
        }
        let row = self.rd.own_row(t, e);
        let node = row.node;
        let d = self.rd.dast;
        let shown_or_held = |name: &str| {
            name == "name"
                || crate::dast::is_extend_attr(name)
                || ty.prop_defs().iter().any(|def| {
                    def.name.eq_ignore_ascii_case(name)
                        && matches!(
                            def.from,
                            PropFrom::Display | PropFrom::Hold | PropFrom::Style
                        )
                })
        };
        if self.ar.refs[p.index()].names_nothing()
            || !d.attrs(node).all(|a| shown_or_held(d.attr_name(a)))
            || !d.children(node).iter().all(|&n| self.rd.is_not_content(n))
            || self.extend_referent(t, p).is_some() && !self.made_from_a_value(t, p)
            || self.collected_written_at(t, p).is_some()
            || match self.clone_referent(t, p) {
                Some(Referent::Here(r)) => self.clone_of_an_extend(t, r),
                Some(Referent::Path(_, rt, r)) => self.clone_of_an_extend(rt, r),
                None => None,
            } == Some(true)
        {
            return None;
        }
        let one_value = match ty.def().extend_value {
            Some(ExtendValue::Scalar(_)) => true,
            Some(ExtendValue::Point(_)) => {
                self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Point)
                    && (self.made_from_a_case(t, p) || self.names_a_live_iteration(p))
            }
            Some(ExtendValue::Expr(_)) => {
                let kind = self.rd.ref_value_kind(&self.ar, t, p);
                kind == Some(ValueKind::Number)
                    || (kind == Some(ValueKind::Math)
                        && (self.names_collected(p)
                            || self.names_a_live_iteration(p)
                            || self.made_from_a_value(t, p) && !self.made_from_a_case(t, p)))
            }
            _ => false,
        };
        one_value.then_some(p)
    }

    /// Runs a `Plan` type's planner `plan` with the copy rules around it: a
    /// bare copy aliases every prop; a copy with its own attributes or
    /// children is planned from its record merged over the records of the
    /// chain of referents it stands on ([`Self::inherit`]);
    /// and every given leaf the copy did not give itself is shared with the
    /// referent's port holding it, as is its draw when it gives nothing the
    /// draw depends on (ADR 0059).
    pub(super) fn plan_with_extend(
        &mut self,
        t: TemplateId,
        e: ElemId,
        extend: Option<RefId>,
        plan: super::planner::PlanFn,
    ) -> Result<()> {
        let d = self.rd.dast;
        let el = self.rd.own_row(t, e).node;
        // An order an extend can't write, nor how many it can choose, is an
        // error, whatever it extends: a select's pick, in a case not shown
        // too (REFERENCES-1.9, #5086).
        if el != NodeId::NONE
            && self.rd.own_row(t, e).copy == CopyKind::Extend
            && let Some(p) = extend
            && crate::components::inputs::choice_input::extend_takes_no_order(
                self.rd.own_row(t, e).component_type,
            )
            && let orders = d.attr_peek(el, "shuffleOrder").is_some()
            && (orders || d.attr_peek(el, "selectMultiple").is_some())
        {
            let referent = d
                .attr_peek(el, "extend")
                .map(|a| d.source(d.attr_children(a)).trim().to_string())
                .unwrap_or_else(|| format!("${}", self.ar.ref_display(d, p)));
            return Err(match orders {
                true => Error::ExtendChoiceInputShuffleOrder { referent },
                false => Error::ExtendAttributeChangesContent {
                    attribute: "selectMultiple".into(),
                    referent,
                    tag: "choiceInput".into(),
                    source_is_list: None,
                },
            });
        }
        // Own attributes other than name and extend, or children, override
        // the referent's; with none, the copy aliases every public prop.
        // A clone (one a module's attribute gives content, ADR 0117) writes
        // nothing in the source.
        let written = el != NodeId::NONE;
        // An extend of an input is the input again, and shares what it
        // holds: what would start it from another value does nothing, as
        // in the current core (REFERENCES-1.9).
        let starts = if self.rd.own_row(t, e).copy == CopyKind::Extend
            && (self.rd.own_row(t, e).component_type).reader_works()
            && extend.is_some_and(|p| self.extend_referent(t, p).is_some())
        {
            INPUT_STARTS
        } else {
            &[]
        };
        // Each such one written is ignored, which a warning at it says
        // (DIAGNOSTICS-2.8, #4827).
        if written {
            let tag = self.rd.own_row(t, e).component_type.tag();
            for a in d.attrs(el) {
                let name = d.attr_name(a);
                if let Some(&start) = starts.iter().find(|s| s.eq_ignore_ascii_case(name)) {
                    let message = format!(
                        "The `{start}` attribute is ignored: a `<{tag}>` with `extend` shows the same content as the component it extends."
                    );
                    let args = vec![
                        ("attribute", start.to_string()),
                        ("componentType", tag.to_string()),
                    ];
                    self.ar
                        .warn_at_attr_with(el, start, "doenet-w0168", &message, args);
                }
            }
        }
        let own_attrs: Vec<String> = if written {
            d.attrs(el)
                .map(|a| d.attr_name(a).to_string())
                .filter(|n| n != "name" && !crate::dast::is_extend_attr(n))
                .filter(|n| !starts.iter().any(|s| s.eq_ignore_ascii_case(n)))
                .collect()
        } else {
            Vec::new()
        };
        // A module's attribute naming it is content of its own (ADR 0117).
        // A wrapper the parser writes, holding nothing, is none of its own
        // (`<pretzel copyWithState="$p"/>`'s `_pretzelArranger`, #5035).
        let no_content = |n: NodeId| {
            self.rd.is_not_content(n)
                || d.kind(n) == NodeKind::Element
                    && d.str(n).starts_with('_')
                    && d.children(n).iter().all(|&k| self.rd.is_not_content(k))
        };
        // One that owns inner elements (a spreadsheet's grid) and that an
        // adder targets has a grid of its own for what is added to it
        // (`add_inner_inputs_of`, #5319).
        let added = crate::components::ComponentType::added_children();
        let has_children = (written && !d.children(el).iter().all(|&n| no_content(n)))
            || self.rd.module_attr(&self.ar, t, e).is_some()
            || (!self.rd.own_row(t, e).component_type.inner().is_empty()
                && (self.rd.elem_children(t, e).into_iter())
                    .any(|x| self.rd.own_row(t, x).component_type == added));
        // A copy is planned from its record always, and shares nothing
        // (ADR 0056).
        let copy = self.rd.own_row(t, e).copy;
        // A copy of what is no element written in the source (an
        // iteration's `valueName`) holds no state of its own: it reads it
        // as a bare extend does; so does a copy of a reference that names
        // nothing, whose error is at the reference (DIAGNOSTICS-2.7).
        let bare =
            !copy.unlinked() || extend.is_some_and(|p| self.copied_referent(t, copy, p).is_none());
        // Its value is written at no one place, and it is not one that
        // `copied_value` seeds: a record of it would hold the defaults. A
        // math's is read from its expression.
        if copy.unlinked()
            && let Some(p) = extend
            && let def = self.rd.own_row(t, e).component_type.def()
            && (def.flags.matrix || !matches!(def.extend_value, Some(ExtendValue::Expr(_))))
            && self.made_from_a_case(t, p)
        {
            return Err(Error::Unsupported(format!(
                "a copy of '${}', which is itself made from what a case of a conditional holds: copy that by its name in the case",
                self.ar.ref_display(d, p)
            )));
        }
        // A figure or a table takes a number of its own where it is
        // drawn, and its name and enumeration say that number, so even a
        // bare extend of one is planned (#3001). So does a section, where
        // what it extends tells its tag (PROPERTIES-2.2, #4377).
        let own_type = self.rd.own_row(t, e).component_type;
        let plans_its_own = own_type.says_a_figure_number()
            || own_type.says_a_section_number()
                && extend.is_some_and(|p| self.extends_a_written_tag(t, p))
            // So is a side by side in another `<sbsGroup>` than its source's,
            // whose layout it has (#5752).
            || extend.is_some_and(|p| self.laid_out_where_it_stands(t, e, p))
            // So is a polygon that extends one with no vertices.
            || own_type.def().flags.drawn_through_vertices
                && extend.is_some_and(|p| self.extends_no_vertices(t, p))
            // So are the rows of a copied display, which its LaTeX tags with
            // their numbers.
            || self.rd.own_row(t, e).component_type.def().flags.tags_rows && extend.is_some_and(|p| self.extend_referent(t, p).is_some());
        // A list made from a reference that names nothing holds nothing, so
        // it is a list of no entries, with a count of 0 (DIAGNOSTICS-2.7).
        // A copyWithState of a list whose entries a repeat makes (`$e`,
        // `<list name="e" extend="$r"/>`, or `$r` itself) would alias
        // them, linked to the repeat: refused, never a copy that writes
        // through to its source (COPIES-1.9, #3015).
        if copy == CopyKind::CopyWithState
            && self.rd.own_row(t, e).component_type.lists_entries()
            && let Some(p) = extend
            && let Some((rt, re)) = self.rd.static_target(&self.ar, t, p)
            && self.of_a_repeat(rt, re)
        {
            return Err(Error::Unsupported(
                "a copyWithState of a list whose entries a <repeat> makes: it would be linked to the repeat; use copy, or a list written with the values"
                    .into(),
            ));
        }
        let empty_list = extend.is_some_and(|p| self.ar.refs[p.index()].names_nothing())
            && self.rd.own_row(t, e).component_type.lists_entries();
        let extend = extend.filter(|_| !empty_list);
        if extend.is_some()
            && own_attrs.is_empty()
            && !has_children
            && bare
            && !plans_its_own
            && !extend.is_some_and(|p| self.samples_in_another_graph(t, e, p))
        {
            self.plan_bare_copy(t, e);
            return Ok(());
        }
        // An extend that writes only `fixed` or `fixLocation`, as true,
        // and no children: a bare copy, held (#4557). It is its referent
        // again, so it follows it; its hold copies what it aliases
        // (`holds`), so a change through it is refused, and one to its
        // referent is not. Its flags are constants, which a copy built
        // whole from its referent keeps: so only where no reference names
        // the flag, which none could then set (ATTRIBUTES-2.4).
        if extend.is_some_and(|p| self.extend_referent(t, p).is_some())
            && !has_children
            && bare
            && !plans_its_own
            && !own_attrs.is_empty()
            && own_attrs.iter().all(|o| {
                (o.eq_ignore_ascii_case("fixed") || o.eq_ignore_ascii_case("fixLocation"))
                    && self.rd.attr_flag(el, o)
                    && HOLD_PROPS
                        .iter()
                        .position(|h| h.eq_ignore_ascii_case(o))
                        .is_some_and(|k| !self.flags_named[k])
            })
        {
            self.plan_bare_copy(t, e);
            return Ok(());
        }
        // An extend of a type whose drawn extend is bare (a choice input)
        // that writes only settings of how it is drawn, whether it shows and
        // what holds it (`styleNumber`, `hide`, `disabled`, `inline`), and no
        // choices: a bare copy, those settings its own, so it shares its
        // source's choice and choices (REFERENCES-1.9, #3692, #4989).
        let ty = self.rd.own_row(t, e).component_type;
        let dast = self.rd.dast;
        let own_setting = |o: &String| {
            o.eq_ignore_ascii_case("placeHolder")
                || o.eq_ignore_ascii_case("inline")
                    && dast
                        .attr_peek(el, o)
                        .is_some_and(|a| self.rd.attr_text(a).is_some())
                || ty.prop_defs().iter().any(|d| {
                    matches!(d.from, PropFrom::Display | PropFrom::Style | PropFrom::Hold)
                        && d.name.eq_ignore_ascii_case(o)
                })
        };
        let own_settings = own_attrs.iter().all(own_setting);
        if ty.def().flags.drawn_extend_is_bare
            && extend.is_some_and(|p| self.extend_referent(t, p).is_some())
            && !has_children
            && bare
            && !plans_its_own
            && !own_attrs.is_empty()
            && own_settings
        {
            // Such a copy has no port of its own to compute one in: one
            // that is true or false is computed in another element
            // (`settings_held_around`).
            let computed: Vec<String> = own_attrs
                .iter()
                .filter(|o| {
                    !["hide", "disabled", "fixed"]
                        .iter()
                        .any(|n| o.eq_ignore_ascii_case(n))
                })
                .cloned()
                .collect();
            if self.computes_a_setting(el, &computed) {
                return Err(Error::Unsupported(format!(
                    "an extend of a <{}> with an attribute that is computed: give the attribute a value, or a reference to a boolean that computes it",
                    ty.tag()
                )));
            }
            let writes = |n: &str| own_attrs.iter().any(|o| o.eq_ignore_ascii_case(n));
            let record = self.parsed.record(t, e)?;
            let mut ctx = PlanCtx::new(self, t, e, record, Vec::new(), None);
            crate::components::inputs::choice_input::check_extend_settings(&mut ctx)?;
            self.plan_bare_copy(t, e);
            let inline =
                writes("inline").then(|| f64::from(u8::from(self.rd.attr_flag(el, "inline"))));
            let props = &mut self.tables[t.index()].plans[e.index()].props;
            for (pi, def) in ty.prop_defs().iter().enumerate() {
                if matches!(def.from, PropFrom::Display) && writes(def.name) {
                    props[pi] = computed_or_absent(ty, pi);
                }
            }
            if let (Some(on), Some(pi)) = (inline, ty.prop_index("inline")) {
                props[pi] = Source::constant(on);
            }
            return Ok(());
        }
        // An extend of what names no one element (a name in a pick, read
        // through the choice's interface), or of a type that shares what a
        // write sets only as a bare one (a `<math>`), that writes display settings
        // and style settings alone (`hide`, `styleNumber`): a bare copy,
        // those settings its own, which display and style planning read
        // from its attributes (INHERITANCE-2.4, #3894, #3163).
        // One that says its own number is planned, as above, of a clone too.
        if let Some(p) = extend
            && !has_children
            && bare
            && !(plans_its_own && own_attrs.is_empty() && self.clone_referent(t, p).is_some())
            && match self.extend_referent(t, p) {
                None => !self.ar.refs[p.index()].names_nothing(),
                Some(r) => {
                    ty.def().flags.shown_extend_is_bare
                        && self.echo_referent_type(t, e, Some(r)) == Some(ty)
                }
            }
        {
            let names_one = self.extend_referent(t, p).is_some();
            let display: Vec<usize> = own_attrs
                .iter()
                .filter_map(|o| {
                    ty.prop_defs().iter().position(|d| {
                        matches!(d.from, PropFrom::Display | PropFrom::Style)
                            && d.name.eq_ignore_ascii_case(o)
                            // An attribute read back (`simplify`) may
                            // change the value.
                            && (d.echo.is_none() || !names_one)
                    })
                })
                .collect();
            // A picked math's extend that writes how the content is read
            // reads the math picked its own way, as a math of it does
            // (`<math simplify>$s.q</math>`), and writes through to it.
            if !names_one
                && display.len() == own_attrs.len()
                && own_attrs.iter().any(|o| rereads_content(o))
                && matches!(ty.def().extend_value, Some(ExtendValue::Expr(_)))
                && self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Math)
            {
                let props = self.extended_expr(t, e, p)?;
                self.tables[t.index()].plans[e.index()].props = props;
                return Ok(());
            }
            // One with a setting that is computed holds it in a port of its
            // own: it is a math of its source, which writes through to it.
            if display.len() == own_attrs.len()
                && self.computes_a_setting(el, &own_attrs)
                && matches!(ty.def().extend_value, Some(ExtendValue::Expr(_)))
            {
                let props = self.extended_expr(t, e, p)?;
                self.tables[t.index()].plans[e.index()].props = props;
                return Ok(());
            }
            if display.len() == own_attrs.len() {
                self.plan_bare_copy(t, e);
                let props = &mut self.tables[t.index()].plans[e.index()].props;
                for (pi, def) in ty.prop_defs().iter().enumerate() {
                    // Its own text and LaTeX, which those settings round.
                    if display.contains(&pi)
                        || (def.computed_from(&display) && !unread_derived(def))
                    {
                        props[pi] = computed_or_absent(ty, pi);
                    }
                }
                // Of digits and decimals, the one it does not write is not
                // given, whatever its source says (`own_settings`).
                let writes = |n: &str| own_attrs.iter().any(|o| o.eq_ignore_ascii_case(n));
                for (one, other) in crate::compile::ir::COUPLED_SETTINGS {
                    if writes(other)
                        && !writes(one)
                        && let Some(pi) = ty.prop_index(one)
                    {
                        props[pi] = Source::absent();
                    }
                }
                return Ok(());
            }
        }
        if let Some(p) = extend
            && copy == CopyKind::Extend
            && !has_children
            && let Some(CopiedEntry::Value) = self.copied_entry(t, p)
            && self.plan_entry_extended(t, e, &own_attrs)
        {
            return Ok(());
        }
        // One that cuts a list named in a choice's cases or options: the
        // entries of the one shown are its items.
        if let Some(p) = extend
            && copy == CopyKind::Extend
            && crate::components::values::list::holds_sources(ty)
            && self.copied_referent(t, copy, p).is_none()
            && self.clone_referent(t, p).is_none()
        {
            return self.plan_extend_prop_as_children(t, e, p);
        }
        let mut record = self.parsed.record(t, e)?;
        if !starts.is_empty() {
            record = record.without(ty, starts);
        }
        let mut holds = None;
        let mut entry_reads = Vec::new();
        // A copy with content of its own of a list's entry (`<point
        // copy="$pl[1]">(7,8)</point>`), which is no element: its content
        // is its value, the list's own unchanged (#3844).
        let entry_copy = extend.is_some_and(|p| {
            let plan = &self.ar.refs[p.index()];
            copy.unlinked()
                && has_children
                && plan.prop.is_none()
                && match plan.steps.last() {
                    Some(Step::Elem(_)) => !plan.entries.is_empty(),
                    Some(Step::Item(c, _)) => {
                        plan.entries.is_empty() && matches!(c, Collection::ListPoints)
                    }
                    _ => false,
                }
        });
        let extend = extend.filter(|&p| {
            !entry_copy
                || self.copied_referent(t, copy, p).is_some()
                || self.clone_referent(t, p).is_some()
        });
        let (record, referent, inherited) = match extend {
            Some(p) => {
                // An extend with children or attributes of its own of a
                // clone (`<p extend="$a">B</p>` in an extend of the group
                // holding `a`) takes the clone's, as a copy of it does
                // (#4897).
                // So does one of an entry of a list of points or vectors
                // the element written there (REFERENCES-1.5, #5311).
                let r = (self.copied_referent(t, copy, p))
                    .or_else(|| self.clone_referent(t, p))
                    .or_else(|| match self.copied_entry(t, p) {
                        Some(CopiedEntry::Element(x)) => Some(Referent::Here(x)),
                        _ => None,
                    })
                    // And of an entry of a collect.
                    .or_else(|| {
                        (self.names_collected(p))
                            .then(|| self.entry_written_at(t, p))
                            .flatten()
                            .map(Referent::Here)
                    })
                    .ok_or_else(|| {
                    Error::Unsupported(format!(
                        "attributes or children on an extend of '${}', which names no element; a bare extend of it works",
                        self.ar.ref_display(self.rd.dast, p)
                    ))
                })?;
                if copy.unlinked()
                    && let Some(CopiedEntry::Element(x)) = self.copied_entry(t, p)
                {
                    entry_reads = self.value_nodes(t, x);
                }
                let (mut record, inherited) = self.inherit(t, e, p, r, record)?;
                // An extend of an action is a new button: the referent's
                // `triggerWhen` is not its own (ACTIONS-1.1).
                if let Some(when) = self.own_trigger(t, e) {
                    let ty = self.rd.own_row(t, e).component_type;
                    let name = ty.prop_defs()[when].name;
                    if !own_attrs.iter().any(|o| o.eq_ignore_ascii_case(name)) {
                        record = record.without(ty, &[name]);
                    }
                }
                // One of a point or a vector made from a value has the value
                // as the attribute that says it whole, which a copy holds.
                if self.made_from_a_value(t, p)
                    && let Some((i, value)) = whole_value(ty, &record, p)
                {
                    let live = self.live_in_a_copy(t, e, p);
                    let value = match (live, value) {
                        (
                            Some(live @ ([true, false] | [false, true])),
                            record::AttrValue::Point(_),
                        ) => {
                            let point = GivenPoint::Tuple(live_coords(p, live));
                            record::AttrValue::Point(record::PointAttr::Point(point))
                        }
                        (_, value) => value,
                    };
                    record = record.given_attr(i, value);
                    holds = (copy.unlinked() && live.is_none()).then_some(p);
                }
                (record, Some(r), inherited)
            }
            None => (record, None, Inherited::default()),
        };
        if inherited.lost.members || (inherited.lost.content && !has_children) {
            // A copy of what is in another template, whose elements its
            // record can't hold: with nothing of its own, planned as its
            // referent is, read through the path, as a clone in a copied
            // container is.
            if copy.unlinked()
                && let Some(Referent::Path(path, rt, re)) = referent
                && self.writes_nothing_of_its_own(t, e)
                && self
                    .rd
                    .referent_row(rt, re)
                    .planned_as
                    .same_tag_as(self.rd.own_row(t, e).planned_as)
            {
                let map = CopyMap {
                    from: rt,
                    to: t,
                    path: Some(path),
                    unlinked: true,
                    elems: HashMap::from_iter([(re, e)]),
                    around: None,
                };
                self.plan_unlinked_clone(t, e, (rt, re), vec![map]);
                return Ok(());
            }
            return Err(Error::UnsupportedFor {
                reason: "tagsElsewhere",
                message: format!(
                    "a <{}> with attributes of its own, an extend or a copy of '${}', which holds tags in its content and is outside the repeat, option or case this is in; write the content again",
                    self.rd.own_row(t, e).component_type.tag(),
                    self.ar.ref_display(self.rd.dast, extend.expect("a copy")),
                ),
            });
        }
        let reads_apart = inherited.reads_apart;
        let outer = std::mem::replace(&mut self.ar.written_at, inherited.written);
        let outer_given = self.given_here;
        self.given_here = inherited.given.or(outer_given);
        let mut ctx = PlanCtx::new(self, t, e, record, inherited.bases, inherited.math);
        let wiring = plan(&mut ctx).and_then(|wiring| ctx.with_count_read(wiring));
        self.ar.written_at = outer;
        self.given_here = outer_given;
        let mut wiring = wiring?;
        let node = self.rd.own_row(t, e).node;
        if node != NodeId::NONE && !inherited.maps.is_empty() {
            self.read_in_the_copy(node, inherited.maps, &mut wiring);
        }
        // A given leaf the copy did not give itself is the referent's: the
        // current core's copies share their essential state variables. The
        // copy names what it shares, and linking ties it to the port the
        // referent's planning gives it (`link_given_leaves`, ADR 0029).
        // A copy with state seeds what an extend shares, and shares its
        // draw (ADR 0056).
        let seed = copy == CopyKind::CopyWithState;
        if let Some(r) = referent.filter(|_| copy != CopyKind::Copy) {
            // In port order, not the map's: the shares are planned in the
            // order pushed.
            let mut given: Vec<(GivenId, Port)> = wiring
                .given()
                .iter()
                .map(|(&id, &port)| (id, port))
                .collect();
            given.order_by_key(|&(_, port)| port);
            for (id, port) in given {
                let own = match id {
                    GivenId::Attr(a, _) => {
                        own_attrs.iter().any(|o| o.eq_ignore_ascii_case(a.name()))
                    }
                    GivenId::Children(_) => has_children || reads_apart,
                    GivenId::Param(_) | GivenId::ParamAt(..) => false,
                    // Shared below, by what it depends on.
                    GivenId::Draw => true,
                };
                if own || !wiring.is_given(port, id) {
                    continue;
                }
                self.planned.shares.push(Share {
                    t,
                    e,
                    port,
                    referent: r,
                    id,
                    seed,
                });
            }
            // A load-time draw is shared as a given value is, whatever
            // else the copy gives, unless it gives what the draw depends
            // on (ADR 0059).
            if let Some(on) = wiring.draw_on() {
                let own_attr = on
                    .attrs
                    .iter()
                    .find(|a| own_attrs.iter().any(|o| o.eq_ignore_ascii_case(a.name())));
                let own = (on.children && has_children) || own_attr.is_some();
                // A copy with state keeps the draw: what would draw again
                // is an error (COPIES-1.3).
                if seed && own {
                    let referent = self.ar.ref_display(self.rd.dast, extend.expect("a copy"));
                    return Err(match own_attr {
                        Some(a) => Error::CopyWithStateRedraws {
                            referent,
                            attr: a.name().into(),
                        },
                        None => super::answer::with_choices_by_reference(
                            self.rd.dast,
                            self.rd.own_row(t, e).node,
                            Error::CopyWithStateAddsOptions { referent },
                        ),
                    });
                }
                if !own {
                    self.planned.shares.push(Share {
                        t,
                        e,
                        port: wiring.given()[&GivenId::Draw],
                        referent: r,
                        id: GivenId::Draw,
                        seed: false,
                    });
                }
            }
        }
        // An extend of a math that writes how its content is read: what its
        // source holds, read its own way (REFERENCES-2.3), so a value
        // written to either is both's. Text that names something writes to
        // what it names, which both read already.
        if let Some(r) = referent.filter(|_| {
            copy != CopyKind::Copy
                && copy != CopyKind::CopyWithState
                && !has_children
                && !reads_apart
                && (own_attrs.iter()).any(|o| rereads_content(o) || rereads_text(o))
                && own_attrs.iter().all(|o| {
                    rereads_content(o)
                        || rereads_text(o)
                        || ty.prop_defs().iter().any(|d| {
                            matches!(d.from, PropFrom::Display | PropFrom::Style)
                                && d.name.eq_ignore_ascii_case(o)
                        })
                })
        }) && self.echo_referent_type(t, e, referent) == Some(ty)
        {
            // A tuple's state is its entries', which one with other settings
            // may not hold alike: it is its source read as a math holding it
            // reads it (`<math simplify>$m</math>`), which writes through.
            if let Some(p) = extend
                && matches!(ty.def().extend_value, Some(ExtendValue::Expr(_)))
                && self.holds_a_tuple(ty, &wiring)
                && !self.source_rereads(t, p)
            {
                let props = self.extended_expr(t, e, p)?;
                self.tables[t.index()].plans[e.index()].props = props;
                return Ok(());
            }
            for (id, port) in self.content_held(ty, &wiring) {
                self.planned.shares.push(Share {
                    t,
                    e,
                    port,
                    referent: r,
                    id,
                    seed: false,
                });
            }
        }
        self.store_wiring(t, e, wiring);
        self.hold_what_reads(t, e, &inherited.held, &inherited.pasted);
        if seed && let Some(r) = referent.filter(|_| !has_children) {
            self.seed_boxes(t, e, r, &own_attrs);
            self.seed_matrix(t, e, r);
        }
        // A copy of a list's entry holds the entry's value as made: a change
        // to it reaches nothing the entry was written with (COPIES-1.5).
        if !entry_reads.is_empty() {
            self.seed_reads_of(t, e, &|_, n| entry_reads.contains(&n));
        }
        if let Some(p) = holds {
            self.seed_what_reads(t, e, p);
            self.held_dims.push(((t, e), p));
        }
        // A copy with state of a math in another template, made when it is
        // shown: its text starts as the reader left it there (COPIES-1.2).
        if copy == CopyKind::CopyWithState
            && let (Some(p), Some(Referent::Path(..))) = (extend, referent)
            && !has_children
            && self.echo_referent_type(t, e, referent) == Some(ty)
        {
            for k in self.text_ports(ty, &self.tables[t.index()].plans[e.index()]) {
                // Its settings may be its own, so its ports past the table
                // need not be the source's: the value the source has.
                let k = match ty.prop_index("expr") {
                    Some(expr) if k >= ty.prop_defs().len() => expr,
                    _ => k,
                };
                let from = Arg::Ref(p, Sel::Port(k as u16));
                self.tables[t.index()].plans[e.index()].props[k] =
                    Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(from)));
            }
        }
        // An echo the extend does not write is its referent's (ADR 0124),
        // as the merged record the planner read makes the attribute, so
        // `$f.splitSymbols` says what `f` does.
        if let (Some(p), Some(_)) = (extend, referent)
            && let Some(ty) = self.echo_referent_type(t, e, referent)
        {
            let component_type = self.rd.own_row(t, e).component_type;
            let props = &mut self.tables[t.index()].plans[e.index()].props;
            for (i, def) in component_type.prop_defs().iter().enumerate() {
                let unwritten = !own_attrs.iter().any(|o| o.eq_ignore_ascii_case(def.name));
                if def.echo.is_some()
                    && unwritten
                    && ty.prop_index(def.name) == Some(i)
                    && props
                        .get(i)
                        .is_some_and(|s| matches!(s, Source::Leaf(Leaf::Const(v)) if v.is_nan()))
                {
                    props[i] = Source::port_of(p, i);
                }
            }
        }
        Ok(())
    }

    /// Whether one of `attrs`, settings element `el` writes, is computed
    /// (`hide="$n=4"`, `displayDigits="$n+1"`): made in ports of its own,
    /// which a bare copy, made of its referent's ports, has none of.
    fn computes_a_setting(&self, el: NodeId, attrs: &[String]) -> bool {
        let d = self.rd.dast;
        attrs.iter().any(|name| {
            d.attr_peek(el, name).is_some_and(|a| {
                self.rd.attr_text(a).is_none() && self.rd.single_macro(a).is_none()
            })
        })
    }

    /// Whether `wiring`, a `<math>`'s, is of a tuple: a cell an entry, or
    /// one expression where it makes a vector or an interval of it.
    fn holds_a_tuple(&self, ty: ComponentType, wiring: &ElemWiring) -> bool {
        let tuple =
            |id| matches!(self.ar.arena.get(id), Expr::Shape(entries) if entries.len() >= 2);
        ty.shape().sequence_position("entries").is_some()
            && match ty.prop_index("value").map(Port::table) {
                Some(value) => match wiring.source_of(value) {
                    Some(&Source::Flow(Flow::MathValue(id))) => tuple(id),
                    _ => !wiring.sequence_ports("entries").is_empty(),
                },
                None => false,
            }
    }

    /// Whether what `extend` `p` of an element of template `t` names, or
    /// what that is an extend of, writes how its content is read, or what
    /// it is where blank: its value is then no longer its content.
    fn source_rereads(&mut self, t: TemplateId, p: RefId) -> bool {
        let (mut t, mut p) = (t, p);
        for _ in 0..16 {
            let (rt, re) = match self.extend_referent(t, p) {
                Some(Referent::Here(re)) => (t, re),
                Some(Referent::Path(_, rt, re)) => (rt, re),
                None => return false,
            };
            let row = self.rd.referent_row(rt, re);
            let d = self.rd.dast;
            if row.node != NodeId::NONE
                && d.attrs(row.node).any(|a| {
                    let name = d.attr_name(a);
                    rereads_content(name)
                        || ["assumptions", "valueOnBlank"]
                            .iter()
                            .any(|n| n.eq_ignore_ascii_case(name))
                })
            {
                return true;
            }
            let Some(next) = row.extend else {
                return false;
            };
            (t, p) = (rt, next);
        }
        true
    }

    /// The ports of `wiring`, a `<math>`'s, that hold its text where the
    /// text names nothing, before `simplify` and `expand`: its value for a
    /// number, else its expression, and one an entry for a tuple.
    fn content_held(&self, ty: ComponentType, wiring: &ElemWiring) -> Vec<(GivenId, Port)> {
        let port = |name| ty.prop_index(name).map(Port::table);
        let (Some(value), Some(expr)) = (port("value"), port("expr")) else {
            return Vec::new();
        };
        // A math whose `simplify` is a reference, or which simplifies under
        // its `assumptions`, holds its expression as written under the
        // simplify (`SymKind::NormalizeBy`, `SymKind::SimplifyAssuming`).
        let expr = match wiring.source_of(expr) {
            Some(Source::Flow(Flow::Op(op, args)))
                if matches!(
                    **op,
                    OpSpec::Sym(SymKind::NormalizeBy { .. } | SymKind::SimplifyAssuming { .. })
                ) =>
            {
                match args.first() {
                    Some(&Arg::Own(made)) => made,
                    _ => expr,
                }
            }
            _ => expr,
        };
        let own = |k: usize, or: Port| {
            let id = GivenId::Children(k as u32);
            (id, wiring.given_port(id).unwrap_or(or))
        };
        match wiring.source_of(value) {
            Some(&Source::Flow(Flow::MathValue(id))) if self.ar.arena.no_cells(id) => {
                let math = !self.ar.arena.is_numeric(id)
                    || crate::compile::stages::seal::types::written_math(
                        &self.ar,
                        self.rd.dast,
                        id,
                    );
                vec![own(0, if math { expr } else { value })]
            }
            Some(Source::Flow(Flow::MathValue(_))) | None => Vec::new(),
            Some(_) if ty.shape().sequence_position("entries").is_none() => Vec::new(),
            Some(_) => (wiring.sequence_ports("entries").into_iter().enumerate())
                .map(|(k, port)| own(k, port))
                .filter(|&(_, port)| match wiring.source_of(port) {
                    Some(Source::Leaf(Leaf::Given(..))) => true,
                    Some(&Source::Flow(
                        Flow::MathHandle(id, _) | Flow::MathEntry(id) | Flow::WrittenEntry(id),
                    )) => self.ar.arena.no_cells(id),
                    _ => false,
                })
                .collect(),
        }
    }

    /// Choice input `e` and those it is made from, itself first, while each
    /// is a choice input: where its choices are written and its settings.
    pub(super) fn choice_input_chain(&self, t: TemplateId, e: ElemId) -> Vec<(TemplateId, ElemId)> {
        let mut out = vec![(t, e)];
        while let Some(&(t, e)) = out.last()
            && let Some(p) = self.rd.referent_row(t, e).extend
            && self.ar.refs[p.index()].prop.is_none()
            && let Some((t, e)) = self.rd.made_from(&self.ar, t, p)
            && crate::components::is_choice_input(self.rd.referent_row(t, e).component_type)
            && !out.contains(&(t, e))
        {
            out.push((t, e));
        }
        out
    }

    /// The record of choice input `e` as [`Self::inherit`] makes it, for
    /// what is written literally in it: a copy has its referent's settings
    /// and choices beside its own (#4426).
    pub(super) fn choice_input_record(&self, t: TemplateId, e: ElemId) -> Option<record::Record> {
        let mut out: Option<record::Record> = None;
        let mut unlinked = false;
        for (t, e) in self.choice_input_chain(t, e) {
            let record = self.parsed.record_ref(t, e);
            out = match (out, record) {
                (None, record) => record.cloned(),
                (Some(own), None) => Some(own),
                (Some(own), Some(theirs)) if unlinked => Some(own.adding_to(theirs)),
                (Some(own), Some(theirs)) => Some(own.merged_over(theirs)),
            };
            unlinked = self.rd.referent_row(t, e).copy.unlinked();
        }
        out
    }

    /// The nodes whose children are choice input `e`'s choices, in order:
    /// its own, after those of what it is a copy of (#4426).
    pub(super) fn choice_input_nodes(&self, t: TemplateId, e: ElemId) -> Vec<NodeId> {
        let mut out = Vec::new();
        for (t, e) in self.choice_input_chain(t, e) {
            let row = self.rd.referent_row(t, e);
            if row.written() != NodeId::NONE {
                out.push(row.written());
            }
            if row.extend.is_some() && !row.copy.unlinked() {
                break;
            }
        }
        out.reverse();
        out
    }

    /// The text of `<math>` `re` of template `rt` as `extends`, the extends
    /// of it nearest first, read it (REFERENCES-2.4); None where they write
    /// no such setting, or a module's attribute is its text (ADR 0117).
    /// And whether what the first extends reads it alike.
    fn math_read_again(
        &mut self,
        extends: &[NodeId],
        rt: TemplateId,
        re: ElemId,
    ) -> Result<Option<(ParsedMath, bool)>> {
        if self.rd.module_attr(&self.ar, rt, re).is_some() {
            return Ok(None);
        }
        let row = self.rd.referent_row(rt, re);
        let nodes = self.rd.dast.children(row.node);
        let was = self.parsed.math_read(rt, re);
        let Some(read) = self.rd.math_read_again(extends, was, nodes)? else {
            return Ok(None);
        };
        let theirs = match self.rd.math_read_again(&extends[1..], was, nodes)? {
            Some(read) => read.opts,
            None => was.and_then(|r| r.opts.clone()),
        };
        let mt = self.rd.own_math_text(nodes, read)?;
        // Text that names something is read by what it names.
        let text = mt.src().text(self.rd.dast);
        let ours = mt.read.as_ref().and_then(|r| r.opts.as_ref());
        let alike = mt.macros.is_empty()
            && crate::sym::Engine::new().reads_alike(text.trim(), ours, theirs.as_ref());
        let (scope, as_written) = (row.name_scope, (row.component_type, row.node));
        let math = (self.rd).parse_math(&mut self.ar, rt, scope, as_written, &mt)?;
        Ok(Some((math, alike)))
    }

    /// The text `<math>` `e`, a copy, writes, read by the settings of what
    /// it is a copy of that it writes none of itself (COPIES-1.3); None
    /// where those write none.
    fn copys_own_math(&mut self, t: TemplateId, e: ElemId) -> Result<Option<ParsedMath>> {
        let writers = self.settings_writers(t, e);
        let row = self.rd.own_row(t, e);
        let nodes = self.rd.dast.children(row.node);
        let was = self.parsed.math_read(t, e);
        let theirs = writers.get(1..).unwrap_or_default();
        if self.rd.math_read_again(theirs, was, nodes)?.is_none() {
            return Ok(None);
        }
        let Some(read) = self.rd.math_read_again(&writers, was, nodes)? else {
            return Ok(None);
        };
        let mt = self.rd.own_math_text(nodes, read)?;
        let (scope, as_written) = (row.name_scope, (row.component_type, row.node));
        (self.rd)
            .parse_math(&mut self.ar, t, scope, as_written, &mt)
            .map(Some)
    }

    /// The text of `<math>` `w` as its clone's containers read it, up to
    /// the copy they are in: what that writes passes down to the maths in
    /// it, as what any math, list or matrix writes does (INHERITANCE-1.8).
    /// None where they say nothing of it, or it has no text.
    pub(super) fn math_as_placed(
        &mut self,
        (wt, w): (TemplateId, ElemId),
        clone: (TemplateId, ElemId),
    ) -> Result<Option<ParsedMath>> {
        use crate::components::operators::over_math::gives_math_read;
        let row = self.rd.own_row(wt, w);
        if !matches!(self.parsed.math(wt, w), Some(Ok(_)))
            || row.extend.is_some()
            || row.node == NodeId::NONE
            || self.rd.module_attr(&self.ar, wt, w).is_some()
        {
            return Ok(None);
        }
        let mut writers = vec![row.node];
        let mut at = clone;
        let mut copied = false;
        while let Some((pt, pe, around)) = self.rd.enclosing_row(at.0, at.1) {
            if gives_math_read(around.component_type) {
                writers.extend(self.settings_writers(pt, pe));
            } else if around.component_type.structure_kind().is_none() {
                break;
            }
            if !around.cloned {
                copied = around.copy.unlinked();
                break;
            }
            at = (pt, pe);
        }
        let nodes = self.rd.dast.children(row.node);
        let was = self.parsed.math_read(wt, w);
        if !copied {
            return Ok(None);
        }
        let Some(read) = self.rd.math_read_again(&writers, was, nodes)? else {
            return Ok(None);
        };
        // All but `format`, which is a math's own.
        let was = was.and_then(|r| r.opts.clone()).unwrap_or_default();
        let opts = crate::sym::ParseOpts {
            latex: was.latex,
            ..read.opts.unwrap_or_default()
        };
        if opts == was {
            return Ok(None);
        }
        let read = MathRead {
            opts: (!opts.is_default()).then_some(opts),
        };
        let mt = self.rd.own_math_text(nodes, read)?;
        let (scope, as_written) = (row.name_scope, (row.component_type, row.node));
        (self.rd)
            .parse_math(&mut self.ar, wt, scope, as_written, &mt)
            .map(Some)
    }

    /// What writes the settings element `e` reads its text by, nearest
    /// first: itself, then what it is made from, link by link, while that
    /// is a component of its type.
    pub(super) fn settings_writers(&self, t: TemplateId, e: ElemId) -> Vec<NodeId> {
        let ty = self.rd.referent_row(t, e).planned_as;
        let (mut at, mut out, mut seen) = ((t, e), Vec::new(), Vec::new());
        while !seen.contains(&at) {
            seen.push(at);
            let row = self.rd.referent_row(at.0, at.1);
            if row.written() != NodeId::NONE {
                out.push(row.written());
            }
            let next = (row.extend)
                .filter(|p| self.ar.refs[p.index()].prop.is_none())
                .and_then(|p| self.rd.static_target(&self.ar, at.0, p))
                .filter(|&(t, e)| self.rd.referent_row(t, e).planned_as.same_tag_as(ty));
            let Some(next) = next else { break };
            at = next;
        }
        out
    }

    /// What extend `p` of element `e` (its referent `first`) takes from
    /// the chain of referents it stands on: its `record` merged over each
    /// link's own record in turn, nearest first, so a link's attribute is
    /// the one the nearest link writes; and, for a `<math>` that writes no
    /// text, the text of the nearest link that writes one, planned where
    /// that link sits. The chain goes on through a link that extends an
    /// element of its own type (a bare extend, a clone or one with
    /// overrides alike, which takes the same from its own referent) and
    /// stops at one that extends nothing, a prop, or another type. A link
    /// in another template is read through the paths that reach it.
    ///
    /// Each link reads the next, so a box anywhere along the chain reaches
    /// the extend through the links' own reads (ADR 0050).
    pub(super) fn inherit(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        first: Referent,
        mut record: record::Record,
    ) -> Result<(record::Record, Inherited)> {
        let boxed = |s: &Self| Error::BoxedReferent(s.ar.ref_display(s.rd.dast, p));
        let ty = self.rd.own_row(t, e).planned_as;
        // A module's attribute is its own math text (ADR 0117).
        let wants_math = self.parsed.math(t, e).is_some()
            && self.rd.own_row(t, e).node != NodeId::NONE
            && self.rd.module_attr(&self.ar, t, e).is_none()
            && !self.writes_content(self.rd.own_row(t, e).node);
        let copy = self.rd.own_row(t, e).copy;
        let module_given = self.rd.module_attr(&self.ar, t, e).is_some();
        let mut out = Inherited::default();
        if copy.unlinked()
            && !module_given
            && matches!(self.parsed.math(t, e), Some(Ok(_)))
            && self.rd.own_row(t, e).node != NodeId::NONE
            && self.writes_content(self.rd.own_row(t, e).node)
        {
            out.math = self.copys_own_math(t, e)?;
        }
        // The paths from `t` to the current link's template, outermost first.
        let mut paths: Vec<RefId> = Vec::new();
        let mut links = Vec::new();
        // The extends between, nearest first, whose settings read the text
        // again (REFERENCES-2.4).
        let mut extends = vec![self.rd.own_row(t, e).node];
        let mut from = (t, e);
        let mut seen = HashSet::from_iter([(t, e)]);
        // Whether a link so far is a copy.
        let mut copied = false;
        // Whether its entries hold its source's, by a reference to it.
        let mut entries_linked = false;
        // What a module's attribute gives of what a link so far names.
        let mut upstream = None;
        let (mut link_t, mut link) = (t, first);
        loop {
            links.push(CopyLink::of(from, link));
            let (rt, re) = match link {
                Referent::Here(re) => (link_t, re),
                Referent::Path(path, rt, re) => {
                    paths.push(path);
                    (rt, re)
                }
            };
            let from_link = from;
            from = (rt, re);
            if !seen.insert((rt, re)) {
                break;
            }
            // A referent whose record did not parse is boxed by its
            // own error; the copy is boxed as its reader (ADR 0027).
            let mut theirs = self.parsed.record(rt, re).map_err(|_| boxed(self))?;
            // One no tag writes is of the tag its original is.
            if record.tag().is_empty() {
                record = record.tagged_as(&theirs);
            }
            // What a module's attribute gives of it, where that is planned:
            // its content, or a reference to it, as read where the link
            // before is, whose steps alone it is read through.
            // One that is itself such a component in a module's copy
            // (`copy="$c.k"`) has the content that copy gives it.
            let given = match out.content_given {
                true => None,
                false => self.given_of_link((rt, re), &paths, &mut upstream),
            };
            // One reference to a component of its type, in its place: the
            // chain goes on through that.
            let component = match &given {
                Some((g, _)) => self.given_component_referent(g, rt)?,
                None => None,
            };
            let mut leaf = None;
            let mut content = None;
            if given.is_some() || out.content_given {
                theirs = (theirs.without(ty, ty.def().value_attributes)).without_content();
            }
            if component.is_none()
                && let Some((g, paths)) = &given
            {
                out.content_given = true;
                if g.pasted {
                    let mut given =
                        (self.parsed.record(g.clone.0, g.clone.1)).map_err(|_| boxed(self))?;
                    for &path in paths.iter().rev() {
                        (given, _) = self.rd.rebase_record(&mut self.ar, path, given);
                    }
                    content = Some(given);
                    out.given = Some(*g);
                    if !paths.is_empty() {
                        let at = WrittenAt {
                            t: g.clone.0,
                            scope: self.rd.module_attr_scope(&self.ar, g.clone.0, g.clone.1),
                            paths: paths.as_slice().into(),
                        };
                        let d = self.rd.dast;
                        out.written.extend(
                            (d.attr_children(g.attr).iter())
                                .filter(|&&n| d.kind(n) == NodeKind::Macro)
                                .map(|&n| (n, at.clone())),
                        );
                    }
                } else {
                    leaf = self.rd.own_row(from_link.0, from_link.1).extend;
                }
            }
            // A list made from a property holds its entries, then its own.
            let row = self.rd.own_row(rt, re);
            copied |= row.copy.unlinked();
            if copy.unlinked()
                && rt == t
                && let Some(x) = self.rd.pasted_list(rt, re)
            {
                out.pasted.push(x);
            }
            if out.content_given {
            } else if row.component_type.lists_entries()
                && row.component_type.def().children.kind == ChildrenKind::List
                && let Some(q) = row
                    .extend
                    .filter(|q| self.ar.refs[q.index()].prop.is_some())
            {
                if copy.unlinked() || copied {
                    // The copy's own values, its source's left alone; what
                    // follows such a copy, an extend, can't share them.
                    if copied && copy != CopyKind::Copy {
                        return Err(self.copies_no_value(q, ty));
                    }
                    // Points, each coordinate held, as many as the
                    // DoenetML fixes (#4439).
                    if row.component_type.lists_points() {
                        self.count_known(rt, q)?;
                    }
                    out.held.push(self.ar.refs[q.index()].node);
                } else if row.component_type.lists_points() {
                    self.count_known(rt, q)?;
                }
                (theirs, _) = self.with_extended_prop((rt, re), q, ChildrenKind::List, theirs)?;
            } else if matches!(
                row.component_type.def().extend_value,
                Some(ExtendValue::Children)
            ) && row.component_type.def().children.kind == ChildrenKind::Math
                && !theirs.has_content()
                && let Some(q) = row
                    .extend
                    .filter(|q| self.ar.refs[q.index()].prop.is_some())
            {
                // A link made from a prop its type takes as its children
                // (`<function extend="$ode.numericalSolution"/>`) holds
                // that reference as its one child, which planning it gives
                // it: so what extends it has its formula (#5128).
                (theirs, _) = self.with_extended_prop((rt, re), q, ChildrenKind::Math, theirs)?;
            }
            for (k, &l) in links.iter().enumerate().rev() {
                let lost;
                (theirs, lost) = match (self.link_map(&links, k), l.path) {
                    (Some(map), _) => {
                        Remap::new(*self.rd, vec![map], true).record(&mut self.ar, theirs)
                    }
                    (None, Some(path)) => self.rd.rebase_record(&mut self.ar, path, theirs),
                    (None, None) => (theirs, record::Lost::default()),
                };
                out.lost.content |= lost.content;
                out.lost.members |= lost.members;
            }
            if let Some(q) = leaf {
                let node = self.ar.refs[q.index()].node;
                theirs = match whole_value(ty, &theirs, q) {
                    Some((i, value)) => theirs.given_attr(i, value),
                    None if wants_math => theirs,
                    None => (theirs.given_child_reference(q, node, ty.def().children.kind))
                        .ok_or_else(|| boxed(self))?,
                };
            } else if let Some(content) = content {
                theirs = content.replacing_over(&theirs);
            }
            // Content of its own replaces its coordinates, however they
            // are written (COPIES-1.5).
            if record.has_content() {
                theirs = match ty.def().extend_value {
                    // A vector's displacement, whole or by coordinate.
                    Some(ExtendValue::Attr(name)) => {
                        theirs.without(ty, &[name, "xs", "x", "y", "z"])
                    }
                    _ => theirs.without(ty, ty.def().value_attributes),
                };
                // An input's content is what it is bound to, before what
                // its source starts as or is bound to (INTERACTION-1.2,
                // #4951).
                if copy.unlinked() {
                    theirs = theirs.without(ty, &["prefill", "prefillLatex", "bindValueTo"]);
                }
            }
            // An attribute written in one spelling (`variable`) replaces
            // the source's in the other (`variables`) too (REFERENCES-2.5,
            // #5031).
            const SPELLINGS: [[&str; 2]; 2] = [
                ["variable", "variables"],
                ["derivVariable", "derivVariables"],
            ];
            let decls = ty.def().attributes;
            let gives = |name: &str| {
                (decls.iter().position(|d| d.name == name)).is_some_and(|i| record.gives(i))
            };
            let other_spellings: Vec<&str> = (SPELLINGS.iter())
                .flat_map(|&[a, b]| [(a, b), (b, a)])
                .filter(|&(written, _)| gives(written))
                .map(|(_, other)| other)
                .collect();
            if !other_spellings.is_empty() {
                theirs = theirs.without(ty, &other_spellings);
            }
            // Entries written in an extend of a list come after the list's,
            // which are its own read and written there (REFERENCES-1.9,
            // #4973): one reference to it, as to a property's, so that the
            // ones it writes as text are no second copy of them.
            if links.len() == 1
                && !copy.unlinked()
                && !module_given
                && ty.lists_entries()
                && !ty.lists_points()
                && !record.list_pieces().is_empty()
                && theirs.writes_entries_as_text()
            {
                record = record.with_entries_first(vec![record::ListPiece::Reference(p)]);
                entries_linked = true;
            }
            // A module's attribute gives the whole value (ADR 0117): a
            // list's entries replace the default's, not follow them
            // (#4206).
            record = if module_given || entries_linked {
                record.replacing_over(&theirs)
            } else if copy.unlinked() && crate::components::is_choice_input(ty) {
                record.adding_to(&theirs)
            } else if copy.unlinked()
                && ty.def().children.kind == ChildrenKind::List
                && (!ty.lists_entries() || ty.def().flags.copy_replaces_entries)
            {
                // Children written in a copy of a value made of a list
                // (a sum's terms) make its value: they replace the
                // source's, where a list's come after them (COPIES-1.10,
                // #4948).
                record.replacing_over(&theirs)
            } else {
                record.merged_over(&theirs)
            };
            let row = self.rd.referent_row(rt, re);
            if paths.is_empty() {
                // A clone has no node of its own.
                if row.node != NodeId::NONE {
                    out.bases.push(re);
                }
            } else if row.node != NodeId::NONE {
                let at = WrittenAt {
                    t: rt,
                    scope: row.name_scope,
                    paths: paths.as_slice().into(),
                };
                let d = self.rd.dast;
                out.written.extend(
                    (d.children(row.node).iter())
                        .filter(|&&n| d.kind(n) == NodeKind::Macro)
                        .map(|&n| (n, at.clone())),
                );
            }
            // The next link: what this one extends, when it is an element
            // of the same type. A container extend shares what it does not
            // write with its referent, so an extend need not look past it;
            // a copy shares nothing, and takes what the whole chain writes
            // (ADR 0056).
            let next = component.or_else(|| {
                row.extend
                    .filter(|&np| {
                        row.cloned
                            || ((!row.component_type.container() || copy.unlinked())
                                && self.ar.refs[np.index()].prop.is_none())
                    })
                    .and_then(|np| self.copied_referent(rt, copy, np))
                    // A copy goes on through an entry by a literal index to the
                    // component written there (#3844).
                    .or_else(|| {
                        let np = row.extend.filter(|_| copy.unlinked() && !row.cloned)?;
                        self.entry_written_at(rt, np).map(Referent::Here)
                    })
                    .filter(|&r| {
                        let (nt, ne) = match r {
                            Referent::Here(x) => (rt, x),
                            Referent::Path(_, nt, x) => (nt, x),
                        };
                        self.rd.referent_row(nt, ne).planned_as.same_tag_as(ty)
                    })
            });
            // So is a matrix's text, where it is all it holds, which the
            // extend holds of its own where it reads it otherwise.
            if ty.def().flags.matrix && row.node != NodeId::NONE && self.writes_content(row.node) {
                let d = self.rd.dast;
                let nodes = d.children(row.node);
                if nodes.iter().all(|&n| d.kind(n) == NodeKind::Text) {
                    let text: String = nodes.iter().map(|&n| d.str(n)).collect();
                    let (ours, theirs) = (self.read_opts_of(t, e), self.read_opts_of(rt, re));
                    let alike = crate::sym::Engine::new().reads_alike(
                        text.trim(),
                        ours.as_ref(),
                        theirs.as_ref(),
                    );
                    out.reads_apart |= !alike;
                }
            }
            if wants_math && out.math.is_none() {
                let own_text = row.node != NodeId::NONE && self.writes_content(row.node);
                let math = match (own_text, next, row.extend) {
                    // What the module's attribute gives: read as a value, or
                    // its text, read where the attribute is.
                    _ if let Some(q) = leaf => {
                        let id = self.ar.arena.push(Expr::Cell(q));
                        self.ar.sym_text.insert(id, SymText::Leaf(q));
                        Some(ParsedMath::Expr(id))
                    }
                    _ if let Some((g, paths)) = &given => {
                        match self.parsed.math(g.clone.0, g.clone.1) {
                            Some(Ok(math)) => {
                                Some(paths.iter().rev().fold(math.clone(), |math, &path| {
                                    self.rd.rebase_math(&mut self.ar, path, math)
                                }))
                            }
                            Some(Err(error)) => return Err(error.clone()),
                            None => return Err(boxed(self)),
                        }
                    }
                    // The link's text, or its blank one when it extends
                    // nothing.
                    (true, ..) | (false, None, None) => match self.parsed.math(rt, re) {
                        Some(Ok(math)) => {
                            let again = match own_text {
                                true => self.math_read_again(&extends, rt, re)?,
                                false => None,
                            };
                            if let Some((_, alike)) = again {
                                out.reads_apart = !alike;
                            }
                            Some(again.map_or_else(|| math.clone(), |(math, _)| math))
                        }
                        Some(Err(error)) => return Err(error.clone()),
                        None => return Err(boxed(self)),
                    },
                    // An extend of a prop or of another type: the value it
                    // extends, a leaf, as `plan_extend_prop` makes it.
                    (false, None, Some(q)) => {
                        let id = self.ar.arena.push(Expr::Cell(q));
                        self.ar.sym_text.insert(id, SymText::Leaf(q));
                        Some(ParsedMath::Expr(id))
                    }
                    (false, Some(_), _) => None,
                };
                out.math = math.map(|mut math| {
                    if given.is_some() {
                        return math;
                    }
                    for (k, l) in links.iter().enumerate().rev() {
                        math = match (self.link_map(&links, k), l.path) {
                            (Some(map), _) => {
                                Remap::new(*self.rd, vec![map], true).math(&mut self.ar, &mut math);
                                math
                            }
                            (None, Some(path)) => self.rd.rebase_math(&mut self.ar, path, math),
                            (None, None) => math,
                        };
                    }
                    math
                });
                if row.node != NodeId::NONE {
                    extends.push(row.node);
                }
            }
            let Some(r) = next else { break };
            (link_t, link) = (rt, r);
        }
        if paths.is_empty() {
            out.maps = (0..links.len())
                .rev()
                .filter_map(|k| self.link_map(&links, k))
                .collect();
        }
        // A module's attribute gives the whole value (PLACEMENT-1.3, ADR
        // 0117): what else gives it on the default (a point's `xs`) is not
        // taken, and its other attributes are.
        if self.rd.module_attr(&self.ar, t, e).is_some() {
            record = record.without(ty, ty.def().value_attributes);
        }
        Ok((record, out))
    }

    /// Whether element node `el` writes an attribute other than `name` and
    /// `extend`, or content, of its own.
    pub(super) fn writes_own(&self, el: NodeId) -> bool {
        let d = self.rd.dast;
        d.attrs(el).any(|a| {
            let n = d.attr_name(a);
            n != "name" && !crate::dast::is_extend_attr(n)
        }) || self.writes_content(el)
    }

    /// Whether element node `el` writes content of its own: a child that
    /// is neither presentation nor a comment.
    pub(super) fn writes_content(&self, el: NodeId) -> bool {
        let d = self.rd.dast;
        !d.children(el).iter().all(|&n| self.rd.is_not_content(n))
    }
}

/// The attribute of a type of coordinates that says its value whole, and
/// reference `p` as it, where `record` gives none of the value otherwise.
fn whole_value(
    ty: ComponentType,
    record: &record::Record,
    p: RefId,
) -> Option<(usize, record::AttrValue)> {
    let (name, others): (_, &[&str]) = match ty.def().extend_value {
        Some(ExtendValue::Point(_)) => ("coords", &["xs"]),
        Some(ExtendValue::Attr(name)) => (name, &[]),
        _ => return None,
    };
    let decls = ty.def().attributes;
    let at = |name: &str| decls.iter().position(|d| d.name == name);
    let i = at(name).filter(|&i| matches!(decls[i].kind, AttrKind::Point))?;
    if record.has_content()
        || others
            .iter()
            .any(|o| at(o).is_some_and(|k| record.gives(k)))
    {
        return None;
    }
    let value = record::AttrValue::Point(record::PointAttr::Point(GivenPoint::Ref(p)));
    Some((i, value))
}

/// Where a table-planned element's attributes and children are read
/// (`Planning::plan_table`): the element itself, or a referent a copy
/// stands on, planned in its own template and scope and read from the
/// copy's through the paths that reach it.
#[derive(Clone)]
pub(super) struct AttrSite {
    pub(super) t: TemplateId,
    pub(super) e: ElemId,
    pub(super) node: NodeId,
    pub(super) scope: ElemId,
    /// The paths from the copy's template to this one, outermost first.
    paths: Vec<RefId>,
    /// The steps from the copy to this element, the copy's first.
    links: Vec<CopyLink>,
}

/// One step from an extend or a copy to what it names: the element, and
/// the path to its referent where that is in another template.
#[derive(Clone, Copy)]
struct CopyLink {
    at: (TemplateId, ElemId),
    path: Option<RefId>,
}

impl CopyLink {
    fn of(at: (TemplateId, ElemId), referent: Referent) -> Self {
        let path = match referent {
            Referent::Here(_) => None,
            Referent::Path(p, ..) => Some(p),
        };
        CopyLink { at, path }
    }
}

/// The first of `sites` that writes attribute `name`, and the attribute;
/// a hit is recorded as read.
pub(super) fn site_attr(d: &Dast, sites: &[AttrSite], name: &str) -> Option<(usize, AttrId)> {
    sites
        .iter()
        .enumerate()
        // A clone a module's attribute gives content (ADR 0117) writes no
        // attribute.
        .filter(|(_, s)| s.node != NodeId::NONE)
        .find_map(|(i, s)| d.attr(s.node, name).map(|a| (i, a)))
}

/// Planning, the sites a table-planned copy reads (ADR 0056).
impl Planning<'_> {
    /// Element `e` as the one site it reads.
    pub(super) fn own_site(&self, t: TemplateId, e: ElemId) -> AttrSite {
        let row = self.rd.own_row(t, e);
        // A repeat a copy of its container rebuilt with a count of its own
        // reads its source's attributes where it sits (#4645).
        // So does a `<functionIterates>` made again in a copied container.
        let iterates = row.component_type.def().machinery
            == Some(crate::components::Machinery::FunctionIterates)
            && row.node == NodeId::NONE;
        let node = match iterates || self.rd.rebuilt_counts_its_own(t, e) {
            true => row.source(),
            false => row.node,
        };
        AttrSite {
            t,
            e,
            node,
            scope: row.name_scope,
            paths: Vec::new(),
            links: Vec::new(),
        }
    }

    /// The content a module's attribute gives in place of what link `at` of
    /// a chain of extends, reached through `paths`, writes: of what the
    /// element being planned names (`given_here`), of the link itself, or
    /// of what a clone before it in the chain names (`upstream`). And the
    /// paths to where that content is.
    fn given_of_link(
        &mut self,
        at: (TemplateId, ElemId),
        paths: &[RefId],
        upstream: &mut Option<(super::GivenHere, Vec<RefId>)>,
    ) -> Option<(super::GivenHere, Vec<RefId>)> {
        let given = (self.given_here)
            .filter(|g| g.declared == at)
            .or_else(|| self.given_itself(at.0, at.1))
            .map(|g| (g, paths.to_vec()))
            .or_else(|| upstream.clone().filter(|(g, _)| g.declared == at));
        if given.is_none() && upstream.is_none() && self.rd.own_row(at.0, at.1).cloned {
            *upstream = (self.given_upstream(at.0, at.1)).map(|g| {
                let g = super::GivenHere { pasted: true, ..g };
                (g, paths.to_vec())
            });
        }
        given
    }

    /// What `given` gives, where that is one component
    /// ([`Planning::given_component`]), as named from template `rt`. An
    /// error where it is named from another.
    fn given_component_referent(
        &mut self,
        given: &super::GivenHere,
        rt: TemplateId,
    ) -> Result<Option<Referent>> {
        let (t, e) = given.clone;
        let Some(p) = self.given_component(t, e) else {
            return Ok(None);
        };
        if t != rt {
            return Err(Error::Unsupported(format!(
                "an extend or a copy, with attributes of its own, of what a module's attribute gives as '${}', in another repeat, option or case than that",
                self.ar.ref_display(self.rd.dast, p)
            )));
        }
        Ok(self.given_referent(t, p))
    }

    /// What reference `p`, a module's attribute, names: one written, or the
    /// attribute of a module copied around it (`k="$k"` in a module that a
    /// copy of another holds), a clone.
    pub(super) fn given_referent(&mut self, t: TemplateId, p: RefId) -> Option<Referent> {
        self.extend_referent(t, p)
            .or_else(|| self.clone_referent(t, p))
    }

    /// The content a module's attribute gives `(t, e)` itself, a component
    /// of a copy of the module.
    fn given_itself(&self, t: TemplateId, e: ElemId) -> Option<super::GivenHere> {
        let (_, attr) = self.rd.module_attr(&self.ar, t, e)?;
        Some(super::GivenHere {
            declared: (t, e),
            clone: (t, e),
            attr,
            pasted: true,
        })
    }

    /// The map of the unlinked copy that made `(t, e)`, itself one or in
    /// one: what is written on its source and names what was copied with
    /// it names the copy's (COPIES-1.4).
    fn copy_map(&self, at: (TemplateId, ElemId)) -> Option<CopyMap> {
        self.map_around(at).filter(|m| m.unlinked).cloned()
    }

    /// The map of the copy or extend that is `at`, or that `at` is a clone
    /// in.
    fn map_around(&self, (t, e): (TemplateId, ElemId)) -> Option<&CopyMap> {
        let root = self.clones.of.get(&(t, e)).map_or(e, |&(_, root)| root);
        self.clones.maps.get(&(t, root))
    }

    /// The map of step `k` of `links`, from a copy up to what it reads: an
    /// unlinked copy's own ([`Self::copy_map`]), and that of an extend such
    /// a copy is of, whose clones the copy's were cloned from.
    fn link_map(&self, links: &[CopyLink], k: usize) -> Option<CopyMap> {
        let at = links[k].at;
        self.copy_map(at).or_else(|| {
            let map = self.map_around(at)?;
            (links[..k].iter())
                .any(|l| self.copy_map(l.at).is_some())
                .then(|| map.clone())
        })
    }

    /// Reference `p`, written on what `at` copies: where that names
    /// something copied with it, the copy's own (COPIES-1.4).
    pub(super) fn of_the_copy(&mut self, at: (TemplateId, ElemId), p: RefId) -> RefId {
        match self.copy_map(at) {
            Some(map) => Remap::new(*self.rd, vec![map], true).reference(&mut self.ar, p),
            None => p,
        }
    }

    /// The sites copy `e` (extend `p`) reads, nearest first: itself, then
    /// the chain of referents it stands on, through each that extends or
    /// copies an element of its own type, as [`Self::inherit`] walks it.
    /// `None` when the referent is no element written in the source (an
    /// iteration's `valueName`), which holds no state of its own to copy:
    /// such a copy reads it as an extend does.
    pub(super) fn copy_sites(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
    ) -> Option<Vec<AttrSite>> {
        let (ty, copy) = (self.rd.own_row(t, e).planned_as, self.rd.own_row(t, e).copy);
        let mut sites = vec![self.own_site(t, e)];
        let mut upstream = None;
        let first = self.copied_referent(t, copy, p)?;
        let mut paths: Vec<RefId> = Vec::new();
        let mut links = Vec::new();
        let mut from = (t, e);
        let mut seen = HashSet::from_iter([(t, e)]);
        let (mut link_t, mut link) = (t, first);
        loop {
            links.push(CopyLink::of(from, link));
            let (rt, re) = match link {
                Referent::Here(re) => (link_t, re),
                Referent::Path(path, rt, re) => {
                    paths.push(path);
                    (rt, re)
                }
            };
            from = (rt, re);
            if !seen.insert((rt, re)) {
                break;
            }
            let row = self.rd.referent_row(rt, re);
            // The content a module's attribute gives of it comes first.
            let given = self.given_of_link((rt, re), &paths, &mut upstream);
            let component = (given.as_ref())
                .and_then(|(g, _)| self.given_component_referent(g, rt).ok().flatten());
            if component.is_none()
                && let Some((g, paths)) = given
            {
                sites.push(AttrSite {
                    paths,
                    ..self.own_site(g.clone.0, g.clone.1)
                });
            }
            // A clone writes nothing: what it was cloned from does.
            if row.node != NodeId::NONE {
                sites.push(AttrSite {
                    t: rt,
                    e: re,
                    node: row.node,
                    scope: row.name_scope,
                    paths: paths.clone(),
                    links: links.clone(),
                });
            }
            let extend = row.extend;
            let next = component.or_else(|| {
                extend
                    .filter(|&np| self.ar.refs[np.index()].prop.is_none())
                    .and_then(|np| self.copied_referent(rt, copy, np))
                    .or_else(|| self.entry_written_at(rt, extend?).map(Referent::Here))
                    .filter(|&r| {
                        let (nt, ne) = match r {
                            Referent::Here(x) => (rt, x),
                            Referent::Path(_, nt, x) => (nt, x),
                        };
                        self.rd.referent_row(nt, ne).planned_as.same_tag_as(ty)
                    })
            });
            let Some(r) = next else { break };
            (link_t, link) = (rt, r);
        }
        Some(sites)
    }

    /// The component written in template `t` that reference `p`, an entry
    /// by a literal index of a collect or a list (`$cv[1]`, `$lv[1]`),
    /// names, where the source alone says which: what a copy of an extend
    /// of the entry takes what is written on (COPIES-1.9, #3844). None for
    /// any other reference, or one written elsewhere.
    pub(super) fn entry_written_at(&mut self, t: TemplateId, p: RefId) -> Option<ElemId> {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() || plan.hops != 0 {
            return None;
        }
        let (Step::Item(Collection::Gathered, ip), before) = plan.steps.split_last()? else {
            let (list, k) = self.entry_by_literal(p)?;
            return self.written_entry(t, list, k);
        };
        if !before.iter().all(|s| matches!(s, Step::Elem(_))) {
            return None;
        }
        let k = usize::try_from(ip.constant_value()?).ok()?.checked_sub(1)?;
        let mut holder = plan.clone();
        holder.steps.pop();
        let holder = self.ar.push_ref(holder);
        let (ht, he) = self.rd.static_target(&self.ar, t, holder)?;
        let members = self.rd.gathered_members(&mut self.ar, ht, he)?;
        let &(mt, x) = members.get(k)?;
        (mt == t && self.rd.own_row(mt, x).node != NodeId::NONE).then_some(x)
    }

    /// Port `port` of the referent at `site`, as an argument read from the
    /// copy's template: an element of it, or through the path that
    /// reaches it.
    pub(super) fn referent_port_arg(&self, site: &AttrSite, port: Port) -> Arg {
        match site.paths.as_slice() {
            [] => Arg::Elem(site.e, port),
            [path, ..] => Arg::Ref(*path, Sel::Port(port.index() as u16)),
        }
    }

    /// `source`, planned at `site`, as read from the copy's template.
    pub(super) fn read_at_site(&mut self, site: &AttrSite, mut source: Source) -> Source {
        for (k, l) in site.links.iter().enumerate().rev() {
            match (self.link_map(&site.links, k), l.path) {
                (Some(map), _) => {
                    Remap::new(*self.rd, vec![map], true).source(&mut self.ar, &mut source);
                }
                (None, Some(path)) => {
                    source = self.rd.rebase_source(&mut self.ar, path, source);
                }
                (None, None) => {}
            }
        }
        source
    }
}

/// What an extend with overrides takes from the referents it stands on,
/// beside their records ([`Planning::inherit`]).
#[derive(Default)]
pub(super) struct Inherited {
    /// Where every link is of the extend's own template, the maps of the
    /// copies on the way, nearest the source first.
    maps: Vec<CopyMap>,
    /// The links in the extend's own template, nearest first: where
    /// what the record holds from each is planned.
    pub(super) bases: Vec<ElemId>,
    /// For a `<math>` that writes no text, the nearest link's that does,
    /// its references read from the extend's template.
    pub(super) math: Option<ParsedMath>,
    /// Whether the extend's own settings read that text another way than
    /// what it extends does (`splitSymbols` over `xy`, not over `x + 1`).
    reads_apart: bool,
    /// The references the links in other templates write as content.
    written: HashMap<NodeId, WrittenAt>,
    /// What the links in other templates hold that can't be read from the
    /// extend's ([`record::Record::rebase`]).
    lost: record::Lost,
    /// The references whose values a copy holds, of properties the lists it
    /// copies extend.
    held: Vec<NodeId>,
    /// The copies, in the lists it copies, of a list of another type
    /// (`pasted_lists`): a copy of such a list holds their entries' values.
    pasted: Vec<ElemId>,
    /// Whether a link so far has the content a module's attribute gives:
    /// what the links after it write as content is not taken.
    content_given: bool,
    /// The attribute whose nodes are that content, where it is taken as
    /// written.
    given: Option<super::GivenHere>,
}

/// The attributes that say what an input starts from.
const INPUT_STARTS: &[&str] = &[
    "bindValueTo",
    "initialValue",
    "prefill",
    "prefillLabel",
    "prefillLatex",
    "preselectChoice",
];

/// The copy rules of `plan_with_extend`, against the test-only
/// components: a bare copy aliases its referent; a copy with
/// its own attributes keeps the shared state those attributes supply, and
/// shares the rest with its referent, in both directions.
/// Whether attribute `name` says how a math's content is read and leaves
/// what it holds alone.
fn rereads_content(name: &str) -> bool {
    ["simplify", "expand", "createVectors", "createIntervals"]
        .iter()
        .any(|a| a.eq_ignore_ascii_case(name))
}

/// Whether attribute `name` says how a math's text is read: what it holds
/// is another math only where the text then reads as one.
fn rereads_text(name: &str) -> bool {
    crate::compile::read::TEXT_READS
        .iter()
        .any(|a| a.eq_ignore_ascii_case(name))
}

/// Whether attribute `name` of a point says a coordinate of it.
fn is_coordinate(name: &str) -> bool {
    matches!(name, "x" | "y" | "z" | "xs" | "coords")
}

/// What an entry of a list a copy names is ([`Planning::copied_entry`]).
enum CopiedEntry {
    /// An element written in the list.
    Element(ElemId),
    /// No one element's: text, a tuple, or an entry of a list a reference
    /// names, read as the value it is.
    Value,
}

/// The boxes of fraction input `e` of template `t`, in order: what its owner
/// is worked by (`ComponentType::seeded_with_owner`).
fn boxes_of(rd: &super::Rows<'_>, t: TemplateId, e: ElemId) -> Vec<ElemId> {
    let mut held = rd.elem_children(t, e);
    held.retain(|&x| rd.own_row(t, x).component_type.seeded_with_owner());
    held
}

/// The coordinates of what `p` names, as a copy of it has them: one that is
/// `live` read still, the other held as it is when the copy is made.
fn live_coords(p: RefId, live: [bool; 2]) -> [Source; 2] {
    [0, 1].map(|j| {
        let at = Arg::Ref(p, Sel::Coord(j));
        match live[usize::from(j)] {
            true => Source::Flow(Flow::Alias(at)),
            false => Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(at))),
        }
    })
}

#[cfg(test)]
mod tests {
    use crate::testing::dast::{document, el, load, mac};
    use crate::testing::{prop_value as value, request_prop as request};

    /// `<testShape name="s" a="1" b="2"/>` and `copy`, extending it.
    fn with_copy(copy: crate::testing::dast::Element) -> crate::Document {
        let doc = load(document([
            el("testValue").name("v").attr("value", "5"),
            el("testShape").name("s").attr("a", "1").attr("b", "2"),
            copy.attr("extend", mac("s")),
        ]))
        .unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        doc
    }

    #[test]
    fn a_bare_copy_is_its_referent() {
        let mut doc = with_copy(el("testShape").name("d"));
        assert_eq!((value(&doc, "d.a"), value(&doc, "d.b")), (1.0, 2.0));
        assert_eq!(value(&doc, "d.sum"), 3.0);
        assert!(request(&mut doc, "d.a", 5.0).dropped.is_empty());
        assert_eq!((value(&doc, "s.a"), value(&doc, "d.sum")), (5.0, 7.0));
        assert!(request(&mut doc, "s.b", 4.0).dropped.is_empty());
        assert_eq!((value(&doc, "d.b"), value(&doc, "d.sum")), (4.0, 9.0));
    }

    #[test]
    fn an_own_attribute_keeps_its_state_and_shares_the_rest() {
        let mut doc = with_copy(el("testShape").name("d").attr("a", "7"));
        assert_eq!((value(&doc, "d.a"), value(&doc, "s.a")), (7.0, 1.0));
        assert_eq!((value(&doc, "d.b"), value(&doc, "d.sum")), (2.0, 9.0));
        // `a` is the copy's own: a change of either leaves the other.
        request(&mut doc, "d.a", 8.0);
        assert_eq!((value(&doc, "d.a"), value(&doc, "s.a")), (8.0, 1.0));
        request(&mut doc, "s.a", 0.0);
        assert_eq!((value(&doc, "d.a"), value(&doc, "s.a")), (8.0, 0.0));
        // `b` is shared, from either side.
        request(&mut doc, "d.b", 9.0);
        assert_eq!(value(&doc, "s.b"), 9.0);
        request(&mut doc, "s.b", 3.0);
        assert_eq!((value(&doc, "d.b"), value(&doc, "d.sum")), (3.0, 11.0));
    }

    #[test]
    fn state_the_referent_defaulted_is_shared() {
        let mut doc = load(document([
            el("testShape").name("s"),
            el("testShape")
                .name("d")
                .attr("extend", mac("s"))
                .attr("b", "4"),
        ]))
        .unwrap();
        assert_eq!((value(&doc, "d.a"), value(&doc, "d.b")), (0.0, 4.0));
        assert_eq!(value(&doc, "s.b"), 0.0);
        request(&mut doc, "s.a", 6.0);
        assert_eq!(value(&doc, "d.a"), 6.0);
        request(&mut doc, "d.a", 2.0);
        assert_eq!(value(&doc, "s.a"), 2.0);
    }

    #[test]
    fn an_own_reference_follows_what_it_names() {
        let mut doc = with_copy(el("testShape").name("d").attr("a", mac("v")));
        assert_eq!((value(&doc, "d.a"), value(&doc, "s.a")), (5.0, 1.0));
        request(&mut doc, "v.value", 6.0);
        assert_eq!((value(&doc, "d.a"), value(&doc, "s.a")), (6.0, 1.0));
        // A request on the copy reaches what its attribute names, not the
        // referent.
        request(&mut doc, "d.a", 4.0);
        assert_eq!((value(&doc, "v.value"), value(&doc, "s.a")), (4.0, 1.0));
    }

    #[test]
    fn an_attribute_supplying_no_state_shares_it_all() {
        // `fixed` makes the copy not bare, but supplies neither `a` nor `b`.
        // (What a request on the fixed copy does is `fixed`'s rule, not
        // the copy's.)
        let mut doc = with_copy(el("testShape").name("d").attr("fixed", "true"));
        assert_eq!((value(&doc, "d.a"), value(&doc, "d.b")), (1.0, 2.0));
        request(&mut doc, "s.a", 3.0);
        assert_eq!(value(&doc, "d.a"), 3.0);
    }

    #[test]
    fn a_copy_of_a_copy_shows_the_copy() {
        let mut doc = load(document([
            el("testShape").name("s").attr("a", "1").attr("b", "2"),
            el("testShape")
                .name("d")
                .attr("extend", mac("s"))
                .attr("a", "7"),
            el("testShape").name("e").attr("extend", mac("d")),
        ]))
        .unwrap();
        assert_eq!((value(&doc, "e.a"), value(&doc, "e.b")), (7.0, 2.0));
        request(&mut doc, "e.a", 8.0);
        assert_eq!((value(&doc, "d.a"), value(&doc, "s.a")), (8.0, 1.0));
        request(&mut doc, "e.b", 5.0);
        assert_eq!(value(&doc, "s.b"), 5.0);
    }

    #[test]
    fn own_children_keep_their_state() {
        let mut doc = load(document([
            el("testShape").name("s").text("1"),
            // A copy: an extend may not have children (REFERENCES-1.9).
            el("testShape").name("d").attr("copy", mac("s")).text("7"),
        ]))
        .unwrap();
        assert_eq!((value(&doc, "d.a"), value(&doc, "s.a")), (7.0, 1.0));
        request(&mut doc, "d.a", 8.0);
        assert_eq!((value(&doc, "d.a"), value(&doc, "s.a")), (8.0, 1.0));
    }

    #[test]
    fn the_referents_children_are_shared() {
        // `b` makes the copy not bare; its `a` stands on the referent's
        // children.
        let mut doc = load(document([
            el("testShape").name("s").text("1"),
            el("testShape")
                .name("d")
                .attr("extend", mac("s"))
                .attr("b", "4"),
        ]))
        .unwrap();
        assert_eq!((value(&doc, "d.a"), value(&doc, "d.b")), (1.0, 4.0));
        request(&mut doc, "d.a", 5.0);
        assert_eq!(value(&doc, "s.a"), 5.0);
        request(&mut doc, "s.a", 6.0);
        assert_eq!(value(&doc, "d.a"), 6.0);
    }

    #[test]
    fn a_flag_is_the_elements_else_its_referents_else_the_default() {
        let mut doc = load(document([
            // A flag bound to a boolean (one bound to a number is a type
            // mix, VALUES-1.4).
            el("booleanInput").name("v").attr("prefill", "true"),
            el("testShape").name("plain"),
            el("testShape").name("s").flag("hide"),
            el("testShape").name("t").attr("hide", "false"),
            el("testShape").name("r").attr("hide", mac("v")),
            // Each copy gives `b`, so none is bare.
            el("testShape")
                .name("sCopy")
                .attr("extend", mac("s"))
                .attr("b", "1"),
            el("testShape")
                .name("shown")
                .attr("extend", mac("s"))
                .attr("b", "1")
                .attr("hide", "false"),
            el("testShape")
                .name("plainCopy")
                .attr("extend", mac("plain"))
                .attr("b", "1"),
            el("testShape")
                .name("rCopy")
                .attr("extend", mac("r"))
                .attr("b", "1"),
        ]))
        .unwrap();
        let hide = |doc: &crate::Document, n: &str| value(doc, &format!("{n}.hide"));
        assert_eq!(
            (hide(&doc, "plain"), hide(&doc, "s"), hide(&doc, "t")),
            (0.0, 1.0, 0.0)
        );
        assert_eq!(hide(&doc, "r"), 1.0);
        // The referent's literal, unless the copy gives its own.
        assert_eq!((hide(&doc, "sCopy"), hide(&doc, "shown")), (1.0, 0.0));
        // No attribute anywhere: the copy's is its referent's slot.
        request(&mut doc, "plain.hide", 1.0);
        assert_eq!(hide(&doc, "plainCopy"), 1.0);
        // A referent's reference binds the copy too.
        request(&mut doc, "v.value", 0.0);
        assert_eq!((hide(&doc, "r"), hide(&doc, "rCopy")), (0.0, 0.0));
    }
}
