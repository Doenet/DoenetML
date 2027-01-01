//! Choices: `<conditionalContent>` and `<select>`, as planned.
//!
//! Each branch (a case or an option) is its own template, so the names
//! inside it are private. The rest of the document may reach the branch
//! interface, bare (`$x`) or through the choice (`$cc.x`): the names every
//! branch declares, with types that join (CHOICES-1.5). A select picks its options at build time from the
//! document seed; a conditional content's `choice` cell is the first case
//! whose condition holds, and every case is built.

use super::Planning;
use crate::compile::*;
use crate::components::prop::conditional_content;
use crate::limits::MAX_CASES;

/// Planning, choices: a `<conditionalContent>`'s or `<select>`'s own plans; its
/// branches are templates of their own. Never reads another element's plan (ADR
/// 0029).
impl<'a> Planning<'a> {
    /// The `hide` of the choice that choice `e` of template `t` is made
    /// from; None for one made from none, or from a property.
    fn referent_hide(&mut self, t: TemplateId, e: ElemId) -> Result<Option<RefId>> {
        let row = self.rd.own_row(t, e);
        let (own, extend) = (row.node, row.extend);
        let Some(p) = extend.filter(|_| own != NodeId::NONE) else {
            return Ok(None);
        };
        if self.ar.refs[p.index()].prop.is_some() {
            return Ok(None);
        }
        let Some(prop) = self.rd.prop_named(&self.ar, t, p, "hide")? else {
            return Ok(None);
        };
        let mut plan = self.ar.refs[p.index()].clone();
        plan.prop = Some(prop);
        Ok(Some(self.ar.push_ref(plan)))
    }

    /// The `hide` of choice `e`, which `node` writes: a constant, a value,
    /// or, unwritten, that of what it is made from.
    fn hide_of_choice(
        &mut self,
        t: TemplateId,
        e: ElemId,
        node: NodeId,
        scope: ElemId,
    ) -> Result<Source> {
        let d = self.rd.dast;
        Ok(match d.attr(node, "hide") {
            Some(a) if self.rd.attr_text(a).is_some() && !self.is_flag_condition(a) => {
                Source::constant(if self.rd.attr_flag(node, "hide") {
                    1.0
                } else {
                    0.0
                })
            }
            // An expression is a condition, planned with the cases' (ATTRIBUTES-1.3,
            // ADR 0113), or a select's after it (`hide_condition`).
            Some(a) if self.is_flag_condition(a) => Source::constant(0.0),
            Some(a) => {
                self.rd
                    .plan_value(&mut self.ar, t, scope, "hide", d.attr_children(a), None)?
            }
            // Made from another (`$s`, `<select extend="$s"/>`), it is
            // hidden as that one is (INHERITANCE-2.4, #3897).
            None => match self.referent_hide(t, e)? {
                Some(p) => Source::reference(p),
                None => Source::constant(0.0),
            },
        })
    }

    /// Whether the condition of the case element `x` is named for holds, read
    /// where the conditional stands, as its own is.
    pub(super) fn plan_case_condition(&mut self, t: TemplateId, x: ElemId) -> Result<()> {
        let Elem {
            name_scope: e,
            name,
            component_type,
            ..
        } = *self.rd.own_row(t, x);
        // Given as a tag, it is no case's.
        let written = || Error::Unsupported(component_type.free_owned_refusal());
        let Body::Choice(cid) = self.rd.own_row(t, e).body else {
            return Err(written());
        };
        let d = self.rd.dast;
        let name = d.strings.get(name).trim();
        let def = self.rd.choice(cid);
        let condition = (def.branch_keys.iter().zip(&def.conditions))
            .find_map(|(key, condition)| condition.filter(|_| **key == *name))
            .ok_or_else(written)?;
        let mut wiring = ElemWiring::of(component_type);
        let nodes = d.attr_children(condition);
        let holds = Source::own(self.plan_condition(t, e, &mut wiring, nodes)?);
        wiring.set_public_sources(crate::components::structure::case_condition::Props {
            conditionSatisfied: holds,
        });
        self.tables[t.index()].plans[x.index()].props = wiring.finish().0;
        Ok(())
    }

