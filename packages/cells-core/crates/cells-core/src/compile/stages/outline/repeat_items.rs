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
                // The references beside the literals are typed with them,
                // unless `type` types every item.
                let macros: Vec<NodeId> = self
                    .dast
                    .attr_peek(node, "for")
                    .map(|a| {
                        self.dast
                            .attr_children(a)
                            .iter()
                            .copied()
                            .filter(|&n| self.dast.kind(n) == NodeKind::Macro)
                            .collect()
                    })
                    .unwrap_or_default();
                if !macros.is_empty() {
                    self.check_for_types(t, e, name_scope, node, &macros);
                }
                let item = crate::compile::stages::plan::item_type(kind);
                let it = &mut self.outlined_mut(sub).elems[0];
                it.component_type = item;
                it.planned_as = item;
                // A sequence whose length follows a value is read by the
                // iteration's index, a cell.
                if self.names_counted(t, name_scope, &macros) {
                    self.index_beside_item(sub);
                }
                continue;
            }
            // Over several references (`for="$l $m8 $m7"`), a value of
            // the type their items share, each list spliced in place and
            // each group's items in its place (REPEATS-2.1); items of
            // several types are an error at `for`.
            let several = Reader::new(self.dast, &self.settled).several_refs_for(
                &mut self.ar,
                t,
                name_scope,
                node,
            );
            if let Some(macros) = several {
                // Items that are content (a `<p>`, a group of several):
                // the item is the case of its iteration, item `k`'s
                // components shown again (ADR 0144).
                if !self.tables[t.index()].is_box(e)
                    && let Some(items) = self.content_items(t, e, name_scope, &macros)
                {
                    if let Err(error) = self.item_cases(sub, &items, None, None) {
                        self.boxes.box_in_place(
                            &self.settled.templates,
                            &mut self.tables,
                            t,
                            e,
                            error,
                        );
                    }
                    self.ar.forget_walks();
                    continue;
                }
                if let Some(kind) = self.check_for_types(t, e, name_scope, node, &macros) {
                    let item = crate::compile::stages::plan::item_type(kind);
                    let it = &mut self.outlined_mut(sub).elems[0];
                    it.component_type = item;
                    it.planned_as = item;
                    if self.names_counted(t, name_scope, &macros) {
                        self.index_beside_item(sub);
                    }
                } else if !self.tables[t.index()].is_box(e)
                    && let Some(set) = self.record_set(t, e, name_scope, &macros)
                {
                    self.settled.record_sets.insert(sub, set);
                    self.ar.forget_walks();
                } else if !self.tables[t.index()].is_box(e)
                    && let Some((refs, types, ty)) = self.object_items(t, e, name_scope, &macros)
                {
                    if Self::shown_as_cases(&types) {
                        if let Err(error) = self.item_cases(sub, &refs, None, Some(ty)) {
                            self.boxes.box_in_place(
                                &self.settled.templates,
                                &mut self.tables,
                                t,
                                e,
                                error,
                            );
                        }
                        self.ar.forget_walks();
                        continue;
                    }
                    // Components of one object type (`for="$A $B"` of
                    // points): an item of that type (REPEATS-2.1).
                    let it = &mut self.outlined_mut(sub).elems[0];
                    it.component_type = ty;
                    it.planned_as = ty;
                    self.settled.chosen_items.insert(sub);
                    self.ar.forget_walks();
                }
                continue;
            }
            let Some(m) = self
                .dast
                .attr_peek(node, "for")
                .and_then(|a| self.rd().single_macro(a))
            else {
                continue;
            };
            // A reference that names nothing: no iterations, its item
            // nothing an extend checks (DIAGNOSTICS-2.4).
            let n = self.ar.refs.len();
            let named = Reader::new(self.dast, &self.settled).plan_ref_naming(
                &mut self.ar,
                t,
                name_scope,
                m,
            );
            // Or a group whose every reference names nothing.
            let names_nothing = match named {
                Err(Error::UnknownName(_)) => true,
                Err(_) => false,
                Ok(p) => {
                    let plan = &self.ar.refs[p.index()];
                    plan.prop.is_none()
                        && plan.entries.is_empty()
                        && self
                            .rd()
                            .static_target(&self.ar, t, p)
                            .is_some_and(|(rt, g)| self.holds_only_nothing(rt, g))
                }
            };
            self.ar.truncate_refs(n);
            if names_nothing {
                self.items_of_nothing.insert(sub);
                continue;
            }
            // Over a `<select>`, the component each pick holds, of the type
            // every option's one component has (REPEATS-2.1).
            if let Some((p, cid)) = Reader::new(self.dast, &self.settled).plan_whole_select(
                &mut self.ar,
                t,
                name_scope,
                m,
            ) {
                crate::compile::read::record_read(&mut self.work.reads, t, e, p);
                let types = self.rd().option_types(cid);
                let mut distinct: Vec<&str> = types
                    .iter()
                    .map(|ty| ty.map_or("content", |ty| ty.tag()))
                    .collect();
                distinct.order();
                distinct.dedup();
                match types[..] {
                    [Some(first), ..]
                        if types.iter().all(|&ty| ty == Some(first))
                            && first.typing().is_some_and(|ty| {
                                ty.kind != crate::components::types::TypeKind::Content
                            }) =>
                    {
                        let it = &mut self.outlined_mut(sub).elems[0];
                        it.component_type = first;
                        it.planned_as = first;
                        self.ar.forget_walks();
                    }
                    _ if distinct.len() > 1 && !self.tables[t.index()].is_box(e) => {
                        let at = self.outlined(t).elems[e.index()].node;
                        self.boxes.box_in_place(
                            &self.settled.templates,
                            &mut self.tables,
                            t,
                            e,
                            types_mixed(self.dast, at, distinct.join(", ")),
                        );
                    }
                    // Options that each hold several components: each
                    // pick a record, a name after the item checked
                    // against every option (CHOICES-1.5).
                    _ if types.iter().all(Option::is_none)
                        && let Some(n) = self.settled.choices[cid.index()].num_to_select =>
                    {
                        let sources = self.settled.choices[cid.index()]
                            .branches
                            .iter()
                            .map(|&b| (b, ROOT_SCOPE))
                            .collect();
                        self.settled.record_sets.insert(
                            sub,
                            RecordSet {
                                sources,
                                ones: n,
                                repeats: Vec::new(),
                            },
                        );
                        self.ar.forget_walks();
                    }
                    _ => {}
                }
                continue;
            }
            let rd = Reader::new(self.dast, &self.settled);
            let Ok(p) = rd.plan_ref_naming(&mut self.ar, t, name_scope, m) else {
                continue;
            };
            let p = rd.sequence_of_an_iteration(&mut self.ar, t, p);
            // A list of points by an index (`$r[$i]`), or a shape's so
            // (`$r[$i].P.vertices`): a point each.
            if rd.names_points_by_index(&self.ar, t, p) {
                crate::compile::read::record_read(&mut self.work.reads, t, e, p);
                let it = &mut self.outlined_mut(sub).elems[0];
                it.component_type = Role::ListPoint.ty();
                it.planned_as = it.component_type;
                self.index_beside_item(sub);
                self.ar.forget_walks();
                continue;
            }
            // One entry of a collection of values, by an index (`$so[2]`):
            // one item, of its kind (#3858).
            if rd.one_entry_kind(&self.ar, t, p).is_some() {
                if let Some(kind) = self.check_for_types(t, e, name_scope, node, &[m]) {
                    let item = crate::compile::stages::plan::item_type(kind);
                    let it = &mut self.outlined_mut(sub).elems[0];
                    it.component_type = item;
                    it.planned_as = item;
                }
                continue;
            }
            // One list by an index, an iteration's or a gathered one
            // (`$r[2]`): each of its entries, as beside others.
            let plan = &self.ar.refs[p.index()];
            let by_index = plan.prop.is_none()
                && plan.entries.is_empty()
                && plan.steps.iter().any(|s| {
                    matches!(
                        s,
                        Step::Iter(_)
                            | Step::Item(crate::components::Collection::Gathered, _)
                            | Step::Iface(..)
                    )
                });
            let listed = (by_index.then(|| rd.ref_target_type(&self.ar, t, p).ok().flatten()))
                .flatten()
                .filter(|&ty| crate::compile::stages::plan::is_value_list(ty, false));
            // The coordinates of a point (`$P.xs`): each a math.
            if listed.is_some() || rd.names_parts(&self.ar, p) {
                if let Some(kind) = self.check_for_types(t, e, name_scope, node, &[m]) {
                    let item = crate::compile::stages::plan::item_type(kind);
                    let it = &mut self.outlined_mut(sub).elems[0];
                    it.component_type = item;
                    it.planned_as = item;
                    // One of a live length is read by the iteration's index.
                    if listed.is_some_and(|ty| ty.live_len().is_some()) {
                        self.index_beside_item(sub);
                    }
                }
                continue;
            }
            // The words of a text, the values a choice input has chosen
            // (`$t.words`, `$ci.selectedValues`): each of its kind, or of
            // the `type` written.
            if let Some((.., kind)) = rd.counted_entries(&self.ar, t, p) {
                let kind = (self.dast.attr(node, "type"))
                    .and_then(|a| self.rd().attr_text(a))
                    .map_or(kind, |w| match w.trim() {
                        "number" => EntryKind::Number,
                        "text" => EntryKind::Text,
                        "boolean" => EntryKind::Boolean,
                        _ => EntryKind::Math,
                    });
                crate::compile::read::record_read(&mut self.work.reads, t, e, p);
                let item = crate::compile::stages::plan::item_type(kind);
                let it = &mut self.outlined_mut(sub).elems[0];
                it.component_type = item;
                it.planned_as = item;
                self.index_beside_item(sub);
                continue;
            }
            // A sequence in an iteration is read as one named alone.
            let found = rd.static_target(&self.ar, t, p).or_else(|| {
                (rd.target_in_iteration(&self.ar, t, p)).filter(|&(rt, re)| {
                    self.outlined(rt).elems[re.index()]
                        .component_type
                        .is_sequence()
                })
            });
            let Some((rt, re)) = found else {
                let list = (rd.target_in_iteration(&self.ar, t, p))
                    .is_some_and(|(rt, re)| rd.input_holds_a_list(&self.ar, rt, re) == Some(true));
                // One value an iteration holds (`$r[1].m`): one item.
                if rd.names_one_value(&self.ar, t, p)
                    && let Some(kind) = self.check_for_types(t, e, name_scope, node, &[m])
                {
                    let item = crate::compile::stages::plan::item_type(kind);
                    let it = &mut self.outlined_mut(sub).elems[0];
                    it.component_type = item;
                    it.planned_as = item;
                } else if list {
                    // A list input there: a math for each it holds.
                    let item = Role::MathValue.ty();
                    let it = &mut self.outlined_mut(sub).elems[0];
                    it.component_type = item;
                    it.planned_as = item;
                    self.index_beside_item(sub);
                }
                continue;
            };
            // A list holding a sort or a shuffle alone: each of its items.
            let list = (rt, re);
            let (p, rt, re) = self.sort_listed(p, rt, re).unwrap_or((p, rt, re));
            // What is in error has no items to read, and the type written
            // types them all the same (REPEATS-2.1, #3311).
            if self.tables[rt.index()].is_box(re)
                && let Some(kind) = (self.dast.attr_peek(node, "type"))
                    .and_then(|a| self.rd().attr_text(a))
                    .and_then(|w| match w.trim() {
                        "number" => Some(EntryKind::Number),
                        "text" => Some(EntryKind::Text),
                        "boolean" => Some(EntryKind::Boolean),
                        _ => None,
                    })
            {
                let item = crate::compile::stages::plan::item_type(kind);
                let it = &mut self.outlined_mut(sub).elems[0];
                it.component_type = item;
                it.planned_as = item;
                continue;
            }
            let ty = self.outlined(rt).elems[re.index()].component_type;
            // One component that is content (a `<p>`), or a group of
            // components that are no values of one type: one item, shown
            // as the case of the iteration (ADR 0144).
            let whole = self.ar.refs[p.index()].prop.is_none()
                && self.ar.refs[p.index()].entries.is_empty();
            let content = whole && {
                let el = &self.outlined(rt).elems[re.index()];
                if is_plain_group(el) {
                    // A group of several is one item, whatever its
                    // components (REPEATS-2.1, #4057).
                    self.group_of_one_repeat(rt, re).is_none()
                        && !matches!(
                            self.group_shape(rt, re),
                            GroupShape::Empty | GroupShape::One
                        )
                } else {
                    matches!(el.body, Body::Plain)
                        && ty.def().list.is_none()
                        && !ty.plays(Role::ItemList)
                        && !ty.lists_items()
                        && ty
                            .typing()
                            .is_some_and(|k| k.kind == crate::components::types::TypeKind::Content)
                }
            };
            // A list of content (a `<list>` holding groups of several, or
            // paragraphs): each of its items one item, so shown.
            let list_items = (whole && ty.plays(Role::ItemList))
                .then(|| self.content_list_items(t, e, p, rt, re))
                .flatten();
            if let Some(items) = list_items.filter(|_| !self.tables[t.index()].is_box(e)) {
                if let Err(error) = self.item_cases(sub, &items, None, None) {
                    self.boxes
                        .box_in_place(&self.settled.templates, &mut self.tables, t, e, error);
                }
                self.ar.forget_walks();
                continue;
            }
            if content
                && !self.tables[t.index()].is_box(e)
                && let Some(items) = self.content_items(t, e, name_scope, &[m])
            {
                if let Err(error) = self.item_cases(sub, &items, None, None) {
                    self.boxes
                        .box_in_place(&self.settled.templates, &mut self.tables, t, e, error);
                }
                self.ar.forget_walks();
                continue;
            }
            // One number, text or boolean: one item, of its kind
            // (REPEATS-2.1).
            let prop = self.ar.refs[p.index()].prop;
            if prop.is_none_or(|rp| rp.of == ty && Some(rp.sel) == ty.default_sel())
                && self.ar.refs[p.index()].entries.is_empty()
                && crate::compile::stages::plan::one_value_kind(ty).is_some()
            {
                if let Some(kind) = self.check_for_types(t, e, name_scope, node, &[m]) {
                    let item = crate::compile::stages::plan::item_type(kind);
                    let it = &mut self.outlined_mut(sub).elems[0];
                    it.component_type = item;
                    it.planned_as = item;
                }
                continue;
            }
            // Over a `<group>`, a value of the type its items share
            // (ADR 0041, decision 1: a group's sequence is its children).
            if is_plain_group(&self.outlined(rt).elems[re.index()]) {
                let plan = &self.ar.refs[p.index()];
                // A group holding one repeat stands for it (LISTS-2.4).
                if plan.prop.is_none()
                    && plan.entries.is_empty()
                    && let Some(x) = self.group_of_one_repeat(rt, re)
                {
                    self.type_item_over_repeat(t, e, sub, p, rt, x);
                    continue;
                }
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
            // Over a list of components, each of its items, objects of
            // the one type they share (LISTS-2.5, REPEATS-2.1).
            if self.outlined(rt).elems[re.index()]
                .component_type
                .plays(Role::ItemList)
            {
                let plan = &self.ar.refs[p.index()];
                if plan.prop.is_none() && plan.entries.is_empty() {
                    let items = self.rd().list_items(rt, re);
                    let items = self.whole_items(rt, re, p, &items).filter(|(_, types)| {
                        types.iter().all(|ty| {
                            ty.typing().is_some_and(|k| {
                                k.kind == crate::components::types::TypeKind::Object
                            })
                        })
                    });
                    if let Some((refs, types)) = &items
                        && Self::shown_as_cases(types)
                    {
                        crate::compile::read::record_read(&mut self.work.reads, t, e, p);
                        let held =
                            Reader::new(self.dast, &self.settled).items_type(&mut self.ar, rt, re);
                        if let Err(error) = self.item_cases(sub, refs, None, held) {
                            self.boxes.box_in_place(
                                &self.settled.templates,
                                &mut self.tables,
                                t,
                                e,
                                error,
                            );
                        }
                        self.ar.forget_walks();
                        continue;
                    }
                    let types = items.map(|(_, types)| types);
                    // Of several types that are all of one (a rectangle
                    // beside a triangle), a list of that one (LISTS-2.8);
                    // of the type the list writes, where it writes one
                    // they all are (TYPES-2.1, #4719).
                    let written = self.rd().written_items_type(rt, re);
                    if let Some(first) = types.and_then(|types| {
                        let joined = crate::components::types::join(&types)?;
                        Some(
                            written
                                .filter(|&w| crate::components::types::is_a(joined, w))
                                .unwrap_or(joined),
                        )
                    }) {
                        crate::compile::read::record_read(&mut self.work.reads, t, e, p);
                        let it = &mut self.outlined_mut(sub).elems[0];
                        it.component_type = first;
                        it.planned_as = first;
                        self.settled.chosen_items.insert(sub);
                        self.ar.forget_walks();
                    }
                }
                continue;
            }
            // Over a `<sort>` or `<shuffle>` of objects, each of them in its
            // order, of the one type they share (LISTS-2.5, REPEATS-2.1).
            if whole
                && self.rd().orders_components(rt, re).is_some()
                && let kids = self.outlined(rt).elems[re.index()].children.clone()
                && let Some((items, types)) = self.whole_items(rt, re, p, &kids)
            {
                crate::compile::read::record_read(&mut self.work.reads, t, e, p);
                let rd = Reader::new(self.dast, &self.settled);
                // As the list holding it holds them, else of the nearest
                // type they all are.
                let held = (rd.written_items_type(list.0, list.1))
                    .or_else(|| crate::components::types::join(&types));
                let made = rd
                    .plan_with_prop(&mut self.ar, t, p, "componentOrder")
                    .and_then(|order| self.item_cases(sub, &items, Some(order), held));
                if let Err(error) = made {
                    self.boxes
                        .box_in_place(&self.settled.templates, &mut self.tables, t, e, error);
                }
                self.ar.forget_walks();
                continue;
            }
            // Over a `<collect>`, each component it gathers (REPEATS-2.1),
            // of any type: a copy that takes its referent's list (a
            // circle's points) is placed once the collects have gathered
            // (`Plans::copies_gathered`, CORE-REQUESTS row 193).
            if let Body::Collect { component_type, .. } = self.outlined(rt).elems[re.index()].body {
                let plan = &self.ar.refs[p.index()];
                if plan.prop.is_none()
                    && plan.entries.is_empty()
                    && component_type.typing().is_some()
                {
                    crate::compile::read::record_read(&mut self.work.reads, t, e, p);
                    let it = &mut self.outlined_mut(sub).elems[0];
                    it.component_type = component_type;
                    it.planned_as = component_type;
                    self.ar.forget_walks();
                }
                continue;
            }
            // Over a named sequence with a live length of its own (a
            // cobweb's `iterateValues`), a math per entry, as the current
            // core makes one; a boolean or a text where the type says so
            // (its `correctVertices`). A slider's `items` too, a number or
            // a text each.
            let live_sequence = match self.ar.refs[p.index()].prop {
                Some(rp) if rp.of == ty && self.ar.refs[p.index()].entries.is_empty() => {
                    match (rp.sel, ty.def().list.as_ref()) {
                        (PropSel::At(PropAt::Sequence(k)), Some(list)) => {
                            ty.item_values()
                                || list.sequences.get(k).is_some_and(|name| {
                                    list.sequence_lives.iter().any(|(s, _)| s == name)
                                })
                        }
                        _ => false,
                    }
                }
                _ => false,
            };
            let names_list = match self.ar.refs[p.index()].prop {
                None => true,
                // Or by the name of the value a math holds (`$m.value`).
                Some(rp) => {
                    rp.of == ty
                        && (matches!(rp.sel, PropSel::At(PropAt::List) | PropSel::TableList)
                            || ty.handle_sel() == Some(rp.sel))
                }
            };
            // Over a shape's points, a point each (#2989).
            let points = self.ar.refs[p.index()].prop.is_some_and(|rp| {
                rp.of == ty
                    && match rp.sel {
                        PropSel::TableList => ty.table_points().is_some(),
                        sel => ty.lists_points() && sel == PropSel::At(PropAt::List),
                    }
            });
            if !names_list && !live_sequence {
                continue;
            }
            // Over another repeat whose iterations each hold one
            // component, that component (REPEATS-2.1, LISTS-2.4).
            let over_repeat = names_list
                && self.ar.refs[p.index()].prop.is_none()
                && self.ar.refs[p.index()].entries.is_empty()
                && matches!(ty.structure_kind(), Some(StructureKind::Repeat { .. }))
                && self.repeat_has_body(rt, re);
            if over_repeat {
                self.type_item_over_repeat(t, e, sub, p, rt, re);
                continue;
            }
            // Over the value a math or a math input holds, a math value
            // per entry (ADR 0041, decision 2: inside the handle).
            // Over a list of values, a `type` written types the item: its
            // entries are read as that type, as a typed `<list>` reads
            // them (repeat.type, LISTS-2.8).
            let written = (ty.def().item.is_none()
                && (ty.list_entry().is_some() || ty.handle_sel().is_some()))
            .then(|| self.dast.attr(node, "type"))
            .flatten()
            .and_then(|a| self.rd().attr_text(a))
            .map(|w| match w.trim() {
                "number" => EntryKind::Number,
                "text" => EntryKind::Text,
                "boolean" => EntryKind::Boolean,
                _ => EntryKind::Math,
            });
            // Over a sort of points, of booleans or of texts named by
            // references: an item of its entries' type.
            let ordered = (written.is_none()
                && self.rd().names_an_order(&self.ar, t, p) == Some((rt, re)))
            .then(|| {
                let operands = self.list_refs(rt, re);
                self.order_items(rt, re, &operands)
                    .filter(|ty| !ty.plays(Role::Group))
            })
            .flatten();
            if ordered == Some(Role::ListPoint.ty()) {
                self.settled.point_orders.insert((rt, re));
            }
            let item = if points {
                Some(Role::ListPoint.ty())
            } else if ordered.is_some() {
                ordered
            } else if live_sequence {
                let entry = self.ar.refs[p.index()]
                    .prop
                    .and_then(|rp| ty.sel_type(rp.sel));
                let kind = match entry {
                    Some(crate::components::PropType::ListOf(e)) => {
                        match crate::components::PropType::Is(e).value_kind() {
                            Some(ValueKind::Boolean) => EntryKind::Boolean,
                            Some(ValueKind::Text) => EntryKind::Text,
                            _ if ty.item_values() => EntryKind::Number,
                            _ => EntryKind::Math,
                        }
                    }
                    _ => EntryKind::Math,
                };
                Some(crate::compile::stages::plan::item_type(kind))
            } else if let Some(kind) = written {
                Some(crate::compile::stages::plan::item_type(kind))
            } else {
                let rnode = self.outlined(rt).elems[re.index()].node;
                match ty.def().item {
                    Some(item) => Some(item.ty),
                    // A list whose `type` says its entries (a `<sequence
                    // type="math">`, ADR 0074): an item of that type.
                    None if ty.entries_by_type() => self
                        .rd()
                        .own_entry_kind(ty, rnode)
                        .map(crate::compile::stages::plan::item_type),
                    None => ty
                        .entry_row()
                        .or_else(|| ty.handle_sel().map(|_| Role::MathValue.ty())),
                }
            };
            if let Some(item) = item {
                crate::compile::read::record_read(&mut self.work.reads, t, e, p);
                // A list that holds nothing, and takes no more, makes no
                // iterations: what a tag made from the item would be is
                // nothing to check (#4577).
                if whole && self.list_of_nothing(rt, re) {
                    self.items_of_nothing.insert(sub);
                }
                let it = &mut self.outlined_mut(sub).elems[0];
                it.component_type = item;
                it.planned_as = item;
                // The item reads its entry by the iteration's index, a
                // cell: the index's, one made for it when no `indexName`
                // names one.
                self.index_beside_item(sub);
            }
        }
    }

    /// A reference to each of `items`, children of the list or sort `e` of
    /// template `t` that `p` names, as `p` is written, with its type: a
    /// `$ref` among them is one to what it names. None where one is no
    /// component by itself (a repeat, a text, a list).
    fn whole_items(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        items: &[Child],
    ) -> Option<(Vec<RefId>, Vec<ComponentType>)> {
        let (mut refs, mut types) = (Vec::new(), Vec::new());
        for c in items {
            if matches!(*c, Child::Text(s) if self.dast.strings.get(s).trim().is_empty()) {
                continue;
            }
            let (at, x, q) = self.whole_item(t, e, p, c)?;
            let el = &self.outlined(at).elems[x.index()];
            let ty = el.component_type;
            if !matches!(el.body, Body::Plain) || ty.plays(Role::ItemList) || ty.lists_items() {
                return None;
            }
            types.push(ty);
            refs.push(self.ar.push_ref(q));
        }
        (!refs.is_empty()).then_some((refs, types))
    }

    /// What child `c` of the list or sort `e` of template `t`, which `p`
    /// names, is or names whole, and a reference to it as `p` is written.
    fn whole_item(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        c: &Child,
    ) -> Option<(TemplateId, ElemId, RefPlan)> {
        let mut named = self.ar.refs[p.index()].clone();
        match *c {
            Child::Elem(x) => {
                named.steps.push(Step::Elem(x));
                Some((t, x, named))
            }
            Child::Macro(id) => {
                let node = self.outlined(t).ref_children[id.index()].node;
                let rd = Reader::new(self.dast, &self.settled);
                let q = rd.plan_ref_naming(&mut self.ar, t, e, node).ok()?;
                let mut q = self.ar.refs[q.index()].clone();
                if q.prop.is_some() || !q.entries.is_empty() {
                    return None;
                }
                let at = self.ar.push_ref(q.clone());
                let (at, x) = self.rd().static_target(&self.ar, t, at)?;
                q.hops += named.hops;
                Some((at, x, q))
            }
            Child::Text(_) => None,
        }
    }

    /// The `<sort>` or `<shuffle>` of components that is all the list of
    /// components `re` of template `rt` holds, which `p` names whole, and a
    /// reference to it as `p` is written. None for any other.
    fn sort_listed(
        &mut self,
        p: RefId,
        rt: TemplateId,
        re: ElemId,
    ) -> Option<(RefId, TemplateId, ElemId)> {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || !self.outlined(rt).elems[re.index()]
                .component_type
                .plays(Role::ItemList)
        {
            return None;
        }
        let items = self.rd().list_items(rt, re);
        let [item] = &items[..] else {
            return None;
        };
        let (at, x, q) = self.whole_item(rt, re, p, item)?;
        self.rd().orders_components(at, x)?;
        Some((self.ar.push_ref(q), at, x))
    }

    /// Whether the item of a repeat over objects of types `types` is the
    /// one of its iteration whole, not a stand-in each of whose values is
    /// chosen among theirs: one of them has a list of its own (a polygon's
    /// vertices), which no value is.
    fn shown_as_cases(types: &[ComponentType]) -> bool {
        types
            .iter()
            .any(|&ty| crate::compile::read::read_as_entries(ty))
    }

    /// Whether one of `macros`, written in a `for` of template `t`, names
    /// whole what counts its iterations (a `<sequence>`) or a list of a
    /// live length: one whose length may follow a value, read by the iteration's index.
    fn names_counted(&mut self, t: TemplateId, scope: ElemId, macros: &[NodeId]) -> bool {
        macros.iter().any(|&m| {
            let rd = Reader::new(self.dast, &self.settled);
            let Ok(q) = rd.plan_ref_naming(&mut self.ar, t, scope, m) else {
                return false;
            };
            if rd.names_list_input(&self.ar, t, q) || rd.counted_entries(&self.ar, t, q).is_some() {
                return true;
            }
            let plan = &self.ar.refs[q.index()];
            if plan.prop.is_some() || !plan.entries.is_empty() {
                return false;
            }
            let ty = match rd.static_target(&self.ar, t, q) {
                Some((rt, re)) => {
                    let el = &self.outlined(rt).elems[re.index()];
                    if matches!(el.body, Body::Collect { .. })
                        || is_plain_group(el) && self.group_of_one_repeat(rt, re).is_some()
                    {
                        return true;
                    }
                    // A conditional of one case, which shows it or nothing
                    // (VALUES-2.5, #5253).
                    if let Body::Choice(cid) = el.body
                        && let def = &self.settled.choices[cid.index()]
                        && def.reactive
                        && def.branches.len() == 1
                    {
                        return true;
                    }
                    Some(el.component_type)
                }
                // One list by an index (`$c[$i]`).
                None => rd.ref_target_type(&self.ar, t, q).ok().flatten(),
            };
            ty.is_some_and(|ty| ty.count_prop().is_some() || ty.live_len().is_some())
        })
    }

    /// The iteration's index beside the item of body `sub`, a cell the
    /// item reads its entry by: the one `indexName` names, else one made.
    fn index_beside_item(&mut self, sub: TemplateId) {
        let indexed = self.outlined(sub).elems[1..]
            .iter()
            .any(Elem::is_iteration_index);
        if !indexed {
            self.add_synthetic(sub, Role::Index.ty(), StrId::NONE);
        }
    }
}

