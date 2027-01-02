//! Container copies (`<graph extend="$g"/>`) given their clones when
//! outlining, once every name is in the table.

use super::Outlining;
use crate::compile::*;
use crate::components::types::ExtendAs;
use crate::components::values::typed_sequence::SeqKind;
use crate::order::InOrder;

/// The most iterations a container copied by an index a value gives
/// makes a case for (`copy_iterations_by_index`).
const MAX_INDEXED_ITERATIONS: usize = 64;

/// Outlining, extends and container copies: every `extend`'s reference, and
/// container copies' clones, made once every name is in the table. Plans
/// nothing else (ADR 0030).
impl Outlining<'_> {
    /// Plan every other element's `extend`, of those made from `from` on,
    /// once the container copies have their clones. One that cannot be planned boxes its element.
    pub(super) fn plan_extends(&mut self, from: usize) {
        let made = self.work.to_plan[from..].to_vec();
        for (t, e) in made {
            let el = &self.outlined(t).elems[e.index()];
            if el.node == NodeId::NONE
                || el.cloned
                || el.extend.is_some()
                // A copy of a pick, its clones made, extends nothing more.
                || self.expanded.contains(&(t, e))
                || self.tables[t.index()].is_box(e)
                || self.dast.attr_peek(el.node, "extend").is_none()
            {
                continue;
            }
            match self.with_clones(|cp| cp.plan_extend(t, e)) {
                Ok(Some(p)) => self.blank_sequence_of_nothing(t, e, p),
                Ok(None) => {}
                // A response of a value is made with the answer's children.
                Err(crate::error::Error::NoResponse(_)) => self.response_extends.push((t, e)),
                Err(error) => {
                    self.boxes
                        .box_in_place(&self.settled.templates, &mut self.tables, t, e, error);
                }
            }
        }
    }

    /// A sequence made from a reference that names nothing, writing
    /// nothing else, is the blank (DIAGNOSTICS-2.7, #4900), as a `<math>`
    /// made from it is: not the sequence of the default parameters.
    fn blank_sequence_of_nothing(&mut self, t: TemplateId, e: ElemId, p: RefId) {
        let d = self.dast;
        let el = &self.outlined(t).elems[e.index()];
        if !self.ar.refs[p.index()].names_nothing()
            || !crate::components::values::sequence::is_static_sequence(el.component_type)
            || !d.attrs(el.node).all(|a| {
                let name = d.attr_name(a);
                name == "name" || crate::dast::is_extend_attr(name)
            })
            || !d.children(el.node).iter().all(|&n| self.rd().is_blank(n))
        {
            return;
        }
        let blank = crate::components::Role::MathValue.ty();
        let el = &mut self.outlined_mut(t).elems[e.index()];
        el.component_type = blank;
        el.planned_as = blank;
    }

    /// Give every container copy its clones. A copy of a copy is expanded
    /// after its referent, whatever the document's order.
    pub(super) fn expand_container_copies(&mut self) {
        // One made again as a choice may outline others in its branches:
        // until none is left, a choice holding itself being an error.
        while !self.container_copies.is_empty() {
            let extends = self.choice_extends.len();
            for (t, e) in std::mem::take(&mut self.container_copies) {
                // Nothing is expanding between two copies here, so none is
                // reached again; were one, it is boxed like any failure.
                if let Err(error) = self.expand_container_copy(t, e) {
                    self.boxes
                        .box_in_place(&self.settled.templates, &mut self.tables, t, e, error);
                }
            }
            // A select made from another in a repeat a copy just made again
            // from its DoenetML is rebuilt as those written were (a copy of
            // a section holding `<repeat><select copy="$s"/></repeat>`,
            // #4950): the pass over those has run.
            let mut done = HashSet::default();
            for (t, e) in self.choice_extends.split_off(extends) {
                // In a copy with state's iteration, one is made anew as
                // those written there are, not seeded from its counterpart
                // as a copy with state of what it names.
                if self.work.clones.seeded.remove(&(t, e)).is_some() {
                    let d = self.dast;
                    let el = &mut self.outlined_mut(t).elems[e.index()];
                    el.copy = d.copy_kind(el.node).unwrap_or(CopyKind::Copy);
                }
                self.rebuild_choice_extend(t, e, None, &[], &mut done, 0);
            }
            self.settle_lists_of_copies();
        }
        self.link_copied_extends();
    }

    /// Have what an extend inside a copied container holds
    /// (`<section name="t" extend="$s"/>` in a copied group) be linked to
    /// what the copy's `s` holds, or to `s`'s where that is not copied, as
    /// the source's is: a change to either changes both (COPIES-1.4,
    /// COPIES-1.6).
    fn link_copied_extends(&mut self) {
        let clones = &self.work.clones;
        let mut links: Vec<_> = (clones.of.keys().chain(clones.rebuilt.keys()))
            .filter(|&&(t, e)| self.outlined(t).elems[e.index()].copy.unlinked())
            .filter_map(|&(t, e)| Some((t, e, self.linked_in_source(t, e, 0)?)))
            .collect();
        use crate::order::InOrder as _;
        links.order_by_key(|&(t, e, _)| (t.index(), e.index()));
        for (t, e, (to, copy)) in links {
            let ep = self.reference_to_original(t, to, None);
            let theirs = self.outlined(t).elems[to.index()].body.clone();
            let el = &mut self.outlined_mut(t).elems[e.index()];
            el.extend = Some(ep);
            el.copy = CopyKind::Extend;
            let own = el.body.clone();
            if !self.work.clones.rebuilt.contains_key(&(t, e)) {
                self.work.clones.of.insert((t, e), ((t, to), copy));
            }
            if copy != e {
                let map = self.work.clones.maps.entry((t, copy)).or_default();
                (map.from, map.to) = (t, t);
                map.elems.insert(to, e);
            }
            record_read(&mut self.work.reads, t, e, ep);
            // What it holds in iterations or cases, outlined again there.
            match (own, theirs) {
                (Body::Repeat { template }, Body::Repeat { .. }) => {
                    self.link_rebuilt_iterations(t, e, ep, template, t, to);
                }
                (Body::Choice(own), Body::Choice(theirs)) => {
                    if !self.settled.choices[own.index()].reactive {
                        self.settled.choices[own.index()].follows = Some(ep);
                    }
                    self.link_rebuilt_branches(ep, own, theirs);
                }
                _ => {}
            }
        }
    }

    /// What clone `e` is linked to, and the extend it belongs to: what an
    /// extend's is a clone of, and in a copy the same of what it is a clone
    /// of, as the copy has them.
    fn linked_in_source(&self, t: TemplateId, e: ElemId, depth: u32) -> Option<(ElemId, ElemId)> {
        let clones = &self.work.clones;
        let (ft, from, root) = match clones.of.get(&(t, e)) {
            Some(&((ft, from), root)) => (ft, from, root),
            // A repeat or a choice made again: an extend of one of these, or
            // its name alone, which has its referent's again. Not a copy
            // with its own state, nor what is read from a value's pieces.
            None if !clones.rebuilt.contains_key(&(t, e)) => {
                let el = &self.outlined(t).elems[e.index()];
                if !matches!(el.body, Body::Repeat { .. } | Body::Choice(_)) {
                    return None;
                }
                let (rt, to) = self.rd().static_target(&self.ar, t, el.extend?)?;
                let theirs = &self.outlined(rt).elems[to.index()];
                let alike = matches!(
                    (&el.body, &theirs.body),
                    (Body::Repeat { .. }, Body::Repeat { .. }) | (Body::Choice(_), Body::Choice(_))
                );
                let bare = || {
                    el.node != NodeId::NONE
                        && self.dast.kind(el.node) == NodeKind::Macro
                        && el.copy != CopyKind::CopyWithState
                        && !self.dast.in_copy_attribute(el.node)
                };
                // What a function iterates is iterated again in the copy.
                let iterates =
                    theirs.component_type.def().machinery == Some(Machinery::FunctionIterates);
                let again =
                    rt == t && alike && !iterates && (el.copy == CopyKind::Extend || bare());
                return again.then_some((to, e));
            }
            None => {
                let &root = clones.rebuilt.get(&(t, e))?;
                let map = clones.maps.get(&(t, root))?;
                #[allow(clippy::iter_over_hash_type, reason = "one element maps to the clone")]
                let &from = (map.elems.iter()).find_map(|(x, &y)| (y == e).then_some(x))?;
                (map.from, from, root)
            }
        };
        if !self.outlined(t).elems[e.index()].copy.unlinked() {
            return (ft == t).then_some((from, root));
        }
        if depth > 64 {
            return None;
        }
        let (to, copy) = self.linked_in_source(ft, from, depth + 1)?;
        let elems = &clones.maps.get(&(t, root))?.elems;
        // What copies the extend itself has its own of what that holds.
        let &copy = elems.get(&copy).filter(|&&c| c != root)?;
        let to = elems.get(&to).copied().or((ft == t).then_some(to))?;
        Some((to, copy))
    }

    /// Have each `<collect>` of no `componentType` of its own, made from
    /// another, collect as that one does, before the lists that hold one
    /// are settled by what they hold. What can't be read yet is left to
    /// [`Self::plan_extends`], which reads each again.
    pub(super) fn type_copies_of_collects(&mut self) {
        let d = self.dast;
        for t in 0..self.settled.templates.len() {
            let t = TemplateId::from_index(t);
            for e in ElemId::below(self.outlined(t).elems.len()) {
                let row = &self.outlined(t).elems[e.index()];
                let (node, scope) = (row.node, row.name_scope);
                if row.component_type.def().machinery != Some(Machinery::Collect)
                    || node == NodeId::NONE
                    || matches!(row.body, Body::Collect { .. })
                {
                    continue;
                }
                let Some(m) = ["extend", "copy"]
                    .into_iter()
                    .find_map(|name| d.attr(node, name).and_then(|a| self.rd().single_macro(a)))
                else {
                    continue;
                };
                let planned = Reader::new(d, &self.settled).plan_ref(&mut self.ar, t, scope, m);
                if let Ok(p) = planned
                    && let Ok(Some(body)) = self.type_collected(t, p, 0)
                    // Containers are no items of a list, and one by its
                    // index is read where the source gathers it.
                    && !matches!(&body, Body::Collect { component_type, .. }
                        if component_type.container() && !component_type.copyable())
                {
                    self.outlined_mut(t).elems[e.index()].body = body;
                    self.settled.collect_copies.insert((t, e), p);
                }
            }
        }
    }

    /// Settle the lists in the repeats container copies just made again
    /// from their DoenetML (`<p><list>1 $v</list></p>` in a repeat of an
    /// extended group), as those written were before the copies.
    pub(super) fn settle_lists_of_copies(&mut self) {
        if self.lists.is_empty() && self.uncapped_lines().is_empty() {
            return;
        }
        let waiting = self.work.macros.len();
        self.settle_lists();
        self.copy_collections_in_lists(waiting);
        self.cap_lists_of_positions();
    }

    /// Give container copy `e` its children: clones of its referent's,
    /// named under the copy, followed by the children written inside the
    /// copy. A copy that fails is boxed, and the clones it made die with
    /// it. The one error returned is a copy reached again while it expands,
    /// a cycle, which is its reader's failure.
    pub(super) fn expand_container_copy(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        let key = (t, e);
        // A group made again as the choice it extends (a select, ADR 0140)
        // copies nothing: its choice holds what it shows.
        if self.group_made_a_choice(t, e) {
            return Ok(());
        }
        if self.expanded.contains(&key) || self.tables[t.index()].is_box(e) {
            // A copy boxed before its clones were made has none to read.
            self.outlined_mut(t).elems[e.index()].clones_pending = false;
            return Ok(());
        }
        if !self.expanding.insert(key) {
            return Err(self.copy_cycle(key));
        }
        self.expanding_stack.push(key);
        let n = self.outlined(t).elems.len();
        let r = self.expand_container_copy_inner(t, e);
        self.expanding.remove(&key);
        self.expanding_stack.pop();
        // A cell of a spreadsheet by its address waits for the grids, if
        // it has made nothing yet.
        if !self.grids_made
            && matches!(r, Err(Error::NoGridYet(_)))
            && self.outlined(t).elems.len() == n
        {
            self.grid_copies.push(key);
            return Ok(());
        }
        // One of a repeat's item waits for the item.
        if self.item_copies.last() == Some(&key) {
            return Ok(());
        }
        self.expanded.insert(key);
        // Its clones are made, or it is boxed and has none to read.
        self.outlined_mut(t).elems[e.index()].clones_pending = false;
        if let Err(error) = r {
            // What it made dies with it, but for the clones of a copy it
            // expanded first, which are that one's (`$h` beside what can't
            // be copied, in a group that is).
            let mut kept = vec![false; self.outlined(t).elems.len()];
            let mut todo: Vec<ElemId> = ElemId::below(n).filter(|&x| x != e).collect();
            while let Some(x) = todo.pop() {
                for c in &self.outlined(t).elems[x.index()].children {
                    if let Child::Elem(k) = *c
                        && k.index() >= n
                        && !std::mem::replace(&mut kept[k.index()], true)
                    {
                        todo.push(k);
                    }
                }
            }
            for x in (n..kept.len()).filter(|&x| !kept[x]) {
                self.boxes.make_box(
                    &self.settled.templates,
                    &mut self.tables,
                    t,
                    ElemId::from_index(x),
                    true,
                );
            }
            // A cycle through copies written as `$ref` children
            // (`<group name="g">$h</group><group name="h">$g</group>`) is
            // reported at the reference written that the copy, or the
            // copy it is a clone of, stands for: the copy has no node of
            // its own to carry it (DIAGNOSTICS-2.5, NAMES-1.7, #3668).
            // So is any other failure of a copy a bare reference is: it would
            // show nothing, with nothing said.
            if (matches!(error, Error::Cycle(_) | Error::CycleAt { .. })
                || self.ref_copies.contains(&(t, e)))
                && self.outlined(t).elems[e.index()].node == NodeId::NONE
                && let Some(node) = self.written_node(t, e)
            {
                self.boxes.record(node, &error);
            }
            // A name the branches lack or give other types is the
            // reference's error: the compile runs again with it naming
            // nothing, and the tag is made (DIAGNOSTICS-2.7, #4596).
            let node = self.outlined(t).elems[e.index()].node;
            if matches!(
                error,
                Error::NameMissingInBranch { .. } | Error::NameTypeChangesWithBranch { .. }
            ) && node != NodeId::NONE
            {
                self.boxes.fail(error.clone(), Some(node));
            }
            self.boxes
                .box_in_place(&self.settled.templates, &mut self.tables, t, e, error);
        }
        Ok(())
    }

    /// Copy `e`, whose reference `p` reads interface name of conditional
    /// `cid` whole or by index, case by case: each case's element `xs[k]`
    /// (#3840, ADR 0143).
    fn copy_iface_cases(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        cid: ChoiceId,
        xs: &[ElemId],
    ) -> Result<()> {
        let whole = self.ar.refs[p.index()].clone();
        // The reference reads the conditional now, as `follows`.
        self.ar.ref_mut(p).steps.pop();
        let unlinked = self.outlined(t).elems[e.index()].copy.unlinked();
        // A tag made of a component of its type in each case is that
        // component, which the attributes written on it are given to: the
        // tag itself shows no second section, graph or list around it.
        let Elem {
            node,
            component_type: ty,
            ..
        } = self.outlined(t).elems[e.index()];
        let branches = &self.settled.choices[cid.index()].branches;
        let stands = (node == NodeId::NONE || self.dast.kind(node) == NodeKind::Element)
            && !ty.plays(Role::Group)
            // A list of components holds the items of each case's, one
            // list (`list_settled`).
            && !ty.plays(Role::ItemList)
            && branches
                .iter()
                .zip(xs)
                .all(|(&b, &x)| self.outlined(b).elems[x.index()].component_type == ty);
        // Children written inside it are that component's too: it stays the
        // one, holding what each case's holds beside them (#5918).
        let own_children = self.writes_children(t, e);
        if stands && own_children {
            let named: Vec<_> = branches.iter().copied().zip(xs.iter().copied()).collect();
            self.hold_what_each_holds(t, e, &named, whole)?;
        }
        let ne = self.copy_cases(t, e, p, cid, xs, unlinked)?;
        let blank = self.blank_with_no_case(t, e, p, cid)?;
        if stands && !own_children {
            self.stand_as_each_made(t, e, ne);
        }
        let el = &mut self.outlined_mut(t).elems[e.index()];
        el.children.insert(0, Child::Elem(ne));
        if let Some(nb) = blank {
            el.children.insert(1, Child::Elem(nb));
        }
        el.extend = None;
        // A `$cc.g` made a group: it holds the conditional, and
        // copies nothing itself.
        el.cloned = false;
        Ok(())
    }

    /// Make `at`, the one component of a branch made for a copied container's
    /// clone of an extend made case by case, a clone of `of` there, which
    /// path `p` reaches: planned as that one is, its state its own.
    fn clone_in_case(&mut self, at: (TemplateId, ElemId), p: RefId, of: (TemplateId, ElemId)) {
        let map = self.work.clones.maps.entry(at).or_default();
        map.from = of.0;
        map.to = at.0;
        map.path = Some(p);
        map.unlinked = true;
        map.elems.insert(of.1, at.1);
        self.work.clones.of.insert(at, (of, at.1));
        self.outlined_mut(at.0).elems[at.1.index()].cloned = true;
    }

    /// Whether copy `e` writes children of its own, more than blank text.
    fn writes_children(&self, t: TemplateId, e: ElemId) -> bool {
        (self.outlined(t).elems[e.index()].children.iter()).any(|c| match c {
            Child::Text(s) => !self.dast.strings.get(*s).trim().is_empty(),
            _ => true,
        })
    }

    /// Settle that copy `e`, which writes children, is to hold what each of
    /// `named`, a component of its type in each case or option, holds
    /// ([`Self::clone_contents`]), and give it what they write that it
    /// doesn't: the same literals in each, as the tag is one component.
    /// Where they differ, a block with no look of its own (a `<p>`) holds
    /// each's component beside its children; any other is refused, as it
    /// would show one component in another.
    fn hold_what_each_holds(
        &mut self,
        t: TemplateId,
        e: ElemId,
        named: &[(TemplateId, ElemId)],
        whole: RefPlan,
    ) -> Result<()> {
        let d = self.dast;
        let (own, ty) = {
            let el = &self.outlined(t).elems[e.index()];
            (el.node, el.component_type)
        };
        let mut said: Option<(NodeId, Vec<(String, String)>)> = None;
        for &(b, x) in named {
            let node = self.outlined(b).elems[x.index()].node;
            let written: Option<Vec<_>> = match node {
                NodeId::NONE => None,
                n => (d.attrs(n))
                    .filter(|&a| {
                        d.attr_name(a) != "name" && d.attr_peek(own, d.attr_name(a)).is_none()
                    })
                    .map(|a| {
                        let name = d.attr_name(a);
                        let text = self.rd().attr_text(a);
                        text.filter(|_| !crate::dast::is_extend_attr(name) && name != "copy")
                            .map(|s| (name.to_string(), s.trim().to_string()))
                    })
                    .collect(),
            };
            let written = written.map(|mut w| {
                w.order();
                w
            });
            match written {
                Some(w) if said.as_ref().is_none_or(|(_, s)| *s == w) => said = Some((node, w)),
                _ if matches!(ty.tag(), "p" | "div" | "span") => return Ok(()),
                _ if self.reads_attrs_of_each(t, e, named, &whole) => {
                    self.settled.holds_contents.insert((t, e));
                    return Ok(());
                }
                _ => {
                    return Err(Error::Unsupported(
                        "content written inside a copy or extend of what cases or options hold, where those write different attributes, or ones read from a reference".into(),
                    ));
                }
            }
        }
        if let Some((node, written)) = said
            && !written.is_empty()
            && own != NodeId::NONE
        {
            d.has_attrs_of(own, node);
        }
        self.settled.holds_contents.insert((t, e));
        Ok(())
    }

    /// Have extend `e` read each attribute that one of `named` writes and it
    /// doesn't from the component shown, which reference `whole` names: a
    /// prop of the same name. Whether each is one.
    fn reads_attrs_of_each(
        &mut self,
        t: TemplateId,
        e: ElemId,
        named: &[(TemplateId, ElemId)],
        whole: &RefPlan,
    ) -> bool {
        use crate::components::AttrKind;
        let d = self.dast;
        let (own, ty, copy) = {
            let el = &self.outlined(t).elems[e.index()];
            (el.node, el.component_type, el.copy)
        };
        if own == NodeId::NONE {
            return false;
        }
        // A copy has values of its own, which start at those of the one
        // shown at load, whose case or option it holds (COPIES-1.1). One
        // that a reference gives stays live (COPIES-1.6): told where each
        // option gives it by one, as a pick never changes.
        let picked = matches!(whole.steps[..], [.., Step::Item(Collection::Picks, _), _]);
        // Each, its prop, and how many give it by a reference.
        let mut read: Vec<(String, RefProp, usize)> = Vec::new();
        for &(b, x) in named {
            let node = self.outlined(b).elems[x.index()].node;
            if node == NodeId::NONE {
                return false;
            }
            for a in d.attrs(node) {
                let written = d.attr_name(a);
                if written == "name" || d.attr_peek(own, written).is_some() {
                    continue;
                }
                let by_reference = d
                    .attr_peek(node, written)
                    .is_some_and(|a| self.rd().attr_text(a).is_none());
                // One made from another has that one's attributes too.
                if crate::dast::is_extend_attr(written) {
                    return false;
                }
                let decl = (ty.def().attributes.iter()).find(|a| {
                    a.name.eq_ignore_ascii_case(written)
                        && matches!(
                            a.kind,
                            AttrKind::Scalar
                                | AttrKind::Value
                                | AttrKind::Flag { .. }
                                | AttrKind::FlagOrWords(_)
                                | AttrKind::OnOrRef
                        )
                });
                let name = decl.map(|a| a.name);
                let name = name.or_else(|| crate::components::derived::setting_read(ty, written));
                // An axis is the portion of it drawn, which a word gives.
                let prop = name.and_then(|n| {
                    // Private, so reached by its place.
                    match crate::components::containers::graph::portion_prop(n) {
                        Some(portion) => Some(RefProp {
                            of: ty,
                            sel: crate::components::PropSel::At(ty.prop_at(portion)?),
                        }),
                        None => RefProp::named(ty, n),
                    }
                });
                let (Some(name), Some(prop)) = (name, prop) else {
                    return false;
                };
                let found = read.iter().position(|(n, ..)| n == name);
                let at = found.unwrap_or_else(|| {
                    read.push((name.to_string(), prop, 0));
                    read.len() - 1
                });
                read[at].2 += usize::from(by_reference);
            }
        }
        if copy.unlinked()
            && (read.iter()).any(|&(_, _, live)| live > 0 && !(picked && live == named.len()))
        {
            return false;
        }
        let attrs = (read.into_iter())
            .map(|(name, prop, live)| {
                let mut plan = whole.clone();
                plan.prop = Some(prop);
                let q = self.ar.push_ref(plan);
                record_read(&mut self.work.reads, t, e, q);
                if live > 0 {
                    self.settled.attrs_by_reference.insert(q);
                }
                (name, q)
            })
            .collect();
        self.settled.attrs_of_cases.insert((t, e), attrs);
        true
    }

    /// Give group `at` of a branch clones of the children of `of`, a
    /// component in the case or option the branch follows, which path `p`
    /// reaches: what the tag around the choice, of `of`'s type, holds of it.
    fn clone_contents(
        &mut self,
        (bt, r): (TemplateId, ElemId),
        p: RefId,
        (b, x): (TemplateId, ElemId),
    ) -> Result<()> {
        self.wait_for_cells(b, x)?;
        let scope = self.rd().child_scope(bt, r);
        let unlinked = self.outlined(bt).elems[r.index()].copy.unlinked();
        let map = self.work.clones.maps.entry((bt, r)).or_default();
        map.from = b;
        map.to = bt;
        map.path = Some(p);
        map.unlinked = unlinked;
        map.elems.insert(x, r);
        let kids = self.clone_children(bt, b, x, scope, &[(x, r)], r)?;
        let el = &mut self.outlined_mut(bt).elems[r.index()];
        el.children = kids;
        el.extend = None;
        el.cloned = false;
        Ok(())
    }

    /// Extend `e` of a value ([`Self::find_extends_in_cases`]), whose
    /// reference `p` reads a name of conditional `cid`: a conditional
    /// following that one, each case an extend of its component `xs[k]`
    /// that writes what `e` does.
    fn extend_in_cases(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        cid: ChoiceId,
        xs: &[ElemId],
    ) -> Result<()> {
        self.ar.ref_mut(p).steps.pop();
        let node = self.outlined(t).elems[e.index()].node;
        self.copy_cases(t, e, p, cid, xs, false)?;
        self.write_in_each(t, e, node);
        self.outlined_mut(t).elems[e.index()].extend = None;
        Ok(())
    }

    /// Make the one component in each branch of choice `ne` the element
    /// written at `node`, which gives it its attributes.
    fn write_in_each(&mut self, t: TemplateId, ne: ElemId, node: NodeId) {
        let branches = match self.outlined(t).elems[ne.index()].body {
            Body::Choice(id) => self.settled.choices[id.index()].branches.clone(),
            _ => Vec::new(),
        };
        for b in branches {
            if let Some(r) = self.rd().one_elem(b) {
                self.outlined_mut(b).elems[r.index()].node = node;
            }
        }
    }

    /// Give each clone [`Self::clone_in_case`] makes the map of the copied
    /// container it is in, now that it is whole.
    pub(super) fn settle_case_clones(&mut self) {
        for (at, container) in std::mem::take(&mut self.case_clones) {
            let maps = &mut self.work.clones.maps;
            if let Some(around) = maps.get(&container).cloned()
                && let Some(map) = maps.get_mut(&at)
            {
                map.around = Some(Box::new(around));
            }
        }
    }

    /// Make tag `e`, which holds choice `ne` of one component of its type in
    /// each branch, that component: the tag itself shows none around it, a
    /// group, and each branch's is the element written, whose attributes it
    /// takes.
    fn stand_as_each_made(&mut self, t: TemplateId, e: ElemId, ne: ElemId) {
        let node = self.outlined(t).elems[e.index()].node;
        if node != NodeId::NONE {
            self.write_in_each(t, ne, node);
        }
        self.settled.stand_ins.insert((t, e), ne);
        let made = Role::Group.ty();
        let el = &mut self.outlined_mut(t).elems[e.index()];
        el.component_type = made;
        el.planned_as = made;
    }

    /// The every-branch error of the interface name reference `p` ends at,
    /// a group of several in one case and one collection in another, or,
    /// where a `group` is made of it, any two types or a name missing.
    fn iface_copy_differs(&self, p: RefId, group: bool) -> Option<Error> {
        let plan = &self.ar.refs[p.index()];
        let Some(Step::Iface(cid, path)) = plan.steps.last() else {
            return None;
        };
        let rd = self.rd();
        rd.iface_groups_differ(*cid, path, plan.node).or_else(|| {
            (group && plan.prop.is_none() && plan.entries.is_empty())
                .then(|| rd.iface_name_differs(*cid, path, plan.node))
                .flatten()
        })
    }

    /// Reference `p` of template `t`, `$e.n` naming whole an interface
    /// name of conditional `e` that is an extend adding nothing to another
    /// (`<conditionalContent extend="$cc" name="e"/>`), as that name of the
    /// one it extends (`$cc.n`). None for any other.
    fn through_linked_extend(&mut self, t: TemplateId, p: RefId) -> Option<RefId> {
        let plan = self.ar.refs[p.index()].clone();
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let [Step::Elem(x), Step::Iface(_, path)] = &plan.steps[..] else {
            return None;
        };
        let xt = self.rd().template_up(t, plan.hops);
        let el = &self.outlined(xt).elems[x.index()];
        let q = el.extend?;
        if el.node == NodeId::NONE || !self.only_links(el.node) {
            return None;
        }
        let mut via = self.ar.refs[q.index()].clone();
        if via.prop.is_some()
            || !via.entries.is_empty()
            || !via.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return None;
        }
        let (ct, ce) = self.rd().static_target(&self.ar, xt, q)?;
        let Body::Choice(cid) = self.outlined(ct).elems[ce.index()].body else {
            return None;
        };
        if !self.settled.choices[cid.index()].reactive {
            return None;
        }
        via.hops += plan.hops;
        via.steps.push(Step::Iface(cid, path.clone()));
        via.display = plan.display;
        via.node = plan.node;
        Some(self.ar.push_ref(via))
    }

    fn expand_container_copy_inner(&mut self, t: TemplateId, e: ElemId) -> Result<()> {
        if self.awaiting_extends.contains(&(t, e)) {
            return self.make_awaiting_extend(t, e);
        }
        // An extend of another made case by case, that one first.
        if self.settled.case_extends.contains(&(t, e)) {
            let el = &self.outlined(t).elems[e.index()];
            let (scope, a) = (el.name_scope, self.dast.attr_peek(el.node, "extend"));
            if let Some(m) = a.and_then(|a| self.rd().single_macro(a))
                && let Some(of) = self.whole_target(t, scope, m)
                && self.settled.case_extends.contains(&of)
            {
                self.expand_container_copy(of.0, of.1)?;
            }
        }
        let Some(p) = self.with_clones(|cp| cp.plan_extend(t, e))? else {
            // A group that holds the choice it is made from, beside content
            // of its own: its children are made.
            let el = &mut self.outlined_mut(t).elems[e.index()];
            el.extend = None;
            return Ok(());
        };
        // A tag made of another that stands for what each case or option
        // holds (`<graph extend="$g"/>`): made of each as that one is, not
        // of the group around them.
        if !(self.outlined(t).elems[e.index()].component_type).plays(Role::Group)
            && let plan = &self.ar.refs[p.index()]
            && plan.prop.is_none()
            && plan.entries.is_empty()
            && let Some(&Step::Elem(x)) = plan.steps.last()
            && let Some(at) = self.rd().static_target(&self.ar, t, p)
            && at.1 == x
        {
            if self.is_container_copy(at.0, at.1) {
                self.expand_container_copy(at.0, at.1)?;
            }
            if let Some(&ne) = self.settled.stand_ins.get(&at)
                && let Body::Choice(cid) = self.outlined(at.0).elems[ne.index()].body
            {
                let reactive = self.settled.choices[cid.index()].reactive;
                let steps = &mut self.ar.ref_mut(p).steps;
                *steps.last_mut().expect("its last step") = Step::Elem(ne);
                if reactive {
                    steps.push(Step::Iface(cid, Box::new([])));
                    if let Some((cid, xs)) = self.rd().iface_cases_of(&self.ar, p, true) {
                        return self.copy_iface_cases(t, e, p, cid, &xs);
                    }
                } else {
                    let one = IndexPlan::constant(1);
                    steps.push(Step::Item(Collection::Picks, one));
                    return self.copy_pick_of_several(t, e, p, (at.0, ne), 1, None, None);
                }
            }
        }
        // An extend of a select of one option that holds an answer: of it.
        if self.extends_answer(t, e)
            && let Some(b) = self.one_option_pick(t, p)
            && let Some(x) = self.rd().one_elem(b)
            && is_answer(self.outlined(b).elems[x.index()].component_type)
        {
            self.answer_cases
                .insert((t, e), self.ar.refs[p.index()].clone());
            let steps = &mut self.ar.ref_mut(p).steps;
            steps.extend([Step::InOption(b), Step::Elem(x)]);
        }
        // An extend of a conditional that holds an answer in each case: one
        // of each (REFERENCES-1.9, #5849).
        if self.extends_answer(t, e)
            && let Some((cid, xs)) = self.rd().iface_cases_of(&self.ar, p, true)
            && (self.settled.choices[cid.index()].branches.iter().zip(&xs))
                .all(|(&b, &x)| is_answer(self.outlined(b).elems[x.index()].component_type))
        {
            self.answer_cases
                .insert((t, e), self.ar.refs[p.index()].clone());
            self.copy_iface_cases(t, e, p, cid, &xs)?;
            self.answers_in_each(t, e);
            return Ok(());
        }
        if self.settled.case_extends.contains(&(t, e))
            && let Some((cid, xs)) = self.rd().iface_cases_of(&self.ar, p, true)
        {
            return self.extend_in_cases(t, e, p, cid, &xs);
        }
        // One of another made option by option is of its pick: of the one
        // component each option of that holds.
        if self.settled.case_extends.contains(&(t, e))
            && let plan = &self.ar.refs[p.index()]
            && let [.., Step::Elem(x), Step::Item(Collection::Picks, _)] = plan.steps[..]
            && let Ok((_, Some(at))) = self.rd().ref_target(&self.ar, t, p)
            && at.1 == x
            && self.settled.case_extends.contains(&at)
            && let Body::Choice(cid) = self.outlined(at.0).elems[x.index()].body
        {
            let whole = Step::Iface(cid, Box::new([]));
            self.ar.ref_mut(p).steps.push(whole);
        }
        if self.settled.case_extends.contains(&(t, e))
            && let Some((st, x, k, xs)) = self.named_in_each_option(p, true)
        {
            let node = self.outlined(t).elems[e.index()].node;
            self.ar.ref_mut(p).steps.pop();
            self.copy_pick_of_several(t, e, p, (st, x), k, Some(&xs), None)?;
            self.write_in_each(t, e, node);
            return Ok(());
        }
        // Planning made it again as the select it extends (#3893): it
        // copies nothing.
        if self.group_made_a_choice(t, e) {
            return Ok(());
        }
        // `<graph extend="$x.prop"/>` is no container copy: planning refuses
        // it as an extend of a prop.
        if self.ar.refs[p.index()].prop.is_some() {
            return Ok(());
        }
        // A repeat's item named from outside the repeat: what the item
        // extends, once the items are made (#4732).
        if !self.items_settled && self.names_item_from_outside(t, p) {
            self.item_copies.push((t, e));
            return Ok(());
        }
        let p = match self.item_named(t, p) {
            Some(q) => {
                self.outlined_mut(t).elems[e.index()].extend = Some(q);
                record_read(&mut self.work.reads, t, e, q);
                q
            }
            None => p,
        };
        // A spreadsheet's whole range, row, column or grid: its places,
        // each a `<cell>` that extends one (ADR 0134).
        if let Some(lines) = self.rd().grid_lines(&self.ar, t, p) {
            return self.copy_grid_lines(t, e, p, lines?);
        }
        // An extend that names nothing (warned where it is written) has
        // nothing to clone: the copy is its own children (ADR 0073).
        if self.ar.refs[p.index()].names_nothing() {
            return Ok(());
        }
        // A copy of a name in a case of a conditional's extend that adds
        // nothing (`copy="$e.p"`, `e` extending `cc`) is one of that name
        // in the conditional it extends: the extend is that one again, its
        // inputs that one's, and the copy's are its own (COPIES-1.2,
        // #3840).
        let p = match self.outlined(t).elems[e.index()].copy.unlinked() {
            true => match self.through_linked_extend(t, p) {
                Some(q) => {
                    // The name written reads the extend no more.
                    self.ar.ref_mut(p).steps.pop();
                    self.outlined_mut(t).elems[e.index()].extend = Some(q);
                    q
                }
                None => p,
            },
            false => p,
        };
        // So is a copy of an answer that extends another: one of that
        // other, with what the extend writes (COPIES-1.1).
        let p = match self.outlined(t).elems[e.index()].copy.unlinked() {
            true => self.through_extended_answers(t, e, p),
            false => p,
        };
        // A copy of a value with content of its own, by an index a value
        // gives (`<text copy="$r[$n]">!</text>`): the iteration it names
        // at load, with that content ([`Self::copy_value_by_index`]).
        // Planning refuses any other.
        if !self.outlined(t).elems[e.index()].component_type.container()
            && self.value_copy_by_index(self.outlined(t).elems[e.index()].node)
        {
            if let Some((it, y, n)) = self.value_by_index(t, e, p) {
                return self.copy_value_by_index(t, e, p, (it, y), n);
            }
            // A choice input or an answer by an index written holds clones
            // of what its source holds, as one of any other does (#5386).
            let node = self.outlined(t).elems[e.index()].node;
            if !self.choice_input_copy(node) && !self.answer_copy_with_content(node) {
                return Ok(());
            }
        }
        // A referent that is itself a copy has its clones first; one that
        // is a box has none to clone.
        // An index into a name, or a conditional, every case declares as a
        // collection: each case's (ADR 0143, #4584), before the path is
        // read as the conditional's.
        if !self.ar.refs[p.index()].entries.is_empty()
            && let Some((cid, xs)) = self.rd().iface_cases(&self.ar, p)
        {
            return self.copy_iface_cases(t, e, p, cid, &xs);
        }
        // A group named after an index into each case's collection (`<group
        // extend="$cc.r[1].g"/>`): the component each case's stands for,
        // case by case (#4596).
        if self.outlined(t).elems[e.index()]
            .component_type
            .plays(Role::Group)
            && let Some((cid, xs)) = self.rd().group_items(&self.ar, p)
        {
            return self.copy_iface_cases(t, e, p, cid, &xs);
        }
        // Only an answer is made from an answer: refused before the referent
        // is given its clones, which one that extends another answer gets
        // once that answer's own children are made.
        let named = match self.rd().ref_target(&self.ar, t, p) {
            Err(Error::AwaitsClones { template, elem }) if matches!(self.ar.refs[p.index()].steps.last(), Some(s) if *s == Step::Elem(ElemId::new(elem))) => {
                Some((TemplateId::new(template), ElemId::new(elem)))
            }
            Ok((_, at)) => at,
            Err(_) => None,
        };
        if let Some((nt, n)) = named {
            let ty = self.outlined(t).elems[e.index()].component_type;
            let of = self.outlined(nt).elems[n.index()].component_type;
            if is_answer(of) && !is_answer(ty) {
                return Err(Error::ExtendTypeMismatch {
                    referent: self.ar.ref_display(self.dast, p).to_string(),
                    referent_type: of.tag().into(),
                    component_type: ty.tag().into(),
                });
            }
        }
        let target = self.with_clones(|cp| cp.rd().ref_target(&cp.ar, t, p))?;
        let group = self.outlined(t).elems[e.index()]
            .component_type
            .plays(Role::Group);
        // The referent: an element of this template, or of another the
        // path reaches (a group copied into a case), whose children are
        // cloned here and read through the path.
        let (rt, r) = match self.rd().plan_elem_target(&self.ar, t, p) {
            Some(r) => (t, r),
            // A pick of a select of one option (`<group extend="$o[2]"/>`):
            // that option's content, cloned and read through the path, so
            // the clones are the pick's own, its draws included (#3894).
            None if let Some(b) = self.one_option_pick(t, p) => {
                self.settled.pick_copies.insert((t, e), p);
                (b, ROOT_SCOPE)
            }
            // An iteration of a repeat (`<group extend="$r[2]"/>`):
            // its content, cloned and read through the path, as a pick's
            // (REFERENCES-1.10, #3811).
            None if let Some(it) = self.one_iteration(t, p) => {
                self.settled.iteration_copies.insert((t, e), p);
                (it, ROOT_SCOPE)
            }
            // An iteration a cell names (`<group extend="$r[$k]"/>`), of
            // values: a component for each, reading its value there.
            None if let Some((it, xs)) = self.iteration_by_cell(t, e, p) => {
                self.settled.iteration_copies.insert((t, e), p);
                return self.copy_values_by_cell(t, e, p, it, &xs);
            }
            // An iteration an index a value gives names (`<p
            // extend="$r[$n]">`, #3811): a conditional of a copy of each
            // iteration, the one the index names shown, else a blank.
            // So is an item of a shuffle or a sort of elements (`$sh[1]`),
            // the one it puts there.
            None if let Some((cases, index)) = self.cases_by_index(t, e, p) => {
                return self.copy_cases_by_index(t, e, p, cases, index);
            }
            // A pick of a select of several options, each holding one
            // element: the copy holds a select picking as that pick does,
            // each option a copy of its element read through the pick
            // when it is that option (#3894).
            None if let Some((st, x, k)) = self.several_options_pick(t, p) => {
                self.settled.pick_copies.insert((t, e), p);
                let answer = self.extends_answer(t, e);
                if answer {
                    self.answer_cases
                        .insert((t, e), self.ar.refs[p.index()].clone());
                }
                self.copy_pick_of_several(t, e, p, (st, x), k, None, None)?;
                if answer {
                    self.answers_in_each(t, e);
                }
                return Ok(());
            }
            // A name every option of a select holds, read whole through
            // a pick (`<problem extend="$s.problem"/>`): as a pick of
            // several, each option a copy of what it names (#3894).
            // A name in a select is a part of it, shown though the select
            // is hidden (INHERITANCE-2.4): no whole pick's `hide`.
            None if let Some((st, x, k, xs)) = self.named_in_each_option(p, false) => {
                let whole = self.ar.refs[p.index()].clone();
                self.ar.ref_mut(p).steps.pop();
                return self.copy_pick_of_several(t, e, p, (st, x), k, Some(&xs), Some(whole));
            }
            // An interface name of a conditional read whole (`<p
            // copy="$cc.p"/>`): the copy holds a conditional following
            // that one, each case a copy of what that case names (#3840).
            None if let Some(error) = self.iface_copy_differs(p, group) => return Err(error),
            // On a group's tag, a group in every case (#4596): of one
            // value each, that value, read through the name; else a
            // conditional's cases.
            None if group && let Some((cid, xs)) = self.rd().iface_group_cases(&self.ar, p) => {
                // A copy holds the case shown when it is made
                // (COPIES-1.1): cases of its own.
                let unlinked = self.outlined(t).elems[e.index()].copy.unlinked();
                if !unlinked && let Some((ty, name)) = self.rd().iface_value(&self.ar, p) {
                    return self.copy_value_named_in_cases(t, e, p, ty, name);
                }
                return self.copy_iface_cases(t, e, p, cid, &xs);
            }
            None if let Some((cid, xs)) = self.rd().iface_cases(&self.ar, p) => {
                return self.copy_iface_cases(t, e, p, cid, &xs);
            }
            // A sequence a bare reference names there, one blank while no
            // case is shown.
            None if self.case_refs.contains_key(&(t, e))
                && let Some(found) = self.rd().iface_cases_of(&self.ar, p, true)
                && self.blank_for_a_sequence(&found) =>
            {
                return self.copy_iface_cases(t, e, p, found.0, &found.1);
            }
            None => {
                let plan = &self.ar.refs[p.index()];
                let ends_at_elem =
                    matches!(plan.steps.last(), Some(Step::Elem(_))) && plan.prop.is_none();
                match target {
                    (Some(_), Some(at)) if ends_at_elem => at,
                    _ => {
                        let tag = self.outlined(t).elems[e.index()].component_type.tag();
                        return Err(Error::UncopyableType(format!(
                            "<{tag}> from where its path cannot name one element"
                        )));
                    }
                }
            }
        };
        // A copy of an extend of a list copies the list (COPIES-2.1), and
        // one of an extend of a choice input its choices.
        let ty = self.outlined(t).elems[e.index()].component_type;
        let (rt, r) = match r != ROOT_SCOPE
            && self.outlined(t).elems[e.index()].copy.unlinked()
            && (ty.lists_entries() || crate::components::is_choice_input(ty))
        {
            true => self.list_extended(rt, r),
            false => (rt, r),
        };
        // One in a case or an option of what it copies holds itself
        // (NAMES-1.7). One written there directly is reached again while
        // it expands; a case's copies expand on their own, so each would
        // make another.
        if r != ROOT_SCOPE
            // A choice is made again, with a check of its own
            // (`rebuild_choice_extend`).
            && !matches!(self.outlined(rt).elems[r.index()].body, Body::Choice(_))
            && let Some(mut on_it) = self.within_its_copy(t, e, rt, r)
        {
            let label = self.rd().elem_label(rt, r);
            // Compiled again with each copy on the way round boxed.
            if !on_it.is_empty() {
                let node = on_it[0];
                on_it.order();
                on_it.dedup();
                let boxes = on_it.iter().copied().filter(|&n| n != node).collect();
                let error = Error::CycleAt {
                    label: label.clone(),
                    marks: on_it,
                    boxes,
                };
                self.boxes.fail(error, Some(node));
            }
            return Err(Error::Cycle(label));
        }
        // A copy of a group made again as the select it extends (`$gs` of
        // `<group name="gs" extend="$s"/>`, #3893): that select made again
        // here too, as the group is.
        if r != ROOT_SCOPE
            && self.outlined(t).elems[e.index()]
                .component_type
                .plays(Role::Group)
            && self.is_container_copy(rt, r)
        {
            self.expand_container_copy(rt, r)?;
        }
        if r != ROOT_SCOPE
            && self.outlined(t).elems[e.index()]
                .component_type
                .plays(Role::Group)
            && self.group_made_a_choice(rt, r)
            // A copy of what a conditional shows is not that conditional
            // again (#3841).
            && (self.outlined(rt).elems[r.index()]
                .component_type
                .choice_prop()
                .is_none()
                || self.only_links(self.outlined(t).elems[e.index()].node))
        {
            let ty = self.outlined(rt).elems[r.index()].component_type;
            {
                let el = &mut self.outlined_mut(t).elems[e.index()];
                el.component_type = ty;
                el.planned_as = ty;
            }
            // Found already: the path may lead through a branch.
            self.choice_extend_target = Some((rt, r));
            let mut done = HashSet::default();
            self.rebuild_choice_extend(t, e, Some(p), &[], &mut done, 0);
            self.choice_extend_target = None;
            // The lists its options hold settle now, as the group's did.
            self.settle_lists();
            return Ok(());
        }
        self.wait_for_cells(rt, r)?;
        Reader::new(self.dast, &self.settled).referent_type(
            &self.ar,
            self.boxes.visible(&self.tables),
            &mut self.work.reads,
            t,
            e,
            p,
        )?;
        let scope = self.rd().child_scope(t, e);
        let unlinked = self.outlined(t).elems[e.index()].copy.unlinked();
        let map = self.work.clones.maps.entry((t, e)).or_default();
        map.from = rt;
        map.to = t;
        map.path = (rt != t).then_some(p);
        map.unlinked = unlinked;
        map.elems.insert(r, e);
        if unlinked && r != ROOT_SCOPE {
            let origin = self.written_origin(rt, r);
            self.settled.copy_written_from.insert((t, e), origin);
        }
        let kids = self.clone_children(t, rt, r, scope, &[(r, e)], e)?;
        // The clones come first, then the copy's own children; a copy of
        // math notation (an `<m>`) with content of its own is that
        // content, its value (COPIES-1.10, #4969).
        let el = &self.outlined(t).elems[e.index()];
        let d = self.dast;
        let own_content = el.children.iter().any(|c| match c {
            Child::Text(s) => !d.strings.get(*s).trim().is_empty(),
            _ => true,
        });
        if !(unlinked && el.component_type.is_notation() && own_content) {
            self.outlined_mut(t).elems[e.index()]
                .children
                .splice(0..0, kids);
        }
        // A pick's content is its clones alone: the copy reads no
        // component of its own through the path.
        if r == ROOT_SCOPE {
            let el = &mut self.outlined_mut(t).elems[e.index()];
            el.extend = None;
            // A `$r[1]` made a group (#4586) is a plain group of its
            // clones, a copy of no one component.
            if el.node == NodeId::NONE {
                el.cloned = false;
            }
        }
        Ok(())
    }

    /// Element `e` of template `t` followed back through the copies and
    /// extends that made it, as their clone maps record them, to the one
    /// written in the source.
    fn written_origin(&self, mut t: TemplateId, mut e: ElemId) -> (TemplateId, ElemId) {
        let clones = &self.work.clones;
        for _ in 0..64 {
            if let Some(&((ft, from), _)) = clones.of.get(&(t, e)) {
                (t, e) = (ft, from);
                continue;
            }
            let Some(map) = clones.maps.get(&(t, e)) else {
                break;
            };
            let Some((&from, _)) = map.elems.iter().find(|&(_, &to)| to == e) else {
                break;
            };
            if (map.from, from) == (t, e) || from == ROOT_SCOPE {
                break;
            }
            (t, e) = (map.from, from);
        }
        (t, e)
    }

    /// Make the clones of each cell in component `r` of template `t`, or in
    /// the whole template for its root scope, which is about to be copied: one of a spreadsheet's cell by its address
    /// waits for the grids, and so does the copy, which has made nothing
    /// yet.
    fn wait_for_cells(&mut self, t: TemplateId, r: ElemId) -> Result<()> {
        if self.grids_made {
            return Ok(());
        }
        let below = |b: &Self, x: ElemId| -> Vec<ElemId> {
            let elem = |c: &Child| match c {
                Child::Elem(k) => Some(*k),
                _ => None,
            };
            let held = b.outlined(t);
            let children = match x {
                ROOT_SCOPE => &held.children,
                x => &held.elems[x.index()].children,
            };
            children.iter().filter_map(elem).collect()
        };
        let mut todo = below(self, r);
        while let Some(x) = todo.pop() {
            let el = &self.outlined(t).elems[x.index()];
            if el.clones_pending && el.component_type.tag() == "cell" {
                self.expand_container_copy(t, x)?;
                if self.grid_copies.contains(&(t, x)) {
                    return Err(Error::NoGridYet(self.rd().elem_label(t, x)));
                }
            }
            todo.extend(below(self, x));
        }
        Ok(())
    }

    /// Whether element `e` of template `t` is a `<group>` written to
    /// extend a select or a conditional, made again as that (#3893): a
    /// choice now, holding what it shows, so no container copy.
    fn group_made_a_choice(&self, t: TemplateId, e: ElemId) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        matches!(el.body, Body::Choice(_))
            && el.source() != NodeId::NONE
            && el.source() != el.node
            && el.node != NodeId::NONE
            && self.dast.kind(el.node) == NodeKind::Element
            && self.dast.str(el.node) == "group"
    }

    /// The repeat's body and the iteration, from 1, whose item reference
    /// `p` of template `t` names whole from outside the repeat, by a
    /// literal index: `$r[2].v`.
    fn item_outside(&self, t: TemplateId, p: RefId) -> Option<(TemplateId, usize)> {
        let plan = &self.ar.refs[p.index()];
        let [Step::Elem(x), Step::Iter(ip), Step::Elem(it)] = &plan.steps[..] else {
            return None;
        };
        if plan.prop.is_some() || !plan.entries.is_empty() || it.index() != 0 {
            return None;
        }
        let k = usize::try_from(ip.constant_value()?).ok()?;
        let st = self.rd().template_up(t, plan.hops);
        match self.outlined(st).elems[x.index()].body {
            Body::Repeat { template } => Some((template, k)),
            _ => None,
        }
    }

    /// Whether reference `p` of template `t` names from outside its repeat
    /// an item not typed yet.
    fn names_item_from_outside(&self, t: TemplateId, p: RefId) -> bool {
        self.item_outside(t, p)
            .and_then(|(sub, _)| self.outlined(sub).elems.first())
            .is_some_and(|x| x.node == NodeId::NONE && x.component_type.plays(Role::Item))
    }

    /// Reference `p` of template `t`, `$r[2].v` naming from outside its
    /// repeat an item that is content (ADR 0144), as one to what the item
    /// of that iteration extends, which it shows as it is (#4732). None
    /// for any other, and past the repeat's items.
    fn item_named(&mut self, t: TemplateId, p: RefId) -> Option<RefId> {
        let (sub, k) = self.item_outside(t, p)?;
        let Body::Choice(cid) = self.outlined(sub).elems[0].body else {
            return None;
        };
        let def = &self.settled.choices[cid.index()];
        if !def.by_iteration {
            return None;
        }
        let b = *def.branches.get(k.checked_sub(1)?)?;
        let [Child::Elem(x)] = self.outlined(b).children[..] else {
            return None;
        };
        let q = self.outlined(b).elems[x.index()].extend?;
        let mut via = self.ar.refs[q.index()].clone();
        if via.prop.is_some()
            || !via.entries.is_empty()
            || !via.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return None;
        }
        let plan = &self.ar.refs[p.index()];
        // The item's is read from its branch, in the repeat's body.
        via.hops = via.hops.checked_sub(2)? + plan.hops;
        via.display = plan.display.clone();
        via.node = plan.node;
        Some(self.ar.push_ref(via))
    }

    /// Reference `p`, planned in template `from`, as read from template
    /// `t`: the same when they are one; with more hops when `from` is
    /// around `t`; None otherwise.
    fn ref_read_from(&mut self, p: RefId, from: TemplateId, t: TemplateId) -> Option<RefId> {
        let mut at = t;
        let mut up = 0;
        while at != from {
            at = self.outlined(at).parent?.0;
            up += 1;
        }
        if up == 0 {
            return Some(p);
        }
        let mut plan = self.ar.refs[p.index()].clone();
        plan.hops += up;
        Some(self.ar.push_ref(plan))
    }

    /// The one option's template of the select whose pick reference `p`
    /// ends at, by a literal index, with no prop: `$o[2]`, `$o[2].p[1]`.
    /// The iteration template of the repeat reference `p` of template `t`
    /// ends in, by a literal index, when the path before is elements
    /// alone and reads no prop: `$r[2]`.
    fn one_iteration(&self, t: TemplateId, p: RefId) -> Option<TemplateId> {
        let plan = &self.ar.refs[p.index()];
        let n = plan.steps.len();
        if plan.prop.is_some() || !plan.entries.is_empty() || n < 2 {
            return None;
        }
        // A literal index, or an iteration's own (a repeat's item that
        // stands for an iteration, `$d`, #3825): a whole component is not
        // read through a cell (`$r[$k]` stays refused, #3811).
        let Step::Iter(ip) = &plan.steps[n - 1] else {
            return None;
        };
        if !ip.terms.iter().all(|term| {
            matches!(
                term,
                IndexTerm::Const(_) | IndexTerm::Iter(_) | IndexTerm::Holding(_)
            )
        }) {
            return None;
        }
        let (st, x) = self.repeat_iterated(t, p)?;
        match self.outlined(st).elems[x.index()].body {
            Body::Repeat { template } => Some(template),
            _ => None,
        }
    }

    /// The repeat whose iteration reference `p` of template `t` ends in,
    /// with its template: one reached by names, or through iterations of
    /// the repeats around it by literal indices those surely have
    /// (`$r[2][1]`, REPEATS-1.2, #3794).
    fn repeat_iterated(&self, t: TemplateId, p: RefId) -> Option<(TemplateId, ElemId)> {
        let plan = &self.ar.refs[p.index()];
        let (Step::Iter(_), before) = plan.steps.split_last()? else {
            return None;
        };
        let mut at = self.rd().template_up(t, plan.hops);
        let mut last = None;
        for step in before {
            match step {
                Step::Elem(x) => last = Some(*x),
                Step::Iter(ip) => {
                    let x = last.take()?;
                    let k = ip.constant_value()?;
                    if !self.surely_iterates(at, x, k) {
                        return None;
                    }
                    let Body::Repeat { template } = self.outlined(at).elems[x.index()].body else {
                        return None;
                    };
                    at = template;
                }
                _ => return None,
            }
        }
        Some((at, last?))
    }

    /// The iteration template a `<group>` `e` of template `t` extends by
    /// an index a cell gives (`$r[$k]`, REFERENCES-1.10), and the
    /// components it holds, when each is a value: a component is not read
    /// through a cell, its value is. None for a copy, which keeps the
    /// iteration it was made from.
    fn iteration_by_cell(
        &self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
    ) -> Option<(TemplateId, Vec<ElemId>)> {
        let el = &self.outlined(t).elems[e.index()];
        if !el.component_type.plays(Role::Group) || el.copy.unlinked() {
            return None;
        }
        let plan = &self.ar.refs[p.index()];
        let [before @ .., Step::Elem(x), Step::Iter(ip)] = &plan.steps[..] else {
            return None;
        };
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || !ip.is_dynamic()
            || !before.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return None;
        }
        let Body::Repeat { template } =
            self.outlined(self.rd().template_up(t, plan.hops)).elems[x.index()].body
        else {
            return None;
        };
        let mut xs = Vec::new();
        for c in &self.outlined(template).children {
            match *c {
                Child::Text(s) if self.dast.strings.get(s).trim().is_empty() => {}
                Child::Elem(x) => {
                    let el = &self.outlined(template).elems[x.index()];
                    let ty = el.component_type;
                    if !ty.copyable()
                        || ty.symbolic()
                        || ty.is_input()
                        || !matches!(el.body, Body::Plain)
                        || ty.resolve_prop("value").is_none()
                        // Its own `hide` or how it is shown would be lost.
                        || el.node == NodeId::NONE
                        || self
                            .dast
                            .attrs(el.node)
                            .any(|a| !self.dast.attr_name(a).eq_ignore_ascii_case("name"))
                        || self.dast.children(el.node).iter().any(|&c| {
                            self.dast.kind(c) == NodeKind::Element
                                && self.rd().is_presentation_child(c)
                        })
                    {
                        return None;
                    }
                    xs.push(x);
                }
                _ => return None,
            }
        }
        Some((template, xs))
    }

    /// Make element `ne` of template `t` a reactive choice of `branches`
    /// picking its case by an index (`by`), written in attribute `at`: no
    /// case is an `<else>`, each shown while what `at` names is there. One
    /// made for a `$ref` child has no attribute: its cases are read as
    /// a repeat's item's are, by position.
    fn push_by_index(
        &mut self,
        (t, ne): (TemplateId, ElemId),
        branches: &[TemplateId],
        by: ByIndex,
        at: Option<AttrId>,
    ) {
        let cases = branches.len();
        let id = self.settled.choices.len();
        self.settled.choices.push(ChoiceDef {
            at: (t, ne),
            reactive: true,
            branches: branches.to_vec(),
            branch_keys: (1..=cases)
                .map(|k| format!("iteration#{k}").into())
                .collect(),
            conditions: vec![at; cases],
            num_to_select: Some(1),
            count_at: None,
            with_replacement: false,
            replacement_at: None,
            replacement_by: None,
            weights: vec![1.0; cases],
            weights_at: Vec::new(),
            for_variants: Vec::new(),
            iface: HashMap::default(),
            used: Vec::new(),
            used_at: HashMap::default(),
            follows: None,
            follow_pick: None,
            follow_held: false,
            by_iteration: false,
            in_order: None,
            by_index: Some(by),
        });
        self.set_choice(t, ne, ChoiceId::from_index(id));
    }

    /// The repeat's iteration template, the one element it holds and how
    /// many iterations there are at load, where value `e` of template `t`
    /// copies through reference `p` an iteration by an index a value gives
    /// (`<text copy="$r[$n]">!</text>`).
    fn value_by_index(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
    ) -> Option<(TemplateId, ElemId, usize)> {
        let el = &self.outlined(t).elems[e.index()];
        if !el.copy.unlinked() && el.component_type.def().static_count.is_none() {
            return None;
        }
        let plan = &self.ar.refs[p.index()];
        let Some(Step::Iter(ip)) = plan.steps.last() else {
            return None;
        };
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || !ip.is_dynamic()
            || ip
                .terms
                .iter()
                .any(|term| matches!(term, IndexTerm::Iter(_) | IndexTerm::Holding(_)))
        {
            return None;
        }
        let (st, x) = self.repeat_iterated(t, p)?;
        let Body::Repeat { template: it } = self.outlined(st).elems[x.index()].body else {
            return None;
        };
        let mut held = self.outlined(it).children.iter().filter(|c| match c {
            Child::Text(s) => !self.dast.strings.get(*s).trim().is_empty(),
            _ => true,
        });
        let (Some(&Child::Elem(y)), None) = (held.next(), held.next()) else {
            return None;
        };
        if !matches!(self.outlined(it).elems[y.index()].body, Body::Plain) {
            return None;
        }
        let n = usize::try_from(self.rd().iterations_at_load(st, x)?).ok()?;
        (1..MAX_INDEXED_ITERATIONS)
            .contains(&n)
            .then_some((it, y, n))
    }

    /// Warn at element `e` of template `t` where the index `index` of its
    /// reference `p` is fixed when compiled, a value nothing writes, and
    /// names none of the `n` iterations (DIAGNOSTICS-2.2): so it is decided
    /// from the source, for good (#3949, ADR 0013).
    fn warn_fixed_index_past(
        &mut self,
        (t, e): (TemplateId, ElemId),
        index: &IndexPlan,
        p: RefId,
        n: usize,
    ) {
        let Some(k) = self.fixed_index(t, index) else {
            return;
        };
        if k.fract() == 0.0 && k >= 1.0 && k <= n as f64 {
            return;
        }
        let node = self.outlined(t).elems[e.index()].node;
        let Some(m) = (node != NodeId::NONE)
            .then(|| self.dast.attr(node, "extend"))
            .flatten()
            .and_then(|a| self.rd().single_macro(a))
        else {
            return;
        };
        let Some((st, x)) = self.repeat_iterated(t, p) else {
            return;
        };
        let tag = self.outlined(st).elems[x.index()].component_type.tag();
        let reference = format!("${}", self.dast.macro_written(m));
        let plural = if n == 1 { "iteration" } else { "iterations" };
        let mut w = Diagnostic::warning(
            "doenet-w0181",
            Some(node),
            format!("`{reference}`: the `<{tag}>` made only {n} {plural}."),
        );
        w.args = crate::diagnostics::texts(vec![
            ("reference", reference),
            ("component", tag.to_string()),
            ("kind", "iteration".to_string()),
            ("count", n.to_string()),
        ]);
        self.ar.report(w);
    }

    /// The value of index `index`, read from template `t`, where it is
    /// fixed when compiled: constants, and values written as one number
    /// (`<number name="n">5</number>`) that are no input and that no
    /// attribute that writes (`target`, `bindValueTo`) names anywhere.
    fn fixed_index(&self, t: TemplateId, index: &IndexPlan) -> Option<f64> {
        let d = self.dast;
        let mut sum = 0.0;
        for term in &index.terms {
            let (v, neg) = match *term {
                IndexTerm::Const(k) => (k as f64, false),
                IndexTerm::Cell(q, neg) => {
                    if !matches!(self.ar.refs[q.index()].steps.last(), Some(Step::Elem(_)))
                        || self.ar.refs[q.index()].prop.is_some()
                    {
                        return None;
                    }
                    let (_, Some((rt, x))) = self.rd().ref_target(&self.ar, t, q).ok()? else {
                        return None;
                    };
                    let el = &self.outlined(rt).elems[x.index()];
                    let node = el.node;
                    if node == NodeId::NONE
                        || el.cloned
                        || el.component_type.is_input()
                        || d.attrs(node)
                            .any(|a| !d.attr_name(a).eq_ignore_ascii_case("name"))
                    {
                        return None;
                    }
                    let [c] = d.children(node) else {
                        return None;
                    };
                    if d.kind(*c) != NodeKind::Text {
                        return None;
                    }
                    let v = d.str(*c).trim().parse::<f64>().ok()?;
                    let name = d.attr(node, "name").and_then(|a| self.rd().attr_text(a))?;
                    if self.written_somewhere(&name) {
                        return None;
                    }
                    (v, neg)
                }
                IndexTerm::Iter(_) | IndexTerm::Holding(_) => return None,
            };
            sum += if neg { -v } else { v };
        }
        Some(sum)
    }

    /// Whether an attribute that writes a value (`target`, `bindValueTo`)
    /// names `name` anywhere in the document.
    fn written_somewhere(&self, name: &str) -> bool {
        let d = self.dast;
        (0..d.len()).map(NodeId::from_index).any(|n| {
            d.attrs(n).any(|a| {
                let an = d.attr_name(a);
                (an.eq_ignore_ascii_case("target") || an.eq_ignore_ascii_case("bindValueTo"))
                    && d.attr_children(a).iter().any(|&c| {
                        d.is_macro(c)
                            && d.macro_path(c)
                                .iter()
                                .any(|&s| d.strings.get(s).eq_ignore_ascii_case(name))
                    })
            })
        })
    }

    /// Make value copy `e` of template `t` ([`Self::value_by_index`]) a
    /// group holding what it copies at load: case `k`, a copy of the one
    /// element `y` of iteration `k` with what `e` writes, while the index
    /// names iteration `k` (at load, for a copy, which holds what it copies,
    /// COPIES-2.2); a blank while it names none (REFERENCES-1.1).
    fn copy_value_by_index(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        (_, y): (TemplateId, ElemId),
        n: usize,
    ) -> Result<()> {
        let plan = self.ar.refs[p.index()].clone();
        let Some(Step::Iter(index)) = plan.steps.last().cloned() else {
            return Ok(());
        };
        let (copy, own, ty) = {
            let el = &self.outlined(t).elems[e.index()];
            (el.copy, el.children.clone(), el.component_type)
        };
        let node = self.outlined(t).elems[e.index()].node;
        let at = (node != NodeId::NONE)
            .then(|| self.dast.attr(node, "extend"))
            .flatten();
        let scope = self.rd().child_scope(t, e);
        let down = self.ar.plan_down(&plan, 1);
        let ne = self.push_elem_visible_to(
            t,
            NodeId::NONE,
            Role::Conditional.ty(),
            StrId::NONE,
            scope,
            e,
        )?;
        let mut branches = Vec::with_capacity(n);
        for k in 1..=n {
            let bt = self.push_template(Some((t, ne)));
            let r = self.add_synthetic(bt, ty, StrId::NONE);
            let mut through = down.clone();
            if let Some(Step::Iter(at)) = through.steps.last_mut() {
                *at = IndexPlan::constant(k as i64);
            }
            through.steps.push(Step::Elem(y));
            let rp = self.ar.push_ref(through);
            let el = &mut self.outlined_mut(bt).elems[r.index()];
            el.extend = Some(rp);
            el.copy = copy;
            el.children = own.clone();
            el.node = node;
            self.work.to_plan.push((bt, r));
            self.outlined_mut(bt).children = vec![Child::Elem(r)];
            branches.push(bt);
        }
        let count = n as u32;
        let held = copy.unlinked();
        self.warn_fixed_index_past((t, e), &index, p, n);
        let by = ByIndex {
            index: index.clone(),
            count,
            blank: false,
            held,
            no_case: None,
        };
        self.push_by_index((t, ne), &branches, by, at);
        self.work.to_plan.push((t, ne));
        let by = ByIndex {
            index,
            count,
            blank: true,
            held,
            no_case: None,
        };
        let nb = self.push_blank_by_index(t, e, plan.display.clone(), by, at)?;
        let el = &mut self.outlined_mut(t).elems[e.index()];
        el.component_type = Role::Group.ty();
        el.planned_as = Role::Group.ty();
        el.children = vec![Child::Elem(ne), Child::Elem(nb)];
        el.extend = None;
        el.cloned = false;
        Ok(())
    }

    /// What container `e` of template `t` extends through reference `p`
    /// by an index a value gives, case by case: the path to each thing the
    /// index may name, read one template down, and the index. An
    /// iteration of a repeat whose DoenetML fixes its count (`<p
    /// extend="$r[$n]">`), or an item of a shuffle or a sort of elements
    /// (`$sh[1]`, which its order gives). None where `e` writes an element
    /// of its own: [`Self::copy_cases_by_index`] makes one case for each.
    fn cases_by_index(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
    ) -> Option<(Vec<RefPlan>, IndexPlan)> {
        let el = &self.outlined(t).elems[e.index()];
        let ty = el.component_type;
        // A group's own components stay its own, after what it shows.
        if !ty.container()
            || !ty.plays(Role::Group) && el.children.iter().any(|c| !matches!(c, Child::Text(_)))
        {
            return None;
        }
        if let Some(cases) = self.gathered_cases(t, p)
            && let Some(Step::Item(_, ip)) = self.ar.refs[p.index()].steps.last()
        {
            return Some((cases, ip.clone()));
        }
        let plan = self.ar.refs[p.index()].clone();
        let (Some(Step::Iter(ip) | Step::Item(Collection::Items, ip)), before) = (
            plan.steps.last(),
            &plan.steps[..plan.steps.len().saturating_sub(1)],
        ) else {
            return None;
        };
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || !ip.is_dynamic()
            || ip
                .terms
                .iter()
                .any(|term| matches!(term, IndexTerm::Iter(_) | IndexTerm::Holding(_)))
        {
            return None;
        }
        let ip = ip.clone();
        let down = self.ar.plan_down(&plan, 1);
        let cases: Vec<RefPlan> = match plan.steps.last() {
            Some(Step::Iter(_)) => {
                let (st, x) = self.repeat_iterated(t, p)?;
                let n = usize::try_from(self.rd().iterations_at_load(st, x)?).ok()?;
                (1..=n)
                    .map(|k| {
                        let mut through = down.clone();
                        if let Some(Step::Iter(at)) = through.steps.last_mut() {
                            *at = IndexPlan::constant(k as i64);
                        }
                        through
                    })
                    .collect()
            }
            _ => {
                // The items written as elements of a shuffle or a sort in
                // this template, reached by names alone.
                let [.., Step::Elem(x)] = before else {
                    return None;
                };
                if !before.iter().all(|s| matches!(s, Step::Elem(_))) {
                    return None;
                }
                let st = self.rd().template_up(t, plan.hops);
                let of = &self.outlined(st).elems[x.index()];
                if !of.component_type.reads_literals_as_math() {
                    return None;
                }
                let moved =
                    Reader::new(self.dast, &self.settled).items_shuffled(&mut self.ar, st, *x);
                let items = self.rd().list_items(st, *x);
                let written = || -> Option<Vec<ElemId>> {
                    items
                        .iter()
                        .map(|c| match *c {
                            Child::Elem(y)
                                if matches!(
                                    self.outlined(st).elems[y.index()].body,
                                    Body::Plain
                                ) =>
                            {
                                Some(y)
                            }
                            _ => None,
                        })
                        .collect()
                };
                let xs = moved.or_else(written)?;
                xs.into_iter()
                    .map(|y| {
                        let mut through = down.clone();
                        if let Some(last) = through.steps.last_mut() {
                            *last = Step::Elem(y);
                        }
                        through
                    })
                    .collect()
            }
        };
        (1..MAX_INDEXED_ITERATIONS)
            .contains(&cases.len())
            .then_some((cases, ip))
    }

    /// Whether reference `p` of template `t` names, by its place, an item
    /// of a shuffle of components (`$sh[1]`, LISTS-2.5, #3163).
    fn names_an_item_shuffled(&mut self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        let [before @ .., Step::Item(Collection::Items, _)] = &plan.steps[..] else {
            return false;
        };
        let Some(&Step::Elem(x)) = before.last() else {
            return false;
        };
        let st = self.rd().template_up(t, plan.hops);
        plan.prop.is_none()
            && plan.entries.is_empty()
            && before.iter().all(|s| matches!(s, Step::Elem(_)))
            && Reader::new(self.dast, &self.settled)
                .items_shuffled(&mut self.ar, st, x)
                .is_some()
    }

    /// The element `case`, a path one template down from `t`, names, also
    /// one in an iteration, as a collect may gather.
    fn case_target(&self, t: TemplateId, case: &RefPlan) -> Option<(TemplateId, ElemId)> {
        let mut st = self.rd().template_up(t, case.hops - 1);
        let mut at = None;
        for step in &case.steps {
            match (step, at) {
                (&Step::Elem(x), _) => at = Some(x),
                (Step::Iter(_), Some(x)) => {
                    let Body::Repeat { template } = self.outlined(st).elems[x.index()].body else {
                        return None;
                    };
                    (st, at) = (template, None);
                }
                _ => return None,
            }
        }
        at.map(|x| (st, x))
    }

    /// Make container `e` of template `t`, extending what an index a
    /// value gives names through reference `p`, one holding a conditional
    /// whose case `k` is a copy of what `cases[k]` reads with what `e`
    /// writes after it, shown while the index is `k`; while it names none,
    /// none is shown, and a container that is no group shows a blank,
    /// without what it writes (REFERENCES-1.1, #3811).
    fn copy_cases_by_index(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        cases: Vec<RefPlan>,
        index: IndexPlan,
    ) -> Result<()> {
        let plan = self.ar.refs[p.index()].clone();
        let n = cases.len();
        let (copy, mut own) = {
            let el = &self.outlined(t).elems[e.index()];
            (el.copy, el.children.clone())
        };
        // Components it writes, in a group, which are in this template.
        let after = match own.iter().any(|c| !matches!(c, Child::Text(_))) {
            true => std::mem::take(&mut own),
            false => Vec::new(),
        };
        let item = matches!(
            plan.steps.last(),
            Some(Step::Item(Collection::Items | Collection::Gathered, _))
        );
        let shuffled = self.outlined(t).elems[e.index()].node == NodeId::NONE && item;
        // The components of its own type that the cases name, items of a
        // shuffle or a sort: it holds what each holds (`<p
        // extend="$sh[2]">`, LISTS-2.5).
        let of: Option<Vec<(TemplateId, ElemId)>> = {
            let el = &self.outlined(t).elems[e.index()];
            let ty = el.component_type;
            (el.node != NodeId::NONE && !ty.plays(Role::Group) && item)
                .then(|| {
                    (cases.iter())
                        .map(|case| {
                            let (st, x) = self.case_target(t, case)?;
                            (self.outlined(st).elems[x.index()].component_type == ty)
                                .then_some((st, x))
                        })
                        .collect()
                })
                .flatten()
        };
        if let Some(of) = &of {
            self.hold_what_each_holds(t, e, of, plan.clone())?;
            // Attributes that differ are each item's (a `hide` of one).
            if !self.settled.holds_contents.contains(&(t, e))
                && !self.reads_attrs_of_each(t, e, of, &plan)
            {
                return Err(Error::Unsupported(
                    "a tag made from an item of a shuffle whose items write different attributes"
                        .into(),
                ));
            }
        }
        // Each case a group of what it copies and what `e` writes, shown
        // in `e` as `<p extend="$r[2]">!</p>` shows them.
        let ty = Role::Group.ty();
        let scope = self.rd().child_scope(t, e);
        let ne = self.push_elem_visible_to(
            t,
            NodeId::NONE,
            Role::Conditional.ty(),
            StrId::NONE,
            scope,
            e,
        )?;
        let mut branches = Vec::with_capacity(n);
        for (i, through) in cases.into_iter().enumerate() {
            let bt = self.push_template(Some((t, ne)));
            let gathered = (shuffled.then(|| self.case_target(t, &through))).flatten();
            let rp = self.ar.push_ref(through);
            // `$sh[1]` of an item that is no group is one as it is. (A
            // written `<group extend="$sh[1]"/>` of one is an error.)
            let target = (self.rd().static_target(&self.ar, bt, rp)).or(gathered);
            let named = target.map(|(rt, x)| &self.outlined(rt).elems[x.index()]);
            // A conditional (a `<feedback>`, #3767) is shown again whole,
            // as `$f` shows it, before what `e` writes.
            if let Some(named) = named.filter(|el| matches!(el.body, Body::Choice(_))) {
                let ty = named.component_type;
                let r = self.add_synthetic(bt, ty, StrId::NONE);
                self.outlined_mut(bt).elems[r.index()].extend = Some(rp);
                self.rebuild_choice_extend(bt, r, Some(rp), &[], &mut HashSet::default(), 0);
                self.work.to_plan.push((bt, r));
                self.outlined_mut(bt).children = std::iter::once(Child::Elem(r))
                    .chain(own.iter().cloned())
                    .collect();
                branches.push(bt);
                continue;
            }
            let ty = (named.map(|el| el.component_type))
                .filter(|_| shuffled)
                .unwrap_or(ty);
            let r = self.add_synthetic(bt, ty, StrId::NONE);
            let el = &mut self.outlined_mut(bt).elems[r.index()];
            el.extend = Some(rp);
            el.copy = copy;
            match &of {
                Some(of) => self.clone_contents((bt, r), rp, of[i])?,
                None => self.expand_container_copy(bt, r)?,
            }
            self.outlined_mut(bt).elems[r.index()]
                .children
                .extend(own.iter().cloned());
            self.work.to_plan.push((bt, r));
            self.outlined_mut(bt).children = vec![Child::Elem(r)];
            self.lift_names(bt, r);
            branches.push(bt);
        }
        let count = n as u32;
        let node = self.outlined(t).elems[e.index()].node;
        let at = (node != NodeId::NONE)
            .then(|| self.dast.attr(node, "extend"))
            .flatten();
        let by = ByIndex {
            index: index.clone(),
            count,
            blank: false,
            held: false,
            no_case: None,
        };
        self.push_by_index((t, ne), &branches, by, at);
        self.register_branch_names(t, ne, &branches, e);
        self.work.to_plan.push((t, ne));
        // The blank, a value made from nothing, shown beside it while the
        // index names no iteration: a missing container is one, a group
        // shows nothing (REFERENCES-1.1).
        if self.outlined(t).elems[e.index()]
            .component_type
            .plays(Role::Group)
        {
            let el = &mut self.outlined_mut(t).elems[e.index()];
            el.children = vec![Child::Elem(ne)];
            el.children.extend(after);
            el.extend = None;
            el.cloned = false;
            return Ok(());
        }
        let by = ByIndex {
            index,
            count,
            blank: true,
            held: false,
            no_case: None,
        };
        let nb = self.push_blank_by_index(t, e, plan.display.clone(), by, at)?;
        let el = &mut self.outlined_mut(t).elems[e.index()];
        el.children = vec![Child::Elem(ne), Child::Elem(nb)];
        el.extend = None;
        el.cloned = false;
        Ok(())
    }

    /// A choice in `e` of a blank, a value made from nothing, shown while
    /// the index `by` reads names nothing.
    fn push_blank_by_index(
        &mut self,
        t: TemplateId,
        e: ElemId,
        display: RefDisplay,
        by: ByIndex,
        at: Option<AttrId>,
    ) -> Result<ElemId> {
        let scope = self.rd().child_scope(t, e);
        let ty = Role::Conditional.ty();
        let nb = self.push_elem_visible_to(t, NodeId::NONE, ty, StrId::NONE, scope, e)?;
        let bt = self.push_template(Some((t, nb)));
        let r = self.add_synthetic(bt, Role::MathValue.ty(), StrId::NONE);
        let nothing = RefPlan::made(0, vec![Step::Nothing], None, display);
        let nothing = self.ar.push_ref(nothing);
        self.outlined_mut(bt).elems[r.index()].extend = Some(nothing);
        self.work.to_plan.push((bt, r));
        self.outlined_mut(bt).children = vec![Child::Elem(r)];
        self.push_by_index((t, nb), &[bt], by, at);
        self.work.to_plan.push((t, nb));
        Ok(nb)
    }

    /// Whether each case of a conditional with no else names a sequence
    /// whose entries the DoenetML fixes, `xs[k]` case `k`'s.
    fn blank_for_a_sequence(&self, (cid, xs): &(ChoiceId, Vec<ElemId>)) -> bool {
        let def = &self.settled.choices[cid.index()];
        def.may_show_none()
            && def.branches.iter().zip(xs).all(|(&b, &x)| {
                crate::components::values::sequence::is_static_sequence(
                    self.outlined(b).elems[x.index()].component_type,
                )
            })
    }

    /// The blank a bare reference to a name in the cases of conditional
    /// `cid` shows in `e` while no case is shown (CHOICES-1.5), where the
    /// conditional, which `p` reads, has no else. None in a graph, which
    /// draws none.
    fn blank_with_no_case(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        cid: ChoiceId,
    ) -> Result<Option<ElemId>> {
        let def = &self.settled.choices[cid.index()];
        let cases = def.branches.len();
        let of = def.at;
        if !self.case_refs.contains_key(&(t, e)) || !def.may_show_none() {
            return Ok(None);
        }
        let mut around = self.outlined(t).elems[e.index()].name_scope;
        while around != ROOT_SCOPE {
            let el = &self.outlined(t).elems[around.index()];
            if el.component_type.graph_bounds().is_some() {
                return Ok(None);
            }
            around = el.name_scope;
        }
        let ty = self.outlined(of.0).elems[of.1.index()].component_type;
        let Some(choice) = ty.choice_prop() else {
            return Ok(None);
        };
        let mut plan = self.ar.refs[p.index()].clone();
        let (node, display) = (plan.node, plan.display.clone());
        plan.prop = Some(RefProp::of(ty, PropSel::At(PropAt::Position(choice))));
        plan.entries.clear();
        plan.node = NodeId::NONE;
        let case = self.ar.push_ref(plan);
        let by = ByIndex {
            index: IndexPlan {
                terms: vec![IndexTerm::Cell(case, false)],
            },
            count: cases as u32,
            blank: true,
            held: false,
            no_case: Some((node, cid)),
        };
        self.push_blank_by_index(t, e, display, by, None).map(Some)
    }

    /// Give group `e` of template `t` one component of type `ty` reading
    /// what `p` names, a group of one value in every case, by `name`, that
    /// value's in each of them.
    fn copy_value_named_in_cases(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        ty: ComponentType,
        name: StrId,
    ) -> Result<()> {
        let scope = self.rd().child_scope(t, e);
        let ne = self.push_elem_visible_to(t, NodeId::NONE, ty, name, scope, e)?;
        let copy = self.outlined(t).elems[e.index()].copy;
        let el = &mut self.outlined_mut(t).elems[ne.index()];
        el.extend = Some(p);
        el.copy = copy;
        self.work.to_plan.push((t, ne));
        // Planned as one written with `extend` is.
        self.settled.branch_prop_elems.insert((t, ne));
        let el = &mut self.outlined_mut(t).elems[e.index()];
        el.children.insert(0, Child::Elem(ne));
        el.extend = None;
        if el.node == NodeId::NONE {
            el.cloned = false;
        }
        Ok(())
    }

    /// Give group `e` of template `t` a component for each of `xs`, those
    /// of iteration `it`, which `p` reaches by a cell: of its type and
    /// name, reading its value there.
    fn copy_values_by_cell(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        it: TemplateId,
        xs: &[ElemId],
    ) -> Result<()> {
        let scope = self.rd().child_scope(t, e);
        let mut kids = Vec::with_capacity(xs.len());
        for &x in xs {
            let el = &self.outlined(it).elems[x.index()];
            let (ty, name) = (el.component_type, el.name);
            let mut plan = self.ar.refs[p.index()].clone();
            plan.steps.push(Step::Elem(x));
            plan.prop = ty.resolve_prop("value").map(|sel| RefProp::of(ty, sel));
            let rp = self.ar.push_ref(plan);
            let ne = self.push_elem_visible_to(t, NodeId::NONE, ty, name, scope, e)?;
            self.outlined_mut(t).elems[ne.index()].extend = Some(rp);
            self.work.to_plan.push((t, ne));
            // Planned as one written with `extend` is.
            self.settled.branch_prop_elems.insert((t, ne));
            kids.push(Child::Elem(ne));
        }
        let el = &mut self.outlined_mut(t).elems[e.index()];
        el.children.splice(0..0, kids);
        el.extend = None;
        if el.node == NodeId::NONE {
            el.cloned = false;
        }
        Ok(())
    }

    /// Whether the iteration reference `p` of template `t` ends in (as
    /// [`Self::one_iteration`] reads it) is one the repeat surely has: an
    /// iteration's own index, or a literal within the iterations its
    /// DoenetML fixes, a literal `for` or a `from` and `to` written as
    /// integers. One past them stays a reference, an error where it is
    /// read (DIAGNOSTICS-2.7).
    fn iteration_in_fixed_range(&self, t: TemplateId, p: RefId) -> bool {
        let Some(Step::Iter(ip)) = self.ar.refs[p.index()].steps.last() else {
            return false;
        };
        let Some((st, x)) = self.repeat_iterated(t, p) else {
            return false;
        };
        ip.constant_value()
            .is_none_or(|k| self.surely_iterates(st, x, k))
    }

    /// Whether repeat `x` of template `st` surely has an iteration `k`: one
    /// of those its DoenetML fixes.
    fn surely_iterates(&self, st: TemplateId, x: ElemId, k: i64) -> bool {
        self.rd()
            .iterations_at_load(st, x)
            .is_some_and(|n| (1..=n).contains(&k))
    }

    fn one_option_pick(&self, t: TemplateId, p: RefId) -> Option<TemplateId> {
        let plan = &self.ar.refs[p.index()];
        let n = plan.steps.len();
        if plan.prop.is_some() || !plan.entries.is_empty() || n < 2 {
            return None;
        }
        let Step::Item(Collection::Picks, ip) = &plan.steps[n - 1] else {
            return None;
        };
        ip.constant_value()?;
        let rd = self.rd();
        let (st, x) = match &plan.steps[n - 2] {
            Step::Elem(x)
                if plan.steps[..n - 2]
                    .iter()
                    .all(|s| matches!(s, Step::Elem(_))) =>
            {
                (rd.template_up(t, plan.hops), *x)
            }
            Step::Iface(cid, path) => rd.iface_path_target(*cid, path)?,
            _ => return None,
        };
        let Body::Choice(cid) = self.outlined(st).elems[x.index()].body else {
            return None;
        };
        let def = &self.settled.choices[cid.index()];
        match def.branches[..] {
            [b] if !def.reactive => Some(b),
            _ => None,
        }
    }

    /// The select whose pick reference `p` ends at, by a literal index `k`,
    /// with no prop, when it picks among several options each holding
    /// one element: `$o[2]`.
    fn several_options_pick(&self, t: TemplateId, p: RefId) -> Option<(TemplateId, ElemId, u32)> {
        let plan = &self.ar.refs[p.index()];
        let n = plan.steps.len();
        if plan.prop.is_some() || !plan.entries.is_empty() || n < 2 {
            return None;
        }
        let Step::Item(Collection::Picks, ip) = &plan.steps[n - 1] else {
            return None;
        };
        let k = u32::try_from(ip.constant_value()?)
            .ok()
            .filter(|&k| k >= 1)?;
        let rd = self.rd();
        let (st, x) = match &plan.steps[n - 2] {
            Step::Elem(x)
                if plan.steps[..n - 2]
                    .iter()
                    .all(|s| matches!(s, Step::Elem(_))) =>
            {
                (rd.template_up(t, plan.hops), *x)
            }
            _ => return None,
        };
        let Body::Choice(cid) = self.outlined(st).elems[x.index()].body else {
            return None;
        };
        let def = &self.settled.choices[cid.index()];
        (!def.reactive
            && def.branches.len() > 1
            && def.branches.iter().all(|&b| rd.one_elem(b).is_some()))
        .then_some((st, x, k))
    }

    /// The select whose pick reference `p` reads interface name `path` of
    /// (`$s.problem`, `$s[2].problem`), by a literal index `k`, with no
    /// prop, when each of its options has one element of that name, of
    /// no value type and no collection (a section, a problem, a
    /// paragraph): the select, `k`, and that element in each option. One of
    /// values is read through the interface's stand-in, unless `values` asks
    /// for it.
    fn named_in_each_option(
        &self,
        p: RefId,
        values: bool,
    ) -> Option<(TemplateId, ElemId, u32, Vec<ElemId>)> {
        let plan = &self.ar.refs[p.index()];
        let n = plan.steps.len();
        if plan.prop.is_some() || !plan.entries.is_empty() || n < 3 {
            return None;
        }
        let Step::Iface(cid, path) = &plan.steps[n - 1] else {
            return None;
        };
        let Step::Item(Collection::Picks, ip) = &plan.steps[n - 2] else {
            return None;
        };
        let k = u32::try_from(ip.constant_value()?)
            .ok()
            .filter(|&k| k >= 1)?;
        let def = &self.settled.choices[cid.index()];
        if def.reactive || def.branches.is_empty() || (path.is_empty() && !values) {
            return None;
        }
        let rd = self.rd();
        let xs: Vec<ElemId> = (def.branches.iter())
            .map(|&b| match rd.iface_hit(b, path) {
                // The one component each holds, of an extend made option by
                // option.
                _ if path.is_empty() => rd.one_elem(b),
                NameHit::One(x) => Some(x),
                _ => None,
            })
            .collect::<Option<_>>()?;
        let ty0 = self.outlined(def.branches[0]).elems[xs[0].index()].component_type;
        let all_same = (def.branches.iter().zip(&xs)).all(|(&b, &x)| {
            let el = &self.outlined(b).elems[x.index()];
            el.component_type == ty0 && !matches!(el.body, Body::Choice(_))
        });
        // A collection (a repeat) is no component a copy is made of: an
        // error where it is read (REFERENCES-2.2).
        let groups = ty0.plays(Role::Group);
        if !all_same
            || (ty0.copyable() && !values && !groups)
            || (groups && !self.groups_of_more(*cid, path))
            || rd.iface_collection(*cid, path).is_some()
            || (def.branches.iter().zip(&xs)).any(|(&b, &x)| rd.collection_item(b, x).is_some())
        {
            return None;
        }
        Some((def.at.0, def.at.1, k, xs))
    }

    /// Whether name `path` of select `cid` is in each option a group, in
    /// one or more of them of more than the one value it would stand for
    /// (`$s.go` of `<group name="go"><p/><p/></group>`, #3894).
    fn groups_of_more(&self, cid: ChoiceId, path: &[crate::compile::ir::names::NameId]) -> bool {
        let rd = self.rd();
        let mut more = false;
        for &b in &self.settled.choices[cid.index()].branches {
            let NameHit::One(x) = rd.iface_hit(b, path) else {
                return false;
            };
            let el = &self.outlined(b).elems[x.index()];
            if !el.component_type.plays(Role::Group) || !matches!(el.body, Body::Plain) {
                return false;
            }
            let mut held = (el.children.iter()).filter(|c| match c {
                Child::Text(s) => !self.dast.strings.get(*s).trim().is_empty(),
                c => !rd.never_shown(b, c),
            });
            more |= match (held.next(), held.next()) {
                (Some(&Child::Elem(k)), None) => {
                    !self.outlined(b).elems[k.index()].component_type.copyable()
                }
                (_, None) => false,
                (_, Some(_)) => true,
            };
        }
        more
    }

    /// Give copy `e` of template `t`, of pick `k` of select `sel` (reference
    /// `p`), a select picking as that pick does: one option per option of
    /// `sel`, each a copy of that option's element read through the pick
    /// when it is that option ([`Step::InOption`]): its one element, or
    /// `named[i]` in option `i`. `whole` is the reference as written, where
    /// `p` no longer ends in the name.
    #[allow(clippy::too_many_arguments)]
    fn copy_pick_of_several(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        sel: (TemplateId, ElemId),
        k: u32,
        named: Option<&[ElemId]>,
        whole: Option<RefPlan>,
    ) -> Result<()> {
        // One that writes children too holds what each option's holds
        // beside them, as a conditional's (`copy_iface_cases`, #5918).
        if self.writes_children(t, e)
            && let Body::Choice(cid) = self.outlined(sel.0).elems[sel.1.index()].body
        {
            let el = &self.outlined(t).elems[e.index()];
            let ty = el.component_type;
            let options = &self.settled.choices[cid.index()].branches;
            let held: Option<Vec<_>> = (options.iter().enumerate())
                .map(|(i, &b)| {
                    let x = named.map_or_else(|| self.rd().one_elem(b), |xs| Some(xs[i]))?;
                    (self.outlined(b).elems[x.index()].component_type == ty).then_some((b, x))
                })
                .collect();
            if let Some(held) = held
                && ty.container()
                && !ty.plays(Role::Group)
                && !ty.plays(Role::ItemList)
            {
                let whole = whole.unwrap_or_else(|| self.ar.refs[p.index()].clone());
                self.hold_what_each_holds(t, e, &held, whole)?;
            }
        }
        let ne = self.follow_pick(t, e, p, sel, k, named)?;
        if ne == e {
            return Ok(());
        }
        // A tag made of a component of its type in each option is that one,
        // as one of a conditional's cases is (`copy_iface_cases`, #5918).
        let el = &self.outlined(t).elems[e.index()];
        let (node, ty) = (el.node, el.component_type);
        let stands = (node == NodeId::NONE || self.dast.kind(node) == NodeKind::Element)
            && !ty.plays(Role::Group)
            && !ty.plays(Role::ItemList)
            && !self.writes_children(t, e)
            && match self.outlined(t).elems[ne.index()].body {
                Body::Choice(id) => (self.settled.choices[id.index()].branches.iter()).all(|&b| {
                    let x = self.rd().one_elem(b);
                    x.is_some_and(|x| self.outlined(b).elems[x.index()].component_type == ty)
                }),
                _ => false,
            };
        if stands {
            self.stand_as_each_made(t, e, ne);
        }
        let el = &mut self.outlined_mut(t).elems[e.index()];
        el.children.insert(0, Child::Elem(ne));
        el.extend = None;
        // As one of a conditional's cases, it holds the select and copies
        // nothing itself.
        el.cloned = false;
        Ok(())
    }

    /// Whether `e` is an extend, writing no content, of an answer.
    fn extends_answer(&self, t: TemplateId, e: ElemId) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        is_answer(el.component_type) && !el.copy.unlinked() && !self.writes_children(t, e)
    }

    /// Each answer under `e`, an answer's extend made case by case or option
    /// by option, as the same answer again that an extend of one is.
    fn answers_in_each(&mut self, t: TemplateId, e: ElemId) {
        let Some(&ne) = self.settled.stand_ins.get(&(t, e)) else {
            return;
        };
        let Body::Choice(cid) = self.outlined(t).elems[ne.index()].body else {
            return;
        };
        for b in self.settled.choices[cid.index()].branches.clone() {
            if let Some(x) = self.rd().one_elem(b)
                && is_answer(self.outlined(b).elems[x.index()].component_type)
            {
                self.outlined_mut(b).elems[x.index()].cloned = true;
                // In a container shown again, with what the original writes.
                if let Some(&of) = self.settled.copied_extends.get(&(t, e)) {
                    self.settled.copied_extends.insert((b, x), of);
                }
            }
        }
    }

    /// The select of [`Self::copy_pick_of_several`], under `e`, or `e` made
    /// that select where it is a value's extend (`Settled::case_extends`).
    fn follow_pick(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        sel: (TemplateId, ElemId),
        k: u32,
        named: Option<&[ElemId]>,
    ) -> Result<ElemId> {
        let Body::Choice(cid) = self.outlined(sel.0).elems[sel.1.index()].body else {
            unreachable!("a pick's select is a choice")
        };
        let def = self.settled.choices[cid.index()].clone();
        let sel_ty = self.outlined(sel.0).elems[sel.1.index()].component_type;
        let scope = self.rd().child_scope(t, e);
        // A value's extend is that select itself (`copy_cases`).
        let copy = self.outlined(t).elems[e.index()].copy;
        let itself = self.settled.case_extends.contains(&(t, e));
        let ne = if itself {
            e
        } else {
            self.push_elem_visible_to(t, NodeId::NONE, sel_ty, StrId::NONE, scope, e)?
        };
        let plan = self.ar.refs[p.index()].clone();
        let mut followed = plan.clone();
        followed.steps.pop();
        let follows = self.ar.push_ref(followed);
        let mut branches = Vec::with_capacity(def.branches.len());
        for (i, &b) in def.branches.iter().enumerate() {
            let x = match named {
                Some(xs) => xs[i],
                None => self
                    .rd()
                    .one_elem(b)
                    .expect("each option holds one element"),
            };
            let ty = self.outlined(b).elems[x.index()].component_type;
            let bt = self.push_template(Some((t, ne)));
            let contents = self.settled.holds_contents.contains(&(t, e));
            let ty = if contents { Role::Group.ty() } else { ty };
            let r = self.add_synthetic(bt, ty, StrId::NONE);
            self.outlined_mut(bt).children = vec![Child::Elem(r)];
            // The path, from one level down: the pick, as this option's.
            let mut through = self.ar.plan_down(&plan, 1);
            through.steps.push(Step::InOption(b));
            through.steps.push(Step::Elem(x));
            let rp = self.ar.push_ref(through);
            self.outlined_mut(bt).elems[r.index()].extend = Some(rp);
            if contents {
                self.outlined_mut(bt).elems[r.index()].copy = copy;
                self.clone_contents((bt, r), rp, (b, x))?;
            } else if !itself {
                self.expand_container_copy(bt, r)?;
            } else if copy.unlinked() {
                self.outlined_mut(bt).elems[r.index()].copy = copy;
                self.clone_in_case((bt, r), rp, (b, x));
            }
            self.work.to_plan.push((bt, r));
            // Its names are the option's: visible from the option's root,
            // as the select's interface reads them.
            self.lift_names(bt, r);
            branches.push(bt);
        }
        let n = branches.len();
        let id = self.settled.choices.len();
        self.settled.choices.push(ChoiceDef {
            at: (t, ne),
            reactive: false,
            branches: branches.clone(),
            branch_keys: def.branch_keys.clone(),
            conditions: vec![None; n],
            num_to_select: Some(1),
            count_at: None,
            with_replacement: false,
            replacement_at: None,
            replacement_by: None,
            weights: vec![1.0; n],
            weights_at: Vec::new(),
            for_variants: Vec::new(),
            iface: HashMap::default(),
            used: Vec::new(),
            used_at: HashMap::default(),
            follows: Some(follows),
            follow_pick: Some(k),
            follow_held: false,
            by_iteration: false,
            in_order: None,
            by_index: None,
        });
        self.set_choice(t, ne, ChoiceId::from_index(id));
        if itself {
            let el = &mut self.outlined_mut(t).elems[e.index()];
            el.component_type = sel_ty;
            el.planned_as = sel_ty;
            el.extend = None;
            return Ok(ne);
        }
        self.register_branch_names(t, ne, &branches, e);
        self.work.to_plan.push((t, ne));
        Ok(ne)
    }

    /// A conditional under element `e` of template `t` following
    /// conditional `cid`, which reference `p` reads: case k a copy of
    /// element `xs[k]` of that conditional's case k, read through it
    /// (`Item(Picks, k)`, `InOption`). A case's element that is itself a
    /// conditional is followed the same way, its cases each holding one
    /// element (#3840). Its case is the followed one's, held at load when
    /// `held` (a `copy`, COPIES-1.1).
    pub(super) fn copy_cases(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        cid: ChoiceId,
        xs: &[ElemId],
        held: bool,
    ) -> Result<ElemId> {
        let def = self.settled.choices[cid.index()].clone();
        let cc_ty = self.outlined(def.at.0).elems[def.at.1.index()].component_type;
        // A value's extend is that conditional itself, so what reads it reads
        // the component shown, as one reading any conditional does.
        let itself = self.settled.case_extends.contains(&(t, e));
        let ne = if itself {
            e
        } else {
            let scope = self.rd().child_scope(t, e);
            self.push_elem_visible_to(t, NodeId::NONE, cc_ty, StrId::NONE, scope, e)?
        };
        // An index into the name is each case's (ADR 0143, decision 3):
        // the reference itself follows the conditional.
        let index = std::mem::take(&mut self.ar.ref_mut(p).entries)
            .pop()
            .map(|e| e.index);
        let plan = self.ar.refs[p.index()].clone();
        // Each case's element is made as the one written is: a copy's
        // inputs are its own, an extend's its referent's (ADR 0056).
        let copy = self.outlined(t).elems[e.index()].copy;
        let mut branches = Vec::with_capacity(def.branches.len());
        for (k, (&b, &x)) in def.branches.iter().zip(xs).enumerate() {
            let bt = self.push_template(Some((t, ne)));
            // The path, from one level down: case k of the conditional,
            // its element x.
            let mut through = self.ar.plan_down(&plan, 1);
            through.steps.push(Step::Item(
                Collection::Picks,
                IndexPlan::constant(k as i64 + 1),
            ));
            through.steps.push(Step::InOption(b));
            through.steps.push(Step::Elem(x));
            // An index into the case's collection: its iteration or its
            // pick there (ADR 0143, decision 3), a group copying it.
            if let Some(mut ix) = index.clone() {
                let mut x = x;
                // Of a list of components, the item there (LISTS-2.5).
                if self.outlined(b).elems[x.index()]
                    .component_type
                    .plays(Role::ItemList)
                {
                    let r = match self.item_listed(b, x, &ix)? {
                        Listed::Made(y, of) => {
                            through.steps.push(Step::Elem(y));
                            (x, ix) = (y, of);
                            None
                        }
                        // One written there, or none.
                        Listed::Is(y, ty) => {
                            match y {
                                Some(y) => through.steps.push(Step::Elem(y)),
                                None => through.steps = vec![Step::Nothing],
                            }
                            let rp = self.ar.push_ref(through.clone());
                            let r = self.add_synthetic(bt, ty, StrId::NONE);
                            let el = &mut self.outlined_mut(bt).elems[r.index()];
                            el.extend = Some(rp);
                            el.copy = copy;
                            self.expand_container_copy(bt, r)?;
                            Some(r)
                        }
                    };
                    if let Some(r) = r {
                        self.work.to_plan.push((bt, r));
                        self.outlined_mut(bt).children = vec![Child::Elem(r)];
                        branches.push(bt);
                        continue;
                    }
                }
                let r = match self.outlined(b).elems[x.index()].body {
                    // The iteration's one component, read through it.
                    Body::Repeat { template } => {
                        let y = self.rd().one_elem(template).ok_or_else(|| {
                            Error::Unsupported(
                                "an index into a repeat in a case whose iteration holds more than one component".into(),
                            )
                        })?;
                        let ty = self.outlined(template).elems[y.index()].component_type;
                        through.steps.push(Step::Iter(self.ar.index_down(&ix, 1)));
                        through.steps.push(Step::Elem(y));
                        let rp = self.ar.push_ref(through);
                        let r = self.add_synthetic(bt, ty, StrId::NONE);
                        let el = &mut self.outlined_mut(bt).elems[r.index()];
                        el.extend = Some(rp);
                        el.copy = copy;
                        self.expand_container_copy(bt, r)?;
                        r
                    }
                    // The pick, as a select of its options following it.
                    _ => {
                        let k = ix
                            .constant_value()
                            .and_then(|k| u32::try_from(k).ok())
                            .filter(|&k| k >= 1)
                            .ok_or_else(|| {
                                Error::Unsupported("a dynamic index into a select in a case".into())
                            })?;
                        through
                            .steps
                            .push(Step::Item(Collection::Picks, self.ar.index_down(&ix, 1)));
                        let rp = self.ar.push_ref(through);
                        let r = self.add_synthetic(bt, Role::Group.ty(), StrId::NONE);
                        self.outlined_mut(bt).elems[r.index()].copy = copy;
                        self.copy_pick_of_several(bt, r, rp, (b, x), k, None, None)?;
                        r
                    }
                };
                self.work.to_plan.push((bt, r));
                self.outlined_mut(bt).children = vec![Child::Elem(r)];
                branches.push(bt);
                continue;
            }
            let rp = self.ar.push_ref(through);
            let x_el = &self.outlined(b).elems[x.index()];
            let r = match x_el.body {
                Body::Choice(icid) if self.settled.choices[icid.index()].reactive => {
                    let inner = self.settled.choices[icid.index()].branches.clone();
                    let ixs: Option<Vec<ElemId>> =
                        inner.iter().map(|&ib| self.rd().one_elem(ib)).collect();
                    let Some(ixs) = ixs else {
                        return Err(Error::Unsupported(
                            "a copy of a conditional whose case holds more than one component"
                                .into(),
                        ));
                    };
                    let r = self.add_synthetic(bt, Role::Group.ty(), StrId::NONE);
                    self.outlined_mut(bt).elems[r.index()].copy = copy;
                    let inner_ne = self.copy_cases(bt, r, rp, icid, &ixs, held)?;
                    self.outlined_mut(bt).elems[r.index()].children = vec![Child::Elem(inner_ne)];
                    self.work.to_plan.push((bt, r));
                    r
                }
                _ => {
                    let ty = x_el.component_type;
                    // One whose items follow its table alone (a sequence of
                    // a count a value gives) has a body of its own, and none
                    // to rebuild.
                    let derived = ty.def().flags.derived_items;
                    let repeat = matches!(x_el.body, Body::Repeat { .. }) && !derived;
                    let select = matches!(x_el.body, Body::Choice(_));
                    let contents = self.settled.holds_contents.contains(&(t, e));
                    let ty = if contents { Role::Group.ty() } else { ty };
                    let r = self.add_synthetic(bt, ty, StrId::NONE);
                    if derived {
                        self.add_item_body(bt, r);
                    }
                    let el = &mut self.outlined_mut(bt).elems[r.index()];
                    el.extend = Some(rp);
                    el.copy = copy;
                    // A repeat is rebuilt from its DoenetML, linked to the
                    // case's (ADR 0128; ADR 0143, decision 3).
                    if contents {
                        self.clone_contents((bt, r), rp, (b, x))?;
                    } else if repeat {
                        self.rebuild_repeat_of(bt, r, Some((b, x)))?;
                    } else if select {
                        // A select of several, made again following the
                        // case's (ADR 0140).
                        self.choice_extend_target = Some((b, x));
                        let mut done = HashSet::default();
                        self.rebuild_choice_extend(bt, r, Some(rp), &[], &mut done, 0);
                        self.choice_extend_target = None;
                    } else if derived && copy.unlinked() {
                        // Planned as the original is, in the container
                        // copied.
                        self.clone_in_case((bt, r), rp, (b, x));
                        self.case_clones.push(((bt, r), (t, e)));
                    } else if !itself {
                        // An extend of a value holds no clones: it is
                        // planned over its referent's.
                        self.expand_container_copy(bt, r)?;
                    } else if copy.unlinked() {
                        self.clone_in_case((bt, r), rp, (b, x));
                    }
                    self.work.to_plan.push((bt, r));
                    r
                }
            };
            self.outlined_mut(bt).children = vec![Child::Elem(r)];
            // Its names are the copy's: seen through the copy's name.
            self.lift_names(bt, r);
            branches.push(bt);
        }
        let id = self.settled.choices.len();
        self.settled.choices.push(ChoiceDef {
            at: (t, ne),
            reactive: true,
            branches: branches.clone(),
            branch_keys: def.branch_keys.clone(),
            conditions: def.conditions.clone(),
            num_to_select: def.num_to_select,
            count_at: None,
            with_replacement: false,
            replacement_at: None,
            replacement_by: None,
            weights: def.weights.clone(),
            weights_at: Vec::new(),
            for_variants: Vec::new(),
            iface: HashMap::default(),
            used: Vec::new(),
            used_at: HashMap::default(),
            follows: Some(p),
            follow_pick: None,
            follow_held: held,
            by_iteration: false,
            in_order: None,
            by_index: None,
        });
        self.set_choice(t, ne, ChoiceId::from_index(id));
        if itself {
            let el = &mut self.outlined_mut(t).elems[e.index()];
            el.component_type = cc_ty;
            el.planned_as = cc_ty;
            return Ok(ne);
        }
        self.register_branch_names(t, ne, &branches, e);
        self.work.to_plan.push((t, ne));
        Ok(ne)
    }

    /// What index `ix` reads of list of components `x` of branch `b`: the
    /// repeat or select of several among its items that makes it, or the one
    /// written.
    fn item_listed(&self, b: TemplateId, x: ElemId, ix: &IndexPlan) -> Result<Listed> {
        use crate::compile::read::ItemMade;
        let rd = self.rd();
        let items = rd.list_items(b, x);
        let unknown = || {
            Error::Unsupported(
                "an index into a list in a case past what only the run counts".into(),
            )
        };
        let written = |k: Option<i64>| {
            let k = k.ok_or_else(unknown)?;
            let at = usize::try_from(k - 1).ok().and_then(|k| items.get(k));
            let last = at.or(items.last()).ok_or_else(unknown)?;
            let Child::Elem(y) = *last else {
                return Err(unknown());
            };
            let ty = self.outlined(b).elems[y.index()].component_type;
            Ok(Listed::Is(at.is_some().then_some(y), ty))
        };
        // A repeat alone gives a blank past its end as it is.
        if let [Child::Elem(y)] = items[..]
            && matches!(self.outlined(b).elems[y.index()].body, Body::Repeat { .. })
        {
            return Ok(Listed::Made(y, ix.clone()));
        }
        match rd.item_made_by(b, &items, ix) {
            ItemMade::Iteration(y, _, ip) | ItemMade::Pick(y, _, ip) => Ok(Listed::Made(y, ip)),
            ItemMade::Written(k) => written(Some(k)),
            ItemMade::NoneMade => written(ix.constant_value()),
            ItemMade::PastAll(_) => {
                let ty = rd.collection_item(b, x).ok_or_else(unknown)?;
                Ok(Listed::Is(None, ty))
            }
            _ => Err(unknown()),
        }
    }

    /// The cycle copy `key` closes, reached again while it expands: marked
    /// at the reference written for each copy on the loop (NAMES-1.7,
    /// DIAGNOSTICS-2.4), the copies from `key` on in the order they started.
    fn copy_cycle(&self, key: (TemplateId, ElemId)) -> Error {
        let label = self.rd().elem_label(key.0, key.1);
        let from = self
            .expanding_stack
            .iter()
            .position(|k| *k == key)
            .unwrap_or(0);
        let mut marks: Vec<NodeId> = self.expanding_stack[from..]
            .iter()
            .filter_map(|&(t, e)| self.written_node(t, e))
            .collect();
        marks.order();
        marks.dedup();
        if marks.is_empty() {
            Error::Cycle(label)
        } else {
            Error::CycleAt {
                label,
                marks,
                boxes: Vec::new(),
            }
        }
    }

    /// Whether element `e` of template `t` is in a case of something
    /// written in element `r` of `rt`, or in what that is a copy of: a copy
    /// of `r` there would hold itself. Told by where each thing around `e`
    /// is written, as the cases are outlined anew in each copy. The copies
    /// the way round goes through, where written, `e` first; None when `r`
    /// is not around it.
    fn within_its_copy(
        &self,
        mut t: TemplateId,
        mut e: ElemId,
        rt: TemplateId,
        r: ElemId,
    ) -> Option<Vec<NodeId>> {
        let written = |t: TemplateId, e: ElemId| {
            self.written_node(t, e)
                .unwrap_or_else(|| self.source_node(t, e))
        };
        let holds = |n: NodeId, c: NodeId| n != NodeId::NONE && self.dast.children(n).contains(&c);
        let mut node = written(t, e);
        let mut on_it = Vec::from_iter((node != NodeId::NONE).then_some(node));
        let mut left = false;
        let mut copied: Vec<NodeId> = Vec::new();
        loop {
            if left {
                if (t, e) == (rt, r) {
                    return Some(on_it);
                }
                if copied.is_empty() {
                    copied = self.nodes_copied(rt, r);
                }
                if copied.iter().any(|&n| holds(n, node)) {
                    return Some(on_it);
                }
            }
            let up = self.outlined(t).elems[e.index()].name_scope;
            if up != ROOT_SCOPE {
                e = up;
            } else {
                (t, e) = self.outlined(t).parent?;
                left = true;
            }
            let below = std::mem::replace(&mut node, written(t, e));
            // A copy that was given what is below, not one holding it as
            // its own.
            if node != NodeId::NONE
                && self.work.clones.maps.contains_key(&(t, e))
                && !holds(node, below)
            {
                on_it.push(node);
            }
        }
    }

    /// The nodes of element `e` of template `t` and of what it is a copy
    /// of, followed back through copies of copies.
    fn nodes_copied(&self, t: TemplateId, e: ElemId) -> Vec<NodeId> {
        let (mut at, mut nodes) = ((t, e), Vec::new());
        loop {
            nodes.extend(self.written_node(at.0, at.1));
            let from = self.work.clones.maps.get(&at).and_then(|m| {
                let (&r, _) = m.elems.iter().find(|&(_, &c)| c == at.1)?;
                // A pick or an iteration has no element of its own.
                Some((m.from, r)).filter(|&from| r != ROOT_SCOPE && from != at)
            });
            match from {
                Some(from) => at = from,
                None => return nodes,
            }
        }
    }

    /// The node written for copy `e` of template `t`, which has none of
    /// its own: the `$ref` it was made for, else that of the copy it is a
    /// clone of, followed back.
    fn written_node(&self, t: TemplateId, e: ElemId) -> Option<NodeId> {
        let mut key = (t, e);
        loop {
            let el = &self.outlined(key.0).elems[key.1.index()];
            if el.node != NodeId::NONE {
                return Some(el.node);
            }
            if let Some(p) = el.extend {
                let node = self.ar.refs[p.index()].node;
                if node != NodeId::NONE && self.dast.kind(node) == NodeKind::Macro {
                    return Some(node);
                }
            }
            key = self.work.clones.of.get(&key)?.0;
        }
    }

    /// The conditional element `c` of template `ft` is, and the one
    /// component each of its cases holds, when a copy made it
    /// ([`Self::copy_cases`]), with no DoenetML of its own.
    fn made_conditional(&self, ft: TemplateId, c: ElemId) -> Option<(ChoiceId, Vec<ElemId>)> {
        let el = &self.outlined(ft).elems[c.index()];
        let Body::Choice(cid) = el.body else {
            return None;
        };
        let def = &self.settled.choices[cid.index()];
        if !def.reactive || self.source_node(ft, c) != NodeId::NONE {
            return None;
        }
        let xs: Option<Vec<ElemId>> = def
            .branches
            .iter()
            .map(|&b| self.rd().one_elem(b))
            .collect();
        Some((cid, xs?))
    }

    /// A reference to element `c` of template `ft`, the original of a
    /// clone, through `path` where the original is in another template.
    fn reference_to_original(&mut self, ft: TemplateId, c: ElemId, path: Option<RefId>) -> RefId {
        let plan = RefPlan::made(
            0,
            vec![Step::Elem(c)],
            None,
            RefDisplay::Spelled(format!("(copy of {})", self.rd().elem_label(ft, c)).into()),
        );
        let ep = self.ar.push_ref(plan);
        match path {
            Some(path) => {
                Reader::new(self.dast, &self.settled).rebase_ref_through(&mut self.ar, path, ep)
            }
            None => ep,
        }
    }

    /// What copy `e` of template `t`, made from what `p` names, is a copy
    /// of: where that is an answer that extends another and holds nothing
    /// of its own, the answer at the end of those extends, whose responses
    /// and awards it shows, the extend's settings being the copy's
    /// (`Settled::copied_extends`). Else `p`.
    fn through_extended_answers(&mut self, t: TemplateId, e: ElemId, p: RefId) -> RefId {
        let mut p = p;
        let mut of = (t, e);
        for _ in 0..32 {
            let Some(at) = self.rd().plan_elem_target(&self.ar, t, p) else {
                break;
            };
            let el = &self.outlined(t).elems[at.index()];
            let (Some(next), node) = (el.extend, el.node) else {
                break;
            };
            if el.component_type.def().machinery != Some(Machinery::Answer)
                || el.copy != CopyKind::Extend
                || node != NodeId::NONE && !self.dast.children(node).is_empty()
                || (t, at) == (t, e)
            {
                break;
            }
            let Some(source) = self.rd().plan_elem_target(&self.ar, t, next) else {
                break;
            };
            self.settled.copied_extends.insert(of, (t, at));
            of = (t, at);
            p = self.reference_to_original(t, source, None);
            self.outlined_mut(t).elems[e.index()].extend = Some(p);
            record_read(&mut self.work.reads, t, e, p);
        }
        p
    }

    /// What clone `ne` of an answer's extend or copy is made from
    /// ([`Self::answer_extend_clones`]): in a container shown again, that
    /// extend; in a copy of one, what the extend is of, the copy's own
    /// where it copied that too, made as the extend is.
    pub(super) fn settle_answer_extend_clone(&mut self, t: TemplateId, ne: ElemId) {
        let Some(&((ft, c), root)) = self.answer_extend_clones.get(&(t, ne)) else {
            return;
        };
        let el = &self.outlined(ft).elems[c.index()];
        let (extend, copy) = (el.extend, el.copy);
        let map = &self.work.clones.maps[&(t, root)];
        if let Some(mut plan) = self.answer_cases.get(&(ft, c)).cloned() {
            // One made of each case or option: of each of the copy's own
            // conditional or select, where it copied that too.
            let own = match plan.steps[..] {
                [Step::Elem(x), ..] if map.unlinked && plan.hops == 0 => map.elems.get(&x).copied(),
                _ => None,
            };
            let path = map.path;
            let ep = match own {
                Some(own) => {
                    let body = &self.outlined(t).elems[own.index()].body;
                    plan.steps[0] = Step::Elem(own);
                    if let (Body::Choice(cid), Some(Step::Iface(of, _))) =
                        (body, plan.steps.get_mut(1))
                    {
                        *of = *cid;
                    }
                    self.ar.push_ref(plan)
                }
                None => {
                    let ep = self.ar.push_ref(plan);
                    match path {
                        Some(path) => Reader::new(self.dast, &self.settled).rebase_ref_through(
                            &mut self.ar,
                            path,
                            ep,
                        ),
                        None => ep,
                    }
                }
            };
            self.settled.copied_extends.insert((t, ne), (ft, c));
            let el = &mut self.outlined_mut(t).elems[ne.index()];
            el.extend = Some(ep);
            el.copy = copy;
            record_read(&mut self.work.reads, t, ne, ep);
            return;
        }
        if !map.unlinked {
            return;
        }
        let path = map.path;
        let Some(target) = extend.and_then(|p| self.rd().plan_elem_target(&self.ar, ft, p)) else {
            return;
        };
        let ep = match map.elems.get(&target) {
            Some(&own) => self.reference_to_original(t, own, None),
            None => self.reference_to_original(ft, target, path),
        };
        self.settled.copied_extends.insert((t, ne), (ft, c));
        let source = self.source_node(ft, c);
        let el = &mut self.outlined_mut(t).elems[ne.index()];
        el.extend = Some(ep);
        el.copy = copy;
        // What it writes over that is its original's.
        el.set_source(source);
        record_read(&mut self.work.reads, t, ne, ep);
    }

    /// Clones, in template `t`, of the children of `from`, an element of
    /// template `ft` (its root's, for [`ROOT_SCOPE`]): `t`'s own, or the
    /// one the copy's path reaches.
    pub(super) fn clone_children(
        &mut self,
        t: TemplateId,
        ft: TemplateId,
        from: ElemId,
        scope: ElemId,
        copied: &[(ElemId, ElemId)],
        owner: ElemId,
    ) -> Result<Vec<Child>> {
        // The copy being made, at the head of the originals cloned so far.
        let root = copied[0].1;
        let path = self.work.clones.maps[&(t, root)].path;
        let mut kids = if from == ROOT_SCOPE {
            self.outlined(ft).children.clone()
        } else {
            self.outlined(ft).elems[from.index()].children.clone()
        };
        // One in an iteration or a case shown again holds what is written
        // inside it already, outlined there and linked: the last of its
        // original's children (REFERENCES-1.6, #5513).
        if owner == root && self.work.clones.linked.get(&(t, root)) == Some(&(ft, from)) {
            let own = self.outlined(t).elems[root.index()].children.len();
            kids.truncate(kids.len().saturating_sub(own));
        }
        // What an attribute or an index written there computes
        // (`center="$$f($A.x)"`, `$l[$n+1]`), made beside it and no child:
        // a copy computes its own, from what is copied with it (COPIES-1.4).
        let (n_kids, mut n_out) = (kids.len(), None);
        if self.outlined(t).elems[root.index()].copy.unlinked() {
            let beside = self.computed_beside(ft, from, &kids);
            kids.extend(beside);
        }
        let mut out = Vec::with_capacity(kids.len());
        for (i, ch) in kids.into_iter().enumerate() {
            if i == n_kids {
                n_out = Some(out.len());
            }
            let mut again = false;
            // A reference that waits for a copy is made first, and so
            // cloned as what it shows.
            let ch = match ch {
                Child::Macro(id) => {
                    let made = self.awaited_ref_made(ft, id);
                    again = made.is_none() && self.awaiting_container_refs.contains(&(ft, id));
                    made.map_or(ch, Child::Elem)
                }
                // What a name in a conditional's cases shows, where the copy
                // has a conditional of its own: read again there, once that
                // is made, not a copy of what the original's shows (#2978).
                Child::Elem(c) if self.outlined(t).elems[root.index()].copy.unlinked() => {
                    self.case_refs.get(&(ft, c)).map_or(ch, |&id| {
                        again = true;
                        Child::Macro(id)
                    })
                }
                _ => ch,
            };
            match ch {
                Child::Elem(c) => {
                    // A copied spreadsheet gets a grid of its own
                    // (`add_sheet_grids`), and an extended one shares it.
                    if crate::components::containers::spreadsheet::placement::is_grid(
                        self.outlined(ft).elems[c.index()].component_type,
                    ) {
                        continue;
                    }
                    // A copy among the children has its clones first; a
                    // clone takes the type outlining settled for its original.
                    // So has the group a list of a group or a repeat holds.
                    let el = &self.outlined(ft).elems[c.index()];
                    if self.is_container_copy(ft, c)
                        || el.clones_pending && el.component_type.plays(Role::Group)
                    {
                        self.expand_container_copy(ft, c)?;
                    }
                    // A conditional a copy made (a group made from a name
                    // in the cases, #4596) has no DoenetML to outline
                    // again: one following it.
                    if let Some((cid, xs)) = self.made_conditional(ft, c) {
                        let ep = self.reference_to_original(ft, c, path);
                        let held = self.outlined(t).elems[root.index()].copy.unlinked();
                        out.push(Child::Elem(self.copy_cases(t, root, ep, cid, &xs, held)?));
                        continue;
                    }
                    // So has a select one made of a pick (#5918).
                    if let Body::Choice(cid) = self.outlined(ft).elems[c.index()].body
                        && !self.settled.case_extends.contains(&(ft, c))
                        && self.settled.choices[cid.index()].follow_pick.is_some()
                        && self.source_node(ft, c) == NodeId::NONE
                    {
                        let ep = self.reference_to_original(ft, c, path);
                        let one = Step::Item(Collection::Picks, IndexPlan::constant(1));
                        self.ar.ref_mut(ep).steps.push(one);
                        out.push(Child::Elem(self.follow_pick(
                            t,
                            root,
                            ep,
                            (ft, c),
                            1,
                            None,
                        )?));
                        continue;
                    }
                    // An extend of a value made case by case: one again, each
                    // case one of its original's component there.
                    if self.settled.case_extends.contains(&(ft, c))
                        && let Body::Choice(cid) = self.outlined(ft).elems[c.index()].body
                        && let Some(xs) = (self.settled.choices[cid.index()].branches.clone())
                            .into_iter()
                            .map(|b| self.rd().one_elem(b))
                            .collect::<Option<Vec<ElemId>>>()
                    {
                        let el = &self.outlined(ft).elems[c.index()];
                        let (ty, name) = (el.component_type, el.name);
                        let stop = self
                            .clone_stops
                            .get(&(ft, c))
                            .and_then(|s| copied.iter().find(|(o, _)| o == s))
                            .map_or(root, |&(_, n)| n);
                        let ne =
                            self.push_elem_visible_to(t, NodeId::NONE, ty, name, scope, stop)?;
                        self.clone_stops.insert((t, ne), stop);
                        let copy = self.outlined(t).elems[root.index()].copy;
                        self.outlined_mut(t).elems[ne.index()].copy = copy;
                        self.settled.case_extends.insert((t, ne));
                        let (map, clone) = (&mut self.work.clones.maps, (c, ne));
                        map.get_mut(&(t, root))
                            .expect("the copy's map")
                            .elems
                            .insert(clone.0, clone.1);
                        let ep = self.reference_to_original(ft, c, path);
                        if self.settled.choices[cid.index()].reactive {
                            self.copy_cases(t, ne, ep, cid, &xs, false)?;
                        } else {
                            let picked = self.ar.ref_mut(ep);
                            picked
                                .steps
                                .push(Step::Item(Collection::Picks, IndexPlan::constant(1)));
                            self.follow_pick(t, ne, ep, (ft, c), 1, Some(&xs))?;
                        }
                        if let Body::Choice(cid) = self.outlined(t).elems[ne.index()].body {
                            for b in self.settled.choices[cid.index()].branches.clone() {
                                if let Some(r) = self.rd().one_elem(b) {
                                    self.case_clones.push(((b, r), (t, root)));
                                }
                            }
                        }
                        self.work.to_plan.push((t, ne));
                        out.push(Child::Elem(ne));
                        continue;
                    }
                    // An answer's extend or copy has its clones once the
                    // answers' own children are made: so has its clone.
                    let el = &self.outlined(ft).elems[c.index()];
                    let later = el.clones_pending
                        && el.component_type.def().machinery == Some(Machinery::Answer);
                    let el = match later {
                        true => el,
                        false => self.rd().outlined_elem(ft, c)?,
                    };
                    let (component_type, name) = (el.component_type, el.name);
                    // A repeat whose items follow its table alone is
                    // cloned with a body of its own item (ADR 0091).
                    let derived = component_type.def().flags.derived_items
                        && matches!(el.body, Body::Repeat { .. });
                    // What an adder adds is outlined again from the adder.
                    let added = self.adders.contains_key(&(ft, c));
                    let repeat = matches!(el.body, Body::Repeat { .. }) && !derived && !added;
                    // A repeat rebuilt on a copy is rebuilt here too, from
                    // its DoenetML, where its clone stands (COPIES-1.10).
                    // One rebuilt itself (in a copy that is copied again,
                    // #3868) is rebuilt again from the same DoenetML.
                    // A `<functionIterates>` is iterated again where its
                    // clone stands, from the function, the initial value
                    // and the count its DoenetML names there.
                    let iterates =
                        component_type.def().machinery == Some(Machinery::FunctionIterates);
                    let rebuilt = repeat
                        && super::repeat_copies::rebuilt_on_copy(component_type)
                        && (el.extend.is_none() || el.source() != NodeId::NONE);
                    // A choice's cases are its body, not its children: a
                    // conditional is rebuilt where its clone stands, as a
                    // repeat is (#3839); a select would draw again.
                    let choice = match el.body {
                        Body::Choice(cid) => Some(self.settled.choices[cid.index()].reactive),
                        _ => None,
                    };
                    // A collect is made again where its clone stands,
                    // gathering from what its `from` names there (#3868).
                    let collect = component_type.def().machinery == Some(Machinery::Collect);
                    let collect_body = el.body.clone();
                    // A select cloned is outlined again from its DoenetML:
                    // through a pick's path (#3894), an extend or a
                    // copyWithState it takes its original's draws; in a
                    // copy it chooses for itself (CHOICES-1.1).
                    let follower = choice == Some(false);
                    if (repeat && !rebuilt && !iterates) || (choice == Some(false) && !follower) {
                        return Err(Error::UncopyableType(format!(
                            "{} inside a copied container",
                            component_type.tag()
                        )));
                    }
                    // A clone a copy inside the copied container made is
                    // visible up to that copy's clone, as its original is
                    // up to that copy; any other up to the copy.
                    let stop = self
                        .clone_stops
                        .get(&(ft, c))
                        .and_then(|s| copied.iter().find(|(o, _)| o == s))
                        .map_or(root, |&(_, n)| n);
                    let ne = self.push_elem_visible_to(
                        t,
                        NodeId::NONE,
                        component_type,
                        name,
                        scope,
                        stop,
                    )?;
                    self.clone_stops.insert((t, ne), stop);
                    let ep = self.reference_to_original(ft, c, path);
                    self.refuse_draws_by_index(ep, &self.outlined(ft).elems[c.index()].body)?;
                    let copy = self.outlined(t).elems[root.index()].copy;
                    // A clone in an answer copy that writes content of its
                    // own is read as its original's DoenetML, beside that
                    // content (`Elem::written`).
                    let written = if self
                        .answer_copy_with_content(self.outlined(t).elems[root.index()].node)
                    {
                        // That of a clone, in a copied section, is what it
                        // was cloned from, followed back.
                        let (mut of, mut node) = ((ft, c), self.source_node(ft, c));
                        while node == NodeId::NONE
                            && let Some(&(from, _)) = self.work.clones.of.get(&of)
                        {
                            of = from;
                            node = self.source_node(of.0, of.1);
                        }
                        node
                    } else {
                        NodeId::NONE
                    };
                    {
                        let el = &mut self.outlined_mut(t).elems[ne.index()];
                        el.extend = Some(ep);
                        el.cloned = true;
                        el.copy = copy;
                        el.set_source(written);
                    }
                    self.work.clones.of.insert((t, ne), ((ft, c), root));
                    self.work
                        .clones
                        .maps
                        .get_mut(&(t, root))
                        .expect("the copy's map")
                        .elems
                        .insert(c, ne);
                    // The clone took its original's row: it reads it (ADR
                    // 0032), and is boxed with it should the original be
                    // boxed later.
                    record_read(&mut self.work.reads, t, ne, ep);
                    if later {
                        let el = &mut self.outlined_mut(t).elems[ne.index()];
                        el.cloned = false;
                        el.clones_pending = true;
                        self.work.clones.of.remove(&(t, ne));
                        self.answer_extends.push((t, ne));
                        self.answer_extend_clones.insert((t, ne), ((ft, c), root));
                        self.work.to_plan.push((t, ne));
                        out.push(Child::Elem(ne));
                        continue;
                    }
                    // A `<math>` a module's attribute gives the content of
                    // has that attribute as its text (ADR 0117).
                    if matches!(component_type.def().settle, Some(Settle::FromMathText(_)))
                        && let Some((_, a)) = self.rd().module_attr(&self.ar, t, ne)
                    {
                        let mt = self
                            .rd()
                            .own_math_text(self.dast.attr_children(a), MathRead::default());
                        self.work.math_texts.push(((t, ne), mt));
                    }
                    if rebuilt {
                        self.outlined_mut(t).elems[ne.index()].cloned = false;
                        self.work.clones.of.remove(&(t, ne));
                        self.work.clones.rebuilt.insert((t, ne), root);
                        // Its original is the repeat it is, whatever the
                        // path to it goes through (a case, #3811).
                        self.rebuild_repeat_of(t, ne, Some((ft, c)))?;
                        self.work.to_plan.push((t, ne));
                        out.push(Child::Elem(ne));
                        continue;
                    }
                    if iterates {
                        let source = self.source_node(ft, c);
                        {
                            let el = &mut self.outlined_mut(t).elems[ne.index()];
                            el.cloned = false;
                            el.set_source(source);
                        }
                        self.add_iterates_body(t, ne);
                        self.work.clones.of.remove(&(t, ne));
                        self.work.clones.rebuilt.insert((t, ne), root);
                        self.work.to_plan.push((t, ne));
                        out.push(Child::Elem(ne));
                        continue;
                    }
                    if collect {
                        let source = self.source_node(ft, c);
                        // One made from another collect still collects as
                        // that one does, the source's referent (#4755).
                        // Its original made from one first, when it is not yet.
                        let mut collect_body = collect_body;
                        if !matches!(collect_body, Body::Collect { .. })
                            && self.plan_extend(ft, c).is_ok()
                        {
                            collect_body = self.outlined(ft).elems[c.index()].body.clone();
                        }
                        if let Some(&q) = self.settled.collect_copies.get(&(ft, c))
                            && let Some(q) = self.ref_read_from(q, ft, t)
                        {
                            self.settled.collect_copies.insert((t, ne), q);
                        }
                        {
                            let el = &mut self.outlined_mut(t).elems[ne.index()];
                            el.cloned = false;
                            el.set_source(source);
                            el.body = collect_body;
                        }
                        self.work.clones.of.remove(&(t, ne));
                        self.work.clones.rebuilt.insert((t, ne), root);
                        self.work.to_plan.push((t, ne));
                        out.push(Child::Elem(ne));
                        continue;
                    }
                    if follower {
                        let source = self.source_node(ft, c);
                        {
                            let el = &mut self.outlined_mut(t).elems[ne.index()];
                            el.cloned = false;
                            el.set_source(source);
                            el.extend = None;
                        }
                        self.work.clones.of.remove(&(t, ne));
                        self.work.clones.rebuilt.insert((t, ne), root);
                        self.add_choice_again(t, ne, source, (ft, c), ep)?;
                        if let Body::Choice(cid) = self.outlined(t).elems[ne.index()].body
                            && (path.is_some() || copy != CopyKind::Copy)
                        {
                            self.settled.choices[cid.index()].follows = Some(ep);
                        }
                        // Its pick's components are its original's, in a
                        // container shown again (ADR 0140 decision 3).
                        if !copy.unlinked()
                            && let Body::Choice(own) = self.outlined(t).elems[ne.index()].body
                            && let Body::Choice(src) = self.outlined(ft).elems[c.index()].body
                        {
                            self.link_rebuilt_branches(ep, own, src);
                        }
                        self.work.to_plan.push((t, ne));
                        out.push(Child::Elem(ne));
                        continue;
                    }
                    if choice == Some(true) {
                        // Its cases outlined again from its DoenetML, their
                        // conditions read where the clone stands: a copy's
                        // own conditional (COPIES-1.1), and an extend's
                        // the same as its original's, unless a case holds
                        // what a reader changes (`refuse_stateful_extends`).
                        let source = self.source_node(ft, c);
                        {
                            let el = &mut self.outlined_mut(t).elems[ne.index()];
                            el.cloned = false;
                            el.set_source(source);
                        }
                        self.work.clones.of.remove(&(t, ne));
                        self.work.clones.rebuilt.insert((t, ne), root);
                        // One that shows an award's feedback has no cases
                        // written: the clone shows the same.
                        let shown = (self.outlined(ft).elems[c.index()].extend)
                            .filter(|q| !copy.unlinked() && self.ar.refs[q.index()].prop.is_some());
                        if let Some(q) = shown {
                            let rd = Reader::new(self.dast, &self.settled);
                            let q = path.map_or(q, |p| rd.rebase_ref_through(&mut self.ar, p, q));
                            self.add_prop_choice(t, ne, q)?;
                            self.work.to_plan.push((t, ne));
                            out.push(Child::Elem(ne));
                            continue;
                        }
                        self.add_choice_again(t, ne, source, (ft, c), ep)?;
                        // An extend's cases' components are its original's
                        // (ADR 0140 decision 3, #3868).
                        if !copy.unlinked()
                            && let Body::Choice(own) = self.outlined(t).elems[ne.index()].body
                            && let Body::Choice(src) = self.outlined(ft).elems[c.index()].body
                        {
                            self.link_rebuilt_branches(ep, own, src);
                        }
                        self.work.to_plan.push((t, ne));
                        out.push(Child::Elem(ne));
                        continue;
                    }
                    // One whose content its module's attribute writes is
                    // none of its original's (ADR 0117).
                    if self.add_given_children(t, ne) {
                        self.work.clones.of.remove(&(t, ne));
                        self.work.to_plan.push((t, ne));
                        out.push(Child::Elem(ne));
                        continue;
                    }
                    let copied = [copied, &[(c, ne)]].concat();
                    let sub = self.clone_children(t, ft, c, ne, &copied, ne)?;
                    self.outlined_mut(t).elems[ne.index()].children = sub;
                    if derived {
                        self.clone_item_body(t, ne)?;
                    }
                    if added {
                        self.clone_added_body((t, ne), (ft, c), ep, root);
                    }
                    self.clone_adder((t, ne), (ft, c), (copied[0].0, root));
                    self.work.to_plan.push((t, ne));
                    out.push(Child::Elem(ne));
                }
                // A copy's `$ref` child is its own, planned as its
                // original's and naming the clones (ADR 0056); so is one
                // cloned from another template, which is read through the
                // copy's path.
                Child::Macro(id)
                    if self.outlined(t).elems[root.index()].copy.unlinked()
                        || ft != t
                        || self.names_referent_part(ft, id, copied[0].0) =>
                {
                    let RefChild {
                        node,
                        has_index,
                        owner: written_in,
                    } = self.outlined(ft).ref_children[id.index()];
                    let through = self.extends_between(ft, from, written_in);
                    let tpl = self.outlined_mut(t);
                    let nid = RefChildId::from_index(tpl.ref_children.len());
                    tpl.ref_children.push(RefChild {
                        node,
                        owner: Some(owner),
                        has_index,
                    });
                    self.work.macros.push((t, nid));
                    if again {
                        self.awaiting_container_refs.push((t, nid));
                    }
                    self.work
                        .clones
                        .ref_children
                        .insert((t, nid), ((ft, id), root));
                    if !through.is_empty() {
                        (self.work.clones.ref_children_through).insert((t, nid), through);
                    }
                    if !self.outlined(t).elems[root.index()].copy.unlinked()
                        && ft == t
                        && self.names_referent_part(ft, id, copied[0].0)
                    {
                        self.work.clones.root_parts.insert((t, nid));
                    }
                    out.push(Child::Macro(nid));
                }
                other => out.push(other),
            }
        }
        // A copy of the copy finds its own beside it.
        for ch in out.drain(n_out.unwrap_or(out.len())..) {
            if let Child::Elem(x) = ch {
                self.outlined_mut(t).elems[x.index()].mark_value();
            }
        }
        Ok(out)
    }

    /// The values made beside what is written in `from` of template `t`,
    /// which attributes and indices there read, in none of its `children`.
    fn computed_beside(&self, t: TemplateId, from: ElemId, children: &[Child]) -> Vec<Child> {
        let is_child = |x| (children.iter()).any(|c| matches!(c, Child::Elem(y) if *y == x));
        ElemId::below(self.outlined(t).elems.len())
            .filter(|&x| {
                let el = &self.outlined(t).elems[x.index()];
                el.name_scope == from
                    && x != from
                    && (el.is_value() || self.settled.index_expr_nodes.contains_key(&(t, x)))
                    && !is_child(x)
            })
            .map(Child::Elem)
            .collect()
    }

    /// Whether `$ref` child `id` of template `t` reads a part of `r`, the
    /// referent of the extend being cloned, by its name (`$s.title` in
    /// section `s`): in the extend, it sees the extend's (REFERENCES-1.8,
    /// #3163).
    fn names_referent_part(&self, t: TemplateId, id: RefChildId, r: ElemId) -> bool {
        // A clone of one that does, in an extend of the extend.
        if self.work.clones.root_parts.contains(&(t, id)) {
            return true;
        }
        let d = self.dast;
        let name = self.outlined(t).elems[r.index()].name;
        let node = self.outlined(t).ref_children[id.index()].node;
        match d.macro_path(node) {
            [first, _, ..] => name != StrId::NONE && d.strings.get(*first) == d.strings.get(name),
            _ => false,
        }
    }

    /// The extends in template `t` through which element `at` holds a `$ref`
    /// child written in `owner`, the nearest first: an extend holds its
    /// referent's child itself. None when `at` is `owner`.
    fn extends_between(&self, t: TemplateId, at: ElemId, owner: Option<ElemId>) -> Vec<ElemId> {
        let clones = &self.work.clones;
        let mut through = Vec::new();
        let mut at = at;
        while at != ROOT_SCOPE && Some(at) != owner {
            let (extend, original) = match clones.of.get(&(t, at)) {
                Some(&((ft, original), root)) if ft == t => (root, original),
                Some(_) => break,
                None => {
                    let referent = (self.outlined(t).elems[at.index()].extend)
                        .and_then(|p| self.rd().plan_elem_target(&self.ar, t, p));
                    match referent {
                        Some(r) if r != at => (at, r),
                        _ => break,
                    }
                }
            };
            if clones.maps.get(&(t, extend)).is_none_or(|m| m.unlinked) || through.contains(&extend)
            {
                break;
            }
            through.push(extend);
            at = original;
        }
        through
    }

    /// The text element `re` of template `rt` holds, written in the source
    /// as text alone: no element, reference, copy or extend, and not as
    /// LaTeX (`isLatex`, unless written "false").
    fn written_text_of(&self, rt: TemplateId, re: ElemId) -> Option<String> {
        let el = &self.outlined(rt).elems[re.index()];
        let d = self.rd().dast;
        // A text written as LaTeX is read as LaTeX, not as math text.
        if el.extend.is_some()
            || el.cloned
            || el.node == NodeId::NONE
            || d.attr_peek(el.node, "isLatex").is_some_and(|a| {
                let v: String = d.attr_children(a).iter().map(|&n| d.str(n)).collect();
                !v.trim().eq_ignore_ascii_case("false")
            })
        {
            return None;
        }
        let kids = d.children(el.node);
        kids.iter()
            .all(|&c| matches!(d.kind(c), NodeKind::Text))
            .then(|| kids.iter().map(|&c| d.str(c)).collect())
    }

    /// The text element `re` of template `rt`, an input, starts as: its
    /// `prefill`, written as text alone, else nothing; none where anything
    /// else gives it (an extend, `bindValueTo`, a reference in it).
    fn prefill_of(&self, rt: TemplateId, re: ElemId) -> Option<String> {
        let el = &self.outlined(rt).elems[re.index()];
        let d = self.rd().dast;
        if el.extend.is_some()
            || el.cloned
            || el.node == NodeId::NONE
            || d.attr_peek(el.node, "bindValueTo").is_some()
        {
            return None;
        }
        let Some(a) = d.attr_peek(el.node, "prefill") else {
            return Some(String::new());
        };
        let kids = d.attr_children(a);
        kids.iter()
            .all(|&c| matches!(d.kind(c), NodeKind::Text))
            .then(|| kids.iter().map(|&c| d.str(c)).collect())
    }

    /// Whether element `g` of template `t` is a `<group>` that holds
    /// nothing: no element, no reference and no text but white space.
    fn empty_group(&self, t: TemplateId, g: ElemId) -> bool {
        let el = &self.outlined(t).elems[g.index()];
        let ty = el.component_type;
        ty.type_decl() == crate::components::TypeDecl::ByElement
            && ty.structure_kind().is_some()
            && matches!(el.body, Body::Plain)
            && !ty.plays(Role::ItemList)
            && self.rd().components(t, &el.children).next().is_none()
    }

    /// The body of clone `ne` of a repeat whose items follow its table
    /// alone (ADR 0091): its declared item, as outlining gives the
    /// original. Its iterations are keyed by its own element key (the
    /// build's `repeat_node`, `owner_node`), so a copy may hold several.
    pub(super) fn clone_item_body(&mut self, t: TemplateId, ne: ElemId) -> Result<()> {
        let ty = self.outlined(t).elems[ne.index()].component_type;
        let item = ty
            .def()
            .item
            .expect("a repeat with derived items has an item");
        let sub = self.push_template(Some((t, ne)));
        let it = self.add_synthetic(sub, item.ty, StrId::NONE);
        self.outlined_mut(sub).children = vec![Child::Elem(it)];
        self.add_item_body(sub, it);
        self.outlined_mut(t).elems[ne.index()].body = Body::Repeat { template: sub };
        Ok(())
    }

    /// Each `<list>` written as nothing but a `copy` or a `copyWithState`
    /// of a repeat, or of a list made from one ([`Self::list_copy_of_a_repeat`]),
    /// before the copies of repeats are rebuilt.
    ///
    /// Whether element `e` of template `t` is a `<list>` written with no
    /// content whose `copy` or `copyWithState` reference `p` names a repeat,
    /// or a list made from one, through lists: made the list holding a
    /// copy of that repeat of its own kind, rebuilt from its DoenetML as a
    /// copy of a repeat is, so neither writes to the other (COPIES-1.9,
    /// #3015).
    pub(super) fn list_copies_of_repeats(&mut self) {
        let d = self.dast;
        for t in TemplateId::below(self.settled.templates.len()) {
            for e in ElemId::below(self.outlined(t).elems.len()) {
                let el = &self.outlined(t).elems[e.index()];
                let (node, scope) = (el.node, el.name_scope);
                if el.extend.is_some()
                    || node == NodeId::NONE
                    || d.kind(node) != NodeKind::Element
                    || d.str(node) != "list"
                {
                    continue;
                }
                // Its `extend` or `copy`, or the one reference it holds.
                let m = match d.extend_attr_count(node) {
                    0 => self.one_macro_held(d.children(node)),
                    1 => d
                        .attr(node, "extend")
                        .and_then(|a| self.rd().single_macro(a)),
                    _ => None,
                };
                let Some(m) = m else { continue };
                let planned = self.ar.refs.len();
                let made = Reader::new(d, &self.settled)
                    .plan_ref_naming(&mut self.ar, t, scope, m)
                    .is_ok_and(|p| {
                        self.list_copy_of_a_repeat(t, e, p) || self.list_of_a_group(t, e, p)
                    });
                if !made {
                    self.ar.truncate_refs(planned);
                }
            }
        }
    }

    /// The one reference among `nodes`, with nothing else but white space.
    fn one_macro_held(&self, nodes: &[NodeId]) -> Option<NodeId> {
        let d = self.dast;
        let mut held = nodes.iter().copied().filter(|&n| match d.kind(n) {
            NodeKind::Text => !d.str(n).trim().is_empty(),
            NodeKind::Other => false,
            _ => true,
        });
        match (held.next(), held.next()) {
            (Some(m), None) if d.kind(m) == NodeKind::Macro => Some(m),
            _ => None,
        }
    }

    /// Whether element `e` of template `t` is a `<list>` written with no
    /// content whose `extend`, `copy` or `copyWithState` reference `p`
    /// names a `<group>` or an iteration of several, or one holding that
    /// reference alone: made the list holding
    /// that group, or one made from the iteration,
    /// one item (LISTS-2.5, #5160), as `<list><group>…</group></list>` is.
    fn list_of_a_group(&mut self, t: TemplateId, e: ElemId, p: RefId) -> bool {
        let d = self.dast;
        let el = &self.outlined(t).elems[e.index()];
        let (node, copy) = (el.node, el.copy);
        // A typed list holds values of its type: a group of several is
        // an error there (COPIES-2.2).
        if el.cloned
            || d.attr_peek(node, "type").is_some()
            || d.extend_attr_count(node) > 0
                && !d.children(node).iter().all(|&k| match d.kind(k) {
                    NodeKind::Text => d.str(k).trim().is_empty(),
                    NodeKind::Other => true,
                    _ => false,
                })
        {
            return false;
        }
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return false;
        }
        let ty = if let Some((gt, ge)) = self.rd().static_target(&self.ar, t, p) {
            if self.outlined(gt).elems[ge.index()].cloned || !self.group_of_several(gt, ge) {
                return false;
            }
            self.outlined(gt).elems[ge.index()].component_type
        } else {
            // An iteration of several is one item too (LISTS-2.4, #4747).
            let Some(it) = self.one_iteration(t, p) else {
                return false;
            };
            let held = |c: &&Child| match c {
                Child::Text(s) => !self.dast.strings.get(*s).trim().is_empty(),
                _ => true,
            };
            if self.outlined(it).children.iter().filter(held).count() < 2 {
                return false;
            }
            Role::Group.ty()
        };
        let x = self.add_synthetic(t, ty, StrId::NONE);
        {
            let row = &mut self.outlined_mut(t).elems[x.index()];
            row.extend = Some(p);
            row.copy = copy;
            row.cloned = true;
            row.clones_pending = true;
        }
        record_read(&mut self.work.reads, t, x, p);
        self.container_copies.push((t, x));
        {
            let own = ComponentType::from_tag(d.str(node));
            let row = &mut self.outlined_mut(t).elems[e.index()];
            row.children = vec![Child::Elem(x)];
            row.copy = CopyKind::Extend;
            if let Some(own) = own {
                (row.component_type, row.planned_as) = (own, own);
            }
        }
        self.settled.pasted_lists.insert((t, e), x);
        self.work.to_plan.push((t, x));
        true
    }

    fn list_copy_of_a_repeat(&mut self, t: TemplateId, e: ElemId, p: RefId) -> bool {
        let d = self.dast;
        let el = &self.outlined(t).elems[e.index()];
        let (node, copy) = (el.node, el.copy);
        if !copy.unlinked()
            || el.cloned
            || node == NodeId::NONE
            || d.kind(node) != NodeKind::Element
            || d.str(node) != "list"
            || !d.children(node).iter().all(|&k| match d.kind(k) {
                NodeKind::Text => d.str(k).trim().is_empty(),
                NodeKind::Other => true,
                _ => false,
            })
        {
            return false;
        }
        let plain = |plan: &RefPlan| plan.prop.is_none() && plan.entries.is_empty();
        if !plain(&self.ar.refs[p.index()]) {
            return false;
        }
        let Some((mut rt, mut re)) = self.rd().static_target(&self.ar, t, p) else {
            return false;
        };
        let mut found = false;
        for _ in 0..16 {
            let row = &self.outlined(rt).elems[re.index()];
            if matches!(
                row.component_type.structure_kind(),
                Some(StructureKind::Repeat { .. })
            ) {
                // A sequence has no body written to hold a copy of.
                found = self.rebuilds(rt, re);
                break;
            }
            // A list, typed or still to be (`<list extend="$r"/>`).
            let a_list = row.component_type.lists_entries()
                || row.node != NodeId::NONE
                    && d.kind(row.node) == NodeKind::Element
                    && d.str(row.node) == "list";
            if !a_list {
                return false;
            }
            let (node, scope) = (row.node, row.name_scope);
            let q = match row.extend {
                Some(q) => q,
                None => match self.settled.content_extends.get(&(rt, re)) {
                    Some(&q) => q,
                    // Not planned yet: its reference as written.
                    None => {
                        let Some(m) = (node != NodeId::NONE && d.extend_attr_count(node) == 1)
                            .then(|| d.attr(node, "extend"))
                            .flatten()
                            .and_then(|a| self.rd().single_macro(a))
                        else {
                            return false;
                        };
                        match Reader::new(d, &self.settled).plan_ref_naming(
                            &mut self.ar,
                            rt,
                            scope,
                            m,
                        ) {
                            Ok(q) => q,
                            Err(_) => return false,
                        }
                    }
                },
            };
            if !plain(&self.ar.refs[q.index()]) {
                return false;
            }
            let Some(next) = self.rd().static_target(&self.ar, rt, q) else {
                return false;
            };
            (rt, re) = next;
        }
        if !found {
            return false;
        }
        // Iterations each of components that are no lists: one holding a
        // list, or a reference, is a list of their entries (#3853), read
        // as before.
        let Body::Repeat { template: body } = self.outlined(rt).elems[re.index()].body else {
            return false;
        };
        let lists = |ty: ComponentType| ty.lists_entries() || ty.plays(Role::ItemList);
        let of_values = self.outlined(body).children.iter().all(|c| match *c {
            Child::Text(id) => d.strings.get(id).trim().is_empty(),
            Child::Elem(x) => !lists(self.outlined(body).elems[x.index()].component_type),
            Child::Macro(_) => false,
        });
        if !of_values {
            return false;
        }
        // Read from `t`: the repeat's template is `t` or around it.
        let mut hops = 0;
        let mut at = t;
        while at != rt {
            let Some((up, _)) = self.outlined(at).parent else {
                return false;
            };
            (at, hops) = (up, hops + 1);
        }
        let display = RefDisplay::Spelled(self.ar.ref_display(d, p).to_string().into());
        let q = self
            .ar
            .push_ref(RefPlan::made(hops, vec![Step::Elem(re)], None, display));
        let ty = self.outlined(rt).elems[re.index()].component_type;
        let x = self.add_synthetic(t, ty, StrId::NONE);
        {
            let row = &mut self.outlined_mut(t).elems[x.index()];
            row.extend = Some(q);
            row.copy = copy;
        }
        {
            // The list holds the copy, as its tag written so would: it
            // is no copy itself, nor of its referent's type.
            let own = ComponentType::from_tag(d.str(node));
            let row = &mut self.outlined_mut(t).elems[e.index()];
            row.children = vec![Child::Elem(x)];
            row.copy = CopyKind::Extend;
            if let Some(own) = own {
                (row.component_type, row.planned_as) = (own, own);
            }
        }
        self.settled.pasted_lists.insert((t, e), x);
        self.repeat_copies.push((t, x));
        self.work.to_plan.push((t, x));
        true
    }

    /// Whether element `e` of template `t` is a list written with no
    /// content, its `extend` or `copy` attribute `a` naming a repeat by
    /// `p` alone: read as a list holding that reference.
    pub(super) fn list_of_a_repeat(
        &self,
        t: TemplateId,
        e: ElemId,
        a: crate::dast::AttrId,
        p: RefId,
    ) -> bool {
        let d = self.dast;
        let el = &self.outlined(t).elems[e.index()];
        let node = el.node;
        if node == NodeId::NONE || el.cloned {
            return false;
        }
        let tag = d.str(node);
        // A list over a repeat's points is its own type (ADR 0091).
        // One over a sort's is its items, as any list of a sort is.
        let of_points = self.rd().names_an_order(&self.ar, t, p).is_none()
            && (el.component_type.over_iterations().is_some()
                || d.attr_peek(node, "type").is_some_and(|a| {
                    self.rd().attr_text(a).is_some_and(|ty| {
                        let ty = ty.trim();
                        ty.eq_ignore_ascii_case("point") || ty.eq_ignore_ascii_case("vector")
                    })
                }));
        let is_list = (tag == "list" && !of_points)
            || ComponentType::from_tag(tag).is_some_and(|ty| {
                ty.list_entry().is_some()
                        && ty.over_iterations().is_none()
                        // A sort or a shuffle is made from its own tag alone
                        // (COPIES-2.4).
                        && !ty.reads_literals_as_math()
            });
        if !d.attr_name(a).eq_ignore_ascii_case("extend")
            && !d.attr_name(a).eq_ignore_ascii_case("copy")
        {
            return false;
        }
        let blank = d.children(node).iter().all(|&k| match d.kind(k) {
            NodeKind::Text => d.str(k).trim().is_empty(),
            NodeKind::Other => true,
            _ => false,
        });
        let plan = &self.ar.refs[p.index()];
        // One thing that is no list (`<list extend="$a"/>` of an atom, a
        // math, a repeat's `$r[1]`): the list of it alone (LISTS-1.8,
        // #4579).
        // A group of one stands in as its component (ADR 0076 §5, #4747).
        if tag == "list"
            && plan.prop.is_none()
            && plan.entries.is_empty()
            && let Ok((Some(rt), at)) = self.rd().ref_target(&self.ar, t, p)
            && let rt = match at {
                Some((rt_t, re)) if rt.plays(Role::Group) => {
                    self.rd().stands_in_element(rt_t, re).map_or(rt, |one| {
                        self.outlined(rt_t).elems[one.index()].component_type
                    })
                }
                // A conditional that shows one component of a type is that
                // component; while it shows none, the list has none of it
                // (VALUES-1.2).
                Some((rt_t, re))
                    if matches!(self.outlined(rt_t).elems[re.index()].body, Body::Choice(_)) =>
                {
                    self.rd()
                        .elem_author_type(rt_t, re)
                        .filter(|&ty| is_one_value(ty) || ty == Role::ListPoint.ty())
                        .unwrap_or(rt)
                }
                _ => rt,
            }
            && rt.entry_row().is_none()
            && rt.structure_kind().is_none()
            && !rt.plays(Role::Group)
            && !rt.plays(Role::Refused)
            && matches!(
                crate::components::types::extend_as(rt, el.component_type, ""),
                ExtendAs::NotBuilt | ExtendAs::NotA(_)
            )
        {
            return true;
        }
        // An iteration that holds one sequence: the list of its entries
        // (REPEATS-1.2), as `<list>$r[1]</list>` is.
        if tag == "list"
            && plan.prop.is_none()
            && plan.entries.is_empty()
            && matches!(plan.steps.last(), Some(Step::Iter(_)))
            && let Ok((Some(rt), _)) = self.rd().ref_target(&self.ar, t, p)
            && rt.is_sequence()
        {
            return true;
        }
        // A list by an index into a repeat or a collect, named after it or
        // written with more items (`$r[$i].l`), or a shape's points so: its
        // items, then those written.
        if tag == "list"
            && d.attr_name(a).eq_ignore_ascii_case("extend")
            && d.attr_peek(node, "type").is_none()
            // Written alone, one the cases of a conditional declare is made
            // from what stands for them, and one by a literal index from
            // that one.
            && !(blank && !plan.steps.iter().any(|s| matches!(s,
                Step::Iter(ix) | Step::Item(_, ix) if ix.constant_value().is_none())))
            && self.rd().names_list_by_index(&self.ar, t, p)
        {
            return true;
        }
        if !is_list {
            return false;
        }
        // A tag that is a list, not a math, which only holds one.
        let whole = tag == "list"
            || ComponentType::from_tag(tag).is_some_and(|ty| ty.entry_row().is_some());
        // The pick of a select of one that extends another: the pick is made
        // again after this list's type settles, so it is read as content.
        if blank
            && whole
            && plan.prop.is_none()
            && plan.entries.is_empty()
            && plan.node != NodeId::NONE
            && !d.macro_has_index(plan.node)
            && let [
                ..,
                Step::Elem(x),
                Step::Item(crate::components::Collection::Picks, _),
            ] = plan.steps[..]
        {
            // So is it where a list is made for a name in cases, whose length
            // is its own.
            let rt = self.rd().template_up(t, plan.hops);
            return self.outlined(rt).elems[x.index()].extend.is_some()
                || d.is_case_list_node(node);
        }
        // A list, written with entries or not: the collection's items, then
        // those written (REFERENCES-1.9, #4975).
        (blank || whole)
            && plan.prop.is_none()
            && plan.entries.is_empty()
            // Named whole, not one pick or iteration of it (`$s[1]`).
            && matches!(plan.steps.last(), Some(Step::Elem(_)))
            && matches!(
                self.rd().ref_target(&self.ar, t, p),
                Ok((Some(rt), Some((rt_t, re))))
                    // A shuffle made from a shuffle is a copy: it draws
                    // what that one drew (ADR 0059).
                    if rt != el.component_type && match self.outlined(rt_t).elems[re.index()].body {
                        // A repeat written with a body, not one whose
                        // items follow a table (a regular polygon's).
                        // One value of a whole repeat is an error, even of
                        // one iteration (REFERENCES-2.2, #5013).
                        Body::Repeat { .. } if !whole => false,
                        // The repeat over the picks of a select whose count
                        // only the check knows, which stands for it
                        // (LISTS-2.5, #4531, #5018).
                        Body::Repeat { .. }
                            if self
                                .settled
                                .pick_repeats
                                .iter()
                                .any(|(&(pt, _), &r)| pt == rt_t && r == re) =>
                        {
                            true
                        }
                        Body::Repeat { template } => {
                            matches!(rt.structure_kind(), Some(StructureKind::Repeat { .. }))
                                && (self
                                    .outlined(template)
                                    .elems
                                    .iter()
                                    .any(|r| r.node != NodeId::NONE)
                                    // Or a reference alone in each
                                    // iteration (`$x` of a list, #3853).
                                    || whole && {
                                        let kids = &self.outlined(template).children;
                                        let mut held = kids.iter().filter(|c| !matches!(c,
                                            Child::Text(id) if d.strings.get(*id).trim().is_empty()));
                                        matches!((held.next(), held.next()), (Some(Child::Macro(_)), None))
                                    }
                                    // Or a sequence of a computed length,
                                    // whose items it makes itself.
                                    || whole && {
                                        let node = self.outlined(rt_t).elems[re.index()].node;
                                        node != NodeId::NONE && d.str(node) == "sequence"
                                    })
                        }
                        _ if !whole => false,
                        Body::Collect { .. } => {
                            rt.def().machinery == Some(crate::components::Machinery::Collect)
                        }
                        // A sort or a shuffle: its items, in its order.
                        Body::Plain if rt.reads_literals_as_math() => true,
                        // A sequence whose values the DoenetML writes: its
                        // values, as `<list>$s</list>` reads them (#4975).
                        Body::Plain
                            if {
                                let node = self.outlined(rt_t).elems[re.index()].node;
                                node != NodeId::NONE && d.str(node) == "sequence"
                            } =>
                        {
                            true
                        }
                        // A select of several picks, or of as many as a
                        // value gives (LISTS-2.5, #5018).
                        Body::Choice(cid) => {
                            let def = &self.settled.choices[cid.index()];
                            !def.reactive && def.num_to_select.is_none_or(|n| n > 1)
                        }
                        // A group holding a collection alone: refused as
                        // the list's one item, as `<list>$g</list>` is
                        // (LISTS-2.11).
                        Body::Plain if rt.plays(Role::Group) => {
                            let group = &self.outlined(rt_t).elems[re.index()];
                            matches!(group.children[..], [Child::Elem(x)]
                                if matches!(
                                    self.outlined(rt_t).elems[x.index()].body,
                                    Body::Repeat { .. } | Body::Collect { .. }
                                ))
                        }
                        _ => false,
                    }
            )
    }

    /// Whether element `e` of template `t`, a value written as nothing but
    /// `extend` of what reference `p` names, is made from a selection or a
    /// sample of one of a type its own can be made from.
    fn value_of_one_pick(&self, t: TemplateId, e: ElemId, p: RefId) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        let to = el.component_type;
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || !self.dast.children(el.node).is_empty()
            || crate::components::PropType::Is(to).value_kind().is_none()
            || !matches!(
                to.def().extend_value,
                Some(ExtendValue::Scalar(_) | ExtendValue::Expr(_))
            )
        {
            return false;
        }
        let rd = self.rd();
        let Some((rt, x)) = rd.static_target(&self.ar, t, p) else {
            return false;
        };
        if !rd.makes_one_value(&self.ar, rt, x, 0) {
            return false;
        }
        let of = &self.outlined(rt).elems[x.index()];
        rd.own_entry_kind(of.component_type, of.node)
            .and_then(crate::components::entry_item_type)
            .is_some_and(|item| {
                // A condition of a text, a number or a math is no boolean.
                let boolean = |ty| {
                    crate::components::PropType::Is(ty).value_kind() == Some(ValueKind::Boolean)
                };
                (item == to || !boolean(to))
                    && matches!(
                        crate::components::types::extend_as(item, to, ""),
                        ExtendAs::Copy | ExtendAs::Prop(_)
                    )
            })
    }

    /// What the collect `p` names gathers: its own, or, of one
    /// itself made from a collect, that one's, whichever is written first.
    /// None when it names no collect that gathers.
    fn type_collected(&mut self, t: TemplateId, p: RefId, depth: usize) -> Result<Option<Body>> {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() || depth > 16 {
            return Ok(None);
        }
        let Some((rt, x)) = self.rd().static_target(&self.ar, t, p) else {
            return Ok(None);
        };
        let row = &self.outlined(rt).elems[x.index()];
        if matches!(row.body, Body::Collect { .. }) {
            return Ok(Some(row.body.clone()));
        }
        let (node, scope) = (row.node, row.name_scope);
        if row.component_type.def().machinery != Some(Machinery::Collect) || node == NodeId::NONE {
            return Ok(None);
        }
        let Some(m) = (self.dast.attr_peek(node, "extend")).and_then(|a| self.rd().single_macro(a))
        else {
            return Ok(None);
        };
        let q = Reader::new(self.dast, &self.settled).plan_ref(&mut self.ar, rt, scope, m)?;
        self.type_collected(rt, q, depth + 1)
    }

    /// The reference in `e`'s `extend`, planned once, when outlining, from
    /// where `e` sits.
    pub(super) fn plan_extend(&mut self, t: TemplateId, e: ElemId) -> Result<Option<RefId>> {
        if let Some(p) = self.outlined(t).elems[e.index()].extend {
            return Ok(Some(p));
        }
        if self.settled.extend_as_content.contains(&(t, e))
            || self.settled.collect_copies.contains_key(&(t, e))
            || self.settled.pasted_lists.contains_key(&(t, e))
        {
            return Ok(None);
        }
        let Elem {
            node, name_scope, ..
        } = self.outlined(t).elems[e.index()];
        let Some(a) = self.dast.attr(node, "extend") else {
            return Ok(None);
        };
        // An element is made from one referent, one way (ADR 0056).
        if self.dast.extend_attr_count(node) > 1 {
            return Err(Error::Banned(
                "more than one of extend, copy and copyWithState on one element".into(),
            ));
        }
        // One that holds no reference is an error at it, and the element
        // is made as if it weren't written: its own content is shown
        // (ATTRIBUTES-1.1, DIAGNOSTICS-2.5, #4930).
        let Some(m) = self.rd().single_macro(a) else {
            let error = Error::BadValue {
                attr: "extend".into(),
                text: self.rd().attr_text(a).unwrap_or_default(),
            };
            self.ar
                .error_at_attribute(node, self.dast.attr_name(a), &error);
            return Ok(None);
        };
        // A `<cellBlock>`, `<row>` or `<column>` may copy a spreadsheet's
        // whole range, row, column or grid as cells (ADR 0134).
        {
            use crate::components::containers::spreadsheet::placement::{Part, part_of};
            let ty = self.outlined(t).elems[e.index()].component_type;
            self.ar.whole_grid = matches!(part_of(ty), Part::Block | Part::Row | Part::Column);
            // A list may extend one read as points, an entry each place
            // (#5253).
            self.ar.whole_points = ComponentType::from_tag(self.dast.str(node))
                .is_some_and(crate::components::values::list::is_list);
        }
        // A select extended is shown again whole (ADR 0140).
        // So is one a `<group>` extends by its bare name (`$s`, #3893).
        self.ar.whole_select = self.dast.str(node) == "select"
            || (self.dast.str(node) == "group"
                && self.dast.macro_parts(m).len() == 1
                && !self.dast.macro_has_index(m))
            // One of several picks a list extends gives it its picks.
            || (ComponentType::from_tag(self.dast.str(node))
                .is_some_and(crate::components::values::list::is_list)
                && Reader::new(self.dast, &self.settled)
                    .several_picks(&mut self.ar, t, name_scope, m)
                    .is_some());
        self.ar.case_copy = true;
        let p = Reader::new(self.dast, &self.settled).plan_ref(&mut self.ar, t, name_scope, m);
        self.ar.whole_grid = false;
        let whole_points = std::mem::take(&mut self.ar.whole_points);
        self.ar.whole_select = false;
        self.ar.case_copy = false;
        // One thing made from a select of several, or of a count not
        // written as 1, is the error a list is (LISTS-1.3, CHOICES-1.8).
        let mut p = p.map_err(|error| match error {
            Error::BannedFor {
                reason: "needsIndex",
                ..
            } if !self.dast.macro_has_index(m) && self.dast.macro_parts(m).len() == 1 => {
                Error::ExtendsSeveral {
                    referent: self.dast.macro_written(m),
                    kind: "`<select>`".into(),
                    component_type: self.dast.str(node).into(),
                }
            }
            error => error,
        })?;
        // A `<list>` of a spreadsheet's places read as points
        // (`$s.pointsInCells`): a list of points, an entry each place's
        // point, row by row, blank where it holds none (#5253).
        if whole_points
            && let Some(places) =
                Reader::new(self.dast, &self.settled).grid_point_refs(&mut self.ar, t, p)
        {
            let (places, length) = places?;
            let mut list_ty = crate::components::values::list::settled(Some("point"), &[])?.ty;
            // As many as the row or column an index names has, one blank
            // while it names none (LISTS-2.5).
            if let Some(length) = length
                && let Some(capped) = crate::components::values::list::capped_of(list_ty)
            {
                list_ty = capped;
                self.settled.grid_line_lengths.insert((t, e), length);
            }
            self.settled.grid_point_lists.insert((t, e), places);
            let el = &mut self.outlined_mut(t).elems[e.index()];
            el.component_type = list_ty;
            el.planned_as = list_ty;
            return Ok(None);
        }
        // A value made from a group holding one reference is made from what
        // that names (LISTS-2.4, #3714).
        let own = self.outlined(t).elems[e.index()].component_type;
        if !own.container() && own.choice_prop().is_none() {
            // And from a pick of one that shows one component (#5015).
            p = Reader::new(self.dast, &self.settled).through_picks_of_one(&mut self.ar, t, p)?;
            // One made from a pick whose options' types join is made from
            // what the pick shows, of that type (CHOICES-1.5, #3856).
            let plan = &self.ar.refs[p.index()];
            if plan.prop.is_none()
                && plan.entries.is_empty()
                && matches!(plan.steps.last(), Some(Step::Item(Collection::Picks, _)))
                && let Ok((_, Some((rt, _)))) = self.rd().ref_target(&self.ar, t, p)
            {
                let mut q = plan.clone();
                self.rd().join_pick(rt, &mut q.steps);
                p = self.ar.push_ref(q);
            }
        }
        // A sequence takes its parameters from the one a group holds.
        if own.is_sequence() {
            p = Reader::new(self.dast, &self.settled).through_groups_of_one(&mut self.ar, t, p)?;
        }
        // A `<collect>` of no `componentType` of its own, made from
        // another: it collects as that one does (#4755).
        if own.def().machinery == Some(Machinery::Collect)
            && (!matches!(self.outlined(t).elems[e.index()].body, Body::Collect { .. })
                || self.settled.collect_copies.contains_key(&(t, e)))
        {
            let of = self.type_collected(t, p, 0)?;
            let plan = &self.ar.refs[p.index()];
            let Some(body) = of else {
                // Made from a collect in error (one copied from a boolean):
                // a blank, that error reported once, at it (DIAGNOSTICS-2.4,
                // #5012).
                let of_collect = plan.names_nothing()
                    || (plan.prop.is_none() && plan.entries.is_empty())
                        .then(|| self.rd().static_target(&self.ar, t, p))
                        .flatten()
                        .is_some_and(|(rt, x)| {
                            // By its tag: one this made a missing value too.
                            let node = self.outlined(rt).elems[x.index()].node;
                            node != NodeId::NONE
                                && self.dast.kind(node) == NodeKind::Element
                                && ComponentType::from_tag(self.dast.str(node)).is_some_and(|ty| {
                                    ty.def().machinery == Some(Machinery::Collect)
                                })
                        });
                let d = self.dast;
                let writes_nothing = d.attrs(node).all(|a| {
                    let name = d.attr_name(a);
                    name == "name" || crate::dast::is_extend_attr(name)
                }) && (d.children(node).iter())
                    .all(|&n| self.rd().is_not_content(n));
                if of_collect && writes_nothing {
                    // Shown as one missing value is.
                    let q = self.ar.push_ref(RefPlan::nothing(m));
                    let one =
                        crate::components::entry_item_type(crate::components::EntryKind::Math)
                            .expect("a math has a component of its own");
                    let el = &mut self.outlined_mut(t).elems[e.index()];
                    el.component_type = one;
                    el.planned_as = one;
                    el.extend = Some(q);
                    return Ok(Some(q));
                }
                if of_collect {
                    return Err(Error::BoxedReferent(
                        self.ar.ref_display(self.dast, p).to_string(),
                    ));
                }
                return Err(Error::BadCollect);
            };
            self.outlined_mut(t).elems[e.index()].body = body;
            self.settled.collect_copies.insert((t, e), p);
            return Ok(None);
        }
        // A `<list>` of a repeat, written as nothing but `extend="$r"` or
        // `copy="$r"`: the repeat's values, the reference its content,
        // as `<list>$r</list>` reads it (names.md, #3015).
        if self.list_of_a_repeat(t, e, a, p) {
            self.settled.extend_as_content.insert((t, e));
            self.settled.content_extends.insert((t, e), p);
            // A list of components shows its items: the reference is its
            // one child, as written in it.
            if self.outlined(t).elems[e.index()]
                .component_type
                .plays(Role::ItemList)
            {
                let kids =
                    self.add_children(t, Some(e), name_scope, self.dast.attr_children(a), false);
                // Before what is written in it (REFERENCES-1.9).
                let el = &mut self.outlined_mut(t).elems[e.index()];
                el.children.splice(0..0, kids);
            }
            return Ok(None);
        }
        // A value of a selection or a sample of one, which stands for the
        // value it picks (CHOICES-1.8): that value, the reference its
        // content, as `<text>$r</text>` reads it.
        if self.value_of_one_pick(t, e, p) {
            // A copy holds what is picked when it is made: seeded where it
            // is planned (COPIES-1.5, #4876).
            if self.outlined(t).elems[e.index()].copy.unlinked() {
                self.settled.held_picks.insert((t, e), p);
            }
            self.settled.extend_as_content.insert((t, e));
            // A math's text was read from its content, which is this.
            let nodes = self.dast.attr_children(a);
            if let Some(k) = self
                .work
                .math_texts
                .iter()
                .position(|(at, _)| *at == (t, e))
            {
                let read = match &self.work.math_texts[k].1 {
                    Ok(mt) => mt.read.clone().unwrap_or_default(),
                    Err(_) => MathRead::default(),
                };
                self.work.math_texts[k].1 = self.rd().own_math_text(nodes, read);
            }
            return Ok(None);
        }
        // A tag made from a name a `<conditionalContent>` with no `<else>`
        // declares is missing while no case is shown: an info at it, decided
        // at load (VALUES-1.2, CHOICES-1.5, `doenet-i0055`).
        if let Some(choice) = self.ar.refs[p.index()].steps.iter().find_map(|s| match s {
            Step::Iface(cid, path) if !path.is_empty() => Some(*cid),
            _ => None,
        })
            // A list of components is one blank then, not missing.
            && !self.outlined(t).elems[e.index()]
                .component_type
                .plays(Role::ItemList)
        {
            self.warn_missing_without_case(choice, node, m);
        }
        // `<math extend="$n"/>`, `<boolean extend="$bi"/>`: a tag over an
        // extend is a place that wants its own type (ADR 0076 §4), and what
        // the referent is there is the typing stage's fit, decided here
        // from the types outlining settled: the extend of the prop it
        // reads, an error where no chain connects them, or a pair left to
        // the build (a copy). A container copy names its referent itself.
        let mut component_type = self.outlined(t).elems[e.index()].component_type;
        // What extends a referent may be of its type (slider.items).
        let writes_children = self
            .dast
            .children(node)
            .iter()
            .any(|&c| self.dast.kind(c) == crate::dast::NodeKind::Element);
        if self.ar.refs[p.index()].prop.is_none()
            && let Ok((Some(rt), _)) = self.rd().ref_target(&self.ar, t, p)
            && component_type.extending(rt, writes_children) != component_type
        {
            component_type = component_type.extending(rt, writes_children);
            let el = &mut self.outlined_mut(t).elems[e.index()];
            el.component_type = component_type;
            el.planned_as = component_type;
        }
        // A group of one stands in as its one component (§5): the extend
        // is of it, a list's too, of that one item (#4747).
        if (!component_type.container() || component_type.plays(Role::ItemList))
            && component_type.choice_prop().is_none()
            && self.ar.refs[p.index()].prop.is_none()
            && let Ok((_, Some((rt_t, re)))) = self.rd().ref_target(&self.ar, t, p)
            && let Some(one) = self.rd().stands_in_element(rt_t, re)
            && matches!(self.ar.refs[p.index()].steps.last(), Some(&Step::Elem(x)) if x == re)
        {
            let group = self.ar.push_ref(self.ar.refs[p.index()].clone());
            self.settled.group_of_one_extends.insert((t, e), group);
            if let Some(Step::Elem(last)) = self.ar.ref_mut(p).steps.last_mut() {
                *last = one;
            }
        }
        // A reactive choice whose cases each hold one component, of types
        // that join (`<math extend="$cc"/>` of a number and a math), is
        // extended as that component of the case chosen (ADR 0076 §5): its
        // interface entry under the empty path.
        if !component_type.container()
            && component_type.choice_prop().is_none()
            && self.ar.refs[p.index()].prop.is_none()
            && let Ok((_, Some((rt_t, re)))) = self.rd().ref_target(&self.ar, t, p)
            && matches!(self.ar.refs[p.index()].steps.last(), Some(&Step::Elem(x)) if x == re)
            && let Body::Choice(cid) = self.outlined(rt_t).elems[re.index()].body
            && let one = self.settled.made_in_branches.one(cid)
            && (one.is_some()
                || self.rd().one_component_cases(cid)
                || self.one_component_each_case(cid))
        {
            self.ar
                .ref_mut(p)
                .steps
                .push(Step::Iface(cid, one.into_iter().collect()));
            self.warn_missing_without_case(cid, node, m);
            self.warn_missing_in_an_empty_case(cid, node, m);
        }
        // A value copied from what each case names or holds (`<math
        // copy="$cc.x"/>`, `<math copy="$cc"/>`): of the case shown when
        // it is made, held (COPIES-1.1).
        let p = if self.outlined(t).elems[e.index()].copy.unlinked() && !component_type.container()
        {
            self.held_case_copy(t, e, p)?.unwrap_or(p)
        } else {
            p
        };
        // A `<group>` extending a conditional, or a `<group rendered>`,
        // which is one (PLACEMENT-1.2, #3868): that conditional rebuilt
        // where the extend stands, as an extend of one is (#3767).
        if component_type.plays(Role::Group)
            && self.ar.refs[p.index()].prop.is_none()
            && let Ok((Some(rt), Some((rt_t, re)))) = self.rd().ref_target(&self.ar, t, p)
            && rt.choice_prop().is_some()
            && let Body::Choice(cid) = self.outlined(rt_t).elems[re.index()].body
            && self.settled.choices[cid.index()].reactive
        {
            if self.group_of_choice(t, e, p, rt) {
                return Ok(None);
            }
            {
                let el = &mut self.outlined_mut(t).elems[e.index()];
                el.component_type = rt;
                el.planned_as = rt;
            }
            let mut done = HashSet::default();
            self.rebuild_choice_extend(t, e, Some(p), &[], &mut done, 0);
            // The lists its cases hold settle now, as the source's did.
            self.settle_lists();
            return Ok(Some(p));
        }
        // A `<group>` extending a select, of one pick or several: that
        // select made again where the extend stands, following its
        // source's picks (ADR 0140), as `<select extend>` is (#3893).
        if component_type.plays(Role::Group)
            && self.ar.refs[p.index()].prop.is_none()
            && self.ar.refs[p.index()].entries.is_empty()
            // Named by a path of names alone, its one pick read at the end
            // at most: not through a pick or an interface (`$o[2].p[1]`).
            && {
                let steps = &self.ar.refs[p.index()].steps;
                let n = steps.len();
                steps.iter().enumerate().all(|(i, s)| match s {
                    Step::Elem(_) => true,
                    Step::Item(crate::components::Collection::Picks, _) => i + 1 == n,
                    _ => false,
                })
            }
            && let Some((st, se)) = {
                // The whole select, or the one pick a select of one is read
                // as (not a pick of several, `$s[2]`, copied as that pick).
                let mut whole = self.ar.refs[p.index()].clone();
                if matches!(
                    whole.steps.last(),
                    Some(Step::Item(crate::components::Collection::Picks, _))
                ) {
                    whole.steps.pop();
                }
                let q = self.ar.push_ref(whole);
                self.rd().static_target(&self.ar, t, q)
            }
            && let Body::Choice(cid) = self.outlined(st).elems[se.index()].body
            && !self.settled.choices[cid.index()].reactive
            && (self.settled.choices[cid.index()].num_to_select == Some(1)
                || !matches!(
                    self.ar.refs[p.index()].steps.last(),
                    Some(Step::Item(crate::components::Collection::Picks, _))
                ))
        {
            let ty = self.outlined(st).elems[se.index()].component_type;
            // A select of several, or of a count read at run time, is a
            // collection, which keeps its kind: no group (REFERENCES-2.2).
            if self.settled.choices[cid.index()].num_to_select != Some(1) {
                return Err(Error::ExtendTypeMismatch {
                    referent: self.ar.ref_display(self.dast, p).to_string(),
                    referent_type: ty.tag().into(),
                    component_type: component_type.tag().into(),
                });
            }
            if self.group_of_choice(t, e, p, ty) {
                self.settle_lists();
                return Ok(None);
            }
            {
                let el = &mut self.outlined_mut(t).elems[e.index()];
                el.component_type = ty;
                el.planned_as = ty;
            }
            let mut done = HashSet::default();
            self.rebuild_choice_extend(t, e, Some(p), &[], &mut done, 0);
            // Rebuilt after the lists settled: the lists its options hold
            // (`<list type="math">`) settle now, as the source's did.
            self.settle_lists();
            return Ok(Some(p));
        }
        if component_type.container()
            && let Err(waits @ Error::AwaitsClones { .. }) = self.name_gathered_container(t, p)
        {
            return Err(waits);
        }
        // The item of a repeat whose `for` names nothing: no iteration is
        // made, so it extends nothing, unchecked (DIAGNOSTICS-2.4).
        if let Ok((_, Some((rt_t, re)))) = self.rd().ref_target(&self.ar, t, p)
            && re.index() == 0
            && self.items_of_nothing.contains(&rt_t)
        {
            let r = self.ar.ref_mut(p);
            r.steps = vec![Step::Nothing];
            r.hops = 0;
            self.outlined_mut(t).elems[e.index()].extend = Some(p);
            return Ok(Some(p));
        }
        // What extends a repeat's points as a type over them settles once
        // names resolve (ADR 0075, ADR 0091), not by type.
        let over_points = |this: &Self| -> bool {
            let Some(item) = component_type
                .over_iterations()
                .and_then(|o| o.def().item)
                .map(|i| i.ty)
            else {
                return false;
            };
            matches!(
                this.rd().ref_target(&this.ar, t, p),
                Ok((_, Some((rt_t, re)))) if this.rd().point_per_iteration(rt_t, re, item).is_some()
            )
        };
        // A value made from a `<group>` that holds nothing is missing, with
        // an info at it (`doenet-i0055`): it extends nothing.
        if !component_type.container()
            && crate::components::PropType::Is(component_type)
                .value_kind()
                .is_some()
            && self.ar.refs[p.index()].prop.is_none()
            && let Some((rt_t, g)) = self.rd().static_target(&self.ar, t, p)
            && self.empty_group(rt_t, g)
        {
            let referent = self.rd().dast.macro_display(m);
            let message = format!(
                "`${referent}` holds nothing: a <{}> of it is missing",
                component_type.tag()
            );
            let node = self.outlined(t).elems[e.index()].node;
            // A select in error says why itself, and a box has its error
            // (DIAGNOSTICS-2.4, #5079).
            if !self.rd().stands_for_a_select_of_nothing(&self.ar, rt_t, g)
                && !self.tables[rt_t.index()].is_box(g)
            {
                self.ar.warn(node, "doenet-i0055", &message);
            }
            let r = self.ar.ref_mut(p);
            r.steps = vec![Step::Nothing];
            r.hops = 0;
        }
        // A label made from a prop: another's `value`, its text, shows it
        // as one holding that text does (INHERITANCE-1.9, #5815). Any
        // other value it may be shown in, not made a label of
        // (REFERENCES-2.2). (A `label`, `$P.label`, is one.)
        if component_type.container()
            && component_type.default_prop() == Some("value")
            && self.ar.refs[p.index()].entries.is_empty()
            && let Typed::Is(crate::components::PropType::Is(rt)) =
                self.rd().ref_type(&self.ar, t, p)
            && let referent = self.dast.macro_written(self.ar.refs[p.index()].node)
            // A label a component has of its own, with no `<label>` written
            // (`labelIsName`), is a prop: its text (INHERITANCE-1.9).
            && let own_label = referent.ends_with(".label")
            && (!own_label || self.ar.refs[p.index()].prop.is_some())
            && let of = self.rd().ref_target(&self.ar, t, p)
            // Named whole, it is what it names, not what that reads as.
            && (self.ar.refs[p.index()].prop.is_some()
                || matches!(of, Ok((None, _)))
                || matches!(of, Ok((Some(of), _)) if of == rt))
        {
            if rt.plays(Role::TextValue)
                && (own_label
                    || referent.ends_with(".label.value")
                    || matches!(of, Ok((Some(of), _)) if of == component_type)
                        && referent.ends_with(".value"))
            {
                self.expanded.insert((t, e));
                self.copy_value_named_in_cases(t, e, p, Role::TextValue.ty(), StrId::NONE)?;
                return Ok(None);
            }
            if let ExtendAs::NotA(hint) =
                crate::components::types::extend_as(rt, component_type, &referent)
            {
                return Err(Error::ExtendNotA {
                    referent,
                    referent_type: rt.tag().into(),
                    component_type: component_type.tag().into(),
                    hint: hint.map(|h| format!(". {h}")).unwrap_or_default(),
                });
            }
        }
        // A math of a name that is a latex in one branch and a text in
        // another: a text, which isn't the math the latex is (#5615).
        if matches!(
            crate::components::PropType::Is(component_type).value_kind(),
            Some(ValueKind::Math | ValueKind::Number)
        ) {
            if let Some(error) = self.rd().latex_beside_text(&self.ar, t, p) {
                return Err(error);
            }
            let rd = Reader::new(self.dast, &self.settled);
            let q = rd.stand_in_plan(&mut self.ar, t, p).unwrap_or(p);
            if self.ar.refs[q.index()].prop.is_none()
                && crate::components::types::latex_among_texts(&rd.chosen_types(&self.ar, t, q))
            {
                let of = rd.ref_target_type(&self.ar, t, p).ok().flatten();
                return Err(Error::ExtendNotA {
                    referent: self.dast.macro_written(m),
                    referent_type: of.map_or("", ComponentType::tag).into(),
                    component_type: component_type.tag().into(),
                    hint: String::new(),
                });
            }
        }
        // That label of a component's own is a label to any other tag too,
        // which only a text is made from (REFERENCES-2.2).
        if !component_type.container()
            && self.ar.refs[p.index()].prop.is_some()
            && self.ar.refs[p.index()].entries.is_empty()
            && let referent = self.dast.macro_written(self.ar.refs[p.index()].node)
            && referent.ends_with(".label")
            && let Some(label) = ComponentType::from_tag("label")
            && let ExtendAs::NotA(hint) =
                crate::components::types::extend_as(label, component_type, &referent)
        {
            return Err(Error::ExtendNotA {
                referent,
                referent_type: label.tag().into(),
                component_type: component_type.tag().into(),
                hint: hint.map(|h| format!(". {h}")).unwrap_or_default(),
            });
        }
        if component_type.container()
            && self.ar.refs[p.index()].prop.is_none()
            && let Some(kind) = self.several_of(t, p, component_type)
        {
            return Err(Error::ExtendsSeveral {
                referent: self.dast.macro_written(m),
                kind,
                component_type: component_type.tag().into(),
            });
        }
        // A sort or a shuffle is made from its own tag alone, not from a
        // repeat or another collection (COPIES-2.4).
        if component_type.reads_literals_as_math()
            && self.ar.refs[p.index()].prop.is_none()
            && self.ar.refs[p.index()].entries.is_empty()
            && let Some((rt, re)) = self.rd().static_target(&self.ar, t, p)
            && let of = &self.outlined(rt).elems[re.index()]
            && matches!(of.body, Body::Repeat { .. } | Body::Collect { .. })
            && of.component_type.lists_items()
        {
            let referent = self.dast.macro_written(m);
            let tag = component_type.tag();
            return Err(Error::ExtendNotA {
                referent_type: of.component_type.tag().into(),
                component_type: tag.into(),
                hint: format!(". To order its items, write <{tag}>${referent}</{tag}>"),
                referent,
            });
        }
        // A value made from a sort or a shuffle written with one component
        // is made from that one, as the current core's (#5011).
        if !component_type.container()
            && crate::components::PropType::Is(component_type)
                .value_kind()
                .is_some()
            && self.ar.refs[p.index()].prop.is_none()
            && self.ar.refs[p.index()].entries.is_empty()
            && let Some(x) = self.sole_operand(t, p)
        {
            self.ar.ref_mut(p).steps.push(Step::Elem(x));
        }
        // An answer's response that is a list (`$a.currentResponse` of a
        // list input's) is no one value (REFERENCES-2.2, #5847).
        if self.response_is_a_list(t, p, m)
            && crate::components::PropType::Is(component_type)
                .value_kind()
                .is_some()
            && component_type.entry_row().is_none()
            && !component_type.lists_items()
        {
            return Err(Error::ExtendsSeveral {
                referent: self.dast.macro_written(m),
                kind: "`<list>`".into(),
                component_type: component_type.tag().into(),
            });
        }
        if !component_type.container()
            && self.ar.refs[p.index()].prop.is_none()
            && !over_points(self)
            && let Ok((Some(rt), at)) = self.rd().ref_target(&self.ar, t, p)
        {
            let referent = self.rd().dast.macro_written(m);
            // A `<group>` holding nothing: the element is missing, a blank,
            // with an info (VALUES-1.2, `doenet-i0055`).
            if let Some((rt_t, re)) = at
                && rt.plays(Role::Group)
                && self.ar.refs[p.index()]
                    .steps
                    .iter()
                    .all(|s| matches!(s, Step::Elem(_)))
                && matches!(self.ar.refs[p.index()].steps.last(), Some(&Step::Elem(x)) if x == re)
                && !component_type.plays(Role::Group)
                && (self.rd())
                    .components(rt_t, &self.outlined(rt_t).elems[re.index()].children)
                    .next()
                    .is_none()
            {
                let node = self.outlined(t).elems[e.index()].node;
                self.ar.warn(
                    node,
                    "doenet-i0055",
                    &format!(
                        "`${referent}` holds nothing now, so this `<{}>` is missing until it holds one component.",
                        component_type.tag()
                    ),
                );
                let r = self.ar.ref_mut(p);
                r.steps = vec![Step::Nothing];
                r.hops = 0;
                self.outlined_mut(t).elems[e.index()].extend = Some(p);
                return Ok(Some(p));
            }
            let held = at.and_then(|(rt_t, re)| self.rd().held_entries(&self.ar, rt_t, re));
            // A number of a text written as text no number reads (`hello`,
            // `1e3`, only spaces) is missing, with an info at it
            // (REFERENCES-2.2, VALUES-2.8, `doenet-i0053`): what the text
            // holds is decided as the document loads.
            // So is one of a `<latex>` whose LaTeX is no number (#4516).
            let of_latex = crate::components::values::text::a_number_of_latex(component_type, rt);
            let number = |text: &str| match of_latex {
                true => crate::sym::Engine::new().number_of_latex(text),
                false => crate::sym::Engine::new().number_of_text(text),
            };
            if let Some((rt_t, re)) = at
                && (of_latex
                    || crate::components::values::text::a_number_of_text(component_type, rt))
                && let Some(text) =
                    match crate::components::inputs::text_input::starts_as_prefill(rt) {
                        true => self.prefill_of(rt_t, re),
                        false => self.written_text_of(rt_t, re),
                    }
                && crate::program::is_missing(number(&text))
            {
                let held = match text.trim() {
                    "" => "no text".to_string(),
                    held => format!("`{held}`, which is no number"),
                };
                let message = format!(
                    "`${referent}` holds {held}: a <{}> of it is missing",
                    component_type.tag()
                );
                let node = self.outlined(t).elems[e.index()].node;
                self.ar.warn(node, "doenet-i0053", &message);
                if of_latex {
                    let r = self.ar.ref_mut(p);
                    r.steps = vec![Step::Nothing];
                    r.hops = 0;
                    self.outlined_mut(t).elems[e.index()].extend = Some(p);
                    return Ok(Some(p));
                }
            }
            // A math or an angle of a text written as text no math reads
            // (LaTeX with no `isLatex`) is missing, with an info at it
            // (REFERENCES-2.2, `doenet-i0053`, #4336).
            if let Some((rt_t, re)) = at
                && crate::components::values::text::a_math_of_text(component_type, rt)
                && {
                    let node = self.outlined(rt_t).elems[re.index()].node;
                    node != NodeId::NONE && self.dast.attr_peek(node, "isLatex").is_none()
                }
                && let Some(text) = self.written_text_of(rt_t, re)
                && !text.trim().is_empty()
                && crate::components::inputs::literal_math(&text, &crate::sym::ParseOpts::default())
                    .is_err()
            {
                let message = format!(
                    "`${referent}` holds `{}`, which is no math: {} <{}> of it is missing",
                    text.trim(),
                    if component_type.tag().starts_with('a') {
                        "an"
                    } else {
                        "a"
                    },
                    component_type.tag()
                );
                let node = self.outlined(t).elems[e.index()].node;
                self.ar.warn(node, "doenet-i0053", &message);
            }
            // A `<math>` extending a `<mathInput list>`: a list is not one
            // value, so it is the blank, as on the current core (LISTS-1.7,
            // CORE-REQUESTS row 147). A copy of one is still refused.
            if crate::components::inputs::math_input::a_math_of_a_list_is_blank(component_type, rt)
                && !self.outlined(t).elems[e.index()].copy.unlinked()
                && self.rd().names_a_list_value(&self.ar, t, p)
            {
                let r = self.ar.ref_mut(p);
                r.steps = vec![Step::Nothing];
                r.hops = 0;
                self.outlined_mut(t).elems[e.index()].extend = Some(p);
                return Ok(Some(p));
            }
            // Choices of maths and of texts together are texts (TYPES-2.1,
            // COPIES-1.10).
            if let Some(ty) = crate::components::of_both(rt, component_type) {
                let el = &mut self.outlined_mut(t).elems[e.index()];
                el.component_type = ty;
                el.planned_as = ty;
            }
            let made = crate::components::types::extend_as(rt, component_type, &referent);
            if matches!(
                made,
                ExtendAs::Copy | ExtendAs::NotBuilt | ExtendAs::NotA(_)
            ) && let Some(kind) = self.several_of(t, p, component_type)
            {
                if let Ok((_, Some((lt, le)))) = self.rd().ref_target(&self.ar, t, p) {
                    self.boxes.made_of_a_list(m, lt, le);
                }
                return Err(Error::ExtendsSeveral {
                    referent,
                    kind,
                    component_type: component_type.tag().into(),
                });
            }
            // A list's `type` decides how its entries are read: naming
            // another type is an error at it, as naming the source's own is
            // (LISTS-2.8, #4988).
            if matches!(made, ExtendAs::NotBuilt | ExtendAs::NotA(_))
                && self.dast.str(node) == "list"
                && !self.outlined(t).elems[e.index()].copy.unlinked()
                && let Some(a) = self.dast.attr_peek(node, "type")
                && (rt.plays(Role::ItemList) || rt.list().is_some())
                && let Some((rt_t, re)) = at
            {
                let of = &self.outlined(rt_t).elems[re.index()];
                let written = of.node != NodeId::NONE
                    && self.dast.str(of.node) == "list"
                    && self.dast.attr_peek(of.node, "extend").is_none();
                let attribute = self.dast.attr_name(a).to_string();
                return Err(Error::AtAttr {
                    attr: attribute.clone(),
                    error: Box::new(Error::ExtendAttributeChangesContent {
                        attribute,
                        referent: format!("${referent}"),
                        tag: "list".into(),
                        source_is_list: Some(written),
                    }),
                });
            }
            // A copy of a list of another type is a list of its own, its
            // one item the list copied, whose entries it reads as it reads
            // any list's (COPIES-1.8, #4767).
            if matches!(
                made,
                ExtendAs::NotBuilt | ExtendAs::NotA(_) | ExtendAs::Prop(_)
            ) && self.outlined(t).elems[e.index()].copy.unlinked()
                && crate::components::values::list::is_settled_list(component_type)
                && let entry = (|ty: ComponentType| {
                    crate::components::PropType::Is(ty.entry_row()?).value_kind()
                })
                && let (Some(from), Some(to)) = (entry(rt), entry(component_type))
                && from != to
                && (matches!(from, ValueKind::Number | ValueKind::Math | ValueKind::Text)
                    && matches!(to, ValueKind::Number | ValueKind::Math | ValueKind::Text)
                    || from == ValueKind::Boolean && to == ValueKind::Text)
            {
                self.expanded.insert((t, e));
                self.copy_value_named_in_cases(t, e, p, rt, StrId::NONE)?;
                if let Some(&(_, made)) = self.work.to_plan.last() {
                    self.settled.pasted_lists.insert((t, e), made);
                }
                return Ok(None);
            }
            // A math whose tuples are vectors (`createVectors`) holds one
            // expression, which is as many coordinates as a tuple is.
            let of_vectors = at.is_some_and(|(rt, re)| {
                let node = self.outlined(rt).elems[re.index()].node;
                self.rd().shapes_tuples(node) && !self.rd().attr_flag(node, "createIntervals")
            });
            match made {
                // A value copied from a conditional or a group that stands for no one
                // component is refused here, as an extend is when built:
                // planned from their records, it would be a blank.
                ExtendAs::Copy
                    if (rt.choice_prop().is_some() || rt.plays(Role::Group))
                        && crate::components::PropType::Is(component_type)
                            .value_kind()
                            .is_some()
                        && self.outlined(t).elems[e.index()].copy.unlinked() =>
                {
                    return Err(Error::ExtendTypeMismatch {
                        referent,
                        referent_type: rt.tag().into(),
                        component_type: component_type.tag().into(),
                    });
                }
                // A shape that is one of this tag's kind, its points the same
                // list (`<polygon extend="$rectangle"/>`, REFERENCES-2.2,
                // #5109): a copy of it, so its vertices, a drag of it and
                // its settings are its source's.
                ExtendAs::Copy
                    if crate::components::types::is_a(rt, component_type)
                        && rt != component_type
                        && same_points(rt, component_type) =>
                {
                    let el = &mut self.outlined_mut(t).elems[e.index()];
                    el.component_type = rt;
                    el.planned_as = rt;
                }
                ExtendAs::Copy => {}
                // A tuple as coords, of any number of entries, or a value
                // that may be one: the math whole (#5010).
                ExtendAs::Prop("entries")
                    if crate::components::values::math::reads_whole_tuple(component_type)
                        && (held.is_some_and(|n| n >= 2)
                            || held.is_none()
                                && (self.rd().names_live_math(&self.ar, t, p) || of_vectors)
                                // One written as no tuple (`x+1`) is none.
                                && at.is_none_or(|(rt, re)| {
                                    self.rd().written_entries(&self.ar, rt, re) != Some(0)
                                })) =>
                {
                    let named = self.rd().prop_named(&self.ar, t, p, "expr")?;
                    self.ar.ref_mut(p).prop = named;
                }
                // A math of three entries, or of as many as a value gives, is
                // a point or a vector of as many, as one with the math as
                // its content is (#2989).
                ExtendAs::Prop("entries")
                    if (held != Some(2)
                        && (self.rd().names_live_math(&self.ar, t, p) || of_vectors)
                        || held == Some(2)
                            && self.outlined(t).elems[e.index()].copy.unlinked())
                        && at.is_none_or(|(rt, re)| {
                            // One written as no tuple (`x+1`) is no point.
                            self.rd().written_entries(&self.ar, rt, re) != Some(0)
                        }) =>
                {
                    let named = self.rd().prop_named(&self.ar, t, p, "expr")?;
                    self.ar.ref_mut(p).prop = named;
                }
                // A math as a point or a vector reads its entries, where it
                // holds a pair (ADR 0064 §1); any other gives none
                // (`doenet-i0053`), and the element extends nothing.
                ExtendAs::Prop("entries") if held != Some(2) => {
                    let message = match held {
                        _ if crate::components::values::math::reads_whole_tuple(component_type) => {
                            format!(
                                "`${referent}` is not written as a tuple: a <{}> of it has no coordinates",
                                component_type.tag()
                            )
                        }
                        Some(n) => format!(
                            "`${referent}` holds {n} entries, not a pair: a <{}> of it has no coordinates",
                            component_type.tag()
                        ),
                        None => format!(
                            "`${referent}` is not written as a pair: a <{}> of it has no coordinates",
                            component_type.tag()
                        ),
                    };
                    // Said at the element that is missing, not at the
                    // reference it is made from (REFERENCES-1.1, #4957).
                    let node = self.outlined(t).elems[e.index()].node;
                    self.ar.warn(node, "doenet-i0053", &message);
                    let r = self.ar.ref_mut(p);
                    r.steps = vec![Step::Nothing];
                    r.hops = 0;
                }
                ExtendAs::Prop(dp) => {
                    // Its LaTeX, read there as a number (`read_as_number`):
                    // missing while it writes none (#4516). A copy starts
                    // from the number itself, a seed being held as it is.
                    let linked = !self.outlined(t).elems[e.index()].copy.unlinked();
                    let dp = if of_latex && linked { "value" } else { dp };
                    let named = self.rd().prop_named(&self.ar, t, p, dp)?;
                    let r = self.ar.ref_mut(p);
                    r.prop = named;
                    let base = std::mem::replace(&mut r.display, RefDisplay::Written);
                    r.display = RefDisplay::Prop(Box::new(base), dp);
                }
                // One made from what it is written in is a cycle, whatever
                // that is (`<math extend="$cc"/>` in a case of `cc`,
                // NAMES-1.7, #5233).
                ExtendAs::NotBuilt | ExtendAs::NotA(_)
                    if at.is_some_and(|(rt, re)| {
                        let node = self.outlined(t).elems[e.index()].node;
                        let of = self.outlined(rt).elems[re.index()].node;
                        node != NodeId::NONE
                            && of != NodeId::NONE
                            && super::choice::within(self.dast, of, node)
                    }) =>
                {
                    return Err(Error::CycleAt {
                        label: self.rd().elem_label(t, e),
                        marks: vec![m],
                        boxes: Vec::new(),
                    });
                }
                ExtendAs::NotBuilt => {
                    return Err(Error::ExtendTypeMismatch {
                        referent,
                        referent_type: rt.tag().into(),
                        component_type: component_type.tag().into(),
                    });
                }
                // An input is not the value it would hold (REFERENCES-2.2).
                ExtendAs::InputFromValue => {
                    return Err(Error::InputFromValue {
                        referent,
                        referent_type: rt.tag().into(),
                        component_type: component_type.tag().into(),
                    });
                }
                ExtendAs::NotA(hint) => {
                    return Err(Error::ExtendNotA {
                        referent,
                        referent_type: rt.tag().into(),
                        component_type: component_type.tag().into(),
                        hint: hint.map(|h| format!(". {h}")).unwrap_or_default(),
                    });
                }
            }
        }
        // An entry (`$m[1]`, `$cc[1]`) is checked by its own type: a math's
        // is a math, which makes no boolean (REFERENCES-2.2, #4584). A
        // function's prop is typed as the math it holds
        // (`$ode.numericalSolutions[1]`, ADR 0118), so a function is not.
        if !component_type.container()
            && !component_type.plays(Role::Function)
            && !self.ar.refs[p.index()].entries.is_empty()
            && let Typed::Is(crate::components::PropType::Is(rt)) =
                self.rd().ref_type(&self.ar, t, p)
        {
            let referent = self.rd().dast.macro_written(m);
            if let ExtendAs::NotA(hint) =
                crate::components::types::extend_as(rt, component_type, &referent)
            {
                return Err(Error::ExtendNotA {
                    referent,
                    referent_type: rt.tag().into(),
                    component_type: component_type.tag().into(),
                    hint: hint.map(|h| format!(". {h}")).unwrap_or_default(),
                });
            }
        }
        // So is a prop named (`$fr.value`): an input made from the value it
        // would hold is no input of it (REFERENCES-2.2, #4912).
        if self.ar.refs[p.index()].prop.is_some()
            && let Typed::Is(crate::components::PropType::Is(rt)) =
                self.rd().ref_type(&self.ar, t, p)
        {
            let referent = self.rd().dast.macro_written(m);
            if matches!(
                crate::components::types::extend_as(rt, component_type, &referent),
                ExtendAs::InputFromValue
            ) {
                return Err(Error::InputFromValue {
                    referent,
                    referent_type: rt.tag().into(),
                    component_type: component_type.tag().into(),
                });
            }
        }
        self.outlined_mut(t).elems[e.index()].extend = Some(p);
        Ok(Some(p))
    }

    /// The tag, as written, of the list or other collection reference `p`
    /// names whole, where `component_type` is one thing, which none can
    /// be made (LISTS-1.3, REFERENCES-2.2). None for any other.
    fn several_of(&self, t: TemplateId, p: RefId, component_type: ComponentType) -> Option<String> {
        let several = |ty: ComponentType| {
            ty.entry_row().is_some() || ty.lists_items() || ty.plays(Role::ItemList)
        };
        if several(component_type)
            || component_type.plays(Role::Group)
            || component_type.def().machinery == Some(crate::components::Machinery::Choice)
        {
            return None;
        }
        // Named whole, not an entry of it, one iteration or a range.
        let plan = &self.ar.refs[p.index()];
        if !plan.entries.is_empty() || !matches!(plan.steps.last(), Some(Step::Elem(_))) {
            return None;
        }
        // An index written names one entry (`$l[2]`), even where it reads
        // the whole list here because the list's entries are in error,
        // which is said at the list (#4735, #2989).
        if plan.node != NodeId::NONE && self.dast.macro_has_index(plan.node) {
            return None;
        }
        let (rt, at) = self.rd().ref_target(&self.ar, t, p).ok()?;
        let (rt_t, re) = at?;
        // Not a sampler, which picks one unless it says how many, nor a
        // part of a table or a spreadsheet.
        if component_type.table_part().is_some()
            || rt.is_some_and(|ty| {
                ty.table_part().is_some()
                    || crate::components::containers::spreadsheet::placement::is_place(ty)
                    || ty.def().attributes.iter().any(|d| d.name == "numToSelect")
            })
        {
            return None;
        }
        let source = self.source_node(rt_t, re);
        let written = (source != NodeId::NONE).then(|| self.dast.str(source));
        let list = written
            .and_then(ComponentType::from_tag)
            .is_some_and(crate::components::values::list::is_list);
        (list || rt.is_some_and(several))
            .then(|| written.or(rt.map(ComponentType::tag)))?
            // Not a part the core makes, which no author names.
            .filter(|tag| !tag.starts_with('_'))
            .map(|tag| format!("`<{tag}>`"))
    }

    /// Whether reference `p`, written `m`, names whole an answer's response
    /// that is a list (ANSWERS-1.2): a `<mathInput list>`'s, or that of a
    /// list the answer considers.
    fn response_is_a_list(&self, t: TemplateId, p: RefId, m: NodeId) -> bool {
        let d = self.dast;
        if !crate::compile::read::names_responses(d, m) || d.macro_has_index(m) {
            return false;
        }
        let rd = self.rd();
        let Some((rt, mut re)) = rd.static_target(&self.ar, t, p) else {
            return false;
        };
        // A copy's response is made from its source's.
        for _ in 0..16 {
            if rd.is_list_input(&self.ar, rt, re) {
                return true;
            }
            let input = (self.settled.answer_responses.iter())
                .filter(|((at, _), _)| *at == rt)
                .flat_map(|(_, made)| made)
                .find(|&&(_, r)| r == re);
            if let Some(&((hops, x), _)) = input {
                let of = rd.template_up(rt, hops);
                return rd.is_list_input(&self.ar, of, x);
            }
            let considered = (self.settled.value_responses.iter())
                .filter(|((at, _), _)| *at == rt)
                .flat_map(|(_, made)| made)
                .find(|&&(_, r)| r == re);
            if let Some(&(q, _)) = considered {
                return rd.names_a_list_value(&self.ar, rt, q);
            }
            let el = &self.outlined(rt).elems[re.index()];
            match el.extend.and_then(|q| rd.static_target(&self.ar, rt, q)) {
                Some((at, x)) if at == rt && x != re => re = x,
                _ => return false,
            }
        }
        false
    }

    /// The one component a sort or a shuffle reference `p` names whole
    /// holds, written as its only child among blank text; None for any
    /// other reference.
    fn sole_operand(&self, t: TemplateId, p: RefId) -> Option<ElemId> {
        let plan = &self.ar.refs[p.index()];
        if !plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return None;
        }
        let (rt_t, re) = self.rd().static_target(&self.ar, t, p)?;
        if plan.steps.last() != Some(&Step::Elem(re)) {
            return None;
        }
        let of = &self.outlined(rt_t).elems[re.index()];
        if !of.component_type.reads_literals_as_math() || !matches!(of.body, Body::Plain) {
            return None;
        }
        let x = self.rd().lone_elem(rt_t, &of.children)?;
        let el = &self.outlined(rt_t).elems[x.index()];
        (matches!(el.body, Body::Plain) && el.copy == Default::default()).then_some(x)
    }

    /// What a value `e` copied from an interface name of a conditional is
    /// made of: a conditional of its own, shown nowhere, that holds the
    /// case shown when the copy is made; `e` extends that name of it. None
    /// where reference `p`
    /// ends at no such name.
    fn held_case_copy(&mut self, t: TemplateId, e: ElemId, p: RefId) -> Result<Option<RefId>> {
        let plan = &self.ar.refs[p.index()];
        let Some(Step::Iface(cid, path)) = plan.steps.last().cloned() else {
            return Ok(None);
        };
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || !self.settled.choices[cid.index()].reactive
        {
            return Ok(None);
        }
        let mut of = self.ar.refs[p.index()].clone();
        of.steps.pop();
        let of = self.ar.push_ref(of);
        let (m, copy) = {
            let el = &self.outlined(t).elems[e.index()];
            (self.ar.refs[p.index()].node, el.copy)
        };
        let at = self.settled.choices[cid.index()].at;
        let ty = self.outlined(at.0).elems[at.1.index()].component_type;
        let scope = self.rd().child_scope(t, e);
        let x = self
            .push_elem(t, m, ty, StrId::NONE, scope)
            .expect("an element with no name is no duplicate");
        self.outlined_mut(t).elems[x.index()].copy = copy;
        self.work.to_plan.push((t, x));
        self.warn_case_of_no_pair(t, e, cid, &path, m);
        let held = self.hold_case(t, x, of).ok_or_else(|| {
            Error::Unsupported(
                "a copy of what a case holds, from where its path cannot name the <conditionalContent>"
                    .into(),
            )
        })?;
        // The component made in each case for what is made from it: made
        // again in those written again.
        if (self.settled.made_in_branches.one(cid)).is_some_and(|one| *path == [one]) {
            self.make_case_one(held, m, true);
        }
        self.hold_inner_cases(held, of, cid, &path, 0);
        let q = self.ar.push_ref(RefPlan::made(
            0,
            vec![Step::Elem(x), Step::Iface(held, path)],
            None,
            self.ar.refs[p.index()].display.clone(),
        ));
        self.ar.ref_mut(q).node = m;
        let el = &mut self.outlined_mut(t).elems[e.index()];
        el.copy = CopyKind::Extend;
        el.extend = Some(q);
        Ok(Some(q))
    }

    /// Conditional `held`, conditional `cid` written again holding the case
    /// shown when it was made (reference `of` names `cid`): where interface
    /// path `path` names a conditional in a case, the one written again
    /// there holds that conditional's case too, and so on down, as what a
    /// copy holds is what was shown when it was made (COPIES-1.1, #3840).
    fn hold_inner_cases(
        &mut self,
        held: ChoiceId,
        of: RefId,
        cid: ChoiceId,
        path: &[NameId],
        depth: u32,
    ) {
        let reactive =
            |s: &Self, b: TemplateId, x: ElemId| match s.outlined(b).elems[x.index()].body {
                Body::Choice(c) if s.settled.choices[c.index()].reactive => Some(c),
                _ => None,
            };
        let theirs = self.settled.choices[cid.index()].branches.clone();
        let ours = self.settled.choices[held.index()].branches.clone();
        if depth >= 8 || theirs.len() != ours.len() {
            return;
        }
        let plan = self.ar.refs[of.index()].clone();
        for (k, (&b, &ob)) in theirs.iter().zip(&ours).enumerate() {
            let (NameHit::One(x), NameHit::One(y)) =
                (self.rd().iface_hit(b, path), self.rd().iface_hit(ob, path))
            else {
                continue;
            };
            let (Some(ic), Some(oc)) = (reactive(self, b, x), reactive(self, ob, y)) else {
                continue;
            };
            // Case k of the one written, its conditional x, from where the
            // one written again is: a level down.
            let mut through = self.ar.plan_down(&plan, 1);
            through.steps.push(Step::Item(
                Collection::Picks,
                IndexPlan::constant(k as i64 + 1),
            ));
            through.steps.push(Step::InOption(b));
            through.steps.push(Step::Elem(x));
            let q = self.ar.push_ref(through);
            let def = &mut self.settled.choices[oc.index()];
            def.follows = Some(q);
            def.follow_held = true;
            self.hold_inner_cases(oc, q, ic, path, depth + 1);
        }
    }

    /// An info at a point or a vector `e` copied from what each case of
    /// conditional `cid` holds under `path`, where a case holds a math
    /// that is no pair: when that case is the one shown as it is made, it
    /// is missing, and stays so (COPIES-1.1, REFERENCES-2.2). Said where
    /// the copy is written whatever is shown, as an index that may name
    /// nothing is (#3949).
    fn warn_case_of_no_pair(
        &mut self,
        t: TemplateId,
        e: ElemId,
        cid: ChoiceId,
        path: &[NameId],
        m: NodeId,
    ) {
        let el = &self.outlined(t).elems[e.index()];
        let (node, ty) = (el.node, el.component_type);
        if node == NodeId::NONE
            || !matches!(
                ty.text_kind(),
                Some(crate::components::TextKind::Coords(..))
            )
        {
            return;
        }
        let rd = self.rd();
        let no_pair = rd
            .choice(cid)
            .branches
            .iter()
            .position(|&b| match rd.iface_hit(b, path) {
                NameHit::One(x) => {
                    matches!(
                        rd.elem(b, x).component_type.def().extend_value,
                        Some(crate::components::ExtendValue::Expr(_))
                    ) && rd.held_entries(&self.ar, b, x) != Some(2)
                }
                _ => false,
            });
        let Some(k) = no_pair else {
            return;
        };
        let written = self.dast.macro_written(m);
        let message = format!(
            "`${written}` names what a case holds, and case {} holds a math that is not written as a pair: a <{}> copied while it is shown has no coordinates, and is missing",
            k + 1,
            ty.tag()
        );
        self.ar.warn(node, "doenet-i0053", &message);
    }

    /// A `<group>` `e` made from the choice reference `p` names, of type
    /// `ty`, that holds content of its own: it stays a group, holding that
    /// choice shown again and then its content (COPIES-1.10), as
    /// `<group>$s more</group>` does. False for one with none, which is
    /// made that choice itself, unless it is a copy of a conditional.
    fn group_of_choice(&mut self, t: TemplateId, e: ElemId, p: RefId, ty: ComponentType) -> bool {
        let (node, copy) = {
            let el = &self.outlined(t).elems[e.index()];
            (el.node, el.copy)
        };
        let d = self.dast;
        // A copy of a conditional holds the case shown when it is made
        // (COPIES-1.1), so it is no conditional of its own.
        let held = copy.unlinked() && ty.choice_prop().is_some();
        if node == NodeId::NONE
            || !held
                && !d
                    .children(node)
                    .iter()
                    .any(|&c| d.kind(c) != NodeKind::Other && !self.rd().is_blank(c))
        {
            return false;
        }
        let Some(m) = ["extend", "copy", "copyWithState"]
            .iter()
            .find_map(|a| d.attr_peek(node, a))
            .and_then(|a| self.rd().single_macro(a))
        else {
            return false;
        };
        let scope = self.rd().child_scope(t, e);
        let x = self
            .push_elem(t, m, ty, StrId::NONE, scope)
            .expect("an element with no name is no duplicate");
        self.outlined_mut(t).elems[x.index()].copy = copy;
        self.outlined_mut(t).elems[e.index()]
            .children
            .insert(0, Child::Elem(x));
        self.work.to_plan.push((t, x));
        if held {
            self.hold_case(t, x, p);
        } else {
            let mut done = HashSet::default();
            self.rebuild_choice_extend(t, x, Some(p), &[], &mut done, 0);
        }
        true
    }

    /// Make element `x` the conditional reference `p` names, written again,
    /// that holds the case shown when it is made (COPIES-1.1). None where
    /// it can't be made: `x` is boxed.
    fn hold_case(&mut self, t: TemplateId, x: ElemId, p: RefId) -> Option<ChoiceId> {
        let mut done = HashSet::default();
        self.rebuild_choice_extend(t, x, Some(p), &[], &mut done, 0);
        let Body::Choice(cid) = self.outlined(t).elems[x.index()].body else {
            return None;
        };
        let def = &mut self.settled.choices[cid.index()];
        def.follows = Some(p);
        def.follow_held = true;
        // The lists its cases hold settle now, as the source's did.
        self.settle_lists();
        Some(cid)
    }

    /// An info at `node`, a tag made from what reference `m` names in
    /// conditional `choice`, where no case may be shown: it is missing
    /// while none is.
    fn warn_missing_without_case(&mut self, choice: ChoiceId, node: NodeId, m: NodeId) {
        // An `<else>`, or a case whose condition is written `true`, is
        // shown whenever no case before it is: never missing.
        let def = &self.settled.choices[choice.index()];
        if !def.reactive
            || def.conditions.iter().any(|c| {
                c.is_none_or(|a| {
                    self.rd()
                        .attr_text(a)
                        .is_some_and(|t| t.trim().eq_ignore_ascii_case("true"))
                })
            })
        {
            return;
        }
        let written = self.dast.macro_written(m);
        let tag = self.dast.str(node).to_string();
        self.ar.warn(
            node,
            "doenet-i0055",
            &format!(
                "`${written}` names what a case holds, and the `<conditionalContent>` has no `<else>`: while no case is shown, this `<{tag}>` is missing."
            ),
        );
    }

    /// An info at `node`, a tag made from what reference `m` names,
    /// conditional `choice`, where one of its cases holds nothing: it is
    /// missing while that one is shown (VALUES-1.7, #5009).
    fn warn_missing_in_an_empty_case(&mut self, choice: ChoiceId, node: NodeId, m: NodeId) {
        let branches = &self.settled.choices[choice.index()].branches;
        if !branches.iter().any(|&b| self.rd().shows_nothing(b)) {
            return;
        }
        let written = self.dast.macro_written(m);
        let tag = self.dast.str(node).to_string();
        self.ar.warn(
            node,
            "doenet-i0055",
            &format!(
                "`${written}` holds nothing in one of its cases: while that case is shown, this `<{tag}>` is missing."
            ),
        );
    }

    /// Whether choice `cid` stands in as the component of its case chosen
    /// ([`SourceReader::one_component_each_case`]).
    fn one_component_each_case(&self, cid: ChoiceId) -> bool {
        self.rd().one_component_each_case(cid)
    }

    /// Make each bare `$ref` child that names a container element of its
    /// own template (`$p` of a `<p>`, `$g` of a `<graph>`) a container
    /// copy of it, as `<p extend="$p"/>` is: an element of the referent's
    /// type, standing where the reference is, whose children are clones of
    /// the referent's. It has no name, so its clones are reached by no
    /// name, only by where they stand. A reference to a composite, which
    /// stands as its children (a repeat, a choice), stays a `$ref` child,
    /// and so does any other the build copies or refuses. A group is copied
    /// where its owner shows its children, and stays a `$ref` child where
    /// a value is read.
    pub(super) fn make_container_refs(&mut self) {
        let macros = std::mem::take(&mut self.work.macros);
        for (t, id) in macros {
            // A reference site stays a `$ref` child: one that names a
            // container is boxed (the build copies none), and nothing of
            // the document is made in its place.
            let site = self
                .outlined(t)
                .sites
                .iter()
                .any(|s| matches!(s.child, Child::Macro(k) if k == id));
            if site {
                self.work.macros.push((t, id));
                continue;
            }
            // A spreadsheet's whole range, row, column or grid written in
            // a spreadsheet: its cells, once the grids are made.
            if self.grid_ref(t, id) {
                self.grid_refs.push((t, id));
                self.work.macros.push((t, id));
                continue;
            }
            // A bare `$c` of a choice is whether it was submitted, never a
            // copy of it (REFERENCES-1.3); among an input's choices it adds
            // none, no child of it (choiceInput.choice-reference).
            if self.names_a_choice(t, id) {
                if !self.adds_no_choice(t, id) {
                    self.work.macros.push((t, id));
                }
                continue;
            }
            // A curve drawn in a graph its referent isn't a child of: an
            // extend of it there, so planning can sample it over that
            // graph (#4910).
            if let Some(e) = self.curve_ref(t, id) {
                self.replace_ref_child(t, id, e);
                continue;
            }
            match self.container_ref(t, id, false) {
                Some(e) => self.replace_ref_child(t, id, e),
                None => {
                    self.refuse_order_as_value(t, id);
                    self.work.macros.push((t, id));
                }
            }
        }
    }

    /// `$ref` child `id` of template `t`, written among a graph's children
    /// and naming whole an element that has samples (a function, a
    /// parabola) that isn't another child of that graph: an extend of it
    /// made there, as `<function extend="$f"/>` written there is. A
    /// `$ref` child aliases its referent's samples, taken over the
    /// referent's graph, or [-10, 10] outside one; the extend's are taken
    /// over the graph it is drawn in (function.graph, #4910).
    fn curve_ref(&mut self, t: TemplateId, id: RefChildId) -> Option<ElemId> {
        let RefChild {
            node: m,
            owner,
            has_index,
        } = self.outlined(t).ref_children[id.index()];
        let owner = owner?;
        if has_index
            || self.boxes.prior.contains(&m)
            || self.outlined(t).elems[owner.index()]
                .component_type
                .graph_bounds()
                .is_none()
        {
            return None;
        }
        let scope = self.rd().child_scope(t, owner);
        let n = self.ar.refs.len();
        let planned =
            Reader::new(self.dast, &self.settled).plan_ref_naming(&mut self.ar, t, scope, m);
        let target = planned.ok().and_then(|p| {
            let plan = &self.ar.refs[p.index()];
            if plan.prop.is_some()
                || !plan.entries.is_empty()
                || plan.names_nothing()
                || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
            {
                return None;
            }
            let (rt, r) = self.rd().static_target(&self.ar, t, p)?;
            let el = &self.outlined(rt).elems[r.index()];
            let ty = el.component_type;
            let sibling = rt == t
                && self.outlined(t).elems[owner.index()]
                    .children
                    .iter()
                    .any(|c| matches!(c, Child::Elem(k) if *k == r));
            (el.node != NodeId::NONE
                && !el.cloned
                && ty.prop_index("samples").is_some()
                && !sibling
                && !self.tables[rt.index()].is_box(r))
            .then_some((p, ty))
        });
        let Some((p, component_type)) = target else {
            self.ar.truncate_refs(n);
            return None;
        };
        let e = self
            .push_elem(t, NodeId::NONE, component_type, StrId::NONE, scope)
            .expect("an element with no name is no duplicate");
        self.outlined_mut(t).elems[e.index()].extend = Some(p);
        record_read(&mut self.work.reads, t, e, p);
        self.work.to_plan.push((t, e));
        Some(e)
    }

    /// The tag of the `<sort>` or `<shuffle>` of components reference `m`,
    /// read from `scope` of template `t`, names whole.
    fn order_named(&mut self, t: TemplateId, scope: ElemId, m: NodeId) -> Option<&'static str> {
        self.whole_target(t, scope, m)
            .filter(|&(rt, r)| self.shows_components_in_order(rt, r))
            .map(|(rt, r)| self.outlined(rt).elems[r.index()].component_type.tag())
    }

    /// Refuse `$ref` child `id` where it reads a `<sort>` or `<shuffle>` of
    /// components as a value, which those have none of: its entries are
    /// positions, no value of theirs (LISTS-2.5).
    fn refuse_order_as_value(&mut self, t: TemplateId, id: RefChildId) {
        let RefChild { node: m, owner, .. } = self.outlined(t).ref_children[id.index()];
        if self.boxes.prior.contains(&m) {
            return;
        }
        let scope = owner.map_or(ROOT_SCOPE, |e| self.rd().child_scope(t, e));
        if let Some(tag) = self.order_named(t, scope, m) {
            let error = Error::Unsupported(format!(
                "a <{tag}> of components read where a value is: they have none"
            ));
            self.boxes.fail(error, Some(m));
        }
    }

    /// Each bare `$ref` child that waited for the container copies it reads
    /// through, once they are made: a container it names is copied, as
    /// [`Self::make_container_refs`] copies one.
    pub(super) fn make_awaiting_container_refs(&mut self) {
        for (t, id) in std::mem::take(&mut self.awaiting_container_refs) {
            if !self.work.macros.contains(&(t, id)) {
                continue;
            }
            if self.names_a_choice(t, id) {
                if self.adds_no_choice(t, id) {
                    self.work.macros.retain(|&k| k != (t, id));
                }
                continue;
            }
            if let Some(e) = self.container_ref(t, id, true) {
                self.work.macros.retain(|&k| k != (t, id));
                self.replace_ref_child(t, id, e);
            }
        }
        self.expand_container_copies();
    }

    /// Make each bare `$d` that names the item of a repeat over a repeat
    /// whose iterations hold several components (a record, CHOICES-1.5),
    /// and each `$r[2].d` that names it from outside, a group copying the
    /// iteration it stands for (#3825), once the repeats' items are
    /// settled; then give the copies their clones. So is one that names
    /// an item that is content (`$r[2].v`, ADR 0144, #4732).
    pub(super) fn make_record_item_refs(&mut self) {
        if self.settled.records.is_empty()
            && !self.settled.choices.iter().any(|def| def.by_iteration)
        {
            return;
        }
        let macros = std::mem::take(&mut self.work.macros);
        // Copies queued for later stay queued: only this pass's are
        // expanded here.
        let queued = std::mem::take(&mut self.container_copies);
        for (t, id) in macros {
            let m = self.outlined(t).ref_children[id.index()].node;
            let written = self.dast.macro_written(m);
            let bare = if written.contains(['.', '[', '(']) {
                written.contains('.')
                    && !written.ends_with([']', ')'])
                    && self.names_record_from_outside(t, id)
            } else {
                self.settled.records.contains_key(&t)
            };
            match bare.then(|| self.container_ref(t, id, false)).flatten() {
                Some(e) => self.replace_ref_child(t, id, e),
                None => self.work.macros.push((t, id)),
            }
        }
        self.expand_container_copies();
        self.container_copies = queued;
    }

    /// Whether `$ref` child `id`, a path ending in a name, names a whole
    /// iteration, or an item that is content: only an item that is a record
    /// (`$r[2].d`) makes a name end at one.
    fn names_record_from_outside(&mut self, t: TemplateId, id: RefChildId) -> bool {
        let RefChild { node: m, owner, .. } = self.outlined(t).ref_children[id.index()];
        let scope = owner.map_or(ROOT_SCOPE, |e| self.rd().child_scope(t, e));
        let n = self.ar.refs.len();
        let whole = Reader::new(self.dast, &self.settled)
            .plan_ref_naming(&mut self.ar, t, scope, m)
            .is_ok_and(|p| {
                let plan = &self.ar.refs[p.index()];
                plan.prop.is_none() && matches!(plan.steps.last(), Some(Step::Iter(_)))
                    || self.item_named(t, p).is_some()
            });
        self.ar.truncate_refs(n);
        whole
    }

    /// Whether `$ref` child `id` is a bare reference to a choice.
    fn names_a_choice(&mut self, t: TemplateId, id: RefChildId) -> bool {
        let RefChild { node: m, owner, .. } = self.outlined(t).ref_children[id.index()];
        let scope = owner.map_or(ROOT_SCOPE, |e| self.rd().child_scope(t, e));
        let n = self.ar.refs.len();
        let named = Reader::new(self.dast, &self.settled).names_a_choice(&mut self.ar, t, scope, m);
        self.ar.truncate_refs(n);
        named
    }

    /// Drop `$ref` child `id`, a bare reference to a choice, from its
    /// owner's children where those are a choice input's; whether they are.
    fn adds_no_choice(&mut self, t: TemplateId, id: RefChildId) -> bool {
        let Some(o) = self.outlined(t).ref_children[id.index()].owner else {
            return false;
        };
        let el = &mut self.outlined_mut(t).elems[o.index()];
        let holds = crate::compile::ir::record::choice_of(&el.component_type.def().children);
        if holds.is_some() {
            let dropped = |c: &Child| matches!(c, Child::Macro(k) if *k == id);
            el.children.retain(|c| !dropped(c));
        }
        holds.is_some()
    }

    /// Whether `$ref` child `id` names a spreadsheet's cells, one or a whole
    /// range, row, column or grid, where a spreadsheet places what it holds.
    fn grid_ref(&self, t: TemplateId, id: RefChildId) -> bool {
        use crate::components::containers::spreadsheet::placement::{Part, Sheet, part_of};
        let RefChild { node: m, owner, .. } = self.outlined(t).ref_children[id.index()];
        let (els, d) = (&self.outlined(t).elems, self.dast);
        let sheet = |o: ElemId| Sheet::of(els[o.index()].component_type).is_some();
        // One place may be among the cells of a row, a column or a block.
        let mut at = owner;
        while let Some(o) = at
            && !sheet(o)
            && matches!(
                part_of(els[o.index()].component_type),
                Part::Row | Part::Column | Part::Block
            )
        {
            at = (0..els.len()).map(ElemId::from_index).find(|x| {
                let kids = &els[x.index()].children;
                kids.iter().any(|k| matches!(*k, Child::Elem(k) if k == o))
            });
        }
        at.is_some_and(sheet)
            && (at == owner && crate::compile::read::names_grid_cells(d, m)
                || crate::compile::read::names_grid_place(d, m))
    }

    /// Make each `$ref` child `grid_ref` found the `<cellBlock>`, `<row>`
    /// or `<column>` of the places it names (`copy_grid_lines`), or the
    /// `<cell>` that extends the one it names, once the grids are made. One that names no such places stays a `$ref` child,
    /// reported where it is planned.
    pub(super) fn make_grid_refs(&mut self) {
        use crate::components::containers::spreadsheet::placement::{Part, part_type};
        for (t, id) in std::mem::take(&mut self.grid_refs) {
            let RefChild { node: m, owner, .. } = self.outlined(t).ref_children[id.index()];
            let scope = owner.map_or(ROOT_SCOPE, |e| self.rd().child_scope(t, e));
            let n = self.ar.refs.len();
            self.ar.whole_grid = true;
            let p = Reader::new(self.dast, &self.settled).plan_ref(&mut self.ar, t, scope, m);
            self.ar.whole_grid = false;
            let Some((p, lines)) = p.ok().and_then(|p| {
                if self.names_place(t, p) {
                    return Some((p, None));
                }
                Some((p, Some(self.rd().grid_lines(&self.ar, t, p)?.ok()?)))
            }) else {
                self.ar.truncate_refs(n);
                continue;
            };
            let part = lines.as_ref().map_or(Part::Cell, |lines| lines.part);
            let Some(ty) = part_type(part) else {
                continue;
            };
            let e = self
                .push_elem(t, NodeId::NONE, ty, StrId::NONE, scope)
                .expect("an element with no name is no duplicate");
            self.replace_ref_child(t, id, e);
            self.work.macros.retain(|&k| k != (t, id));
            self.work.to_plan.push((t, e));
            let Some(lines) = lines else {
                self.outlined_mut(t).elems[e.index()].extend = Some(p);
                continue;
            };
            if let Err(error) = self.copy_grid_lines(t, e, p, lines) {
                self.boxes
                    .box_in_place(&self.settled.templates, &mut self.tables, t, e, error);
            }
        }
    }

    /// Whether reference `p` is to a place of a spreadsheet's grid: its text
    /// as written, or once its formula is computed.
    fn names_place(&self, t: TemplateId, p: RefId) -> bool {
        use crate::components::containers::spreadsheet::placement::{evaluated, is_place};
        let prop = self.ar.refs[p.index()].prop.map(|prop| (prop.of, prop.sel));
        matches!(self.rd().ref_target(&self.ar, t, p), Ok((Some(ty), _)) if is_place(ty))
            && (prop.is_none() || prop == evaluated())
    }

    /// Whether a reference to iteration `it` is a group copying it: one
    /// holding other than one component, or one with text beside it, or one
    /// that is a container with no value to read (a `<p>`) or a repeat, whose components it shows.
    /// Whether iteration template `it` holds one value and nothing beside
    /// it, which an index a value gives reads through (`$r[$n]` of a
    /// repeat of maths).
    fn holds_one_value(&self, it: TemplateId) -> bool {
        let mut held = self.outlined(it).children.iter().filter(|c| match c {
            Child::Text(s) => !self.dast.strings.get(*s).trim().is_empty(),
            _ => true,
        });
        let (Some(Child::Elem(x)), None) = (held.next(), held.next()) else {
            return false;
        };
        let el = &self.outlined(it).elems[x.index()];
        matches!(el.body, Body::Plain) && el.component_type.copyable()
    }

    fn copied_whole(&self, it: TemplateId) -> bool {
        let mut held = self.outlined(it).children.iter().filter_map(|c| match c {
            Child::Elem(x) => Some(&self.outlined(it).elems[x.index()]),
            _ => None,
        });
        let (Some(el), None) = (held.next(), held.next()) else {
            return true;
        };
        // Text or a reference beside it is shown too.
        let beside = self.outlined(it).children.iter().any(|c| match c {
            Child::Text(s) => !self.dast.strings.get(*s).trim().is_empty(),
            Child::Macro(_) => true,
            Child::Elem(_) => false,
        });
        if beside {
            return true;
        }
        let ty = el.component_type;
        matches!(el.body, Body::Repeat { .. })
            || (matches!(el.body, Body::Plain)
                && ty.container()
                && !ty.copyable()
                && ty.def().machinery.is_none())
    }

    /// Make reference `p` of template `t`, a literal index into a collect
    /// whose source says it gathers a container there (`$c[1]`, a `<p>`),
    /// name that container where it is written, so it is copied as one
    /// named by its own name is (REFERENCES-1.3, #5547). Any other
    /// reference is left as it is.
    fn name_gathered_container(&mut self, t: TemplateId, p: RefId) -> Result<()> {
        let plan = &self.ar.refs[p.index()];
        let [
            names @ ..,
            Step::Elem(c),
            Step::Item(Collection::Gathered, ip),
        ] = &plan.steps[..]
        else {
            return Ok(());
        };
        let Some(mut k) = ip.constant_value().and_then(|k| usize::try_from(k).ok()) else {
            return Ok(());
        };
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || !names.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return Ok(());
        }
        let (c, at) = (*c, self.rd().template_up(t, plan.hops));
        let rd = Reader::new(self.dast, &self.settled);
        let Some((mt, steps)) = rd.gathered_container(&mut self.ar, at, c, &mut k)? else {
            return Ok(());
        };
        let Some(hops) = self.rd().hops_to(t, mt) else {
            return Ok(());
        };
        let r = self.ar.ref_mut(p);
        (r.steps, r.hops) = (steps, hops);
        Ok(())
    }

    /// The paths, one template down from `t`, to the containers a collect
    /// gathers, in order, where reference `p` of template `t` names one by
    /// an index that isn't written (`$c[$n]`, a `<p>`, #5547); None where a
    /// build decides what it gathers.
    fn gathered_cases(&mut self, t: TemplateId, p: RefId) -> Option<Vec<RefPlan>> {
        let plan = self.ar.refs[p.index()].clone();
        let [
            names @ ..,
            Step::Elem(c),
            Step::Item(Collection::Gathered, ip),
        ] = &plan.steps[..]
        else {
            return None;
        };
        if ip.constant_value().is_some()
            || plan.prop.is_some()
            || !plan.entries.is_empty()
            || !names.iter().all(|s| matches!(s, Step::Elem(_)))
            // A position further out than the iteration it stands in.
            || (ip.terms.iter()).any(|term| {
                matches!(term, IndexTerm::Iter(1..) | IndexTerm::Holding(_))
            })
        {
            return None;
        }
        let at = self.rd().template_up(t, plan.hops);
        let mut cases = Vec::new();
        while cases.len() < MAX_INDEXED_ITERATIONS {
            let mut left = cases.len() + 1;
            let rd = Reader::new(self.dast, &self.settled);
            let found = rd.gathered_container(&mut self.ar, at, *c, &mut left);
            let Some((mt, steps)) = found.ok()? else {
                return (left > 0 && !cases.is_empty()).then_some(cases);
            };
            let hops = self.rd().hops_to(t, mt)?;
            let mut through = self.ar.plan_down(&plan, 1);
            (through.steps, through.hops) = (steps, hops + 1);
            cases.push(through);
        }
        None
    }

    /// The container copy made for `$ref` child `id`, if it names a
    /// container element of its template.
    fn container_ref(&mut self, t: TemplateId, id: RefChildId, late: bool) -> Option<ElemId> {
        let RefChild {
            node: m,
            owner,
            has_index,
        } = self.outlined(t).ref_children[id.index()];
        if self.boxes.prior.contains(&m) {
            return None;
        }
        let scope = owner.map_or(ROOT_SCOPE, |e| self.rd().child_scope(t, e));
        let n = self.ar.refs.len();
        // Planned to find what it names, recording no error: one that
        // names nothing is planned again once the repeats' items are
        // typed, and reported then if it still names nothing.
        self.ar.case_copy = true;
        let planned =
            Reader::new(self.dast, &self.settled).plan_ref_naming(&mut self.ar, t, scope, m);
        self.ar.case_copy = false;
        let named = planned.and_then(|p| {
            let p = self.item_named(t, p).unwrap_or(p);
            match self.name_gathered_container(t, p) {
                Err(waits @ Error::AwaitsClones { .. }) => Err(waits),
                _ => Ok(p),
            }
        });
        let p = match named {
            Ok(p) => Some(p),
            // One that reads through a container copy (`$m2.cc.w` of a
            // copied module) waits for its clones.
            Err(Error::AwaitsClones { .. }) if !late => {
                self.awaiting_container_refs.push((t, id));
                self.unnamed_refs.push((t, scope, m));
                None
            }
            Err(_) => {
                if !late {
                    self.unnamed_refs.push((t, scope, m));
                }
                None
            }
        };
        let target = p.and_then(|p| {
            let shuffled = self.names_an_item_shuffled(t, p);
            let gathered = self.gathered_cases(t, p).is_some();
            let plan = &self.ar.refs[p.index()];
            // An index into collections every case declares: read in each
            // case (ADR 0143, decision 3).
            let iface_index = plan.entries.len() == 1
                && matches!(plan.steps.last(), Some(Step::Iface(c, path))
                    if self.rd().iface_indexable(*c, path));
            if (!plan.entries.is_empty() && !iface_index) || plan.names_nothing() {
                return None;
            }
            // An iteration of a repeat holding other than one component,
            // by a literal index (`$r[1]`, #4586), where its owner shows
            // its children: a group copying the iteration, as `<group
            // extend="$r[1]"/>` does (REFERENCES-1.10). One component is
            // read as that component.
            if let Some(it) = self.one_iteration(t, p)
                && self.iteration_in_fixed_range(t, p)
                && owner.is_none_or(|o| {
                    let ty = self.outlined(t).elems[o.index()].component_type;
                    ty.container() || ty.plays(Role::Root)
                })
                && self.copied_whole(it)
            {
                return Some((p, Role::Group.ty()));
            }
            // One by an index a value gives (`$r[$n]`) into iterations
            // that hold other than one value, which a value is read
            // through: a group copying the iteration it names, as `<group
            // extend="$r[$n]"/>` does (#3811, #3794).
            if let [.., Step::Iter(ip)] = &plan.steps[..]
                && ip.is_dynamic()
                && plan.prop.is_none()
                && owner.is_none_or(|o| {
                    let ty = self.outlined(t).elems[o.index()].component_type;
                    ty.container() || ty.plays(Role::Root)
                })
                && let Some((st, x)) = self.repeat_iterated(t, p)
                && let Body::Repeat { template: it } = self.outlined(st).elems[x.index()].body
                && !self.holds_one_value(it)
                // A sequence is read as by its name (`$r[$n].s`).
                && !(self.rd().one_elem(it))
                    .is_some_and(|y| self.outlined(it).elems[y.index()].component_type.is_sequence())
                && self.rd().iterations_at_load(st, x).is_some()
            {
                return Some((p, Role::Group.ty()));
            }
            // So is a container a collect gathers, by an index that isn't
            // written (`$c[$n]`, #5547).
            if owner.is_none_or(|o| {
                let ty = self.outlined(t).elems[o.index()].component_type;
                ty.container() || ty.plays(Role::Root)
            }) && gathered
            {
                return Some((p, Role::Group.ty()));
            }
            // An item of a shuffle of components: a group copying
            // the one its order gives there, as `<group extend="$sh[1]"/>`
            // does.
            if owner.is_none_or(|o| {
                let ty = self.outlined(t).elems[o.index()].component_type;
                ty.container() || ty.plays(Role::Root)
            }) && shuffled
            {
                return Some((p, Role::Group.ty()));
            }
            // An index that names one element statically (`$l[1]` of a
            // list of components, #3163) is a copy of it; any other is
            // read where it resolves.
            // So is one into an iteration by a literal index (`$r[1].g`),
            // read through its path (REFERENCES-1.3).
            let through_iteration = has_index
                && plan.steps.iter().any(|s| matches!(s, Step::Iter(_)))
                && matches!(plan.steps.last(), Some(Step::Elem(_) | Step::Iface(..)))
                && plan.steps.iter().enumerate().all(|(k, s)| match s {
                    Step::Elem(_) => true,
                    Step::Iter(ip) => ip.constant_value().is_some(),
                    // A name in a conditional there (`$r[1].cc.w`).
                    Step::Iface(..) => k + 1 == plan.steps.len(),
                    _ => false,
                });
            // So is a name in a pick of a select by a literal index
            // (`$s[1].g`, #5627), read through the pick.
            let pick_iface = matches!(&plan.steps[..],
                [.., Step::Item(Collection::Picks, ip), Step::Iface(c, path)]
                    if ip.constant_value().is_some()
                        && !path.is_empty()
                        && !self.settled.choices[c.index()].reactive);
            if has_index
                && !through_iteration
                && !iface_index
                && !pick_iface
                && !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
            {
                return None;
            }
            // One outside the branches it is written in (a `$g` in a
            // case) is reached through its path, as a written container
            // copy's is.
            if plan.prop.is_some() {
                return None;
            }
            // So is one outside the repeat it is written in (a `$g` in
            // an iteration), copied in each (REFERENCES-1.3).
            let mut b = t;
            for _ in 0..plan.hops {
                let (pt, pe) = self.outlined(b).parent?;
                if !matches!(
                    self.outlined(pt).elems[pe.index()].body,
                    Body::Choice(_) | Body::Repeat { .. }
                ) {
                    return None;
                }
                b = pt;
            }
            // An interface name of a conditional each case of which names
            // a container, or a conditional (`$cc.g`, #3840): a group
            // copying it case by case, where its owner shows its children.
            // One naming a sequence of a count the DoenetML fixes, a value
            // read through the interface, is one while no case may be
            // shown: one blank then, not one for each entry (CHOICES-1.5).
            let cases = self.rd().iface_cases(&self.ar, p);
            let of_sequence = cases.is_none();
            let cases = cases.or_else(|| {
                let found = self.rd().iface_cases_of(&self.ar, p, true)?;
                self.blank_for_a_sequence(&found).then_some(found)
            });
            if let Some((cid, xs)) = cases {
                let shown = owner.is_none_or(|o| {
                    let ty = self.outlined(t).elems[o.index()].component_type;
                    ty.container() || ty.plays(Role::Root)
                });
                let def = &self.settled.choices[cid.index()];
                let path = match self.ar.refs[p.index()].steps.last() {
                    Some(Step::Iface(_, path)) => path.clone(),
                    _ => return None,
                };
                let collections = self.rd().iface_collection(cid, &path).is_some();
                // Of types that differ, a property's (`$cc.value`, #4514).
                let values = def
                    .branches
                    .iter()
                    .zip(&xs)
                    .all(|(&b, &x)| self.rd().reads_a_branch_prop(b, x));
                let all = of_sequence
                    || collections
                    || values
                    || def.branches.iter().zip(&xs).all(|(&b, &x)| {
                        let el = &self.outlined(b).elems[x.index()];
                        let ty = el.component_type;
                        match el.body {
                            Body::Choice(c) => self.settled.choices[c.index()].reactive,
                            _ => {
                                ty.container()
                                    && !ty.copyable()
                                    && ty.def().machinery.is_none()
                                    && !self.tables[b.index()].is_box(x)
                            }
                        }
                    });
                return (shown && all).then_some((p, Role::Group.ty()));
            }
            // An interface name of a select every option of which names a
            // container of one type (`$s.g`, a graph): a copy of it, as
            // `<graph extend="$s.g"/>` is, its pick read where the copy is
            // (CHOICES-1.5, #5627).
            if let Some(Step::Iface(cid, path)) = self.ar.refs[p.index()].steps.last()
                && !path.is_empty()
                && !self.settled.choices[cid.index()].reactive
            {
                let (cid, path) = (*cid, path.clone());
                let shown = owner.is_none_or(|o| {
                    let ty = self.outlined(t).elems[o.index()].component_type;
                    ty.container() || ty.plays(Role::Root)
                });
                let ty = self.rd().iface_join(cid, &path)?;
                let whole = ty.container()
                    && !ty.copyable()
                    && ty.def().machinery.is_none()
                    && ty.structure_kind().is_none();
                return (shown && (whole || self.groups_of_more(cid, &path)))
                    .then_some((p, Role::Group.ty()));
            }
            let (rt, r) = if through_iteration {
                match self.rd().ref_target(&self.ar, t, p) {
                    Ok((Some(_), Some(at))) => at,
                    // A copy itself, its clones made before this one's
                    // (#5513).
                    Err(Error::AwaitsClones { template, elem })
                        if self.ar.refs[p.index()].steps.last()
                            == Some(&Step::Elem(ElemId::new(elem))) =>
                    {
                        (TemplateId::new(template), ElemId::new(elem))
                    }
                    _ => return None,
                }
            } else {
                self.rd().static_target(&self.ar, t, p)?
            };
            let el = &self.outlined(rt).elems[r.index()];
            let ty = el.component_type;
            // A `<group>` written where its owner shows its children is
            // copied as a container is, its body being its children
            // (REFERENCES-1.3): it shows what the group shows. Where a
            // value is read, it stays a `$ref` child, a group of one
            // standing in as its component (ADR 0076 §5).
            let group_shown = matches!(el.body, Body::Plain)
                && owner.is_none_or(|o| {
                    let ty = self.outlined(t).elems[o.index()].component_type;
                    // The document shows its children too (REFERENCES-1.2),
                    // and some take what a group holds.
                    ty.container() || ty.plays(Role::Root) || ty.takes_from_groups()
                })
                || owner.is_some_and(|o| {
                    // A sort or a shuffle of components moves a group of
                    // several whole, a copy of it (LISTS-2.5, #3163).
                    self.orders_groups_copied(t, o) && self.rd().kept_whole(rt, r)
                });
            // One that holds the owner's own component alone, as a point's
            // label naming the group the point is in, stands for that
            // component here too: a copy would hold itself (NAMES-1.3,
            // #5517).
            let group_shown = group_shown
                && !(rt == t
                    && owner.is_some_and(|o| {
                        self.rd().one_held(rt, r).is_some_and(|k| {
                            std::iter::successors(Some(o), |x| {
                                let up = self.outlined(t).elems[x.index()].name_scope;
                                (up != ROOT_SCOPE).then_some(up)
                            })
                            .any(|x| x == k)
                                && !self.outlined(t).elems[k.index()].component_type.container()
                        })
                    }));
            // So is a `<sort>` or `<shuffle>` of components (LISTS-2.5),
            // whose children are those it shows.
            let ordered = group_shown && self.shows_components_in_order(rt, r);
            ((el.node != NodeId::NONE || el.cloned)
                && (ty.container() && !ty.copyable() || ordered)
                && (ty.structure_kind().is_none() || group_shown)
                && ty.def().machinery.is_none()
                && !self.tables[rt.index()].is_box(r))
            .then_some((p, ty))
        });
        let Some((p, component_type)) = target else {
            self.ar.truncate_refs(n);
            return None;
        };
        let e = self
            .push_elem(t, NodeId::NONE, component_type, StrId::NONE, scope)
            .expect("an element with no name is no duplicate");
        // One of a select's interface name is planned as an extend written
        // with nothing of its own is (#5627): no clone of one element.
        let iface = match self.ar.refs[p.index()].steps.last() {
            Some(Step::Iface(cid, _)) => Some(self.settled.choices[cid.index()].reactive),
            _ => None,
        };
        let of_select = iface == Some(false);
        if iface == Some(true) {
            self.case_refs.insert((t, e), id);
        }
        {
            let el = &mut self.outlined_mut(t).elems[e.index()];
            el.extend = Some(p);
            el.cloned = !of_select;
            el.clones_pending = true;
        }
        // One in an iteration a reader's count may leave out (`$r[2].q`).
        if (self.ar.refs[p.index()].steps.iter())
            .any(|s| matches!(s, Step::Iter(ip) if ip.constant_value().is_some()))
        {
            let rd = Reader::new(self.dast, &self.settled);
            rd.info_index_from_input(&mut self.ar, t, scope, p, m);
        }
        record_read(&mut self.work.reads, t, e, p);
        self.work.to_plan.push((t, e));
        self.ref_copies.insert((t, e));
        self.container_copies.push((t, e));
        Some(e)
    }

    /// Give `e`, a `<cellBlock>`, `<row>` or `<column>` extending a
    /// spreadsheet's whole range, row, column or grid (`p`, ending at the
    /// grid), its places as children: a `<cell>` extending each, in a
    /// `<row>` for each line of a block. The copy then extends nothing:
    /// it is planned from its own record and places what it holds, so it
    /// follows the places, and what is typed into it lands on them (ADR
    /// 0134). A row takes one line, a column one place a line.
    fn copy_grid_lines(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        lines: crate::compile::read::GridLines,
    ) -> Result<()> {
        use crate::components::containers::spreadsheet::placement::{
            Part, evaluated, part_of, part_type,
        };
        let own = part_of(self.outlined(t).elems[e.index()].component_type);
        let fits = match own {
            Part::Block => true,
            Part::Row => lines.lines.len() == 1,
            Part::Column => lines.lines.iter().all(|l| l.len() == 1),
            _ => false,
        };
        if !fits {
            return Err(Error::Unsupported(format!(
                "'${}': a <{}> of a spreadsheet's places that don't make one",
                self.ar.ref_display(self.dast, p),
                self.outlined(t).elems[e.index()].component_type.tag(),
            )));
        }
        let (cell_ty, row_ty) = (
            part_type(Part::Cell).expect("a cell"),
            part_type(Part::Row).expect("a row"),
        );
        let item = ElemId::from_index(0);
        // A row or column an index names (#3367): that index in its places.
        let at = lines.at.clone();
        let part = lines.part;
        // Read once its formula is computed (`$s.evaluatedRow1`, #2970).
        let prop = evaluated()
            .filter(|_| lines.evaluated)
            .map(|(of, sel)| RefProp::of(of, sel));
        let cell = |this: &mut Self, (r, c): (i64, i64)| -> ElemId {
            let mut plan = this.ar.refs[p.index()].clone();
            let (row, col) = match (&at, part) {
                (Some(ix), Part::Row) => (ix.clone(), IndexPlan::constant(c)),
                (Some(ix), _) => (IndexPlan::constant(r), ix.clone()),
                (None, _) => (IndexPlan::constant(r), IndexPlan::constant(c)),
            };
            if at.is_some() {
                plan.steps.pop();
            }
            plan.steps.extend([
                Step::Iter(row),
                Step::Elem(item),
                Step::Iter(col),
                Step::Elem(item),
            ]);
            plan.prop = prop;
            let cp = this.ar.push_ref(plan);
            let x = this.add_synthetic(t, cell_ty, StrId::NONE);
            this.outlined_mut(t).elems[x.index()].extend = Some(cp);
            this.work.to_plan.push((t, x));
            x
        };
        let mut made = Vec::new();
        for line in lines.lines {
            let cells: Vec<ElemId> = line.into_iter().map(|rc| cell(self, rc)).collect();
            if own == Part::Block {
                let row = self.add_synthetic(t, row_ty, StrId::NONE);
                self.outlined_mut(t).elems[row.index()].children =
                    cells.into_iter().map(Child::Elem).collect();
                self.work.to_plan.push((t, row));
                made.push(row);
            } else {
                made.extend(cells);
            }
        }
        let el = &mut self.outlined_mut(t).elems[e.index()];
        el.children.splice(0..0, made.into_iter().map(Child::Elem));
        el.extend = None;
        Ok(())
    }

    /// Put element `e` where `$ref` child `id` stands among its owner's
    /// children.
    pub(super) fn replace_ref_child(&mut self, t: TemplateId, id: RefChildId, e: ElemId) {
        let RefChild { node, owner, .. } = self.outlined(t).ref_children[id.index()];
        if self.settled.uncounted.nodes.contains(&node) {
            self.settled.uncounted_refs.insert((t, e));
        }
        let children = match owner {
            Some(o) => &mut self.outlined_mut(t).elems[o.index()].children,
            None => &mut self.outlined_mut(t).children,
        };
        for ch in children.iter_mut() {
            if matches!(*ch, Child::Macro(k) if k == id) {
                *ch = Child::Elem(e);
            }
        }
        // A reference site, in no element's children, is the copy now.
        for site in &mut self.outlined_mut(t).sites {
            if matches!(site.child, Child::Macro(k) if k == id) {
                site.child = Child::Elem(e);
            }
        }
    }

    /// Whether element `e` of template `t` is a `<sort>` or `<shuffle>` of
    /// components (LISTS-2.5), or a copy of one.
    /// Whether `e` of template `t` shows components in order, a group
    /// copy among them whose clones are not made yet counted as the group
    /// it copies (LISTS-2.5, #3163).
    fn orders_groups_copied(&self, t: TemplateId, e: ElemId) -> bool {
        let el = &self.outlined(t).elems[e.index()];
        if !el.component_type.orders_by_draw() {
            return false;
        }
        if self.shows_components_in_order(t, e) {
            return true;
        }
        if el.children.is_empty() {
            return false;
        }
        let rd = self.rd();
        el.children.iter().all(|c| match *c {
            Child::Elem(k) => {
                let kid = &self.outlined(t).elems[k.index()];
                rd.kept_whole(t, k)
                    || kid.clones_pending
                        && kid.component_type.plays(Role::Group)
                        && kid.extend.is_some_and(|p| {
                            rd.static_target(&self.ar, t, p)
                                .is_some_and(|(rt, r)| rd.kept_whole(rt, r))
                        })
            }
            // Another reference among them is decided in its turn.
            Child::Macro(_) => true,
            Child::Text(_) => false,
        })
    }

    fn shows_components_in_order(&self, t: TemplateId, e: ElemId) -> bool {
        self.rd().orders_components(t, e).is_some()
            || self.ref_copies.contains(&(t, e))
                && self.outlined(t).elems[e.index()]
                    .component_type
                    .resolve_prop("componentOrder")
                    .is_some()
    }

    /// Each `<substitute>` with no `type`, written to extend or copy one of
    /// text, is one of text too: the type is its referent's (COPIES-1.1).
    /// One extending another such copy is found once that is.
    pub(super) fn type_copies_of_substitutes(&mut self) {
        let d = self.dast;
        let (math, text) = ComponentType::substitutes();
        let mut waiting = Vec::new();
        for (ti, tpl) in self.settled.templates.iter().enumerate() {
            for (ei, el) in tpl.elems.iter().enumerate() {
                if el.component_type == math
                    && el.node != NodeId::NONE
                    && d.kind(el.node) == NodeKind::Element
                    && (d.attr_peek(el.node, "type").is_none()
                        || d.copy_kind(el.node) == Some(CopyKind::Extend))
                    && let Some(a) = d.attr_peek(el.node, "extend")
                    && let Some(m) = self.rd().single_macro(a)
                {
                    let (t, e) = (TemplateId::from_index(ti), ElemId::from_index(ei));
                    waiting.push((t, e, el.name_scope, m));
                }
            }
        }
        loop {
            let before = waiting.len();
            waiting.retain(|&(t, e, scope, m)| {
                let of_text = self.whole_target(t, scope, m).is_some_and(|(rt, r)| {
                    self.outlined(rt).elems[r.index()].component_type == text
                });
                if of_text {
                    let el = &mut self.outlined_mut(t).elems[e.index()];
                    el.component_type = text;
                    el.planned_as = text;
                }
                !of_text
            });
            if waiting.is_empty() || waiting.len() == before {
                break;
            }
        }
        self.retype_copies_of_substitutes();
    }

    /// Each `<substitute>` with no content that copies one of the other
    /// `type`: its source's DoenetML read as its own type (COPIES-1.8,
    /// #4754). Where the source is itself a copy or an extend, or holds
    /// elements, or sits in another template, the copy stays refused.
    fn retype_copies_of_substitutes(&mut self) {
        let d = self.dast;
        let (math, text) = ComponentType::substitutes();
        let is_one = |ty: ComponentType| ty == math || ty == text;
        let mut found = Vec::new();
        for (ti, tpl) in self.settled.templates.iter().enumerate() {
            for (ei, el) in tpl.elems.iter().enumerate() {
                if !is_one(el.component_type)
                    || el.node == NodeId::NONE
                    || el.cloned
                    || !el.copy.unlinked()
                    || !d.children(el.node).is_empty()
                {
                    continue;
                }
                if let Some(m) = d
                    .attr_peek(el.node, "extend")
                    .and_then(|a| self.rd().single_macro(a))
                {
                    let (t, e) = (TemplateId::from_index(ti), ElemId::from_index(ei));
                    found.push((t, e, el.name_scope, m));
                }
            }
        }
        for (t, e, scope, m) in found {
            let Some((rt, r)) = self.whole_target(t, scope, m) else {
                continue;
            };
            let of = &self.outlined(rt).elems[r.index()];
            let ty = self.outlined(t).elems[e.index()].component_type;
            if rt != t
                || !is_one(of.component_type)
                || of.component_type == ty
                || of.node == NodeId::NONE
                || of.cloned
                || d.extend_attr_count(of.node) > 0
                || (d.children(of.node).iter()).any(|&c| d.kind(c) == NodeKind::Element)
            {
                continue;
            }
            // Read here, its `copy` is no attribute left over.
            d.attr(self.outlined(t).elems[e.index()].node, "extend");
            self.settled.retyped_copies.insert((t, e), r);
            self.expanded.insert((t, e));
        }
    }

    /// Each `<sequence>` written to extend or copy another, the two of one
    /// `type`: where either's count follows a value (`<sequence copy="$s"
    /// step="2"/>`), both are counted when the document is built, so the
    /// parameters one takes from the other are read as they are there.
    pub(super) fn type_copies_of_sequences(&mut self) {
        let d = self.dast;
        let mut copies = Vec::new();
        for (ti, tpl) in self.settled.templates.iter().enumerate() {
            for (ei, el) in tpl.elems.iter().enumerate() {
                if el.component_type.is_sequence()
                    && el.node != NodeId::NONE
                    && d.kind(el.node) == NodeKind::Element
                    && let Some(a) = d.attr_peek(el.node, "extend")
                    && let Some(m) = self.rd().single_macro(a)
                {
                    let (t, e) = (TemplateId::from_index(ti), ElemId::from_index(ei));
                    copies.push(((t, e), el.name_scope, m));
                }
            }
        }
        let mut pairs = Vec::new();
        for (copy, scope, m) in copies {
            if let Some(of) = self.sequence_held(copy.0, scope, m)
                && self.elem_type(of).is_sequence()
            {
                pairs.push([copy, of]);
            }
        }
        // Until nothing changes: one a copy counts so is copied by others.
        // Each round settles one more, so there are no more rounds than
        // pairs.
        for _ in 0..pairs.len() {
            let mut changed = false;
            for &[copy, of] in &pairs {
                let live = [copy, of].map(|x| self.elem_type(x).counts_sequence_when_built());
                if !live[0] && !live[1] {
                    continue;
                }
                let Some(kind) = self.kind_of_sequence(of, &pairs) else {
                    continue;
                };
                if self.written_kind(copy).is_some_and(|own| own != kind) {
                    continue;
                }
                let ty = ComponentType::sequence_counted_when_built(kind);
                // One of maths with a `to` or no `length` is not counted so.
                if kind == SeqKind::Math && !live[1] && !self.has_length_alone(of) {
                    continue;
                }
                changed |= self.count_when_built(of, ty) | self.count_when_built(copy, ty);
            }
            if !changed {
                break;
            }
        }
    }

    fn elem_type(&self, (t, e): (TemplateId, ElemId)) -> ComponentType {
        self.outlined(t).elems[e.index()].component_type
    }

    /// The `type` written on sequence `(t, e)`.
    fn written_kind(&self, (t, e): (TemplateId, ElemId)) -> Option<SeqKind> {
        let node = self.outlined(t).elems[e.index()].node;
        let written = (node != NodeId::NONE)
            .then(|| self.dast.attr_peek(node, "type"))
            .flatten()?;
        Some(SeqKind::of(self.rd().attr_text(written).as_deref()))
    }

    /// What sequence `x` is of: its `type`, or that of the one it copies,
    /// among `pairs`. None in a circle of copies.
    fn kind_of_sequence(
        &self,
        mut x: (TemplateId, ElemId),
        pairs: &[[(TemplateId, ElemId); 2]],
    ) -> Option<SeqKind> {
        for _ in 0..=pairs.len() {
            if let Some(kind) = self.written_kind(x) {
                return Some(kind);
            }
            match pairs.iter().find(|[copy, _]| *copy == x) {
                Some(&[_, of]) => x = of,
                None => return Some(SeqKind::Number),
            }
        }
        None
    }

    fn has_length_alone(&self, (t, e): (TemplateId, ElemId)) -> bool {
        let node = self.outlined(t).elems[e.index()].node;
        node != NodeId::NONE
            && self.dast.attr_peek(node, "length").is_some()
            && self.dast.attr_peek(node, "to").is_none()
    }

    /// Makes sequence `(t, e)` one of type `ty`, counted when the document
    /// is built; whether it was not.
    fn count_when_built(&mut self, (t, e): (TemplateId, ElemId), ty: ComponentType) -> bool {
        let el = &mut self.outlined_mut(t).elems[e.index()];
        if el.component_type == ty {
            return false;
        }
        el.component_type = ty;
        el.planned_as = ty;
        let Body::Repeat { template } = el.body else {
            self.clone_item_body(t, e)
                .expect("a sequence's item is one component");
            return true;
        };
        let item = ty.def().item.expect("a sequence has items").ty;
        let it = &mut self.outlined_mut(template).elems[0];
        it.component_type = item;
        it.planned_as = item;
        true
    }

    /// The element reference `m`, read from `scope` of template `t`, stands
    /// for whole, in an iteration too: what a wrapper or an iteration of one
    /// holds (LISTS-2.4, REPEATS-1.2).
    fn sequence_held(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<(TemplateId, ElemId)> {
        let n = self.ar.refs.len();
        let p = Reader::new(self.dast, &self.settled)
            .plan_ref_naming(&mut self.ar, t, scope, m)
            .ok();
        let of = p.and_then(|p| {
            let (rd, plan) = (self.rd(), &self.ar.refs[p.index()]);
            if plan.prop.is_some() || !plan.entries.is_empty() {
                return None;
            }
            let (_, at) = rd.ref_target(&self.ar, t, p).ok()?;
            let (mut rt, mut x) = at?;
            if let Some(Step::Iter(_)) = plan.steps.last() {
                let Body::Repeat { template } = self.outlined(rt).elems[x.index()].body else {
                    return None;
                };
                (rt, x) = (template, rd.one_elem(template)?);
            }
            while let Some(k) = rd.one_held(rt, x) {
                x = k;
            }
            Some((rt, x))
        });
        self.ar.truncate_refs(n);
        of
    }

    /// The element reference `m`, read from `scope` of template `t`, names
    /// whole, by a path the document fixes.
    pub(super) fn whole_target(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
    ) -> Option<(TemplateId, ElemId)> {
        let n = self.ar.refs.len();
        let of = Reader::new(self.dast, &self.settled)
            .plan_ref_naming(&mut self.ar, t, scope, m)
            .ok()
            .filter(|p| {
                let plan = &self.ar.refs[p.index()];
                plan.prop.is_none() && plan.entries.is_empty()
            })
            .and_then(|p| self.rd().static_target(&self.ar, t, p));
        self.ar.truncate_refs(n);
        of
    }

    /// Each `<sort>` or `<shuffle>` written to extend or copy one of
    /// components (LISTS-2.5): a container's copy, its children clones of
    /// those the other shows. Run once `$ref` children are among those
    /// ([`Self::add_ordered_refs`]); one extending another such copy is
    /// found once that is.
    pub(super) fn find_copies_of_orders(&mut self) {
        let d = self.dast;
        let mut orders = self
            .settled
            .templates
            .iter()
            .enumerate()
            .flat_map(|(ti, tpl)| {
                (0..tpl.elems.len())
                    .map(move |ei| (TemplateId::from_index(ti), ElemId::from_index(ei)))
            });
        if !orders.any(|(t, e)| self.rd().orders_components(t, e).is_some()) {
            return;
        }
        let mut waiting = Vec::new();
        for (ti, tpl) in self.settled.templates.iter().enumerate() {
            for (ei, el) in tpl.elems.iter().enumerate() {
                if el.node != NodeId::NONE
                    && !el.cloned
                    && d.kind(el.node) == NodeKind::Element
                    && let Some(a) = d.attr_peek(el.node, "extend")
                    && el.component_type.resolve_prop("componentOrder").is_some()
                    && let Some(m) = self.rd().single_macro(a)
                {
                    let (t, e) = (TemplateId::from_index(ti), ElemId::from_index(ei));
                    waiting.push((t, e, el.name_scope, m));
                }
            }
        }
        loop {
            let before = waiting.len();
            waiting.retain(|&(t, e, scope, m)| {
                let target = self.whole_target(t, scope, m);
                let copies = target.is_some_and(|(rt, r)| {
                    (rt, r) != (t, e) && self.shows_components_in_order(rt, r)
                });
                if copies {
                    self.ref_copies.insert((t, e));
                    self.container_copies.push((t, e));
                    self.outlined_mut(t).elems[e.index()].clones_pending = true;
                }
                !copies
            });
            if waiting.is_empty() || waiting.len() == before {
                break;
            }
        }
    }

    /// Each unlinked copy of a value written with components in it (`<list
    /// copy="$l"/>` of a list holding a `<math>`, a `<number>` of a formula
    /// around one): a container's copy, its children clones of the
    /// source's, which are its own (COPIES-1.1, #4438). Whether one names
    /// nothing made yet (`copy="$h.P"` of a `P` in a copied graph `h`), to
    /// find once the copies found are made.
    pub(super) fn find_copies_of_values(&mut self) -> bool {
        let d = self.dast;
        let mut found = Vec::new();
        for (ti, tpl) in self.settled.templates.iter().enumerate() {
            for (ei, el) in tpl.elems.iter().enumerate() {
                if el.node == NodeId::NONE
                    || el.cloned
                    || !el.copy.unlinked()
                    || el.clones_pending
                    || self
                        .ref_copies
                        .contains(&(TemplateId::from_index(ti), ElemId::from_index(ei)))
                    || d.kind(el.node) != NodeKind::Element
                    || el.component_type.container()
                    || !matches!(el.body, Body::Plain)
                {
                    continue;
                }
                // An answer's parts are planned by it, from what its award
                // copies; content a copy writes replaces its source's.
                if !el.component_type.is_input()
                    && !el.component_type.def().flags.owned
                    && el.children.is_empty()
                    && let Some(a) = d.attr_peek(el.node, "extend")
                    && let Some(m) = self.rd().single_macro(a)
                {
                    let (t, e) = (TemplateId::from_index(ti), ElemId::from_index(ei));
                    found.push((t, e, el.name_scope, m));
                }
            }
        }
        if found.is_empty() {
            return false;
        }
        let whole = self.lists_written_whole();
        let mut waits = false;
        for (t, e, scope, m) in found {
            let Some((rt, r)) = self.whole_target(t, scope, m) else {
                waits = true;
                continue;
            };
            if (rt, r) == (t, e) {
                continue;
            }
            self.copy_value(&whole, (t, e), (rt, r), 0);
        }
        waits
    }

    /// Each extend of a value or a drawn component every case of a
    /// conditional, or option of a select, declares, of its own type, that writes more than how it
    /// is drawn (`<line extend="$cc.l" through="(4,-2)"/>`, #5776): a
    /// container's copy, made case by case, each an extend of that case's
    /// component with what is written.
    /// One of such an extend (`<point extend="$Q" y="1"/>`) is one too, found
    /// once that is made. Whether any was found.
    pub(super) fn find_extends_in_cases(&mut self) -> bool {
        let d = self.dast;
        let mut found = Vec::new();
        for (ti, tpl) in self.settled.templates.iter().enumerate() {
            for (ei, el) in tpl.elems.iter().enumerate() {
                let ty = el.component_type;
                let at = (TemplateId::from_index(ti), ElemId::from_index(ei));
                if el.node == NodeId::NONE
                    || el.cloned
                    // Found before, whatever came of it.
                    || self.settled.case_extends.contains(&at)
                    || el.extend.is_some()
                    || el.copy.unlinked()
                    || el.clones_pending
                    || d.kind(el.node) != NodeKind::Element
                    || ty.container()
                    || !ty.copyable()
                    || !matches!(el.body, Body::Plain)
                    || !el.children.is_empty()
                    // Made from its own tag alone (`doenet-e0071`), or
                    // sharing what it records (`doenet-e0083`).
                    || ty.def().static_count.is_some()
                    || ty.def().machinery.is_some()
                {
                    continue;
                }
                let drawn = |name: &str| {
                    ty.prop_defs().iter().any(|p| {
                        matches!(
                            p.from,
                            crate::components::PropFrom::Display
                                | crate::components::PropFrom::Style
                        ) && p.name.eq_ignore_ascii_case(name)
                    })
                };
                if d.attrs(el.node).all(|a| {
                    let name = d.attr_name(a);
                    name == "name" || crate::dast::is_extend_attr(name) || drawn(name)
                }) {
                    continue;
                }
                if let Some(a) = d.attr_peek(el.node, "extend")
                    && let Some(m) = self.rd().single_macro(a)
                {
                    found.push((at.0, at.1, el.name_scope, m));
                }
            }
        }
        let mut any = false;
        loop {
            let left = found.len();
            found.retain(|&(t, e, scope, m)| {
                let of_cases = self.names_each_case(t, e, scope, m);
                if of_cases {
                    self.settled.case_extends.insert((t, e));
                    self.container_copies.push((t, e));
                    self.outlined_mut(t).elems[e.index()].clones_pending = true;
                    any = true;
                }
                !of_cases
            });
            if found.len() == left {
                return any;
            }
        }
    }

    /// Whether reference `m` of element `e`, read from `scope`, names what
    /// every case of a conditional or option of a select declares as a
    /// component of `e`'s type, or an extend made of one
    /// ([`Self::find_extends_in_cases`]).
    fn names_each_case(&mut self, t: TemplateId, e: ElemId, scope: ElemId, m: NodeId) -> bool {
        let ty = self.outlined(t).elems[e.index()].component_type;
        // A list of a live length reads the entries of the one shown.
        if ty.live_len().is_some() {
            return false;
        }
        if let Some(at) = self.whole_target(t, scope, m)
            && self.settled.case_extends.contains(&at)
        {
            let el = &self.outlined(at.0).elems[at.1.index()];
            return match &el.body {
                Body::Choice(cid) => {
                    (self.settled.choices[cid.index()].branches.iter()).all(|&b| {
                        let x = self.rd().one_elem(b);
                        x.is_some_and(|x| self.outlined(b).elems[x.index()].component_type == ty)
                    })
                }
                _ => el.component_type == ty,
            };
        }
        let n = self.ar.refs.len();
        let cases = Reader::new(self.dast, &self.settled)
            .plan_ref_naming(&mut self.ar, t, scope, m)
            .ok()
            .and_then(|p| {
                let cases = self.rd().iface_cases_of(&self.ar, p, true);
                cases.or_else(|| {
                    let (st, x, _, xs) = self.named_in_each_option(p, true)?;
                    match self.outlined(st).elems[x.index()].body {
                        Body::Choice(cid) => Some((cid, xs)),
                        _ => None,
                    }
                })
            });
        self.ar.truncate_refs(n);
        cases.is_some_and(|(cid, xs)| {
            (self.settled.choices[cid.index()].branches.iter())
                .zip(&xs)
                .all(|(&b, &x)| {
                    let el = &self.outlined(b).elems[x.index()];
                    el.component_type == ty && matches!(el.body, Body::Plain)
                })
        })
    }

    /// Make `at`, a copy of value `of`, or a bare extend of one that is
    /// copied, a container's copy, where `of` holds components
    /// ([`Self::find_copies_of_values`]): whether it is one.
    fn copy_value(
        &mut self,
        whole: &[(TemplateId, ElemId)],
        at @ (t, e): (TemplateId, ElemId),
        of @ (rt, r): (TemplateId, ElemId),
        depth: usize,
    ) -> bool {
        let (own, source) = (
            &self.outlined(t).elems[e.index()],
            &self.outlined(rt).elems[r.index()],
        );
        if own.clones_pending {
            return true;
        }
        if own.planned_as != source.planned_as || !matches!(source.body, Body::Plain) || depth > 16
        {
            return false;
        }
        // One holding a child in error (`<math><bogus/></math>`) is in error
        // too: its copy is a blank, which reports nothing more
        // (DIAGNOSTICS-2.4), not a second box of the child.
        let refused = (source.children.iter()).any(|c| {
            matches!(c, Child::Elem(x)
                if self.outlined(rt).elems[x.index()].component_type
                    .plays(crate::components::Role::Refused))
        });
        if refused {
            return false;
        }
        let holds = (source.children.iter()).any(|c| matches!(c, Child::Elem(_)));
        // An extend of one shows its source's: the copy's are clones of
        // clones, through it.
        let through = || {
            let d = self.dast;
            let node = Some(source.node).filter(|&n| n != NodeId::NONE)?;
            let a = d.attr_peek(node, "extend").filter(|_| !source.cloned)?;
            Some((source.name_scope, self.rd().single_macro(a)?))
        };
        let copies = match through() {
            _ if source.clones_pending => true,
            Some((scope, m)) if !holds => (self.whole_target(rt, scope, m))
                .filter(|&x| x != of)
                .is_some_and(|x| self.copy_value(whole, of, x, depth + 1)),
            // One whose whole content is one list written as a whole,
            // itself or its copy, is that list, its count its own to
            // keep (`settle_held_copy`).
            _ => {
                holds
                    && self
                        .one_list_in(rt, r)
                        .is_none_or(|x| !whole.contains(&(rt, x)) && !whole.contains(&at))
            }
        };
        if copies {
            self.ref_copies.insert(at);
            self.container_copies.push(at);
            self.outlined_mut(t).elems[e.index()].clones_pending = true;
        }
        copies
    }

    /// The one list that is the whole content of `e`, through any that hold
    /// one again.
    fn one_list_in(&self, t: TemplateId, e: ElemId) -> Option<ElemId> {
        let list = crate::components::values::list::holds_sources;
        let el = &self.outlined(t).elems[e.index()];
        match el.children[..] {
            [Child::Elem(x)]
                if list(el.component_type)
                    && list(self.outlined(t).elems[x.index()].component_type) =>
            {
                Some(self.one_list_in(t, x).unwrap_or(x))
            }
            _ => None,
        }
    }

    /// Whether `e` is a container copy (`<graph extend="$g"/>`), which
    /// outlining gives its clones.
    pub(super) fn is_container_copy(&self, t: TemplateId, e: ElemId) -> bool {
        if self.ref_copies.contains(&(t, e))
            || self.awaiting_extends.contains(&(t, e))
            || (self.settled.case_extends.contains(&(t, e))
                && self.outlined(t).elems[e.index()].node != NodeId::NONE)
        {
            return true;
        }
        let el = &self.outlined(t).elems[e.index()];
        el.node != NodeId::NONE
            && !el.cloned
            && (el.component_type.container()
                || self.answer_copy_with_content(el.node)
                || self.choice_input_copy(el.node)
                || self.value_copy_by_index(el.node))
            && self.dast.attr_peek(el.node, "extend").is_some()
    }

    /// Whether `node` is a copy (`copy`, `copyWithState`) of a value by an
    /// index, which writes content of its own (`<text
    /// copy="$r[$n]">!</text>`): [`Self::value_by_index`] says whether its
    /// index is one a value gives.
    ///
    /// So is a bare extend, no name or other attribute, of a list that
    /// counts its own entries (`<sequence extend="$r[$n]"/>`): its count
    /// is the iterations' own, so it is a blank only as a case of its own.
    fn value_copy_by_index(&self, node: NodeId) -> bool {
        let d = self.dast;
        if node == NodeId::NONE
            || d.kind(node) != NodeKind::Element
            || !d.attr_peek(node, "extend").is_some_and(|a| {
                self.rd()
                    .single_macro(a)
                    .is_some_and(|m| d.macro_has_index(m))
            })
        {
            return false;
        }
        let content = d.children(node).iter().any(|&n| match d.kind(n) {
            NodeKind::Element | NodeKind::Macro => true,
            NodeKind::Text => !d.str(n).trim().is_empty(),
            NodeKind::Other => false,
        });
        // One that writes an attribute changes the list, which an extend
        // can't (REFERENCES-1.9).
        let counted = ComponentType::from_tag(d.str(node))
            .is_some_and(|ty| ty.def().static_count.is_some())
            && d.attrs(node).len() == 1;
        (content && d.copy_kind(node).is_some_and(|k| k.unlinked())) || (!content && counted)
    }

    /// Whether `node` is a choice input's copy (`copy`, `copyWithState`):
    /// an input of its own, holding its referent's choices, cloned, and
    /// then any written in it (COPIES-1.10, #4426). An extend shows its
    /// referent's own.
    fn choice_input_copy(&self, node: NodeId) -> bool {
        let d = self.dast;
        node != NodeId::NONE
            && d.kind(node) == NodeKind::Element
            && ComponentType::from_tag(d.str(node)).is_some_and(crate::components::is_choice_input)
            && d.copy_kind(node).is_some_and(|k| k.unlinked())
    }

    /// Whether `node` is an `<answer>` copy (`copy`, `copyWithState`)
    /// that writes children of its own, or an attribute deciding how it
    /// grades: an answer of its own, made of its referent's children, cloned,
    /// and then its own (ADR 0056).
    pub(super) fn answer_copy_with_content(&self, node: NodeId) -> bool {
        node != NodeId::NONE && self.dast.is_answer_copied_apart(node)
    }
}