    /// What boolean parameter `attr` of a selection, written as `a` on
    /// element `at`, says (CHOICES-2.6): None where one other selection's
    /// pick says it.
    pub(super) fn flag_param(
        &mut self,
        a: AttrId,
        (t, e): (TemplateId, ElemId),
        attr: &str,
    ) -> Result<Option<bool>> {
        let d = self.rd.dast;
        let row = self.rd.referent_row(t, e);
        let (scope, tag) = (row.name_scope, row.component_type.tag());
        match (self.rd).flag_param(&self.ar, t, scope, d.attr_children(a)) {
            FlagParam::Known(b) => Ok(Some(b)),
            FlagParam::Picked(..) => Ok(None),
            // No boolean (VALUES-1.4): a blank, which is false.
            FlagParam::Mixed(m, kind) => {
                let shown = d.macro_written(m);
                self.ar.type_mix(m, &not_a_boolean(&shown, kind));
                Ok(Some(false))
            }
            FlagParam::NotAnalysable => Err(Error::ChoiceNotAnalysable {
                tag: tag.into(),
                attr: attr.into(),
                part: d.content_written(self.rd.condition_written(d.attr_children(a))),
                within: None,
            }
            .at_attr(attr)),
            FlagParam::Nameless(m) => Err(Error::AtNode {
                mark: m,
                error: Box::new(Error::UnknownName(d.macro_written(m))),
            }),
            FlagParam::Unknown => Err(Error::AttributeWrittenAsReference { attr: attr.into() }),
        }
    }

    /// `error` of an option's `selectWeight`, `a`: marked at the reference
    /// it reads, where it holds one.
    fn weight_error(&self, a: AttrId, error: Error) -> Error {
        match self.rd.single_macro(a) {
            Some(mark) => Error::AtNode {
                mark,
                error: Box::new(error),
            },
            None => error,
        }
    }

