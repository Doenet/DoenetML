//! Outlining, a property after an entry of a list (`$l[2].matrixSize`,
//! LISTS-1.4, #4378): an entry is one cell of its list's row, which holds
//! no property of its own. A hidden component of the entry's type extends
//! it, as `<math extend="$l[2]"/>` would, and the path after the index is
//! read from that one. So is a property of a repeat's item that is such a
//! cell (`$v.latex`, `$v.isNumeric`, #2987).

use super::Outlining;
use crate::compile::read::{Reader, named_entry};
use crate::compile::*;
use crate::components::{
    ComponentType, EntryKind, ListShape, PropAt, PropSel, Role, entry_item_type,
};
use crate::error::Error;

/// Properties that are the entry's own state, not what its value has: one a
/// hidden component answered for would not be the entry's.
const OF_THE_ROW: [&str; 11] = [
    "anchor",
    "anchorX",
    "anchorY",
    "positionFromAnchor",
    "draggable",
    "fixed",
    "fixLocation",
    "hide",
    "hidden",
    "styleNumber",
    "layer",
];

impl Outlining<'_> {
    /// The hidden component of each entry whose property a reference reads
    /// and no path reaches otherwise.
    pub(super) fn add_entry_rows(&mut self) {
        let d = self.dast;
        // An index, and a name after it.
        let named_after = |n: NodeId| {
            d.kind(n) == NodeKind::Macro
                && d.macro_parts(n)
                    .skip_while(|&p| d.part_indices(p).next().is_none())
                    .nth(1)
                    .is_some()
        };
        // A name after a repeat's item.
        let after_item = |n: NodeId, items: &[StrId]| {
            !items.is_empty()
                && d.kind(n) == NodeKind::Macro
                && matches!(d.macro_path(n), [item, _, ..] if items.contains(item))
        };
        for t in 0..self.settled.templates.len() {
            let t = TemplateId::from_index(t);
            let mut found: Vec<(NodeId, ElemId)> = Vec::new();
            let items = self.rd().math_item_names(t);
            let found_in = |nodes: &[NodeId], scope: ElemId, found: &mut Vec<(NodeId, ElemId)>| {
                found.extend(
                    nodes
                        .iter()
                        .filter(|&&n| named_after(n) || after_item(n, &items))
                        .map(|&n| (n, scope)),
                )
            };
            let tpl = self.outlined(t);
            for (i, el) in tpl.elems.iter().enumerate() {
                if el.node == NodeId::NONE {
                    continue;
                }
                for a in d.attrs(el.node) {
                    found_in(d.attr_children(a), el.name_scope, &mut found);
                }
                // A case's condition is read from the conditional it is in.
                if matches!(el.body, Body::Choice(_)) {
                    for &c in d.children(el.node) {
                        if d.kind(c) == NodeKind::Element {
                            for a in d.attrs(c) {
                                let scope = ElemId::from_index(i);
                                found_in(d.attr_children(a), scope, &mut found);
                            }
                        }
                    }
                }
                if matches!(el.body, Body::Plain) {
                    let scope = self.rd().child_scope(t, ElemId::from_index(i));
                    found_in(d.children(el.node), scope, &mut found);
                }
            }
            for rc in &tpl.ref_children {
                let scope = rc.owner.map_or(ROOT_SCOPE, |e| self.rd().child_scope(t, e));
                found_in(&[rc.node], scope, &mut found);
            }
            for (m, scope) in found {
                self.add_entry_row(t, scope, m, None);
                // The content of a value (`<math>$l[2].x</math>`) is read
                // from where the value is written.
                if scope != ROOT_SCOPE {
                    let around = self.outlined(t).elems[scope.index()].name_scope;
                    self.add_entry_row(t, around, m, Some(scope));
                }
            }
        }
    }

    /// The hidden component reference `m` of template `t` reads its
    /// property of, where its path stops at the name after an entry: the one
    /// made for scope `inner`, where that names the same entry.
    fn add_entry_row(&mut self, t: TemplateId, scope: ElemId, m: NodeId, inner: Option<ElemId>) {
        if self.settled.entry_rows.contains_key(&(t, scope, m)) {
            return;
        }
        let (planned, warned) = (self.ar.refs.len(), self.ar.warnings.len());
        let row = self.entry_row_of(t, scope, m);
        // What was walked before the row was made found none.
        if row.is_some()
            && let Some(walks) = &mut self.ar.walks
        {
            walks.remove(&(t, scope, m));
        }
        let Some((i, p, ty)) = row else {
            self.ar.warnings.truncate(warned);
            self.ar.truncate_refs(planned);
            return;
        };
        // The one made for the scope inside, where both name one entry.
        let plan = |p: RefId| {
            let r = &self.ar.refs[p.index()];
            let entry = r.entries.first();
            (r.hops, &r.steps, entry.map(|e| e.index.constant_value()))
        };
        let made = inner.and_then(|scope| self.settled.entry_rows.get(&(t, scope, m)).copied());
        if let Some((e, _)) = made
            && let Some(q) = self.outlined(t).elems[e.index()].extend
            && plan(q).2 != Some(None)
            && plan(q) == plan(p)
        {
            self.ar.warnings.truncate(warned);
            self.ar.truncate_refs(planned);
            self.settled.entry_rows.insert((t, scope, m), (e, i));
            return;
        }
        let e = self
            .push_elem(t, NodeId::NONE, ty, StrId::NONE, scope)
            .expect("an element with no name is no duplicate");
        let el = &mut self.outlined_mut(t).elems[e.index()];
        // Reported at the reference.
        el.set_source(m);
        el.extend = Some(p);
        el.copy = CopyKind::Extend;
        crate::compile::read::record_read(&mut self.work.reads, t, e, p);
        self.work.to_plan.push((t, e));
        self.settled.entry_rows.insert((t, scope, m), (e, i));
    }

    /// For [`Self::add_entry_row`]: the place of the indexed name, the plan
    /// of the entry, and the type of the component it is.
    fn entry_row_of(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<(usize, RefId, ComponentType)> {
        let d = self.dast;
        let rd = Reader::new(self.dast, &self.settled);
        let warned = self.ar.warnings.len();
        let refused = rd.plan_ref_naming(&mut self.ar, t, scope, m).err()?;
        if let Error::UnknownProp { .. } = refused {
            self.ar.warnings.truncate(warned);
            return rd.item_with_type(&mut self.ar, t, scope, m);
        }
        if !matches!(refused, Error::PathTooDeep(_)) {
            return None;
        }
        // What the walk of the entry alone says is said once.
        self.ar.warnings.truncate(warned);
        let i = d
            .macro_parts(m)
            .position(|p| d.part_indices(p).next().is_some())?;
        let after = d.strings.get(*d.macro_path(m).get(i + 1)?).trim();
        if OF_THE_ROW.iter().any(|p| p.eq_ignore_ascii_case(after)) {
            return None;
        }
        let (p, ty) = rd.entry_with_type(&mut self.ar, t, scope, m, i + 1)?;
        if ty.resolve_prop(after).is_none() && ty.prop_type(after).is_none() {
            return None;
        }
        Some((i, p, ty))
    }
}

