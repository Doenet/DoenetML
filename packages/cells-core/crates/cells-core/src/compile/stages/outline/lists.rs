//! Outlining, a `<list>` (D46 part 1, the list plan, step 1): settled as
//! the typed list of its entry type once every name is in the table, from
//! its literal `type`, else the types of its element children and of what
//! its references name, else math (the type declares how:
//! [`Settle::ListByEntry`]).

use super::Outlining;
use crate::compile::*;
use crate::components::values::list::Settled;
use crate::components::{AuthorType, PropType};

impl Outlining<'_> {
    /// Settle each `<list>` outlining found. A list's items may name
    /// another `<list>`, so they are settled again until none changes.
    pub(super) fn settle_lists(&mut self) {
        let lists = std::mem::take(&mut self.lists);
        // Each list's references, planned once.
        let refs: Vec<Vec<RefId>> = lists
            .iter()
            .map(|&(t, e, _)| self.list_refs(t, e))
            .collect();
        let mut results: Vec<Option<crate::error::Result<Settled>>> = vec![None; lists.len()];
        for _ in 0..=lists.len() {
            let mut changed = false;
            for (k, &(t, e, settle)) in lists.iter().enumerate() {
                let r = self.list_settled(t, e, &refs[k], settle);
                if let Ok(s) = &r {
                    let el = &mut self.outlined_mut(t).elems[e.index()];
                    if el.component_type != s.ty {
                        el.component_type = s.ty;
                        el.planned_as = s.ty;
                        changed = true;
                    }
                }
                results[k] = Some(r);
            }
            if !changed {
                break;
            }
        }
        for (k, &(t, e, settle)) in lists.iter().enumerate() {
            let node = self.outlined(t).elems[e.index()].node;
            match results[k].take().expect("each list settled") {
                Ok(s) => {
                    self.list_hint(t, e);
                    // A list that reads as one reference is over a value or
                    // not by what it names, as the typed list it settled as
                    // (ADR 0063).
                    if self.may_be_over_value(node, s.ty) {
                        self.over_values.push((t, e));
                    }
                    // A list of points that extends a repeat's points is
                    // over them or not by what it names (ADR 0091).
                    if s.ty.over_iterations().is_some() {
                        self.over_iterations.push((t, e));
                    }
                    if let Some(written) = s.unknown_type {
                        let error = Error::ListTypeUnknown(written);
                        self.ar.warnings.push(Diagnostic::error(Some(node), &error));
                    }
                    if let Some(t) = s.case_warning {
                        self.ar.warn(
                            node,
                            "doenet-w0197",
                            &format!("a type is a tag name, `{t}`: applied as `type=\"{t}\"`"),
                        );
                    }
                }
                Err(error) => {
                    // Boxed as the list it is with no type or items.
                    let ty = settle(None, &[]).expect("a list of no items").ty;
                    let el = &mut self.outlined_mut(t).elems[e.index()];
                    el.component_type = ty;
                    el.planned_as = ty;
                    self.boxes
                        .box_in_place(&self.settled.templates, &mut self.tables, t, e, error);
                }
            }
        }
    }

    /// The hint for `<list>` `e` of template `t`, an info, where it has no
    /// `type` and its content is text alone
    /// ([`list::hint`](crate::components::values::list::hint)): words that
    /// math reads as products, or tuples in a graph, which draws none.
    fn list_hint(&mut self, t: TemplateId, e: ElemId) {
        use crate::components::values::list::{self, Hint};
        let d = self.dast;
        let node = self.outlined(t).elems[e.index()].node;
        if d.attr_peek(node, "type").is_some() || d.attr_peek(node, "extend").is_some() {
            return;
        }
        let mut text = String::new();
        for &c in d.children(node) {
            if d.kind(c) != NodeKind::Text {
                return;
            }
            text.push_str(d.str(c));
        }
        match list::hint(&text) {
            Some(Hint::Words(w)) => self.ar.warn(
                node,
                "doenet-i0062",
                &format!(
                    "`{w}` in a list of maths is a product of letters: for words, write `type=\"text\"`"
                ),
            ),
            Some(Hint::Tuples(p)) if self.under_graph(t, e) => self.ar.warn(
                node,
                "doenet-i0063",
                &format!(
                    "a list of maths such as `{p}` draws nothing in a graph: for points, write `type=\"point\"`"
                ),
            ),
            _ => return,
        };
    }

    /// Whether a graph is above element `e` of template `t`, in its
    /// template or above it.
    fn under_graph(&self, mut t: TemplateId, mut e: ElemId) -> bool {
        loop {
            let up = self.outlined(t).elems[e.index()].name_scope;
            if up != ROOT_SCOPE {
                e = up;
            } else if let Some((pt, pe)) = self.outlined(t).parent {
                (t, e) = (pt, pe);
            } else {
                return false;
            }
            if self.outlined(t).elems[e.index()]
                .component_type
                .graph_bounds()
                .is_some()
            {
                return true;
            }
        }
    }

    /// What `<list>` `e` of template `t` settles as, its references `refs`.
    fn list_settled(
        &self,
        t: TemplateId,
        e: ElemId,
        refs: &[RefId],
        settle: super::ListSettle,
    ) -> crate::error::Result<Settled> {
        let rd = self.rd();
        let el = &self.outlined(t).elems[e.index()];
        let written = self
            .dast
            .attr(el.node, "type")
            .and_then(|a| rd.attr_text(a));
        let entry = |ty: ComponentType| match AuthorType::of(ty) {
            Some(AuthorType::Tag(x) | AuthorType::List(x)) => Some(x),
            _ => None,
        };
        let mut items = Vec::new();
        for c in &el.children {
            if let Child::Elem(c) = c {
                // A composite of several is one item, of its own tag (a
                // group kept whole, D46 part 2).
                let own = rd.outlined(t).elems[c.index()].component_type;
                items.push(rd.elem_author_type(t, *c).and_then(entry).unwrap_or(own));
            }
        }
        for &p in refs {
            if let Typed::Is(PropType::Is(x) | PropType::ListOf(x)) = rd.ref_type(&self.ar, t, p) {
                items.push(entry(x).unwrap_or(x));
            }
        }
        settle(written.as_deref(), &items)
    }

    /// The references `<list>` `e` of template `t` reads as items: its
    /// children's and its `extend`'s, each planned from where it is.
    fn list_refs(&mut self, t: TemplateId, e: ElemId) -> Vec<RefId> {
        let d = self.dast;
        let el = &self.outlined(t).elems[e.index()];
        let (node, scope) = (el.node, el.name_scope);
        let mut macros: Vec<NodeId> = d
            .children(node)
            .iter()
            .copied()
            .filter(|&n| d.kind(n) == NodeKind::Macro)
            .collect();
        if let Some(a) = d.attr_peek(node, "extend")
            && let Some(m) = self.rd().single_macro(a)
        {
            macros.push(m);
        }
        let rd = Reader::new(self.dast, &self.settled);
        macros
            .into_iter()
            .filter_map(|m| rd.plan_ref_naming(&mut self.ar, t, scope, m).ok())
            .collect()
    }
}
