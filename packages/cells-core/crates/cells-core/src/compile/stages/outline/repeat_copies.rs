//! Copies of repeats (COPIES-1.10): `<repeat copy="$r"/>` and a bare `$r`
//! naming a repeat are the repeat rebuilt from its DoenetML where the copy
//! stands. Each gets a body of its own, outlined from the referent's
//! children as if written there, then the children written inside the
//! copy, added to every iteration; an attribute the copy does not write is
//! the referent's ([`Elem::attr_node`]). Nothing is shared with the
//! referent's iterations.

use super::Outlining;
use crate::compile::*;

/// Whether a copy of an element of type `ty` is a rebuild of it
/// ([`Flags::rebuilt_on_copy`](crate::components::Flags::rebuilt_on_copy)).
/// Other types with iterations (a list, a sequence, a
/// `<functionIterates>`) are copied as their own rules say.
pub(super) fn rebuilt_on_copy(ty: ComponentType) -> bool {
    ty.def().flags.rebuilt_on_copy
}

/// Outlining, copies of repeats: rebuilt once every name the walk made is
/// in the table, before anything reads what they hold.
impl Outlining<'_> {
    /// Rebuild every copy of a repeat: those the walk found (`copy="$r"`)
    /// and the bare `$r` children naming one, then any their bodies hold,
    /// until none is left. A copy that fails is boxed.
    pub(super) fn rebuild_repeat_copies(&mut self) {
        let mut seen: HashSet<(TemplateId, RefChildId)> = HashSet::default();
        loop {
            let mut pending = std::mem::take(&mut self.repeat_copies);
            for (t, id) in std::mem::take(&mut self.work.macros) {
                let fresh = seen.insert((t, id));
                // A text's pieces (`$t.words`, #2988): a structure of its
                // own where the reference stands.
                if fresh && let Some(e) = self.pieces_ref(t, id) {
                    self.replace_ref_child(t, id, e);
                    continue;
                }
                if fresh && let Some(e) = self.repeat_ref(t, id) {
                    self.replace_ref_child(t, id, e);
                    // A clone of a table (`repeat_ref`) has nothing to
                    // rebuild.
                    if !self.outlined(t).elems[e.index()].cloned {
                        pending.push((t, e));
                    }
                } else {
                    self.work.macros.push((t, id));
                }
            }
            if pending.is_empty() {
                return;
            }
            for (t, e) in pending {
                if let Err(error) = self.rebuild_repeat(t, e) {
                    self.boxes
                        .box_in_place(&self.settled.templates, &mut self.tables, t, e, error);
                }
            }
        }
    }

    /// The copy a bare `$ref` child `id` makes when it names a repeat
    /// (no prop, no index): an element of the repeat's type where the
    /// reference stands, its node the reference's, so its iterations are
    /// keyed apart from the referent's.
    fn repeat_ref(&mut self, t: TemplateId, id: RefChildId) -> Option<ElemId> {
        let site = self
            .outlined(t)
            .sites
            .iter()
            .any(|s| matches!(s.child, Child::Macro(k) if k == id));
        let RefChild {
            node: m,
            owner,
            has_index,
        } = self.outlined(t).ref_children[id.index()];
        if site || self.boxes.prior.contains(&m) {
            return None;
        }
        let scope = owner.map_or(ROOT_SCOPE, |e| self.rd().child_scope(t, e));
        let n = self.ar.refs.len();
        // Planned without recording anything: this runs before lists
        // settle, so a path through one (`$l.numItems`) may not resolve
        // yet, and is planned again once it does.
        let p = Reader::new(self.dast, &self.settled)
            .plan_ref_naming(&mut self.ar, t, scope, m)
            .ok();
        let target = p.and_then(|p| {
            let plan = &self.ar.refs[p.index()];
            if plan.prop.is_some() || !plan.entries.is_empty() || plan.names_nothing() {
                return None;
            }
            // An index only on the way to a select's one option, whose
            // element is the same in every pick (`$o[2].r`, #3901).
            let (rt, re) = if has_index {
                self.rd().one_option_target(&self.ar, p)?
            } else {
                self.rd().static_target(&self.ar, t, p)?
            };
            (self.rebuilds(rt, re) || self.derived(rt, re)).then(|| {
                (
                    p,
                    self.outlined(rt).elems[re.index()].component_type,
                    self.derived(rt, re),
                )
            })
        });
        let Some((p, component_type, derived)) = target else {
            self.ar.truncate_refs(n);
            return None;
        };
        let e = self
            .push_elem(t, m, component_type, StrId::NONE, scope)
            .expect("an element with no name is no duplicate");
        {
            let el = &mut self.outlined_mut(t).elems[e.index()];
            el.extend = Some(p);
            el.copy = CopyKind::Copy;
        }
        // One whose items follow its table (ADR 0091: a structural
        // `<sequence>`, a `<lorem>`) has no DoenetML to rebuild: it is a
        // clone of the referent's table with an item of its own, as in a
        // copied container, showing the same entries (CORE-REQUESTS row 13).
        if derived {
            {
                let el = &mut self.outlined_mut(t).elems[e.index()];
                el.copy = CopyKind::Extend;
                el.cloned = true;
            }
            if self.clone_item_body(t, e).is_err() {
                self.ar.truncate_refs(n);
                return None;
            }
        }
        crate::compile::read::record_read(&mut self.work.reads, t, e, p);
        self.work.to_plan.push((t, e));
        Some(e)
    }

    /// Each iteration of a repeat written in a typed list that is one bare
    /// reference to something outside it (`<numberList><repeat …>$ns[$j]
    /// </repeat></numberList>`, CORE-REQUESTS row 175): an element of the
    /// list's entry type extending the reference where it stands, as
    /// `<number extend="$ns[$j]"/>` would be, so each iteration is one
    /// entry of its type.
    pub(super) fn wrap_bare_iterations(&mut self) {
        for (t, id) in std::mem::take(&mut self.work.macros) {
            let e = self.bare_iteration(t, id);
            match e {
                Some(e) => self.replace_ref_child(t, id, e),
                None => self.work.macros.push((t, id)),
            }
        }
    }

    /// The element [`Self::wrap_bare_iterations`] makes for `$ref` child
    /// `id` of template `t`, or None where it is no such iteration.
    fn bare_iteration(&mut self, t: TemplateId, id: RefChildId) -> Option<ElemId> {
        let d = self.dast;
        let RefChild { node: m, owner, .. } = self.outlined(t).ref_children[id.index()];
        if owner.is_some()
            || self.boxes.prior.contains(&m)
            || self
                .outlined(t)
                .sites
                .iter()
                .any(|s| matches!(s.child, Child::Macro(k) if k == id))
        {
            return None;
        }
        // The iteration holds the reference alone.
        let mut kids = self.outlined(t).children.iter().filter(|c| match c {
            Child::Text(s) => !d.strings.get(*s).trim().is_empty(),
            _ => true,
        });
        if !matches!((kids.next(), kids.next()), (Some(&Child::Macro(k)), None) if k == id) {
            return None;
        }
        // Of a repeat written in a typed list.
        let (pt, rep) = self.outlined(t).parent?;
        if !matches!(self.outlined(pt).elems[rep.index()].body, Body::Repeat { template } if template == t)
        {
            return None;
        }
        let list = ElemId::below(self.outlined(pt).elems.len()).find(|&l| {
            self.outlined(pt).elems[l.index()]
                .children
                .iter()
                .any(|c| matches!(c, Child::Elem(x) if *x == rep))
        })?;
        let list_ty = self.outlined(pt).elems[list.index()].component_type;
        if !crate::components::values::list::holds_sources(list_ty) {
            return None;
        }
        let crate::components::TypeDecl::ListOf(entry) = list_ty.type_decl() else {
            return None;
        };
        let n = self.ar.refs.len();
        let p = Reader::new(self.dast, &self.settled)
            .plan_ref_naming(&mut self.ar, t, ROOT_SCOPE, m)
            .ok()
            .filter(|&p| self.ar.refs[p.index()].hops > 0);
        let Some(p) = p else {
            self.ar.truncate_refs(n);
            return None;
        };
        let e = self
            .push_elem(t, m, entry, StrId::NONE, ROOT_SCOPE)
            .expect("an element with no name is no duplicate");
        {
            let el = &mut self.outlined_mut(t).elems[e.index()];
            el.extend = Some(p);
            el.copy = CopyKind::Extend;
        }
        crate::compile::read::record_read(&mut self.work.reads, t, e, p);
        self.work.to_plan.push((t, e));
        Some(e)
    }

    /// Each option, case or iteration that holds one bare reference
    /// (`<option>$nl</option>`), of a choice or repeat an index in the
    /// DoenetML reaches into: an element extending what the reference
    /// names where it stands, as `<list extend="$nl"/>` would be, so the
    /// index reads into that component as into one written there
    /// (LISTS-2.4, CHOICES-1.8, #4584).
    pub(super) fn wrap_indexed_refs(&mut self) {
        let names = self.names_indexed();
        if names.is_empty() {
            return;
        }
        for (t, id) in std::mem::take(&mut self.work.macros) {
            match self.indexed_ref(t, id, &names) {
                Some(e) => self.replace_ref_child(t, id, e),
                None => self.work.macros.push((t, id)),
            }
        }
    }

    /// The names an index follows in the DoenetML (`$s[2]`, `$cc.s[2]`),
    /// and those the elements of these names stand for by a reference
    /// alone (`s` of `<group name="g">$s</group>` where `$g[2]` is
    /// written).
    fn names_indexed(&self) -> HashSet<String> {
        let d = self.dast;
        let mut names: HashSet<String> = HashSet::default();
        for i in 0..d.len() {
            let n = NodeId::from_index(i);
            if d.kind(n) != NodeKind::Macro || !d.macro_has_index(n) {
                continue;
            }
            for (part, &name) in d.macro_parts(n).zip(d.macro_path(n)) {
                if d.part_indices(part).next().is_some() {
                    names.insert(d.strings.get(name).trim().to_string());
                }
            }
        }
        if names.is_empty() {
            return names;
        }
        // Through references, a few deep.
        for _ in 0..8 {
            let mut more = Vec::new();
            let mut add = |m: NodeId| {
                if let Some(&last) = d.macro_path(m).last() {
                    let name = d.strings.get(last).trim();
                    if !names.contains(name) {
                        more.push(name.to_string());
                    }
                }
            };
            for tpl in &self.settled.templates {
                for (i, el) in tpl.elems.iter().enumerate() {
                    if el.name == StrId::NONE || !names.contains(d.strings.get(el.name).trim()) {
                        continue;
                    }
                    let e = ElemId::from_index(i);
                    if el.node != NodeId::NONE
                        && let Some(a) = ["extend", "copy"]
                            .iter()
                            .find_map(|k| d.attr_peek(el.node, k))
                    {
                        d.attr_children(a)
                            .iter()
                            .filter(|&&c| d.kind(c) == NodeKind::Macro)
                            .for_each(|&c| add(c));
                    }
                    tpl.ref_children
                        .iter()
                        .filter(|r| r.owner == Some(e))
                        .for_each(|r| add(r.node));
                    let held: &[TemplateId] = match &el.body {
                        Body::Repeat { template } => std::slice::from_ref(template),
                        Body::Choice(c) => &self.settled.choices[c.index()].branches,
                        _ => &[],
                    };
                    for &b in held {
                        self.outlined(b)
                            .ref_children
                            .iter()
                            .filter(|r| r.owner.is_none())
                            .for_each(|r| add(r.node));
                    }
                }
            }
            if more.is_empty() {
                break;
            }
            names.extend(more);
        }
        names
    }

    /// The element [`Self::wrap_indexed_refs`] makes for `$ref` child `id`
    /// of template `t`, or None where it makes none.
    fn indexed_ref(
        &mut self,
        t: TemplateId,
        id: RefChildId,
        names: &HashSet<String>,
    ) -> Option<ElemId> {
        let d = self.dast;
        let RefChild { node: m, owner, .. } = self.outlined(t).ref_children[id.index()];
        let (pt, pe) = self.outlined(t).parent?;
        let of = &self.outlined(pt).elems[pe.index()];
        if owner.is_some()
            || self.boxes.prior.contains(&m)
            || !matches!(of.body, Body::Repeat { .. } | Body::Choice(_))
            || of.name == StrId::NONE
            || !names.contains(d.strings.get(of.name).trim())
            || self
                .outlined(t)
                .sites
                .iter()
                .any(|s| matches!(s.child, Child::Macro(k) if k == id))
        {
            return None;
        }
        // It holds the reference alone, a setup aside.
        let mut kids = self.outlined(t).children.iter().filter(|c| match c {
            Child::Text(s) => !d.strings.get(*s).trim().is_empty(),
            c => !self.rd().never_shown(t, c),
        });
        if !matches!((kids.next(), kids.next()), (Some(&Child::Macro(k)), None) if k == id) {
            return None;
        }
        let n = self.ar.refs.len();
        let made = Reader::new(self.dast, &self.settled)
            .plan_ref_naming(&mut self.ar, t, ROOT_SCOPE, m)
            .ok()
            .and_then(|p| {
                let plan = &self.ar.refs[p.index()];
                if plan.prop.is_some() || !plan.entries.is_empty() || plan.names_nothing() {
                    return None;
                }
                // One element, written, reached through no cell's index.
                let plain = plan.steps.iter().all(|s| match s {
                    Step::Elem(_) => true,
                    Step::Iter(ip) => ip.constant_value().is_some(),
                    _ => false,
                }) && matches!(plan.steps.last(), Some(Step::Elem(_)));
                if !plain {
                    return None;
                }
                let (Some(_), Some((rt, r))) = self.rd().ref_target(&self.ar, t, p).ok()? else {
                    return None;
                };
                let el = &self.outlined(rt).elems[r.index()];
                let ty = el.component_type;
                (el.node != NodeId::NONE
                    && matches!(el.body, Body::Plain)
                    && ty.copyable()
                    && !ty.container()
                    && !ty.symbolic()
                    && ty.def().machinery.is_none()
                    && !self.tables[rt.index()].is_box(r))
                .then_some((p, ty))
            });
        let Some((p, ty)) = made else {
            self.ar.truncate_refs(n);
            return None;
        };
        let e = self
            .push_elem(t, m, ty, StrId::NONE, ROOT_SCOPE)
            .expect("an element with no name is no duplicate");
        {
            let el = &mut self.outlined_mut(t).elems[e.index()];
            el.extend = Some(p);
            el.copy = CopyKind::Extend;
        }
        crate::compile::read::record_read(&mut self.work.reads, t, e, p);
        self.work.to_plan.push((t, e));
        Some(e)
    }

    /// The structure a bare `$ref` child `id` naming a text's
    /// `characters`, `words` or `list` (no index) stands as (#2988): an
    /// element playing [`Role::TextPieces`] extending the reference, its
    /// node the reference's, planned as one with the reference its child.
    fn pieces_ref(&mut self, t: TemplateId, id: RefChildId) -> Option<ElemId> {
        let site = self
            .outlined(t)
            .sites
            .iter()
            .any(|s| matches!(s.child, Child::Macro(k) if k == id));
        let RefChild {
            node: m,
            owner,
            has_index,
        } = self.outlined(t).ref_children[id.index()];
        if site || has_index || self.boxes.prior.contains(&m) {
            return None;
        }
        let scope = owner.map_or(ROOT_SCOPE, |e| self.rd().child_scope(t, e));
        let n = self.ar.refs.len();
        let p = Reader::new(self.dast, &self.settled)
            .plan_ref_naming(&mut self.ar, t, scope, m)
            .ok()
            .filter(|&p| {
                let plan = &self.ar.refs[p.index()];
                plan.entries.is_empty()
                    && plan.prop.is_some_and(|rp| {
                        crate::components::operators::split::pieces::split_of(rp.of, &rp.name())
                            .is_some()
                    })
            });
        let Some(p) = p else {
            self.ar.truncate_refs(n);
            return None;
        };
        let e = self
            .push_elem(t, m, Role::TextPieces.ty(), StrId::NONE, scope)
            .expect("an element with no name is no duplicate");
        {
            let el = &mut self.outlined_mut(t).elems[e.index()];
            el.extend = Some(p);
            el.copy = CopyKind::Extend;
        }
        // Its body: one piece, a text, per iteration.
        self.add_item_body(t, e);
        crate::compile::read::record_read(&mut self.work.reads, t, e, p);
        self.work.to_plan.push((t, e));
        Some(e)
    }

    /// Whether element `e` of template `t` is a repeat a copy rebuilds: one
    /// with a body written in its DoenetML, written or itself rebuilt, and
    /// not boxed.
    fn rebuilds(&self, t: TemplateId, e: ElemId) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        let ty = el.component_type;
        // Written, or rebuilt from what is written (a repeat in a copy
        // that is copied again, #3868).
        (el.node != NodeId::NONE || el.source != NodeId::NONE)
            && !el.cloned
            && rebuilt_on_copy(ty)
            && !self.tables[t.index()].is_box(e)
    }

    /// Whether element `e` of template `t` is a written repeat whose items
    /// follow its table alone (ADR 0091), not boxed.
    fn derived(&self, t: TemplateId, e: ElemId) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        el.node != NodeId::NONE
            && !el.cloned
            && el.component_type.def().flags.derived_items
            && matches!(el.body, Body::Repeat { .. })
            && !self.tables[t.index()].is_box(e)
    }

    /// The repeat node element `e` of template `t` is built from: its
    /// source when it is rebuilt, else its own.
    pub(super) fn source_node(&self, t: TemplateId, e: ElemId) -> NodeId {
        let el = &self.outlined(t).elems[e.index()];
        if el.source != NodeId::NONE {
            el.source
        } else {
            el.node
        }
    }

    /// Give copy `e` of template `t` its body: the referent's children
    /// outlined into a template of its own, with the iteration names it or
    /// the referent gives, then the children written inside the copy.
    pub(super) fn rebuild_repeat(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        self.rebuild_repeat_of(t, e, None)
    }

    /// [`Self::rebuild_repeat`], of repeat `known` when the caller knows
    /// which its extend names: a case's element through the path a copy
    /// of a conditional's interface name takes (ADR 0143, decision 3),
    /// which names no one repeat by itself.
    pub(super) fn rebuild_repeat_of(
        &mut self,
        t: TemplateId,
        e: ElemId,
        known: Option<(TemplateId, ElemId)>,
    ) -> Result<()> {
        let d = self.dast;
        let not_a_repeat = || {
            Error::Banned(
                "a copy of a repeat must name one repeat written in the source, not one a choice shows"
                    .into(),
            )
        };
        let planned = self.ar.refs.len();
        let p = match self.outlined(t).elems[e.index()].extend {
            Some(p) => p,
            None => {
                // Planned without recording anything, so a path the copy
                // cannot take (through what a case shows) is the copy's
                // error alone.
                let Elem {
                    node, name_scope, ..
                } = self.outlined(t).elems[e.index()];
                if d.extend_attr_count(node) > 1 {
                    return Err(Error::Banned(
                        "more than one of extend, copy and copyWithState on one element".into(),
                    ));
                }
                let m = d
                    .attr(node, "extend")
                    .and_then(|a| self.rd().single_macro(a))
                    .ok_or_else(not_a_repeat)?;
                Reader::new(d, &self.settled)
                    .plan_ref_naming(&mut self.ar, t, name_scope, m)
                    .map_err(|_| not_a_repeat())?
            }
        };
        let plan = &self.ar.refs[p.index()];
        let target = (plan.prop.is_none() && plan.entries.is_empty())
            .then(|| {
                known
                    .or_else(|| self.rd().static_target(&self.ar, t, p))
                    // A bare `$o[2].r` shows the repeat in a select's one
                    // option; a `<repeat extend>` of one branch stays an
                    // error (#3901).
                    .or_else(|| {
                        let own = self.outlined(t).elems[e.index()].node;
                        (own != NodeId::NONE && d.kind(own) == NodeKind::Macro)
                            .then(|| self.rd().one_option_target(&self.ar, p))
                            .flatten()
                    })
            })
            .flatten()
            .filter(|&(rt, re)| self.rebuilds(rt, re));
        let Some((rt, re)) = target else {
            // What it planned is no read: a path through a choice, for
            // one, binds nothing of its interface.
            // Through what a choice shows: no repeat written in the source
            // (`doenet-e0071`).
            // A reference already in error (an index past a select's
            // picks, DIAGNOSTICS-2.7) keeps that error alone.
            let node = self.ar.refs[p.index()].node;
            let through_choice = self.ar.refs[p.index()]
                .steps
                .iter()
                .any(|s| matches!(s, Step::Iface(..)))
                && !self
                    .ar
                    .warnings
                    .iter()
                    .any(|w| w.node == Some(node) && w.kind == crate::diagnostics::Kind::Error);
            let written = if node != NodeId::NONE && d.kind(node) == NodeKind::Macro {
                format!("${}", d.macro_written(node))
            } else {
                format!("${}", self.ar.ref_display(d, p))
            };
            self.ar.truncate_refs(planned);
            self.outlined_mut(t).elems[e.index()].extend = None;
            if through_choice {
                return Err(Error::OnlyFromItsTag {
                    tag: "repeat".into(),
                    written,
                });
            }
            return Err(not_a_repeat());
        };
        self.outlined_mut(t).elems[e.index()].extend = Some(p);
        // An extend is the same repeat again (REFERENCES-1.9): what would
        // make other iterations, an attribute that decides them or
        // content of its own, is an error at it.
        let own = self.outlined(t).elems[e.index()].node;
        if self.outlined(t).elems[e.index()].copy == CopyKind::Extend
            && own != NodeId::NONE
            && d.kind(own) == NodeKind::Element
        {
            let referent = format!("${}", self.ar.ref_display(d, p));
            let tag = d.str(own).to_string();
            const DECIDING: &[&str] = &[
                "for",
                "from",
                "to",
                "step",
                "length",
                "exclude",
                "type",
                "valueName",
                "indexName",
            ];
            if let Some(attribute) = d
                .attrs(own)
                .map(|a| d.attr_name(a))
                .find(|n| DECIDING.iter().any(|k| k.eq_ignore_ascii_case(n)))
            {
                return Err(Error::ExtendAttributeChangesContent {
                    attribute: attribute.to_string(),
                    referent,
                    tag,
                });
            }
            if d.children(own).iter().any(|&k| match d.kind(k) {
                NodeKind::Text => !d.str(k).trim().is_empty(),
                NodeKind::Other => false,
                _ => true,
            }) {
                return Err(Error::ExtendChildrenChangeContent { referent, tag });
            }
        }
        let source = self.source_node(rt, re);
        // A copy inside what it copies would rebuild itself without end.
        let mut up = t;
        while let Some((pt, pe)) = self.outlined(up).parent {
            if self.source_node(pt, pe) == source {
                return Err(Error::Cycle(self.rd().elem_label(t, e)));
            }
            up = pt;
        }
        let ty = self.outlined(rt).elems[re.index()].component_type;
        {
            let el = &mut self.outlined_mut(t).elems[e.index()];
            el.component_type = ty;
            el.planned_as = ty;
            el.source = source;
        }
        let name_of = |this: &Self, attr: &str| {
            (own != NodeId::NONE)
                .then(|| this.rd().attr_name_str(own, attr))
                .flatten()
                .or_else(|| this.rd().attr_name_str(source, attr))
        };
        let sub = self.push_template(Some((t, e)));
        let declared = ty.def().item.map(|item| item.ty);
        let value_type = declared.unwrap_or_else(|| Role::Item.ty());
        if declared.is_some() && !ty.def().children.built() {
            let it = self.add_synthetic(sub, value_type, StrId::NONE);
            self.outlined_mut(sub).children = vec![Child::Elem(it)];
            self.add_item_body(sub, it);
        } else {
            // The iteration names the source gives, which children written
            // in the copy don't see (NAMES-1.4).
            let mut from_source = Vec::new();
            let own_names = |this: &Self, attr: &str| {
                own != NodeId::NONE && this.rd().attr_name_str(own, attr).is_some()
            };
            if let Some(vn) = name_of(self, "valueName") {
                let x = self.add_synthetic(sub, value_type, vn);
                if !own_names(self, "valueName") {
                    from_source.push(x);
                }
                if ty.def().machinery == Some(Machinery::RepeatFor) {
                    self.repeat_items.push((t, e));
                }
            }
            // An index of the value's name is not named (REPEATS-1.1).
            if let Some(iname) = name_of(self, "indexName")
                && name_of(self, "valueName") != Some(iname)
            {
                let x = self.add_synthetic(sub, Role::Index.ty(), iname);
                if !own_names(self, "indexName") {
                    from_source.push(x);
                }
            }
            let keep = self.keeps_blank(source);
            let mut kids = self.add_children(sub, None, ROOT_SCOPE, d.children(source), keep);
            // A copy of a copy: the children written inside each copy on
            // the way, the nearest the source first (COPIES-1.10).
            let mut between = Vec::new();
            let (mut at_t, mut at_e) = (rt, re);
            for _ in 0..16 {
                let row = &self.outlined(at_t).elems[at_e.index()];
                if row.source == NodeId::NONE || row.node == NodeId::NONE || row.node == source {
                    break;
                }
                between.push(row.node);
                let Some(q) = row.extend else { break };
                match self.rd().static_target(&self.ar, at_t, q) {
                    Some(next) => (at_t, at_e) = next,
                    None => break,
                }
            }
            for &n in between.iter().rev() {
                if d.kind(n) == NodeKind::Element {
                    kids.extend(self.add_children(sub, None, ROOT_SCOPE, d.children(n), keep));
                }
            }
            // The children written inside the copy, added to every
            // iteration, as if written at the end of the template.
            if own != NodeId::NONE && d.kind(own) == NodeKind::Element {
                kids.extend(self.add_children(sub, None, ROOT_SCOPE, d.children(own), keep));
                if !from_source.is_empty() {
                    let mut macros = crate::fx::HashSet::default();
                    let mut stack: Vec<NodeId> = d.children(own).to_vec();
                    while let Some(n) = stack.pop() {
                        if d.kind(n) == NodeKind::Macro {
                            macros.insert(n);
                        }
                        stack.extend_from_slice(d.children(n));
                        for a in d.attrs(n) {
                            stack.extend_from_slice(d.attr_children(a));
                        }
                        for part in d.macro_parts(n) {
                            for index in d.part_indices(part) {
                                stack.extend_from_slice(index);
                            }
                        }
                    }
                    self.settled.copy_written.insert(sub, (macros, from_source));
                }
            }
            let blank =
                |k: &Child| matches!(k, Child::Text(s) if d.strings.get(*s).trim().is_empty());
            while kids.last().is_some_and(blank) {
                kids.pop();
            }
            let lead = kids.iter().take_while(|k| blank(k)).count();
            kids.drain(..lead);
            self.outlined_mut(sub).children = kids;
        }
        self.outlined_mut(t).elems[e.index()].body = Body::Repeat { template: sub };
        self.link_rebuilt_iterations(t, e, p, sub, rt, re);
        Ok(())
    }

    /// The iterations of rebuilt repeat `e` of template `t` (body `sub`,
    /// `extend` `p`), when it shows the repeat `re` of template `rt`
    /// again: an `extend` (in a copied container too) or a bare `$r`
    /// (REFERENCES-1.9). Each component of its iteration `i`, written in
    /// the same DoenetML, extends its counterpart in the repeat's
    /// iteration `i`, so they are one: one state, the same draws, and a
    /// write to either is the repeat's. A `copy` makes new iterations and
    /// is left as rebuilt. A component with a body of its own (a select,
    /// a repeat) or in a template inside an iteration has no counterpart
    /// reached this way and stays its own; planning refuses the repeat if
    /// it holds state (`refuse_stateful_extends`).
    fn link_rebuilt_iterations(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        sub: TemplateId,
        rt: TemplateId,
        re: ElemId,
    ) {
        let d = self.dast;
        let el = &self.outlined(t).elems[e.index()];
        let bare = el.node != NodeId::NONE && d.kind(el.node) == NodeKind::Macro;
        if !(el.copy == CopyKind::Extend || bare) {
            return;
        }
        let Body::Repeat { template: ob } = self.outlined(rt).elems[re.index()].body else {
            return;
        };
        let base = self.ar.refs[p.index()].clone();
        if base.steps.iter().any(|s| match s {
            Step::Iter(ix) | Step::Item(_, ix) => {
                ix.terms.iter().any(|t| matches!(t, IndexTerm::Cell(..)))
            }
            _ => false,
        }) {
            return;
        }
        self.link_rows(&base, sub, ob, &[]);
    }

    /// [`Self::link_rebuilt_iterations`] for rebuilt template `sub`,
    /// whose counterpart in the source is `ob`, reached from the source
    /// repeat `base` names through the repeats `inner` of the source's
    /// iterations, outermost first: each plain component extends its
    /// counterpart, and a repeat in an iteration links its own iterations
    /// the same way, one level down (references.md, an extend of a repeat
    /// of points in a repeat).
    fn link_rows(&mut self, base: &RefPlan, sub: TemplateId, ob: TemplateId, inner: &[ElemId]) {
        let by_node: HashMap<NodeId, ElemId> = self
            .outlined(ob)
            .elems
            .iter()
            .enumerate()
            .filter(|(_, x)| x.node != NodeId::NONE)
            .map(|(i, x)| (x.node, ElemId::from_index(i)))
            .collect();
        let depth = inner.len() as u32 + 1;
        for y in ElemId::below(self.outlined(sub).elems.len()) {
            let node = self.outlined(sub).elems[y.index()].node;
            let Some(&x) = by_node.get(&node) else {
                continue;
            };
            match (
                &self.outlined(sub).elems[y.index()].body,
                &self.outlined(ob).elems[x.index()].body,
            ) {
                (Body::Plain, Body::Plain) => {}
                // A repeat in an iteration: its iterations linked to its
                // counterpart's in the source's iteration of the same
                // position.
                (&Body::Repeat { template: ys }, &Body::Repeat { template: xs }) => {
                    let mut deeper = inner.to_vec();
                    deeper.push(x);
                    self.link_rows(base, ys, xs, &deeper);
                    continue;
                }
                // One with a body of its own (a select's picks) is not
                // reached by an alias of its ports: it stays its own,
                // refused if it draws (decision 3).
                _ => continue,
            }
            let mut steps: Vec<Step> = base.steps.iter().map(|s| s.shifted(depth)).collect();
            for (i, &r) in inner.iter().enumerate() {
                steps.push(Step::Iter(IndexPlan {
                    terms: vec![IndexTerm::Iter(depth - 1 - i as u32)],
                }));
                steps.push(Step::Elem(r));
            }
            steps.push(Step::Iter(IndexPlan {
                terms: vec![IndexTerm::Iter(0)],
            }));
            steps.push(Step::Elem(x));
            let link = self.ar.push_ref(RefPlan::made(
                base.hops + depth,
                steps,
                None,
                RefDisplay::Spelled("(the repeat's iteration)".into()),
            ));
            let row = &mut self.outlined_mut(sub).elems[y.index()];
            row.extend = Some(link);
            row.cloned = true;
            row.copy = CopyKind::Extend;
            self.work.clones.linked.insert((sub, y), (ob, x));
            crate::compile::read::record_read(&mut self.work.reads, sub, y, link);
        }
    }
}
