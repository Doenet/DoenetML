//! Choices finished when sealing: every choice's branch interface, which
//! reads every branch's plans.

use super::Seal;
use crate::compile::*;

/// Sealing, choices: every choice's branch interface, which reads every
/// branch's plans.
impl Seal<'_> {
    /// Every choice's `used`: the interface names reference plans step
    /// into, in the order the plans first name them, and where each is.
    pub(super) fn gather_used_names(&mut self) {
        // A boxed element's attributes are still read, so its references
        // stay in the plans though nothing of it is built: they use nothing.
        let boxed = self.boxed_holders();
        for (ri, r) in self.ar.refs.iter().enumerate() {
            let evaluated = self.ar.evaluated_refs.contains(&RefId::from_index(ri));
            if r.node != NodeId::NONE
                && r.steps.iter().any(|s| matches!(s, Step::Iface(..)))
                && boxed.contains(&self.holder(r.node).1)
            {
                continue;
            }
            for (k, step) in r.steps.iter().enumerate() {
                if let Step::Iface(cid, id) = step {
                    let text = self.names.path_text(id);
                    let def = &mut self.choice_seals[cid.index()];
                    if let std::collections::hash_map::Entry::Vacant(v) =
                        def.used_at.entry(id.clone())
                    {
                        v.insert(IfaceIdx::from_index(def.used.len()));
                        def.used.push(text.clone());
                    }
                    // A prop of it (`$cc.ans.justSubmitted`) reads the
                    // stand-in's port, not the whole (#3840).
                    // So does an evaluation of the function it is.
                    let a_prop = k + 1 == r.steps.len() && (r.prop.is_some() || evaluated);
                    if !a_prop
                        && !matches!(r.steps.get(k + 1), Some(Step::Item(Collection::Picks, _)))
                    {
                        def.read_whole.insert(text);
                    }
                }
            }
        }
    }

    /// The branch interface of every choice, once every element is planned
    /// (a tuple-valued `<math>` only becomes a point when planned), then the
    /// check that every interface name a reference uses is in it.
    pub(super) fn finish_choices(&mut self) -> std::result::Result<(), Failure> {
        for cid in 0..self.choices.len() {
            let def = &self.choices[cid];
            // A boxed choice has no branches to read.
            if self.view(def.at.0).is_box(def.at.1) {
                continue;
            }
            // A conditional content without an else has an implicit empty
            // branch: a name every case declares is the missing value while
            // it is active (CHOICES-1.5).
            let empty_branch = def.reactive && def.conditions.last().is_some_and(|c| c.is_some());
            let mut iface = HashMap::default();
            // Names whose branches' collections hold items of types that
            // join at nothing: their props are read, never them whole.
            let mut items_differ: HashSet<String> = HashSet::default();
            if !def.branches.is_empty() {
                let b0 = def.branches[0];
                let first = self.view(b0);
                // The names visible from the first branch's root that name
                // one element each.
                for (e0, el) in first.rows().enumerate() {
                    if el.name == StrId::NONE {
                        continue;
                    }
                    let name = self.dast.strings.get(el.name).trim();
                    if !matches!(self.names.at(b0, ROOT_SCOPE, name), NameHit::One(e) if e == ElemId::from_index(e0))
                    {
                        continue;
                    }
                    // Of one type in every branch: the type they join at,
                    // a number beside a math a math (CHOICES-1.5, ADR 0076
                    // §5).
                    let per_branch: Option<Vec<ElemId>> = def
                        .branches
                        .iter()
                        .map(|&b| match self.names.at(b, ROOT_SCOPE, name) {
                            NameHit::One(x) => Some(self.stands_for(b, x).1),
                            _ => self.through_held_choice(b, name),
                        })
                        .collect();
                    // A group that stands for no one component (a group of
                    // two) joins nothing of another type (CHOICES-1.5).
                    let joined = per_branch.as_ref().and_then(|elems| {
                        let types: Vec<ComponentType> = def
                            .branches
                            .iter()
                            .zip(elems)
                            .map(|(&b, &x)| self.stand_type(b, x))
                            .collect();
                        if types.iter().all(|&ty| ty == types[0]) {
                            return Some(types[0]);
                        }
                        if !types.iter().any(|ty| ty.plays(Role::Group))
                            && let Some(ty) = crate::components::types::join(&types)
                        {
                            return Some(ty);
                        }
                        // Collections, whatever their tags (ADR 0143).
                        self.collections_join(&def.branches, elems)
                            .map(|(ty, _)| ty)
                    });
                    if let (Some(per_branch), Some(ty)) = (per_branch, joined) {
                        if matches!(
                            self.collections_join(&def.branches, &per_branch),
                            Some((_, false))
                        ) {
                            items_differ.insert(name.to_string());
                        }
                        iface.insert(name.to_string(), (ty, per_branch));
                    }
                }
                // A path a reference uses (`$cc.h.P`): the element it names
                // in each branch, all of one type.
                #[allow(
                    clippy::iter_over_hash_type,
                    reason = "each inserts its own path's entry"
                )]
                for path in self.choice_seals[cid].used_at.keys() {
                    // The empty path: each case's one element, of the type
                    // theirs join at (an extend of the choice, ADR 0076 §5).
                    if path.is_empty() {
                        // With no else, it is the missing value while no
                        // case is shown (#3668, #4457).
                        let per_branch: Option<Vec<ElemId>> = def
                            .branches
                            .iter()
                            .map(|&b| {
                                let mut comps =
                                    self.templates[b.index()].children.iter().filter(|c| {
                                        !matches!(c, Child::Text(_)) && !self.uncounted(b, c)
                                    });
                                match (comps.next(), comps.next()) {
                                    // A group of one is its component
                                    // (LISTS-2.4).
                                    (Some(&Child::Elem(x)), None) => Some(self.group_one(b, x)),
                                    _ => None,
                                }
                            })
                            .collect();
                        let joined = per_branch.as_ref().and_then(|elems| {
                            // A conditional or a select of one pick there
                            // is what it shows (CHOICES-1.8, #3015).
                            let types: Vec<ComponentType> = def
                                .branches
                                .iter()
                                .zip(elems)
                                .map(|(&b, &x)| self.stand_type(b, x))
                                .collect();
                            crate::components::types::join(&types)
                        });
                        if let (Some(per_branch), Some(ty)) = (per_branch, joined) {
                            iface.insert(String::new(), (ty, per_branch));
                        }
                        continue;
                    }
                    // One name none of whose branches' roots see it in
                    // the first: through an unnamed choice in a branch
                    // (#3840), joined as above.
                    if let [id] = path[..] {
                        let name = self.names.path_text(&[id]);
                        if iface.contains_key(&name) {
                            continue;
                        }
                        let per_branch: Option<Vec<ElemId>> = def
                            .branches
                            .iter()
                            .map(|&b| match self.names.at(b, ROOT_SCOPE, &name) {
                                NameHit::One(x) => Some(self.stands_for(b, x).1),
                                _ => self.through_held_choice(b, &name),
                            })
                            .collect();
                        let joined = per_branch.as_ref().and_then(|elems| {
                            let types: Vec<ComponentType> = def
                                .branches
                                .iter()
                                .zip(elems)
                                .map(|(&b, &x)| self.stand_type(b, x))
                                .collect();
                            if types.iter().all(|&ty| ty == types[0]) {
                                return Some(types[0]);
                            }
                            if !types.iter().any(|ty| ty.plays(Role::Group))
                                && let Some(ty) = crate::components::types::join(&types)
                            {
                                return Some(ty);
                            }
                            // Collections, whatever their tags (ADR 0143).
                            self.collections_join(&def.branches, elems)
                                .map(|(ty, _)| ty)
                        });
                        if let (Some(per_branch), Some(ty)) = (per_branch, joined) {
                            if matches!(
                                self.collections_join(&def.branches, &per_branch),
                                Some((_, false))
                            ) {
                                items_differ.insert(name.clone());
                            }
                            iface.insert(name, (ty, per_branch));
                        }
                        continue;
                    }
                    if path.len() < 2 {
                        continue;
                    }
                    let mut component_type = None;
                    let per_branch: Option<Vec<ElemId>> = def
                        .branches
                        .iter()
                        .map(|&b| match self.names.at_path(b, path) {
                            // A select of one pick there is what it shows,
                            // as for one name above (#3840).
                            NameHit::One(x) => {
                                let ty = match self.view(b).row(x).body {
                                    Body::Choice(_) => self.stand_type(b, x),
                                    _ => self.view(b).row(x).component_type,
                                };
                                (*component_type.get_or_insert(ty) == ty).then_some(x)
                            }
                            // A select of one pick, or a conditional, each
                            // of whose branches holds the last name as its
                            // one component (`$ok.s.cc`, #3894): a member
                            // standing for them.
                            // Only where it stands for one type (its own
                            // type when its components differ).
                            _ => self.through_named_choice(b, path).and_then(|y| {
                                let (sb, sy) = self.stands_for(b, y);
                                let ty = self.stand_type(sb, sy);
                                (ty != self.view(b).row(y).component_type
                                    && *component_type.get_or_insert(ty) == ty)
                                    .then_some(y)
                            }),
                        })
                        .collect();
                    if let (Some(per_branch), Some(ty)) = (per_branch, component_type) {
                        iface.insert(self.names.path_text(path), (ty, per_branch));
                    }
                }
            }
            let mut failure = None;
            for name in &self.choice_seals[cid].used {
                // A name that names a component in error in a branch:
                // that error is the one cause, and a reference reading it
                // reports nothing more and shows a blank (DIAGNOSTICS-2.4,
                // #4671).
                if let Some((mark, node)) = self.boxed_in_a_branch(ChoiceId::from_index(cid), name)
                {
                    return Err(Failure {
                        error: Error::BoxedReferent(self.written(mark)),
                        node: Some(node),
                    });
                }
                // Read whole or by index by a reference not boxed yet: the
                // error, at that reference; a prop is read in every branch.
                let whole_ref = items_differ
                    .contains(name)
                    .then(|| {
                        self.reference_reading_whole(ChoiceId::from_index(cid), name)
                            .or_else(|| {
                                self.reference_reading_items(ChoiceId::from_index(cid), name)
                            })
                    })
                    .flatten();
                let entry = if whole_ref.is_some() {
                    None
                } else {
                    iface.get(name)
                };
                match entry {
                    // A select of one option: its element is the same in
                    // every pick, read through the pick, never a stand-in
                    // (#3901).
                    Some((component_type, _))
                        if (!component_type.copyable()
                            || component_type.symbolic()
                            // An action stood in for is not the action a
                            // branch holds.
                            || component_type.def().flags.warns_when_dropped)
                            // What only waits on it is linked to each
                            // branch's (actions.md, #3163).
                            && !self.only_waited_on(ChoiceId::from_index(cid), name)
                            && self.choice_seals[cid].read_whole.contains(name)
                            && !(!def.reactive && def.branches.len() == 1) =>
                    {
                        let error = Error::Unsupported(format!(
                            "a <{}> in a branch interface ('{name}')",
                            component_type.tag()
                        ));
                        // At the reference that reads it, when one is
                        // written: the choice shows what it shows.
                        if let Some((_, node)) =
                            self.reference_reading_items(ChoiceId::from_index(cid), name)
                        {
                            return Err(Failure {
                                error,
                                node: Some(node),
                            });
                        }
                        failure = Some(error);
                        break;
                    }
                    // Lists of different lengths read whole or by index: a
                    // stand-in has one member's slots, so another would show
                    // blanks past its end, the wrong count or entry. Refused at
                    // the reference, the choice shown as it is, until the
                    // stand-in follows the live length (ADR 0143).
                    Some((component_type, elems))
                        if self.lists_differ(
                            &def.branches,
                            *component_type,
                            elems,
                            // One that can't be given a live length stays
                            // as it is.
                            def.may_show_none()
                                && !self.in_a_group_named(&def.branches, elems, name)
                                && !self.lists_to_cap(&def.branches, elems).is_empty(),
                        ) && let Some(node) =
                            self.reads_a_list(ChoiceId::from_index(cid), name) =>
                    {
                        return Err(Failure {
                            error: Error::BranchListsDiffer {
                                name: name.clone(),
                                // Points a conditional shows are read as a
                                // live list by a name alone.
                                cap: match name.is_empty() && component_type.lists_points() {
                                    true => Default::default(),
                                    false => self.lists_to_cap(&def.branches, elems),
                                },
                            },
                            node: Some(node),
                        });
                    }
                    Some(_) => {}
                    None => {
                        let error = self.not_in_interface(
                            ChoiceId::from_index(cid),
                            name,
                            empty_branch
                                && name.is_empty()
                                && self.choice_seals[cid].read_whole.contains(name),
                        );
                        // At a reference that uses the name, when one is
                        // written: the error is the reference's, and the
                        // choice shows what it shows (CHOICES-1.5,
                        // DIAGNOSTICS-2.4).
                        if let Some((mark, node)) = whole_ref.or_else(|| {
                            (!empty_branch)
                                .then(|| self.reference_using(ChoiceId::from_index(cid), name))
                                .flatten()
                        }) {
                            let error = match error {
                                Error::NotInInterface {
                                    choice,
                                    name,
                                    reason,
                                    types_differ: true,
                                    mut args,
                                } => {
                                    let written = self.written(mark);
                                    if !args.is_empty() {
                                        args.push(("reference", written.clone()));
                                    }
                                    Error::NameTypeChangesWithBranch {
                                        written: written.into(),
                                        choice,
                                        name,
                                        reason: reason.into(),
                                        mark,
                                        args,
                                    }
                                }
                                Error::NotInInterface {
                                    choice,
                                    name,
                                    reason,
                                    mut args,
                                    ..
                                } => {
                                    let written = self.written(mark);
                                    if !args.is_empty() {
                                        args.push(("reference", written.clone()));
                                    }
                                    Error::NameMissingInBranch {
                                        written: written.into(),
                                        choice,
                                        name,
                                        reason: reason.into(),
                                        mark,
                                        args,
                                    }
                                }
                                other => other,
                            };
                            return Err(Failure {
                                error,
                                node: Some(node),
                            });
                        }
                        failure = Some(error);
                        break;
                    }
                }
            }
            if let Some(error) = failure {
                // Reported on the choice element.
                let (t, e) = self.choices[cid].at;
                let node = self.view(t).row(e).node;
                return Err(Failure {
                    error,
                    node: (node != NodeId::NONE).then_some(node),
                });
            }
            // A prop of a collection entry that some branch's collection
            // lacks (ADR 0143, decision 3): the every-branch error at the
            // reference, never the prop of whichever member has it.
            if let Some(failure) = self.collection_prop_missing(ChoiceId::from_index(cid), &iface) {
                return Err(failure);
            }
            self.choice_seals[cid].iface = iface;
        }
        Ok(())
    }

    /// The element of template `t` that element `x` stands for in a
    /// branch interface (LISTS-2.4): a `<group>` holding one component
    /// stands for it, through any number of such groups.
    fn stands_for(&self, t: TemplateId, mut x: ElemId) -> (TemplateId, ElemId) {
        loop {
            let row = self.view(t).row(x);
            if !(row.component_type.plays(Role::Group) && matches!(row.body, Body::Plain)) {
                return (t, x);
            }
            let mut one = None;
            for c in &self.templates[t.index()].elems[x.index()].children {
                match *c {
                    Child::Text(s) if self.dast.strings.get(s).trim().is_empty() => {}
                    ref c if self.uncounted(t, c) => {}
                    Child::Elem(y) if self.view(t).row(y).node == NodeId::NONE => {}
                    Child::Elem(y) if one.is_none() => one = Some(y),
                    _ => return (t, x),
                }
            }
            match one {
                Some(y) => x = y,
                None => return (t, x),
            }
        }
    }

    /// Element `x` of template `t`, or where it is a plain group of one
    /// component (a clone included), that component, through any number
    /// of them.
    fn group_one(&self, t: TemplateId, mut x: ElemId) -> ElemId {
        for _ in 0..16 {
            let row = self.view(t).row(x);
            if !(row.component_type.plays(Role::Group) && matches!(row.body, Body::Plain)) {
                break;
            }
            let mut comps = self.templates[t.index()].elems[x.index()]
                .children
                .iter()
                .filter(|c| match c {
                    Child::Text(s) => !self.dast.strings.get(*s).trim().is_empty(),
                    c => !self.uncounted(t, c),
                });
            match (comps.next(), comps.next()) {
                (Some(&Child::Elem(y)), None) => x = y,
                _ => break,
            }
        }
        x
    }

    /// Whether child `c` in template `t` isn't counted among a wrapper's
    /// components (LISTS-2.4): a setup, and [`Settled::uncounted`].
    pub(super) fn uncounted(&self, t: TemplateId, c: &Child) -> bool {
        let node = match c {
            Child::Text(_) => return false,
            Child::Elem(x) if self.view(t).row(*x).component_type.is_aside() => return true,
            Child::Elem(x) if self.settled.uncounted_refs.contains(&(t, *x)) => return true,
            Child::Elem(x) => self.view(t).row(*x).node,
            Child::Macro(id) => self.templates[t.index()].ref_children[id.index()].node,
        };
        self.settled.uncounted.nodes.contains(&node)
    }

    /// The element a plain `<group>` `x` of template `t` names by its one
    /// `$ref` child and nothing else ([`Self::macro_elem`]).
    fn lone_macro_elem(&self, t: TemplateId, x: ElemId) -> Option<(TemplateId, ElemId)> {
        let row = self.view(t).row(x);
        if !(row.component_type.plays(Role::Group) && matches!(row.body, Body::Plain)) {
            return None;
        }
        let mut one = None;
        for c in &self.templates[t.index()].elems[x.index()].children {
            match *c {
                Child::Text(s) if self.dast.strings.get(s).trim().is_empty() => {}
                ref c if self.uncounted(t, c) => {}
                ref c if one.is_none() => one = Some(c.clone()),
                _ => return None,
            }
        }
        match one? {
            Child::Macro(id) => self.macro_elem(t, id),
            // A group of one component, a copy made for a `$ref`
            // (`<group>$g</group>`) included.
            Child::Elem(y) => Some((t, y)),
            Child::Text(_) => None,
        }
    }

    /// The one element `$ref` child `id` of template `t` names by a path of
    /// elements alone (no prop, no index): its template and element.
    fn macro_elem(&self, t: TemplateId, id: RefChildId) -> Option<(TemplateId, ElemId)> {
        let RefChildPlan::Ref(p) = self.tables[t.index()].ref_child_plans[id.index()] else {
            return None;
        };
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() || plan.then.is_some() {
            return None;
        }
        // Of a select of one, the pick (`$s1`), which is what it names.
        let steps = match &plan.steps[..] {
            [
                steps @ ..,
                Step::Item(crate::components::Collection::Picks, _),
            ] if self.dast.kind(plan.node) == NodeKind::Macro
                && !self.dast.macro_has_index(plan.node) =>
            {
                steps
            }
            steps => steps,
        };
        let Some(&Step::Elem(y)) = steps.last() else {
            return None;
        };
        if !steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return None;
        }
        let mut at = t;
        for _ in 0..plan.hops {
            at = self.templates[at.index()].parent?.0;
        }
        Some((at, y))
    }

    /// The type element `x` of template `t` stands for in a branch
    /// interface (CHOICES-1.5, LISTS-2.4): a `<select>` that picks one,
    /// every option of which holds one component of one type, is that
    /// type; anything else its own.
    /// Where every branch's element (`elems`) is a collection, whatever
    /// the tags: the type an interface entry for them stands as, the
    /// first's, whose props a stand-in reads in every branch by name
    /// (`$cc.x.numItems`), and whether their item types join, without which
    /// reading it whole or by index is the every-branch error (ADR 0143,
    /// decision 2). None otherwise.
    fn collections_join(
        &self,
        branches: &[TemplateId],
        elems: &[ElemId],
    ) -> Option<(ComponentType, bool)> {
        let items: Vec<ComponentType> = branches
            .iter()
            .zip(elems)
            .map(|(&b, &x)| self.collection_item(b, x))
            .collect::<Option<_>>()?;
        let first = self.stand_type(*branches.first()?, *elems.first()?);
        Some((first, crate::components::types::join(&items).is_some()))
    }

    /// The item type element `x` of template `t` is a collection of: a
    /// typed list's, a repeat's iteration's one component's, a select of
    /// several's options' one component's, joined. None for what is no
    /// collection.
    fn collection_item(&self, t: TemplateId, x: ElemId) -> Option<ComponentType> {
        self.collection_item_within(t, x, 16)
    }

    /// [`Self::collection_item`], through at most `depth` choices: one
    /// whose option names it (`<option><group>$s</group></option>`) is a
    /// collection of nothing, its loop reported where it is checked.
    fn collection_item_within(
        &self,
        mut t: TemplateId,
        mut x: ElemId,
        depth: u32,
    ) -> Option<ComponentType> {
        // A group of one component, or of one `$ref` to an element
        // (`<group>$ml</group>`): the collection it holds or names (ADR
        // 0143, decision 2).
        for _ in 0..16 {
            match self.lone_macro_elem(t, x) {
                Some(at) => (t, x) = at,
                None => break,
            }
        }
        let row = self.view(t).row(x);
        if let Some(i) = row.component_type.list_item_type() {
            return Some(i);
        }
        // A sequence, or a selection from one of several picks: the type
        // its `type` lists (ADR 0074); one of one pick is its value.
        if row.component_type.entries_by_type() {
            let literal = |name: &str| -> Option<String> {
                let a = self.dast.attr_peek(row.node, name)?;
                let mut s = String::new();
                for &n in self.dast.attr_children(a) {
                    match self.dast.kind(n) {
                        NodeKind::Text => s.push_str(self.dast.str(n)),
                        NodeKind::Other => {}
                        _ => return None,
                    }
                }
                Some(s)
            };
            let picks = row.component_type.tag().starts_with("select");
            if row.node == NodeId::NONE
                || (picks
                    && (self.dast.attr_peek(row.node, "numToSelect").is_none()
                        || literal("numToSelect").is_some_and(|v| v.trim() == "1")))
            {
                return None;
            }
            return row
                .component_type
                .entry_by_type(literal("type").as_deref())
                .and_then(crate::components::entry_item_type);
        }
        let one = |b: TemplateId| {
            let mut comps = self.templates[b.index()]
                .children
                .iter()
                .filter(|c| !matches!(c, Child::Text(_)) && !self.uncounted(b, c));
            match (comps.next(), comps.next()) {
                (Some(&Child::Elem(y)), None) => Some(self.stand_type(b, y)),
                _ => None,
            }
        };
        match row.body {
            Body::Repeat { template } => one(template),
            Body::Choice(c) => {
                let def = &self.choices[c.index()];
                let one_each = def.reactive || def.num_to_select == Some(1);
                // What it shows is what it stands for.
                let types: Vec<ComponentType> = def
                    .branches
                    .iter()
                    .map(|&o| match one_each {
                        true => (self.one_shown(o))
                            .filter(|_| depth > 0)
                            .and_then(|(b, y)| self.collection_item_within(b, y, depth - 1)),
                        false => one(o),
                    })
                    .collect::<Option<_>>()?;
                crate::components::types::join(&types)
            }
            _ => None,
        }
    }

    pub(super) fn stand_type(&self, t: TemplateId, x: ElemId) -> ComponentType {
        let row = self.view(t).row(x);
        if let Body::Choice(cid) = row.body
            && let Some(ty) = self.one_pick_type(cid)
        {
            return ty;
        }
        // What planning decided a bare reference to it reads as (a
        // letters `<selectFromSequence>` that picks one: a text), as
        // the type it joins others at (CORE-REQUESTS row 71). What a
        // reader works (an answer, whose bare reference reads as its
        // response, #4016) stands as itself, so its props are read
        // through the interface (#3840).
        if let Some(ty) = self.view(t).plan(x).reads_as
            && row.component_type.copyable()
            && !row.component_type.reader_works()
        {
            return ty;
        }
        row.component_type
    }

    /// The type of the one component every option of select `cid` holds,
    /// when it picks one, or every case of conditional `cid` shows, when
    /// it has an else; None otherwise.
    pub(super) fn one_pick_type(&self, cid: ChoiceId) -> Option<ComponentType> {
        let def = &self.choices[cid.index()];
        let one_each = def.reactive || def.num_to_select == Some(1);
        if !one_each {
            return None;
        }
        let mut ty = None;
        for &b in &def.branches {
            let (b, x) = self.one_shown(b)?;
            let this = self.stand_type(b, x);
            if *ty.get_or_insert(this) != this {
                return None;
            }
        }
        ty
    }

    /// The components element `x` of template `t` stands for as a member
    /// of a branch interface: the one component each option of a select
    /// that picks one holds, or each case of a conditional shows, when
    /// they share a type ([`Self::one_pick_type`]), each in turn what it
    /// stands for; else `x` itself.
    pub(super) fn shown_members(&self, t: TemplateId, x: ElemId) -> Vec<(TemplateId, ElemId)> {
        if let Body::Choice(cid) = self.view(t).row(x).body
            && self.one_pick_type(cid).is_some()
        {
            let def = &self.choices[cid.index()];
            return def
                .branches
                .iter()
                .flat_map(|&b| {
                    let (b, y) = self.one_shown(b).expect("a branch of one component");
                    self.shown_members(b, y)
                })
                .collect();
        }
        vec![(t, x)]
    }

    /// The element the one component branch `b` holds stands for, one made
    /// for a reference (`<case>$cc</case>`) included.
    fn one_shown(&self, b: TemplateId) -> Option<(TemplateId, ElemId)> {
        if let Some(x) = self.one_child(b) {
            return Some(self.stands_for(b, x));
        }
        let mut comps = self.templates[b.index()]
            .children
            .iter()
            .filter(|c| match c {
                Child::Text(s) => !self.dast.strings.get(*s).trim().is_empty(),
                c => !self.uncounted(b, c),
            });
        match (comps.next(), comps.next()) {
            (Some(&Child::Elem(x)), None) => Some((b, self.group_one(b, x))),
            _ => None,
        }
    }

    /// The choice branch `b` holds as its one component, named or not,
    /// when the one component of each of its branches is named `name`
    /// (#3840): an interface member standing for its cases' components.
    pub(super) fn through_held_choice(&self, b: TemplateId, name: &str) -> Option<ElemId> {
        let y = self.one_child(b)?;
        let row = self.view(b).row(y);
        let Body::Choice(icid) = row.body else {
            return None;
        };
        let def = &self.choices[icid.index()];
        let every = !def.branches.is_empty()
            && def.branches.iter().all(|&ib| {
                self.one_child(ib).is_some_and(
                    |z| matches!(self.names.at(ib, ROOT_SCOPE, name), NameHit::One(w) if w == z),
                )
            });
        every.then_some(y)
    }

    /// The first reference not boxed yet that reads a prop of a collection
    /// entry of choice `cid` (every member a collection) that some
    /// member's type lacks, as its `doenet-e0093`.
    fn collection_prop_missing(
        &self,
        cid: ChoiceId,
        iface: &HashMap<String, (ComponentType, Vec<ElemId>)>,
    ) -> Option<Failure> {
        let def = &self.choices[cid.index()];
        let boxed = self.boxed_holders();
        for r in &self.ar.refs {
            let (Some(Step::Iface(c, id)), Some(prop)) = (r.steps.last(), &r.prop) else {
                continue;
            };
            if *c != cid || r.node == NodeId::NONE || !r.entries.is_empty() {
                continue;
            }
            let name = self.names.path_text(id);
            let Some((_, elems)) = iface.get(&name) else {
                continue;
            };
            let members: Vec<(TemplateId, ElemId)> = def
                .branches
                .iter()
                .zip(elems)
                .map(|(&b, &x)| self.stands_for(b, x))
                .collect();
            if !members
                .iter()
                .all(|&(t, x)| self.collection_item(t, x).is_some())
            {
                continue;
            }
            let pname = prop.of.sel_name(prop.sel);
            if crate::components::derived::of_every_type(&pname) || pname == "numItems" {
                continue;
            }
            let lacking = members.iter().position(|&(t, x)| {
                // Of a choice, what it shows one of.
                (self.lists_shown(&[t], &[x]).into_iter()).any(|(t, x)| {
                    let ty = self.view(t).row(x).component_type;
                    ty.resolve_prop(&pname).is_none()
                })
            });
            let Some(k) = lacking else {
                continue;
            };
            let (mark, node) = self.holder(r.node);
            if boxed.contains(&node) {
                continue;
            }
            let label = elem_label(
                self.dast,
                &self.templates[def.at.0.index()].elems[def.at.1.index()],
            );
            let what = if def.reactive { "case" } else { "option" };
            let branch = if def.reactive && def.conditions.get(k).is_some_and(|c| c.is_none()) {
                format!("the `<else>` of `{label}`")
            } else {
                format!("{what} {} of `{label}`", k + 1)
            };
            let (t, x) = members[k];
            let holder_type = self.view(t).row(x).component_type.tag();
            let written = self.written(mark);
            let mut args = crate::diagnostics::missing_name_args(
                &pname,
                def.reactive && def.conditions.get(k).is_some_and(|c| c.is_none()),
                def.reactive,
                k,
                &label,
            );
            for (key, v) in &mut args {
                if *key == "kind" {
                    *v = "property".to_string();
                }
            }
            args.extend([
                ("holder", name.to_string()),
                ("holderType", holder_type.to_string()),
                ("reference", written.clone()),
            ]);
            return Some(Failure {
                error: Error::NameMissingInBranch {
                    written: written.into(),
                    choice: label,
                    name: format!("{name}.{pname}"),
                    reason: format!(
                        "the `<{holder_type}>` named `{name}` in {branch} has no `{pname}`, so what it names would change with what is shown. Use a property every {what}'s `{name}` has."
                    ).into(),
                    mark,
                    args: Box::new(args),
                },
                node: Some(node),
            });
        }
        None
    }

    /// The element that element `x` of branch `t` shows again: its
    /// counterpart in the branch its choice is made from, through the links
    /// a choice shown again gives its branches' components; else itself.
    fn linked_member(&self, mut t: TemplateId, mut x: ElemId) -> (TemplateId, ElemId) {
        for _ in 0..16 {
            let Some(p) = self.view(t).row(x).extend else {
                break;
            };
            let plan = &self.ar.refs[p.index()];
            let [.., Step::InOption(b), Step::Elem(y)] = plan.steps[..] else {
                break;
            };
            if plan.prop.is_some() || !plan.entries.is_empty() {
                break;
            }
            (t, x) = (b, y);
        }
        (t, x)
    }

    /// Whether the interface members `elems` of `branches`, standing in as
    /// a list of type `ty`, hold different numbers of entries (or one a
    /// number its plan does not tell), with none shown at times, `blank`,
    /// one blank entry.
    fn lists_differ(
        &self,
        branches: &[TemplateId],
        ty: ComponentType,
        elems: &[ElemId],
        blank: bool,
    ) -> bool {
        // A sequence counted when compiled beside one counted when built.
        let shown = self.lists_shown(branches, elems);
        let any = |is: fn(ComponentType) -> bool| {
            (shown.iter()).any(|&(b, x)| is(self.view(b).row(x).component_type))
        };
        if any(crate::components::values::sequence::is_static_sequence)
            && any(ComponentType::counts_sequence_when_built)
        {
            return true;
        }
        // Capped ones: the stand-in's length is the shown one's.
        if ty.live_len().is_some() {
            return false;
        }
        if ty.default_sel() != Some(PropSel::At(PropAt::List)) {
            return false;
        }
        // Each member a list of its own, written in the branch, or an
        // extend of one: one that stands for a list (a group, a choice) is
        // read through, as is.
        let lens: Option<Vec<usize>> = shown
            .into_iter()
            .map(|(b, x)| {
                let &(b, x) = self.list_chain(b, x).last()?;
                let mty = self.view(b).row(x).component_type;
                if mty.default_sel() != Some(PropSel::At(PropAt::List))
                    || !matches!(self.view(b).row(x).body, Body::Plain)
                {
                    return None;
                }
                let plan = self.view(b).plan(x);
                plan.n_public(mty).map(|n| plan.shape(mty).list_len(n))
            })
            .collect();
        // One conditional with no else is one blank while it shows no case.
        let blank = blank
            || branches.iter().zip(elems).any(|(&b, &x)| {
                matches!(self.view(b).row(x).body, Body::Choice(cid)
                if self.choices[cid.index()].may_show_none())
            });
        lens.is_some_and(|lens| lens.iter().any(|&l| l != lens[0] || (blank && l != 1)))
    }

    /// Each of `elems` of `branches`, or for one that is a conditional or a
    /// select of one pick, the one component each of its branches holds.
    fn lists_shown(&self, branches: &[TemplateId], elems: &[ElemId]) -> Vec<(TemplateId, ElemId)> {
        let mut out = Vec::new();
        let mut open: Vec<_> = branches
            .iter()
            .copied()
            .zip(elems.iter().copied())
            .collect();
        while let Some((b, x)) = open.pop() {
            let inner = match self.view(b).row(x).body {
                Body::Choice(cid) => {
                    let def = &self.choices[cid.index()];
                    (def.reactive || def.num_to_select == Some(1))
                        .then(|| {
                            let one = |&ib| Some((ib, self.one_child(ib)?));
                            def.branches.iter().map(one).collect::<Option<Vec<_>>>()
                        })
                        .flatten()
                }
                _ => None,
            };
            match inner {
                Some(inner) => open.extend(inner),
                None => out.push((b, x)),
            }
        }
        out
    }

    /// Whether one of `elems` of `branches`, lists, is what a group of one
    /// of the interface's name `name` holds, or the list made of a whole
    /// case. An extend of such a group is not planned as a list of a live
    /// length yet, and a whole case is no blank.
    fn in_a_group_named(&self, branches: &[TemplateId], elems: &[ElemId], name: &str) -> bool {
        let last = name.rsplit('.').next().unwrap_or(name).trim();
        branches.iter().zip(elems).any(|(&b, &x)| {
            let t = &self.templates[b.index()].elems;
            self.dast.is_whole_case_list(self.view(b).row(x).node)
                || ElemId::below(t.len()).any(|y| {
                    let named = self.view(b).row(y).name;
                    y != x
                        && named != StrId::NONE
                        && self.dast.strings.get(named).trim() == last
                        && self.group_one(b, y) == x
                })
        })
    }

    /// List `x` of branch `t`, as [`Self::linked_member`] follows it, then
    /// each list it extends whole, down to the one whose entries it has.
    fn list_chain(&self, t: TemplateId, x: ElemId) -> Vec<(TemplateId, ElemId)> {
        let mut chain = vec![self.linked_member(t, x)];
        while let Some(&(t, x)) = chain.last()
            && chain.len() < 16
            && self.view(t).plan(x).list == ListLen::AsReferent
            && let Some(p) = self.view(t).row(x).extend
            && self.ar.refs[p.index()].prop.is_none()
            && let Some((rt, y)) = Reader::new(self.dast, self.settled).static_target(self.ar, t, p)
        {
            chain.push(self.linked_member(rt, y));
        }
        chain
    }

    /// The nodes of the lists `elems` of `branches` stand for, and of those
    /// they extend, when the next compile can give each a live length: one
    /// written with its items, or an extend of one, of a type that has a
    /// capped list. None where one can't.
    fn lists_to_cap(&self, branches: &[TemplateId], elems: &[ElemId]) -> Vec<NodeId> {
        let mut nodes = Vec::new();
        for (b, x) in self.lists_shown(branches, elems) {
            for (t, x) in self.list_chain(b, x) {
                let row = self.view(t).row(x);
                // One with a live length already.
                if row.component_type.live_len().is_some()
                    || row.component_type.counts_sequence_when_built()
                {
                    continue;
                }
                if row.node == NodeId::NONE
                    || !crate::components::values::list::can_be_live(row.component_type)
                {
                    return Vec::new();
                }
                nodes.push(row.node);
            }
        }
        nodes
    }

    /// The choice at `path` less its last name in branch `b`, a conditional
    /// or a select of one pick, when each of its branches holds one
    /// component of that last name (#3894): an interface member standing
    /// for those components, as [`Self::through_held_choice`]'s is.
    fn through_named_choice(&self, b: TemplateId, path: &[NameId]) -> Option<ElemId> {
        let (&last, prefix) = path.split_last()?;
        if prefix.is_empty() {
            return None;
        }
        let NameHit::One(y) = self.names.at_path(b, prefix) else {
            return None;
        };
        let Body::Choice(icid) = self.view(b).row(y).body else {
            return None;
        };
        let def = &self.choices[icid.index()];
        let name = self.names.text(last);
        let every = (def.reactive || def.num_to_select == Some(1))
            && !def.branches.is_empty()
            && def.branches.iter().all(|&ib| {
                self.one_child(ib).is_some_and(
                    |z| matches!(self.names.at(ib, ROOT_SCOPE, name), NameHit::One(w) if w == z),
                )
            });
        every.then_some(y)
    }

    /// The types of what path `path` names in each branch of a conditional
    /// or select of one pick in template `b`, where its names but the last
    /// lead to one and every branch has the last (`$t.x` of a select `t`).
    fn types_in_named_choice(&self, b: TemplateId, path: &[NameId]) -> Option<Vec<ComponentType>> {
        let (&last, prefix) = path.split_last()?;
        if prefix.is_empty() {
            return None;
        }
        let NameHit::One(y) = self.names.at_path(b, prefix) else {
            return None;
        };
        let Body::Choice(icid) = self.view(b).row(y).body else {
            return None;
        };
        let def = &self.choices[icid.index()];
        if !(def.reactive || def.num_to_select == Some(1)) || def.branches.is_empty() {
            return None;
        }
        let name = self.names.text(last);
        def.branches
            .iter()
            .map(|&ib| match self.names.at(ib, ROOT_SCOPE, name) {
                NameHit::One(w) => {
                    let (t, w) = self.stands_for(ib, w);
                    Some(self.stand_type(t, w))
                }
                _ => None,
            })
            .collect()
    }

    /// The types of the components named `name` that element `x` of
    /// template `t` shows, where it is an unnamed choice (or one of another
    /// name) holding them in its branches, through choices nested in those:
    /// each branch's that has one. None when `x` is no such choice, or no
    /// branch has one.
    fn types_shown_inside(
        &self,
        t: TemplateId,
        x: ElemId,
        name: &str,
        depth: u32,
    ) -> Option<Vec<ComponentType>> {
        let row = self.view(t).row(x);
        let Body::Choice(icid) = row.body else {
            return None;
        };
        if depth > 8 || (row.name != StrId::NONE && self.dast.strings.get(row.name).trim() == name)
        {
            return None;
        }
        let mut types = Vec::new();
        for &ib in &self.choices[icid.index()].branches {
            if let NameHit::One(w) = self.names.at(ib, ROOT_SCOPE, name) {
                match self.types_shown_inside(ib, w, name, depth + 1) {
                    Some(inner) => types.extend(inner),
                    None => {
                        let (st, sw) = self.stands_for(ib, w);
                        types.push(self.stand_type(st, sw));
                    }
                }
            }
        }
        (!types.is_empty()).then_some(types)
    }

    /// The one component branch template `b` holds at its top, beside
    /// blank text and a `<setup>`.
    pub(super) fn one_child(&self, b: TemplateId) -> Option<ElemId> {
        let mut one = None;
        for c in &self.templates[b.index()].children {
            match *c {
                Child::Text(s) if self.dast.strings.get(s).trim().is_empty() => {}
                ref c if self.uncounted(b, c) => {}
                Child::Elem(y) if self.view(b).row(y).node == NodeId::NONE => {}
                Child::Elem(y) if one.is_none() => one = Some(y),
                _ => return None,
            }
        }
        one
    }

    /// Where to report the error of a reference that uses interface name
    /// `name` of choice `cid`: the first such reference written, marked
    /// where it is written, and the node to box, the reference itself when
    /// it is a child of a container, else the element holding it (in an
    /// attribute, or among the children of a tag that reads a value).
    /// The first reference not boxed yet that reads interface name `name`
    /// of choice `cid` whole or by index, not a prop of it.
    fn reference_reading_whole(&self, cid: ChoiceId, name: &str) -> Option<(NodeId, NodeId)> {
        let boxed = self.boxed_holders();
        self.ar
            .refs
            .iter()
            .filter(|r| {
                r.node != NodeId::NONE
                    && r.steps.iter().enumerate().any(|(k, s)| match s {
                        Step::Iface(c, id) => {
                            *c == cid
                                && self.names.path_text(id) == name
                                && !(k + 1 == r.steps.len() && r.prop.is_some())
                        }
                        _ => false,
                    })
            })
            .map(|r| self.holder(r.node))
            .find(|&(_, at)| !boxed.contains(&at))
    }

    /// The node to box for the first reference not boxed yet that reads
    /// interface name `name` of choice `cid` whole or by an index into
    /// it (an entry of its list), not a prop of it.
    fn reference_reading_items(&self, cid: ChoiceId, name: &str) -> Option<(NodeId, NodeId)> {
        if name.is_empty() {
            return None;
        }
        let boxed = self.boxed_holders();
        self.ar
            .refs
            .iter()
            .filter(|r| {
                r.node != NodeId::NONE
                    && matches!(r.steps.last(), Some(Step::Iface(c, id))
                        if *c == cid && self.names.path_text(id) == name)
                    && (!r.entries.is_empty()
                        || r.prop.is_none_or(|p| p.sel == PropSel::At(PropAt::List)))
            })
            .map(|r| self.holder(r.node))
            // One in error already keeps that error alone.
            .filter(|&(mark, at)| {
                !self.ar.warnings.iter().any(|w| {
                    w.kind == crate::diagnostics::Kind::Error
                        && (w.node == Some(mark) || w.node == Some(at))
                })
            })
            .find(|(_, at)| !boxed.contains(at))
    }

    /// Whether each reference that reads interface name `name` of choice
    /// `cid` whole is in an attribute that names what its element waits on
    /// (`triggerWith="$a"`) or acts on (`target="$a"`, #3840).
    fn only_waited_on(&self, cid: ChoiceId, name: &str) -> bool {
        let d = self.dast;
        (self.ar.refs.iter())
            .filter(|r| {
                matches!(r.steps.last(), Some(Step::Iface(c, id))
                    if *c == cid && self.names.path_text(id) == name)
                    && r.prop.is_none()
            })
            .all(|r| {
                if r.node == NodeId::NONE {
                    return false;
                }
                let (mark, at) = self.holder(r.node);
                let Some(ty) = ComponentType::from_tag(d.str(at)) else {
                    return false;
                };
                ty.def().attributes.iter().any(|decl| {
                    use crate::components::AttrKind;
                    matches!(decl.kind, AttrKind::After(_) | AttrKind::Component)
                        && (d.attr_peek(at, decl.name))
                            .is_some_and(|a| d.attr_children(a).contains(&mark))
                })
            })
    }

    /// The node to box for a reference that reads interface name `name` of
    /// choice `cid`, a list in each branch, as a list of one member's slots:
    /// [`Self::reference_reading_items`]; or, of what the choice itself
    /// shows, any that no container shows as it is: one a value, an operator
    /// or an attribute reads (`<number>max($cc)</number>`,
    /// `<list extend="$cc"/>`).
    fn reads_a_list(&self, cid: ChoiceId, name: &str) -> Option<NodeId> {
        if !name.is_empty() {
            return self.reference_reading_items(cid, name).map(|(_, at)| at);
        }
        let references = self.references_using(cid, name);
        (references.into_iter()).find_map(|(mark, at)| (mark != at).then_some(at))
    }

    fn reference_using(&self, cid: ChoiceId, name: &str) -> Option<(NodeId, NodeId)> {
        self.references_using(cid, name).into_iter().next()
    }

    /// Every reference written that uses interface name `name` of choice
    /// `cid`, with what its error boxes ([`Self::reference_using`]), but
    /// those held by an element boxed already: a boxed element's
    /// attributes are still read, so its references stay in the plans,
    /// though nothing of it is built.
    fn references_using(&self, cid: ChoiceId, name: &str) -> Vec<(NodeId, NodeId)> {
        let boxed = self.boxed_holders();
        self.ar
            .refs
            .iter()
            .filter(|r| {
                r.node != NodeId::NONE
                    && r.steps.iter().any(|s| match s {
                        Step::Iface(c, id) => *c == cid && self.names.path_text(id) == name,
                        _ => false,
                    })
            })
            .map(|r| self.holder(r.node))
            .filter(|&(_, at)| !boxed.contains(&at))
            .collect()
    }

    /// A reference written that uses interface name `name` of choice
    /// `cid`, with what its error boxes, where the name names a collect in
    /// error in a branch (no `componentType`: it gathers nothing) and a
    /// collection in every other: a collection whose items can't be read,
    /// the collect's error the one cause. None where it names none, where
    /// another branch's is no collection (the every-branch error stands),
    /// or where no reference not boxed already uses it.
    fn boxed_in_a_branch(&self, cid: ChoiceId, name: &str) -> Option<(NodeId, NodeId)> {
        let path = self.choice_seals[cid.index()]
            .used_at
            .keys()
            .find(|p| self.names.path_text(p) == name);
        let hit = |b: TemplateId| match path {
            Some(path) if !path.is_empty() => match self.names.at_path(b, path) {
                NameHit::One(x) => Some(x),
                _ => None,
            },
            Some(_) => None,
            None => match self.names.at(b, ROOT_SCOPE, name) {
                NameHit::One(x) => Some(self.stands_for(b, x).1),
                _ => self.through_held_choice(b, name),
            },
        };
        let def = &self.choices[cid.index()];
        let mut in_error = false;
        let mut items = Vec::new();
        for &b in &def.branches {
            in_error |= self.collect_or_collection(b, hit(b)?, name, 0, &mut items)?;
        }
        // Items that can be told, of types that don't join, are an error of
        // their own.
        if !items.is_empty() {
            crate::components::types::join(&items)?;
        }
        in_error.then(|| self.reference_using(cid, name)).flatten()
    }

    /// What element `x` of template `b`, named `name` in a branch, is to
    /// [`Self::boxed_in_a_branch`]: Some(true) a collect in error, or an
    /// unnamed choice holding one beside collections; Some(false) a
    /// collection, or such a choice of collections; None anything else. Adds
    /// to `items` the type of the items of each, where it can be told.
    fn collect_or_collection(
        &self,
        b: TemplateId,
        x: ElemId,
        name: &str,
        depth: u32,
        items: &mut Vec<ComponentType>,
    ) -> Option<bool> {
        if self.collect_in_error(b, x) {
            return Some(true);
        }
        let row = self.view(b).row(x);
        if let Body::Choice(icid) = row.body
            && row.name == StrId::NONE
            && depth < 8
        {
            let mut in_error = false;
            for &ib in &self.choices[icid.index()].branches {
                let NameHit::One(z) = self.names.at(ib, ROOT_SCOPE, name) else {
                    return None;
                };
                in_error |= self.collect_or_collection(ib, z, name, depth + 1, items)?;
            }
            return Some(in_error);
        }
        if let Some(item) = self.collection_item(b, x) {
            items.push(item);
            return Some(false);
        }
        if !self.gathers_what_is_in_error(b, x, 8) {
            return None;
        }
        // The type a repeat writes is its items', whatever it reads.
        if matches!(row.body, Body::Repeat { .. })
            && row.node != NodeId::NONE
            && let Some(a) = self.dast.attr_peek(row.node, "type")
            && let &[n] = self.dast.attr_children(a)
            && self.dast.kind(n) == NodeKind::Text
            && let Some(item) = ComponentType::from_tag(self.dast.str(n).trim())
        {
            items.push(item);
        }
        Some(true)
    }

    /// Whether element `x` of template `t`, a group, a repeat or a select,
    /// reads what is in error, in its content or in an attribute: a collect
    /// with no `componentType`, or one in another such element (`<repeat
    /// for="$q">`, `<group>$gq</group>`). What it holds can't be told then,
    /// that error the one cause (DIAGNOSTICS-2.4, #4671).
    fn gathers_what_is_in_error(&self, t: TemplateId, x: ElemId, depth: u32) -> bool {
        let row = self.view(t).row(x);
        if self.collect_in_error(t, x) {
            return true;
        }
        let gathers = match row.body {
            Body::Plain => row.component_type.plays(Role::Group),
            _ => true,
        };
        if depth == 0 || !gathers {
            return false;
        }
        let of_child = |t: TemplateId, c: &Child| match *c {
            Child::Text(_) => false,
            Child::Elem(y) => self.gathers_what_is_in_error(t, y, depth - 1),
            Child::Macro(id) => match self.tables[t.index()].ref_child_plans[id.index()] {
                RefChildPlan::Ref(p) => self.names_what_is_in_error(t, p, depth),
                _ => false,
            },
        };
        let of_template =
            |b: TemplateId| (self.templates[b.index()].children.iter()).any(|c| of_child(b, c));
        let held = match row.body {
            Body::Repeat { template } => of_template(template),
            Body::Choice(c) => (self.choices[c.index()].branches.iter()).any(|&b| of_template(b)),
            _ => false,
        };
        if held
            || (self.templates[t.index()].elems[x.index()].children.iter()).any(|c| of_child(t, c))
        {
            return true;
        }
        if row.node == NodeId::NONE || self.dast.kind(row.node) != NodeKind::Element {
            return false;
        }
        let d = self.dast;
        let read: Vec<NodeId> = (d.attrs(row.node))
            .flat_map(|a| d.attr_children(a).iter().copied())
            .filter(|&n| d.kind(n) == NodeKind::Macro)
            .collect();
        !read.is_empty()
            && (self.ar.refs.iter().enumerate())
                .filter(|(_, plan)| read.contains(&plan.node))
                .any(|(i, _)| self.names_what_is_in_error(t, RefId::from_index(i), depth))
    }

    /// Whether reference `p`, written in template `t`, names what
    /// [`Self::gathers_what_is_in_error`] finds in error, or an entry of a
    /// collect that is, which names nothing.
    fn names_what_is_in_error(&self, t: TemplateId, p: RefId, depth: u32) -> bool {
        let plan = &self.ar.refs[p.index()];
        let mut at = t;
        for _ in 0..plan.hops {
            match self.templates[at.index()].parent {
                Some((up, _)) => at = up,
                None => return false,
            }
        }
        match plan.steps.last() {
            Some(Step::Nothing) => true,
            Some(&Step::Elem(y)) if plan.steps.len() == 1 => {
                self.gathers_what_is_in_error(at, y, depth.saturating_sub(1))
            }
            _ => false,
        }
    }

    /// Whether element `x` of template `b` is a collect in error for want
    /// of a `componentType`: one whose settling failed, or the box made of
    /// one.
    fn collect_in_error(&self, b: TemplateId, x: ElemId) -> bool {
        let row = self.view(b).row(x);
        let settles = matches!(
            row.component_type.def().settle,
            Some(crate::components::Settle::CollectsByAttr(..))
        );
        let failed = settles && !matches!(row.body, Body::Collect { .. }) && row.extend.is_none();
        let node = row.node;
        let boxed = self.view(b).is_box(x)
            && node != NodeId::NONE
            && self.dast.kind(node) == NodeKind::Element
            && self.dast.str(node).eq_ignore_ascii_case("collect")
            && self.dast.attr_peek(node, "componentType").is_none()
            && self.dast.extend_attr_count(node) == 0;
        failed || boxed
    }

    /// The nodes of the elements boxed already.
    fn boxed_holders(&self) -> crate::fx::HashSet<NodeId> {
        (0..self.templates.len())
            .flat_map(|t| {
                let view = self.view(TemplateId::from_index(t));
                view.rows()
                    .enumerate()
                    .filter(move |&(e, _)| view.is_box(ElemId::from_index(e)))
                    .map(|(_, row)| row.node)
                    .collect::<Vec<_>>()
            })
            .collect()
    }

    /// Reference `mark` as written, and what its error boxes: the element
    /// whose attribute holds it, or that holds it as a child (itself, in a
    /// container).
    fn holder(&self, mark: NodeId) -> (NodeId, NodeId) {
        let d = self.dast;
        for n in 0..d.len() {
            let el = NodeId::from_index(n);
            if d.kind(el) != NodeKind::Element {
                continue;
            }
            if d.attrs(el).any(|a| d.attr_children(a).contains(&mark)) {
                return (mark, el);
            }
            if d.children(el).contains(&mark) {
                let container = ComponentType::from_tag(d.str(el)).is_none_or(|ty| ty.container());
                return (mark, if container { mark } else { el });
            }
        }
        (mark, mark)
    }

    /// A reference as written, for a message: `$cc.x[1].value`; an
    /// element read as a value, its tag.
    fn written(&self, mark: NodeId) -> String {
        if self.dast.kind(mark) == NodeKind::Macro {
            format!("${}", self.dast.macro_written(mark))
        } else {
            self.dast.macro_display(mark)
        }
    }

    /// The choice a message names for the one at `at`: itself, or for one
    /// with no name that shows another again (`$s` in a group), that one.
    fn named_choice(&self, at: (TemplateId, ElemId)) -> (TemplateId, ElemId) {
        let (mut t, mut e) = at;
        for _ in 0..64 {
            let row = &self.templates[t.index()].elems[e.index()];
            let Some(p) = row.extend.filter(|_| row.name == StrId::NONE) else {
                break;
            };
            let plan = &self.ar.refs[p.index()];
            let Some(&Step::Elem(x)) = plan.steps.last() else {
                break;
            };
            if !plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
                break;
            }
            for _ in 0..plan.hops {
                match self.templates[t.index()].parent {
                    Some((pt, _)) => t = pt,
                    None => return at,
                }
            }
            e = x;
        }
        (t, e)
    }

    /// Why `name` is not in a choice's branch interface, as the current
    /// core says it: the branch that lacks it (the `<else>`, or a case or
    /// an option by number), or the two types it has.
    fn not_in_interface(&self, cid: ChoiceId, name: &str, empty_branch: bool) -> Error {
        let def = &self.choices[cid.index()];
        let (t, e) = self.named_choice(def.at);
        let choice = elem_label(self.dast, &self.templates[t.index()].elems[e.index()]);
        let what = if def.reactive { "case" } else { "option" };
        let of = format!("`{choice}`");
        let mut types_differ = false;
        let mut args: Box<Vec<(&'static str, String)>> = Box::default();
        let reason = if empty_branch {
            "it has no <else>, so no branch is active when every condition fails".to_string()
        } else {
            let mut first: Option<ComponentType> = None;
            let mut first_item: Option<Option<ComponentType>> = None;
            let mut reason = String::new();
            let named = if name.is_empty() {
                format!("what {of} shows")
            } else {
                format!("`{name}`")
            };
            // The path a reference spelled the name by.
            let path = self.choice_seals[cid.index()]
                .used_at
                .keys()
                .find(|p| self.names.path_text(p) == name);
            for (b, &tpl) in def.branches.iter().enumerate() {
                let hit = match path {
                    // What the choice shows, by no name.
                    Some(path) if path.is_empty() => self
                        .one_shown(tpl)
                        .map_or(NameHit::None, |(_, x)| NameHit::One(x)),
                    Some(path) => match self.names.at_path(tpl, path) {
                        // A name each case of a conditional there holds.
                        NameHit::None if path.len() == 1 => self
                            .through_held_choice(tpl, name)
                            .filter(|&y| {
                                matches!(self.view(tpl).row(y).body,
                                    Body::Choice(c) if self.choices[c.index()].reactive)
                            })
                            .map_or(NameHit::None, NameHit::One),
                        hit => hit,
                    },
                    None => self.names.at(tpl, ROOT_SCOPE, name),
                };
                // A name in each option of a select there, of types that
                // differ among them: named by two of those.
                if matches!(hit, NameHit::None)
                    && let Some(types) = path.and_then(|path| self.types_in_named_choice(tpl, path))
                    && let Some(&ty) = types
                        .iter()
                        .find(|&&ty| ty != *first.get_or_insert(types[0]))
                {
                    let type0 = first.expect("a type just given");
                    reason = format!(
                        "{named} is a `<{}>` in one {what} of {of}, or in one option there, and a `<{}>` in another, so its type would change with what is shown. Use the same type, or different names.",
                        type0.tag(),
                        ty.tag(),
                    );
                    if !name.is_empty() {
                        args = Box::new(crate::diagnostics::type_change_args(
                            "",
                            name,
                            what,
                            &choice,
                            ("tags", "firstType", type0.tag(), "secondType", ty.tag()),
                        ));
                    }
                    types_differ = true;
                    break;
                }
                let branch = if def.reactive && def.conditions.get(b).is_some_and(|c| c.is_none()) {
                    format!("the `<else>` of {of}")
                } else {
                    format!("{what} {} of {of}", b + 1)
                };
                // A choice there that shows the name inside it, not one
                // of that name, stands for what its branches hold: their
                // types are compared, not its own (#4598).
                if let NameHit::One(x) = hit
                    && !name.is_empty()
                    && let Some(types) = self.types_shown_inside(tpl, x, name, 0)
                {
                    let type0 = *first.get_or_insert(types[0]);
                    if let Some(&ty) = types.iter().find(|&&ty| ty != type0) {
                        reason = format!(
                            "{named} is a `<{}>` in one {what} of {of} and a `<{}>` in another, so its type would change with what is shown. Use the same type, or different names.",
                            type0.tag(),
                            ty.tag(),
                        );
                        args = Box::new(crate::diagnostics::type_change_args(
                            "",
                            name,
                            what,
                            &choice,
                            ("tags", "firstType", type0.tag(), "secondType", ty.tag()),
                        ));
                        types_differ = true;
                        break;
                    }
                    continue;
                }
                match hit {
                    NameHit::One(x) => {
                        let (st, sx) = self.stands_for(tpl, x);
                        let component_type = self.stand_type(st, sx);
                        // Collections are compared by their items, which
                        // the message names (ADR 0143, decision 2).
                        let item = self.collection_item(st, sx);
                        match (first_item, item) {
                            (None, _) if first.is_none() => first_item = Some(item),
                            (Some(Some(i0)), Some(i))
                                if crate::components::types::join(&[i0, i]).is_none() =>
                            {
                                reason = format!(
                                    "{named} is a collection of `<{}>` in one {what} of {of} and of `<{}>` in another, so its type would change with what is shown. Use the same type, or different names.",
                                    i0.tag(),
                                    i.tag(),
                                );
                                if !name.is_empty() {
                                    args = Box::new(crate::diagnostics::type_change_args(
                                        "",
                                        name,
                                        what,
                                        &choice,
                                        (
                                            "items",
                                            "firstItemType",
                                            i0.tag(),
                                            "secondItemType",
                                            i.tag(),
                                        ),
                                    ));
                                }
                                types_differ = true;
                                break;
                            }
                            (Some(Some(_)), Some(_)) => continue,
                            _ => {}
                        }
                        match first {
                            None => first = Some(component_type),
                            Some(type0) if type0 != component_type => {
                                reason = format!(
                                    "{named} is a `<{}>` in one {what} of {of} and a `<{}>` in another, so its type would change with what is shown. Use the same type, or different names.",
                                    type0.tag(),
                                    component_type.tag(),
                                );
                                if !name.is_empty() {
                                    args = Box::new(crate::diagnostics::type_change_args(
                                        "",
                                        name,
                                        what,
                                        &choice,
                                        (
                                            "tags",
                                            "firstType",
                                            type0.tag(),
                                            "secondType",
                                            component_type.tag(),
                                        ),
                                    ));
                                }
                                types_differ = true;
                                break;
                            }
                            _ => {}
                        }
                    }
                    NameHit::Ambiguous => {
                        reason = format!("{branch} has several components named `{name}`");
                        break;
                    }
                    NameHit::None => {
                        reason = if name.is_empty() {
                            format!("{branch} does not show one component")
                        } else {
                            args = Box::new(crate::diagnostics::missing_name_args(
                                name,
                                def.reactive && def.conditions.get(b).is_some_and(|c| c.is_none()),
                                def.reactive,
                                b,
                                &choice,
                            ));
                            format!(
                                "{branch} has no `{name}`, so what it names would change with what is shown. Give it one, or use a name every {what} has."
                            )
                        };
                        break;
                    }
                }
            }
            reason
        };
        // The reference is added where one is known.
        args.retain(|(k, _)| *k != "reference");
        Error::NotInInterface {
            choice,
            name: name.to_string(),
            reason,
            types_differ,
            args,
        }
    }
}
