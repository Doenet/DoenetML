//! An answer's synthetic children, made when outlining: its implicit
//! `<mathInput>`, the `<choiceInput>` its `<choice>`s are sugar for, and a
//! `response` per input its whens read.

use super::Outlining;
use crate::compile::*;

/// Outlining, `<answer>`: its implicit `<mathInput>` and a `response` per input
/// its whens read. Makes elements; plans nothing (ADR 0030).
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
                    && el.node != NodeId::NONE
            })
            .collect();
        self.collect_for_answer();
        for (t, e) in answers {
            // An answer the planner refuses is boxed then; what is made
            // for it here dies with it.
            let _ = self.add_answer_children_of(t, e);
            self.add_written_responses(t, e);
        }
    }

    /// A response for each input written in answer `e` of template `t`
    /// that has none yet, where it makes responses (D84 item 8): every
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
                    el.node != NodeId::NONE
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
        // response that input's.
        if self.rd().answer_responses_of(t, e).is_empty() {
            return;
        }
        let mut inputs: Vec<ElemId> = Vec::new();
        for k in self.rd().elem_children(t, e) {
            let el = &self.outlined(t).elems[k.index()];
            if el.node != NodeId::NONE && el.component_type.response().is_some() {
                inputs.push(k);
            } else if let Some(inside) = self.rd().inputs_inside(t, k) {
                // Inside content or a group in it (D84 item 8).
                inputs.extend(inside);
            }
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
            let node = el.node;
            if node == NodeId::NONE
                || el.cloned
                || !matches!(
                    el.component_type.response(),
                    Some(ResponseKind::Math(_) | ResponseKind::Boolean(_))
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
            if at != t || !is_answer || inside {
                continue;
            }
            let name = d.str(node).to_string();
            let r = self.ar.push_ref(RefPlan {
                hops: 0,
                steps: vec![Step::Elem(x)],
                prop: None,
                entries: Vec::new(),
                display: RefDisplay::Spelled(format!("(the <{name}> for this answer)").into()),
                node: NodeId::NONE,
            });
            self.settled
                .for_answer
                .entry((t, answer))
                .or_default()
                .push(((0, x), r));
        }
    }

    /// Add answer `e`'s synthetic children. Stops early where the answer's
    /// planner would refuse it.
    fn add_answer_children_of(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let d = self.dast;
        let el = self.outlined(t).elems[e.index()].node;
        // An answer of `<choice>`s holds its input already (ADR 0088).
        if self.rd().elem_children(t, e).into_iter().any(|k| {
            self.outlined(t).elems[k.index()]
                .component_type
                .plays(Role::ImplicitChoiceInput)
                && self.outlined(t).elems[k.index()].node == NodeId::NONE
        }) {
            return Ok(());
        }
        let text_answer = self.rd().answer_is_text(t, e, el)?;
        // A boolean answer with no input of its own checks one it makes
        // (ADR 0077).
        if self.rd().answer_is_boolean(t, e, el) {
            let has_input = self.rd().elem_children(t, e).into_iter().any(|k| {
                self.outlined(t).elems[k.index()]
                    .component_type
                    .response()
                    .is_some()
            });
            if !has_input {
                self.add_implicit_input(t, e, Role::ImplicitBooleanInput);
            }
            return Ok(());
        }
        // A text answer with no input of its own types into one it makes
        // (ADR 0067).
        if text_answer {
            let has_input = self.rd().elem_children(t, e).into_iter().any(|k| {
                self.outlined(t).elems[k.index()]
                    .component_type
                    .response()
                    .is_some()
            });
            if !has_input {
                self.add_implicit_input(t, e, Role::ImplicitTextInput);
            }
            return Ok(());
        }
        let mut inputs = Vec::new();
        let mut awards = Vec::new();
        for k in self.rd().elem_children(t, e) {
            if self
                .rd()
                .is_presentation_child(self.outlined(t).elems[k.index()].node)
            {
                continue;
            }
            match self.outlined(t).elems[k.index()].component_type {
                ty if matches!(ty.response(), Some(ResponseKind::Index(_))) => return Ok(()),
                ty if ty.response().is_some() => inputs.push(k),
                ty if ty.plays(Role::Award) => awards.push(k),
                // Content, or a group, holding inputs: the answer's (D84
                // item 8).
                _ => match self.rd().inputs_inside(t, k) {
                    Some(inside) => inputs.extend(inside),
                    None => return Ok(()),
                },
            }
        }
        let mut forms = Vec::with_capacity(awards.len());
        for &a in &awards {
            forms.push(self.rd().award_form(&self.ar, t, a)?);
        }
        let needs_input =
            !self.rd().content_nodes(el).is_empty() || forms.iter().any(|f| f.when.is_none());
        // Its `forAnswer` inputs (ADR 0094) are its inputs: a response
        // each, first, in document order; then its whens' references
        // only where an award's `referencesAreResponses` names them.
        let for_answer = self
            .settled
            .for_answer
            .get(&(t, e))
            .cloned()
            .unwrap_or_default();
        if needs_input
            && d.attr(el, "response").is_none()
            && inputs.is_empty()
            && for_answer.is_empty()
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
        let mut also = Vec::new();
        if !for_answer.is_empty() {
            for form in &forms {
                let Some(a) = form
                    .attr_els()
                    .into_iter()
                    .find_map(|el| d.attr(el, "referencesAreResponses"))
                else {
                    continue;
                };
                for &n in d.attr_children(a) {
                    if d.kind(n) != NodeKind::Macro {
                        continue;
                    }
                    let p = Reader::new(self.dast, &self.settled).plan_ref(
                        &mut self.ar,
                        t,
                        form.e,
                        n,
                    )?;
                    if let Some((key, _)) = self.rd().input_named(&self.ar, t, p) {
                        also.push(key);
                    }
                }
            }
        }
        for form in &forms {
            let Some((w, w_el)) = form.when else {
                continue;
            };
            if d.children(w_el)
                .iter()
                .any(|&n| d.kind(n) == NodeKind::Element)
            {
                return Ok(());
            }
            for m in self.rd().content_nodes(w_el) {
                if d.kind(m) != NodeKind::Macro {
                    continue;
                }
                let p = Reader::new(self.dast, &self.settled).plan_ref(&mut self.ar, t, w, m)?;
                self.settled.when_refs.insert(m, p);
                // An input in an iteration of a `<repeat>` in the answer:
                // that iteration's response (D84 item 8).
                if let Some((tb, x)) = self.rd().iteration_input(&self.ar, t, e, p) {
                    let r = self.add_iteration_response(tb, x, (t, e));
                    self.settled.submitted.insert(m, r);
                    continue;
                }
                if let Some((key, _)) = self.rd().input_named(&self.ar, t, p) {
                    let r = match keys.iter().find(|(k, _)| *k == key) {
                        Some(&(_, r)) => r,
                        // With `forAnswer` inputs, a reference is a
                        // response only where it is named so.
                        None if !for_answer.is_empty() && !also.contains(&key) => continue,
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
                    self.settled.submitted.insert(m, r);
                }
            }
        }
        Ok(())
    }

    /// Add a `response` child to answer `e`.
    /// The response for input `x` of `<repeat>` body template `tb` inside
    /// answer `owner`, made once: an element of that template, so each
    /// iteration has its own (D84 item 8).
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
    fn add_implicit_input(&mut self, t: TemplateId, e: ElemId, role: Role) {
        let mi = self
            .push_elem(t, NodeId::NONE, role.ty(), StrId::NONE, e)
            .expect("unnamed");
        self.outlined_mut(t).elems[e.index()]
            .children
            .insert(0, Child::Elem(mi));
    }
}
