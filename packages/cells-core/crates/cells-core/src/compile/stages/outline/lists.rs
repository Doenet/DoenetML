//! Outlining, a `<list>` (LISTS-1.8, the list plan, step 1): settled as
//! the typed list of its entry type once every name is in the table, from
//! its literal `type`, else the types of its element children and of what
//! its references name, else math (the type declares how:
//! [`Settle::ListByEntry`]).

use super::Outlining;
use crate::compile::*;
use crate::components::values::list::Settled;
use crate::components::{AuthorType, Collection, PropType};

impl Outlining<'_> {
    /// The lists a name every branch of a choice declares, each with the
    /// list type the branches' lists join at by their items, where it is
    /// not its own (`<list type="number">` beside `<list type="math">`, a
    /// list of maths: ADR 0143, decision 1). Nothing without choices.
    fn branch_list_joins(&self) -> Vec<((TemplateId, ElemId), ComponentType)> {
        let mut out = Vec::new();
        let names = self.rd().names();
        for def in &self.settled.choices {
            let Some((&b0, rest)) = def.branches.split_first() else {
                continue;
            };
            if rest.is_empty() {
                continue;
            }
            for (i, el) in self.outlined(b0).elems.iter().enumerate() {
                if el.name == StrId::NONE || el.component_type.numeric_list_item().is_none() {
                    continue;
                }
                let name = self.dast.strings.get(el.name).trim();
                if !matches!(names.at(b0, ROOT_SCOPE, name), NameHit::One(x) if x.index() == i) {
                    continue;
                }
                out.extend(self.list_joins(
                    &def.branches,
                    &|b| match names.at(b, ROOT_SCOPE, name) {
                        NameHit::One(x) => Some(x),
                        _ => None,
                    },
                ));
            }
        }
        // The lists made of what a name names in each branch, joined alike.
        for (cid, made) in self.settled.made_in_branches.iter() {
            if !matches!(made.of, MadeFor::Ordered { .. } | MadeFor::List(_)) {
                continue;
            }
            let id = made.id;
            let branches = &self.settled.choices[cid.index()].branches;
            out.extend(self.list_joins(branches, &|b| names.entry(b, ROOT_SCOPE, id)));
        }
        out
    }

    /// Of the lists `named` finds in `branches`, one in each, those that
    /// are not of the type they all join at, with that type.
    fn list_joins(
        &self,
        branches: &[TemplateId],
        named: &dyn Fn(TemplateId) -> Option<ElemId>,
    ) -> Vec<((TemplateId, ElemId), ComponentType)> {
        let lists: Option<Vec<(TemplateId, ElemId)>> =
            branches.iter().map(|&b| Some((b, named(b)?))).collect();
        let Some(lists) = lists else {
            return Vec::new();
        };
        let type_of = |&(b, x): &(TemplateId, ElemId)| -> ComponentType {
            self.outlined(b).elems[x.index()].component_type
        };
        // One made for a case that holds nothing is of the others' type.
        let empty = |&(b, x): &(TemplateId, ElemId)| {
            let node = self.outlined(b).elems[x.index()].node;
            self.dast.is_case_list_node(node)
                && self.dast.children(node).is_empty()
                && self.dast.attrs(node).next().is_none()
        };
        let some = lists.iter().any(&empty);
        let types: Vec<ComponentType> =
            (lists.iter().filter(|at| !empty(at)).map(type_of)).collect();
        let j = match types[..] {
            [first, ..] if some && types.iter().all(|&ty| ty == first) => Some(first),
            _ => crate::components::types::join_lists(&types),
        };
        let Some(j) = j else {
            return Vec::new();
        };
        let unlike = lists.into_iter().filter(|at| type_of(at) != j);
        unlike.map(|at| (at, j)).collect()
    }

    /// Settle each `<list>` outlining found. A list's items may name
    /// another `<list>`, so they are settled again until none changes.
    pub(super) fn settle_lists(&mut self) {
        let lists = std::mem::take(&mut self.lists);
        for &(t, e, _) in &lists {
            self.blank_inputs_in_cases(t, e);
        }
        // Each list's references, planned once.
        let mut refs: Vec<Vec<RefId>> = lists
            .iter()
            .map(|&(t, e, _)| self.list_refs(t, e))
            .collect();
        // Those with a reference to an entry of a list not settled yet
        // (`$a[2]`), planned again once more lists are (LISTS-2.5).
        let early: Vec<bool> = lists
            .iter()
            .map(|&(t, e, _)| self.names_an_unsettled_entry(t, e))
            .collect();
        // What the items of each sort a list names whole are of, where
        // its record alone doesn't say (`ordered_items_kind`).
        let mut orders = SortOperands::default();
        let mut sorts = Vec::new();
        for (&(t, ..), refs) in lists.iter().zip(&refs) {
            for &p in refs {
                if let Some((sub, up)) = self.untyped_item(t, p)
                    && !orders.contains_key(&(sub, ElemId::new(0)))
                {
                    let over = self.refs_of_for(up);
                    orders.insert((sub, ElemId::new(0)), over);
                }
                if self.rd().ordered_items_kind(&self.ar, t, p).is_none()
                    && let Some(at) = self.rd().names_an_order(&self.ar, t, p)
                    && !orders.contains_key(&at)
                {
                    let operands = self.list_refs(at.0, at.1);
                    orders.insert(at, operands);
                    sorts.push(at);
                }
            }
        }
        let inherited: SourceTypes = lists
            .iter()
            .zip(self.types_of_sources(&lists, &refs))
            .filter_map(|(&(t, e, _), ty)| Some(((t, e), ty?)))
            .collect();
        // Each list's groups that are lists themselves, which type nothing
        // (LISTS-2.11): planning makes each an error.
        let list_groups: Vec<Vec<ElemId>> = lists
            .iter()
            .map(|&(t, e, _)| self.groups_that_are_lists(t, e))
            .collect();
        let mut results: Vec<Option<crate::error::Result<Settled>>> = vec![None; lists.len()];
        // Lists a name every branch of a choice declares, whose items join
        // at another list type (numbers beside maths): settled as that
        // type (ADR 0143, decision 1).
        let mut joined: HashMap<(TemplateId, ElemId), ComponentType> = HashMap::default();
        // What the items of each list of components are, which an empty list
        // written in it takes (LISTS-1.8, #4332).
        let mut held: HeldItems = HashMap::default();
        for pass in 0..=lists.len() {
            let mut changed = false;
            for (k, &(t, e, settle)) in lists.iter().enumerate() {
                if pass > 0 && early[k] {
                    refs[k] = self.list_refs(t, e);
                }
                let settled = |itself: bool| {
                    self.list_settled(
                        t,
                        e,
                        &refs[k],
                        &inherited,
                        &list_groups[k],
                        settle,
                        &orders,
                        &held,
                        itself,
                    )
                };
                // Content a reference names is a value where the items are
                // values, and that content beside other content
                // (REFERENCES-1.2, #5594).
                let mut r = match settled(false) {
                    Err(Error::ListKindsMix { .. }) => settled(true),
                    r => r,
                };
                // One made from itself is a cycle, not a mix with what it
                // holds (NAMES-1.7, #5414).
                if matches!(r, Err(Error::ListKindsMix { .. }))
                    && let Some(cycle) = self.list_cycle(t, e)
                {
                    r = Err(cycle);
                }
                let item = r.as_ref().ok().and_then(|s| s.item);
                if held.get(&(t, e)).copied() != item {
                    changed = true;
                    match item {
                        Some(item) => held.insert((t, e), item),
                        None => held.remove(&(t, e)),
                    };
                }
                if let (Ok(s), Some(&ty)) = (&mut r, joined.get(&(t, e))) {
                    s.ty = ty;
                }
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
            for (at, ty) in self.branch_list_joins() {
                if joined.insert(at, ty) != Some(ty) {
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        for (t, e) in sorts {
            if self.order_items(t, e, &orders[&(t, e)]) == Some(Role::ListPoint.ty()) {
                self.settled.point_orders.insert((t, e));
            }
        }
        // A list whose `maxNumber` follows a value has a live length
        // (list.max-number, #4284), as has one that extends it and writes
        // none.
        let limited = self.limits_followed(&lists, &refs);
        // The lists an earlier compile found need a live length (ADR 0143),
        // first: what reads one is capped too.
        let live = self.boxes.live_lists;
        for (k, &(t, e, _)) in lists.iter().enumerate() {
            let el = &mut self.outlined_mut(t).elems[e.index()];
            if (limited[k] || live.is_some_and(|l| l.contains(&el.node)))
                && let Some(capped) = crate::components::values::list::capped_of(el.component_type)
            {
                el.component_type = capped;
                el.planned_as = capped;
            }
        }
        for (k, &(t, e, settle)) in lists.iter().enumerate() {
            let node = self.outlined(t).elems[e.index()].node;
            let settled = results[k].take().expect("each list settled");
            // One made from a name that is of unlike lists in the cases
            // (`<list extend="$cc.x"/>`) is that error, as an item is.
            // It is the reference's, and the compile runs again with that
            // naming nothing.
            let settled = match self.extends_unlike_cases(node, &refs[k]) {
                Some(error) => {
                    self.boxes.fail(error.clone(), Some(node));
                    Err(error)
                }
                None => settled,
            };
            match settled {
                Ok(s) => {
                    // A collection whose count is a cell among its items:
                    // the capped list of its type (ADR 0129, amended).
                    // Among points, a list of points of one (a cobweb's
                    // `vertices`).
                    if s.ty == Role::PointValues.ty()
                        && (limited[k]
                            || live.is_some_and(|l| l.contains(&node))
                            || refs[k]
                                .iter()
                                .any(|&p| self.rd().names_live_points(&self.ar, t, p)))
                    {
                        let el = &mut self.outlined_mut(t).elems[e.index()];
                        el.component_type = Role::CappedPointValues.ty();
                        el.planned_as = el.component_type;
                    } else if s.ty == Role::PointValues.ty() {
                        self.uncapped_lists.push((t, e, refs[k].clone()));
                    }
                    if s.ty != Role::PointValues.ty()
                        && let Some(capped) = crate::components::values::list::capped_of(s.ty)
                    {
                        // A module's attribute too (ADR 0117, amended): a
                        // copy of the module may give it as many entries as
                        // it writes, so what reads it reads its live ones.
                        if limited[k]
                            || self.holds_live_collection(t, e, &refs[k])
                            || self.rd().declares_module_attr(&self.ar, t, e)
                            || self.boxes.live_lists.is_some_and(|l| l.contains(&node))
                            // One made in each case of what the case names,
                            // its length its own (ADR 0143).
                            || self.dast.is_case_list_node(node)
                        {
                            let el = &mut self.outlined_mut(t).elems[e.index()];
                            el.component_type = capped;
                            el.planned_as = capped;
                        } else {
                            self.uncapped_lists.push((t, e, refs[k].clone()));
                        }
                    }
                    self.list_hint(t, e);
                    self.list_brackets(t, e, s.ty);
                    self.repeats_of_collections(t, e);
                    // A list of components holds its `$ref` items too.
                    if s.ty.plays(Role::ItemList) {
                        self.add_item_refs(t, e);
                        self.copy_items(t, e, &refs[k]);
                    } else {
                        self.copy_components_written(t, e);
                    }
                    // An item whose type the load can't read: a list of
                    // maths, with a warning suggesting `type` (LISTS-1.8).
                    if self.dast.attr_peek(node, "type").is_none()
                        && !self.settled.pasted_lists.contains_key(&(t, e))
                        && let Some(at) = self.list_unreadable(t, e, &refs[k])
                    {
                        self.ar.warn(
                            at,
                            "doenet-w0213",
                            "what this names has no type the document gives when it loads, so the <list> is a list of maths: write `type` on the <list> for another",
                        );
                    }
                    // One copied case by case reads no stand-in of what
                    // the cases name.
                    if self.outlined(t).elems[e.index()].clones_pending {
                        for &p in &refs[k] {
                            if self.cases_of_components(p) {
                                self.unplan(p);
                            }
                        }
                    }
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
                    // Both are about the `type` written, which they mark.
                    if let Some(written) = s.unknown_type {
                        let error = Error::ListTypeUnknown(written).at_attr("type");
                        self.ar.warnings.push(Diagnostic::error(Some(node), &error));
                    }
                    if let Some((t, written)) = s.case_warning {
                        self.ar.warnings.push(Diagnostic {
                            attribute: Some("type".into()),
                            args: crate::diagnostics::texts(vec![
                                ("kind", "value".to_string()),
                                ("attribute", "type".to_string()),
                                ("suggestion", t.clone()),
                                ("value", written),
                                ("componentType", "list".to_string()),
                            ]),
                            ..Diagnostic::warning(
                                "doenet-w0197",
                                Some(node),
                                format!("a type is a tag name, `{t}`: applied as `type=\"{t}\"`"),
                            )
                        });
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

    /// Each typed list left uncapped whose references now hold a capped
    /// list: an `<indexOf>` or `<searchSorted>` of a list target, settled
    /// as a list of positions after the lists (#3984), whose count is a
    /// cell (ADR 0129). The capped list of its type, as one written so.
    ///
    /// So is one that reads a list by an index into a collect (`$c[2]`)
    /// whose lists all have live lengths: the collect gathers lists of the
    /// capped type then.
    pub(super) fn cap_lists_of_positions(&mut self) {
        self.collect_numbers();
        let mut left = std::mem::take(&mut self.uncapped_lists);
        // So is a matrix's row or column, no `<list>` to settle (#5988).
        for (t, e) in self.uncapped_lines() {
            let refs = self.list_refs(t, e);
            left.push((t, e, refs));
        }
        loop {
            let mut changed = self.collect_live_lists();
            left.retain(|(t, e, refs)| {
                let el = &self.outlined(*t).elems[e.index()];
                let (ty, node) = (el.component_type, el.node);
                if let Some(capped) = crate::components::values::list::capped_of(ty)
                    && if ty == Role::PointValues.ty() {
                        (refs.iter()).any(|&p| self.rd().names_live_points(&self.ar, *t, p))
                    } else if self.boxes.live_lists.is_some_and(|l| l.contains(&node)) {
                        true
                    } else {
                        self.holds_live_collection(*t, *e, refs)
                    }
                {
                    let el = &mut self.outlined_mut(*t).elems[e.index()];
                    el.component_type = capped;
                    el.planned_as = capped;
                    changed = true;
                    return false;
                }
                true
            });
            if !changed {
                break;
            }
        }
    }

    /// The rows and columns of matrices, each written in the DoenetML, that
    /// are of no live length so far.
    pub(super) fn uncapped_lines(&self) -> Vec<(TemplateId, ElemId)> {
        let uncapped = |el: &crate::compile::Elem| {
            el.node != NodeId::NONE
                && crate::components::values::list::capped_line_of(el.component_type).is_some()
        };
        (0..self.settled.templates.len())
            .map(TemplateId::from_index)
            .flat_map(|t| ElemId::below(self.outlined(t).elems.len()).map(move |e| (t, e)))
            .filter(|&(t, e)| uncapped(&self.outlined(t).elems[e.index()]))
            .collect()
    }

    /// Have each collect of numbers that surely gathers nothing but numbers
    /// gather them as they are; one that may gather a math makes each a math,
    /// which shows as it is written (VALUES-1.8).
    pub(super) fn collect_numbers(&mut self) {
        for t in 0..self.settled.templates.len() {
            let t = TemplateId::from_index(t);
            for e in ElemId::below(self.outlined(t).elems.len()) {
                let body = &self.outlined(t).elems[e.index()].body;
                if matches!(body, Body::Collect { numbers: true, .. })
                    && Reader::new(self.dast, &self.settled).gathers_only_numbers(
                        &mut self.ar,
                        t,
                        e,
                    )
                {
                    self.outlined_mut(t).elems[e.index()].body = Body::Collect {
                        component_type: ComponentType::NUMBER_GATHERED,
                        numbers: false,
                    };
                }
            }
        }
    }

    /// Have each collect of lists that all have live lengths gather their
    /// capped type; whether one changed.
    fn collect_live_lists(&mut self) -> bool {
        let mut changed = false;
        for t in 0..self.settled.templates.len() {
            let t = TemplateId::from_index(t);
            for e in ElemId::below(self.outlined(t).elems.len()) {
                let Body::Collect { component_type, .. } = self.outlined(t).elems[e.index()].body
                else {
                    continue;
                };
                if crate::components::values::list::capped_of(component_type).is_none() {
                    continue;
                }
                let rd = Reader::new(self.dast, &self.settled);
                if let Some(capped) = rd.gathers_live_lists(&mut self.ar, t, e) {
                    self.outlined_mut(t).elems[e.index()].body = Body::Collect {
                        component_type: capped,
                        numbers: false,
                    };
                    changed = true;
                }
            }
        }
        changed
    }

    /// Whether `<list>` `e` of template `t`, its references `refs`, holds
    /// one repeat or collect (a structural `<sequence>` among them), by an
    /// element child or a reference naming one whole, written last: a
    /// collection whose count is a cell; or anywhere, a reference to a
    /// capped list. A list written as a whole over a
    /// value of its own is one list (ACTIONS-1.4), not one of these.
    fn holds_live_collection(&mut self, t: TemplateId, e: ElemId, refs: &[RefId]) -> bool {
        let d = self.dast;
        // Each through the groups of one it names (LISTS-2.4), by the
        // reference as written.
        let refs: Vec<(NodeId, RefId)> = (refs.iter())
            .map(|&p| {
                let node = self.ar.refs[p.index()].node;
                let read =
                    Reader::new(d, &self.settled).through_groups_of_a_ref(&mut self.ar, t, p);
                (node, read.unwrap_or(p))
            })
            .collect();
        let live = |rt: TemplateId, x: ElemId| {
            let row = &self.outlined(rt).elems[x.index()];
            let over_value = row.component_type.is_over_value()
                || row.component_type.plays(Role::WrittenTexts)
                || row.component_type.plays(Role::WrittenBooleans);
            matches!(row.body, Body::Repeat { .. } | Body::Collect { .. }) && !over_value
        };
        let el = &self.outlined(t).elems[e.index()];
        let node = if el.source() != NodeId::NONE {
            el.source()
        } else {
            el.node
        };
        // The pieces written: element children and references, and text.
        let written: Vec<NodeId> = d
            .children(node)
            .iter()
            .copied()
            .filter(|&c| match d.kind(c) {
                NodeKind::Text => !d.str(c).trim().is_empty(),
                _ => true,
            })
            .collect();
        // The nodes of the collections among them.
        let mut live_nodes = Vec::new();
        let mut capped = false;
        for x in el.children.iter().filter_map(|c| match c {
            Child::Elem(x) => Some(*x),
            _ => None,
        }) {
            // The repeat over a select's picks, which stands for it (#4531).
            if live(t, x) || self.settled.pick_repeats.contains_key(&(t, x)) {
                live_nodes.push(self.outlined(t).elems[x.index()].node);
            }
            // A capped list written in it, its live entries (#4273).
            let kid = self.rd().stands_in_element(t, x).unwrap_or(x);
            capped |= self.outlined(t).elems[kid.index()]
                .component_type
                .live_len()
                .is_some()
                || written.len() == 1 && self.shows_none_at_times(t, kid)
                || self.shows_live_list(t, kid);
        }
        // A list of a repeat written as its `extend` alone: the reference
        // is all it holds (#3015).
        let as_content = written.is_empty()
            && ["extend", "copy"].into_iter().any(|name| {
                d.attr(node, name).is_some_and(|a| {
                    self.rd().single_macro(a).is_some_and(|m| {
                        (refs.iter()).any(|&(at, p)| at == m && self.list_of_a_repeat(t, e, a, p))
                    })
                })
            });
        let alone = as_content || written.len() == 1;
        for &(at, p) in &refs {
            let plan = &self.ar.refs[p.index()];
            // A `<functionIterates>`' iterates whose count is a cell
            // (CORE-REQUESTS row 176).
            // So is a choice input's values chosen, of several (#3691).
            // And a text's items, words or characters (#2988), and a
            // point's coordinates the source doesn't count (#2989), and what
            // a list input holds.
            if self.names_live_iterates(t, p)
                || self.rd().live_sequence(&self.ar, t, p).is_some()
                || self.rd().pieces_count(&self.ar, p).is_some()
                || self.rd().names_live_coordinates(&self.ar, t, p)
                || written.len() > 1 && self.rd().names_list_input(&self.ar, t, p)
            {
                capped = true;
                continue;
            }
            // A capped list every branch of a choice declares, read whole
            // by its name: what stands for them is one (ADR 0143).
            if let Some(Step::Iface(cid, path)) = plan.steps.last()
                && plan.prop.is_none()
                && plan.entries.is_empty()
            {
                let names = self.rd().names();
                capped |= self.settled.choices[cid.index()].branches.iter().all(|&b| {
                    matches!(names.at_path(b, path), NameHit::One(x)
                        if self.outlined(b).elems[x.index()]
                            .component_type
                            .live_len()
                            .is_some())
                });
                continue;
            }
            if plan.prop.is_some() || !plan.entries.is_empty() {
                continue;
            }
            // A collection in an iteration (`$r[2].c`).
            if let Some((rt, x)) = self.rd().read_target(&self.ar, t, p)
                && live(rt, x)
            {
                live_nodes.push(at);
                continue;
            }
            // A capped list by an index into a repeat, a collect or the
            // picks of a select.
            if plan.steps.iter().any(|s| {
                matches!(
                    s,
                    Step::Iter(_) | Step::Item(Collection::Gathered | Collection::Picks, _)
                )
            }) {
                capped |= matches!(self.rd().ref_target_type(&self.ar, t, p),
                    Ok(Some(ty)) if ty.live_len().is_some())
                    || alone
                        && (self.rd().target_in_iterations(&self.ar, t, p))
                            .is_some_and(|(rt, x)| self.shows_none_at_times(rt, x));
                continue;
            }
            if !plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
                continue;
            }
            let Some(&Step::Elem(x)) = plan.steps.last() else {
                continue;
            };
            let rt = self.rd().template_up(t, plan.hops);
            // A capped list read whole: its live entries, alone too, and
            // one value where it is not last.
            capped |= self.outlined(rt).elems[x.index()]
                .component_type
                .live_len()
                .is_some()
                || alone && self.shows_none_at_times(rt, x)
                || self.shows_live_list(rt, x);
        }
        // One collection, written last: its items the list's last live
        // entries. One elsewhere, or several, are read so where what follows
        // one moves up to its count (`packs`).
        // A list of texts or of booleans reads one before other items so
        // too: what follows it moves up to its count (#3847).
        let ty = self.outlined(t).elems[e.index()].component_type;
        // One of numbers or of maths does where it is written in the list;
        // a reference to one there is its list of values, spliced.
        use crate::components::EntryKind;
        let packs = match ty.list_entry() {
            Some(EntryKind::Text | EntryKind::Boolean) => true,
            Some(EntryKind::Number | EntryKind::Math) => el
                .children
                .iter()
                .any(|c| matches!(c, Child::Elem(x) if live(t, *x))),
            _ => false,
        };
        capped
            || packs && !live_nodes.is_empty()
            || live_nodes.len() == 1 && (as_content || written.last() == live_nodes.first())
    }

    /// Whether element `x` of template `t` is a conditional one of whose
    /// cases holds a list of a live length alone.
    fn shows_live_list(&self, t: TemplateId, x: ElemId) -> bool {
        let Body::Choice(cid) = self.outlined(t).elems[x.index()].body else {
            return false;
        };
        let def = self.rd().choice(cid);
        def.reactive
            && def.branches.iter().any(|&b| {
                self.rd().one_elem(b).is_some_and(|x| {
                    self.outlined(b).elems[x.index()]
                        .component_type
                        .live_len()
                        .is_some()
                })
            })
    }

    /// Whether element `x` of template `t` is a conditional with no else,
    /// each case of which holds one component: a list of it alone has no
    /// items while it shows nothing (#4273).
    /// So counts a list of a group of one with an else, where a case holds a
    /// list: as many items as that has, not the group (LISTS-2.4, #4457).
    fn shows_none_at_times(&self, t: TemplateId, mut x: ElemId) -> bool {
        let named = x;
        // A group of one stands for it (LISTS-2.4).
        while let Some(k) = self.rd().one_held(t, x) {
            x = k;
        }
        matches!(self.outlined(t).elems[x.index()].body, Body::Choice(cid)
            if self.rd().one_component_each_case(cid)
                && (!self.rd().one_component_cases(cid) || x != named && self.rd().shows_a_list(t, x)))
    }

    /// Whether reference `p` of template `t` names, by a path of names
    /// alone, the iterates of a `<functionIterates>` whose `numIterates`
    /// is not written as a number: its `iterates` (its default prop) or
    /// its `allIteratesWithInitial`, a collection whose count is a cell.
    fn names_live_iterates(&self, t: TemplateId, p: RefId) -> bool {
        use crate::components::structure::function_iterates::{count_written, iterates_count};
        let plan = &self.ar.refs[p.index()];
        if !plan.entries.is_empty() || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return false;
        }
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return false;
        };
        let rt = self.rd().template_up(t, plan.hops);
        let row = &self.outlined(rt).elems[x.index()];
        let ty = row.component_type;
        let position = match plan.prop {
            None => None,
            Some(rp) if rp.of == ty => match rp.sel {
                PropSel::At(PropAt::Position(k)) => Some(k),
                _ => return false,
            },
            Some(_) => return false,
        };
        if iterates_count(ty, position).is_none() {
            return false;
        }
        let written = self
            .dast
            .attr_peek(row.node, "numIterates")
            .and_then(|a| self.rd().attr_text(a));
        !count_written(written.as_deref())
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
            // Each a symbol, where the list says so (#2986).
            Some(Hint::Words(_))
                if (self.rd().list_read_opts(&[node])).is_some_and(|o| o.no_split) => {}
            Some(Hint::Words(w)) => {
                self.ar.warn_with(
                    node,
                    "doenet-i0062",
                    &format!(
                        "`{w}` in a list of maths is a product of letters: for words, write `type=\"text\"`"
                    ),
                    Vec::from([("piece", w.to_string())]),
                );
            }
            Some(Hint::Tuples(p)) if self.under_graph(t, e) => {
                self.ar.warn_with(
                    node,
                    "doenet-i0063",
                    &format!(
                        "a list of maths such as `{p}` draws nothing in a graph: for points, write `type=\"point\"`"
                    ),
                    Vec::from([("piece", p.to_string())]),
                );
            }
            _ => {}
        }
    }

    /// The diagnostic that the brackets in `<list>` `e` of template `t`,
    /// settled as `ty`, don't balance, so its text was split ignoring
    /// them (`doenet-i0058`): for a list of texts, where an unbalanced
    /// bracket is valid text and often meant (`a) apple, b) banana`), an
    /// info that explains the reading; for any other, whose entry with an
    /// unbalanced bracket is no valid value, a warning (DIAGNOSTICS-2.2).
    fn list_brackets(&mut self, t: TemplateId, e: ElemId, ty: ComponentType) {
        let d = self.dast;
        let node = self.outlined(t).elems[e.index()].node;
        let text = d
            .children(node)
            .iter()
            .filter(|&&c| d.kind(c) == NodeKind::Text)
            .flat_map(|&c| d.str(c).chars());
        if crate::components::values::list::brackets_balance(text) {
            return;
        }
        let tag = crate::compile::stages::lint::tag_written(d, node);
        let message = format!(
            "The brackets in the list of `<{tag}>` don't all match, so they are ignored: the commas or spaces inside them separate entries like any others. To keep one inside an entry, balance the brackets, or, in a list written between tags, write its entries as children."
        );
        let args = Vec::from([("componentType", tag)]);
        if ty.list_entry() == Some(crate::components::EntryKind::Text) {
            self.ar.warn_with(node, "doenet-i0058", &message, args);
        } else {
            self.ar
                .warn_as_warning_with(node, "doenet-i0058", &message, args);
        }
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

    /// Each `<sort>` or `<shuffle>` of components given by reference
    /// (`<shuffle>$l</shuffle>` of a list of components, `<sort
    /// sortByProp="x">$a $b</sort>`, LISTS-2.5) with its `$ref` children,
    /// in the order written, so it holds copies of what they name, which it
    /// shows in its order. Run once the lists are settled.
    pub(super) fn add_ordered_refs(&mut self) {
        let d = self.dast;
        let mut found = Vec::new();
        for (ti, tpl) in self.settled.templates.iter().enumerate() {
            for (ei, el) in tpl.elems.iter().enumerate() {
                if el.node == NodeId::NONE
                    || d.kind(el.node) != NodeKind::Element
                    || !el
                        .component_type
                        .shape()
                        .sequences()
                        .contains(&"componentOrder")
                {
                    continue;
                }
                let kids = d.children(el.node);
                let only = kids.iter().all(|&n| match d.kind(n) {
                    NodeKind::Text => d.str(n).trim().is_empty(),
                    NodeKind::Macro | NodeKind::Element => true,
                    _ => true,
                });
                let macros: Vec<NodeId> = kids
                    .iter()
                    .copied()
                    .filter(|&n| d.kind(n) == NodeKind::Macro)
                    .collect();
                if only && !macros.is_empty() {
                    found.push((TemplateId::from_index(ti), ElemId::from_index(ei), macros));
                }
            }
        }
        let waiting = self.work.macros.len();
        for (t, e, macros) in found {
            if self.holds_components(t, e, &macros) {
                self.add_item_refs(t, e);
            }
        }
        self.copy_collections_in_lists(waiting);
    }

    /// Whether `el` is a sort that names the property it compares its items
    /// by (`sortByProp`).
    fn sorts_by_prop(&self, el: &Elem) -> bool {
        !el.component_type.orders_by_draw()
            && (self.dast.attr_peek(el.node, "sortByProp"))
                .and_then(|a| self.rd().attr_text(a))
                .is_some_and(|s| !s.trim().is_empty())
    }

    /// Whether vectors alone in `el`, a sort or a shuffle, are components of
    /// it, drawn in its order (`Dast::shows_its_items`).
    fn orders_vectors(&self, el: &Elem) -> bool {
        !self.sorts_by_prop(el) && self.dast.shows_its_items(el.node)
    }

    /// Whether the elements written in `e` of template `t`, and what the
    /// references `macros` written there name, are all components.
    fn holds_components(&mut self, t: TemplateId, e: ElemId, macros: &[NodeId]) -> bool {
        // A shuffle moves a group of several whole; a sort can't compare
        // one (LISTS-2.5, #3163).
        let drawn = self.outlined(t).elems[e.index()]
            .component_type
            .orders_by_draw();
        let whole_group = |this: &Self, rt: TemplateId, k: ElemId| {
            drawn
                && this.outlined(rt).elems[k.index()]
                    .component_type
                    .plays(Role::Group)
                && this.rd().kept_whole(rt, k)
        };
        // Compared by a prop, an object read elsewhere as its entries (a
        // rectangle, as its vertices) is one too (LISTS-2.5, #4719).
        let by_prop = self.sorts_by_prop(&self.outlined(t).elems[e.index()]);
        let vectors = self.orders_vectors(&self.outlined(t).elems[e.index()]);
        let held = |ty: ComponentType| {
            is_component(ty)
                || by_prop && crate::compile::read::read_as_entries(ty)
                || vectors && is_drawn_with_a_tail(ty)
        };
        self.rd().elem_children(t, e).into_iter().all(|k| {
            held(self.outlined(t).elems[k.index()].component_type) || whole_group(self, t, k)
        }) && macros.iter().all(|&m| {
            // A select of several is its picks.
            self.ar.whole_select = true;
            let rd = Reader::new(self.dast, &self.settled);
            let p = rd.plan_ref_naming(&mut self.ar, t, e, m);
            self.ar.whole_select = false;
            let Ok(p) = p else {
                return false;
            };
            if self.ar.refs[p.index()].prop.is_some() {
                return false;
            }
            match self.rd().static_target(&self.ar, t, p) {
                Some((rt, x)) => {
                    held(self.outlined(rt).elems[x.index()].component_type)
                        || whole_group(self, rt, x)
                        || self.picks_type(rt, x).is_some_and(held)
                }
                // One pick, or what the option or the case shown names.
                None => {
                    (self.rd().ref_target_type(&self.ar, t, p).ok().flatten()).is_some_and(held)
                }
            }
        })
    }

    /// The type of the one component each option of the `<select>` `x` of
    /// template `t` holds.
    fn picks_type(&self, t: TemplateId, x: ElemId) -> Option<ComponentType> {
        let Body::Choice(cid) = self.outlined(t).elems[x.index()].body else {
            return None;
        };
        let def = &self.settled.choices[cid.index()];
        let each = def
            .branches
            .iter()
            .all(|&b| self.rd().one_elem(b).is_some());
        (!def.reactive && each).then(|| self.rd().iface_join(cid, &[]))?
    }

    /// List of components `e` of template `t` with its `$ref` children
    /// among its element children, in the order written (LISTS-2.5):
    /// outlining a list reads only its element children, the rest being
    /// pieces of a value list.
    fn add_item_refs(&mut self, t: TemplateId, e: ElemId) {
        let d = self.dast;
        let node = self.outlined(t).elems[e.index()].node;
        // Its one reference is made its item already (`list_of_a_group`).
        if self.settled.pasted_lists.contains_key(&(t, e)) {
            return;
        }
        let mut elems = self.outlined(t).elems[e.index()]
            .children
            .iter()
            .filter(|c| matches!(c, Child::Elem(_)))
            .cloned()
            .collect::<Vec<_>>()
            .into_iter();
        let mut kids = Vec::new();
        for &n in d.children(node) {
            match d.kind(n) {
                // Planned from inside the list, as its children are.
                NodeKind::Macro => kids.extend(self.add_children(t, Some(e), e, &[n], false)),
                // No item: it stands before the list (`Outlining::lifted`).
                NodeKind::Element if d.str(n) == "setup" => {}
                NodeKind::Element if !crate::components::values::list::leaves_out(d.str(n)) => {
                    kids.extend(elems.next());
                }
                _ => {}
            }
        }
        if let Some(a) = self.items_extended(t, e) {
            self.settled.extend_as_content.insert((t, e));
            let scope = self.outlined(t).elems[e.index()].name_scope;
            let extended = self.add_children(t, Some(e), scope, d.attr_children(a), false);
            // Before what is written in it (REFERENCES-1.9).
            kids.splice(0..0, extended);
        }
        kids.extend(elems);
        self.outlined_mut(t).elems[e.index()].children = kids;
    }

    /// The `extend` of list `e` of template `t`, one of components, when it
    /// names whole a repeat, a select of several, a sort or a shuffle of
    /// components, or one component: the list's items are those, the
    /// reference its content (LISTS-1.8, #3840).
    fn items_extended(&mut self, t: TemplateId, e: ElemId) -> Option<crate::dast::AttrId> {
        let el = &self.outlined(t).elems[e.index()];
        let (node, scope) = (el.node, el.name_scope);
        if self.dast.extend_attr_count(node) != 1 {
            return None;
        }
        let a = self.dast.attr_peek(node, "extend")?;
        let m = self.rd().single_macro(a)?;
        let n = self.ar.refs.len();
        self.ar.whole_select = true;
        let p = Reader::new(self.dast, &self.settled).plan_ref_naming(&mut self.ar, t, scope, m);
        self.ar.whole_select = false;
        let named = p.is_ok_and(|p| {
            self.components_named_whole(t, p).is_some()
                || self.names_components_ordered(t, p)
                || self.names_one_component(t, p)
        });
        self.ar.truncate_refs(n);
        // Read as its content, so the attribute is not one nothing reads.
        named.then(|| self.dast.attr(node, "extend")).flatten()
    }

    /// Whether reference `p` of template `t` names one component that is no
    /// list and no collection (an atom, `$a[2]` of a list of paragraphs),
    /// which a list made from it holds alone (LISTS-1.8, #4579, #5320). Not
    /// a name the cases of a conditional declare, which has its own list in
    /// each (#3840).
    fn names_one_component(&self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        plan.prop.is_none()
            && plan.entries.is_empty()
            && !plan.steps.iter().any(|s| matches!(s, Step::Iface(..)))
            && matches!(self.rd().ref_target_type(&self.ar, t, p), Ok(Some(ty))
                if is_component(ty) && !ty.plays(Role::ItemList) && !ty.plays(Role::Group))
    }

    /// Whether reference `p` of template `t` names whole a sort or a
    /// shuffle of components, its operands read as written.
    fn names_components_ordered(&mut self, t: TemplateId, p: RefId) -> bool {
        let Some((rt, x)) = self.rd().names_an_order(&self.ar, t, p) else {
            return false;
        };
        let d = self.dast;
        let mut refs = Vec::new();
        for &m in d.children(self.outlined(rt).elems[x.index()].node) {
            if d.kind(m) == NodeKind::Macro {
                match Reader::new(d, &self.settled).plan_ref_naming(&mut self.ar, rt, x, m) {
                    Ok(q) => refs.push(q),
                    Err(_) => return false,
                }
            }
        }
        self.order_items(rt, x, &refs)
            .is_some_and(|ty| is_component(ty) || ty.plays(Role::Group) || is_drawn_with_a_tail(ty))
    }

    /// Each reference written in a list of components that names a repeat
    /// or a select of several: that shown again there, its items the
    /// list's, made as one written in any other content is. `from` is how
    /// many `$ref` children waited before the lists settled.
    pub(super) fn copy_collections_in_lists(&mut self, from: usize) {
        for (t, id) in self.work.macros.split_off(from) {
            if let Some(e) = self.repeat_ref(t, id) {
                self.replace_ref_child(t, id, e);
                if !self.outlined(t).elems[e.index()].cloned {
                    self.rebuild_repeat_or_box(t, e);
                }
            } else if !self.choice_ref_made(t, id) {
                self.work.macros.push((t, id));
            }
        }
    }

    /// The every-branch error of the interface name the list written at
    /// `node` extends or copies, whose type the cases disagree on
    /// (DIAGNOSTICS-2.7, #4597). `refs` are the list's references.
    fn extends_unlike_cases(&self, node: NodeId, refs: &[RefId]) -> Option<Error> {
        let d = self.dast;
        if node == NodeId::NONE || d.kind(node) != NodeKind::Element {
            return None;
        }
        let a = d
            .attr_peek(node, "extend")
            .or_else(|| d.attr_peek(node, "copy"))?;
        let m = self.rd().single_macro(a)?;
        let plan = (refs.iter().map(|p| &self.ar.refs[p.index()])).find(|plan| plan.node == m)?;
        match plan.steps.last() {
            Some(Step::Iface(cid, path)) if plan.prop.is_none() && plan.entries.is_empty() => {
                self.rd().iface_name_differs(*cid, path, m)
            }
            _ => None,
        }
    }

    /// Where `<list>` `e` of template `t` has an item whose type the load
    /// can't read, if it has one: a reference typed only as the document
    /// runs, or a choice written in it whose branches are of no one type.
    fn list_unreadable(&self, t: TemplateId, e: ElemId, refs: &[RefId]) -> Option<NodeId> {
        let rd = self.rd();
        let el = &self.outlined(t).elems[e.index()];
        for c in &el.children {
            if let Child::Elem(c) = c {
                let kid = &rd.outlined(t).elems[c.index()];
                // A choice whose branches are no one type (a repeat's
                // items and a collect's are typed by their template).
                // One holding one reference is typed by it (#5730).
                if rd.elem_author_type(t, *c).is_none()
                    && matches!(kid.body, Body::Choice(_))
                    && (kid.node == NodeId::NONE || lone_reference(rd.dast, kid.node).is_none())
                {
                    return Some(kid.node)
                        .filter(|&n| n != NodeId::NONE)
                        .or(Some(el.node));
                }
            }
        }
        refs.iter()
            .filter(|&&p| !self.names_valueless(t, p))
            .find(|&&p| rd.ref_type(&self.ar, t, p) == Typed::Unknown)
            .map(|&p| self.ar.refs[p.index()].node)
    }

    /// Whether reference `p` of template `t` names a composite with no one
    /// value (a group, a repeat: no default prop), which the plan refuses
    /// at the item with an error (LISTS-2.11), so no type is read of it.
    fn names_valueless(&self, t: TemplateId, p: RefId) -> bool {
        let rd = self.rd();
        if self.ar.refs[p.index()].prop.is_some() {
            return false;
        }
        let at = (rd.static_target(&self.ar, t, p)).or_else(|| {
            (self.ar.refs[p.index()].entries.is_empty())
                .then(|| rd.target_in_iterations(&self.ar, t, p))?
        });
        at.is_some_and(|(rt, x)| {
            let ty = rd.outlined(rt).elems[x.index()].component_type;
            ty.default_prop().is_none() && !ty.plays(Role::Refused) && ty.structure_kind().is_some()
        })
    }

    /// The list each of `lists` extends, of them: its `extend` names that
    /// list itself; with `copies`, its `copy` or `copyWithState` too,
    /// which takes what isn't written on it from that list (COPIES-1.9).
    fn lists_extended(
        &self,
        lists: &[(TemplateId, ElemId, super::ListSettle)],
        refs: &[Vec<RefId>],
        copies: bool,
    ) -> Vec<Option<usize>> {
        use crate::dast::CopyKind;
        let d = self.dast;
        let rd = self.rd();
        let node = |&(t, e, _): &(TemplateId, ElemId, super::ListSettle)| {
            self.outlined(t).elems[e.index()].node
        };
        lists
            .iter()
            .enumerate()
            .map(|(k, l)| {
                let attr = match d.copy_kind(node(l))? {
                    CopyKind::Extend => "extend",
                    CopyKind::Copy if copies => "copy",
                    CopyKind::CopyWithState if copies => "copyWithState",
                    _ => return None,
                };
                let m = d
                    .attr_peek(node(l), attr)
                    .and_then(|a| rd.single_macro(a))?;
                let &p = refs[k]
                    .iter()
                    .find(|&&p| self.ar.refs[p.index()].node == m)?;
                if self.ar.refs[p.index()].prop.is_some() {
                    return None;
                }
                let target = rd.static_target(&self.ar, l.0, p)?;
                lists.iter().position(|&(t2, e2, _)| (t2, e2) == target)
            })
            .collect()
    }

    /// Whether the `maxNumber` of each of `lists` follows a value
    /// (list.max-number): its own, or that of the list it extends where it
    /// writes none.
    fn limits_followed(
        &self,
        lists: &[(TemplateId, ElemId, super::ListSettle)],
        refs: &[Vec<RefId>],
    ) -> Vec<bool> {
        let written: Vec<Option<bool>> = lists
            .iter()
            .map(|&(t, e, _)| {
                let el = &self.outlined(t).elems[e.index()];
                let a = self.dast.attr_peek(el.node, "maxNumber")?;
                Some(self.rd().limit_follows(&self.ar, t, el.name_scope, a))
            })
            .collect();
        if !written.contains(&Some(true)) {
            return vec![false; lists.len()];
        }
        let source = self.lists_extended(lists, refs, false);
        (0..lists.len())
            .map(|k| {
                let mut at = Some(k);
                for _ in 0..lists.len() {
                    match at {
                        Some(k) if written[k].is_none() => at = source[k],
                        _ => break,
                    }
                }
                at.and_then(|k| written[k]).unwrap_or(false)
            })
            .collect()
    }

    /// For each of `lists`, whose references are `refs`, the `type` its
    /// added children are read with when it is an `extend` of a `<list>`
    /// with no `type` of its own: its source's literal `type`, where that
    /// names a type whose list converts its entries, an object or
    /// `content` (LISTS-2.8), also through an extend of an extend, spelled as its tag, so that only
    /// the source warns of another letter case. `None` for a source whose type is
    /// decided from its items, whose items and the extend's own are
    /// typed together (`<list>$ml <point/></list>`).
    fn types_of_sources(
        &self,
        lists: &[(TemplateId, ElemId, super::ListSettle)],
        refs: &[Vec<RefId>],
    ) -> Vec<Option<String>> {
        let d = self.dast;
        let rd = self.rd();
        let node = |&(t, e, _): &(TemplateId, ElemId, super::ListSettle)| {
            self.outlined(t).elems[e.index()].node
        };
        let mut written: Vec<Option<String>> = lists
            .iter()
            .map(|l| {
                d.attr_peek(node(l), "type")
                    .and_then(|a| rd.attr_text(a))
                    .and_then(|w| {
                        use crate::components::values::list;
                        list::type_converting_entries(&w)
                            .or_else(|| list::type_of_components(&w))
                            .map(str::to_owned)
                    })
            })
            .collect();
        let own: Vec<bool> = lists
            .iter()
            .map(|l| d.attr_peek(node(l), "type").is_some())
            .collect();
        // A copy's too: as written on its source (COPIES-1.9, #4964).
        let source = self.lists_extended(lists, refs, true);
        for _ in 0..lists.len() {
            let mut changed = false;
            for k in 0..lists.len() {
                if own[k] || written[k].is_some() {
                    continue;
                }
                if let Some(w) = source[k].and_then(|s| written[s].clone()) {
                    written[k] = Some(w);
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        written
            .into_iter()
            .zip(own)
            .map(|(w, own)| if own { None } else { w })
            .collect()
    }

    /// The cycle `<list>` `e` of template `t` is on, made from itself by an
    /// extend or a reference among its items, through other lists too
    /// (NAMES-1.7, #5414); marked at the list's own reference on it.
    fn list_cycle(&self, t: TemplateId, e: ElemId) -> Option<Error> {
        let d = self.dast;
        let rd = self.rd();
        // The references list `x` is made from, with what each names whole.
        let made_from = |(xt, x): (TemplateId, ElemId)| {
            let node = self.outlined(xt).elems[x.index()].node;
            let is_list = node != NodeId::NONE && d.str(node) == "list";
            let extend = is_list
                .then(|| d.attr_peek(node, "extend"))
                .flatten()
                .and_then(|a| rd.single_macro(a));
            let kids = if is_list { d.children(node) } else { &[] };
            let items = kids.iter().copied();
            let items = items.filter(|&n| d.kind(n) == NodeKind::Macro);
            (extend.into_iter().chain(items))
                .filter_map(|m| {
                    let [name] = d.macro_path(m) else {
                        return None;
                    };
                    if d.macro_has_index(m) {
                        return None;
                    }
                    let (hops, y) = rd.lookup_in_doc(xt, x, *name, 0, m).ok().flatten()?;
                    Some((m, (rd.template_up(xt, hops), y)))
                })
                .collect::<Vec<_>>()
        };
        made_from((t, e)).into_iter().find_map(|(m, first)| {
            let mut seen = HashSet::default();
            let mut stack = vec![first];
            while let Some(at) = stack.pop() {
                if at == (t, e) {
                    return Some(Error::CycleAt {
                        label: format!("${}", d.macro_written(m)),
                        marks: vec![m],
                        boxes: Vec::new(),
                    });
                }
                if seen.insert(at) {
                    stack.extend(made_from(at).into_iter().map(|(_, y)| y));
                }
            }
            None
        })
    }

    /// What `<list>` `e` of template `t` settles as, its references `refs`,
    /// with `inherited` the type its source's `type` gives it, when it is
    /// an extend with none of its own (`types_of_sources`). `itself` says
    /// whether content a reference names is that content, not its value.
    #[allow(clippy::too_many_arguments)]
    fn list_settled(
        &self,
        t: TemplateId,
        e: ElemId,
        refs: &[RefId],
        inherited: &SourceTypes,
        list_groups: &[ElemId],
        settle: super::ListSettle,
        orders: &SortOperands,
        held: &HeldItems,
        itself: bool,
    ) -> crate::error::Result<Settled> {
        let rd = self.rd();
        let el = &self.outlined(t).elems[e.index()];
        let written = self
            .dast
            .attr(el.node, "type")
            .and_then(|a| rd.attr_text(a))
            .or_else(|| inherited.get(&(t, e)).cloned());
        let entry = |ty: ComponentType| match AuthorType::of(ty) {
            Some(AuthorType::Tag(x) | AuthorType::List(x)) => Some(x),
            _ => None,
        };
        // An empty list with no `type`, written in a list: of that list's
        // type, which it adds nothing to (LISTS-1.8).
        if written.is_none()
            && self.is_empty_untyped_list(t, e)
            && let Some(parent) = self.parent_list(t, e)
        {
            let parent_ty = self.outlined(t).elems[parent.index()].component_type;
            // Among numbers or maths it stays a list of maths, as it reads
            // with no type (the list of them a list of maths too).
            return settle(None, &[]).map(|mut s| {
                if !numeric(parent_ty) {
                    s.ty = parent_ty;
                    s.item = held.get(&(t, parent)).copied();
                }
                s
            });
        }
        let mut items = Vec::new();
        // A list of components among its children counts as its items
        // (LISTS-2.5).
        fn elem_items(
            rd: Reader<'_>,
            t: TemplateId,
            children: &[Child],
            entry: &dyn Fn(ComponentType) -> Option<ComponentType>,
            items: &mut Vec<ComponentType>,
            inputs: &mut Vec<ComponentType>,
            empties: &mut usize,
            inherited: &SourceTypes,
        ) {
            for c in children {
                if let Child::Elem(c) = c {
                    let kid = &rd.outlined(t).elems[c.index()];
                    // What a constraint of the list reads is no item (#5314).
                    if kid.is_value() {
                        continue;
                    }
                    // An empty list with no `type` adds no type (counted
                    // after the rest, `empties`).
                    if empty_untyped(rd, kid) {
                        *empties += 1;
                        continue;
                    }
                    // An item in error is a blank in the list, of no type
                    // (DIAGNOSTICS-2.5).
                    if kid.component_type.plays(Role::Refused) {
                        continue;
                    }
                    // A group or a select holding one reference is typed
                    // by it, among the list's references (#5730).
                    if kid.node != NodeId::NONE && lone_reference(rd.dast, kid.node).is_some() {
                        continue;
                    }
                    // So is a group of only items in error (#5255).
                    if kid.component_type.plays(Role::Group)
                        && kid.children.iter().any(|g| matches!(g, Child::Elem(_)))
                        && kid.children.iter().all(|g| match g {
                            Child::Elem(x) => rd.outlined(t).elems[x.index()]
                                .component_type
                                .plays(Role::Refused),
                            Child::Text(s) => rd.dast.strings.get(*s).trim().is_empty(),
                            Child::Macro(_) => false,
                        })
                    {
                        continue;
                    }
                    // An input written as an item is the value it stands
                    // for, which the list reads as an error at the input
                    // (REFERENCES-1.11), also as the one component of a
                    // group: not a component kept whole, and of no type
                    // among other items (counted after them, `inputs`).
                    let only = rd.stands_in_element(t, *c).unwrap_or(*c);
                    let written = rd.outlined(t).elems[only.index()].component_type;
                    if written.is_input()
                        && let Some(crate::components::types::StandsIn::IsItsValue {
                            ty: value,
                            ..
                        }) = written.typing().and_then(|t| t.stands_in)
                    {
                        inputs.push(entry(value).unwrap_or(value));
                        continue;
                    }
                    // One whose `type` is written is of that type
                    // (TYPES-2.1), empty too.
                    if kid.component_type.plays(Role::ItemList)
                        && let Some(x) = components_written(rd, kid).or_else(|| {
                            crate::components::values::list::components_named(
                                inherited.get(&(t, *c))?,
                            )
                        })
                    {
                        items.push(x);
                        continue;
                    }
                    if kid.component_type.plays(Role::ItemList) || only_inputs(rd, t, kid) {
                        elem_items(
                            rd,
                            t,
                            &kid.children,
                            entry,
                            items,
                            inputs,
                            empties,
                            inherited,
                        );
                        continue;
                    }
                    // A composite of several is one item, of its own tag
                    // (a group kept whole, LISTS-2.5).
                    items.push(
                        rd.elem_author_type(t, *c)
                            .and_then(entry)
                            .unwrap_or(kid.component_type),
                    );
                }
            }
        }
        let children: Vec<Child> = el
            .children
            .iter()
            .filter(|c| {
                !matches!(c, Child::Elem(k)
                    if list_groups.contains(k)
                        // Typed among the references, as `$g` is (#5350).
                        || self
                            .group_from(self.outlined(t).elems[k.index()].node)
                            .is_some_and(|m| refs.iter().any(|p| self.ar.refs[p.index()].node == m))
                        || self.repeats_written_collections(t, *k)
                        || self.repeats_an_input(t, *k))
            })
            .cloned()
            .collect();
        let mut empties = 0;
        let mut inputs = Vec::new();
        elem_items(
            rd,
            t,
            &children,
            &entry,
            &mut items,
            &mut inputs,
            &mut empties,
            inherited,
        );
        // A component written in it that its literal `type`'s tag can't
        // read is an error (LISTS-2.8); the parser has wrapped a point in
        // a list of vectors in a `<vector>`.
        if let Some(error) = written.as_deref().and_then(|w| {
            items
                .iter()
                .chain(&inputs)
                .find_map(|&i| crate::components::values::list::refuses(w, i))
        }) {
            return Err(error);
        }
        // So is a component named whole by a reference, as if written
        // there (VALUES-1.1, #4970).
        if let Some(error) = written.as_deref().and_then(|w| {
            refs.iter().find_map(|&p| {
                // One naming the items a component makes (`$rp.vertices`)
                // names them, not it.
                if self.ar.refs[p.index()].prop.is_some()
                    || rd.names_all_items(&self.ar, t, p).is_some()
                {
                    return None;
                }
                let (rt, x) = rd.read_target(&self.ar, t, p)?;
                // A list, a group or a repeat named whole is its items,
                // read below.
                let own = rd.outlined(rt).elems[x.index()].component_type;
                if !matches!(own.type_decl(), crate::components::TypeDecl::Named(_))
                    || own.plays(Role::ItemList)
                {
                    return None;
                }
                crate::components::values::list::refuses(w, rd.elem_author_type(rt, x)?)
            })
        }) {
            return Err(error);
        }
        let written_items = items.len();
        for &p in refs {
            // A name every case gives a list of components: one of those of
            // the case shown (LISTS-1.8, #3840).
            if self.cases_of_components(p) {
                items.push(Role::ItemList.ty());
                continue;
            }
            // One made in a case of points or vectors the case names: a list
            // of components, which draws them.
            if self.components_named_whole(t, p).is_some_and(is_drawn) {
                items.push(Role::ItemList.ty());
                continue;
            }
            // A list of components named whole: its items (#4694), or
            // one of them by an index, of their type (LISTS-2.5).
            if let Some((rt, x)) = self.item_list_named(t, p) {
                let list = &self.outlined(rt).elems[x.index()];
                if let Some(x) = components_written(rd, list).or_else(|| {
                    crate::components::values::list::components_named(inherited.get(&(rt, x))?)
                }) {
                    items.push(x);
                    continue;
                }
                if empty_untyped(rd, list)
                    && let Some(&x) = held.get(&(rt, x))
                {
                    items.push(x);
                    continue;
                }
                let mut held = Vec::new();
                if list.children.iter().all(|c| matches!(c, Child::Elem(_))) {
                    let (mut inputs, mut empties) = (Vec::new(), 0);
                    let kids = &list.children;
                    elem_items(
                        rd,
                        rt,
                        kids,
                        &entry,
                        &mut held,
                        &mut inputs,
                        &mut empties,
                        inherited,
                    );
                }
                if !held.is_empty() {
                    items.append(&mut held);
                    continue;
                }
            }
            // An object whose value is a math, named whole (`$M` of a
            // `<matrix>`): of its tag (LISTS-2.5, #5151). So is a function,
            // whose formula only a value read takes (LISTS-1.8, #5639).
            if self.ar.refs[p.index()].prop.is_none()
                && self.ar.refs[p.index()].entries.is_empty()
                && let Some(x) = rd.ref_target_type(&self.ar, t, p).ok().flatten()
                && (crate::components::values::list::listed_as_object(x) || x.is_function())
            {
                items.push(x);
                continue;
            }
            // A component named whole that is no value here, though it has
            // one to read.
            if self.ar.refs[p.index()].prop.is_none()
                && self.ar.refs[p.index()].entries.is_empty()
                && let Some((rt, x)) = rd.read_target(&self.ar, t, p)
                && let x = self.outlined(rt).elems[x.index()].component_type
                && (itself && crate::components::values::list::content_with_a_value(x)
                    || crate::components::values::list::is_a_text(x))
            {
                items.push(x);
                continue;
            }
            // The value of a repeat, which is typed once the lists are: a
            // text or a boolean where its `for` tells it.
            if let Some(x) = self.item_of_for(t, p, orders) {
                items.push(x);
                continue;
            }
            // A collect named whole: its items are of the type it gathers
            // (a collect of texts makes a list of texts), not the list of
            // maths its values are read as elsewhere (#3847).
            if let Some(x) = self.values_named_whole(t, p) {
                items.push(entry(x).unwrap_or(x));
                continue;
            }
            // A repeat, or a select of several, of components with no
            // value: its items are what each iteration or pick holds, and
            // the list one of components (LISTS-2.5).
            if let Some(x) = self.components_named_whole(t, p) {
                items.push(x);
                continue;
            }
            // A repeat whose iterations each hold several: each is one item,
            // content (LISTS-2.11, #3732).
            if let Some((rt, x)) = (self.ar.refs[p.index()].prop.is_none())
                .then(|| rd.read_target(&self.ar, t, p))
                .flatten()
                && self.repeats_several(rt, x)
            {
                items.push(rd.outlined(rt).elems[x.index()].component_type);
                continue;
            }
            // The items a component makes, by their name on it (a
            // `<regularPolygon>`'s `$rp.vertices`, CORE-REQUESTS row 230).
            if let Some(x) = rd.names_all_items(&self.ar, t, p) {
                items.push(entry(x).unwrap_or(x));
                continue;
            }
            // A sort or a shuffle named whole: its entries' kind, as its
            // record tells it (#3855).
            if let Some(kind) = rd.ordered_items_kind(&self.ar, t, p) {
                let x = match kind {
                    ValueKind::Text => Some(Role::TextValue.ty()),
                    ValueKind::Math => Some(Role::MathValue.ty()),
                    ValueKind::Number => Some(Role::Value.ty()),
                    ValueKind::Boolean => Some(Role::BooleanValue.ty()),
                    _ => None,
                };
                if let Some(x) = x {
                    items.push(entry(x).unwrap_or(x));
                    continue;
                }
            }
            // One whose operands' own types tell it: points, booleans, or
            // texts named by references.
            let ordered = rd
                .names_an_order(&self.ar, t, p)
                .and_then(|at| self.order_items(at.0, at.1, orders.get(&at)?));
            if let Some(x) = ordered {
                items.push(entry(x).unwrap_or(x));
                continue;
            }
            // One entry of a sort of booleans (`$s[1]`).
            if self.ar.refs[p.index()].entries.len() == 1
                && rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Boolean)
            {
                items.push(Role::BooleanValue.ty());
                continue;
            }
            // A vertex's coordinates (`$pg.vertices[2].xs`), planned as the
            // vertex: maths, as a point's `xs` are (#2989).
            if rd.names_coordinates(&self.ar, p) {
                items.push(entry(Role::MathValue.ty()).unwrap_or(Role::MathValue.ty()));
                continue;
            }
            if let Typed::Is(PropType::Is(x) | PropType::ListOf(x)) = rd.ref_type(&self.ar, t, p) {
                // A list of points held as one math (`$f.extrema`): a
                // point for each entry (CORE-REQUESTS row 192).
                let plan = &self.ar.refs[p.index()];
                let x = if plan.entries.is_empty()
                    && plan.prop.is_some_and(|rp| {
                        crate::components::types::POINTS_AS_MATH.contains(&&*rp.name())
                    })
                    && PropType::Is(x).value_kind() == Some(ValueKind::Math)
                {
                    Role::ListPoint.ty()
                } else {
                    x
                };
                // A sequence of a live length named whole: its items are
                // what it makes (its numbers), not the sequence.
                if matches!(
                    x.structure_kind(),
                    Some(crate::components::StructureKind::Repeat { .. })
                ) {
                    let at = rd.static_target(&self.ar, t, p);
                    let made = at.and_then(|(rt, x)| self.made_type(rt, x));
                    items.extend(made.map(|x| entry(x).unwrap_or(x)));
                    continue;
                }
                items.push(entry(x).unwrap_or(x));
            } else if (self.ar.refs[p.index()].steps.iter()).any(|s| matches!(s, Step::Iter(_)))
                && let Some(x) = self.item_named_whole(t, p)
            {
                // A repeat or a collect in an iteration (`$r[2].c`).
                items.push(entry(x).unwrap_or(x));
            }
        }
        // Inputs a reference names (a repeat of them) are their values
        // (REFERENCES-1.11, #5350).
        for i in &mut items[written_items..] {
            if i.is_input()
                && let Some(crate::components::types::StandsIn::IsItsValue { ty, .. }) =
                    i.typing().and_then(|t| t.stands_in)
            {
                *i = entry(ty).unwrap_or(ty);
            }
        }
        // A repeat or a collect written in it makes as many items as it
        // makes when built (#4176): a list of components, read as its
        // values where a value is read (ADR 0041 decision 5).
        // Text written beside it is entries a list of components doesn't
        // hold: then it stays the typed list.
        let text_beside = el.node != NodeId::NONE
            && self
                .dast
                .children(el.node)
                .iter()
                .any(|&n| match self.dast.kind(n) {
                    NodeKind::Text => !self.dast.str(n).trim().is_empty(),
                    NodeKind::Macro => true,
                    _ => false,
                });
        // A written `type` keeps the typed list, its entries the
        // collection's values (#4176, CORE-REQUESTS row 175).
        let collection = !text_beside
            && written.is_none()
            && inputs.is_empty()
            && children.iter().any(|c| {
                matches!(c, Child::Elem(k)
                    if matches!(self.outlined(t).elems[k.index()].body, Body::Repeat { .. } | Body::Collect { .. }))
            });
        let by_element = |i: ComponentType| i.type_decl() == crate::components::TypeDecl::ByElement;
        if collection && items.iter().all(|&i| by_element(i)) {
            return settle(None, &items);
        }
        // Beside other items, each such collection's are of the type it
        // makes (`<sequence length="2"/> 7` is three numbers).
        let composite = |i: ComponentType| {
            by_element(i)
                || matches!(
                    i.structure_kind(),
                    Some(crate::components::StructureKind::Repeat { .. })
                )
        };
        let composites = items.iter().filter(|&&i| composite(i)).count();
        // One whose count reads the list itself is a cycle, found on it as
        // it was (NAMES-1.7).
        if written.is_none() && composites > 0 && !self.counts_by_itself(t, e) {
            let made: Vec<ComponentType> = el
                .children
                .iter()
                .filter_map(|c| match c {
                    Child::Elem(k) => self.made_type_in(t, *k, orders),
                    _ => None,
                })
                .map(|x| entry(x).unwrap_or(x))
                .collect();
            if made.len() == composites
                && (text_beside
                    || !inputs.is_empty()
                    || items.len() > composites
                    || !collection && settle(None, &made).is_ok_and(|s| holds_values(s.ty)))
            {
                items.retain(|&i| !composite(i));
                items.extend(made);
            } else if self.text_in(el.node) {
                // Text beside what is kept whole is no item of its kind,
                // and would not be shown.
                return Err(Error::ListKindsMix {
                    tag: "list".into(),
                    kinds: "group, text".into(),
                    args: Box::default(),
                });
            }
        }
        // An input is an error of its own, a blank in a list of values of
        // any type; alone, the list is of its value's. Beside what is kept
        // whole it would be shown, so there the items don't mix.
        if items.is_empty() {
            items.extend(inputs.first());
        } else if written.is_some() || !settle(None, &items).is_ok_and(|s| holds_values(s.ty)) {
            items.append(&mut inputs);
        }
        // An empty list among numbers or maths, or alone, is a list of
        // maths, as it reads with no type.
        if empties > 0 && settle(None, &items).is_ok_and(|s| items.is_empty() || numeric(s.ty)) {
            let math = settle(None, &[]).map(|s| s.ty)?;
            for _ in 0..empties {
                items.push(entry(math).unwrap_or(math));
            }
        }
        // A number in a tuple is a coordinate of it, and the tuple a math
        // (LISTS-1.6, #5723): a list with one among numbers is of maths.
        if written.is_none()
            && !items.is_empty()
            && self.holds_a_tuple_of_values(el.node)
            && settle(None, &items).is_ok_and(|s| numeric(s.ty))
        {
            let math = settle(None, &[]).map(|s| s.ty)?;
            items.push(entry(math).unwrap_or(math));
        }
        // Text written among components is a math, of no type they share
        // (LISTS-2.5, #4579): counted, as the list of them holds no text.
        // One still holding a collection counts by itself, a cycle; and an
        // item in error has its own error, and no type.
        let text = el.node != NodeId::NONE
            && self.dast.children(el.node).iter().any(|&n| {
                self.dast.kind(n) == NodeKind::Text
                    && self
                        .dast
                        .str(n)
                        .contains(|c: char| c != ',' && !c.is_whitespace())
            });
        // Nor does a `type` that is an object's tag read text (#4693).
        let of_objects = written
            .as_deref()
            .and_then(crate::components::values::list::components_named)
            .is_some();
        if text && of_objects {
            let math = settle(None, &[]).map(|s| s.ty)?;
            items.push(entry(math).unwrap_or(math));
        }
        if text
            && written.is_none()
            && !items
                .iter()
                .any(|&i| composite(i) || i.plays(Role::Refused))
            && settle(None, &items).is_ok_and(|s| s.ty.plays(Role::ItemList))
        {
            let math = settle(None, &[]).map(|s| s.ty)?;
            items.push(entry(math).unwrap_or(math));
        }
        settle(written.as_deref(), &items)
    }

    /// Whether reference `p` names whole a list of components in every case
    /// of a conditional or every option of a select.
    fn cases_of_components(&self, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        let Some(Step::Iface(cid, path)) = plan.steps.last() else {
            return false;
        };
        plan.prop.is_none()
            && plan.entries.is_empty()
            && !path.is_empty()
            && self.settled.choices[cid.index()].branches.iter().all(|&b| {
                matches!(self.rd().iface_hit(b, path), NameHit::One(x)
                    if self.outlined(b).elems[x.index()].component_type.plays(Role::ItemList))
            })
    }

    /// The list of components reference `p` of template `t` names whole, by
    /// names alone, and its template.
    fn item_list_named(&self, t: TemplateId, p: RefId) -> Option<(TemplateId, ElemId)> {
        let plan = &self.ar.refs[p.index()];
        // One item of it by an index is of its items' type too (LISTS-2.5).
        if plan.prop.is_some()
            || plan.entries.len() > 1
            || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return None;
        }
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return None;
        };
        let rt = self.rd().template_up(t, plan.hops);
        let row = &self.outlined(rt).elems[x.index()];
        (row.component_type.plays(Role::ItemList) && self.dast.str(row.node) == "list")
            .then_some((rt, x))
    }

    /// What each sort, shuffle and tally whose record doesn't tell it orders
    /// (`Settled::order_kinds`), once every element is outlined: its
    /// operands may name another, so until none is found.
    pub(super) fn settle_order_kinds(&mut self) {
        let mut unknown = Vec::new();
        for t in (0..self.settled.templates.len()).map(|t| TemplateId::new(t as u32)) {
            for e in ElemId::below(self.outlined(t).elems.len()) {
                let el = &self.outlined(t).elems[e.index()];
                if el.component_type.lists_its_operands()
                    && el.node != NodeId::NONE
                    && self.rd().record_order_kind(t, e).is_none()
                {
                    unknown.push((t, e));
                }
            }
        }
        let mut unknown: Vec<_> = unknown
            .into_iter()
            .map(|(t, e)| {
                let refs = self.order_operands(t, e);
                let rd = Reader::new(self.dast, &self.settled);
                let three = (refs.iter()).any(|&p| rd.names_three(&mut self.ar, t, p, 0));
                ((t, e), refs, three)
            })
            .collect();
        // One that orders another waits for its kind; where none is left
        // that waits for no other, each is as its type alone tells.
        let mut wait = true;
        loop {
            let found: Vec<_> = unknown
                .iter()
                .filter(|((t, _), refs, _)| {
                    let rd = self.rd();
                    let known = |p| {
                        rd.ordered_kind(&self.ar, *t, p).is_some()
                            || !rd.names_ordered_value(&self.ar, *t, p)
                    };
                    !wait || refs.iter().all(|&p| known(p))
                })
                .filter_map(|((t, e), refs, three)| {
                    Some(((*t, *e), self.operands_kind(*t, *e, refs, *three)?))
                })
                .collect();
            if found.is_empty() {
                if !std::mem::take(&mut wait) {
                    break;
                }
                continue;
            }
            unknown.retain(|(at, ..)| found.iter().all(|(f, _)| f != at));
            let points = found.iter().filter(|(_, k)| *k == ValueKind::Point);
            self.settled.point_orders.extend(points.map(|(at, _)| *at));
            self.settled.order_kinds.extend(found);
        }
        // One in a copied container lists what its original does.
        #[allow(clippy::iter_over_hash_type, reason = "each is kept by its own key")]
        for &(t, e) in self.work.clones.of.keys() {
            if self.outlined(t).elems[e.index()]
                .component_type
                .lists_its_operands()
                && let Some(((wt, w), _)) = self.work.clones.origin(t, e)
                && let Some(kind) = (self.rd().record_order_kind(wt, w))
                    .or_else(|| self.settled.order_kinds.get(&(wt, w)).copied())
            {
                self.settled.order_kinds.entry((t, e)).or_insert(kind);
            }
        }
    }

    /// The references among the operands of the sort, shuffle or tally `e`
    /// of template `t`, its `extend`'s among them; a tally's declared
    /// `categories`, which are what it lists, in their place.
    fn order_operands(&mut self, t: TemplateId, e: ElemId) -> Vec<RefId> {
        let el = &self.outlined(t).elems[e.index()];
        let (node, scope) = (el.node, el.name_scope);
        if el.component_type.declares_what_it_lists()
            && let Some(a) = self.dast.attr_peek(node, "categories")
        {
            let d = self.dast;
            let rd = Reader::new(d, &self.settled);
            return d
                .attr_children(a)
                .iter()
                .filter(|&&n| d.kind(n) == NodeKind::Macro)
                .filter_map(|&m| rd.plan_ref_naming(&mut self.ar, t, scope, m).ok())
                .collect();
        }
        self.list_refs(t, e)
    }

    /// The kind of the operands of the sort, shuffle or tally `e` of
    /// template `t`, `refs` the references among them, `three` whether one
    /// names a point of three coordinates; None where one's isn't known.
    fn operands_kind(
        &self,
        t: TemplateId,
        e: ElemId,
        refs: &[RefId],
        three: bool,
    ) -> Option<ValueKind> {
        use crate::compile::read::{joined_kind, literals_kind};
        let el = &self.outlined(t).elems[e.index()];
        let d = self.dast;
        let mut kinds = Vec::new();
        let declared = (el.component_type.declares_what_it_lists())
            .then(|| d.attr_peek(el.node, "categories"))
            .flatten();
        let written = match declared {
            Some(a) => d.attr_children(a),
            None => d.children(el.node),
        };
        for &n in written {
            if d.kind(n) == NodeKind::Text
                && let Some(k) = literals_kind(d.str(n))
            {
                // A category written is its text, and those beside it are
                // listed as theirs.
                if declared.is_some() {
                    return Some(ValueKind::Text);
                }
                kinds.push(k);
            }
        }
        let literals = kinds.len();
        if declared.is_none() {
            for c in &el.children {
                if let Child::Elem(k) = c {
                    let ty = self
                        .made_type(t, *k)
                        .or_else(|| self.rd().elem_author_type(t, *k))?;
                    kinds.push(held_kind(ty)?);
                }
            }
        }
        for &p in refs {
            let rd = self.rd();
            let kind =
                rd.ordered_kind(&self.ar, t, p)
                    .or_else(|| match rd.ref_type(&self.ar, t, p) {
                        Typed::Is(PropType::Is(x) | PropType::ListOf(x)) => held_kind(x),
                        _ => {
                            let plan = &self.ar.refs[p.index()];
                            let Some(&Step::Elem(x)) = plan.steps.last() else {
                                return None;
                            };
                            if plan.prop.is_some() || !plan.entries.is_empty() {
                                return None;
                            }
                            held_kind(self.made_type(rd.template_up(t, plan.hops), x)?)
                        }
                    });
            kinds.push(kind?);
        }
        // A pair written beside a point is one (#4405).
        if kinds[literals..].contains(&ValueKind::Point) {
            let points = kinds[literals..].iter().all(|k| *k == ValueKind::Point);
            // One of other than two coordinates among them: each entry is
            // its point's value, a math (#2989).
            let rd = self.rd();
            let flat = |t: TemplateId, k: ElemId| {
                rd.written_dims(t, k).is_none_or(|d| d == 2)
                    && (!rd.elem(t, k).component_type.is_a_list_of_points()
                        || rd.lists_plane_points(&self.ar, t, k, 0))
            };
            let flat = el.children.iter().all(|c| match c {
                Child::Elem(k) => flat(t, *k),
                _ => true,
            }) && refs.iter().all(|&p| {
                !self.ar.refs[p.index()].entries.is_empty()
                    || (rd.static_target(&self.ar, t, p)).is_none_or(|(rt, x)| flat(rt, x))
            });
            return points.then_some(if flat && !three {
                ValueKind::Point
            } else {
                ValueKind::Math
            });
        }
        (!kinds.contains(&ValueKind::List)).then(|| joined_kind(&kinds))
    }

    /// What the sort or shuffle `el` of template `t`, its reference children
    /// `refs`, orders, where each operand is a component with no value or a
    /// list of them: the first one's type (LISTS-2.5).
    fn component_ordered(&self, t: TemplateId, el: &Elem, refs: &[RefId]) -> Option<ComponentType> {
        let mut held = Vec::new();
        for c in &el.children {
            if let Child::Elem(k) = *c {
                held.push((t, k));
            }
        }
        for &p in refs {
            if self.ar.refs[p.index()].prop.is_some() {
                return None;
            }
            held.push(self.rd().static_target(&self.ar, t, p)?);
        }
        let by_prop = self.sorts_by_prop(el);
        let type_of =
            |&(at, x): &(TemplateId, ElemId)| self.outlined(at).elems[x.index()].component_type;
        if !held.is_empty()
            && held.iter().all(|at| is_drawn_with_a_tail(type_of(at)))
            && self.orders_vectors(el)
        {
            return held.first().map(type_of);
        }
        let mut first = None;
        for (at, x) in held {
            let ty = self.outlined(at).elems[x.index()].component_type;
            // A group of several is one item (LISTS-2.11).
            let group = ty.plays(Role::Group) && self.rd().elem_children(at, x).len() > 1;
            if !is_component(ty)
                && !group
                && !(by_prop && crate::compile::read::read_as_entries(ty))
            {
                return None;
            }
            let item = match ty.plays(Role::ItemList) {
                true => self.rd().item_type(at, x),
                false => Some(ty),
            };
            first = first.or(item);
        }
        first
    }

    /// The type of the entries of the sort or shuffle `e` of template `t`,
    /// its reference children `refs`, where every operand's own type tells
    /// it: points (a vector is read by its displacement), booleans, or
    /// texts. None for any other.
    pub(super) fn order_items(
        &self,
        t: TemplateId,
        e: ElemId,
        refs: &[RefId],
    ) -> Option<ComponentType> {
        let el = &self.outlined(t).elems[e.index()];
        let d = self.dast;
        if d.attr_peek(el.node, "type").is_some()
            || d.children(el.node)
                .iter()
                .any(|&n| d.kind(n) == NodeKind::Text && !d.str(n).trim().is_empty())
        {
            return None;
        }
        if let Some(x) = self.component_ordered(t, el, refs) {
            return Some(x);
        }
        let kind = |ty: ComponentType| {
            if ty.resolve_prop("displacement").is_some() {
                return Some(ValueKind::Point);
            }
            let ty = match ty.type_decl() {
                crate::components::TypeDecl::ListOf(x) => x,
                _ => ty,
            };
            PropType::Is(ty).value_kind()
        };
        let mut kinds = Vec::new();
        for c in &el.children {
            if let Child::Elem(k) = c {
                let ty = self
                    .rd()
                    .elem_author_type(t, *k)
                    .unwrap_or(self.outlined(t).elems[k.index()].component_type);
                kinds.push(kind(ty)?);
            }
        }
        for &p in refs {
            match self.rd().ref_type(&self.ar, t, p) {
                Typed::Is(PropType::Is(x) | PropType::ListOf(x)) => kinds.push(kind(x)?),
                _ => return None,
            }
        }
        let all = |k: ValueKind| !kinds.is_empty() && kinds.iter().all(|&x| x == k);
        if all(ValueKind::Point) {
            Some(Role::ListPoint.ty())
        } else if all(ValueKind::Boolean) {
            Some(Role::BooleanValue.ty())
        } else if all(ValueKind::Text) {
            Some(Role::TextValue.ty())
        } else {
            None
        }
    }

    /// Whether an attribute of an element written in list `e` of template
    /// `t` names the list, not a component written in it (`$l.r`).
    fn counts_by_itself(&self, t: TemplateId, e: ElemId) -> bool {
        let d = self.dast;
        let el = &self.outlined(t).elems[e.index()];
        if el.node == NodeId::NONE || el.name == StrId::NONE {
            return false;
        }
        d.children(el.node)
            .iter()
            .filter(|&&n| d.kind(n) == NodeKind::Element)
            .flat_map(|&n| d.attrs(n))
            .flat_map(|a| d.attr_children(a))
            .any(|&m| {
                let path = d.macro_path(m);
                path.first() == Some(&el.name)
                    && !path.get(1).is_some_and(|&name| {
                        (self.outlined(t).elems.iter()).any(|x| x.name_scope == e && x.name == name)
                    })
            })
    }

    /// Whether a tuple with a reference or a tag among its coordinates is
    /// written in list `node` (`($a, 2) 5`).
    fn holds_a_tuple_of_values(&self, node: NodeId) -> bool {
        if node == NodeId::NONE {
            return false;
        }
        let d = self.dast;
        let (mut depth, mut comma, mut value) = (0i32, false, false);
        for &n in d.children(node) {
            if d.kind(n) != NodeKind::Text {
                value |= depth > 0;
                continue;
            }
            for c in d.str(n).chars() {
                match c {
                    '(' => depth += 1,
                    ')' => {
                        depth -= 1;
                        if depth <= 0 {
                            if comma && value {
                                return true;
                            }
                            (comma, value) = (false, false);
                        }
                    }
                    ',' => comma |= depth > 0,
                    _ => {}
                }
            }
        }
        false
    }

    /// Whether text other than blanks is written in element `node`.
    fn text_in(&self, node: NodeId) -> bool {
        node != NodeId::NONE
            && self.dast.children(node).iter().any(|&n| {
                self.dast.kind(n) == NodeKind::Text && !self.dast.str(n).trim().is_empty()
            })
    }

    /// The type of what repeat or collect `e` of template `t` makes, when
    /// it is one component for each: a collect's `componentType`, the type
    /// of the one component a repeat's iterations hold.
    fn made_type(&self, t: TemplateId, e: ElemId) -> Option<ComponentType> {
        let el = &self.outlined(t).elems[e.index()];
        if let (true, Some(kind)) = (
            el.component_type.type_decl() == crate::components::TypeDecl::ByElement,
            el.component_type.list_entry(),
        ) {
            return Some(crate::compile::stages::plan::item_type(kind));
        }
        let ty = match el.body {
            Body::Collect { component_type, .. } => component_type,
            Body::Repeat { template } => {
                let rd = self.rd();
                let x = rd.one_elem(template)?;
                rd.elem_author_type(template, x)
                    .unwrap_or(self.outlined(template).elems[x.index()].component_type)
            }
            _ => return None,
        };
        (PropType::Is(ty).value_kind().is_some() || is_one_component(ty)).then_some(ty)
    }

    /// [`Self::made_type`] of an item of a list: a sort's or a shuffle's
    /// operands' type where they tell it, and a text or a math for a sequence
    /// of letters or of maths.
    fn made_type_in(
        &self,
        t: TemplateId,
        e: ElemId,
        orders: &SortOperands,
    ) -> Option<ComponentType> {
        let rd = self.rd();
        let el = &self.outlined(t).elems[e.index()];
        let kind = if el.component_type.reads_literals_as_math() {
            let refs = orders.get(&(t, e)).map_or(&[][..], Vec::as_slice);
            if let Some(x) = self.order_items(t, e, refs) {
                return Some(x);
            }
            rd.record_order_kind(t, e)
                .or_else(|| self.settled.order_kinds.get(&(t, e)).copied())
        } else {
            (el.node != NodeId::NONE)
                .then(|| self.dast.attr(el.node, "type"))
                .flatten()
                .and_then(|a| rd.attr_text(a))
                .and_then(|w| match w.trim().to_ascii_lowercase().as_str() {
                    "letters" => Some(ValueKind::Text),
                    "math" => Some(ValueKind::Math),
                    _ => None,
                })
        };
        match kind {
            Some(ValueKind::Text) => Some(Role::TextValue.ty()),
            Some(ValueKind::Math) => Some(Role::MathValue.ty()),
            Some(ValueKind::Number) => Some(Role::Value.ty()),
            Some(ValueKind::Boolean) => Some(Role::BooleanValue.ty()),
            _ => self.made_type(t, e),
        }
    }

    /// The body and the element of the repeat whose value (`$v`) reference
    /// `p` of template `t` names, while the value has no type yet.
    fn untyped_item(&self, t: TemplateId, p: RefId) -> Option<(TemplateId, (TemplateId, ElemId))> {
        let plan = &self.ar.refs[p.index()];
        if !plan.entries.is_empty() {
            return None;
        }
        let (sub, x) = self.rd().static_target(&self.ar, t, p)?;
        let el = &self.outlined(sub).elems[x.index()];
        let item = x.index() == 0 && el.node.is_none() && el.component_type.plays(Role::Item);
        Some((sub, self.outlined(sub).parent.filter(|_| item)?))
    }

    /// The references alone that the `for` of repeat `x` of template `t`
    /// holds, planned; none where it holds anything else.
    fn refs_of_for(&mut self, (t, x): (TemplateId, ElemId)) -> Vec<RefId> {
        let el = &self.outlined(t).elems[x.index()];
        let (node, scope) = (el.attr_node(self.dast, "for"), el.name_scope);
        let macros = crate::compile::stages::plan::refs_of_for(self.dast, node);
        let macros = macros.unwrap_or_default();
        let rd = Reader::new(self.dast, &self.settled);
        let planned = macros
            .iter()
            .map(|&m| rd.plan_ref_naming(&mut self.ar, t, scope, m).ok());
        // One that can't be planned leaves the item's type unknown.
        planned.collect::<Option<Vec<_>>>().unwrap_or_default()
    }

    /// The type of the value of the repeat that reference `p` of template
    /// `t` names, when it is a text or a boolean: as its pieces or its
    /// `type` say, or as what its `for` names holds (`orders`, by the body).
    fn item_of_for(&self, t: TemplateId, p: RefId, orders: &SortOperands) -> Option<ComponentType> {
        use crate::components::EntryKind;
        let (sub, (rt, r)) = self.untyped_item(t, p)?;
        let el = &self.outlined(rt).elems[r.index()];
        let written = (self.dast.attr_peek(el.attr_node(self.dast, "type"), "type"))
            .and_then(|a| self.rd().attr_text(a));
        let kind = match written.as_deref().map(str::trim) {
            Some("text") => Some(EntryKind::Text),
            Some("boolean") => Some(EntryKind::Boolean),
            _ => crate::compile::stages::plan::literal_for(&self.rd(), el),
        };
        let kind = match kind {
            Some(EntryKind::Text) => ValueKind::Text,
            Some(EntryKind::Boolean) => ValueKind::Boolean,
            Some(_) => return None,
            None if written.is_some() => return None,
            None => {
                let mut kinds = orders.get(&(sub, ElemId::new(0)))?.iter().map(|&q| {
                    let whole = self.values_named_whole(rt, q);
                    if let Some(x) = whole {
                        return PropType::Is(x).value_kind();
                    }
                    let rd = self.rd();
                    let entry = || match rd.one_entry_kind(&self.ar, rt, q)? {
                        EntryKind::Text => Some(ValueKind::Text),
                        EntryKind::Boolean => Some(ValueKind::Boolean),
                        _ => None,
                    };
                    let ordered = rd.ordered_items_kind(&self.ar, rt, q).or_else(entry);
                    ordered.or_else(|| match rd.ref_type(&self.ar, rt, q) {
                        Typed::Is(PropType::Is(x) | PropType::ListOf(x)) => {
                            PropType::Is(x).value_kind()
                        }
                        _ => None,
                    })
                });
                let first = kinds.next()??;
                kinds.all(|k| k == Some(first)).then_some(first)?
            }
        };
        match kind {
            ValueKind::Text => Some(Role::TextValue.ty()),
            ValueKind::Boolean => Some(Role::BooleanValue.ty()),
            _ => None,
        }
    }

    /// What a `<collect>`, repeat or select of several that reference `p`
    /// of template `t` names whole holds, when it is a text or a boolean:
    /// what each of its items is.
    fn values_named_whole(&self, t: TemplateId, p: RefId) -> Option<ComponentType> {
        let item = self.item_named_whole(t, p)?;
        matches!(
            PropType::Is(item).value_kind(),
            Some(ValueKind::Text | ValueKind::Boolean)
        )
        .then_some(item)
    }

    /// The type of each item of the collect, repeat or select of several
    /// that reference `p` of template `t` names whole.
    fn item_named_whole(&self, t: TemplateId, p: RefId) -> Option<ComponentType> {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let (rt, x) = (self.rd().read_target(&self.ar, t, p)).or_else(|| {
            // An iteration is the one component it holds.
            (matches!(plan.steps.last(), Some(Step::Iter(_))))
                .then(|| self.rd().target_in_iterations(&self.ar, t, p))?
        })?;
        match self.outlined(rt).elems[x.index()].body {
            Body::Collect { component_type, .. } => Some(component_type),
            Body::Repeat { .. } | Body::Choice(_) => self.rd().collection_item(rt, x),
            _ => None,
        }
    }

    /// What each iteration of the repeat, or each pick of the select, that
    /// reference `p` of template `t` names whole holds, when that is one
    /// component with no value (an atom, a paragraph, a line).
    fn components_named_whole(&self, t: TemplateId, p: RefId) -> Option<ComponentType> {
        // A collect named whole isn't shown again in a list yet.
        let (rt, x) = self.rd().read_target(&self.ar, t, p)?;
        if matches!(
            self.outlined(rt).elems[x.index()].body,
            Body::Collect { .. }
        ) {
            return None;
        }
        // A list made in a case of what it names holds points and vectors
        // too, each drawn where the list is (#3840).
        let in_case = self.dast.is_case_list_node(self.ar.refs[p.index()].node);
        self.item_named_whole(t, p)
            .filter(|&item| is_one_component(item) || in_case && is_drawn(item))
    }

    /// A repeat written in list `e` of template `t` whose iterations each
    /// hold a repeat, a collect or a list would make the list's items lists: an
    /// error at the repeat, boxed (LISTS-2.11), as a reference to one is.
    /// So is one whose iterations each hold a component and text beside it,
    /// in a list of values: several items, of which the text would be left
    /// out.
    fn repeats_of_collections(&mut self, t: TemplateId, e: ElemId) {
        let kids: Vec<ElemId> = self.rd().elem_children(t, e);
        let own = self.outlined(t).elems[e.index()].component_type;
        let values = !own.plays(Role::ItemList) && own.list_entry().is_some();
        for k in kids {
            let row = &self.outlined(t).elems[k.index()];
            // A collect of lists likewise (LISTS-2.11).
            if let Body::Collect { component_type, .. } = row.body
                && row.node != NodeId::NONE
                && component_type.def().children.kind == crate::components::ChildrenKind::List
                && crate::components::values::list::is_settled_list(component_type)
            {
                let shown = format!("`<{}>`", self.dast.str(row.node));
                let name = match row.name {
                    StrId::NONE => "name",
                    name => self.dast.strings.get(name).trim(),
                }
                .to_string();
                self.boxes.box_in_place(
                    &self.settled.templates,
                    &mut self.tables,
                    t,
                    k,
                    Error::CollectOfLists(shown, format!("${name}")),
                );
                continue;
            }
            let (node, &Body::Repeat { template }) = (row.node, &row.body) else {
                continue;
            };
            // An input's cells are no items (a `<matrixInput>`): it is an
            // error of its own as an item is read (REFERENCES-1.11).
            if row.component_type.is_input() {
                continue;
            }
            // Iterations that each hold an input stand for no value: an
            // error at the input, once. A list of values reports it as it
            // reads its items, a blank for each.
            if let Some((mark, input)) = self.one_input(template)
                && node != NodeId::NONE
            {
                if values {
                    continue;
                }
                let list = self.outlined(t).elems[e.index()].node;
                self.boxes.box_in_place(
                    &self.settled.templates,
                    &mut self.tables,
                    t,
                    k,
                    Error::AtNode {
                        mark,
                        error: Box::new(Error::InputNotShown {
                            input: input.into(),
                            tag: crate::compile::stages::lint::tag_written(self.dast, list),
                        }),
                    },
                );
                continue;
            }
            let mixed = values && self.rd().holds_text_beside(template);
            let nested = self.repeats_collections(t, k);
            if (nested || mixed) && node != NodeId::NONE {
                let shown = format!("`<{}>`", self.dast.str(node));
                self.boxes.box_in_place(
                    &self.settled.templates,
                    &mut self.tables,
                    t,
                    k,
                    if nested {
                        Error::RepeatOfLists(shown)
                    } else {
                        Error::Unsupported(format!(
                            "{shown} in a list of values, each of its iterations a component and text beside it: write one of them, or each in a tag"
                        ))
                    },
                );
            }
        }
    }

    /// Whether element `k` of template `t` is a repeat whose iterations each
    /// hold an input and nothing else: one item in error.
    fn repeats_an_input(&self, t: TemplateId, k: ElemId) -> bool {
        let row = &self.outlined(t).elems[k.index()];
        matches!(row.body, Body::Repeat { template }
            if !row.component_type.is_input() && self.one_input(template).is_some())
    }

    /// Each input that is all a case or an option of a choice written in
    /// list `e` of template `t` holds stands for no value: an error at the
    /// input, and in its place a blank, of the type of the other cases or
    /// items (LISTS-2.5, REFERENCES-1.11, #4575).
    fn blank_inputs_in_cases(&mut self, t: TemplateId, e: ElemId) {
        let kids = self.rd().elem_children(t, e);
        let mut todo: Vec<(TemplateId, ElemId)> = kids.iter().map(|&k| (t, k)).collect();
        let mut inputs = Vec::new();
        let mut others = Vec::new();
        while let Some((ct, x)) = todo.pop() {
            let Body::Choice(cid) = self.outlined(ct).elems[x.index()].body else {
                others.extend(self.rd().elem_author_type(ct, x));
                continue;
            };
            for &b in &self.settled.choices[cid.index()].branches {
                match (self.one_input(b), self.rd().one_elem(b)) {
                    (Some(input), Some(x)) => inputs.push((b, x, input)),
                    (None, Some(x)) => todo.push((b, x)),
                    _ => {}
                }
            }
        }
        let list = self.outlined(t).elems[e.index()].node;
        for (b, x, (mark, input)) in inputs {
            let error = Error::AtNode {
                mark,
                error: Box::new(Error::InputNotShown {
                    input: input.into(),
                    tag: match list {
                        NodeId::NONE => "list".into(),
                        n => crate::compile::stages::lint::tag_written(self.dast, n),
                    },
                }),
            };
            self.boxes
                .box_in_place(&self.settled.templates, &mut self.tables, b, x, error);
            let value = others.first().copied().or_else(|| {
                let kind = PropType::Is(ComponentType::from_tag(input)?).value_kind()?;
                Some(match kind {
                    ValueKind::Text => Role::TextValue.ty(),
                    ValueKind::Boolean => Role::BooleanValue.ty(),
                    _ => Role::MathValue.ty(),
                })
            });
            let p = self
                .ar
                .push_ref(RefPlan::written(0, vec![Step::Nothing], None, mark));
            let blank = self.add_synthetic(b, value.unwrap_or(Role::MathValue.ty()), StrId::NONE);
            self.outlined_mut(b).elems[blank.index()].extend = Some(p);
            self.work.to_plan.push((b, blank));
            for c in &mut self.outlined_mut(b).children {
                if matches!(c, Child::Elem(k) if *k == x) {
                    *c = Child::Elem(blank);
                }
            }
        }
    }

    /// The input that is all template `t` holds, alone or as a group's one
    /// component: where it is written, and its tag.
    fn one_input(&self, t: TemplateId) -> Option<(NodeId, &'static str)> {
        let rd = self.rd();
        let e = rd.one_elem(t)?;
        let el = &self.outlined(t).elems[rd.stands_in_element(t, e).unwrap_or(e).index()];
        (el.component_type.is_input() && el.node != NodeId::NONE)
            .then(|| (el.node, el.component_type.tag()))
    }

    /// Whether element `k` of template `t` is a repeat whose iterations
    /// each hold a repeat, a collect or a list, written or named.
    fn repeats_collections(&mut self, t: TemplateId, k: ElemId) -> bool {
        if self.repeats_written_collections(t, k) {
            return true;
        }
        let Body::Repeat { template } = self.outlined(t).elems[k.index()].body else {
            return false;
        };
        match self.only_child(template) {
            Some(Child::Macro(id)) => self.child_names_a_collection(template, ROOT_SCOPE, id),
            _ => false,
        }
    }

    /// Whether element `k` of template `t` is a repeat whose iterations
    /// each hold a repeat, a collect or a list written in it.
    fn repeats_written_collections(&self, t: TemplateId, k: ElemId) -> bool {
        let row = &self.outlined(t).elems[k.index()];
        // A matrix input is a repeat of its rows' boxes, and has an error
        // of its own (REFERENCES-1.11).
        let &Body::Repeat { template } = &row.body else {
            return false;
        };
        if row.component_type.is_input() || self.repeats_several(t, k) {
            return false;
        }
        let elems = &self.outlined(template).elems;
        (elems.iter()).any(|el| matches!(el.body, Body::Repeat { .. } | Body::Collect { .. }))
            || matches!(self.only_child(template), Some(Child::Elem(x))
                if self.is_a_collection(&elems[x.index()]))
    }

    /// Whether element `k` of template `t` is a repeat whose iterations each
    /// hold several components: one item each, whatever they are.
    fn repeats_several(&self, t: TemplateId, k: ElemId) -> bool {
        let row = &self.outlined(t).elems[k.index()];
        let &Body::Repeat { template } = &row.body else {
            return false;
        };
        let held = |c: &&Child| matches!(c, Child::Elem(_)) && !self.rd().uncounted(template, c);
        !row.component_type.is_input()
            && self.outlined(template).children.iter().filter(held).count() > 1
    }

    /// The one child of template `t`, spaces aside.
    fn only_child(&self, t: TemplateId) -> Option<Child> {
        held::lone(self.rd().components(t, &self.outlined(t).children)).cloned()
    }

    /// Whether element `e` of template `t` is a `<list>` with no `type`,
    /// no `extend` and nothing written in it.
    fn is_empty_untyped_list(&self, t: TemplateId, e: ElemId) -> bool {
        empty_untyped(self.rd(), &self.outlined(t).elems[e.index()])
    }

    /// The list element `e` of template `t` is written in, when it is a
    /// `<list>`'s child.
    fn parent_list(&self, t: TemplateId, e: ElemId) -> Option<ElemId> {
        let tpl = self.outlined(t);
        let p = ElemId::below(tpl.elems.len()).find(|&p| {
            tpl.elems[p.index()]
                .children
                .iter()
                .any(|c| matches!(c, Child::Elem(x) if *x == e))
        })?;
        let node = tpl.elems[p.index()].node;
        (node != NodeId::NONE && self.dast.str(node) == "list").then_some(p)
    }

    /// Whether `$ref` child `id` of template `t`, in `scope`, names whole a
    /// repeat, a collect or a list.
    fn child_names_a_collection(&mut self, t: TemplateId, scope: ElemId, id: RefChildId) -> bool {
        let m = self.outlined(t).ref_children[id.index()].node;
        let n = self.ar.refs.len();
        let p = Reader::new(self.dast, &self.settled)
            .plan_ref_naming(&mut self.ar, t, scope, m)
            .ok()
            .filter(|&p| {
                let q = &self.ar.refs[p.index()];
                q.prop.is_none() && q.entries.is_empty()
            });
        let named = p
            .and_then(|p| self.rd().static_target(&self.ar, t, p))
            .is_some_and(|(rt, x)| self.is_a_collection(&self.outlined(rt).elems[x.index()]));
        self.ar.truncate_refs(n);
        named
    }

    /// Whether `el` is a repeat, a collect or a list, settled or not.
    fn is_a_collection(&self, el: &Elem) -> bool {
        use crate::compile::stages::plan::is_value_list;
        matches!(el.body, Body::Repeat { .. } | Body::Collect { .. })
            || is_value_list(el.component_type, false)
            || is_value_list(el.component_type, true)
            || el.component_type.tag() == "list"
            || el.node != NodeId::NONE && self.dast.str(el.node) == "list"
    }

    /// A list of components written to extend or copy another (`<list
    /// extend="$l"/>` of one of lines): a container's copy, known as one
    /// only now that both have settled, so its clones are made with the
    /// others' (COPIES-1.1).
    fn copy_items(&mut self, t: TemplateId, e: ElemId, refs: &[RefId]) {
        if self.is_container_copy(t, e)
            && refs.iter().any(|&p| {
                self.cases_of_components(p)
                    || self.ar.refs[p.index()].entries.is_empty()
                        && self
                            .rd()
                            .static_target(&self.ar, t, p)
                            .is_some_and(|(rt, r)| {
                                (rt, r) != (t, e)
                                    && self.outlined(rt).elems[r.index()]
                                        .component_type
                                        .plays(Role::ItemList)
                            })
            })
        {
            self.container_copies.push((t, e));
            self.outlined_mut(t).elems[e.index()].clones_pending = true;
        }
    }

    /// A list of values written to copy one with components written in it
    /// (`<list copy="$l"/>` of `<list>1 <math>y</math></list>`): its
    /// entries are clones of those, not the source's own (COPIES-1.1,
    /// #4438), made with the container copies'.
    fn copy_components_written(&mut self, t: TemplateId, e: ElemId) {
        let el = &self.outlined(t).elems[e.index()];
        if !el.copy.unlinked() || el.cloned || el.node == NodeId::NONE {
            return;
        }
        let Some(m) = self
            .dast
            .attr_peek(el.node, "extend")
            .and_then(|a| self.rd().single_macro(a))
        else {
            return;
        };
        if let Some((rt, r)) = self.whole_target(t, el.name_scope, m)
            && let (rt, r) = self.list_extended(rt, r)
            && (rt, r) != (t, e)
            && (self.ref_copies.contains(&(rt, r))
                || self.outlined(rt).elems[r.index()]
                    .children
                    .iter()
                    .any(|c| matches!(c, Child::Elem(_))))
        {
            self.ref_copies.insert((t, e));
            self.container_copies.push((t, e));
            self.outlined_mut(t).elems[e.index()].clones_pending = true;
        }
    }

    /// The list that list `r` of template `t` is, where it is an extend of
    /// one in the same template, whose components are the ones it shows
    /// (COPIES-2.1); else itself.
    pub(super) fn list_extended(&mut self, t: TemplateId, r: ElemId) -> (TemplateId, ElemId) {
        let mut at = (t, r);
        for _ in 0..32 {
            let el = &self.outlined(at.0).elems[at.1.index()];
            let d = self.dast;
            // By what it writes: one settled as another list no longer
            // holds its extend.
            if el.node == NodeId::NONE
                || el.copy != crate::dast::CopyKind::Extend
                || el.children.iter().any(|c| matches!(c, Child::Elem(_)))
            {
                break;
            }
            let scope = el.name_scope;
            let Some(m) = d
                .attr_peek(el.node, "extend")
                .and_then(|a| self.rd().single_macro(a))
            else {
                break;
            };
            match self.whole_target(at.0, scope, m) {
                Some((xt, x))
                    if xt == t && x != r && {
                        let ty = self.outlined(xt).elems[x.index()].component_type;
                        ty.lists_entries() || crate::components::is_choice_input(ty)
                    } =>
                {
                    at = (xt, x);
                }
                _ => break,
            }
        }
        at
    }

    /// The `<group>` children of list `e` of template `t` that are lists
    /// (LISTS-2.11): one holding text that splits into several pieces, or
    /// one reference to a repeat, a collect or a list of values.
    fn groups_that_are_lists(&mut self, t: TemplateId, e: ElemId) -> Vec<ElemId> {
        let d = self.dast;
        let kids: Vec<ElemId> = self.rd().elem_children(t, e);
        let mut out = Vec::new();
        for g in kids {
            let row = &self.outlined(t).elems[g.index()];
            let ty = row.component_type;
            if ty.type_decl() != crate::components::TypeDecl::ByElement
                || ty.structure_kind().is_none()
                || !matches!(row.body, Body::Plain)
                || ty.plays(Role::ItemList)
            {
                continue;
            }
            let content: Vec<Child> = row
                .children
                .iter()
                .filter(|c| match c {
                    Child::Text(id) => !d.strings.get(*id).trim().is_empty(),
                    _ => true,
                })
                .cloned()
                .collect();
            let scope = g;
            let is_list = match content[..] {
                [Child::Text(id)] => {
                    crate::components::values::list::split_pieces(d.strings.get(id))
                        .iter()
                        .filter(|p| !p.trim().is_empty())
                        .count()
                        > 1
                }
                [Child::Macro(id)] => self.child_names_a_collection(t, scope, id),
                // A copy of a repeat or a collect, rebuilt where it is
                // written (`$r`, COPIES-1.10).
                [Child::Elem(k)] => matches!(
                    self.outlined(t).elems[k.index()].body,
                    Body::Repeat { .. } | Body::Collect { .. }
                ),
                _ => false,
            };
            if is_list {
                out.push(g);
            }
        }
        out
    }

    /// Whether a reference written in list `e`, or the one it extends, names an entry of a list
    /// whose type isn't settled yet, which planning refuses until it is.
    fn names_an_unsettled_entry(&mut self, t: TemplateId, e: ElemId) -> bool {
        let d = self.dast;
        let el = &self.outlined(t).elems[e.index()];
        let (node, scope) = (el.node, el.name_scope);
        let rd = Reader::new(self.dast, &self.settled);
        let extended = (d.attr_peek(node, "extend"))
            .and_then(|a| rd.single_macro(a))
            .filter(|&m| d.macro_has_index(m));
        let macros: Vec<NodeId> = (d.children(node).iter().copied())
            .filter(|&n| d.kind(n) == NodeKind::Macro)
            .chain(extended)
            .collect();
        macros.into_iter().any(|m| {
            matches!(rd.plan_ref_naming(&mut self.ar, t, scope, m),
                Err(crate::error::Error::Unsupported(why)) if why.ends_with("read before its type is settled"))
        })
    }

    /// The reference element `n`, a `<group>` that writes nothing of its own
    /// but a `name`, extends or copies.
    fn group_from(&self, n: NodeId) -> Option<NodeId> {
        self.rd().bare_group_of(n, &["extend", "copy"])
    }

    /// Whether reference `p` of template `t` names a group of one, which an
    /// item of a list made from it stands for (LISTS-2.4, #5350).
    fn names_group_of_one(&self, t: TemplateId, p: RefId) -> bool {
        let rd = self.rd();
        rd.static_target(&self.ar, t, p).is_some_and(|(rt, re)| {
            let from = &self.outlined(rt).elems[re.index()];
            from.component_type.plays(Role::Group)
                && (rd.stands_in_element(rt, re).is_some()
                    || from.node != NodeId::NONE && lone_reference(self.dast, from.node).is_some())
        })
    }

    /// What reference `m`, read from `scope` of template `t`, names; through
    /// a copy or an extend of a container that holds nothing yet (`$c.l` of
    /// `<section copy="$s" name="c"/>`), what the name is in its source,
    /// which is of the type the copy's will be. None where it names nothing.
    fn named_or_in_source(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
        depth: u32,
    ) -> Option<RefId> {
        let d = self.dast;
        let rd = Reader::new(d, &self.settled);
        let (template, elem) = match rd.plan_ref_naming(&mut self.ar, t, scope, m) {
            Ok(p) => return Some(p),
            Err(Error::AwaitsClones { template, elem }) => (template, elem),
            Err(_) => return None,
        };
        if template != t.get() || depth > 16 || d.macro_has_index(m) {
            return None;
        }
        let copy = ElemId::new(elem);
        let same = |a, b| d.strings.get(a).trim() == d.strings.get(b).trim();
        let name = self.outlined(t).elems[copy.index()].name;
        let path = d.macro_path(m);
        let after = path.iter().position(|&s| same(s, name))? + 1;
        // The source of a copy, one written in the same template.
        let mut plan = None;
        let mut at = copy;
        for &name in &path[after..] {
            at = loop {
                if let Some(x) = self.rd().child_named(t, at, name).ok()? {
                    break x;
                }
                if !self.outlined(t).elems[at.index()].clones_pending {
                    return None;
                }
                let (scope, m) = self.extend_written(t, at)?;
                let q = self.named_or_in_source(t, scope, m, depth + 1)?;
                let of = &self.ar.refs[q.index()];
                let Some(&Step::Elem(source)) = of.steps.last() else {
                    return None;
                };
                if of.prop.is_some() || of.hops > 0 || of.steps.len() > 1 || source == at {
                    return None;
                }
                plan = Some(of.clone());
                at = source;
            };
        }
        let mut plan = plan?;
        plan.steps = vec![Step::Elem(at)];
        plan.node = m;
        Some(self.ar.push_ref(plan))
    }

    /// The references `<list>` `e` of template `t` reads as items: its
    /// children's and its `extend`'s, each planned from where it is.
    pub(super) fn list_refs(&mut self, t: TemplateId, e: ElemId) -> Vec<RefId> {
        let d = self.dast;
        let el = &self.outlined(t).elems[e.index()];
        let (node, scope) = (el.node, el.name_scope);
        // A group or a select of one option holding one reference and
        // nothing else is an item of that reference's type (#5730).
        let mut macros: Vec<NodeId> = d
            .children(node)
            .iter()
            .copied()
            .filter_map(|n| match d.kind(n) {
                NodeKind::Macro => Some(n),
                NodeKind::Element => lone_reference(d, n),
                _ => None,
            })
            .collect();
        if let Some(a) = d.attr_peek(node, "extend")
            && let Some(m) = self.rd().single_macro(a)
        {
            macros.push(m);
        }
        let made: Vec<NodeId> = (d.children(node).iter())
            .filter_map(|&n| self.group_from(n))
            .collect();
        let mut out = Vec::new();
        for m in made {
            let rd = Reader::new(self.dast, &self.settled);
            if let Ok(p) = rd.plan_ref_naming(&mut self.ar, t, scope, m)
                && self.names_group_of_one(t, p)
            {
                out.push(p);
            }
        }
        for m in macros {
            let planned = self.named_or_in_source(t, scope, m, 0);
            let rd = Reader::new(self.dast, &self.settled);
            let Some(p) = planned else {
                // A select of several gives each pick as an item.
                out.extend(
                    rd.select_picks(&mut self.ar, t, scope, m)
                        .unwrap_or_default(),
                );
                continue;
            };
            // An answer's whole record of several responses is an item
            // each, of its response's type (#3706).
            let n = rd
                .record_responses(&self.ar, t, p)
                .map_or(0, |(made, _)| made.len());
            if n == 0 {
                // A pick that is a group is of the type of what that holds.
                let q = rd.through_picks_of_one(&mut self.ar, t, p).unwrap_or(p);
                let p = if self.names_group_of_one(t, q) { q } else { p };
                let rd = Reader::new(self.dast, &self.settled);
                out.push(rd.sequence_of_an_iteration(&mut self.ar, t, p));
            }
            for k in 1..=n {
                if let Some(one) = rd.record_entry(&self.ar, t, p, k) {
                    out.push(self.ar.push_ref(one));
                }
            }
        }
        out
    }
}

/// Whether what is of type `ty` is one component with no value (an atom, a
/// paragraph, a line): no value, and no collection or group.
fn is_one_component(ty: ComponentType) -> bool {
    PropType::Is(ty).value_kind().is_none()
        && ty.structure_kind().is_none()
        && ty.list_item_type().is_none()
        && !ty.lists_items()
        && !ty.plays(Role::Refused)
        && !crate::components::values::list::is_list(ty)
}

/// Whether what is of type `ty` is drawn in a graph and has a value too: a
/// point, a vector.
pub(super) fn is_drawn(ty: ComponentType) -> bool {
    ty.is_graphical() && PropType::Is(ty).value_kind().is_some()
}

/// The references each sort or shuffle orders, by where it is.
type SortOperands = HashMap<(TemplateId, ElemId), Vec<RefId>>;

/// The kind of value a component of type `ty` is, or each entry of it
/// where it is a list of one kind.
fn held_kind(ty: ComponentType) -> Option<ValueKind> {
    if ty.is_a_list_of_points() {
        return Some(ValueKind::Point);
    }
    let ty = match ty.type_decl() {
        crate::components::TypeDecl::ListOf(x) => x,
        _ => match ty.list_entry() {
            Some(kind) if ty.lists_entries() => crate::compile::stages::plan::item_type(kind),
            _ => ty,
        },
    };
    PropType::Is(ty).value_kind()
}

/// Whether a component of type `ty` is one a list of components, or a
/// `<sort>` or `<shuffle>` of them, holds as itself (LISTS-2.5): an
/// object or content with no value of its own, or such a list.
fn is_component(ty: ComponentType) -> bool {
    use crate::components::types::TypeKind;
    ty.plays(Role::ItemList)
        || (ty.response().is_none()
            // A function is one, not its list of extrema (LISTS-1.8, #5639).
            && (ty.list_entry().is_none() || ty.is_function())
            // No value a sort compares (a point's coordinates).
            && PropType::Is(ty).value_kind().is_none()
            && ty.resolve_prop("displacement").is_none()
            && ty
                .typing()
                .is_some_and(|t| matches!(t.kind, TypeKind::Object | TypeKind::Content)))
}

/// Whether `el` is a `<list>` with no `type`, no `extend` and nothing
/// written in it but others like it (LISTS-1.8): it adds no type to a list
/// it is in.
fn empty_untyped(rd: Reader<'_>, el: &Elem) -> bool {
    let d = rd.dast;
    el.node != NodeId::NONE
        && d.kind(el.node) == NodeKind::Element
        && nothing_in_list(rd.dast, el.node)
}

/// [`empty_untyped`] of the element written at `node`.
fn nothing_in_list(d: &Dast, node: NodeId) -> bool {
    d.str(node) == "list"
        && d.attr_peek(node, "type").is_none()
        && d.attr_peek(node, "extend").is_none()
        && d.children(node).iter().all(|&n| match d.kind(n) {
            NodeKind::Text => d.str(n).trim().is_empty(),
            NodeKind::Element => nothing_in_list(d, n),
            _ => false,
        })
}

/// Whether `el` is a `<list>` with no `type` that holds inputs and nothing
/// else, which are of no type among the items of a list it is written in.
fn only_inputs(rd: Reader<'_>, t: TemplateId, el: &Elem) -> bool {
    let d = rd.dast;
    el.node != NodeId::NONE
        && d.str(el.node) == "list"
        && ["type", "extend"]
            .iter()
            .all(|a| d.attr_peek(el.node, a).is_none())
        && d.children(el.node)
            .iter()
            .all(|&n| d.kind(n) == NodeKind::Element || d.str(n).trim().is_empty())
        && !el.children.is_empty()
        && el.children.iter().all(|c| match c {
            Child::Elem(x) => {
                let x = rd.stands_in_element(t, *x).unwrap_or(*x);
                rd.outlined(t).elems[x.index()].component_type.is_input()
            }
            _ => false,
        })
}

/// Whether `ty` is a list of values: maths, numbers, texts or booleans.
fn holds_values(ty: ComponentType) -> bool {
    use crate::components::EntryKind;
    numeric(ty) || matches!(ty.list_entry(), Some(EntryKind::Text | EntryKind::Boolean))
}

/// Whether `ty` is a list of numbers or of maths, which an empty list with
/// no `type` joins as a list of maths.
fn numeric(ty: ComponentType) -> bool {
    use crate::components::EntryKind;
    matches!(ty.list_entry(), Some(EntryKind::Number | EntryKind::Math))
}

/// What the items of list of components `el` are by the `type` written on
/// it.
fn components_written(rd: Reader<'_>, el: &Elem) -> Option<ComponentType> {
    let a = rd.dast.attr_peek(el.attr_node(rd.dast, "type"), "type")?;
    crate::components::values::list::components_named(&rd.attr_text(a)?)
}

/// What the items of each list of components are.
type HeldItems = HashMap<(TemplateId, ElemId), ComponentType>;

/// The `type` each list that extends another takes from it.
type SourceTypes = HashMap<(TemplateId, ElemId), String>;

/// The one reference element `n` holds, where it is a `<group>` or a
/// `<select>` of one `<option>` written with no attribute and holding that
/// reference, blank text and `<setup>`s alone: an item of the reference's
/// type in a list (#5730, #5350).
fn lone_reference(d: &crate::dast::Dast, n: NodeId) -> Option<NodeId> {
    let one = |n: NodeId| {
        let mut found = None;
        for &c in d.children(n) {
            match d.kind(c) {
                NodeKind::Text if d.str(c).trim().is_empty() => {}
                NodeKind::Macro if found.is_none() => found = Some(c),
                NodeKind::Element if d.str(c) == "setup" => {}
                _ => return None,
            }
        }
        found
    };
    if d.kind(n) != NodeKind::Element || d.attrs(n).next().is_some() {
        return None;
    }
    match d.str(n) {
        "group" => one(n),
        "select" => {
            let mut option = None;
            for &c in d.children(n) {
                match d.kind(c) {
                    NodeKind::Text if d.str(c).trim().is_empty() => {}
                    NodeKind::Element
                        if option.is_none()
                            && d.str(c) == "option"
                            && d.attrs(c).next().is_none() =>
                    {
                        option = Some(c)
                    }
                    _ => return None,
                }
            }
            one(option?)
        }
        _ => None,
    }
}
