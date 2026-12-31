//! `<repeat for="$g">` over a `<group>`: a group's sequence is its
//! children (ADR 0041, decision 1), so the repeat is over its items, each
//! an element child or what a `$ref` child names, a static sequence among
//! them spliced into its entries and a nested group into its items. The
//! items are a static list, planned as a literal `for` is (ADR 0074): a
//! value per item of the type outlining settled for them all.

use super::{ListEntry, Planning};
use crate::compile::ir::record::ListPiece;
use crate::compile::*;
use crate::components::EntryKind;

/// The kind of value an item of row type `ty` holds, the one outlining
/// settled for a repeat's item over a group.
fn kind_of_item(ty: ComponentType) -> Option<EntryKind> {
    [
        EntryKind::Number,
        EntryKind::Text,
        EntryKind::Boolean,
        EntryKind::Math,
    ]
    .into_iter()
    .find(|&k| super::item_type(k) == ty)
}

/// Planning, a repeat over a group's items. Reads the group's rows and
/// its references, recording the read of the group (ADR 0050), never
/// another element's plan (ADR 0029).
impl Planning<'_> {
    /// `<repeat for>` element `e` of template `t`, whose `for` is `fp`,
    /// over a `<group>`: None when `fp` names no group, else the plan.
    pub(super) fn plan_repeat_for_group(
        &mut self,
        t: TemplateId,
        e: ElemId,
        fp: RefId,
    ) -> Option<Result<()>> {
        let plan = &self.ar.refs[fp.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let (rt, g) = self.rd.static_target(&self.ar, t, fp)?;
        if !is_plain_group(self.rd.referent_row(rt, g)) {
            return None;
        }
        crate::compile::read::record_read(&mut self.planned.reads, t, e, fp);
        // A group holding one repeat stands for it (LISTS-2.4): the repeat
        // is over that repeat's iterations.
        if let Some(x) = self.group_of_one_repeat(rt, g) {
            let mut inner = self.ar.refs[fp.index()].clone();
            inner.steps.pop();
            inner.steps.push(Step::Elem(x));
            let inner = self.ar.push_ref(inner);
            let (sub, _) = self.rd.body_rows(t, e)?;
            return Some(self.plan_repeat_for_sequence(t, e, sub, inner).ok_or_else(|| {
                Error::Unsupported(
                    "<repeat for> over a <group> holding a repeat whose iterations hold several components"
                        .into(),
                )
            }));
        }
        Some(self.plan_repeat_over_group(t, e, fp, rt, g))
    }

    /// The one repeat-like element with a body of its own that `<group>`
    /// `g` of template `t` holds, beside blank text and a `<setup>`.
    pub(super) fn group_of_one_repeat(&self, t: TemplateId, g: ElemId) -> Option<ElemId> {
        let mut one = None;
        for c in &self.rd.referent_row(t, g).children {
            match *c {
                Child::Text(s) if self.rd.dast.strings.get(s).trim().is_empty() => {}
                Child::Elem(x) if self.rd.referent_row(t, x).component_type.tag() == "setup" => {}
                Child::Elem(x) if one.is_none() => one = Some(x),
                _ => return None,
            }
        }
        let x = one?;
        let ty = self.rd.referent_row(t, x).component_type;
        let has_body = self.rd.one_per_iteration(t, x).is_some()
            || (self.rd.body_rows(t, x))
                .is_some_and(|(_, rows)| rows.iter().any(|r| r.node != NodeId::NONE));
        (matches!(ty.structure_kind(), Some(StructureKind::Repeat { .. })) && has_body).then_some(x)
    }

    /// The references to the items of the group `fp` names, planned from
    /// repeat `e` of template `t`, its read recorded; None when `fp` names
    /// no group.
    pub(super) fn group_items_of(
        &mut self,
        t: TemplateId,
        e: ElemId,
        fp: RefId,
    ) -> Result<Option<Vec<RefId>>> {
        let plan = &self.ar.refs[fp.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return Ok(None);
        }
        let Some((rt, g)) = self.rd.static_target(&self.ar, t, fp) else {
            return Ok(None);
        };
        if !is_plain_group(self.rd.referent_row(rt, g)) {
            return Ok(None);
        }
        crate::compile::read::record_read(&mut self.planned.reads, t, e, fp);
        self.refuse_group_of_several(rt, g)?;
        let mut refs = Vec::new();
        self.group_item_refs(t, e, fp, rt, g, &mut refs)?;
        Ok(Some(refs))
    }

    /// A `<group>` in a `for` holding several components is one item
    /// (REPEATS-2.1), its components shown together, which this core
    /// doesn't make of values yet: refused at the repeat, never iterated
    /// component by component (#3825). One holding one component stands
    /// for it.
    fn refuse_group_of_several(&self, rt: TemplateId, g: ElemId) -> Result<()> {
        let held = (self.rd.referent_row(rt, g).children.iter())
            .filter(|c| match **c {
                Child::Text(_) => false,
                Child::Elem(x) => self.rd.referent_row(rt, x).component_type.tag() != "setup",
                Child::Macro(_) => true,
            })
            .count();
        if held > 1 {
            return Err(Error::Unsupported(
                "<repeat for> of a <group> holding several values: it is one item, which this core doesn't make yet (#3825)"
                    .into(),
            ));
        }
        Ok(())
    }

    /// The kind of value the item outlining settled for repeat `e` of
    /// template `t` holds; a number when it has none.
    pub(super) fn item_kind(&self, t: TemplateId, e: ElemId) -> Result<EntryKind> {
        let item = self
            .rd
            .body_rows(t, e)
            .and_then(|(_, body)| body.first())
            .filter(|x| x.node == NodeId::NONE && self.has_item(t, e))
            .map(|x| x.component_type);
        match item {
            Some(ty) => kind_of_item(ty).ok_or_else(|| {
                Error::Unsupported("<repeat for> whose items are no values of one type".into())
            }),
            None => Ok(EntryKind::Number),
        }
    }

    fn plan_repeat_over_group(
        &mut self,
        t: TemplateId,
        e: ElemId,
        fp: RefId,
        rt: TemplateId,
        g: ElemId,
    ) -> Result<()> {
        self.refuse_group_of_several(rt, g)?;
        let mut refs = Vec::new();
        self.group_item_refs(t, e, fp, rt, g, &mut refs)?;
        // Nothing among its children names anything (`$nothing`): no
        // iterations, its references' errors their own (DIAGNOSTICS-2.4).
        if refs.is_empty() && self.item_kind(t, e).is_err() {
            return self.plan_repeat_of_nothing(t, e);
        }
        // The kind outlining settled for the item; with no item, the
        // pieces are read by nothing but their count.
        let item = self
            .rd
            .body_rows(t, e)
            .and_then(|(_, body)| body.first())
            .filter(|x| x.node == NodeId::NONE && self.has_item(t, e))
            .map(|x| x.component_type);
        let kind = match item {
            Some(ty) => kind_of_item(ty).ok_or_else(|| {
                Error::Unsupported(
                    "<repeat for> over a <group> whose items are no values of one type".into(),
                )
            })?,
            None => EntryKind::Number,
        };
        let pieces = refs
            .into_iter()
            .map(|p| {
                if item.is_some() {
                    self.piece_ref(kind, p)
                } else {
                    Source::reference(p)
                }
            })
            .collect();
        self.plan_repeat_over_pieces(t, e, kind, pieces, false, false)
    }

    /// The references, planned from template `t` where repeat `e` sits,
    /// to the items of group `g` of template `rt`, which `fp` names: each
    /// element child (a nested group's items in its place), and what each
    /// `$ref` child names, a static sequence spliced into its entries.
    fn group_item_refs(
        &mut self,
        t: TemplateId,
        e: ElemId,
        fp: RefId,
        rt: TemplateId,
        g: ElemId,
        out: &mut Vec<RefId>,
    ) -> Result<()> {
        let children = self.rd.referent_row(rt, g).children.clone();
        for child in children {
            let (q, element) = match child {
                Child::Text(s) => {
                    if self.rd.dast.strings.get(s).trim().is_empty() {
                        continue;
                    }
                    return Err(Error::Unsupported(
                        "<repeat for> over a <group> holding text".into(),
                    ));
                }
                Child::Elem(x) if is_plain_group(self.rd.referent_row(rt, x)) => {
                    self.group_item_refs(t, e, fp, rt, x, out)?;
                    continue;
                }
                Child::Elem(x) => {
                    let display = format!(
                        "(item of {})",
                        display_of(self.rd.dast, &self.ar.refs[fp.index()])
                    );
                    let q = self.ar.push_ref(RefPlan::made(
                        0,
                        vec![Step::Elem(x)],
                        None,
                        RefDisplay::Spelled(display.into()),
                    ));
                    (q, true)
                }
                Child::Macro(id) => {
                    let node = self.rd.ref_children(rt)[id.index()].node;
                    let scope = self.rd.child_scope(rt, g);
                    match self.rd.plan_ref_naming(&mut self.ar, rt, scope, node) {
                        Ok(q) => (q, false),
                        // One that names nothing is no item: its own
                        // error is at it (DIAGNOSTICS-2.4).
                        Err(Error::UnknownName(_)) => continue,
                        Err(err) => return Err(err),
                    }
                }
            };
            // An item planned where the group sits is read from the
            // repeat through the group's path.
            let q = if rt != t {
                self.rd.rebase_ref_through(&mut self.ar, fp, q)
            } else {
                q
            };
            let piece = if element {
                ListPiece::Element(q)
            } else {
                ListPiece::Reference(q)
            };
            for entry in self.list_entries(t, e, vec![piece], f64::INFINITY)? {
                let ListEntry::Ref(p) = entry else {
                    unreachable!("a reference splices references")
                };
                out.push(p);
            }
        }
        Ok(())
    }
}

/// Whether row `el` is a `<group>` that is no choice: a container whose
/// children are its items.
pub(super) fn is_plain_group(el: &Elem) -> bool {
    el.component_type.plays(Role::Group) && matches!(el.body, Body::Plain)
}