impl Reader<'_> {
    /// The names of the items, each a math value, of the repeats template
    /// `t` is in.
    fn math_item_names(&self, mut t: TemplateId) -> Vec<StrId> {
        let mut names = Vec::new();
        loop {
            let tpl = self.outlined(t);
            if let Some(item) = tpl.elems.first()
                && item.node == NodeId::NONE
                && item.component_type.plays(Role::MathValue)
                && item.name != StrId::NONE
            {
                names.push(item.name);
            }
            match tpl.parent {
                Some((up, _)) => t = up,
                None => return names,
            }
        }
    }

    /// For [`Outlining::entry_row_of`], where reference `m` names a
    /// property of a repeat's item, a math value: the item.
    fn item_with_type(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<(usize, RefId, ComponentType)> {
        let d = self.dast;
        let after = d.strings.get(*d.macro_path(m).get(1)?).trim();
        if OF_THE_ROW.iter().any(|p| p.eq_ignore_ascii_case(after)) {
            return None;
        }
        let p = self.plan_names(ar, t, scope, m, 1).ok()?;
        let plan = &ar.refs[p.index()];
        let &[Step::Elem(e)] = &plan.steps[..] else {
            return None;
        };
        let at = self.template_up(t, plan.hops);
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || e.index() != 0
            || self.elem(at, e).node != NodeId::NONE
            || !self.elem(at, e).component_type.plays(Role::MathValue)
        {
            return None;
        }
        let ty = entry_item_type(EntryKind::Math)?;
        let has = match named_entry(after) {
            Some(k) => self.item_may_have(ar, at, k),
            None => ty.resolve_prop(after).is_some() || ty.prop_type(after).is_some(),
        };
        // Extended as its value, which a math holds.
        let item = self.elem(at, e).component_type;
        let value = RefProp::named(item, item.def().default_prop?)?;
        ar.ref_mut(p).prop = Some(value);
        has.then_some((0, p, ty))
    }

    /// Whether an item of the repeat that template `t` iterates may have a
    /// coordinate `k`: one over maths one value holds (an
    /// eigenDecomposition's eigenvectors, a matrix's rows, #2965), or a
    /// list of maths written with one that has it, or not written with its
    /// entries. A scalar has none (LISTS-1.3).
    fn item_may_have(&self, ar: &mut Arenas, t: TemplateId, k: i64) -> bool {
        let Some((pt, pe)) = self.outlined(t).parent else {
            return false;
        };
        let el = self.elem(pt, pe);
        let (node, scope) = (el.node, el.name_scope);
        let Some(m) = (node != NodeId::NONE)
            .then(|| self.dast.attr_peek(node, "for"))
            .flatten()
            .and_then(|a| self.single_macro(a))
        else {
            return false;
        };
        let (planned, warned) = (ar.refs.len(), ar.warnings.len());
        let over = self.plan_ref_naming(ar, pt, scope, m).ok();
        let may = over.is_some_and(|q| match ar.refs[q.index()].prop {
            Some(rp) => crate::components::derived::maths_count(&rp).is_some(),
            None => self.static_target(ar, pt, q).is_some_and(|(rt, re)| {
                let list = self.elem(rt, re);
                crate::compile::stages::plan::in_written_order(list.component_type)
                    && self.own_entry_kind(list.component_type, list.node) == Some(EntryKind::Math)
                    && self
                        .most_written_entries(ar, rt, re)
                        .is_none_or(|n| i64::try_from(n).is_ok_and(|n| k <= n))
            }),
        });
        ar.warnings.truncate(warned);
        ar.truncate_refs(planned);
        may
    }
}