    /// A choice's props: a select's `hide`; for a reactive choice also a
    /// hidden port per case condition (an else is a constant 1) and
    /// `choice`, the first of them that holds.
    pub(super) fn plan_choice(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let Body::Choice(cid) = self.rd.own_row(t, e).body else {
            // Outlining refused the choice it copies (its error is
            // there); the copy is refused too, not planned as a choice.
            return Err(Error::Unsupported(format!(
                "a copy of a <{}> whose options could not be read",
                self.rd.own_row(t, e).component_type.tag()
            )));
        };
        let d = self.rd.dast;
        let Elem {
            node,
            name_scope: scope,
            component_type: own_type,
            ..
        } = *self.rd.own_row(t, e);
        // A copy with state keeps the picks it copies: one that writes what
        // decides them would pick again, an error (COPIES-1.3, ADR 0056).
        let row = self.rd.own_row(t, e);
        if row.copy == CopyKind::CopyWithState
            && node != NodeId::NONE
            && let Some(p) = row.extend
            && let Some(attr) = ["numToSelect", "withReplacement"]
                .into_iter()
                .find(|a| d.attr_peek(node, a).is_some())
        {
            return Err(Error::CopyWithStateRedraws {
                referent: self.ar.ref_display(d, p),
                attr: attr.into(),
            });
        }
        // A conditional following another (a copy of an interface name,
        // #3840): its case is that one's, held at load for a copy. The item
        // of a repeat over content (ADR 0144): its case is the iteration's
        // position.
        let by_iteration = self.rd.choice(cid).by_iteration;
        let by_index = self.rd.choice(cid).by_index.clone();
        if by_iteration
            || by_index.is_some()
            || (self.rd.choice(cid).follows.is_some() && self.rd.choice(cid).reactive)
        {
            let mut wiring = ElemWiring::of(own_type);
            let choice = match self.rd.choice(cid).follows {
                _ if by_iteration => match self.rd.choice(cid).in_order {
                    None => Source::Leaf(Leaf::Scope(ScopeConst::IterIndex)),
                    Some(order) => Source::reference(order),
                },
                // The iteration the index names, or the blank, the last
                // case, while it names none (#3811).
                _ if let Some(by) = by_index => {
                    let mut sum: Option<Port> = None;
                    for term in &by.index.terms {
                        let (value, neg) = match *term {
                            IndexTerm::Const(k) => (Source::constant(k as f64), false),
                            IndexTerm::Cell(q, neg) => (
                                Source::op(
                                    OpSpec::Sym(crate::program::SymKind::Evaluate),
                                    vec![Arg::Ref(q, Sel::Whole)],
                                ),
                                neg,
                            ),
                            IndexTerm::Iter(0) => {
                                (Source::Leaf(Leaf::Scope(ScopeConst::IterIndex)), false)
                            }
                            IndexTerm::Iter(_) | IndexTerm::Holding(_) => {
                                return Err(Error::Unsupported(
                                    "an iteration picked by a value and its own position".into(),
                                ));
                            }
                        };
                        let v = wiring.hidden(value);
                        sum = Some(match sum {
                            None if neg => wiring.hidden(Source::computed(OpSpec::Negate, vec![v])),
                            None => v,
                            Some(a) => wiring.hidden(Source::computed(
                                if neg { OpSpec::Sub } else { OpSpec::Add },
                                vec![a, v],
                            )),
                        });
                    }
                    let sum = sum.expect("an index has a term");
                    let count = wiring.hidden(Source::constant(f64::from(by.count)));
                    let picked =
                        wiring.hidden(Source::computed(OpSpec::ChoiceIndex, vec![sum, count]));
                    let (zero, one) = (
                        wiring.hidden(Source::constant(0.0)),
                        wiring.hidden(Source::constant(1.0)),
                    );
                    let shown = if by.blank {
                        // 1 while it names none: what it picks is missing.
                        let none = wiring.hidden(Source::computed(OpSpec::Mul, vec![picked, zero]));
                        Source::computed(OpSpec::NanTo, vec![none, one])
                    } else {
                        Source::computed(OpSpec::NanTo, vec![picked, zero])
                    };
                    if by.held {
                        let shown = wiring.hidden(shown);
                        Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(Arg::Own(shown))))
                    } else {
                        shown
                    }
                }
                Some(f) => {
                    let held = self.rd.choice(cid).follow_held;
                    let prop = self
                        .rd
                        .prop_named(&self.ar, t, f, "choice")?
                        .expect("a conditional has its choice");
                    let mut plan = self.ar.refs[f.index()].clone();
                    plan.prop = Some(prop);
                    let q = self.ar.push_ref(plan);
                    if held {
                        Source::Leaf(Leaf::Scope(ScopeConst::SeedOf(Arg::Ref(q, Sel::Whole))))
                    } else {
                        Source::reference(q)
                    }
                }
                None => unreachable!("a follower follows"),
            };
            // The item of a repeat over content is never drawn itself
            // (ADR 0144).
            // Another is hidden as the one it follows is (INHERITANCE-2.4).
            // An extend of a conditional may write its own.
            let hide = if by_iteration {
                Source::constant(1.0)
            } else if node == NodeId::NONE {
                match self.referent_hide(t, e)? {
                    Some(p) => Source::reference(p),
                    None => Source::constant(0.0),
                }
            } else {
                match d.attr(node, "hide") {
                    Some(a) if self.is_flag_condition(a) => {
                        Source::own(self.plan_condition(t, e, &mut wiring, d.attr_children(a))?)
                    }
                    _ => self.hide_of_choice(t, e, node, scope)?,
                }
            };
            let at = conditional_content::Props::PORTS;
            let zero = wiring.hidden(Source::constant(0.0));
            wiring.set_public_sources(conditional_content::Props {
                choice,
                // A follower is never pressed: what holds now is no matter.
                liveChoice: Source::constant(0.0),
                updatesWith: Source::constant(0.0),
                triggerWhen: Source::constant(0.0),
                hide,
                notChosen: Source::computed(OpSpec::Not, vec![at.choice]),
                hideWritten: Source::computed(OpSpec::NanTo, vec![at.hide, zero]),
                hidden: Source::computed(OpSpec::Max, vec![at.notChosen, at.hideWritten]),
            });
            self.tables[t.index()].plans[e.index()].props = wiring.finish().0;
            return Ok(());
        }
        // One rebuilt in a copied container reads its source's (#3839).
        let node = match node {
            NodeId::NONE => self.rd.own_row(t, e).source(),
            node => node,
        };
        let hide = self.hide_of_choice(t, e, node, scope)?;
        if !self.rd.choice(cid).reactive {
            // `numToSelect` after `hide`: a document constant the check
            // evaluates (ADR 0037).
            // A literal is a constant, as a literal `hide` is: never state.
            // A select made again from another (#3893) that writes no
            // count of its own picks as many as outlining settled from its
            // referent.
            let made_again = self.rd.own_row(t, e).source() != NodeId::NONE
                && d.attr_peek(node, "numToSelect").is_none();
            let (settled, taken) = {
                let def = self.rd.choice(cid);
                (def.num_to_select, def.count_at)
            };
            let num = match (d.attr(node, "numToSelect"), settled) {
                (None, Some(n)) if made_again => Source::constant(f64::from(n)),
                (own, _) => match own.or(taken.filter(|_| made_again)) {
                    Some(a) => {
                        match self
                            .rd
                            .plan_scalar(&mut self.ar, t, scope, d.attr_children(a))
                            // Marked at the attribute (#5401).
                            .map_err(|e| match e {
                                Error::BadMath { .. } => e.at_attr("numToSelect"),
                                e => e,
                            })? {
                            Source::Leaf(Leaf::Given(v, _)) => Source::constant(v),
                            // A boolean is no count (VALUES-1.4): it
                            // selects nothing, an error at the reference
                            // (#5426).
                            Source::Flow(Flow::Alias(Arg::Ref(p, _)))
                                if self.rd.ref_value_kind(&self.ar, t, p)
                                    == Some(ValueKind::Boolean) =>
                            {
                                let mark = self.ar.refs[p.index()].node;
                                let error = Error::BooleanAsCount {
                                    shown: format!("${}", d.macro_written(mark)),
                                };
                                return Err(if mark == NodeId::NONE {
                                    error
                                } else {
                                    Error::AtNode {
                                        mark,
                                        error: Box::new(error),
                                    }
                                });
                            }
                            num => num,
                        }
                    }
                    None => Source::constant(1.0),
                },
            };
            // A clone in a `copyWithState` keeps its source's picks, so
            // their count too, whatever a module copy passes it (COPIES-1.3).
            let written = self.made_again_written(t, e);
            let num = match self
                .rd
                .held_module_attrs(&self.ar, t, e, written)
                .is_empty()
            {
                false => {
                    self.warn_held_module_attrs(t, e, written);
                    let port = num_to_select_port(own_type);
                    match self
                        .clone_source_ports(t, e)
                        .and_then(|port_of| port_of(port))
                    {
                        Some(arg) => Source::alias(arg),
                        None => num,
                    }
                }
                true => num,
            };
            let mut props = prop::select::Props {
                hide,
                numItems: num.clone(),
            }
            .into_vec();
            debug_assert_eq!(props.len(), num_to_select_port(own_type));
            props.push(num);
            // Each option's weight written with a reference, a document
            // constant too (`num_to_select_port` and on).
            for (_, _, a) in self.rd.choice(cid).weights_at.clone() {
                let nodes = d.attr_children(a);
                let weight = self
                    .rd
                    .plan_scalar(&mut self.ar, t, scope, nodes)
                    .map_err(|e| self.weight_error(a, e))?;
                if let Source::Flow(Flow::Alias(Arg::Ref(p, _))) = weight
                    && self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Boolean)
                {
                    let mark = self.ar.refs[p.index()].node;
                    let shown = format!("${}", d.macro_written(mark));
                    return Err(self.weight_error(a, Error::BooleanAsCount { shown }));
                }
                props.push(match weight {
                    Source::Leaf(Leaf::Given(v, _)) => Source::constant(v),
                    weight => weight,
                });
            }
            // A pick that says whether it picks with replacement is read,
            // so one that reads itself is a cycle.
            if let Some((a, at)) = self.rd.choice(cid).replacement_at
                && self.flag_param(a, at, "withReplacement")?.is_none()
            {
                props.push(self.rd.plan_scalar(
                    &mut self.ar,
                    at.0,
                    self.rd.own_row(at.0, at.1).name_scope,
                    d.attr_children(a),
                )?);
            }
            self.tables[t.index()].plans[e.index()].props = props;
            return Ok(());
        }
        let mut wiring = ElemWiring::of(own_type);
        let hide = match d.attr(node, "hide") {
            Some(a) if self.is_flag_condition(a) => {
                Source::own(self.plan_condition(t, e, &mut wiring, d.attr_children(a))?)
            }
            _ => hide,
        };
        // A feedback extending an award's feedback (`<feedback
        // extend="$aw.feedback"/>`, #3767) shows while the award gives
        // feedback: its one case holds while the award's `numFeedbacks`
        // does. (Of a copy of one, the same prop: see below.)
        let given = self
            .rd
            .own_row(t, e)
            .extend
            .filter(|&p| self.ar.refs[p.index()].prop.is_some())
            .and_then(|p| {
                let prop = self.rd.prop_named(&self.ar, t, p, "numFeedbacks").ok()??;
                let mut plan = self.ar.refs[p.index()].clone();
                plan.prop = Some(prop);
                Some(self.ar.push_ref(plan))
            });
        let mut conds = Vec::new();
        for c in self.rd.choice(cid).conditions.clone() {
            conds.push(match c {
                Some(a) => self.plan_condition(t, e, &mut wiring, d.attr_children(a))?,
                // A copy holds what it was when copied (COPIES-1.1): at
                // load, no feedback, which no submission changes.
                None if given.is_some() && self.rd.own_row(t, e).copy.unlinked() => {
                    wiring.hidden(Source::constant(0.0))
                }
                None if let Some(q) = given => wiring.hidden(Source::reference(q)),
                None => wiring.hidden(Source::constant(1.0)),
            });
        }
        if conds.len() > MAX_CASES {
            return Err(Error::Unsupported(format!(
                "a <conditionalContent> with more than {MAX_CASES} cases"
            )));
        }
        // After the conditions, so creation order stays an evaluation order.
        let first = wiring.hidden(Source::vector(
            VecOp::First {
                n: byte(conds.len()),
            },
            conds,
        ));
        let at = conditional_content::Props::PORTS;
        let zero = wiring.hidden(Source::constant(0.0));
        // With `updateWith`, the case shown is state, which
        // its press sets from the case that holds then: hidden until the
        // first, and kept through a reload.
        let updates_with = d.attr(node, "updateWith").is_some();
        let choice = if updates_with {
            Source::given(0.0)
        } else {
            Source::own(first)
        };
        wiring.set_public_sources(conditional_content::Props {
            choice,
            liveChoice: Source::own(first),
            updatesWith: Source::constant(f64::from(u8::from(updates_with))),
            triggerWhen: Source::constant(0.0),
            hide,
            // Whether it shows nothing (#2982).
            notChosen: Source::computed(OpSpec::Not, vec![at.choice]),
            hideWritten: Source::computed(OpSpec::NanTo, vec![at.hide, zero]),
            hidden: Source::computed(OpSpec::Max, vec![at.notChosen, at.hideWritten]),
        });
        self.tables[t.index()].plans[e.index()].props = wiring.finish().0;
        Ok(())
    }
}
