//! An object's label as text (INHERITANCE-1.9), for every type that has a
//! `label` prop, whatever its planner: what a reference to it reads where
//! it has no `<label>` child (a reference reads that child first, ADR
//! 0075, which keeps its markup).

use super::Planning;
use crate::compile::*;

impl Planning<'_> {
    /// Plan the `label` prop of element `e`, as the current core's label
    /// is found: its last `<label>` child's text; else its `label`
    /// attribute; else, with `labelIsName`, its name made a label, a value
    /// a reader may change (`<textInput>$P.label</textInput>`); else an
    /// extend's or a copy's referent's label; else empty.
    pub(super) fn plan_label(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let Elem {
            node,
            component_type,
            ..
        } = *self.rd.own_row(t, e);
        // Only a label declared as one (`label: display`): a section's
        // `label` is a code of its own.
        let Some(pi) = component_type
            .prop_index("label")
            .filter(|&i| component_type.prop_defs()[i].from == PropFrom::Display)
        else {
            return Ok(());
        };
        // Not planned (a copy of an element refused, boxed): no label.
        if self.tables[t.index()].plans[e.index()].props.len() <= pi {
            return Ok(());
        }
        let d = self.rd.dast;
        // An element the author did not write: a clone aliases its
        // original's label; a list's item (a polygon's vertex as a point)
        // has none.
        if node == NodeId::NONE {
            if self.rd.own_row(t, e).cloned {
                return Ok(());
            }
            let id = self.ar.intern_literal(d, "");
            self.tables[t.index()].plans[e.index()].props[pi] = Source::constant(id.to_value());
            return Ok(());
        }
        let child = self
            .rd
            .own_row(t, e)
            .children
            .iter()
            .rev()
            .find_map(|ch| match *ch {
                Child::Elem(k) => {
                    let n = self.rd.own_row(t, k).node;
                    (n != NodeId::NONE && d.kind(n) == NodeKind::Element && d.str(n) == "label")
                        .then_some(k)
                }
                _ => None,
            })
            .or_else(|| self.rd.copied_label(t, e));
        // Not a graphical object's, whose `label` is refused (#4060).
        let written = (node != NodeId::NONE && !component_type.is_graphical())
            .then(|| d.attr(node, "label"))
            .flatten()
            .and_then(|a| self.rd.attr_text(a));
        let answer = match (child, &written) {
            (None, None) => self.answer_label(t, e),
            _ => None,
        };
        let literal = |name: &str| {
            (node != NodeId::NONE)
                .then(|| d.attr(node, name))
                .flatten()
                .and_then(|a| self.rd.attr_text(a))
        };
        let source = if let Some(k) = child {
            let p = self.ar.push_ref(RefPlan {
                then: None,
                hops: 0,
                steps: vec![Step::Elem(k)],
                prop: None,
                entries: Vec::new(),
                display: RefDisplay::Spelled("(a label)".into()),
                node: NodeId::NONE,
            });
            Source::reference(p)
        } else if let Some(text) = written {
            let id = self.ar.intern_literal(d, &text);
            Source::constant(id.to_value())
        } else if let Some(source) = answer {
            // The one input written in an answer: the answer's label as
            // written, not one from its `labelIsName`.
            source
        } else if let Some(flag) = literal("labelIsName")
            && !flag.trim().eq_ignore_ascii_case("false")
        {
            let id = self.name_label(t, e);
            Source::Leaf(Leaf::GivenText(Some(id)))
        } else if let Some(a) = (node != NodeId::NONE)
            .then(|| d.attr(node, "labelIsName"))
            .flatten()
            .filter(|&a| self.rd.attr_text(a).is_none())
        {
            // Written with a reference: its name while that is true.
            let is_name = self.echo_reference(t, e, a, "labelIsName", Some(ValueKind::Boolean))?;
            let is_name = self
                .rd
                .or_default(&mut self.ar, t, is_name, Arg::Const(0.0));
            let is_name = self.hide(t, e, is_name);
            let pick = self.hide(t, e, Source::computed_k(OpSpec::Add, is_name, 1.0));
            let none = self.choice_text("");
            let no = self.hide(t, e, none);
            let name = Source::Leaf(Leaf::GivenText(Some(self.name_label(t, e))));
            let yes = self.hide(t, e, name);
            Source::computed(OpSpec::Vec(VecOp::Choose { n: 2 }), vec![pick, no, yes])
        } else if let Some(p) = self.label_referent(t, e) {
            // An extend's or a copy's: its referent's label, unless it
            // writes `labelIsName` (INHERITANCE-1.9), as the view draws
            // it. An extend has the port the copy gave; a copy reads it.
            let planned = &self.tables[t.index()].plans[e.index()].props;
            let entry = self.rd.own_row(t, e).extend != Some(p);
            if !entry
                && planned
                    .get(pi)
                    .is_some_and(|s| !matches!(s, Source::Leaf(Leaf::Const(v)) if v.is_nan()))
            {
                return Ok(());
            }
            match self.rd.plan_with_prop(&mut self.ar, t, p, "label") {
                Ok(named) => Source::reference(named),
                Err(_) => {
                    let id = self.ar.intern_literal(d, "");
                    Source::constant(id.to_value())
                }
            }
        } else if (component_type.is_button() || component_type.is_input())
            && crate::compile::name_read("label")
        {
            // A button's or an input's label is a property an
            // `updateValue` may change, and a reload keeps (#2984): an
            // empty one is a value too, where the document names a
            // `label` (`$uv.label`); else a constant, which costs no state.
            let id = self.ar.intern_literal(d, "");
            Source::Leaf(Leaf::GivenText(Some(id)))
        } else {
            let id = self.ar.intern_literal(d, "");
            Source::constant(id.to_value())
        };
        self.tables[t.index()].plans[e.index()].props[pi] = source;
        Ok(())
    }
}