impl crate::compile::read::SourceReader<'_> {
    /// The plan of reference `m`'s first `upto` names, where they name one
    /// entry of a list of values, and the type of the component the entry
    /// is.
    pub(in crate::compile) fn entry_with_type(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
        upto: usize,
    ) -> Option<(RefId, ComponentType)> {
        let p = self.plan_names(ar, t, scope, m, upto).ok()?;
        let plan = &ar.refs[p.index()];
        let rp = plan
            .prop
            .filter(|rp| rp.sel == PropSel::At(PropAt::List) && plan.then.is_none())?;
        let [entry] = &plan.entries[..] else {
            return None;
        };
        if entry.width != 1 {
            return None;
        }
        let row = ListShape::new(rp.of, None).entry_row()?;
        // A coordinate of what a sort or a shuffle orders, whose kind isn't
        // settled yet: of points that each keep their own dimension, maths
        // (#2989, #3444). Those of two have a width of two.
        let named = |name: &StrId| {
            ["x", "y", "z", "x1", "x2", "x3"]
                .iter()
                .any(|c| c.eq_ignore_ascii_case(self.dast.strings.get(*name).trim()))
        };
        let coordinate = rp.of.resolve_prop("componentOrder").is_some()
            && self.dast.macro_path(m).get(upto).is_some_and(named);
        // What the entry holds, which a sequence's `type` says, not its tag.
        let entry = match self
            .literal_entry_kind(ar, t, p)
            .or_else(|| self.ref_value_kind(ar, t, p))
            .or_else(|| coordinate.then_some(ValueKind::Point))?
        {
            ValueKind::Number if rp.of.row_as_math(row) => EntryKind::Math,
            ValueKind::Number => EntryKind::Number,
            ValueKind::Math => EntryKind::Math,
            // A point of a sort or a shuffle that keeps each one's own
            // dimension, a math (#2989): one read as two cells has a width
            // of two.
            ValueKind::Point => EntryKind::Math,
            ValueKind::Text => EntryKind::Text,
            ValueKind::Boolean => EntryKind::Boolean,
            _ => return None,
        };
        Some((p, entry_item_type(entry)?))
    }
}