/// An item of a list of components in a case, as an index names it.
enum Listed {
    /// What this repeat or select of several makes at this index into it.
    Made(ElemId, IndexPlan),
    /// One written, or none past the last, of this type.
    Is(Option<ElemId>, ComponentType),
}

/// Outlining, a read that needs clones: run again once the container copy it
/// reached has its clones.
impl Outlining<'_> {
    /// Run `f`, which reads what outlining made through references: when it
    /// reaches a container copy whose clones are not made yet
    /// ([`Error::AwaitsClones`]), make them, and run it again from the start.
    pub(super) fn with_clones<T>(
        &mut self,
        mut f: impl FnMut(&mut Self) -> Result<T>,
    ) -> Result<T> {
        loop {
            let n = self.ar.refs.len();
            match f(self) {
                Err(Error::AwaitsClones { template, elem }) => {
                    // What the attempt planned is planned again.
                    self.ar.truncate_refs(n);
                    let (t, e) = (TemplateId::new(template), ElemId::new(elem));
                    self.expand_container_copy(t, e)?;
                    // It waits for the grids, and so does what reads it.
                    if !self.grids_made && self.grid_copies.contains(&(t, e)) {
                        return Err(Error::NoGridYet(self.rd().elem_label(t, e)));
                    }
                }
                r => return r,
            }
        }
    }
}

