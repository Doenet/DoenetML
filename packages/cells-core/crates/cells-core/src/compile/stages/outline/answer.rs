//! An answer's synthetic children, made when outlining: its implicit
//! `<mathInput>`, the `<choiceInput>` its `<choice>`s are sugar for, and a
//! `response` per input its whens read.

use super::Outlining;
use crate::compile::*;

/// Outlining, `<answer>`: its implicit `<mathInput>` and a `response` per input
/// its whens read. Makes elements; plans nothing (ADR 0030).
/// What an answer's `<considerAsResponses>`, or an award's
/// `referencesAreResponses`, makes a response of: an input elsewhere, or a
/// value.
enum Held {
    Input(InputKey),
    Value(ValueKey, RefId),
}

impl Outlining<'_> {
    /// Add every answer's synthetic children, in the order the walk made
    /// the answers, after every element the walk and the container copies
    /// made.
    pub(super) fn add_answer_children(&mut self) {
        let made = self.work.to_plan.clone();
        let answers: Vec<(TemplateId, ElemId)> = made
            .into_iter()
            .filter(|&(t, e)| {
                let el = &self.outlined(t).elems[e.index()];
                el.component_type.def().machinery == Some(Machinery::Answer)
                    && !el.cloned
                    && el.written() != NodeId::NONE
                    // One boxed already (an extend of a `<text>`) is planned
                    // as nothing, as is what would be made under it.
                    && !self.tables[t.index()].is_box(e)
            })
            .collect();
        self.collect_for_answer();
        for (t, e) in answers {
            // An extend expanded already, for what reads a part of it (an
            // award of its referent, `<math extend="$y"/>`): its awards are
            // clones, written nowhere, and what is made for them is their
            // originals'.
            if self.rd().elem_children(t, e).into_iter().any(|k| {
                let k = &self.outlined(t).elems[k.index()];
                k.cloned && k.written() == NodeId::NONE && k.component_type.plays(Role::Award)
            }) {
                continue;
            }
            // An answer the planner refuses is boxed then; what is made
            // for it here dies with it.
            let _ = self.add_answer_children_of(t, e);
            self.add_written_responses(t, e);
        }
    }

    /// The clones of answers, in the order they were made.
    pub(super) fn answer_clones(&self) -> Vec<(TemplateId, ElemId)> {
        self.work
            .to_plan
            .iter()
            .copied()
            .filter(|&(t, e)| {
                let el = &self.outlined(t).elems[e.index()];
                el.cloned && el.component_type.def().machinery == Some(Machinery::Answer)
            })
            .collect()
    }

    /// Marks what each copied answer compares with as its original's is:
    /// read as a value, never drawn, which would show the reader the answer.
    /// The clones are made before the originals' children are marked.
    pub(super) fn mark_compared_clones(&mut self) {
        // A conditional or a select is rebuilt in a copy, no clone: its
        // original is in the copy's map.
        let clones = &self.work.clones;
        let of = |at: &(TemplateId, ElemId)| match clones.of.get(at) {
            Some(&(of, _)) => Some(of),
            None => {
                let map = clones.maps.get(&(at.0, *clones.rebuilt.get(at)?))?;
                let (&r, _) = map.elems.iter().find(|&(_, &c)| c == at.1)?;
                Some((map.from, r))
            }
        };
        let mut compared = Vec::new();
        for t in TemplateId::below(self.settled.templates.len()) {
            for el in &self.outlined(t).elems {
                if el.component_type.def().machinery != Some(Machinery::Answer) {
                    continue;
                }
                let kids = el.children.iter().filter(|c| match **c {
                    Child::Elem(c) => std::iter::successors(of(&(t, c)), of)
                        .any(|(t, c)| self.outlined(t).elems[c.index()].is_value()),
                    _ => false,
                });
                let kids: Vec<Child> = kids.cloned().collect();
                if !kids.is_empty() {
                    compared.push((t, kids));
                }
            }
        }
        for (t, kids) in compared {
            self.mark_values(t, &kids);
        }
    }

    /// The children outlining made for each answer (its responses, an
    /// implicit input), cloned into each of `clones` of it a copy made, which
    /// was cloned before they were: an unlinked copy's (#4073), so
    /// planning, which plans the clone as its original and remaps what that
    /// writes, gives each to the clone's own, and the clone grades its own
    /// input; a linked one's (an `extend` of what holds it), each the same
    /// component again, so the clone shows the input it shares (CORE-REQUESTS
    /// row 75).
    /// Clones of clones in the order they were made, so a clone's original
    /// has its own first.
    pub(super) fn clone_answer_children(&mut self, clones: Vec<(TemplateId, ElemId)>) {
        for (t, ne) in clones {
            // A clone boxed already (one in a copy of what holds the copy,
            // a cycle: CORE-REQUESTS row 200) is planned as nothing, so
            // nothing is made under it: it would be planned by no one.
            if self.tables[t.index()].is_box(ne) {
                continue;
            }
            let Some(&((ft, a), root)) = self.work.clones.of.get(&(t, ne)) else {
                // A row of a repeat rebuilt for an extend, linked to its
                // counterpart through the iteration (#3015): the input and
                // the responses its original made, linked the same way.
                self.link_rebuilt_answer_children(t, ne);
                continue;
            };
            let Some(map) = self.work.clones.maps.get(&(t, root)) else {
                continue;
            };
            let path = map.path;
            self.clone_iteration_responses(t, ne);
            let map = &self.work.clones.maps[&(t, root)];
            // A linked clone, the same answer again, aliases its original's
            // responses: only the input it shows is cloned.
            let unlinked = map.unlinked;
            // The records its referent keeps, of a value (ADR 0098) or of
            // an input, are its responses too: a linked clone shares each,
            // so its submit runs theirs as its referent's does, where its
            // own response is none of them (an input read only through
            // an attribute, `<math extend="$mi"/>`; #3705).
            let values: Vec<ElemId> = self
                .settled
                .value_responses
                .get(&(ft, a))
                .into_iter()
                .flatten()
                .map(|&(_, r)| r)
                .chain(
                    self.settled
                        .answer_responses
                        .get(&(ft, a))
                        .into_iter()
                        .flatten()
                        .map(|&(_, r)| r),
                )
                .collect();
            let made: Vec<ElemId> = self.outlined(ft).elems[a.index()]
                .children
                .iter()
                .filter_map(|c| match *c {
                    Child::Elem(c)
                        if self.outlined(ft).elems[c.index()].node == NodeId::NONE
                            && !self.work.clones.maps[&(t, root)].elems.contains_key(&c)
                            && (unlinked
                                || values.contains(&c)
                                || self.outlined(ft).elems[c.index()]
                                    .component_type
                                    .response()
                                    .is_some()) =>
                    {
                        Some(c)
                    }
                    _ => None,
                })
                .collect();
            for c in made {
                let ty = self.outlined(ft).elems[c.index()].component_type;
                let Ok(nc) = self.push_elem(t, NodeId::NONE, ty, StrId::NONE, ne) else {
                    continue;
                };
                let plan = RefPlan::made(
                    0,
                    vec![Step::Elem(c)],
                    None,
                    RefDisplay::Spelled(
                        format!("(copy of {})", self.rd().elem_label(ft, c)).into(),
                    ),
                );
                let ep = self.ar.push_ref(plan);
                let ep = match path {
                    Some(path) => Reader::new(self.dast, &self.settled).rebase_ref_through(
                        &mut self.ar,
                        path,
                        ep,
                    ),
                    None => ep,
                };
                let copy = self.outlined(t).elems[ne.index()].copy;
                {
                    let el = &mut self.outlined_mut(t).elems[nc.index()];
                    el.extend = Some(ep);
                    el.cloned = true;
                    el.copy = copy;
                }
                self.work.clones.of.insert((t, nc), ((ft, c), root));
                self.work
                    .clones
                    .maps
                    .get_mut(&(t, root))
                    .expect("the copy's map")
                    .elems
                    .insert(c, nc);
                crate::compile::read::record_read(&mut self.work.reads, t, nc, ep);
                // A linked clone's answer is planned as a bare copy, which
                // plans no child: its input is planned as the clone it is.
                if !unlinked {
                    self.work.to_plan.push((t, nc));
                }
                self.outlined_mut(t).elems[ne.index()]
                    .children
                    .push(Child::Elem(nc));
            }
        }
    }

    /// A response for each input in a repeat in `ne`, a copy of an answer,
    /// as its original has one in each iteration: the repeat was outlined
    /// again in the copy, and what the copy's awards read of it is read at
    /// the same places as in the original.
    pub(super) fn clone_iteration_responses(&mut self, t: TemplateId, ne: ElemId) {
        let Some(&((ft, a), root)) = self.work.clones.of.get(&(t, ne)) else {
            return;
        };
        let Some(map) = self.work.clones.maps.get(&(t, root)).filter(|m| m.unlinked) else {
            return;
        };
        let body = |(t, e): (TemplateId, ElemId)| match self.outlined(t).elems[e.index()].body {
            Body::Repeat { template } => Some(template),
            _ => None,
        };
        let repeats: Vec<(TemplateId, TemplateId)> = (self.rd().elem_children(ft, a).into_iter())
            .filter_map(|k| Some((body((ft, k))?, body((t, *map.elems.get(&k)?))?)))
            .collect();
        for (from, to) in repeats {
            let written = self.outlined(to).elems.len();
            for x in ElemId::below(written) {
                let same = self.outlined(from).elems.get(x.index()).map(|el| el.node)
                    == Some(self.outlined(to).elems[x.index()].node);
                if same && self.settled.iteration_responses.contains_key(&(from, x)) {
                    self.add_iteration_response(to, x, (t, ne));
                }
            }
        }
    }

    /// A response for each input written in answer `e` of template `t`
    /// that has none yet, where it makes responses (ANSWERS-1.2): every
    /// input written in an answer is one of its responses, reached by its
    /// name, whether its awards read it or not.
    fn add_written_responses(&mut self, t: TemplateId, e: ElemId) {
        // Each input in a `<repeat>` in it, a response per iteration.
        for k in self.rd().elem_children(t, e) {
            let Body::Repeat { template: tb } = self.outlined(t).elems[k.index()].body else {
                continue;
            };
            let xs: Vec<ElemId> = ElemId::below(self.outlined(tb).elems.len())
                .filter(|&x| {
                    let el = &self.outlined(tb).elems[x.index()];
                    el.written() != NodeId::NONE
                        && matches!(
                            el.component_type.response(),
                            Some(ResponseKind::Math(_) | ResponseKind::Boolean(_))
                        )
                })
                .collect();
            for x in xs {
                self.add_iteration_response(tb, x, (t, e));
            }
        }
        // An answer that makes no response reads its input itself, its own
        // response that input's. A choice input its awards' `<when>`s
        // decide on is a response, whose submitted text says whether a
        // choice was made (ANSWERS-1.9, #3754).
        let kids = self.rd().elem_children(t, e);
        let row = |k: ElemId| &self.outlined(t).elems[k.index()];
        let choice_by_whens = matches!(
            &kids
                .iter()
                .copied()
                .filter(|&k| row(k).written() != NodeId::NONE
                    && row(k).component_type.response().is_some())
                .collect::<Vec<_>>()[..],
            [ci] if matches!(row(*ci).component_type.response(), Some(ResponseKind::Index(_)))
        ) && kids.iter().any(|&a| {
            row(a).component_type.plays(Role::Award)
                && self
                    .rd()
                    .elem_children(t, a)
                    .iter()
                    .any(|&w| row(w).component_type.plays(Role::When))
        });
        let mut inputs: Vec<ElemId> = Vec::new();
        for k in self.rd().elem_children(t, e) {
            let el = &self.outlined(t).elems[k.index()];
            if el.written() != NodeId::NONE && el.component_type.response().is_some() {
                inputs.push(k);
            } else if let Some(inside) = self.rd().inputs_inside(t, k) {
                // Inside content or a group in it (ANSWERS-1.2).
                inputs.extend(inside);
            }
        }
        // Several inputs are a response each, though its awards read none
        // of them (`<when>true</when>`): it reads one input itself, never
        // two (#3706).
        // A fraction input is a response where the answer colors its inputs
        // separately, which holds each box's own credit (#5821).
        let boxes_apart = matches!(&inputs[..], [x] if row(*x).component_type.tag() == "fractionInput")
            && (self.rd())
                .color_inputs_separately(self.outlined(t).elems[e.index()].node)
                .unwrap_or(false);
        if self.rd().answer_responses_of(t, e).is_empty()
            && !choice_by_whens
            && !boxes_apart
            && inputs.len() < 2
        {
            return;
        }
        for x in inputs {
            let key = (0, x);
            if self.rd().answer_response(t, e, key).is_some() {
                continue;
            }
            let r = self.add_response(t, e);
            self.settled
                .answer_responses
                .entry((t, e))
                .or_default()
                .push((key, r));
        }
    }

    /// Each answer's `forAnswer` inputs (ADR 0094): every input outside an
    /// answer whose `forAnswer` names it, in document order, with a
    /// reference to the input from the answer. An input in another
    /// template than its answer, or naming no answer, is ignored, as the
    /// current core ignores an invalid `forAnswer`.
    fn collect_for_answer(&mut self) {
        let d = self.dast;
        let made = self.work.to_plan.clone();
        for (t, x) in made {
            let el = &self.outlined(t).elems[x.index()];
            let node = el.written();
            // A choice input's `forAnswer` makes it an input of the answer
            // as any other's does, so the award reading it colors it (#2995,
            // #3879); its response is the text of the choice chosen (#4604).
            let recorder = el.component_type.records_on_submit();
            if node == NodeId::NONE
                || el.cloned
                || !recorder
                    && !matches!(
                        el.component_type.response(),
                        Some(
                            ResponseKind::Math(_)
                                | ResponseKind::Boolean(_)
                                | ResponseKind::Text(_)
                                | ResponseKind::Index(_)
                        )
                    )
            {
                continue;
            }
            let Some(a) = d.attr(node, "forAnswer") else {
                continue;
            };
            let [m] = d.attr_children(a) else { continue };
            if d.kind(*m) != NodeKind::Macro {
                continue;
            }
            let Ok(p) = Reader::new(self.dast, &self.settled).plan_ref(&mut self.ar, t, x, *m)
            else {
                continue;
            };
            let Some((at, answer)) = self.rd().static_target(&self.ar, t, p) else {
                continue;
            };
            let is_answer = self.outlined(at).elems[answer.index()]
                .component_type
                .def()
                .machinery
                == Some(Machinery::Answer);
            // An input inside its answer is its input already.
            let inside = {
                let mut stack = vec![answer];
                let mut found = false;
                while let Some(k) = stack.pop() {
                    if at != t {
                        break;
                    }
                    for ch in &self.outlined(t).elems[k.index()].children {
                        if let Child::Elem(c) = *ch {
                            found |= c == x;
                            stack.push(c);
                        }
                    }
                }
                found
            };
            // One naming what isn't an answer is for no answer: an error
            // at the attribute (#3686, #5234).
            if !is_answer {
                let tag = self.outlined(at).elems[answer.index()]
                    .component_type
                    .tag()
                    .to_string();
                let mut warning = crate::diagnostics::Diagnostic::warning(
                    "doenet-w0270",
                    Some(node),
                    format!(
                        "`forAnswer` names a `<{tag}>`, not an `<answer>`, so this input is for no answer. Name the `<answer>` it is for."
                    ),
                );
                // An error at it (DIAGNOSTICS-2.8, #5234).
                warning.kind = crate::diagnostics::Kind::Error;
                warning.attribute = Some("forAnswer".to_string());
                warning.args = crate::diagnostics::texts(vec![("componentType", tag)]);
                self.ar.warnings.push(warning);
                continue;
            }
            if at != t || inside {
                continue;
            }
            let answer_node = self.outlined(at).elems[answer.index()].written();
            self.ar.for_answers.push((node, answer_node));
            if recorder {
                self.settled
                    .for_answer_recorders
                    .entry((t, answer))
                    .or_default()
                    .push(x);
                continue;
            }
            let name = d.str(node).to_string();
            let r = self.ar.push_ref(RefPlan::made(
                0,
                vec![Step::Elem(x)],
                None,
                RefDisplay::Spelled(format!("(the <{name}> for this answer)").into()),
            ));
            self.settled
                .for_answer
                .entry((t, answer))
                .or_default()
                .push(((0, x), r));
        }
    }

    /// Mark award `a`'s content written as values (ADR 0113), read as
    /// references to them: its value elements, a lone math or text
    /// beside text or references (`$x+<math>y</math>`, #3666), or a lone
    /// math holding elements (#5626).
    fn mark_award_values(&mut self, t: TemplateId, a: ElemId) {
        let mut values: Vec<ElemId> = self.rd().answer_value_children(t, a);
        // A lone math or text beside text or references is read as one
        // of its values too (`$x+<math>y</math>`, #3666).
        if values.is_empty() {
            let node = self.outlined(t).elems[a.index()].written();
            let typed: Vec<ElemId> = self
                .rd()
                .elem_children(t, a)
                .into_iter()
                .filter(|&k| {
                    let ty = self.outlined(t).elems[k.index()].component_type;
                    matches!(
                        ty.def().settle,
                        Some(crate::components::Settle::FromMathText(_))
                    ) || ty.plays(Role::TextValue)
                        || ty.plays(Role::BooleanValue)
                })
                .collect();
            if let [k] = typed[..]
                && node != NodeId::NONE
                // Or one holding elements, its own value (#5626).
                && (!self.rd().content_nodes(node).is_empty()
                    || self
                        .rd()
                        .is_math_of_elements(self.outlined(t).elems[k.index()].written()))
            {
                values.push(k);
            }
        }
        let values: Vec<Child> = values.into_iter().map(Child::Elem).collect();
        self.mark_values(t, &values);
    }

    /// What the content of each award without a `<when>`, compared with the
    /// answer's input, reads that the award's `referencesAreResponses`
    /// names: a response each, beside that input (ANSWERS-2.1, #3679).
    fn named_in_award_content(&mut self, t: TemplateId, forms: &[AwardForm]) -> Result<Vec<Held>> {
        let d = self.dast;
        let mut out = Vec::new();
        for form in forms.iter().filter(|f| f.when.is_none()) {
            let Some(a) =
                (form.attr_els().into_iter()).find_map(|el| d.attr(el, "referencesAreResponses"))
            else {
                continue;
            };
            let mut read = Vec::new();
            let mut stack = vec![form.content_el];
            while let Some(n) = stack.pop() {
                for &c in d.children(n) {
                    match d.kind(c) {
                        NodeKind::Element => stack.push(c),
                        NodeKind::Macro => read.push(self.held_by(t, form.e, c)?),
                        _ => {}
                    }
                }
            }
            for &m in d.attr_children(a) {
                if d.kind(m) != NodeKind::Macro {
                    continue;
                }
                let Some(one) = self.held_by(t, form.e, m)? else {
                    continue;
                };
                let same = |other: &Held| match (other, &one) {
                    (Held::Input(a), Held::Input(b)) => a == b,
                    (Held::Value(a, _), Held::Value(b, _)) => a == b,
                    _ => false,
                };
                if read.iter().flatten().any(same) {
                    out.push(one);
                }
            }
        }
        Ok(out)
    }

    /// Holds the responses [`Self::named_in_award_content`] finds, after the
    /// input the content is compared with, which is the answer's own one.
    fn hold_named_in_content(
        &mut self,
        t: TemplateId,
        e: ElemId,
        forms: &[AwardForm],
        keys: &mut Vec<(InputKey, ElemId)>,
        values: &mut Vec<(ValueKey, ElemId)>,
    ) -> Result<()> {
        let named = self.named_in_award_content(t, forms)?;
        if named.is_empty() {
            return Ok(());
        }
        let own = (self.rd().elem_children(t, e).into_iter())
            .find(|&k| (self.outlined(t).elems[k.index()].component_type.response()).is_some());
        for one in own.map(|k| Held::Input((0, k))).into_iter().chain(named) {
            self.hold_response(t, e, one, keys, values);
        }
        Ok(())
    }

    /// The value recorder `x` (a `<parsons>`) records at a submission, as a
    /// response, with where it is written.
    fn held_recorder(&mut self, t: TemplateId, x: ElemId) -> Option<(NodeId, Held)> {
        let el = &self.outlined(t).elems[x.index()];
        let (ty, node) = (el.component_type, el.written());
        let tag = self.dast.str(node).to_string();
        let p = self.ar.push_ref(RefPlan::made(
            0,
            vec![Step::Elem(x)],
            RefProp::named(ty, ty.canonical_prop("valueToRecordOnSubmit")),
            RefDisplay::Spelled(format!("(the <{tag}> it records)").into()),
        ));
        let key = (self.rd().considered_key(&self.ar, t, p))
            .or_else(|| self.rd().entries_key(&self.ar, t, p))?;
        Some((node, Held::Value(key, p)))
    }

    /// Holds what each `<parsons>` in text, boolean or choice answer `e`, or naming
    /// it with `forAnswer`, records, beside the input the answer compares
    /// (ANSWERS-1.2): those outside it first, then in the order written.
    fn hold_recorders(
        &mut self,
        t: TemplateId,
        e: ElemId,
        keys: &mut Vec<(InputKey, ElemId)>,
        values: &mut Vec<(ValueKey, ElemId)>,
    ) {
        let mut recorders = (self.settled.for_answer_recorders.get(&(t, e)))
            .cloned()
            .unwrap_or_default();
        let outside = recorders.len();
        let mut own = None;
        for k in self.rd().elem_children(t, e) {
            let el = &self.outlined(t).elems[k.index()];
            if el.component_type.records_on_submit() {
                recorders.push(k);
            } else if own.is_none() && el.component_type.response().is_some() {
                own = Some((el.written(), Held::Input((0, k))));
            }
        }
        if recorders.is_empty() {
            return;
        }
        let mut held = Vec::new();
        for (i, x) in recorders.into_iter().enumerate() {
            if i == outside {
                held.extend(own.take());
            }
            held.extend(self.held_recorder(t, x));
        }
        held.extend(own);
        let inside = outside.min(held.len());
        held[inside..].order_by_key(|&(at, _)| at.index());
        for (_, one) in held {
            self.hold_response(t, e, one, keys, values);
        }
    }

    /// The input or the value reference `m` names, as a response.
    fn held_by(&mut self, t: TemplateId, scope: ElemId, m: NodeId) -> Result<Option<Held>> {
        let p = Reader::new(self.dast, &self.settled).plan_ref(&mut self.ar, t, scope, m)?;
        if let Some((key, _)) = self.rd().input_named(&self.ar, t, p) {
            return Ok(Some(Held::Input(key)));
        }
        Ok(self.value_key(t, p).map(|key| Held::Value(key, p)))
    }

    /// The inputs a reference anywhere in the `<when>`s of `forms` names,
    /// in an attribute of an element in it too.
    fn inputs_in_whens(&mut self, t: TemplateId, forms: &[AwardForm]) -> Result<Vec<InputKey>> {
        let d = self.dast;
        let mut out = Vec::new();
        for form in forms {
            let Some((w, w_el)) = form.when else {
                continue;
            };
            // A copied when's references are read under the copy (ADR 0130).
            let copied = form.copied_when();
            // Whether `n` is in the body of a repeat or a choice, a
            // template of its own: a name only that body knows there (an
            // iteration's `valueName`) names no input of the when.
            let mut stack = vec![(w_el, w, false)];
            while let Some((n, scope, in_body)) = stack.pop() {
                let mut macros = Vec::new();
                for &c in d.children(n) {
                    match d.kind(c) {
                        NodeKind::Element => {
                            let at = self.settled.elem_at.get(&(t, c)).copied();
                            let body = in_body
                                || ComponentType::from_tag(d.str(c)).is_some_and(|ty| {
                                    matches!(
                                        ty.structure_kind(),
                                        Some(StructureKind::Repeat { .. })
                                    ) || ty.def().machinery == Some(Machinery::Choice)
                                });
                            stack.push((c, at.unwrap_or(scope), body));
                        }
                        NodeKind::Macro => macros.push(c),
                        _ => {}
                    }
                }
                for a in d.attrs(n) {
                    macros.extend(
                        d.attr_children(a)
                            .iter()
                            .copied()
                            .filter(|&k| d.kind(k) == NodeKind::Macro),
                    );
                }
                for m in macros {
                    let at = if copied { form.e } else { scope };
                    if in_body {
                        continue;
                    }
                    let p =
                        Reader::new(self.dast, &self.settled).plan_ref(&mut self.ar, t, at, m)?;
                    if let Some((key, _)) = self.rd().input_named(&self.ar, t, p) {
                        out.push(key);
                    }
                }
            }
        }
        Ok(out)
    }

    /// What each value tag in the `<when>`s of `forms` extends, outside a
    /// repeat's or a choice's body, in document order.
    fn extended_in_whens(&mut self, t: TemplateId, forms: &[AwardForm]) -> Result<Vec<RefId>> {
        let d = self.dast;
        let mut out = Vec::new();
        for form in forms {
            let Some((w, w_el)) = form.when.filter(|_| !form.copied_when()) else {
                continue;
            };
            let mut stack = vec![(w_el, w)];
            while let Some((n, scope)) = stack.pop() {
                if n != w_el
                    && let Some(a) = d.attr_peek(n, "extend").or_else(|| d.attr_peek(n, "copy"))
                    && let [m] = d.attr_children(a)
                    && d.kind(*m) == NodeKind::Macro
                {
                    out.push(Reader::new(self.dast, &self.settled).plan_ref(
                        &mut self.ar,
                        t,
                        scope,
                        *m,
                    )?);
                }
                for &c in d.children(n).iter().rev() {
                    let own_body = ComponentType::from_tag(d.str(c)).is_some_and(|ty| {
                        matches!(ty.structure_kind(), Some(StructureKind::Repeat { .. }))
                            || ty.def().machinery == Some(Machinery::Choice)
                    });
                    if d.kind(c) == NodeKind::Element && !own_body {
                        let at = self.settled.elem_at.get(&(t, c)).copied();
                        stack.push((c, at.unwrap_or(scope)));
                    }
                }
            }
        }
        Ok(out)
    }

    /// Record the award each award copy in answer `e` is made from, an
    /// award of the same template, followed through copies of copies
    /// ([`Settled::award_sources`], #3705).
    fn settle_award_sources(&mut self, t: TemplateId, e: ElemId) {
        for a in self.rd().elem_children(t, e) {
            let mut at = a;
            for _ in 0..8 {
                let row = &self.outlined(t).elems[at.index()];
                if !row.component_type.plays(Role::Award) {
                    break;
                }
                let Some(source) = row
                    .extend
                    .and_then(|p| self.rd().plan_elem_target(&self.ar, t, p))
                    .filter(|&s| {
                        s != at
                            && self.outlined(t).elems[s.index()]
                                .component_type
                                .plays(Role::Award)
                    })
                else {
                    break;
                };
                self.settled.award_sources.insert((t, at), source);
                at = source;
            }
        }
    }

    /// Whether an input is written in answer `e`, as planning finds it: a
    /// child, or in the content of one (`<p>Name: <textInput/></p>`).
    fn holds_an_input(&self, t: TemplateId, e: ElemId) -> bool {
        self.rd().elem_children(t, e).into_iter().any(|k| {
            let ty = self.outlined(t).elems[k.index()].component_type;
            ty.response().is_some()
                || !ty.plays(Role::Award)
                    && !self.rd().is_answer_value_child(t, k)
                    && (self.rd().inputs_inside(t, k)).is_some_and(|inside| !inside.is_empty())
        })
    }

    /// Add answer `e`'s synthetic children. Stops early where the answer's
    /// planner would refuse it.
    fn add_answer_children_of(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let d = self.dast;
        let el = self.outlined(t).elems[e.index()].written();
        // Its content written as values (ADR 0113) is never drawn.
        let values: Vec<Child> = self
            .rd()
            .answer_value_children(t, e)
            .into_iter()
            .map(Child::Elem)
            .collect();
        self.mark_values(t, &values);
        // An answer of `<choice>`s holds its input already (ADR 0088).
        if self.rd().elem_children(t, e).into_iter().any(|k| {
            self.outlined(t).elems[k.index()]
                .component_type
                .plays(Role::ImplicitChoiceInput)
                && self.outlined(t).elems[k.index()].written() == NodeId::NONE
        }) {
            self.hold_recorders(t, e, &mut Vec::new(), &mut Vec::new());
            return Ok(());
        }
        self.settle_award_sources(t, e);
        self.settle_answer_ref_kind(t, e, el);
        // Its inputs' kind (ANSWERS-1.3) is the typing stage's once outlining is
        // done; here, an answer with no `type` whose inputs written in it
        // are all `<textInput>`s is a text answer as it will be.
        // Its `forAnswer` inputs (ADR 0094) are none of them.
        let inputs_are_text = {
            let kinds: Vec<_> = self
                .rd()
                .elem_children(t, e)
                .into_iter()
                .filter_map(|k| self.outlined(t).elems[k.index()].component_type.response())
                .collect();
            !kinds.is_empty() && kinds.iter().all(|k| matches!(k, ResponseKind::Text(_)))
        };
        let text_answer = inputs_are_text || self.rd().answer_is_text(t, e, el)?;
        // An answer whose every award is a condition, which reads inputs
        // elsewhere, makes none whatever its type: it records what they
        // name, as any answer with no input does (ANSWERS-2.1).
        let conditions_alone = self.conditions_alone(t, e, el)?;
        // A boolean answer with no input of its own checks one it makes
        // (ADR 0077).
        if !conditions_alone && self.rd().answer_is_boolean(t, e, el) {
            let has_input = self.holds_an_input(t, e);
            if !has_input {
                self.add_implicit_input(t, e, Role::ImplicitBooleanInput);
            }
            for a in self.rd().elem_children(t, e) {
                if self.outlined(t).elems[a.index()]
                    .component_type
                    .plays(Role::Award)
                {
                    self.mark_award_values(t, a);
                }
            }
            self.hold_recorders(t, e, &mut Vec::new(), &mut Vec::new());
            return Ok(());
        }
        // A text answer with no input of its own types into one it makes
        // (ADR 0067).
        if text_answer && !conditions_alone {
            let has_input = self.holds_an_input(t, e);
            if !has_input {
                self.add_implicit_input(t, e, Role::ImplicitTextInput);
            }
            for a in self.rd().elem_children(t, e) {
                if self.outlined(t).elems[a.index()]
                    .component_type
                    .plays(Role::Award)
                {
                    self.mark_award_values(t, a);
                }
            }
            self.mark_text_reads(t, e)?;
            let mut forms = Vec::new();
            for a in self.rd().elem_children(t, e) {
                let row = &self.outlined(t).elems[a.index()];
                if row.component_type.plays(Role::Award)
                    && !self.made_by_reference(row.written())
                    && let Ok(form) = self.rd().award_form(&self.ar, t, a)
                {
                    forms.push(form);
                }
            }
            let (mut keys, mut values) = (Vec::new(), Vec::new());
            self.hold_named_in_content(t, e, &forms, &mut keys, &mut values)?;
            self.hold_recorders(t, e, &mut keys, &mut values);
            return Ok(());
        }
        let mut inputs = Vec::new();
        let mut choice_inputs = 0;
        let mut awards = Vec::new();
        let mut boxed_awards = false;
        let mut considered = Vec::new();
        let mut recorders = Vec::new();
        for k in self.rd().elem_children(t, e) {
            if self
                .rd()
                .is_presentation_child(self.outlined(t).elems[k.index()].written())
            {
                continue;
            }
            match self.outlined(t).elems[k.index()].component_type {
                // A choice input beside other inputs is one of them, a
                // response each (#4604); alone, the answer is a choice
                // answer, planned with no responses (below).
                ty if matches!(ty.response(), Some(ResponseKind::Index(_))) => {
                    choice_inputs += 1;
                    inputs.push(k);
                }
                ty if ty.response().is_some() => inputs.push(k),
                // One made with `extend` or `copyWithState` is an error
                // planning boxes in its place (ANSWERS-2.2): no award here.
                ty if ty.plays(Role::Award) => {
                    let node = self.outlined(t).elems[k.index()].written();
                    if self.made_by_reference(node) {
                        boxed_awards = true;
                    } else {
                        awards.push(k);
                    }
                }
                ty if ty.plays(Role::ConsiderAsResponses) => considered.push(k),
                // An input whose response is a value it records at a
                // submission (a `<parsons>`'s `valueToRecordOnSubmit`, its
                // solution order, #5244): a response of that value.
                ty if ty.records_on_submit() => recorders.push(k),
                // A child boxed as an error (an unknown tag, NAMES-1.1): the
                // error is at it, as at an award boxed for how it is made.
                ty if ty.plays(Role::Refused) => boxed_awards = true,
                // Content, or a group, holding inputs: the answer's (ANSWERS-1.2).
                // Content written as a value (ADR 0113).
                _ => match self.rd().inputs_inside(t, k) {
                    Some(inside) => inputs.extend(inside),
                    None if self.rd().is_answer_value_child(t, k) => {}
                    None => return Ok(()),
                },
            }
        }
        if choice_inputs > 0 && inputs.len() == choice_inputs {
            self.hold_recorders(t, e, &mut Vec::new(), &mut Vec::new());
            return Ok(());
        }
        // Those outside it naming it with `forAnswer`, first, in document
        // order, as its other `forAnswer` inputs are (ADR 0094).
        if let Some(outside) = self.settled.for_answer_recorders.get(&(t, e)) {
            recorders.splice(0..0, outside.iter().copied());
        }
        let mut forms = Vec::with_capacity(awards.len());
        for &a in &awards {
            // An award's content written as values (ADR 0113), read as
            // references to them.
            self.mark_award_values(t, a);
            forms.push(self.rd().award_form(&self.ar, t, a)?);
        }
        // A hand-graded answer with nothing to check types into an input
        // it makes, as one with content does (ADR 0098).
        // A `<when>` that is all its content, with no award, is its
        // condition, compared with no input it makes (#3667).
        let content = self.rd().answer_content(t, e, el);
        let lone_when = forms.is_empty() && self.rd().lone_when(t, e, &content).is_some();
        let needs_input = (!content.is_empty() && !lone_when)
            || awards.iter().any(|&a| !self.is_condition(t, a))
            // Only awards boxed for how they are made: the answer still has
            // the input planning gives an answer with nothing to check. Not
            // beside a `<parsons>`, its input (#5244).
            || (forms.is_empty()
                && recorders.is_empty()
                && (boxed_awards || self.rd().hand_graded(el)?));
        // Its `forAnswer` inputs (ADR 0094) are its inputs: a response
        // each, first, in document order; then its whens' references
        // only where an award's `referencesAreResponses` names them.
        let for_answer = self
            .settled
            .for_answer
            .get(&(t, e))
            .cloned()
            .unwrap_or_default();
        // Content beside an input written elsewhere with `forAnswer` is
        // compared with an input of the answer's own, which only a
        // `<considerAsResponses>` keeps it from adding (ANSWERS-1.3).
        if needs_input
            && d.attr(el, "response").is_none()
            && inputs.is_empty()
            && (for_answer.is_empty() || considered.is_empty())
        {
            self.add_implicit_input(t, e, Role::ImplicitInput);
        }
        let mut keys = Vec::new();
        for &(key, _) in &for_answer {
            let r = self.add_response(t, e);
            keys.push((key, r));
            self.settled
                .answer_responses
                .entry((t, e))
                .or_default()
                .push((key, r));
        }
        // What its awards' `referencesAreResponses` and its
        // `<considerAsResponses>` name (ADR 0098): an input, or a value
        // it records at submit.
        let mut also: Vec<InputKey> = Vec::new();
        let mut named: Vec<(ValueKey, RefId)> = Vec::new();
        // What a `<considerAsResponses>` holds, each where it is written.
        let mut held: Vec<(NodeId, Held)> = Vec::new();
        let mut names: Vec<(ElemId, NodeId)> = Vec::new();
        for form in &forms {
            if let Some(a) = form
                .attr_els()
                .into_iter()
                .find_map(|el| d.attr(el, "referencesAreResponses"))
            {
                names.extend(d.attr_children(a).iter().map(|&n| (form.e, n)));
            }
        }
        // A component written in an award's `<when>` with `isResponse`
        // (`<math extend="$mi" isResponse/>`) names what it is made from:
        // its extend's reference, else the references it holds (ADR 0098,
        // #2982); a `<list>` is one response, its list of values (#3668).
        // The types of the components written as responses, and whether a
        // conditional with no else, a select or a repeat is among them: then
        // their places are known only as the document runs (TYPES-2.3).
        let mut types: Vec<ComponentType> = Vec::new();
        let mut placeless = false;
        let mut list_responses: Vec<(ElemId, NodeId)> = Vec::new();
        let mut entry_lists: Vec<(ElemId, NodeId, ElemId)> = Vec::new();
        for form in &forms {
            let Some((_, w_el)) = form.when else {
                continue;
            };
            // The bare references its `referencesAreResponses` names, by
            // the names they write.
            let named_by_award: Vec<(NodeId, Vec<StrId>)> = form
                .attr_els()
                .into_iter()
                .find_map(|el| d.attr(el, "referencesAreResponses"))
                .map(|a| {
                    d.attr_children(a)
                        .iter()
                        .copied()
                        .filter(|&m| d.kind(m) == NodeKind::Macro && !d.macro_has_index(m))
                        .map(|m| (m, d.macro_path(m).to_vec()))
                        .collect()
                })
                .unwrap_or_default();
            let mut stack = vec![w_el];
            while let Some(n) = stack.pop() {
                if n != w_el
                    && let Some(each) = self.add_marked_iterations(t, e, n)
                {
                    types.extend(each);
                    placeless = true;
                    continue;
                }
                // A choice whose every branch holds one element marked
                // `isResponse`: one response, the value of the one shown
                // (#3715).
                if n != w_el
                    && let Some(x) = self.rd().value_elem(t, n)
                    && let Some(ones) = self.rd().ones_of_choice(t, x)
                    && ones.iter().all(|&(b, y)| {
                        let row = &self.outlined(b).elems[y.index()];
                        row.component_type.default_prop().is_some()
                            && row.written() != NodeId::NONE
                            && self.rd().marked_response(row.written())
                    })
                {
                    let (b, y) = ones[0];
                    types.push(self.outlined(b).elems[y.index()].component_type);
                    placeless |= d.str(n) == "select";
                    list_responses.push((x, n));
                    continue;
                }
                // What an element naming an iteration value holds reads
                // that value, no reference of the document's.
                let iterates = ["valueName", "indexName"]
                    .iter()
                    .any(|k| d.attr_peek(n, k).is_some());
                if !iterates {
                    for &c in d.children(n) {
                        if d.kind(c) == NodeKind::Element {
                            stack.push(c);
                        }
                    }
                }
                if n == w_el {
                    continue;
                }
                // A `<list>` holding alone a reference the award's
                // `referencesAreResponses` names (`<list>$r</list>`, a
                // repeat's points): the list is that response, one value
                // of its entries (#3668).
                if d.str(n) == "list"
                    && d.attr(n, "isResponse").is_none()
                    && let [m] = d
                        .children(n)
                        .iter()
                        .copied()
                        .filter(|&k| !(d.kind(k) == NodeKind::Text && d.str(k).trim().is_empty()))
                        .collect::<Vec<_>>()[..]
                    && d.kind(m) == NodeKind::Macro
                    && !d.macro_has_index(m)
                    && let Some(&(ra, _)) = named_by_award
                        .iter()
                        .find(|(_, path)| path[..] == *d.macro_path(m))
                    && let Some(x) = self.rd().value_elem(t, n)
                {
                    self.settled.responses_as_lists.insert(ra);
                    list_responses.push((x, n));
                    continue;
                }
                if !self.rd().marked_response(n) {
                    continue;
                }
                types.extend(ComponentType::from_tag(d.str(n)));
                // Of maths or numbers: one math holding the list. Of texts
                // written as references: one response of its entries
                // (#3668). Otherwise (a list of booleans, whose entries a
                // response's cells don't type) it names its references.
                if d.str(n) == "list"
                    && let Some(x) = self.rd().value_elem(t, n)
                {
                    use crate::components::EntryKind;
                    match self.outlined(t).elems[x.index()]
                        .component_type
                        .list_entry()
                    {
                        Some(EntryKind::Math | EntryKind::Number) => {
                            list_responses.push((x, n));
                            continue;
                        }
                        // Of booleans too, in boolean entries.
                        Some(EntryKind::Text | EntryKind::Boolean)
                            if d.children(n).iter().any(|&c| d.kind(c) == NodeKind::Macro)
                                && d.children(n).iter().all(|&c| {
                                    d.kind(c) == NodeKind::Macro || self.rd().is_blank(c)
                                }) =>
                        {
                            entry_lists.push((x, n, form.e));
                            continue;
                        }
                        _ => {}
                    }
                }
                // A `<collect isResponse>` of maths or numbers: what it
                // collects, one response of their values, counted as a
                // response per component (#3668).
                if d.str(n) == "collect"
                    && d.attr_peek(n, "componentType")
                        .and_then(|a| self.rd().attr_text(a))
                        .is_some_and(|ty| {
                            matches!(
                                ty.trim().to_ascii_lowercase().as_str(),
                                "math" | "number" | "integer"
                            )
                        })
                    && let Some(x) = self.rd().value_elem(t, n)
                    && self.outlined(t).elems[x.index()].component_type.gathers()
                {
                    list_responses.push((x, n));
                    self.settled
                        .collect_responses
                        .entry((t, e))
                        .or_default()
                        .push(x);
                    continue;
                }
                let from = match d.attr_peek(n, "extend") {
                    Some(e) => d.attr_children(e).to_vec(),
                    None => d.children(n).to_vec(),
                };
                // A value written with more than one reference, or with
                // none (`<math isResponse>$m+1</math>`), is the response
                // itself, not what it refers to (answer.designated-responses).
                let mut written = from.iter().filter(|&&k| !self.rd().is_blank(k));
                let one_reference = matches!(
                    (written.next(), written.next()),
                    (Some(&k), None) if d.kind(k) == NodeKind::Macro
                );
                if !one_reference
                    && matches!(d.str(n), "math" | "number" | "integer" | "text" | "boolean")
                    && let Some(x) = self.rd().value_elem(t, n)
                {
                    list_responses.push((x, n));
                    continue;
                }
                if let Some(&k) = from.iter().find(|&&k| d.kind(k) == NodeKind::Macro)
                    && let Some(x) = self.rd().value_elem(t, n)
                {
                    let name = self.outlined(t).elems[x.index()].name;
                    if one_reference && name != StrId::NONE {
                        self.settled.marked_names.insert(k, name);
                    }
                }
                names.extend(
                    from.into_iter()
                        .filter(|&k| d.kind(k) == NodeKind::Macro)
                        .map(|k| (form.e, k)),
                );
            }
        }
        // With an award's `referencesAreResponses`, the references it names
        // are the responses its whens read, and no other (ANSWERS-2.1).
        let selects = !names.is_empty() || !list_responses.is_empty() || !entry_lists.is_empty();
        // What a copy's source holds, read as the copy's, where the copy
        // is written: its references' scope and their place.
        let mut sources: Vec<ElemId> = Vec::new();
        let mut moved: crate::fx::HashMap<NodeId, NodeId> = Default::default();
        for &k in &considered {
            let node = self.outlined(t).elems[k.index()].written();
            // A copy (or an extend) holds its source's first, then its
            // own (COPIES-1.10, #4965).
            let source = self.considered_source(t, k);
            let mut kids = Vec::new();
            // Before its own: where its first child is written (a node
            // is numbered after its children), else where it is.
            let first = d.children(node).first().copied().unwrap_or(node);
            if let Some(rx) = source {
                let rnode = self.outlined(t).elems[rx.index()].written();
                for &n in d.children(rnode) {
                    names.push((rx, n));
                    moved.insert(n, first);
                }
                sources.push(rx);
                // Its components that are one value each; a repeat or a
                // conditional in it stays its own answer's.
                kids.extend(self.rd().elem_children(t, rx).into_iter().filter(|x| {
                    !matches!(
                        self.outlined(t).elems[x.index()].body,
                        Body::Repeat { .. } | Body::Choice(_)
                    )
                }));
            }
            names.extend(d.children(node).iter().map(|&n| (k, n)));
            let from_source = kids.len();
            kids.extend(self.rd().elem_children(t, k));
            // A component written in it (`<subsetOfReals>[2,3)</subsetOfReals>`)
            // is a response of its value, as a reference to it would be
            // (#3680). A structure (a repeat, a group) is not one value.
            for (i, x) in kids.into_iter().enumerate() {
                // Where it is held: a source's where the copy's own begin.
                let at = (i < from_source).then_some(first);
                let el = &self.outlined(t).elems[x.index()];
                // A `<repeat>` written in it: each reference its body makes
                // is a response of its own, a response per iteration
                // (#3680), made once in the body template.
                if let Body::Repeat { template: tb } = el.body
                    && el.written() != NodeId::NONE
                    && matches!(
                        el.component_type.structure_kind(),
                        Some(StructureKind::Repeat { .. })
                    )
                {
                    let made = self
                        .settled
                        .considered_repeats
                        .get(&(t, e))
                        .is_some_and(|v| v.iter().any(|&(y, _, _)| y == x));
                    if made {
                        continue;
                    }
                    let mut refs = Vec::new();
                    for &n in d.children(el.written()) {
                        let p = match d.kind(n) {
                            NodeKind::Macro => Reader::new(self.dast, &self.settled).plan_ref(
                                &mut self.ar,
                                tb,
                                ROOT_SCOPE,
                                n,
                            )?,
                            // A component of one value: a response of it, as
                            // one written there with no repeat is (#3412).
                            NodeKind::Element => {
                                let Some(y) = self.rd().one_value_elem(tb, n) else {
                                    continue;
                                };
                                self.ar.push_ref(RefPlan::made(
                                    0,
                                    vec![Step::Elem(y)],
                                    None,
                                    RefDisplay::Spelled(
                                        format!("(each iteration's <{}>, a response)", d.str(n))
                                            .into(),
                                    ),
                                ))
                            }
                            _ => continue,
                        };
                        let r = self
                            .push_elem(
                                tb,
                                NodeId::NONE,
                                Role::Response.ty(),
                                StrId::NONE,
                                ROOT_SCOPE,
                            )
                            .expect("unnamed");
                        self.outlined_mut(tb).children.push(Child::Elem(r));
                        refs.push((p, r));
                    }
                    self.settled
                        .considered_repeats
                        .entry((t, e))
                        .or_default()
                        .push((x, tb, refs));
                    continue;
                }
                // A `<conditionalContent>` written in it, its cases one
                // element each of one type: a response of the shown one's
                // value (#3680); cases of several types are an error at it
                // (CHOICES-1.5).
                // A list made around what is written there: at that.
                let written = d.shown_list_item(el.written()).unwrap_or(el.written());
                let node = at.unwrap_or(written);
                if let Body::Choice(cid) = el.body
                    && node != NodeId::NONE
                    && self.settled.choices[cid.index()].reactive
                {
                    if let Some((_, no_else)) = self.rd().cases_of_ones(t, x) {
                        let b = self.settled.choices[cid.index()].branches[0];
                        let case_ty = self
                            .rd()
                            .one_elem(b)
                            .map(|one| self.outlined(b).elems[one.index()].component_type);
                        types.extend(case_ty);
                        placeless |= no_else;
                        // With no else, the shown case's value, the
                        // missing value while none is: read by its default
                        // prop, as a value, never the case whole (#3668).
                        let prop = case_ty
                            .filter(|_| no_else)
                            .and_then(|ty| Some(RefProp::of(ty, ty.default_sel()?)));
                        let p = self.ar.push_ref(RefPlan::made(
                            0,
                            vec![Step::Elem(x), Step::Iface(cid, Box::new([]))],
                            prop,
                            RefDisplay::Spelled(
                                "(the <conditionalContent> it considers a response)".into(),
                            ),
                        ));
                        if let Some(key) = self.value_key(t, p) {
                            held.push((node, Held::Value(key, p)));
                        }
                    } else if let Some(kinds) = self.rd().case_types(t, x)
                        && !self.tables[t.index()].is_box(e)
                    {
                        // The error is the conditional's, marked where it
                        // is written; the answer, which shows no error of
                        // a child's, is the box (DIAGNOSTICS-2.5).
                        let mark = el.written();
                        self.boxes.box_in_place(
                            &self.settled.templates,
                            &mut self.tables,
                            t,
                            e,
                            Error::ResponseTypesInCases { kinds, mark },
                        );
                    }
                    continue;
                }
                // One with no value that says what an answer records of
                // it (a polygon's `responseText`, #3680).
                let response_text = el.component_type.prop_index("responseText");
                let polygon = response_text.is_some();
                if el.written() == NodeId::NONE
                    || el.component_type.structure_kind().is_some()
                    || (el.component_type.default_prop().is_none()
                        && !el.component_type.shows_equation()
                        && !polygon)
                {
                    continue;
                }
                types.push(el.component_type);
                let tag = d.str(el.written()).to_string();
                let p = self.ar.push_ref(RefPlan::made(
                    0,
                    vec![Step::Elem(x)],
                    response_text.map(|at| {
                        RefProp::of(
                            el.component_type,
                            crate::components::PropSel::At(crate::components::PropAt::Position(at)),
                        )
                    }),
                    RefDisplay::Spelled(format!("(the <{tag}> it considers a response)").into()),
                ));
                if let Some(key) = (self.rd().considered_key(&self.ar, t, p))
                    .or_else(|| self.rd().entries_key(&self.ar, t, p))
                {
                    held.push((node, Held::Value(key, p)));
                }
            }
        }
        for &x in &recorders {
            held.extend(self.held_recorder(t, x));
        }
        if placeless && types.iter().any(|&ty| ty != types[0]) {
            self.settled.undecided_responses.insert((t, e), ());
        }
        let considering = |scope: &ElemId| considered.contains(scope) || sources.contains(scope);
        // Whether a when reads, or a `<considerAsResponses>` names, an input
        // in an iteration of a `<repeat>`.
        let mut iteration_read = false;
        for &(scope, n) in &names {
            if d.kind(n) != NodeKind::Macro {
                continue;
            }
            let rd = Reader::new(self.dast, &self.settled);
            let p = rd.plan_ref(&mut self.ar, t, scope, n)?;
            let p = rd.through_groups_of_one(&mut self.ar, t, p)?;
            let at = moved.get(&n).copied().unwrap_or(n);
            if let Some((key, _)) = self.rd().input_named(&self.ar, t, p) {
                if let Some(&name) = self.settled.marked_names.get(&n) {
                    self.settled.marked_inputs.insert((t, e, key), name);
                }
                if considering(&scope) {
                    held.push((at, Held::Input(key)));
                } else {
                    also.push(key);
                }
                continue;
            }
            // A repeat of the answer's own, named whole: each input in it is
            // a response of its own, one per iteration (ANSWERS-1.2, #3412);
            // so is one by its iteration, whether or not a when reads it.
            if considering(&scope) {
                let inputs = self.rd().iteration_inputs(&self.ar, t, e, p);
                if !inputs.is_empty() {
                    for (tb, x) in inputs {
                        self.add_iteration_response(tb, x, (t, e));
                    }
                    iteration_read = true;
                    continue;
                }
            }
            // A `<conditionalContent>` named, its cases one element each
            // of one type: the shown one's value (#3680).
            let p = if considering(&scope) {
                Reader::new(self.dast, &self.settled).through_cases_of_ones(&mut self.ar, t, p)
            } else {
                p
            };
            // A list of texts or booleans one response holding it, entry by
            // entry, as a list of maths is (answer.consider-as-responses,
            // #3412).
            let key = if considering(&scope) {
                (self.rd().considered_key(&self.ar, t, p))
                    .or_else(|| self.rd().entries_key(&self.ar, t, p))
            } else {
                // A list one response holding it, as a considered one is
                // (ANSWERS-1.2, #5323).
                (self.value_key(t, p))
                    .or_else(|| self.rd().considered_key(&self.ar, t, p))
                    .or_else(|| self.rd().entries_key(&self.ar, t, p))
            };
            if let Some(key) = key {
                if considering(&scope) {
                    held.push((at, Held::Value(key, p)));
                } else {
                    named.push((key, p));
                }
            }
        }
        // The references its whens read, each planned once.
        let mut reads: Vec<(WhenRef, RefId)> = Vec::new();
        for form in &forms {
            let Some((_, w_el)) = form.when else {
                continue;
            };
            if self.rd().refuse_when_elements(t, w_el).is_err() {
                return Ok(());
            }
            let Ok(macros) = form.when_macros(&self.rd(), t) else {
                return Ok(());
            };
            for (m, scope) in macros {
                let p =
                    Reader::new(self.dast, &self.settled).plan_ref(&mut self.ar, t, scope, m)?;
                self.settled.when_refs.insert((t, scope, m), p);
                let p = Reader::new(self.dast, &self.settled).through_groups_of_one(
                    &mut self.ar,
                    t,
                    p,
                )?;
                // An input in an iteration of a `<repeat>` in the answer:
                // that iteration's response (ANSWERS-1.2).
                if let Some((tb, x)) = self.rd().iteration_input(&self.ar, t, e, p) {
                    let r = self.add_iteration_response(tb, x, (t, e));
                    self.settled.submitted.insert((t, scope, m), r);
                    iteration_read = true;
                    continue;
                }
                reads.push(((t, scope, m), p));
            }
        }
        // With an input of its own (written in it, in a `<repeat>` in it,
        // or made for it) or a `<considerAsResponses>`, an input elsewhere
        // that its whens read is no response, but where `forAnswer` or an
        // award names it one (ANSWERS-1.2, ANSWERS-2.1): the whens read
        // its value, and the credit is recorded at the submission.
        let has_own = needs_input
            || !inputs.is_empty()
            || !considered.is_empty()
            || !recorders.is_empty()
            || iteration_read
            || self.rd().elem_children(t, e).into_iter().any(|k| {
                let Body::Repeat { template: tb } = self.outlined(t).elems[k.index()].body else {
                    return false;
                };
                self.outlined(tb).elems.iter().any(|el| {
                    el.written() != NodeId::NONE && el.component_type.response().is_some()
                })
            });
        // With no input of its own and no response named, every value its
        // whens read is one, beside an input elsewhere they read too
        // (ANSWERS-2.1).
        let any_response = selects
            || !inputs.is_empty()
            || !recorders.is_empty()
            || iteration_read
            || !for_answer.is_empty()
            || d.attr_peek(el, "response").is_some()
            || !names.is_empty();
        let beside_input = reads
            .iter()
            .any(|&(_, p)| self.rd().input_named(&self.ar, t, p).is_some());
        let mut values: Vec<(ValueKey, ElemId)> = Vec::new();
        // An input written in it is a response beside what it considers,
        // or a `<parsons>` in it records (#5244),
        // whether its awards name it or not (ANSWERS-1.2).
        if !(considered.is_empty() && recorders.is_empty()) {
            for &k in &inputs {
                let row = &self.outlined(t).elems[k.index()];
                if row.written() != NodeId::NONE && row.component_type.response().is_some() {
                    held.push((row.written(), Held::Input((0, k))));
                }
            }
        }
        // What is written before the awards is a response before what they
        // read, in the order written.
        held.order_by_key(|&(at, _)| at.index());
        let awards = (forms.iter())
            .map(|f| self.outlined(t).elems[f.e.index()].written())
            .filter(|&n| n != NodeId::NONE)
            .map(|n| n.index())
            .min();
        let after = held.split_off(
            (held.iter())
                .position(|(at, _)| awards.is_some_and(|first| at.index() > first))
                .unwrap_or(held.len()),
        );
        for (_, one) in std::mem::replace(&mut held, after) {
            self.hold_response(t, e, one, &mut keys, &mut values);
        }
        for (m, p) in reads {
            let (_, scope, m) = m;
            if let Some((key, _)) = self.rd().input_named(&self.ar, t, p) {
                let r = match keys.iter().find(|(k, _)| *k == key) {
                    Some(&(_, r)) => r,
                    // With responses of its own or `forAnswer` inputs, a
                    // reference is a response only where it is to one of
                    // its own inputs or is named so.
                    None if (selects || has_own || !for_answer.is_empty())
                        && !(key.0 == 0 && inputs.contains(&key.1))
                        && !also.contains(&key)
                        && !held
                            .iter()
                            .any(|(_, h)| matches!(h, Held::Input(k) if *k == key)) =>
                    {
                        continue;
                    }
                    None => {
                        let r = self.add_response(t, e);
                        keys.push((key, r));
                        self.settled
                            .answer_responses
                            .entry((t, e))
                            .or_default()
                            .push((key, r));
                        r
                    }
                };
                // The `$mi` stands for the submitted copy, from here on.
                self.settled.submitted.insert((t, scope, m), r);
                continue;
            }
            let key = match self.value_key(t, p) {
                Some(key) => key,
                // A list is one response holding it (ANSWERS-2.1). The when
                // reads it as it is, and the credit is the submission's.
                None if !any_response => {
                    // A conditional's: the shown case's value (#3680).
                    let p = Reader::new(self.dast, &self.settled).through_cases_of_ones(
                        &mut self.ar,
                        t,
                        p,
                    );
                    let key = (self.rd().considered_key(&self.ar, t, p))
                        .or_else(|| self.rd().entries_key(&self.ar, t, p));
                    if let Some(key) = key
                        && !values.iter().any(|(k, _)| *k == key)
                    {
                        let r = self.add_value_response(t, e, p);
                        values.push((key, r));
                    }
                    continue;
                }
                // A list `referencesAreResponses` names: one response
                // holding it (ANSWERS-1.2, #5323).
                None => {
                    let key = (self.rd().considered_key(&self.ar, t, p))
                        .or_else(|| self.rd().entries_key(&self.ar, t, p));
                    if let Some(key) = key
                        && named.iter().any(|(k, _)| *k == key)
                        && !values.iter().any(|(k, _)| *k == key)
                    {
                        let r = self.add_value_response(t, e, p);
                        values.push((key, r));
                    }
                    continue;
                }
            };
            if any_response
                && !named.iter().any(|(k, _)| *k == key)
                && !values.iter().any(|(k, _)| *k == key)
                && !(held.iter()).any(|(_, h)| matches!(h, Held::Value(k, _) if *k == key))
            {
                continue;
            }
            let r = match values.iter().find(|(k, _)| *k == key) {
                Some(&(_, r)) => r,
                None => {
                    let r = self.add_value_response(t, e, p);
                    values.push((key, r));
                    r
                }
            };
            // Beside an input elsewhere the when reads it as it is, with its
            // source's settings (`unordered`): the credit is the
            // submission's.
            if beside_input && !any_response {
                continue;
            }
            // The `$P` stands for the submitted copy of its value.
            self.settled.submitted.insert((t, scope, m), r);
            self.settled.value_reads.insert((t, scope, m));
        }
        // A tag in a when made from an input or a value (`<math
        // extend="$m"/>`) reads it as a reference would (ANSWERS-2.1).
        if !any_response {
            for p in self.extended_in_whens(t, &forms)? {
                let input = self.rd().input_named(&self.ar, t, p);
                let one = match input {
                    Some((key, _)) => Some(Held::Input(key)),
                    None => (self.rd().considered_key(&self.ar, t, p)).map(|k| Held::Value(k, p)),
                };
                if let Some(one) = one {
                    self.hold_response(t, e, one, &mut keys, &mut values);
                }
            }
        }
        // The condition of a group an award names (`<award>$g</award>`)
        // reads its values live: each is a response all the same.
        if !any_response {
            for form in forms.iter().filter(|f| f.when.is_none()) {
                let rd = Reader::new(self.dast, &self.settled);
                let Some(w) = rd.content_group_when(&mut self.ar, t, form.e, &form.nodes) else {
                    continue;
                };
                let macros = rd.when_macros(t, w, self.outlined(t).elems[w.index()].written());
                for (m, scope) in macros {
                    if let Some(one) = self.held_by(t, scope, m)? {
                        self.hold_response(t, e, one, &mut keys, &mut values);
                    }
                }
            }
        }
        // An input `<considerAsResponses>` names is a response all the
        // same, after those its whens read; so is one `referencesAreResponses`
        // names that a when reads through an attribute (a `<math
        // extend="$mi">` in it, #3679). One no reference in a when names is
        // none (ANSWERS-2.1, #3705).
        let in_whens = self.inputs_in_whens(t, &forms)?;
        for key in also {
            if in_whens.contains(&key) {
                self.hold_response(t, e, Held::Input(key), &mut keys, &mut values);
            }
        }
        self.hold_named_in_content(t, e, &forms, &mut keys, &mut values)?;
        // Each `<list isResponse>` in a when, one response of its values.
        // In document order, as `considered_key`'s and the inputs are.
        list_responses.order_by_key(|&(_, n)| n.index());
        for (x, n) in list_responses {
            let p = Reader::new(self.dast, &self.settled).plan_value_elem(&mut self.ar, x, n);
            let p = Reader::new(self.dast, &self.settled).through_cases_of_ones(&mut self.ar, t, p);
            self.add_value_response(t, e, p);
        }
        // Each `<list isResponse>` of texts written as references, one
        // response of its entries, one reference each.
        for (x, n, scope) in entry_lists {
            let p = Reader::new(self.dast, &self.settled).plan_value_elem(&mut self.ar, x, n);
            let mut items = Vec::new();
            for &c in d.children(n) {
                if d.kind(c) == NodeKind::Macro {
                    items.push(Reader::new(self.dast, &self.settled).plan_ref(
                        &mut self.ar,
                        t,
                        scope,
                        c,
                    )?);
                }
            }
            let r = self.add_value_response(t, e, p);
            self.settled.entry_responses.insert((t, r), items);
        }
        // A reference through an index that no when reads is no response
        // (ANSWERS-2.1, #3679), but where `<considerAsResponses>` names it:
        // an entry of a list there is one, missing past the list's end
        // (#3680).
        for (key, p) in named {
            if !matches!(key, ValueKey::Path(_)) {
                self.hold_response(t, e, Held::Value(key, p), &mut keys, &mut values);
            }
        }
        for (_, one) in held {
            self.hold_response(t, e, one, &mut keys, &mut values);
        }
        Ok(())
    }

    /// Whether the award at `node` is made with `extend` or
    /// `copyWithState`, an error planning boxes in its place (ANSWERS-2.2).
    fn made_by_reference(&self, node: NodeId) -> bool {
        let d = self.dast;
        node != NodeId::NONE
            && d.attrs(node).any(|a| {
                let name = d.attr_name(a);
                name.eq_ignore_ascii_case("extend") || name.eq_ignore_ascii_case("copyWithState")
            })
    }

    /// Whether answer `e`, written as `el`, holds nothing an input of its
    /// own would be compared with, and no input: awards, each a condition
    /// (`<when>`), or one `<when>` that is all its content (#3667).
    fn conditions_alone(&mut self, t: TemplateId, e: ElemId, el: NodeId) -> Result<bool> {
        if self.dast.attr(el, "response").is_some() {
            return Ok(false);
        }
        // A `<parsons>`, in it or naming it, is its input (#5244).
        let recorded = self.rd().has_for_answer_recorder(t, e)
            || self.rd().elem_children(t, e).into_iter().any(|k| {
                self.outlined(t).elems[k.index()]
                    .component_type
                    .records_on_submit()
            });
        if !recorded && self.rd().hand_graded(el)? {
            return Ok(false);
        }
        let (mut awards, mut whens) = (0, Vec::new());
        for k in self.rd().elem_children(t, e) {
            let row = &self.outlined(t).elems[k.index()];
            let (node, ty) = (row.written(), row.component_type);
            if self.rd().is_presentation_child(node) {
                continue;
            }
            if ty.plays(Role::When) {
                whens.push(node);
            } else if ty.records_on_submit() {
                // Read by no content, only a `<when>`.
            } else if node != NodeId::NONE
                && ty.plays(Role::Award)
                && !self.made_by_reference(node)
                && self.is_condition(t, k)
            {
                awards += 1;
            } else if self.rd().inputs_in_cases(t, k) == Some(true) {
                // Its input is in a case, which only a `<when>` reads.
            } else {
                return Ok(false);
            }
        }
        let content = self.rd().answer_content(t, e, el);
        let no_more = |&n: &NodeId| self.rd().is_blank(n) || whens.contains(&n);
        // One holding nothing has no input either: it earns nothing.
        Ok(content.iter().all(no_more) && (awards == 0 || whens.is_empty()) && whens.len() <= 1)
    }

    /// Whether award `a` is a condition: a `<when>`, its own or a group's
    /// that is all its content names (#5091).
    fn is_condition(&mut self, t: TemplateId, a: ElemId) -> bool {
        let rd = Reader::new(self.dast, &self.settled);
        rd.award_form(&self.ar, t, a).is_ok_and(|form| {
            form.when.is_some()
                || rd
                    .content_group_when(&mut self.ar, t, a, &form.nodes)
                    .is_some()
        })
    }

    /// Make a response of answer `e` for `one`, unless it has one already.
    fn hold_response(
        &mut self,
        t: TemplateId,
        e: ElemId,
        one: Held,
        keys: &mut Vec<(InputKey, ElemId)>,
        values: &mut Vec<(ValueKey, ElemId)>,
    ) {
        match one {
            Held::Input(key) => {
                if keys.iter().any(|(k, _)| *k == key) {
                    return;
                }
                let r = self.add_response(t, e);
                keys.push((key, r));
                self.settled
                    .answer_responses
                    .entry((t, e))
                    .or_default()
                    .push((key, r));
            }
            Held::Value(key, p) => {
                if values.iter().any(|(k, _)| *k == key) {
                    return;
                }
                let r = self.add_value_response(t, e, p);
                values.push((key, r));
            }
        }
    }

    /// Each reference in text answer `e`'s whens that names its
    /// `<textInput>` stands for the answer's submitted text, so its credit
    /// changes only on submit (ADR 0067, ADR 0076 step 6).
    fn mark_text_reads(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let inputs: Vec<ElemId> = self
            .rd()
            .elem_children(t, e)
            .into_iter()
            .filter(|&k| {
                matches!(
                    self.outlined(t).elems[k.index()].component_type.response(),
                    Some(ResponseKind::Text(_))
                )
            })
            .collect();
        let awards: Vec<ElemId> = self
            .rd()
            .elem_children(t, e)
            .into_iter()
            .filter(|&k| {
                self.outlined(t).elems[k.index()]
                    .component_type
                    .plays(Role::Award)
            })
            .collect();
        let mut whens = Vec::new();
        if awards.is_empty() {
            // A `<when>` that is all it holds reads as an award's does.
            let el = self.outlined(t).elems[e.index()].written();
            let content = self.rd().answer_content(t, e, el);
            if let Some((w, w_el)) = self.rd().lone_when(t, e, &content) {
                whens.push(self.rd().when_macros(t, w, w_el));
            }
        }
        for a in awards {
            let form = self.rd().award_form(&self.ar, t, a)?;
            whens.push(form.when_macros(&self.rd(), t)?);
        }
        for macros in whens {
            for (m, scope) in macros {
                let p =
                    Reader::new(self.dast, &self.settled).plan_ref(&mut self.ar, t, scope, m)?;
                let r = &self.ar.refs[p.index()];
                if r.prop.is_none()
                    && r.entries.is_empty()
                    && let Some((rt, x)) = self.rd().static_target(&self.ar, t, p)
                    && rt == t
                    && inputs.contains(&x)
                {
                    self.settled.text_reads.insert((t, scope, m), e);
                }
            }
        }
        Ok(())
    }

    /// Record what the references among answer `e`'s content, and its
    /// awards' content, give when they agree on a text or a boolean, the
    /// answer giving no `type` and holding no input: its typed content
    /// decides its type (ANSWERS-1.3), `<answer>$t</answer>` a text answer.
    fn settle_answer_ref_kind(&mut self, t: TemplateId, e: ElemId, el: NodeId) {
        if self.rd().written_answer_type(el).is_some() {
            return;
        }
        let kids = self.rd().elem_children(t, e);
        let row = |k: ElemId| self.outlined(t).elems[k.index()].clone();
        if kids.iter().any(|&k| {
            row(k).written() != NodeId::NONE && row(k).component_type.response().is_some()
        }) {
            return;
        }
        let d = self.dast;
        let scope = self.outlined(t).elems[e.index()].name_scope;
        let mut macros: Vec<(NodeId, ElemId)> = d
            .children(el)
            .iter()
            .filter(|&&n| d.kind(n) == NodeKind::Macro)
            .map(|&n| (n, scope))
            .collect();
        for &a in &kids {
            let a_row = row(a);
            if a_row.written() == NodeId::NONE
                || !a_row.component_type.plays(Role::Award)
                || !self.rd().elem_children(t, a).is_empty()
            {
                continue;
            }
            macros.extend(
                d.children(a_row.written())
                    .iter()
                    .filter(|&&n| d.kind(n) == NodeKind::Macro)
                    .map(|&n| (n, a_row.name_scope)),
            );
        }
        let mut kind = None;
        for (m, scope) in macros {
            // A select picking several, read as its picks (#3668): planned
            // there, never as one value.
            if Reader::new(self.dast, &self.settled)
                .select_picks(&mut self.ar, t, scope, m)
                .is_some()
            {
                return;
            }
            let Ok(p) =
                Reader::new(self.dast, &self.settled).plan_ref_naming(&mut self.ar, t, scope, m)
            else {
                return;
            };
            // A bare reference to notation (an `<me>`) is the math it
            // writes as content, not its text (#3666).
            if self.ar.refs[p.index()].prop.is_none()
                && self
                    .rd()
                    .static_target(&self.ar, t, p)
                    .is_some_and(|(rt, x)| {
                        crate::compile::read::shows_notation(
                            self.outlined(rt).elems[x.index()].component_type,
                        )
                    })
            {
                return;
            }
            let Some(k) = self.rd().ref_value_kind(&self.ar, t, p) else {
                return;
            };
            if !matches!(k, ValueKind::Text | ValueKind::Boolean) || kind.is_some_and(|x| x != k) {
                return;
            }
            kind = Some(k);
        }
        if let Some(k) = kind {
            self.settled.answer_ref_kind.insert((t, e), k);
        }
    }

    /// The responses repeat `n`, written in a `<when>` of answer `e`, makes:
    /// a `<repeat isResponse>`, each element its body holds, and any other
    /// repeat, each marked `isResponse` in its body. Each is a response per
    /// iteration, made once in the body template, as a repeat a
    /// `<considerAsResponses>` holds makes them (#3680, #3715). Their types,
    /// None where `n` is no repeat that marks any.
    fn add_marked_iterations(
        &mut self,
        t: TemplateId,
        e: ElemId,
        n: NodeId,
    ) -> Option<Vec<ComponentType>> {
        let x = self.rd().value_elem(t, n)?;
        let row = &self.outlined(t).elems[x.index()];
        let Body::Repeat { template: tb } = row.body else {
            return None;
        };
        if !matches!(
            row.component_type.structure_kind(),
            Some(StructureKind::Repeat { .. })
        ) {
            return None;
        }
        let body: Vec<ElemId> = self
            .outlined(tb)
            .children
            .iter()
            .filter_map(|c| match c {
                Child::Elem(y) => Some(*y),
                _ => None,
            })
            .collect();
        let d = self.dast;
        let whole = self.rd().marked_response(n);
        let mut marked: Vec<ElemId> = Vec::new();
        for y in body {
            let row = &self.outlined(tb).elems[y.index()];
            let (node, valued) = (row.written(), row.component_type.default_prop().is_some());
            if node == NodeId::NONE {
                continue;
            }
            if whole || self.rd().marked_response(node) {
                if valued {
                    marked.push(y);
                }
                continue;
            }
            // One written further inside (`<math>$v+<math isResponse>$mi</math></math>`).
            let mut inside: Vec<NodeId> = d.children(node).iter().rev().copied().collect();
            while let Some(k) = inside.pop() {
                if d.kind(k) != NodeKind::Element {
                    continue;
                }
                if self.rd().marked_response(k)
                    && let Some(z) = self.rd().value_elem(tb, k)
                {
                    marked.push(z);
                    continue;
                }
                inside.extend(d.children(k).iter().rev());
            }
        }
        let types: Vec<ComponentType> = (marked.iter())
            .map(|&y| self.outlined(tb).elems[y.index()].component_type)
            .collect();
        if marked.is_empty() && !whole {
            return None;
        }
        let made = self
            .settled
            .considered_repeats
            .get(&(t, e))
            .is_some_and(|v| v.iter().any(|&(y, _, _)| y == x));
        if made {
            return Some(types);
        }
        let mut refs = Vec::new();
        for y in marked {
            let tag = self.outlined(tb).elems[y.index()].component_type.tag();
            let p = self.ar.push_ref(RefPlan::made(
                0,
                vec![Step::Elem(y)],
                None,
                RefDisplay::Spelled(format!("(each iteration's <{tag}>, a response)").into()),
            ));
            let r = self
                .push_elem(
                    tb,
                    NodeId::NONE,
                    Role::Response.ty(),
                    StrId::NONE,
                    ROOT_SCOPE,
                )
                .expect("unnamed");
            self.outlined_mut(tb).children.push(Child::Elem(r));
            refs.push((p, r));
        }
        self.settled
            .considered_repeats
            .entry((t, e))
            .or_default()
            .push((x, tb, refs));
        Some(types)
    }

    /// The `<considerAsResponses>` that `<considerAsResponses>` `k` of
    /// template `t` copies or extends, in the same template: its
    /// references and components are the copy's, before its own.
    fn considered_source(&self, t: TemplateId, k: ElemId) -> Option<ElemId> {
        let p = self.outlined(t).elems[k.index()].extend?;
        let (rt, rx) = self.rd().static_target(&self.ar, t, p)?;
        let ty = self.outlined(rt).elems[rx.index()].component_type;
        (rt == t && rx != k && ty.plays(Role::ConsiderAsResponses)).then_some(rx)
    }

    /// What tells apart the values an answer records (ADR 0098).
    fn value_key(&self, t: TemplateId, p: RefId) -> Option<ValueKey> {
        self.rd().value_key(&self.ar, t, p)
    }

    /// Add a `response` child to answer `e` for the value reference `p`
    /// reads (ADR 0098).
    fn add_value_response(&mut self, t: TemplateId, e: ElemId, p: RefId) -> ElemId {
        let r = self.add_response(t, e);
        self.settled
            .value_responses
            .entry((t, e))
            .or_default()
            .push((p, r));
        r
    }

    /// The response for input `x` of `<repeat>` body template `tb` inside
    /// answer `owner`, made once: an element of that template, so each
    /// iteration has its own (ANSWERS-1.2).
    fn add_iteration_response(
        &mut self,
        tb: TemplateId,
        x: ElemId,
        owner: (TemplateId, ElemId),
    ) -> ElemId {
        if let Some(&(r, _)) = self.settled.iteration_responses.get(&(tb, x)) {
            return r;
        }
        let r = self
            .push_elem(
                tb,
                NodeId::NONE,
                Role::Response.ty(),
                StrId::NONE,
                ROOT_SCOPE,
            )
            .expect("unnamed");
        self.outlined_mut(tb).children.push(Child::Elem(r));
        self.settled.iteration_responses.insert((tb, x), (r, owner));
        r
    }

    /// Add a `response` child to answer `e`.
    fn add_response(&mut self, t: TemplateId, e: ElemId) -> ElemId {
        let r = self
            .push_elem(t, NodeId::NONE, Role::Response.ty(), StrId::NONE, e)
            .expect("unnamed");
        self.outlined_mut(t).elems[e.index()]
            .children
            .push(Child::Elem(r));
        r
    }

    /// The children of answer `e` (at `el`) whose content is the
    /// `<choice>`s `choices` alone (ADR 0088): its presentation children,
    /// then the `<choiceInput>` the choices are sugar for, made here with
    /// no source of its own and the choices as its children, which the
    /// answer plans from its own attributes (`shuffleOrder`,
    /// `preserveLastChoice`), as the current core wraps them.
    pub(super) fn add_answer_choice_input(
        &mut self,
        t: TemplateId,
        e: ElemId,
        el: NodeId,
        choices: &[NodeId],
    ) -> Vec<Child> {
        let d = self.dast;
        let ci = self
            .push_elem(
                t,
                NodeId::NONE,
                Role::ImplicitChoiceInput.ty(),
                StrId::NONE,
                e,
            )
            .expect("unnamed");
        let mut kids = Vec::new();
        for &n in d.children(el) {
            if self.rd().is_presentation_child(n) {
                kids.push(Child::Elem(self.add_elem(t, n, e)));
            }
        }
        let options = choices
            .iter()
            .map(|&n| Child::Elem(self.add_elem(t, n, ci)))
            .collect();
        self.outlined_mut(t).elems[ci.index()].children = options;
        kids.push(Child::Elem(ci));
        kids
    }

    /// Add the input DoenetML sugars into an answer that names none (the
    /// type playing `role`: a `<mathInput>`, or a text answer's
    /// `<textInput>`): an unbound input, first among the answer's children.
    /// For answer `ne` of template `t`, a row of a repeat rebuilt for an
    /// extend, linked to its counterpart (`Clones::linked`): a clone of
    /// each input its counterpart made (an implicit input), reached by the
    /// same path as the answer, ending at the input. It is the same input
    /// again, so the clone shows and types into the input it shares
    /// (#3015, CORE-REQUESTS row 75). Each response its counterpart keeps
    /// is linked too, so submitting the clone submits what its counterpart
    /// records.
    fn link_rebuilt_answer_children(&mut self, t: TemplateId, ne: ElemId) {
        let Some(&(ft, a)) = self.work.clones.linked.get(&(t, ne)) else {
            return;
        };
        let Some(link) = self.outlined(t).elems[ne.index()].extend else {
            return;
        };
        let made: Vec<ElemId> = self.outlined(ft).elems[a.index()]
            .children
            .iter()
            .filter_map(|c| match *c {
                Child::Elem(c) => {
                    let el = &self.outlined(ft).elems[c.index()];
                    let ty = el.component_type;
                    (el.node == NodeId::NONE
                        && (ty.response().is_some() || ty.plays(Role::Response)))
                    .then_some(c)
                }
                _ => None,
            })
            .collect();
        for c in made {
            let ty = self.outlined(ft).elems[c.index()].component_type;
            // The choice input of the `<choice>`s written in it (ADR 0088) is
            // made with them, rebuilt with the answer: that one is linked.
            let rebuilt = ty.plays(Role::ImplicitChoiceInput).then(|| {
                let mut kids = self.rd().elem_children(t, ne).into_iter();
                kids.find(|k| {
                    let el = &self.outlined(t).elems[k.index()];
                    el.component_type == ty && el.node == NodeId::NONE
                })
            });
            let rebuilt = rebuilt.flatten();
            let nc = match rebuilt {
                Some(k) => k,
                None => match self.push_elem(t, NodeId::NONE, ty, StrId::NONE, ne) {
                    Ok(nc) => nc,
                    Err(_) => continue,
                },
            };
            let mut plan = self.ar.refs[link.index()].clone();
            let Some(last) = plan.steps.last_mut() else {
                continue;
            };
            *last = Step::Elem(c);
            let ep = self.ar.push_ref(plan);
            {
                let el = &mut self.outlined_mut(t).elems[nc.index()];
                el.extend = Some(ep);
                el.cloned = true;
                el.copy = crate::dast::CopyKind::Extend;
            }
            crate::compile::read::record_read(&mut self.work.reads, t, nc, ep);
            self.work.to_plan.push((t, nc));
            if rebuilt.is_none() {
                let kids = &mut self.outlined_mut(t).elems[ne.index()].children;
                if ty.plays(Role::Response) {
                    kids.push(Child::Elem(nc));
                } else {
                    kids.insert(0, Child::Elem(nc));
                }
            }
        }
    }

    fn add_implicit_input(&mut self, t: TemplateId, e: ElemId, role: Role) {
        let mi = self
            .push_elem(t, NodeId::NONE, role.ty(), StrId::NONE, e)
            .expect("unnamed");
        self.outlined_mut(t).elems[e.index()]
            .children
            .insert(0, Child::Elem(mi));
    }
}
