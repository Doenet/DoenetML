//! Outlining, the item of a `<repeat for>` over a sequence (ADR 0041,
//! decision 2; ADR 0040, decision 3): of the type of the sequence's
//! entries, settled once every name is in the table.

use super::Outlining;
use crate::compile::*;

/// Outlining, a `<repeat for>`'s item: reads the name table and the type of
/// what `for` names, and writes the type of the item outlining made in the
/// repeat's body.
impl Outlining<'_> {
    /// The item `valueName` names in each `<repeat for>` outlining found,
    /// made a tuple (`Role::Item`), of the type of the entries of the
    /// sequence `for` names when it names one whose entries are its own:
    /// a value list's, a list operator's, a static sequence's or a
    /// sampler's row type, or a structural sequence's item, with an index
    /// beside it when none is named. The read of
    /// the sequence's type is recorded, so a box it names boxes the
    /// repeat (ADR 0032).
    pub(super) fn settle_repeat_items(&mut self) {
        for (t, e) in std::mem::take(&mut self.repeat_items) {
            if self.tables[t.index()].is_box(e) {
                continue;
            }
            let el = &self.outlined(t).elems[e.index()];
            let (node, name_scope) = (el.attr_node(self.dast, "for"), el.name_scope);
            let Body::Repeat { template: sub } = el.body else {
                continue;
            };
            let has_item = self
                .outlined(sub)
                .elems
                .first()
                .is_some_and(|x| x.node == NodeId::NONE && x.component_type.plays(Role::Item));
            if !has_item {
                continue;
            }
            // Over a literal list (`for="1 2 3"`), a value of its type
            // (ADR 0074).
            if let Some(kind) = crate::compile::stages::plan::literal_for(
                &self.rd(),
                &self.outlined(t).elems[e.index()],
            ) {
                let item = crate::compile::stages::plan::item_type(kind);
                let it = &mut self.outlined_mut(sub).elems[0];
                it.component_type = item;
                it.planned_as = item;
                continue;
            }
            let Some(m) = self
                .dast
                .attr_peek(node, "for")
                .and_then(|a| self.rd().single_macro(a))
            else {
                continue;
            };
            let rd = Reader::new(self.dast, &self.settled);
            let Ok(p) = rd.plan_ref_naming(&mut self.ar, t, name_scope, m) else {
                continue;
            };
            let Some((rt, re)) = rd.static_target(&self.ar, t, p) else {
                continue;
            };
            let ty = self.outlined(rt).elems[re.index()].component_type;
            // Over a `<group>`, a value of the type its items share
            // (ADR 0041, decision 1: a group's sequence is its children).
            if is_plain_group(&self.outlined(rt).elems[re.index()]) {
                let plan = &self.ar.refs[p.index()];
                if plan.prop.is_none() && plan.entries.is_empty() {
                    let mut items = Vec::new();
                    if self.group_item_kinds(rt, re, &mut items)
                        && let Some(kind) = value_kind(&items)
                    {
                        crate::compile::read::record_read(&mut self.work.reads, t, e, p);
                        let item = crate::compile::stages::plan::item_type(kind);
                        let it = &mut self.outlined_mut(sub).elems[0];
                        it.component_type = item;
                        it.planned_as = item;
                    }
                }
                continue;
            }
            // Over a named sequence with a live length of its own (a
            // cobweb's `iterateValues`), a math per entry, as the current
            // core makes one.
            let live_sequence = match self.ar.refs[p.index()].prop {
                Some(rp) if rp.of == ty && self.ar.refs[p.index()].entries.is_empty() => {
                    match (rp.sel, ty.def().list.as_ref()) {
                        (PropSel::At(PropAt::Sequence(k)), Some(list)) => list
                            .sequences
                            .get(k)
                            .is_some_and(|name| list.sequence_lives.iter().any(|(s, _)| s == name)),
                        _ => false,
                    }
                }
                _ => false,
            };
            let names_list = match self.ar.refs[p.index()].prop {
                None => true,
                Some(rp) => rp.of == ty && rp.sel == PropSel::At(PropAt::List),
            };
            if !names_list && !live_sequence {
                continue;
            }
            // Over the value a math or a math input holds, a math value
            // per entry (ADR 0041, decision 2: inside the handle).
            let item = if live_sequence {
                Some(crate::compile::stages::plan::item_type(EntryKind::Math))
            } else {
                match ty.def().item {
                    Some(item) => Some(item.ty),
                    None => ty
                        .entry_row()
                        .or_else(|| ty.handle_sel().map(|_| Role::MathValue.ty())),
                }
            };
            if let Some(item) = item {
                crate::compile::read::record_read(&mut self.work.reads, t, e, p);
                let it = &mut self.outlined_mut(sub).elems[0];
                it.component_type = item;
                it.planned_as = item;
                // The item reads its entry by the iteration's index, a
                // cell: the index's, one made for it when no `indexName`
                // names one.
                let indexed = self.outlined(sub).elems[1..]
                    .iter()
                    .any(|x| x.node == NodeId::NONE && x.component_type.plays(Role::Index));
                if !indexed {
                    self.add_synthetic(sub, Role::Index.ty(), StrId::NONE);
                }
            }
        }
    }
}