impl Planning<'_> {
    /// The `<label>` `e` of a component made from one an index picks
    /// (`extend="$r.vertices[$i]"`) is missing while the component is, which
    /// is while the index picks none (REFERENCES-1.1, #4902). A change of
    /// the label still reaches what it holds.
    pub(super) fn missing_with_its_component(&mut self, t: TemplateId, e: ElemId) {
        let row = self.rd.own_row(t, e);
        let node = row.node;
        let d = self.rd.dast;
        if node == NodeId::NONE || d.kind(node) != NodeKind::Element || d.str(node) != "label" {
            return;
        }
        let (own, extend) = (row.component_type, row.extend);
        let picked = |held: &Elem| held.extend.filter(|&p| self.may_be_missing(p));
        // Its component: the one it is written in, or the one the label it
        // extends is (`<label extend="$P.label"/>`).
        let inside = self
            .rd
            .enclosing_row(t, e)
            .filter(|&(at, ..)| at == t)
            .and_then(|(_, x, held)| {
                Some((vec![Step::Elem(x)], 0, held.component_type, picked(held)?))
            });
        let through = || {
            let label = &self.ar.refs[extend?.index()];
            let (at, x) = self.rd.static_target(&self.ar, t, extend?)?;
            let (_, holder, held) = self.rd.enclosing_row(at, x)?;
            let (Some(Step::Elem(last)), None) = (label.steps.last(), label.prop) else {
                return None;
            };
            let mut steps = label.steps.clone();
            *steps.last_mut()? = Step::Elem(holder);
            (*last == x).then_some(())?;
            Some((steps, label.hops, held.component_type, picked(held)?))
        };
        let Some((steps, hops, ty, _)) = inside.or_else(through) else {
            return;
        };
        let component = self.ar.push_ref(RefPlan {
            then: None,
            hops,
            steps,
            prop: None,
            entries: Vec::new(),
            display: RefDisplay::Spelled("(a labeled component)".into()),
            node: NodeId::NONE,
        });
        let mut read = |name| {
            let named = self.rd.plan_with_prop(&mut self.ar, t, component, name);
            Some(self.hide(t, e, Source::reference(named.ok()?)))
        };
        // A point is missing while both its coordinates are; another
        // component, while what it extends is.
        let there = if ty.prop_index("x").is_some() && ty.prop_index("y").is_some() {
            let (Some(x), Some(y)) = (read("x"), read("y")) else {
                return;
            };
            Source::computed(OpSpec::BlankTo, vec![x, y])
        } else {
            let Some(x) = read("styleNumber") else {
                return;
            };
            Source::own(x)
        };
        let there = self.hide(t, e, there);
        let one = self.hide(t, e, Source::constant(1.0));
        let pick = self.hide(t, e, Source::computed(OpSpec::BlankWith, vec![there, one]));
        if let Some(pi) = own.prop_index("componentMissing") {
            let zero = self.hide(t, e, Source::constant(0.0));
            let there = Source::computed(OpSpec::BlankWith, vec![there, zero]);
            let there = self.hide(t, e, there);
            self.tables[t.index()].plans[e.index()].props[pi] =
                Source::computed_k(OpSpec::BlankTo, there, 1.0);
        }
        for name in ["value", "text", "latex"] {
            let Some(pi) = own.prop_index(name) else {
                continue;
            };
            let source = self.tables[t.index()].plans[e.index()].props[pi].clone();
            if matches!(source, Source::Leaf(Leaf::Const(v)) if v.is_nan()) {
                continue;
            }
            let label = self.hide(t, e, source);
            self.tables[t.index()].plans[e.index()].props[pi] =
                Source::computed(OpSpec::Vec(VecOp::Choose { n: 1 }), vec![pick, label]);
        }
    }

    /// The name of element `e` made a label (`labelIsName`), empty for one
    /// with none.
    fn name_label(&mut self, t: TemplateId, e: ElemId) -> crate::dast::StrId {
        let d = self.rd.dast;
        let el = self.rd.own_row(t, e);
        let name = if el.name == crate::dast::StrId::NONE {
            String::new()
        } else {
            d.strings.get(el.name).to_string()
        };
        self.ar
            .intern_literal(d, &crate::program::text_ops::name_as_label(&name))
    }

    /// The label of the answer input `e` is the one input written in, as
    /// the answer writes it: its last `<label>` child, read as a reference
    /// to it, or its `label` attribute. None for an element that is no
    /// input, in no answer, beside another input, or in an answer that
    /// writes no label.
    fn answer_label(&mut self, t: TemplateId, e: ElemId) -> Option<Source> {
        if !self.rd.own_row(t, e).component_type.is_input() {
            return None;
        }
        let (at, ae, row) = self.rd.enclosing_row(t, e)?;
        // An answer: the scored item an input is written in.
        let answer = matches!(
            row.component_type.scored(),
            Some(crate::components::Scored::Item { .. })
        );
        if at != t || !answer {
            return None;
        }
        let d = self.rd.dast;
        let children = row.children.clone();
        let answer_node = row.node;
        let inputs = children
            .iter()
            .filter(|ch| {
                matches!(**ch, Child::Elem(k) if self.rd.own_row(t, k).component_type.is_input())
            })
            .count();
        if inputs != 1 {
            return None;
        }
        let child = children.iter().rev().find_map(|ch| match *ch {
            Child::Elem(k) => {
                let n = self.rd.own_row(t, k).node;
                (n != NodeId::NONE && d.kind(n) == NodeKind::Element && d.str(n) == "label")
                    .then_some(k)
            }
            _ => None,
        });
        if let Some(k) = child {
            let p = self.ar.push_ref(RefPlan {
                then: None,
                hops: 0,
                steps: vec![Step::Elem(k)],
                prop: None,
                entries: Vec::new(),
                display: RefDisplay::Spelled("(a label)".into()),
                node: NodeId::NONE,
            });
            return Some(Source::reference(p));
        }
        let _ = ae;
        let text = (answer_node != NodeId::NONE)
            .then(|| d.attr(answer_node, "label"))
            .flatten()
            .and_then(|a| self.rd.attr_text(a))?;
        let id = self.ar.intern_literal(d, &text);
        Some(Source::constant(id.to_value()))
    }

    /// The reference to element `e`'s referent when its label is one to
    /// follow: an element of this template (not a prop or an entry, as
    /// `$c.nextControls[1]` or `$pg.vertices` names) whose type has a label,
    /// in no cycle of extends. None otherwise: it has no label from it.
    fn label_referent(&mut self, t: TemplateId, e: ElemId) -> Option<RefId> {
        let p = self.rd.own_row(t, e).extend?;
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        // An entry of a list of points (`$pl[2]`) stands for the component
        // written there, its label too (LISTS-1.4, #5312).
        if self.names_a_made_point(t, p) {
            let (list, k) = self.entry_by_literal(p)?;
            return self.written_entry_ref(t, list, k, 0).or(Some(p));
        }
        // One a repeat or a collect holds too, by whatever index.
        let ty = self.rd.ref_target(&self.ar, t, p).ok()?.0?;
        let has_label = ty
            .prop_index("label")
            .is_some_and(|i| ty.prop_defs()[i].from == PropFrom::Display);
        (has_label && !self.extends_back(t, e, p)).then_some(p)
    }

    /// Whether the chain of extends from reference `p` (element `e`'s)
    /// comes back to `e`, or names nothing this template can follow: a
    /// cycle of extends, which the load reports, has no label to follow.
    fn extends_back(&self, t: TemplateId, e: ElemId, p: RefId) -> bool {
        let mut at = p;
        for _ in 0..64 {
            let Some(r) = self.rd.plan_elem_target(&self.ar, t, at) else {
                return false;
            };
            if r == e {
                return true;
            }
            match self.rd.own_row(t, r).extend {
                Some(next) => at = next,
                None => return false,
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use crate::program::text_ops::name_as_label;

    #[test]
    fn a_name_is_made_a_label_as_the_current_core_makes_it() {
        assert_eq!(name_as_label("Pt"), "Pt");
        assert_eq!(name_as_label("my_point"), "my point");
        assert_eq!(name_as_label("myPoint"), "my Point");
        assert_eq!(name_as_label("ABCdef"), "AB Cdef");
        assert_eq!(name_as_label("aBC"), "a BC");
        assert_eq!(name_as_label("x2Go"), "x2 Go");
        assert_eq!(name_as_label("snake_Case_x"), "snake Case x");
        assert_eq!(name_as_label("the-FIFTH_one"), "the FIFTH one");
        assert_eq!(name_as_label("MyPoint"), "My Point");
        assert_eq!(name_as_label("_p1"), "");
        assert_eq!(name_as_label("A"), "A");
    }
}
