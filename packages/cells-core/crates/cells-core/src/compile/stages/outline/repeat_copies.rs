//! Copies of repeats (COPIES-1.10): `<repeat copy="$r"/>` and a bare `$r`
//! naming a repeat are the repeat rebuilt from its DoenetML where the copy
//! stands. Each gets a body of its own, outlined from the referent's
//! children as if written there, then the children written inside the
//! copy, added to every iteration; an attribute the copy does not write is
//! the referent's ([`Elem::attr_node`]). Nothing is shared with the
//! referent's iterations.

use super::Outlining;
use crate::compile::*;
use crate::components::types::ExtendAs;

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
                if !self.extend_awaits(t, e) {
                    self.rebuild_repeat_or_box(t, e);
                }
            }
        }
    }

    /// Rebuild copy `e` of a repeat, boxed if it fails.
    pub(super) fn rebuild_repeat_or_box(&mut self, t: TemplateId, e: ElemId) {
        if let Err(error) = self.rebuild_repeat(t, e) {
            self.boxes
                .box_in_place(&self.settled.templates, &mut self.tables, t, e, error);
        }
    }

    /// The copy a bare `$ref` child `id` makes when it names a repeat
    /// (no prop, no index): an element of the repeat's type where the
    /// reference stands, its node the reference's, so its iterations are
    /// keyed apart from the referent's.
    pub(super) fn repeat_ref(&mut self, t: TemplateId, id: RefChildId) -> Option<ElemId> {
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
        // A sequence that is all an iteration holds (`$r[$n]`) is that one,
        // as by its name (#3794).
        let p = p.map(|p| match self.ar.refs[p.index()].steps.last() {
            Some(Step::Iter(ip)) if ip.is_dynamic() => {
                Reader::new(self.dast, &self.settled).sequence_of_an_iteration(&mut self.ar, t, p)
            }
            _ => p,
        });
        let target = p.and_then(|p| {
            let plan = &self.ar.refs[p.index()];
            if plan.prop.is_some() || !plan.entries.is_empty() || plan.names_nothing() {
                return None;
            }
            // Every item by its name (`$rp.vertices`) is a list of them
            // (`make_drawn_refs`), no copy of what makes them.
            if self.rd().names_all_items(&self.ar, t, p).is_some() {
                return None;
            }
            // An index only on the way to a select's one option, whose
            // element is the same in every pick (`$o[2].r`, #3901), or to
            // one in a repeat's iteration (`$r[2].r`).
            let (rt, re) = if has_index {
                self.rd()
                    .one_option_target(&self.ar, p)
                    .or_else(|| self.in_made_iteration(t, p))
                    // A sequence's items are as many as there are now,
                    // whichever iteration the index names.
                    .or_else(|| {
                        self.repeat_in_iteration(t, p)
                            .filter(|&(rt, re)| self.derived(rt, re))
                    })?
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
        if has_index {
            let rd = Reader::new(self.dast, &self.settled);
            rd.info_index_from_input(&mut self.ar, t, scope, p, m);
        }
        crate::compile::read::record_read(&mut self.work.reads, t, e, p);
        self.work.to_plan.push((t, e));
        Some(e)
    }

    /// Each iteration of a repeat written in a typed list that is one bare
    /// reference to something outside it, or to a property of its item (`<numberList><repeat …>$ns[$j]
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
            .filter(|&p| {
                let plan = &self.ar.refs[p.index()];
                plan.hops > 0 || plan.prop.is_some() || !plan.entries.is_empty()
            });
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
    /// (LISTS-2.4, CHOICES-1.8, #4584). So is that of a conditional a
    /// reference names, whose value is then its case's while it is shown
    /// (#4273), and of one written in a `<function>` (#5205). With `inputs`, those of inputs alone, whose types are known
    /// before the lists that read them settle.
    pub(super) fn wrap_indexed_refs(&mut self, inputs: bool) {
        let (names, whole) = (self.names_indexed(), self.names_referenced());
        if names.is_empty() && whole.is_empty() {
            return;
        }
        for (t, id) in std::mem::take(&mut self.work.macros) {
            match self.indexed_ref(t, id, &names, &whole, inputs) {
                Some(e) => self.replace_ref_child(t, id, e),
                None => self.work.macros.push((t, id)),
            }
        }
    }

    /// The names a reference with no index ends in (`cc` of `$cc`,
    /// `$g.cc`).
    pub(super) fn names_referenced(&self) -> HashSet<StrId> {
        let d = self.dast;
        NodeId::below(d.len())
            .filter(|&n| d.kind(n) == NodeKind::Macro && !d.macro_has_index(n))
            .filter_map(|n| d.macro_path(n).last().copied())
            .collect()
    }

    /// The names an index follows in the DoenetML (`$s[2]`, `$cc.s[2]`),
    /// and those the elements of these names stand for by a reference
    /// alone (`s` of `<group name="g">$s</group>` where `$g[2]` is
    /// written). With them, those whose `numItems` is read and which name a
    /// conditional or a select of one: what the case shown names is counted
    /// (LISTS-2.4, #5613).
    fn names_indexed(&self) -> HashSet<String> {
        let d = self.dast;
        let mut names: HashSet<String> = HashSet::default();
        for i in 0..d.len() {
            let n = NodeId::from_index(i);
            if d.kind(n) != NodeKind::Macro {
                continue;
            }
            if let [.., of, count] = *d.macro_path(n)
                && d.strings.get(count).trim() == "numItems"
                && self.names_one_shown(of)
            {
                names.insert(d.strings.get(of).trim().to_string());
            }
            if !d.macro_has_index(n) {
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

    /// Whether an element named `name` shows one of its cases or options.
    fn names_one_shown(&self, name: StrId) -> bool {
        self.settled.choices.iter().any(|def| {
            let el = &self.outlined(def.at.0).elems[def.at.1.index()];
            el.name == name && (def.reactive || def.num_to_select == Some(1))
        })
    }

    /// Whether element `e` of template `t` is written directly in a
    /// `<function>`: a conditional's cases are then what the function is
    /// made of, the functions they name whole (#5205).
    fn held_by_a_function(&self, t: TemplateId, e: ElemId) -> bool {
        self.outlined(t).elems.iter().any(|el| {
            el.component_type.plays(Role::Function)
                && el
                    .children
                    .iter()
                    .any(|c| matches!(c, Child::Elem(x) if *x == e))
        })
    }

    /// Whether element `e` of template `t`, with no name, is all that a
    /// `<group>` named in `names` holds, or a group all of that one holds:
    /// the group stands for it (LISTS-2.4, #4896).
    fn alone_in_a_group_named(&self, t: TemplateId, e: ElemId, names: &HashSet<StrId>) -> bool {
        let elems = &self.outlined(t).elems;
        elems[e.index()].name == StrId::NONE
            && ElemId::below(elems.len()).any(|g| {
                names.contains(&elems[g.index()].name)
                    && self.rd().stands_in_element(t, g) == Some(e)
            })
    }

    /// The element [`Self::wrap_indexed_refs`] makes for `$ref` child `id`
    /// of template `t`, or None where it makes none.
    fn indexed_ref(
        &mut self,
        t: TemplateId,
        id: RefChildId,
        names: &HashSet<String>,
        whole: &HashSet<StrId>,
        inputs: bool,
    ) -> Option<ElemId> {
        let d = self.dast;
        let RefChild { node: m, owner, .. } = self.outlined(t).ref_children[id.index()];
        let (pt, pe) = self.outlined(t).parent?;
        let of = &self.outlined(pt).elems[pe.index()];
        let indexed = of.name != StrId::NONE && names.contains(d.strings.get(of.name).trim());
        let in_a_function = self.held_by_a_function(pt, pe);
        if owner.is_some()
            || self.boxes.prior.contains(&m)
            || !matches!(of.body, Body::Repeat { .. } | Body::Choice(_))
            || !(indexed
                || matches!(of.body, Body::Choice(c)
                    if self.settled.choices[c.index()].reactive)
                    && (in_a_function
                        || whole.contains(&of.name)
                        || self.alone_in_a_group_named(pt, pe, whole)))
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
                if plan.names_nothing() {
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
                // A value's prop or entry in a case of a conditional named
                // whole: an element of its type extending it, as
                // `<math extend="$m.value"/>` would be (#4896).
                if plan.prop.is_some() || !plan.entries.is_empty() {
                    if indexed || inputs {
                        return None;
                    }
                    let crate::compile::read::Typed::Is(crate::components::PropType::Is(ty)) =
                        self.rd().ref_type(&self.ar, t, p)
                    else {
                        return None;
                    };
                    let prop = plan.prop;
                    return (crate::components::PropType::Is(ty).value_kind().is_some()
                        && ty.copyable()
                        && !ty.container()
                        && !ty.symbolic()
                        && ty.def().machinery.is_none())
                    .then_some((p, ty, prop));
                }
                let (Some(_), Some((rt, r))) = self.rd().ref_target(&self.ar, t, p).ok()? else {
                    return None;
                };
                let el = &self.outlined(rt).elems[r.index()];
                // An input stands for its value.
                let of = el.component_type;
                let ty = of.reads_as().unwrap_or(of);
                let value = match crate::components::types::extend_as(of, ty, "") {
                    _ if ty == of => None,
                    ExtendAs::Prop(name) => RefProp::named(of, name),
                    _ => return None,
                };
                // Written, or made by an extend (a module's, #4896).
                ((el.node != NodeId::NONE || el.extend.is_some())
                    && inputs <= of.is_input()
                    // A list read whole is no one value of its case.
                    && (indexed
 || !crate::components::values::list::is_list(of)
 && !crate::components::values::list::is_typed_list(of))
                    && matches!(el.body, Body::Plain)
                    && ty.copyable()
                    && !ty.container()
                    && (!ty.symbolic() || in_a_function && ty.plays(Role::Function))
                    && ty.def().machinery.is_none()
                    && !self.tables[rt.index()].is_box(r))
                .then_some((p, ty, value))
            });
        let Some((p, ty, value)) = made else {
            self.ar.truncate_refs(n);
            return None;
        };
        self.ar.refs[p.index()].prop = value;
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
    /// `characters`, `words` or `list` (no index) stands as (#2988), or one
    /// naming a `<functionIterates>` or its lists of iterates (#3645): an
    /// element playing [`Role::TextPieces`] or [`Role::Iterates`] extending the reference, its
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
        let found = Reader::new(self.dast, &self.settled)
            .plan_ref_naming(&mut self.ar, t, scope, m)
            .ok()
            .and_then(|p| Some((p, self.pieces_role(t, p)?)));
        let Some((p, role)) = found else {
            self.ar.truncate_refs(n);
            return None;
        };
        // A `<functionIterates>` whole is its list of iterates.
        if self.ar.refs[p.index()].prop.is_none()
            && let Some((rt, x)) = self.rd().static_target(&self.ar, t, p)
        {
            let ty = self.outlined(rt).elems[x.index()].component_type;
            self.ar.refs[p.index()].prop = ty
                .prop_index("iterates")
                .map(|at| RefProp::of(ty, PropSel::At(PropAt::Position(at))));
        }
        let e = self
            .push_elem(t, m, role.ty(), StrId::NONE, scope)
            .expect("an element with no name is no duplicate");
        {
            let el = &mut self.outlined_mut(t).elems[e.index()];
            el.extend = Some(p);
            el.copy = CopyKind::Extend;
        }
        // Its body: one piece, a text or a math, per iteration.
        self.add_item_body(t, e);
        crate::compile::read::record_read(&mut self.work.reads, t, e, p);
        self.work.to_plan.push((t, e));
        Some(e)
    }

    /// What [`Self::pieces_ref`] makes of reference `p` of template `t`:
    /// None for one that names no such list.
    fn pieces_role(&self, t: TemplateId, p: RefId) -> Option<Role> {
        use crate::components::operators::split::pieces::split_of;
        use crate::components::structure::function_iterates::shown::count_of;
        let plan = &self.ar.refs[p.index()];
        if !plan.entries.is_empty() || plan.names_nothing() {
            return None;
        }
        match plan.prop {
            Some(rp) if split_of(rp.of, &rp.name()).is_some() => Some(Role::TextPieces),
            Some(rp) => count_of(rp.of, Some(&rp.name())).map(|_| Role::Iterates),
            None => {
                let (rt, x) = self.rd().static_target(&self.ar, t, p)?;
                let ty = self.outlined(rt).elems[x.index()].component_type;
                count_of(ty, None).map(|_| Role::Iterates)
            }
        }
    }

    /// Whether element `e` of template `t` is a repeat a copy rebuilds: one
    /// with a body written in its DoenetML, written or itself rebuilt, and
    /// not boxed.
    pub(super) fn rebuilds(&self, t: TemplateId, e: ElemId) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        let ty = el.component_type;
        // Written, or rebuilt from what is written (a repeat in a copy
        // that is copied again, #3868).
        (el.node != NodeId::NONE || el.source() != NodeId::NONE)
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
            // A bare reference to an input is its value (REFERENCES-1.3).
            && !el.component_type.bare_reference_is_value()
            && matches!(el.body, Body::Repeat { .. })
            && !self.tables[t.index()].is_box(e)
    }

    /// Give `<functionIterates>` `e` of template `t` its body: one hidden
    /// tuple per iteration, planned with the element
    /// (`plan_function_iterates`); it is element 0 of the body.
    pub(super) fn add_iterates_body(&mut self, t: TemplateId, e: ElemId) {
        let sub = self.push_template(Some((t, e)));
        let it = self.add_synthetic(sub, Role::Item.ty(), StrId::NONE);
        self.outlined_mut(sub).children = vec![Child::Elem(it)];
        self.outlined_mut(t).elems[e.index()].body = Body::Repeat { template: sub };
    }

    /// The repeat node element `e` of template `t` is built from: its
    /// source when it is rebuilt, else its own.
    pub(super) fn source_node(&self, t: TemplateId, e: ElemId) -> NodeId {
        self.outlined(t).elems[e.index()].made_from()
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
                // A name in a choice made from another (an extend of a
                // conditional, whose names are its cases'): no repeat
                // written in the source, as through the choice itself
                // (`doenet-e0071`), rather than a name it lacks.
                let past_choice = {
                    let path = d.macro_path(m);
                    path.len() == 2
                        && matches!(
                            self.rd().lookup(t, name_scope, path[0]),
                            Ok(Some((hops, x))) if {
                                let row = &self.outlined(self.rd().template_up(t, hops)).elems[x.index()];
                                matches!(
                                    row.component_type.structure_kind(),
                                    Some(StructureKind::Transparent { choice: Some(_) })
                                ) && row.node != NodeId::NONE
                                    && d.kind(row.node) == NodeKind::Element
                                    && d.extend_attr_count(row.node) > 0
                            }
                        )
                };
                // A property of what a select's pick holds
                // (`$s[2].hidden`): it names something, no repeat (#4730).
                let of_a_pick = {
                    let path = d.macro_path(m);
                    path.len() == 2
                        && d.macro_has_index(m)
                        && matches!(
                            self.rd().lookup(t, name_scope, path[0]),
                            Ok(Some((hops, x))) if matches!(
                                self.outlined(self.rd().template_up(t, hops)).elems[x.index()].body,
                                Body::Choice(_)
                            )
                        )
                        && self.outlined(t).elems[e.index()]
                            .component_type
                            .resolve_prop(d.strings.get(path[1]))
                            .is_some()
                };
                let p = Reader::new(d, &self.settled)
                    .plan_ref_naming(&mut self.ar, t, name_scope, m)
                    .map_err(|e| {
                        if (past_choice || of_a_pick)
                            && crate::compile::read::is_names_nothing(&e)
                            && !matches!(
                                e,
                                Error::NameMissingInBranch { .. }
                                    | Error::NameTypeChangesWithBranch { .. }
                            )
                        {
                            return Error::OnlyFromItsTag {
                                tag: "repeat".into(),
                                written: format!("${}", d.macro_written(m)),
                            };
                        }
                        // One that names nothing is an error at it
                        // (DIAGNOSTICS-2.7).
                        if crate::compile::read::is_names_nothing(&e) {
                            Error::AtNode {
                                mark: m,
                                error: Box::new(e),
                            }
                        } else if matches!(
                            e,
                            Error::NameMissingInBranch { .. }
                                | Error::NameTypeChangesWithBranch { .. }
                        ) {
                            // A name a branch lacks, or of two types: the
                            // every-branch error, at the reference, which
                            // it marks (DIAGNOSTICS-2.7, #4745).
                            e
                        } else {
                            not_a_repeat()
                        }
                    })?;
                // In an iteration an input names (`$outer[$k].inner`), there
                // may be none (DIAGNOSTICS-2.9, #5180).
                Reader::new(d, &self.settled).info_index_from_input(
                    &mut self.ar,
                    t,
                    name_scope,
                    p,
                    m,
                );
                p
            }
        };
        let plan = &self.ar.refs[p.index()];
        // Its error was given at the reference.
        if plan.names_nothing() {
            let written = self.ar.ref_display(d, p).to_string();
            self.ar.truncate_refs(planned);
            self.outlined_mut(t).elems[e.index()].extend = None;
            return Err(Error::BoxedReferent(written));
        }
        // A repeat in error is a box: a copy of it is the blank, and
        // reports nothing, the error being the repeat's alone
        // (DIAGNOSTICS-2.4, #5079).
        if plan.prop.is_none()
            && plan.entries.is_empty()
            && let Some((rt, re)) = self.rd().static_target(&self.ar, t, p)
            && self.tables[rt.index()].is_box(re)
        {
            let blank = crate::components::Role::MathValue.ty();
            let el = &mut self.outlined_mut(t).elems[e.index()];
            el.component_type = blank;
            el.planned_as = blank;
            return Ok(());
        }
        let target = (plan.prop.is_none() && plan.entries.is_empty())
            .then(|| {
                known
                    .or_else(|| self.rd().static_target(&self.ar, t, p))
                    .or_else(|| self.repeat_in_iteration(t, p))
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
        self.refuse_draws_by_index(p, &self.outlined(rt).elems[re.index()].body)?;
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
            extend_changes_content(d, own, DECIDING, referent, tag)?;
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
        // What it copies, when that is a copy itself, and what that is one
        // of in turn.
        let between = {
            let row = &self.outlined(rt).elems[re.index()];
            let copy = Some(row.node)
                .filter(|&n| n != NodeId::NONE && n != source && d.kind(n) == NodeKind::Element);
            let further = row.between().iter().copied();
            copy.into_iter().chain(further).collect()
        };
        {
            let el = &mut self.outlined_mut(t).elems[e.index()];
            el.set_source_through(source, between);
        }
        // One whose own attributes change what it goes over is typed by them.
        let ty = match ty.repeats_sequence() {
            true => {
                let row = self.outlined(t).elems[e.index()].clone();
                self.rd()
                    .repeat_for_sequence_type(&|attr| d.attr_peek(row.attr_node(d, attr), attr))
            }
            false => ty,
        };
        {
            let el = &mut self.outlined_mut(t).elems[e.index()];
            el.component_type = ty;
            el.planned_as = ty;
        }
        self.outlined_again(t, e, (rt, re));
        let sub = self.push_template(Some((t, e)));
        // From an iteration, or from such a copy.
        let copied_from_one = matches!(self.outlined(rt).elems[re.index()].body,
            Body::Repeat { template } if self.settled.bodies_from_iterations.contains_key(&template));
        if copied_from_one
            || self.ar.refs[p.index()]
                .steps
                .iter()
                .any(|s| matches!(s, Step::Iter(_)))
        {
            self.settled.bodies_from_iterations.insert(sub, p);
            let scope = self.outlined(t).elems[e.index()].name_scope;
            let between = self.outlined(t).elems[e.index()].between().to_vec();
            for owner in between.into_iter().chain([source]) {
                self.settled
                    .attrs_from_iterations
                    .entry((t, scope, owner))
                    .and_modify(|q| *q = q.filter(|&q| q == p))
                    .or_insert(Some(p));
            }
        }
        let declared = ty.def().item.map(|item| item.ty);
        let value_type = declared.unwrap_or_else(|| Role::Item.ty());
        if declared.is_some() && !ty.def().children.built() {
            let it = self.add_synthetic(sub, value_type, StrId::NONE);
            self.outlined_mut(sub).children = vec![Child::Elem(it)];
            self.add_item_body(sub, it);
        } else {
            // What it is written in: the source, then each copy on the way
            // to it, the nearest the source first (COPIES-1.10), then the
            // copy's own children, added as if written at the end of the
            // template.
            let mut written = vec![source];
            written.extend(self.outlined(t).elems[e.index()].between().iter().rev());
            let has_own = own != NodeId::NONE && d.kind(own) == NodeKind::Element;
            if has_own {
                written.push(own);
            }
            // What each names the value and the index. An index of the
            // value's name is not named (REPEATS-1.1).
            let named: Vec<[Option<StrId>; 2]> = (written.iter())
                .map(|&n| {
                    let [value, index] =
                        ["valueName", "indexName"].map(|attr| self.rd().attr_name_str(n, attr));
                    [value, index.filter(|_| index != value)]
                })
                .collect();
            // Each item goes by the name the nearest gives it; what is
            // written in the others sees it by theirs.
            let nearest = |k: usize| named.iter().rev().find_map(|names| names[k]);
            let (value, index) = (nearest(0), nearest(1));
            let mut items = [None; 2];
            if let Some(vn) = value {
                let x = self.add_synthetic(sub, value_type, vn);
                self.outlined_mut(sub).elems[x.index()].mark_iteration_value();
                items[0] = Some(x);
                if ty.def().machinery == Some(Machinery::RepeatFor) {
                    self.repeat_items.push((t, e));
                }
            }
            if let Some(iname) = index {
                let iname = if index == value { StrId::NONE } else { iname };
                items[1] = Some(self.add_synthetic(sub, Role::Index.ty(), iname));
            }
            // Where all name them alike, the name table says it.
            if items != [None; 2] && named.iter().any(|names| *names != named[0]) {
                let names = self.copy_names(sub, &written, &named, items, has_own);
                self.settled.copy_names.insert(sub, names);
            }
            let keep = self.keeps_blank(source);
            let mut kids = Vec::new();
            for &n in &written {
                kids.extend(self.add_children(sub, None, ROOT_SCOPE, d.children(n), keep));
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
        self.add_additions_again((t, e), (rt, re));
        self.link_rebuilt_iterations(t, e, p, sub, rt, re);
        Ok(())
    }

    /// The iteration names in the body `sub` of a copy of a repeat, whose
    /// value and index are `items`, for the content of each of `written`,
    /// which gives them the names `named`.
    fn copy_names(
        &mut self,
        sub: TemplateId,
        written: &[NodeId],
        named: &[[Option<StrId>; 2]],
        items: [Option<ElemId>; 2],
        own: bool,
    ) -> CopyNames {
        let d = self.dast;
        let mut out = CopyNames {
            items,
            own,
            ..CopyNames::default()
        };
        for (level, (&holder, names)) in written.iter().zip(named).enumerate() {
            let ids = names.map(|n| n.map(|n| self.settled.names.intern(d, n)));
            // From outside, where no nearer copy gives the name to another.
            for (id, item) in ids.iter().zip(items) {
                if let (Some(id), Some(x)) = (*id, item) {
                    (self.settled.names.by_scope)
                        .entry((sub, ROOT_SCOPE, id))
                        .or_insert(x);
                }
            }
            out.levels.push(ids);
            let mut stack: Vec<NodeId> = d.children(holder).to_vec();
            while let Some(n) = stack.pop() {
                if d.kind(n) == NodeKind::Macro {
                    out.level_of.insert(n, level as u32);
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
        }
        out
    }

    /// The element reference `p` of template `t` names through iterations
    /// taken by a literal index or an iteration's own (`$r[2]` holding a
    /// repeat, copied into a group, #3811; a conditional in one, `$r[2].c`):
    /// the one written in the repeats' templates.
    pub(super) fn repeat_in_iteration(
        &self,
        t: TemplateId,
        p: RefId,
    ) -> Option<(TemplateId, ElemId)> {
        let plan = &self.ar.refs[p.index()];
        let mut at = self.rd().template_up(t, plan.hops);
        let mut last = None;
        for step in &plan.steps {
            match step {
                Step::Elem(x) => last = Some(*x),
                Step::Iter(_) => {
                    let Body::Repeat { template } =
                        self.outlined(at).elems[last.take()?.index()].body
                    else {
                        return None;
                    };
                    at = template;
                }
                _ => return None,
            }
        }
        last.map(|x| (at, x))
    }

    /// [`Self::repeat_in_iteration`], where each iteration `p` goes through
    /// is made in every build: one within the count its repeat is written
    /// with, by a literal index or by the position in a repeat of no more.
    /// A repeat or a select shown again from one that is missing would show
    /// what is written in it, which has no source to be missing with.
    pub(super) fn in_made_iteration(
        &self,
        t: TemplateId,
        p: RefId,
    ) -> Option<(TemplateId, ElemId)> {
        let target = self.repeat_in_iteration(t, p)?;
        let rd = self.rd();
        let plan = &self.ar.refs[p.index()];
        let mut at = rd.template_up(t, plan.hops);
        let mut last = None;
        for step in &plan.steps {
            match step {
                Step::Elem(x) => last = Some(*x),
                Step::Iter(ip) => {
                    let x = last.take()?;
                    let n = rd.written_iterations(at, x)?;
                    let made = match ip.terms[..] {
                        [IndexTerm::Const(k)] => (1..=n).contains(&k),
                        [IndexTerm::Iter(hops)] => {
                            let (pt, pe) = self.outlined(rd.template_up(t, hops)).parent?;
                            rd.written_iterations(pt, pe)? <= n
                        }
                        _ => false,
                    };
                    let Body::Repeat { template } = self.outlined(at).elems[x.index()].body else {
                        return None;
                    };
                    if !made {
                        return None;
                    }
                    at = template;
                }
                _ => return None,
            }
        }
        Some(target)
    }

    /// The iterations of rebuilt repeat `e` of template `t` (body `sub`,
    /// `extend` `p`), when it shows the repeat `re` of template `rt`
    /// again: an `extend` (in a copied container too) or a bare `$r`
    /// (REFERENCES-1.9). Each component of its iteration `i`, written in
    /// the same DoenetML, extends its counterpart in the repeat's
    /// iteration `i`, so they are one: one state, the same draws, and a
    /// write to either is the repeat's. A `copy` makes new iterations and
    /// is left as rebuilt. What a repeat or a choice in an iteration holds
    /// is linked the same way (`link_body`), a select in one picking as its
    /// counterpart does (`Builder::draw_site`); planning refuses the repeat
    /// if state is left that is not linked (`refuse_stateful_extends`).
    pub(super) fn link_rebuilt_iterations(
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
        // A `copyWithState`'s iterations are its own, each starting from
        // the state and draws of its counterpart (COPIES-1.3, #4433).
        let seed = el.copy == CopyKind::CopyWithState && !bare;
        if !(el.copy == CopyKind::Extend || bare || seed) {
            return;
        }
        let Body::Repeat { template: ob } = self.outlined(rt).elems[re.index()].body else {
            return;
        };
        let base = self.ar.refs[p.index()].clone();
        // From an iteration, the source's iteration of the same position.
        let mut at = self.ar.one_down(&base);
        at.steps.push(Step::Iter(IndexPlan {
            terms: vec![IndexTerm::Iter(0)],
        }));
        self.link_body(&at, sub, ob, "(the repeat's iteration)", seed);
    }
}

/// The errors of an extend `own` written as the tag of what it names
/// (REFERENCES-1.9): each attribute of `deciding` written on it, and
/// content of its own, an error of its own, the element boxed once
/// (DIAGNOSTICS-2.3, #4987); and a reference in that content to a name a
/// written `valueName` or `indexName` would give, which names nothing
/// (DIAGNOSTICS-2.7).
pub(super) fn extend_changes_content(
    d: &crate::dast::Dast,
    own: NodeId,
    deciding: &[&str],
    referent: String,
    tag: String,
) -> Result<()> {
    let mut errors: Vec<Error> = d
        .attrs(own)
        .map(|a| d.attr_name(a))
        .filter(|n| deciding.iter().any(|k| k.eq_ignore_ascii_case(n)))
        .map(|attribute| Error::ExtendAttributeChangesContent {
            attribute: attribute.to_string(),
            referent: referent.clone(),
            tag: tag.clone(),
            source_is_list: None,
        })
        .collect();
    let content = d.children(own).iter().any(|&k| match d.kind(k) {
        NodeKind::Text => !d.str(k).trim().is_empty(),
        NodeKind::Other => false,
        _ => true,
    });
    if content {
        // The names a written valueName or indexName would give: no
        // other element has them.
        let given: Vec<String> = ["valueName", "indexName"]
            .iter()
            .filter_map(|k| d.attr_peek(own, k))
            .flat_map(|a| d.attr_children(a).to_vec())
            .filter(|&k| d.kind(k) == NodeKind::Text)
            .map(|k| d.str(k).trim().to_string())
            .filter(|n| !n.is_empty() && !names_an_element(d, n))
            .collect();
        let mut marks = Vec::new();
        let mut stack: Vec<NodeId> = d.children(own).to_vec();
        while let Some(k) = stack.pop() {
            match d.kind(k) {
                NodeKind::Macro => {
                    if let Some(&first) = d.macro_path(k).first()
                        && given.iter().any(|g| g == d.strings.get(first))
                    {
                        marks.push(k);
                    }
                }
                NodeKind::Element => {
                    stack.extend(d.children(k).iter().copied());
                    for a in d.attrs(k) {
                        stack.extend(d.attr_children(a).iter().copied());
                    }
                }
                _ => {}
            }
        }
        marks.order();
        errors.extend(marks.into_iter().map(|m| Error::AtNode {
            mark: m,
            error: Box::new(Error::UnknownName(d.macro_display(m))),
        }));
        errors.push(Error::ExtendChildrenChangeContent {
            referent,
            tag,
            written: None,
        });
    }
    match errors.len() {
        0 => Ok(()),
        1 => Err(errors.pop().expect("one")),
        _ => Err(Error::Several(errors)),
    }
}

/// Whether some element is named `name`.
fn names_an_element(d: &crate::dast::Dast, name: &str) -> bool {
    (0..d.len() as u32).map(NodeId::new).any(|n| {
        d.kind(n) == NodeKind::Element
            && d.attr_peek(n, "name").is_some_and(|a| {
                d.attr_children(a)
                    .iter()
                    .any(|&k| d.kind(k) == NodeKind::Text && d.str(k).trim() == name)
            })
    })
}