/// Whether row `el` is a `<group>` that is no choice: a container whose
/// children are its items.
fn is_plain_group(el: &Elem) -> bool {
    el.component_type.plays(Role::Group) && matches!(el.body, Body::Plain)
}

/// The kind of value a component of type `ty` is, by how it shows in
/// text (ADR 0038): a number, a text, a boolean or a math.
fn kind_of(ty: ComponentType) -> Option<crate::components::EntryKind> {
    use crate::components::{EntryKind, TextKind};
    Some(match ty.text_kind()? {
        TextKind::Number(_) | TextKind::Grouped(_) => EntryKind::Number,
        TextKind::Text(_) => EntryKind::Text,
        TextKind::Boolean(_) => EntryKind::Boolean,
        TextKind::Math(..) | TextKind::Held(_) => EntryKind::Math,
        _ => return None,
    })
}

/// The kind of value items of kinds `items` are, when they share one: a
/// number, a text, a boolean, or a math (numbers among maths made maths).
fn value_kind(items: &[crate::components::EntryKind]) -> Option<crate::components::EntryKind> {
    use crate::components::EntryKind;
    let mut out: Option<EntryKind> = None;
    for &k in items {
        out = Some(match (out, k) {
            (None, k) => k,
            (Some(a), b) if a == b => a,
            (Some(EntryKind::Number | EntryKind::Math), EntryKind::Number | EntryKind::Math) => {
                EntryKind::Math
            }
            _ => return None,
        });
    }
    out
}

/// Outlining, the items of a `<group>` a repeat is over.
impl Outlining<'_> {
    /// The kinds of value of the items of group `g` of template `t`,
    /// pushed to `out`: each element child's (a nested group's items in
    /// its place), each a list's entries, and what each `$ref` child
    /// names. False when one is no value outlining can type, or text.
    fn group_item_kinds(
        &mut self,
        t: TemplateId,
        g: ElemId,
        out: &mut Vec<crate::components::EntryKind>,
    ) -> bool {
        use crate::components::{AuthorType, PropType};
        let entry = |ty: ComponentType| match AuthorType::of(ty) {
            Some(AuthorType::Tag(x) | AuthorType::List(x)) => Some(x),
            _ => None,
        };
        let children = self.outlined(t).elems[g.index()].children.clone();
        for child in children {
            match child {
                Child::Text(s) => {
                    if !self.dast.strings.get(s).trim().is_empty() {
                        return false;
                    }
                }
                Child::Elem(x) if is_plain_group(&self.outlined(t).elems[x.index()]) => {
                    if !self.group_item_kinds(t, x, out) {
                        return false;
                    }
                }
                Child::Elem(x) => {
                    // A sequence whose type its element decides: the type
                    // of its entries' rows.
                    let row = self.outlined(t).elems[x.index()]
                        .component_type
                        .entry_row()
                        .and_then(kind_of);
                    let own = self.rd().elem_author_type(t, x).and_then(entry);
                    match own.and_then(kind_of).or(row) {
                        Some(k) => out.push(k),
                        None => return false,
                    }
                }
                Child::Macro(id) => {
                    let node = self.outlined(t).ref_children[id.index()].node;
                    let rd = Reader::new(self.dast, &self.settled);
                    let Ok(q) = rd.plan_ref_naming(&mut self.ar, t, g, node) else {
                        return false;
                    };
                    match rd.ref_type(&self.ar, t, q) {
                        Typed::Is(PropType::Is(x) | PropType::ListOf(x)) => {
                            match kind_of(entry(x).unwrap_or(x)) {
                                Some(k) => out.push(k),
                                None => return false,
                            }
                        }
                        _ => return false,
                    }
                }
            }
        }
        true
    }
}