/// What a group holds, as an item of a `for` ([`Outlining::group_shape`]).
enum GroupShape {
    Empty,
    One,
    Several,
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
        TextKind::Number(_) => EntryKind::Number,
        TextKind::Text(_) => EntryKind::Text,
        TextKind::Boolean(_) => EntryKind::Boolean,
        TextKind::Math(..) | TextKind::Held(_) => EntryKind::Math,
        _ => return None,
    })
}

/// The author's name of a kind of value.
fn entry_kind_name(k: crate::components::EntryKind) -> &'static str {
    use crate::components::EntryKind;
    match k {
        EntryKind::Number => "number",
        EntryKind::Text => "text",
        EntryKind::Boolean => "boolean",
        _ => "math",
    }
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

/// The type of an item of a repeat's `for`, as REPEATS-2.1 compares them:
/// a kind of value (integer, number and math one type), or an object's tag,
/// or content.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ItemTy {
    Value(crate::components::EntryKind),
    /// An object's tag, with its type, or content.
    Other(&'static str, Option<ComponentType>),
}

/// The type a component of type `ty` is as an item: None when its type is
/// decided by what is written in it.
fn item_ty(ty: ComponentType) -> Option<ItemTy> {
    use crate::components::AuthorType;
    use crate::components::types::TypeKind;
    let ty = match AuthorType::of(ty) {
        Some(AuthorType::Tag(x) | AuthorType::List(x)) => x,
        _ => ty,
    };
    Some(match ty.typing()?.kind {
        TypeKind::Value => ItemTy::Value(kind_of(ty)?),
        TypeKind::Object => ItemTy::Other(ty.tag(), Some(ty)),
        TypeKind::Content => ItemTy::Other("content", None),
    })
}