/// Whether types `a` and `b` hold their points as one list of the same
/// names (a rectangle's and a polygon's `vertices`).
fn same_points(a: ComponentType, b: ComponentType) -> bool {
    match (&a.def().list, &b.def().list) {
        (Some(x), Some(y)) => x.names == y.names && x.item == y.item,
        _ => false,
    }
}

/// Whether a component of type `ty` is one number, math, text or boolean.
fn is_one_value(ty: ComponentType) -> bool {
    matches!(
        crate::components::PropType::Is(ty).value_kind(),
        Some(ValueKind::Number | ValueKind::Math | ValueKind::Text | ValueKind::Boolean)
    )
}

/// Whether `ty` is `<answer>`.
fn is_answer(ty: ComponentType) -> bool {
    ty.def().machinery == Some(Machinery::Answer)
}

#[cfg(test)]
mod tests {
    use crate::compile::*;
    use crate::testing::dast::{document, el, mac};

    /// Template and element of the element named `name`.
    fn find(compiled: &Compiled, name: &str) -> (TemplateId, ElemId) {
        for (ti, tpl) in compiled.plans.templates.iter().enumerate() {
            for (ei, e) in tpl.elems.iter().enumerate() {
                if e.name != StrId::NONE && compiled.dast.strings.get(e.name).trim() == name {
                    return (TemplateId::from_index(ti), ElemId::from_index(ei));
                }
            }
        }
        panic!("no element named {name}");
    }

    /// Every `extend` is planned when outlining; a copy of a point is a
    /// copy, while a point extending a prop aliases it.
    #[test]
    fn outlining_plans_every_extend_and_planning_decides_the_copy() {
        let dast = document([
            el("point").name("P").attr("x", "1").attr("y", "2"),
            el("point").name("Q").attr("extend", mac("P")),
            el("circle").name("c"),
            el("point").name("R").attr("extend", mac("c.center")),
        ]);
        let compiled = crate::testing::compile(&dast).unwrap();
        for (name, copy) in [("Q", true), ("R", false)] {
            let (t, e) = find(&compiled, name);
            let tpl = &compiled.plans.templates[t.index()];
            assert!(tpl.elems[e.index()].extend.is_some(), "{name}");
            assert_eq!(tpl.plan(e).extend.is_some(), copy, "{name}");
        }
    }
}