/// Outlining, the types of the items of a repeat's `for`.
impl Outlining<'_> {
    /// Whether reference `m`, planned in `scope` of template `t`, names
    /// nothing.
    fn names_nothing(&mut self, t: TemplateId, scope: ElemId, m: NodeId) -> bool {
        let n = self.ar.refs.len();
        let named =
            Reader::new(self.dast, &self.settled).plan_ref_naming(&mut self.ar, t, scope, m);
        self.ar.truncate_refs(n);
        matches!(named, Err(Error::UnknownName(_)))
    }

    /// Whether element `g` of template `rt` is a plain group holding only
    /// blank text and references that name nothing (`$nothing`).
    fn holds_only_nothing(&mut self, rt: TemplateId, g: ElemId) -> bool {
        let el = &self.outlined(rt).elems[g.index()];
        if !is_plain_group(el) {
            return false;
        }
        let (scope, children) = (el.name_scope, el.children.clone());
        let mut any = false;
        for c in children {
            match c {
                Child::Text(s) if self.dast.strings.get(s).trim().is_empty() => {}
                Child::Macro(id) => {
                    let m = self.outlined(rt).ref_children[id.index()].node;
                    let n = self.ar.refs.len();
                    let named = Reader::new(self.dast, &self.settled).plan_ref_naming(
                        &mut self.ar,
                        rt,
                        scope,
                        m,
                    );
                    self.ar.truncate_refs(n);
                    if !matches!(named, Err(Error::UnknownName(_))) {
                        return false;
                    }
                    any = true;
                }
                _ => return false,
            }
        }
        any
    }

    /// The item of repeat `e` of template `t` (its body `sub`, its `for`
    /// `p`) over repeat-like element `re` of template `rt` whose
    /// iterations each hold one component: typed as that component
    /// (REPEATS-2.1, LISTS-2.4), unless it is content.
    fn type_item_over_repeat(
        &mut self,
        t: TemplateId,
        e: ElemId,
        sub: TemplateId,
        p: RefId,
        rt: TemplateId,
        re: ElemId,
    ) {
        let rd = Reader::new(self.dast, &self.settled);
        let Some((bt, x)) = rd.one_per_iteration(rt, re) else {
            self.record_item(t, e, sub, p, rt, re);
            return;
        };
        let item = self.outlined(bt).elems[x.index()].component_type;
        if kind_of(item).is_none()
            && item
                .typing()
                .is_none_or(|ty| ty.kind == crate::components::types::TypeKind::Content)
        {
            return;
        }
        crate::compile::read::record_read(&mut self.work.reads, t, e, p);
        let it = &mut self.outlined_mut(sub).elems[0];
        it.component_type = item;
        it.planned_as = item;
        // A path through the item walked before it was typed (`$w.x`) is
        // walked again.
        self.ar.forget_walks();
    }

    /// The item of repeat `e` of template `t` (body `sub`), whose `for`
    /// (`p`) names repeat `re` of template `rt` or a group holding only
    /// it, whose iterations each hold several components: a record, each
    /// name after it (`$d.P`) naming that component of the iteration
    /// (CHOICES-1.5). Not when the path to it holds a dynamic index,
    /// which is planned where the repeat sits.
    fn record_item(
        &mut self,
        t: TemplateId,
        e: ElemId,
        sub: TemplateId,
        p: RefId,
        rt: TemplateId,
        re: ElemId,
    ) {
        let Body::Repeat { template: body } = self.outlined(rt).elems[re.index()].body else {
            return;
        };
        let base = &self.ar.refs[p.index()];
        let dynamic = |s: &Step| match s {
            Step::Iter(ix) | Step::Item(_, ix) => {
                ix.terms.iter().any(|t| matches!(t, IndexTerm::Cell(..)))
            }
            _ => false,
        };
        if base.steps.iter().any(dynamic) {
            return;
        }
        let at_group =
            Reader::new(self.dast, &self.settled).static_target(&self.ar, t, p) != Some((rt, re));
        let mut steps: Vec<Step> = base.steps.iter().map(|s| s.shifted(1)).collect();
        if at_group {
            steps.pop();
            steps.push(Step::Elem(re));
        }
        steps.push(Step::Iter(IndexPlan {
            terms: vec![IndexTerm::Iter(0)],
        }));
        let record = Record {
            hops: base.hops + 1,
            steps,
            body,
        };
        crate::compile::read::record_read(&mut self.work.reads, t, e, p);
        self.settled.records.insert(sub, record);
        self.ar.forget_walks();
    }

    /// The references to the items of repeat `e` of template `t`, whose
    /// `for` is the references `macros` planned in `scope`, when each
    /// names, whole, content (ADR 0144): a `<group>` of components, or a
    /// component that is content (a `<p>`); an empty group is no item.
    /// None when any is else (a value, an object, a collection), or there
    /// is no item.
    fn content_items(
        &mut self,
        t: TemplateId,
        e: ElemId,
        scope: ElemId,
        macros: &[NodeId],
    ) -> Option<Vec<RefId>> {
        let mut items = Vec::new();
        for &m in macros {
            let rd = Reader::new(self.dast, &self.settled);
            let q = rd.plan_ref_naming(&mut self.ar, t, scope, m).ok()?;
            let plan = &self.ar.refs[q.index()];
            if plan.prop.is_some() || !plan.entries.is_empty() {
                return None;
            }
            let (rt, re) = rd.static_target(&self.ar, t, q)?;
            let el = &self.outlined(rt).elems[re.index()];
            if is_plain_group(el) {
                match self.group_shape(rt, re) {
                    GroupShape::Empty => continue,
                    // One holding one list stands for the list, whose
                    // entries are items (REPEATS-2.1, LISTS-2.4): no
                    // content.
                    GroupShape::One
                        if el.children.iter().any(|c| {
                            matches!(*c, Child::Elem(x) if {
                                let ty = self.outlined(rt).elems[x.index()].component_type;
                                ty.def().list.is_some() || ty.plays(Role::ItemList) || ty.lists_items()
                            })
                        }) =>
                    {
                        return None;
                    }
                    _ => {}
                }
                // A group of composites alone (conditionals, selects,
                // repeats) may hold nothing, so be no item: known only at
                // run time.
                if !self.holds_for_sure(rt, re) {
                    return None;
                }
            } else if !matches!(el.body, Body::Plain)
                || el.component_type.def().list.is_some()
                || el.component_type.plays(Role::ItemList)
                || el.component_type.lists_items()
                || el
                    .component_type
                    .typing()
                    .is_none_or(|k| k.kind != crate::components::types::TypeKind::Content)
            {
                return None;
            }
            crate::compile::read::record_read(&mut self.work.reads, t, e, q);
            items.push(q);
        }
        (!items.is_empty()).then_some(items)
    }

    /// References to the items of list of components `re` of template
    /// `rt`, which reference `p` from repeat `e` of template `t` names,
    /// when every item is content: a `<group>` of several components, or a
    /// component that is content (ADR 0144). None when any is else (a
    /// list of circles is a list of objects), or it has none.
    fn content_list_items(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        rt: TemplateId,
        re: ElemId,
    ) -> Option<Vec<RefId>> {
        let mut out = Vec::new();
        for item in self.rd().list_items(rt, re) {
            let Child::Elem(x) = item else {
                return None;
            };
            // An item in error is no content (its box is no component).
            if self.tables[rt.index()].is_box(x) {
                return None;
            }
            let el = &self.outlined(rt).elems[x.index()];
            let content = if is_plain_group(el) {
                matches!(self.group_shape(rt, x), GroupShape::Several)
            } else {
                matches!(el.body, Body::Plain)
                    && !el.component_type.plays(Role::ItemList)
                    && !el.component_type.lists_items()
                    && el
                        .component_type
                        .typing()
                        .is_some_and(|k| k.kind == crate::components::types::TypeKind::Content)
            };
            if !content {
                return None;
            }
            let mut q = self.ar.refs[p.index()].clone();
            q.steps.push(Step::Elem(x));
            out.push(self.ar.push_ref(q));
        }
        crate::compile::read::record_read(&mut self.work.reads, t, e, p);
        (!out.is_empty()).then_some(out)
    }

    /// Make the item of a repeat, element 0 of its body `sub`, a choice whose case is its iteration (ADR 0144): branch `k`
    /// holding an extend of what reference `items[k]` names, its names
    /// the branch's, as a copied case's are.
    /// One of a sort's (`order`, its `componentOrder` as the repeat names
    /// it) is the one its order has at the iteration.
    /// Each has the props of `held` only, the type the list gone over
    /// holds them as, where that is another than its own (TYPES-2.1).
    fn item_cases(
        &mut self,
        sub: TemplateId,
        items: &[RefId],
        order: Option<RefId>,
        held: Option<ComponentType>,
    ) -> Result<()> {
        let in_order = order.map(|order| {
            let order = self.ar.refs[order.index()].clone();
            let mut order = self.ar.plan_down(&order, 1);
            order.node = NodeId::NONE;
            order.entries = vec![EntryIndex {
                index: IndexPlan {
                    terms: vec![IndexTerm::Iter(0)],
                },
                width: 1,
            }];
            self.ar.push_ref(order)
        });
        let it = ElemId::new(0);
        let group = Role::Group.ty();
        // A group shown as a choice made at run time: a conditional.
        let choice = Role::Conditional.ty();
        {
            let el = &mut self.outlined_mut(sub).elems[it.index()];
            el.component_type = choice;
            el.planned_as = choice;
        }
        let mut branches = Vec::with_capacity(items.len());
        let mut xs = Vec::with_capacity(items.len());
        for &q in items {
            let bt = self.push_template(Some((sub, it)));
            // The item, from two levels down: the repeat's iteration, then
            // this branch.
            let item = self.ar.refs[q.index()].clone();
            let through = self.ar.plan_down(&item, 2);
            let rp = self.ar.push_ref(through);
            let ty = self
                .rd()
                .ref_target_type(&self.ar, bt, rp)
                .ok()
                .flatten()
                .unwrap_or(group);
            // An item in error boxes the repeat, as what reads any other:
            // the copy of it below has no node of its own to box.
            self.rd()
                .read_referent(&self.ar, self.boxes.visible(&self.tables), bt, rp)?;
            let r = self.add_synthetic(bt, ty, StrId::NONE);
            if let Some(held) =
                held.filter(|&held| held != ty && crate::components::types::is_a(ty, held))
            {
                self.settled.item_held_as.insert((bt, r), held);
            }
            self.outlined_mut(bt).elems[r.index()].extend = Some(rp);
            self.expand_container_copy(bt, r)?;
            self.work.to_plan.push((bt, r));
            self.outlined_mut(bt).children = vec![Child::Elem(r)];
            // Its names are the item's: visible from the branch's root, as
            // a choice's interface reads them.
            let names = &mut self.settled.names;
            let lifted: Vec<(NameId, ElemId)> = names
                .by_scope
                .iter()
                .filter(|&(&(st, a, _), _)| st == bt && a == r)
                .map(|(&(_, _, id), &x)| (id, x))
                .collect();
            for (id, x) in lifted {
                names
                    .by_scope
                    .entry((bt, ROOT_SCOPE, id))
                    .and_modify(|o| *o = AMBIGUOUS)
                    .or_insert(x);
            }
            branches.push(bt);
            xs.push(r);
        }
        let n = branches.len();
        let id = self.settled.choices.len();
        self.settled.choices.push(ChoiceDef {
            at: (sub, it),
            reactive: true,
            branches: branches.clone(),
            branch_keys: (1..=n).map(|k| format!("item#{k}").into()).collect(),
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
            follows: None,
            follow_pick: None,
            follow_held: false,
            by_iteration: true,
            in_order,
            by_index: None,
        });
        let cid = ChoiceId::from_index(id);
        self.set_choice(sub, it, cid);
        // Built in each iteration, hidden: what is shown of it is what
        // `$v` shows again (decision 3).
        self.outlined_mut(sub).children.insert(0, Child::Elem(it));
        self.register_branch_names(sub, it, &branches, ROOT_SCOPE);
        self.work.to_plan.push((sub, it));
        // A bare `$v` in the body shows the item again: a conditional
        // following it, case `k` linked to branch `k`'s component
        // (`copy_cases`, ADR 0140).
        let under = |this: &Self, mut x: TemplateId| loop {
            if x == sub {
                return true;
            }
            match this.outlined(x).parent {
                Some((pt, _)) => x = pt,
                None => return false,
            }
        };
        for (mt, id) in std::mem::take(&mut self.work.macros) {
            let RefChild {
                node: m,
                owner,
                has_index,
            } = self.outlined(mt).ref_children[id.index()];
            let site = self
                .outlined(mt)
                .sites
                .iter()
                .any(|s| matches!(s.child, Child::Macro(k) if k == id));
            if !under(self, mt) || has_index || site {
                self.work.macros.push((mt, id));
                continue;
            }
            let scope = owner.map_or(ROOT_SCOPE, |o| self.rd().child_scope(mt, o));
            let n = self.ar.refs.len();
            let p = Reader::new(self.dast, &self.settled)
                .plan_ref_naming(&mut self.ar, mt, scope, m)
                .ok()
                .filter(|&p| {
                    let plan = &self.ar.refs[p.index()];
                    plan.prop.is_none()
                        && plan.entries.is_empty()
                        && self.rd().static_target(&self.ar, mt, p) == Some((sub, it))
                });
            let Some(p) = p else {
                self.ar.truncate_refs(n);
                self.work.macros.push((mt, id));
                continue;
            };
            let e = self.push_elem(mt, m, group, StrId::NONE, scope)?;
            let ne = self.copy_cases(mt, e, p, cid, &xs, false)?;
            self.outlined_mut(mt).elems[e.index()].children = vec![Child::Elem(ne)];
            self.replace_ref_child(mt, id, e);
            self.work.to_plan.push((mt, e));
        }
        Ok(())
    }

    /// The items of repeat `e` of template `t`, whose `for` is the
    /// references `macros` planned in `scope`, when each holds several
    /// components (CHOICES-1.5): each a group of several, a repeat whose
    /// iterations hold several or one such group; an empty group is no
    /// item. None when any is else.
    fn record_set(
        &mut self,
        t: TemplateId,
        e: ElemId,
        scope: ElemId,
        macros: &[NodeId],
    ) -> Option<RecordSet> {
        let mut set = RecordSet::default();
        for &m in macros {
            let rd = Reader::new(self.dast, &self.settled);
            let q = rd.plan_ref_naming(&mut self.ar, t, scope, m).ok()?;
            let plan = &self.ar.refs[q.index()];
            if plan.prop.is_some() || !plan.entries.is_empty() {
                return None;
            }
            let (rt, re) = rd.static_target(&self.ar, t, q)?;
            crate::compile::read::record_read(&mut self.work.reads, t, e, q);
            let el = &self.outlined(rt).elems[re.index()];
            if is_plain_group(el) {
                match self.group_shape(rt, re) {
                    GroupShape::Empty => {}
                    GroupShape::Several => {
                        set.sources.push((rt, re));
                        set.ones += 1;
                    }
                    GroupShape::One => return None,
                }
                continue;
            }
            let Body::Repeat { template: body } = el.body else {
                return None;
            };
            if !matches!(
                el.component_type.structure_kind(),
                Some(StructureKind::Repeat { .. })
            ) || !self.repeat_has_body(rt, re)
            {
                return None;
            }
            match Reader::new(self.dast, &self.settled).one_per_iteration(rt, re) {
                None => set.sources.push((body, ROOT_SCOPE)),
                Some((bt, x))
                    if is_plain_group(&self.outlined(bt).elems[x.index()])
                        && matches!(self.group_shape(bt, x), GroupShape::Several) =>
                {
                    set.sources.push((bt, x));
                }
                Some(_) => return None,
            }
            set.repeats.push(q);
        }
        (!set.sources.is_empty()).then_some(set)
    }

    /// The type the references `macros` of repeat `e`'s `for` (template
    /// `t`, planned in `scope`) each name a whole component of, when it is
    /// an object type and those are all of one (points; a rectangle and a
    /// triangle, polygons, LISTS-2.5): None else.
    fn object_items(
        &mut self,
        t: TemplateId,
        e: ElemId,
        scope: ElemId,
        macros: &[NodeId],
    ) -> Option<(Vec<RefId>, Vec<ComponentType>, ComponentType)> {
        let mut found = Vec::with_capacity(macros.len());
        let mut refs = Vec::with_capacity(macros.len());
        for &m in macros {
            let rd = Reader::new(self.dast, &self.settled);
            let q = rd.plan_ref_naming(&mut self.ar, t, scope, m).ok()?;
            let plan = &self.ar.refs[q.index()];
            if plan.prop.is_some() || !plan.entries.is_empty() {
                return None;
            }
            let (rt, re) = rd.static_target(&self.ar, t, q)?;
            let el = &self.outlined(rt).elems[re.index()];
            let ty = el.component_type;
            // A polygon's vertices are a list of its own, not items.
            if !matches!(el.body, Body::Plain)
                || ty.plays(Role::ItemList)
                || ty.lists_items()
                || ty
                    .typing()
                    .is_none_or(|k| k.kind != crate::components::types::TypeKind::Object)
            {
                return None;
            }
            found.push(ty);
            refs.push(q);
            crate::compile::read::record_read(&mut self.work.reads, t, e, q);
        }
        let joined = crate::components::types::join(&found)?;
        Some((refs, found, joined))
    }

    /// Whether element `g` of template `t` is a `<group>` holding several
    /// components, so one item (REPEATS-2.1, LISTS-2.5, #4057): not one
    /// holding a repeat alone, which stands for the repeat.
    pub(super) fn group_of_several(&self, t: TemplateId, g: ElemId) -> bool {
        is_plain_group(&self.outlined(t).elems[g.index()])
            && self.group_of_one_repeat(t, g).is_none()
            && matches!(self.group_shape(t, g), GroupShape::Several)
    }

    /// What `<group>` `g` of template `t` holds, beside blank text and a
    /// `<setup>`: nothing, one component, or several.
    fn group_shape(&self, t: TemplateId, g: ElemId) -> GroupShape {
        let held = || {
            self.outlined(t).elems[g.index()]
                .children
                .iter()
                .filter(|c| match c {
                    Child::Text(s) => !self.dast.strings.get(*s).trim().is_empty(),
                    c => !self.rd().uncounted(t, c),
                })
        };
        // Conditionals alone, none of which ever shows a case, hold
        // nothing (REPEATS-2.1).
        let n = if held().all(|c| matches!(c, Child::Elem(x) if self.never_shows(t, *x))) {
            0
        } else {
            held().count()
        };
        match n {
            0 => GroupShape::Empty,
            1 => GroupShape::One,
            _ => GroupShape::Several,
        }
    }

    /// Whether element `x` of template `t` is a conditional that shows no
    /// case in any state: each condition is written `false`, and there is
    /// no else.
    fn never_shows(&self, t: TemplateId, x: ElemId) -> bool {
        let Body::Choice(cid) = self.outlined(t).elems[x.index()].body else {
            return false;
        };
        let def = &self.settled.choices[cid.index()];
        def.reactive
            && def.follows.is_none()
            && !def.by_iteration
            && def.conditions.iter().all(|c| {
                c.and_then(|a| self.rd().attr_text(a))
                    .is_some_and(|w| w.trim().eq_ignore_ascii_case("false"))
            })
    }

    /// Whether element `g` of template `t` holds something whatever is
    /// decided at run time: text, a reference, or an element that is no
    /// composite (a conditional, select, repeat or collect may hold
    /// nothing).
    fn holds_for_sure(&self, t: TemplateId, g: ElemId) -> bool {
        self.outlined(t).elems[g.index()]
            .children
            .iter()
            .any(|c| match c {
                Child::Text(s) => !self.dast.strings.get(*s).trim().is_empty(),
                Child::Elem(x) => {
                    let el = &self.outlined(t).elems[x.index()];
                    el.component_type.tag() != "setup" && matches!(el.body, Body::Plain)
                }
                Child::Macro(_) => true,
            })
    }

    /// The one repeat-like element with a body of its own that `<group>`
    /// `g` of template `t` holds, beside blank text and a `<setup>`.
    fn group_of_one_repeat(&self, t: TemplateId, g: ElemId) -> Option<ElemId> {
        let mut one = None;
        for c in &self.outlined(t).elems[g.index()].children {
            match *c {
                Child::Text(s) if self.dast.strings.get(s).trim().is_empty() => {}
                ref c if self.rd().uncounted(t, c) => {}
                Child::Elem(x) if one.is_none() => one = Some(x),
                _ => return None,
            }
        }
        let x = one?;
        let ty = self.outlined(t).elems[x.index()].component_type;
        (matches!(ty.structure_kind(), Some(StructureKind::Repeat { .. }))
            && self.repeat_has_body(t, x))
        .then_some(x)
    }

    /// Whether repeat-like element `e` of template `t` has a body of its
    /// own, elements written in it or its bare value: its iterations are
    /// components, not the numbers it counts.
    fn repeat_has_body(&self, t: TemplateId, e: ElemId) -> bool {
        match self.outlined(t).elems[e.index()].body {
            Body::Repeat { template } => {
                (self.outlined(template).elems.iter()).any(|x| x.node != NodeId::NONE)
                    || self.rd().one_per_iteration(t, e).is_some()
            }
            _ => false,
        }
    }

    /// The types of the items of `for` of repeat `e` of template `t`
    /// (element `node`), whose references are `macros`, planned in
    /// `scope`, checked to be one (REPEATS-2.1): the kind of value they
    /// share, or None. Items of more than one type box the repeat with the
    /// error at `for`; an item outlining can't type decides nothing.
    fn check_for_types(
        &mut self,
        t: TemplateId,
        e: ElemId,
        scope: ElemId,
        node: NodeId,
        macros: &[NodeId],
    ) -> Option<crate::components::EntryKind> {
        let d = self.dast;
        let mut items = Vec::new();
        let mut nothing = false;
        for &n in d.attr_children(d.attr_peek(node, "for")?) {
            match d.kind(n) {
                NodeKind::Element => {
                    let kind = match d.str(n) {
                        "number" => crate::components::EntryKind::Number,
                        "text" => crate::components::EntryKind::Text,
                        "boolean" => crate::components::EntryKind::Boolean,
                        _ => crate::components::EntryKind::Math,
                    };
                    items.push(ItemTy::Value(kind));
                }
                // One that names nothing is no item: its error is its own
                // (DIAGNOSTICS-2.4).
                NodeKind::Macro if macros.contains(&n) && self.names_nothing(t, scope, n) => {
                    nothing = true;
                }
                NodeKind::Macro
                    if macros.contains(&n) && !self.ref_item_tys(t, e, scope, n, &mut items) =>
                {
                    return None;
                }
                _ => {}
            }
        }
        let kinds: Vec<_> = items
            .iter()
            .filter_map(|i| match i {
                ItemTy::Value(k) => Some(*k),
                ItemTy::Other(..) => None,
            })
            .collect();
        let written = d
            .attr(node, "type")
            .and_then(|a| self.rd().attr_text(a))
            .map(|w| match w.trim() {
                "number" => crate::components::EntryKind::Number,
                "text" => crate::components::EntryKind::Text,
                "boolean" => crate::components::EntryKind::Boolean,
                _ => crate::components::EntryKind::Math,
            });
        // A reference among them that names nothing: its error is the only
        // one, whatever `type` says (DIAGNOSTICS-2.4); the item of the
        // type written, else of the items'.
        if nothing {
            if let Body::Repeat { template: sub } = self.outlined(t).elems[e.index()].body {
                self.items_of_nothing.insert(sub);
            }
            return written.or_else(|| {
                (kinds.len() == items.len())
                    .then(|| value_kind(&kinds))
                    .flatten()
            });
        }
        // A written `type` types every item: a value of another value
        // type converts, as on a `<list>` (REPEATS-2.1, repeat.type,
        // LISTS-2.5, LISTS-2.8); anything that isn't a value is an error.
        if let Some(written) = written {
            if kinds.len() == items.len() {
                return Some(written);
            }
            if !self.tables[t.index()].is_box(e) {
                let mut kinds: Vec<&str> = std::iter::once(entry_kind_name(written))
                    .chain(items.iter().map(|i| match i {
                        ItemTy::Value(k) => entry_kind_name(*k),
                        ItemTy::Other(s, _) => s,
                    }))
                    .collect();
                kinds.order();
                kinds.dedup();
                let at = self.outlined(t).elems[e.index()].node;
                self.boxes.box_in_place(
                    &self.settled.templates,
                    &mut self.tables,
                    t,
                    e,
                    types_mixed(self.dast, at, kinds.join(", ")),
                );
            }
            return None;
        }
        if kinds.len() == items.len() {
            if let Some(kind) = value_kind(&kinds) {
                return Some(kind);
            }
            if kinds.is_empty() {
                return None;
            }
        }
        // Objects all of one tag (a rectangle beside a triangle, polygons)
        // are of that type (LISTS-2.5): `object_items` types the item.
        let objects: Option<Vec<ComponentType>> = items
            .iter()
            .map(|i| match i {
                ItemTy::Other(_, ty) => *ty,
                ItemTy::Value(_) => None,
            })
            .collect();
        if objects.is_some_and(|tys| crate::components::types::join(&tys).is_some()) {
            return None;
        }
        let mut distinct: Vec<&str> = items
            .iter()
            .map(|i| match i {
                ItemTy::Value(k) => entry_kind_name(*k),
                ItemTy::Other(s, _) => s,
            })
            .collect();
        distinct.order();
        distinct.dedup();
        // Values of one kind returned above (integer, number and math are
        // one type); anything else of more than one type is an error.
        if distinct.len() > 1 && !self.tables[t.index()].is_box(e) {
            let at = self.outlined(t).elems[e.index()].node;
            self.boxes.box_in_place(
                &self.settled.templates,
                &mut self.tables,
                t,
                e,
                types_mixed(self.dast, at, distinct.join(", ")),
            );
        }
        None
    }

    /// The types of the items reference `m` names, planned from repeat
    /// `e` of template `t` in `scope`, pushed to `out`, its read recorded:
    /// a group's items, a list's entries' type, or the one component's.
    /// False when one has a type outlining can't tell.
    fn ref_item_tys(
        &mut self,
        t: TemplateId,
        e: ElemId,
        scope: ElemId,
        m: NodeId,
        out: &mut Vec<ItemTy>,
    ) -> bool {
        use crate::components::PropType;
        let rd = Reader::new(self.dast, &self.settled);
        let Ok(q) = rd.plan_ref_naming(&mut self.ar, t, scope, m) else {
            return false;
        };
        crate::compile::read::record_read(&mut self.work.reads, t, e, q);
        if let Some((rt, re)) = rd.static_target(&self.ar, t, q)
            && is_plain_group(&self.outlined(rt).elems[re.index()])
            && self.ar.refs[q.index()].prop.is_none()
            && self.ar.refs[q.index()].entries.is_empty()
        {
            return self.group_item_tys(rt, re, out);
        }
        let rd = Reader::new(self.dast, &self.settled);
        // A repeat of one component each, or a collect: what they are.
        if self.ar.refs[q.index()].prop.is_none()
            && self.ar.refs[q.index()].entries.is_empty()
            && let Some((rt, re)) = rd.static_target(&self.ar, t, q)
        {
            let item = self.collected_type(rt, re);
            if let Some(ty) = item.and_then(item_ty) {
                out.push(ty);
                return true;
            }
        }
        // A point's coordinates (`$P.xs`), each a math.
        if rd.names_parts(&self.ar, q) {
            out.push(ItemTy::Value(crate::components::EntryKind::Math));
            return true;
        }
        match rd.ref_type(&self.ar, t, q) {
            Typed::Is(PropType::Is(x) | PropType::ListOf(x)) => match item_ty(x) {
                Some(ty) => {
                    out.push(ty);
                    true
                }
                None => false,
            },
            // An entry of a sort or a shuffle, of the kind of its operands.
            _ => match rd.one_entry_kind(&self.ar, t, q) {
                Some(kind) => {
                    out.push(ItemTy::Value(kind));
                    true
                }
                None => false,
            },
        }
    }

    /// The type of the items of element `x` of template `t` when it is a
    /// repeat whose iterations each hold one component, or a collect.
    fn collected_type(&self, t: TemplateId, x: ElemId) -> Option<ComponentType> {
        if let Body::Collect { component_type, .. } = self.outlined(t).elems[x.index()].body {
            return Some(component_type);
        }
        let rd = Reader::new(self.dast, &self.settled);
        let (bt, one) = rd.one_per_iteration(t, x)?;
        Some(self.outlined(bt).elems[one.index()].component_type)
    }

    /// Whether element `x` of template `t` is a `<list>` written with
    /// nothing in it, whose length no value gives.
    fn list_of_nothing(&self, t: TemplateId, x: ElemId) -> bool {
        let d = self.dast;
        let el = &self.outlined(t).elems[x.index()];
        !el.node.is_none()
            && d.kind(el.node) == NodeKind::Element
            && d.str(el.node) == "list"
            && el.extend.is_none()
            && ["extend", "copy", "copyWithState"]
                .iter()
                .all(|a| d.attr_peek(el.node, a).is_none())
            && el.component_type.live_len().is_none()
            && (d.children(el.node).iter())
                .all(|&n| d.kind(n) == NodeKind::Text && d.str(n).trim().is_empty())
    }

    /// The types of the items a `<group>` `g` of template `t` is in a
    /// `for`: none when it holds nothing, what its one component is when
    /// it holds one (LISTS-2.4), else one item of content. False when
    /// outlining can't tell.
    fn group_item_tys(&mut self, t: TemplateId, g: ElemId, out: &mut Vec<ItemTy>) -> bool {
        let children: Vec<Child> = self.outlined(t).elems[g.index()]
            .children
            .iter()
            .filter(|c| match c {
                Child::Text(s) => !self.dast.strings.get(*s).trim().is_empty(),
                c => !self.rd().uncounted(t, c),
            })
            .cloned()
            .collect();
        match children[..] {
            [] => true,
            [Child::Elem(x)] if is_plain_group(&self.outlined(t).elems[x.index()]) => {
                self.group_item_tys(t, x, out)
            }
            [Child::Elem(x)] => match (self.collected_type(t, x))
                .or_else(|| Some(self.outlined(t).elems[x.index()].component_type))
                .and_then(item_ty)
            {
                Some(ty) => {
                    out.push(ty);
                    true
                }
                None => false,
            },
            [Child::Macro(id)] => {
                let node = self.outlined(t).ref_children[id.index()].node;
                self.ref_item_tys(t, g, g, node, out)
            }
            [Child::Text(_)] => {
                out.push(ItemTy::Value(crate::components::EntryKind::Text));
                true
            }
            _ => {
                out.push(ItemTy::Other("content", None));
                true
            }
        }
    }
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
                // A conditional that may show no case is an item or none,
                // as its conditions say: a count not planned.
                Child::Elem(x)
                    if let Body::Choice(cid) = self.outlined(t).elems[x.index()].body
                        && let def = &self.settled.choices[cid.index()]
                        && def.reactive
                        && def.follows.is_none()
                        && def.conditions.last().is_some_and(Option::is_some) =>
                {
                    return false;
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

/// The error of a repeat at `node` whose items are of types `kinds`: none
/// of its own where it writes neither a `for` nor a `type`, made from
/// another repeat that has it (DIAGNOSTICS-2.5, #5158).
fn types_mixed(d: &Dast, node: NodeId, kinds: String) -> Error {
    let own = node != NodeId::NONE
        && d.kind(node) == NodeKind::Element
        && ["for", "type"]
            .iter()
            .any(|a| d.attr_peek(node, a).is_some());
    match own {
        true => Error::RepeatForTypes { kinds },
        false => Error::BoxedReferent("repeat".into()),
    }
}
