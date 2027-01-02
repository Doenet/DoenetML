//! The walk of a reference's path: from its first name, one part after
//! another, to the steps, the prop and the entries of its plan
//! ([`RefPlan`]).

use super::*;
use crate::dast::PathPart;

/// What a part of the path leads to.
enum Next {
    /// What is next in the same part.
    On,
    /// The next part, or the next index of this one.
    Done,
    /// No further: the plan is what the path has come to.
    End,
    /// A plan made on the way.
    Found(RefId),
}

/// A path being walked, and where it stands.
struct Walk<'s, 'w> {
    rd: &'w SourceReader<'s>,
    ar: &'w mut Arenas,
    /// Where the reference is written, and the reference.
    t: TemplateId,
    scope: ElemId,
    m: NodeId,
    display: Written<'s>,
    /// The names walked, the first of them being name `first` of the
    /// reference, and each with its indices.
    names: &'s [StrId],
    parts: &'w [PathPart],
    first: usize,
    /// The element the first name stands for, when given.
    from: Option<(ElemId, usize)>,
    /// What the first name is.
    e0: ElemId,
    /// Where the path stands.
    at: At,
    cur_t: TemplateId,
    hops: u32,
    steps: Vec<Step>,
    prop: Option<RefProp>,
    entries: Vec<EntryIndex>,
    /// Whether the prop is an entry a math holds (`$m[2]`), which a
    /// further index reads inside.
    held_entry: bool,
    /// Whether an index took a coordinate of an entry of a list of points.
    point_entry: bool,
    /// Past an interface name only props follow, and names inside it,
    /// which lengthen its path (`$cc.h.P`).
    after_iface: bool,
    /// A field of an answer's responses written with an index
    /// (`$a.submittedResponses.r[2].mi`): the answer it is of, whether
    /// it reads the submitted copy, and the length of the path to the
    /// answer; the path after it is walked as a reference from the
    /// answer is, and its input's response read at the end (ANSWERS-1.2).
    responses_from: Option<(TemplateId, ElemId, bool, usize)>,
    /// `$x` naming a component inside a choice's branches, which the
    /// name table registers at the choice (CHOICES-1.5): `$cc.x`.
    /// An index in its first part reads into what it stands for.
    bare_index: bool,
    /// How many of the names are read already.
    read: usize,
    /// Whether the last interface step is through a select of one option.
    iface_single: bool,
    /// The list of components a literal index last picked an item of, and that
    /// item: what props the item has is the list's type's (#4719).
    item_of: Option<(TemplateId, ElemId, ElemId)>,
}

impl SourceReader<'_> {
    /// Walk the path of reference `m` up to name `upto`. `from`, when
    /// given, is the element the name at that place stands for, with no
    /// index after it: the walk starts there.
    pub(super) fn walk_ref_from(
        &self,
        ar: &mut Arenas,
        t: TemplateId,
        scope: ElemId,
        m: NodeId,
        upto: Option<usize>,
        from: Option<(ElemId, usize)>,
    ) -> Result<RefId> {
        let rd = self;
        let _s = crate::trace::tally("plan ref");
        let d = rd.dast;
        let g = crate::trace::tally("parts");
        let display = Written(d, m);
        let names = d.macro_path(m);
        let first = from.map_or(0, |(_, i)| i);
        let names = &names[first..upto.unwrap_or(names.len())];
        let parts: Vec<PathPart> = d.macro_parts(m).skip(first).take(names.len()).collect();
        drop(g);
        let g = crate::trace::tally("lookup");
        // The document the reference is written in (NAMES-1.6).
        let doc = if d.has_source_docs() {
            d.source_doc(m)
        } else {
            0
        };
        let own_child = match from {
            Some((x, _)) => Some(x),
            None => rd.owners_child(ar, t, scope, m, names[0]),
        };
        let mut through = None;
        let (hops, e0) = match own_child {
            Some(x) => (0, x),
            None => {
                let found = rd.lookup_in_doc(t, scope, names[0], doc, m)?;
                through = rd.name_in_source_iteration(ar, t, scope, m, names[0], found)?;
                match &through {
                    Some((hops, _, _, x)) => (*hops, *x),
                    None => found.ok_or_else(|| rd.unknown_name(m, names[0]))?,
                }
            }
        };
        // Written in the content of a copy written in the source, beside
        // the clones the copy holds, a reference doesn't see them: it
        // looks from outside the copy (NAMES-1.4).
        let (hops, e0) = {
            let els = &rd.outlined(t).elems;
            let written = |x: ElemId| {
                let el = &els[x.index()];
                el.node != NodeId::NONE && el.source() == NodeId::NONE && !el.cloned
            };
            if hops == 0
                && own_child.is_none()
                && through.is_none()
                && !rd.settled.attr_owner.contains_key(&m)
                && scope != ROOT_SCOPE
                && written(scope)
                && els[e0.index()].cloned
                && els[e0.index()].node == NodeId::NONE
                && rd.names().id_of(d, names[0]).is_some_and(
                    |id| matches!(rd.names().at_id(t, scope, id), NameHit::One(x) if x == e0),
                )
            {
                rd.lookup_in_doc(t, els[scope.index()].name_scope, names[0], doc, m)?
                    .ok_or_else(|| Error::UnknownName(d.strings.get(names[0]).into()))?
            } else {
                (hops, e0)
            }
        };
        let mut cur_t = match &through {
            Some((_, _, it, _)) => *it,
            None => rd.template_up(t, hops),
        };
        // A case's name alone names nothing: it is no component
        // (REFERENCES-1.9), whatever it tells about its condition.
        if names.len() == 1
            && rd.outlined(cur_t).elems[e0.index()]
                .component_type
                .plays(Role::CaseCondition)
        {
            return Err(Error::UnknownName(d.strings.get(names[0]).into()));
        }
        drop(g);
        let path = crate::trace::tally("path");
        // Most paths are one step: no room for more is reserved.
        let mut steps = match through {
            Some((_, mut steps, ..)) => {
                steps.push(Step::Elem(e0));
                steps
            }
            None => vec![Step::Elem(e0)],
        };
        let mut at = At::Elem(e0);
        // A name after an item that is a record (`$d.P`) names that
        // component of the iteration the item stands for (CHOICES-1.5).
        let mut hops = hops;
        if e0 == ElemId::new(0)
            && let Some(record) = rd.settled.records.get(&cur_t)
        {
            // Read whole it is the iteration's components, as `$t[k]` is;
            // an index into it isn't read yet.
            if d.part_indices(parts[0]).next().is_some() {
                return Err(Error::Unsupported(format!(
                    "'${display}' reads whole an item that holds several components; name one, as $d.P"
                )));
            }
            steps = record.steps.iter().map(|s| s.shifted(hops)).collect();
            hops += record.hops;
            cur_t = record.body;
            at = At::Iteration;
        }
        // A name after an item of several references that hold several
        // components each (`$d.P`): every kind of item must declare it,
        // with one type (CHOICES-1.5); reading it is not done yet.
        if e0 == ElemId::new(0)
            && matches!(at, At::Elem(_))
            && let Some(set) = rd.settled.record_sets.get(&cur_t)
        {
            if parts.len() == 1 || d.part_indices(parts[0]).next().is_some() {
                return Err(Error::Unsupported(format!(
                    "'${display}' reads whole an item that holds several components; name one, as $d.P"
                )));
            }
            let name = d.strings.get(names[1]).trim();
            let mut first: Option<ComponentType> = None;
            for (k, &(st, se)) in set.sources.iter().enumerate() {
                let Some(x) = rd.child_named(st, se, names[1])? else {
                    return Err(Error::NameMissingInBranch {
                        written: format!("${display}").into(),
                        choice: "the items of <repeat for>".into(),
                        name: name.into(),
                        reason: format!(
                            "the items of reference {} of the `<repeat>`'s `for` have no `{name}`, so what it names would change with the item. Give each one, or use a name every item has.",
                            k + 1
                        ).into(),
                        mark: m,
                        args: Box::new(vec![
                            ("reference", format!("${display}")),
                            ("name", name.to_string()),
                            ("kind", "name".to_string()),
                            ("branch", "someItem".to_string()),
                            ("hasName", "other".to_string()),
                            ("container", "repeat".to_string()),
                        ]),
                    });
                };
                let ty = rd.outlined(st).elems[x.index()].component_type;
                match first {
                    None => first = Some(ty),
                    Some(f) if f != ty => {
                        return Err(Error::NameTypeChangesWithBranch {
                            args: Box::new(crate::diagnostics::type_change_args(
                                &format!("${display}"),
                                name,
                                "item",
                                "<repeat>",
                                ("tags", "firstType", f.tag(), "secondType", ty.tag()),
                            )),
                            written: format!("${display}").into(),
                            choice: "the items of <repeat for>".into(),
                            name: name.into(),
                            reason: format!(
                                "`{name}` is a `<{}>` in the items of one reference of the `<repeat>`'s `for` and a `<{}>` in another's, so its type would change with the item. Use the same type, or different names.",
                                f.tag(),
                                ty.tag(),
                            ).into(),
                            mark: m,
                        });
                    }
                    Some(_) => {}
                }
            }
            return Err(Error::Unsupported(format!(
                "'${display}': a name after an item of several references, each holding several components, is not read yet"
            )));
        }
        let mut walk = Walk {
            rd,
            ar,
            t,
            scope,
            m,
            display,
            names,
            parts: &parts,
            first,
            from,
            e0,
            at,
            cur_t,
            hops,
            steps,
            prop: None,
            entries: Vec::new(),
            held_entry: false,
            point_entry: false,
            after_iface: false,
            responses_from: None,
            bare_index: false,
            read: 0,
            iface_single: false,
            item_of: None,
        };
        if let Next::Found(p) = walk.enter()? {
            return Ok(p);
        }
        for i in 0..parts.len() {
            match walk.part(i)? {
                Next::On | Next::Done => {}
                Next::End => break,
                Next::Found(p) => return Ok(p),
            }
        }
        drop(path);
        walk.plan()
    }
}

impl<'s> Walk<'s, '_> {
    /// Goes on to element `x` of the template the path stands in.
    fn step_to(&mut self, x: ElemId) {
        self.steps.push(Step::Elem(x));
        self.at = At::Elem(x);
    }

    /// Goes on through the interface of choice `cid` to `x`, what its first
    /// branch `b` holds, standing for what each holds.
    fn enter_cases(&mut self, cid: ChoiceId, b: TemplateId, x: ElemId) {
        self.steps.push(Step::Iface(cid, Box::new([])));
        self.cur_t = b;
        self.at = At::Elem(x);
        self.after_iface = true;
    }

    /// The plan of the path so far, with no prop and no entry.
    fn path_alone(&mut self) -> RefId {
        self.ar.push_ref(RefPlan {
            then: None,
            hops: self.hops,
            steps: std::mem::take(&mut self.steps),
            prop: None,
            entries: Vec::new(),
            display: RefDisplay::Written,
            node: self.m,
        })
    }

    /// An index `expr` of part `i`: what it reads into, then the entry or the
    /// item it picks there.
    fn index(&mut self, i: usize, part: PathPart, expr: &'s [NodeId]) -> Result<Next> {
        match self.find_one_held(i, part, expr)? {
            Next::On => {}
            n => return Ok(n),
        }
        match self.entry(i, part, expr)? {
            Next::On => {}
            n => return Ok(n),
        }
        let At::Elem(e) = self.at else {
            unreachable!("an entry is read of an element")
        };
        self.item(i, expr, e)
    }

    /// What the first name is where it names a component inside the cases of a
    /// choice (CHOICES-1.5), and an index after it.
    fn enter(&mut self) -> Result<Next> {
        let rd = self.rd;
        let d = self.rd.dast;
        let t = self.t;
        let scope = self.scope;
        let m = self.m;
        let names = self.names;
        let parts = self.parts;
        let first = self.first;
        let display = self.display;
        let from = self.from;
        let e0 = self.e0;
        // `$x[1]` of a collection every case names.
        if from.is_none()
            && let Body::Choice(cid) = rd.outlined(self.cur_t).elems[e0.index()].body
            && rd.choice(cid).reactive
            && d.part_indices(parts[0]).next().is_some()
            && let el = rd.outlined(self.cur_t).elems[e0.index()].name
            && (el == StrId::NONE || rd.names().id_of(d, el) != rd.names().id_of(d, names[0]))
            && let Ok((step, ..)) = rd.iface_step(cid, d.strings.get(names[0]), display)
        {
            self.steps.push(step);
            if let Some(p) =
                rd.index_each_case(self.ar, t, scope, self.hops, &self.steps, m, first, display)?
            {
                return Ok(Next::Found(p));
            }
            self.steps.pop();
        }
        // One to what a case holds, by the name made for it, names a
        // conditional there itself, not a name in its cases.
        let whole = rd.dast.case_lists().is_some_and(|c| c.reads_whole(m));
        let bare = (from.is_none() || self.ar.from_inside) && !whole;
        if bare
            && let Some((b, x, n)) = rd.bare_inner(self.cur_t, e0, names, parts, &mut self.steps)
        {
            self.cur_t = b;
            self.at = At::Elem(x);
            self.after_iface = true;
            self.read = n;
        } else if bare
            && let Some((tpl, x)) = rd.bare_iface(
                self.ar,
                self.cur_t,
                e0,
                m,
                names,
                parts,
                &display,
                &mut self.steps,
            )?
        {
            self.cur_t = tpl;
            self.at = At::Elem(x);
            self.after_iface = true;
            self.bare_index = d.part_indices(parts[0]).next().is_some();
        }
        Ok(Next::On)
    }

    /// Part `i` of the path: a name, and the indices after it.
    fn part(&mut self, i: usize) -> Result<Next> {
        let part = self.parts[i];
        let rd = self.rd;
        let d = self.rd.dast;
        let names = self.names;
        let from = self.from;
        // The element the walk starts at is what the first name and any
        // index after it stand for.
        if i == 0 && from.is_some() && self.ar.index_given.is_none() || i < self.read {
            return Ok(Next::Done);
        }
        // An index after an interface name: read by the index loop.
        let mut index_after_iface = i == 0 && self.bare_index;
        // An element outlined as a box (an earlier compile's, or one
        // outlining could not read) has no props, children or items: a
        // path through it ends at it, and reads as undefined when built
        // (ADR 0027). A box made in place keeps what outlining made of
        // it, so the path goes on, the same in every stage and order
        // (ADR 0031), and the build reads what is under a box as
        // undefined.
        if let At::Elem(e) = self.at
            && (rd.outlined(self.cur_t).elems[e.index()]
                .component_type
                .plays(Role::Refused)
                || rd.select_of_nothing(self.ar, self.cur_t, e))
        {
            return Ok(Next::End);
        }
        // A group holding only a reference stands for what it names
        // (LISTS-2.4, #3853): an index, or a name the group has no
        // prop of (`$g.numItems`, `$g[1]`, `$g.P.x`), reads there.
        if let At::Elem(e) = self.at
            && !self.after_iface
            && self.prop.is_none()
            && (if i == 0 {
                d.part_indices(part).next().is_some()
            } else {
                let ty = rd.outlined(self.cur_t).elems[e.index()].component_type;
                self.ar.prop_sel(d, ty, names[i]).is_none()
            })
            && let Some(x) = rd.through_group_of_one_ref(self.ar, self.cur_t, e, &mut self.steps)?
        {
            self.at = x;
            // To a select with no options, in error.
            if let At::Elem(x) = x
                && rd.select_of_nothing(self.ar, self.cur_t, x)
            {
                return Ok(Next::End);
            }
        }
        // `$l[k].value[j]`: an entry's value is the entry, so the
        // indices after it index inside the entry, as `$l[k][j]`
        // (LISTS-2.3, #4378).
        let entry_value = i > 0
            && d.strings.get(names[i]).trim() == "value"
            && d.part_indices(part).next().is_some()
            && !self.entries.is_empty()
            && matches!(
                self.prop,
                Some(RefProp {
                    sel: PropSel::At(PropAt::List),
                    ..
                })
            );
        if i > 0 && !entry_value {
            match self.name(i, part, &mut index_after_iface)? {
                Next::On => {}
                n => return Ok(n),
            }
        }
        // From inside a pick, the index that picked it is behind.
        let picked = match &self.ar.index_given {
            Some((picked, _)) if i == 0 && from.is_some() => d
                .part_indices(part)
                .position(|expr| expr.first() == Some(picked))
                .unwrap_or(0),
            _ => 0,
        };
        for expr in d.part_indices(part).skip(picked) {
            let n = self.index(i, part, expr)?;
            if matches!(n, Next::End | Next::Found(_)) {
                return Ok(n);
            }
        }
        Ok(Next::On)
    }

    /// The name of part `i`, without its indices. `index_after` is set where
    /// the index after it is read from what an interface name reached.
    fn name(&mut self, i: usize, part: PathPart, index_after: &mut bool) -> Result<Next> {
        let rd = self.rd;
        let d = self.rd.dast;
        let names = self.names;
        let parts = self.parts;
        let display = self.display;
        let name = d.strings.get(names[i]);
        // `$s[k].x` of a sort of points: the point's coordinate
        // (LISTS-2.3, #4313).
        if let Some(RefProp {
            sel: PropSel::At(PropAt::List),
            ..
        }) = self.prop
            && self.entries.last().is_some_and(|x| x.width == 2)
            && let Some(j) = point_coord(name)
            && i + 1 == parts.len()
        {
            self.entries.push(EntryIndex {
                index: IndexPlan::constant(j),
                width: 1,
            });
            return Ok(Next::End);
        }
        // `$r[1].fixed`, `$s[1].numItems`: after an index, a name
        // that names nothing there is a property of the item, when
        // the item is one component (LISTS-2.3).
        match self.at {
            At::Iteration
                if rd.child_named(self.cur_t, ROOT_SCOPE, names[i])?.is_none()
                    && let Some(x) = rd.one_elem(self.cur_t)
                    && (names_prop(
                        rd.outlined(self.cur_t).elems[x.index()].component_type,
                        name,
                    ) || name.trim() == "value"
                        && rd.item_itself(self.cur_t).is_some()
                        // A conditional or a select, read after as
                        // one written there is (#4514).
                        || matches!(
                            rd.outlined(self.cur_t).elems[x.index()].body,
                            Body::Choice(_)
                        )) =>
            {
                self.step_to(x);
            }
            // `$r[1].hide` of an iteration of several is its own,
            // which nothing sets: a component's that writes none,
            // there where the iteration is (LISTS-2.4).
            At::Iteration
                if name.trim() == "hide"
                    && rd.child_named(self.cur_t, ROOT_SCOPE, names[i])?.is_none()
                    && let Some(x) = rd.unhidden_component(self.cur_t) =>
            {
                self.step_to(x);
            }
            At::SelectPick(cid)
                if rd.iface_step(cid, name, display).is_err()
                    && let def = rd.choice(cid)
                    && !def.branches.is_empty()
                    && def.branches.iter().all(|&b| rd.one_elem(b).is_some())
                    && rd
                        .branches_type(&def.branches)
                        // Read through the choice's interface, which
                        // carries only a type it can copy.
                        .is_some_and(|ty| {
                            names_prop(ty, name) && ty.copyable() && !ty.symbolic()
                        }) =>
            {
                let b = def.branches[0];
                let x = rd.one_elem(b).expect("each option holds one");
                self.enter_cases(cid, b, x);
            }
            _ => {}
        }
        // `$g.v` of `<group extend="$r[2]" name="g"/>`: a name the
        // copy has no component or prop of is the iteration's, its
        // value or index (REFERENCES-1.10, #3811).
        if let At::Elem(e) = self.at
            && !self.after_iface
            && let Some((it, iter_steps)) =
                rd.iteration_extended(self.ar, self.cur_t, e, names[i], &self.steps)?
        {
            // The extend's steps are read from the group's
            // template, `hops` up from where this is written: its
            // iteration positions and index cells are as many
            // levels further (the nightly input of 12-29).
            self.steps = iter_steps
                .iter()
                .map(|s| shift_cells(self.ar, &s.shifted(self.hops), self.hops))
                .collect();
            self.cur_t = it;
            self.at = At::Iteration;
        }
        // What follows an element's name is read from its type,
        // body or children, as outlining made them.
        if let At::Elem(e) = self.at
            && !self.after_iface
        {
            rd.outlined_elem(self.cur_t, e)?;
        }
        // An answer's responses, reached by name (ANSWERS-1.2).
        if let At::Elem(e) = self.at
            && !self.after_iface
            && let Some(record) = response_names(name)
            && rd.outlined(self.cur_t).elems[e.index()]
                .component_type
                .def()
                .machinery
                == Some(Machinery::Answer)
        {
            return self.answer_record(i, part, e, name, record);
        }
        // A spreadsheet's cells by address (ADR 0134): `$s.cellB3`,
        // `$s.cells[3][2]`, `$s.rows[3][2]`, `$s.columns[2][3]`,
        // `$s.row3[2]`, `$s.columnB[3]`: the place of its grid at that
        // row and column, read as a cell.
        if let At::Elem(e) = self.at
            && !self.after_iface
            && let sheet_ty = rd.outlined(self.cur_t).elems[e.index()].component_type
            && let Some(sheet) =
                crate::components::containers::spreadsheet::placement::Sheet::of(sheet_ty)
            && sheet_ty.prop_index(name).is_none()
            && let Some((address, read_as)) = GridAddress::of(name)
                .map(|a| (a, None))
                .or_else(|| GridAddress::read_as(name).map(|(a, r)| (a, Some(r))))
        {
            return self.sheet_cell(i, part, e, sheet, address, read_as);
        }
        // `$g.x` of a group holding one conditional, select, group or
        // extend alone, or a reference to one: the group stands for it
        // (LISTS-2.4), and the name is read after it.
        while let At::Elem(e) = self.at
            && !self.after_iface
            && self.prop.is_none()
            && rd.child_named(self.cur_t, e, names[i])?.is_none()
            && let Some(x) = rd.one_stood_for(self.ar, self.cur_t, e, names[i])
            && let el = &rd.outlined(self.cur_t).elems[x.index()]
            && (matches!(el.body, Body::Choice(_))
                || el.component_type.plays(Role::Group)
                // Or an extend of a list that holds the name (#3853).
                || rd.extended_child_named(self.ar, self.cur_t, x, names[i])?.is_some())
        {
            self.step_to(x);
            if let Some(x) = rd.through_group_of_one_ref(self.ar, self.cur_t, x, &mut self.steps)? {
                self.at = x;
            }
        }
        // `$cc.slope`, `$s.slope`: a name no branch carries, which
        // the choice has no prop of, is a prop of the one component
        // every branch holds, all of one type, read through the
        // choice's interface (REFERENCES-1.2, #4514), as `$g.slope`
        // of a group of one is.
        if let At::Elem(e) = self.at
            && !self.after_iface
            && let Body::Choice(cid) = rd.outlined(self.cur_t).elems[e.index()].body
            // A group made from a choice reads names in its
            // branches alone (CHOICES-1.5, NAMES-1.3).
            && {
                let node = rd.outlined(self.cur_t).elems[e.index()].node;
                node == NodeId::NONE
                    || d.kind(node) != NodeKind::Element
                    || d.str(node) != "group"
            }
            && rd.outlined(self.cur_t).elems[e.index()]
                .component_type
                .prop_index(name)
                .is_none()
            && !crate::components::derived::of_every_type(name)
            && let def = rd.choice(cid)
            && (def.reactive || def.num_to_select == Some(1))
            && rd.iface_step(cid, name, display).is_err()
            && !def.branches.is_empty()
            && def.branches.iter().all(|&b| rd.one_elem(b).is_some())
            && rd
                .branches_type(&def.branches)
                .is_some_and(|ty| names_prop(ty, name) && ty.copyable() && !ty.symbolic())
        {
            let b = def.branches[0];
            let x = rd.one_elem(b).expect("each branch holds one");
            if !def.reactive {
                self.steps
                    .push(Step::Item(Collection::Picks, IndexPlan::constant(1)));
            }
            self.enter_cases(cid, b, x);
        }
        let choice_here = match self.at {
            At::Elem(e) if !self.after_iface => {
                match rd.outlined(self.cur_t).elems[e.index()].body {
                    Body::Choice(cid)
                        if (rd.outlined(self.cur_t).elems[e.index()]
                            .component_type
                            .prop_index(name)
                            .is_none()
                            || rd.counts_what_it_shows(self.cur_t, e, name)
                                && rd.iface_step(cid, name, display).is_ok())
                            && !crate::components::derived::of_every_type(name) =>
                    {
                        Some(cid)
                    }
                    _ => None,
                }
            }
            At::SelectPick(cid) => Some(cid),
            _ => None,
        };
        // A name in a `<setup>` among the branches is the choice's own,
        // not one a branch gives (#3899).
        let beside = match self.at {
            At::Elem(e) => rd.child_named(self.cur_t, e, names[i])?.is_some(),
            _ => false,
        };
        if let Some(cid) = choice_here
            && !(beside && rd.iface_step(cid, name, display).is_err())
        {
            match self.name_in_cases(i, part, cid, name, index_after)? {
                Next::On => {}
                n => return Ok(n),
            }
        }
        // A descendant of an interface name: the interface path
        // goes on through it, read in whichever branch is chosen.
        if let At::Elem(e) = self.at
            && self.after_iface
            && !*index_after
            && let Some((child_t, child)) = match rd.child_named(self.cur_t, e, names[i])? {
                Some(c) => Some((self.cur_t, c)),
                // A name each option of a select of one pick (or
                // each case of a conditional) there holds as its
                // one component (`$ok.s.cc`, #3894).
                None => rd
                    .names()
                    .id_of(d, names[i])
                    .and_then(|id| rd.in_each_branch_of(self.cur_t, e, id)),
            }
            && let Some(Step::Iface(..)) = self.steps.last()
        {
            match self.inside_case(i, part, child_t, child, index_after)? {
                Next::On => {}
                n => return Ok(n),
            }
        }
        if !*index_after {
            return self.name_here(i, part, name);
        }
        Ok(Next::On)
    }

    /// A name read through the interface of choice `cid`, whose branches each
    /// have it (CHOICES-1.5).
    fn name_in_cases(
        &mut self,
        i: usize,
        part: PathPart,
        cid: ChoiceId,
        name: &str,
        index_after: &mut bool,
    ) -> Result<Next> {
        let rd = self.rd;
        let d = self.rd.dast;
        let t = self.t;
        let scope = self.scope;
        let m = self.m;
        let names = self.names;
        let parts = self.parts;
        let first = self.first;
        let display = self.display;
        if matches!(self.at, At::Elem(_)) && !rd.choice(cid).reactive {
            // `$s.x` is `$s[1].x` when the select picks one option.
            // Of one that picks several, `x` is a property of
            // the collection, which has none (LISTS-2.3).
            if let At::Elem(e) = self.at
                && rd.choice(cid).num_to_select != Some(1)
            {
                return Err(rd.collection_lacks(m, first + i, self.cur_t, e, name));
            }
            self.steps.push(Step::Item(
                Collection::Picks,
                IndexPlan {
                    terms: vec![IndexTerm::Const(1)],
                },
            ));
        }
        let picked =
            matches!(self.at, At::SelectPick(_)) && d.part_indices(parts[i - 1]).next().is_some();
        // A name inside a choice in a branch: the element made
        // for it.
        if let Some((id, n)) = rd.inner_name(cid, &names[i..], &parts[i..])
            && let Some(&b) = rd.choice(cid).branches.first()
            && let Some(x) = rd.names().entry(b, ROOT_SCOPE, id)
        {
            self.steps.push(Step::Iface(cid, Box::new([id])));
            self.cur_t = b;
            self.at = At::Elem(x);
            self.after_iface = true;
            self.read = i + n;
            return Ok(Next::Done);
        }
        // A response of an answer in a branch: the element made
        // for it once the answers have theirs.
        if rd.response_in_branches(cid, &names[i..]) {
            return Err(if rd.settled.answers_outlined {
                rd.response_in_branches_refused(self.ar, cid, first + i, &names[i..], m)
            } else {
                Error::NoResponse(display.to_string())
            });
        }
        if let Some(error) = rd.inner_name_refused(cid, &names[i..], &parts[i..], m) {
            return Err(error);
        }
        let further = i + 1 < names.len() || d.part_indices(parts[i]).next().is_some();
        let found = rd.iface_step(cid, name, display);
        let (step, tpl, x) = match found.map(|found| rd.ordered_step(found, m, further)) {
            Ok(found) => found,
            Err(e) => {
                return Err(rd
                    .after_branches_of_several(self.ar, cid, first + i, None, picked, m)
                    .unwrap_or(e));
            }
        };
        // A property some branch's component lacks: a warning
        // here, decided at load, and a blank while that branch
        // shows (LISTS-2.4, #4514). After an index into the
        // picks it is an error (CHOICES-1.5).
        if let Some(lacking) = rd.branch_prop(cid, name).and_then(|p| p.lacked.as_deref())
            && matches!(&step, Step::Iface(_, path)
                if rd.names().text(path[0]).starts_with('.'))
        {
            let branch = if rd.choice(cid).reactive {
                "case"
            } else {
                "option"
            };
            if picked {
                return Err(Error::NameMissingInBranch {
                    written: format!("${}", d.macro_written(m)).into(),
                    choice: rd
                        .elem_label(rd.choice(cid).at.0, rd.choice(cid).at.1),
                    name: name.trim().into(),
                    reason: format!(
                        "what some {branch} holds has no `{}`, so what it names would change with the pick. Use a property that what every {branch} holds has.",
                        name.trim()
                    ).into(),
                    mark: m,
                    args: Box::default(),
                });
            }
            let container = {
                let (t, e) = rd.choice(cid).at;
                &rd.outlined(t).elems[e.index()]
            };
            let named = container.name != StrId::NONE;
            self.ar.warn_with(
                m,
                "doenet-w0192",
                &format!(
                    "`${0}`: the component in some {branch} has no property `{1}`, so it gives a blank there. For a value from each, give every {branch} a component that has `{1}`.",
                    d.macro_written(m),
                    name.trim(),
                ),
                Vec::from([
                    ("reference", format!("${}", d.macro_written(m))),
                    ("lackingType", lacking.to_string()),
                    ("hasName", named.to_string()),
                    (
                        "container",
                        if named {
                            d.strings.get(container.name).trim().to_string()
                        } else {
                            container.component_type.tag().to_string()
                        },
                    ),
                    ("property", name.trim().to_string()),
                    ("branch", branch.to_string()),
                ]),
            );
        }
        // A select of one option: each pick is that option, so
        // a select in it is the same in every pick, and an
        // index after its name picks from it (#3894).
        self.iface_single = !rd.choice(cid).reactive && rd.choice(cid).branches.len() == 1;
        self.steps.push(step);
        self.cur_t = tpl;
        self.at = At::Elem(x);
        self.after_iface = true;
        // An index reads into the component the interface
        // name stands for, in whichever branch is chosen
        // (#3894): not yet into a choice or a repeat there.
        if d.part_indices(part).next().is_none() {
            return Ok(Next::Done);
        }
        // A choice there that stands for one value of one type
        // with entries in every case (`$ok.cc[1]`): the index
        // is an entry of the interface's stand-in, the shown
        // case's, read as one written there is.
        if let At::Elem(x) = self.at
            && let Some(Step::Iface(cid, path)) = self.steps.last()
            && let Some((st, sx)) = rd.stood_value(*cid, path, self.cur_t, x)
        {
            self.cur_t = st;
            self.at = At::Elem(sx);
        }
        // A group of several in one case beside a group of one
        // collection in another: they differ (LISTS-2.4).
        if let Some(Step::Iface(cid, path)) = self.steps.last()
            && let Some(error) = rd.iface_groups_differ(*cid, path, m)
        {
            return Err(error);
        }
        if let At::Elem(x) = self.at
            && let x = rd.stood_for(self.cur_t, x)
            && match rd.outlined(self.cur_t).elems[x.index()].body {
                // In a select's one option, the same in every
                // pick: indexed as written (#3901).
                // So is a list over a value in every option: an
                // entry of the pick's value (#4531).
                Body::Repeat { .. } => {
                    !self.iface_single
                        && !crate::components::values::over_value::is_over_value(
                            rd.outlined(self.cur_t).elems[x.index()].component_type,
                        )
                }
                Body::Choice(c) => !(self.iface_single && !rd.choice(c).reactive),
                _ => {
                    let ty = rd.elem(self.cur_t, x).component_type;
                    ty.holds_list_points() || ty.plays(Role::ItemList)
                }
            }
        {
            // An index into collections of one item type: the
            // index each case's is read at, copied case by case
            // (ADR 0143, decision 3).
            if let Some(p) = rd.index_each_case(
                self.ar,
                t,
                scope,
                self.hops,
                &self.steps,
                m,
                first + i,
                display,
            )? {
                return Ok(Next::Found(p));
            }
            // Collections whose items differ: the every-branch
            // error sealing gives, boxing what holds it.
            if let Some(Step::Iface(cid, path)) = self.steps.last()
                && (rd.iface_items_differ(*cid, path, m, &display).is_some()
                    || rd.iface_several_beside_one(*cid, path))
            {
                return Ok(Next::Found(self.path_alone()));
            }
            // A choice in each case or option, whose own don't
            // each hold one component of one type.
            if let Some(Step::Iface(cid, path)) = self.steps.last()
                && let Some(error) = rd.index_into_named_choices(self.ar, *cid, path, display, m)
            {
                return Err(error);
            }
            return Err(Error::Banned(format!(
                "'${display}': an index after an interface name"
            )));
        }
        *index_after = true;
        Ok(Next::On)
    }

    /// Component `child` inside what an interface name reached: the interface
    /// path goes on through it, read in whichever branch is chosen.
    fn inside_case(
        &mut self,
        i: usize,
        part: PathPart,
        child_t: TemplateId,
        child: ElemId,
        index_after: &mut bool,
    ) -> Result<Next> {
        let rd = self.rd;
        let d = self.rd.dast;
        let t = self.t;
        let scope = self.scope;
        let m = self.m;
        let names = self.names;
        let first = self.first;
        let display = self.display;
        self.cur_t = child_t;
        let Some(Step::Iface(_, path)) = self.steps.last_mut() else {
            unreachable!("an interface name was the last step")
        };
        let id = rd
            .names()
            .id_of(d, names[i])
            .expect("a name an element carries");
        let mut longer = path.to_vec();
        longer.push(id);
        *path = longer.into_boxed_slice();
        self.at = At::Elem(child);
        // An index reads into the component the interface
        // name stands for, in whichever branch is chosen
        // (#3894): not yet into a choice or a repeat there.
        if d.part_indices(part).next().is_none() {
            return Ok(Next::Done);
        }
        // A choice there that stands for one value of one type
        // with entries in every case (`$ok.cc[1]`): the index
        // is an entry of the interface's stand-in, the shown
        // case's, read as one written there is.
        if let At::Elem(x) = self.at
            && let Some(Step::Iface(cid, path)) = self.steps.last()
            && let Some((st, sx)) = rd.stood_value(*cid, path, self.cur_t, x)
        {
            self.cur_t = st;
            self.at = At::Elem(sx);
        }
        // A group of several in one case beside a group of one
        // collection in another: they differ (LISTS-2.4).
        if let Some(Step::Iface(cid, path)) = self.steps.last()
            && let Some(error) = rd.iface_groups_differ(*cid, path, m)
        {
            return Err(error);
        }
        if let At::Elem(x) = self.at
            && let x = rd.stood_for(self.cur_t, x)
            && match rd.outlined(self.cur_t).elems[x.index()].body {
                // In a select's one option, the same in every
                // pick: indexed as written (#3901).
                // So is a list over a value in every option: an
                // entry of the pick's value (#4531).
                Body::Repeat { .. } => {
                    !self.iface_single
                        && !crate::components::values::over_value::is_over_value(
                            rd.outlined(self.cur_t).elems[x.index()].component_type,
                        )
                }
                Body::Choice(c) => !(self.iface_single && !rd.choice(c).reactive),
                _ => {
                    let ty = rd.elem(self.cur_t, x).component_type;
                    ty.holds_list_points() || ty.plays(Role::ItemList)
                }
            }
        {
            // An index into collections of one item type: the
            // index each case's is read at, copied case by case
            // (ADR 0143, decision 3).
            if let Some(p) = rd.index_each_case(
                self.ar,
                t,
                scope,
                self.hops,
                &self.steps,
                m,
                first + i,
                display,
            )? {
                return Ok(Next::Found(p));
            }
            // Collections whose items differ: the every-branch
            // error sealing gives, boxing what holds it.
            if let Some(Step::Iface(cid, path)) = self.steps.last()
                && (rd.iface_items_differ(*cid, path, m, &display).is_some()
                    || rd.iface_several_beside_one(*cid, path))
            {
                return Ok(Next::Found(self.path_alone()));
            }
            // A choice in each case or option, whose own don't
            // each hold one component of one type.
            if let Some(Step::Iface(cid, path)) = self.steps.last()
                && let Some(error) = rd.index_into_named_choices(self.ar, *cid, path, display, m)
            {
                return Err(error);
            }
            return Err(Error::Banned(format!(
                "'${display}': an index after an interface name"
            )));
        }
        *index_after = true;
        Ok(Next::On)
    }

    /// A name read from where the path stands: a component inside it, else a
    /// prop.
    fn name_here(&mut self, i: usize, part: PathPart, name: &str) -> Result<Next> {
        let rd = self.rd;
        let d = self.rd.dast;
        let t = self.t;
        let m = self.m;
        let names = self.names;
        let parts = self.parts;
        let first = self.first;
        let display = self.display;
        // `$pl[1].label`: an entry of a list of points stands
        // for the point it comes from, its label that one's
        // (LISTS-1.4, #5312).
        if let At::Elem(e) = self.at
            && name == "label"
            && !self.after_iface
            && let [.., Step::Elem(l), Step::Item(Collection::ListPoints, ip)] = &self.steps[..]
            && *l == e
            && let Some(k) = ip.constant_value()
            && let Some(x) = rd.entry_component(self.ar, self.cur_t, e, k, false)
        {
            self.steps.truncate(self.steps.len() - 2);
            self.step_to(x);
        }
        match self.at {
            // A select's pick always takes the choice branch above.
            At::Iteration | At::SelectPick(_) => {
                let e = rd
                    .child_named(self.cur_t, ROOT_SCOPE, names[i])?
                    .ok_or_else(|| {
                        matches!(self.at, At::Iteration)
                            .then(|| {
                                let (pt, pe) = rd.outlined(self.cur_t).parent?;
                                rd.after_several(
                                    self.cur_t,
                                    &rd.outlined(self.cur_t).children,
                                    rd.outlined(pt).elems[pe.index()].component_type,
                                    first + i,
                                    name,
                                    m,
                                )
                            })
                            .flatten()
                            .unwrap_or_else(|| Error::UnknownName(display.to_string()))
                    })?;
                // `$r[2].d`: an item that is a record is the
                // iteration it stands for, as `$d` is inside
                // the repeat (CHOICES-1.5, #3825).
                if matches!(self.at, At::Iteration)
                    && e == ElemId::new(0)
                    && let Some(record) = rd.settled.records.get(&self.cur_t)
                {
                    self.hops = record.seen_through(&mut self.steps, self.hops).ok_or_else(|| {
                        Error::Unsupported(format!(
                            "'${display}' reads an item that holds several components through a choice or a collection"
                        ))
                    })?;
                    self.cur_t = record.body;
                    self.at = At::Iteration;
                } else {
                    self.step_to(e);
                    // `$r[1].w` of a `w` in a choice there
                    // (CHOICES-1.5).
                    if let Some((b, x, n)) =
                        rd.bare_inner(self.cur_t, e, &names[i..], &parts[i..], &mut self.steps)
                    {
                        self.cur_t = b;
                        self.at = At::Elem(x);
                        self.after_iface = true;
                        self.read = i + n;
                    } else if let Some((tpl, x)) = rd.bare_iface(
                        self.ar,
                        self.cur_t,
                        e,
                        m,
                        &names[i..],
                        &parts[i..],
                        &display,
                        &mut self.steps,
                    )? {
                        self.cur_t = tpl;
                        self.at = At::Elem(x);
                        self.after_iface = true;
                    }
                }
            }
            // `$rp.vertices`, `$rp.vertices[2]`, `$rp.vertex2`: a
            // repeat-like type's items by the names it gives them
            // (ADR 0091), read as `$rp` and `$rp[2]` are.
            At::Elem(e)
                if let Some(k) = (!self.after_iface)
                    .then(|| rd.item_by_name(self.cur_t, e, name))
                    .flatten()
                    // Read whole, the prop that is the list of
                    // them, where the type has one.
                    .filter(|k| {
                        let ty = rd.outlined(self.cur_t).elems[e.index()].component_type;
                        k.is_some()
                            || d.part_indices(part).next().is_some()
                            || ty.prop_index(name).is_none()
                    }) =>
            {
                if let (Some(k), &Body::Repeat { template }) =
                    (k, &rd.outlined(self.cur_t).elems[e.index()].body)
                {
                    if d.part_indices(part).next().is_some() {
                        return Err(Error::PathTooDeep(display.to_string()));
                    }
                    self.steps.push(Step::Iter(IndexPlan::constant(k)));
                    self.cur_t = template;
                    self.at = At::Iteration;
                }
            }
            // `$ps[k].n1`: a name inside a gathered container,
            // in whichever item the index names (CORE-REQUESTS
            // 89).
            At::Elem(e)
                if !self.after_iface
                    && matches!(self.steps.last(), Some(Step::Item(Collection::Gathered, _)))
                    && let Body::Collect {
                        component_type: ck, ..
                    } = rd.outlined(self.cur_t).elems[e.index()].body
                    && ck.def().flags.gathered_whole
                    && self.ar.prop_sel(rd.dast, ck, names[i]).is_none() =>
            {
                let (tt, child) = rd.gathered_named(ck, names[i], &display, &mut self.steps)?;
                if d.part_indices(part).next().is_some() {
                    return Err(Error::PathTooDeep(display.to_string()));
                }
                // Only a prop of it may follow: another name would
                // be read in one item's template.
                let ty = rd.outlined(tt).elems[child.index()].component_type;
                if let Some(&next) = names.get(i + 1)
                    && (i + 2 != parts.len() || self.ar.prop_sel(rd.dast, ty, next).is_none())
                {
                    return Err(Error::PathTooDeep(display.to_string()));
                }
                self.cur_t = tt;
                self.at = At::Elem(child);
            }
            // A descendant of the component: `$g.p`.
            At::Elem(e)
                if let Some(child) = (!self.after_iface)
                    .then(|| rd.child_named(self.cur_t, e, names[i]))
                    .transpose()?
                    .flatten() =>
            {
                self.step_to(child);
                // A name the branches of a choice inside it
                // declare, found at the choice: read through
                // its interface, as `$x` is (`$e.r` in a copy
                // of a pick, #3894).
                if let Some((b, x, n)) =
                    rd.bare_inner(self.cur_t, child, &names[i..], &parts[i..], &mut self.steps)
                {
                    self.cur_t = b;
                    self.at = At::Elem(x);
                    self.after_iface = true;
                    self.read = i + n;
                } else if let Some((tpl, x)) = rd.bare_iface(
                    self.ar,
                    self.cur_t,
                    child,
                    m,
                    &names[i..],
                    &parts[i..],
                    &display,
                    &mut self.steps,
                )? {
                    self.cur_t = tpl;
                    self.at = At::Elem(x);
                    self.after_iface = true;
                }
            }
            // `$e.h` of a value copy (`<list name="e" extend="$l"/>`),
            // which makes no components of its own: the
            // component of that name in what it extends, in
            // the same template, whose value the copy shows
            // (#3163).
            // Through a copy of a copy, and from an iteration to
            // an original outside it, whose component is the
            // same in every iteration: the reference starts
            // there (#4437). Not after an index, which may name
            // an iteration that isn't there: the component is
            // then missing, not the original's.
            At::Elem(e)
                if let Some((ct, child)) = (!self.after_iface)
                    .then(|| rd.extended_child_named(self.ar, self.cur_t, e, names[i]))
                    .transpose()?
                    .flatten()
                    .filter(|&(ct, _)| {
                        ct == self.cur_t
                            || (self.entries.is_empty()
                                && self.prop.is_none()
                                && self.steps.iter().all(|s| matches!(s, Step::Elem(_)))
                                && rd.hops_to(t, ct).is_some())
                    }) =>
            {
                if ct == self.cur_t {
                    self.steps.push(Step::Elem(child));
                } else {
                    self.hops = rd.hops_to(t, ct).expect("filtered");
                    self.steps = vec![Step::Elem(child)];
                    self.cur_t = ct;
                }
                self.at = At::Elem(child);
            }
            // `$s.title` where each option of a select, or each
            // case of a conditional, writes the title: read
            // through it, that of the one shown.
            At::Elem(e)
                if let Some((b, x, through)) = (!self.after_iface)
                    .then(|| rd.described_through(self.cur_t, e, name))
                    .flatten() =>
            {
                self.steps.extend(through);
                self.cur_t = b;
                self.at = At::Elem(x);
                self.after_iface = true;
            }
            // `$s.title` where a repeat, a select or a
            // conditional may hold the title: which it is, the
            // run decides.
            At::Elem(e)
                if !self.after_iface
                    && crate::components::DESCRIBED_THROUGH
                        .iter()
                        .find(|ty| ty.tag() == name)
                        .is_some_and(|&ty| rd.may_be_described_by(self.cur_t, e, ty)) =>
            {
                return Err(Error::Unsupported(format!(
                    "'${display}' of a component whose <{name}> is made by a repeat, a select or a conditional"
                )));
            }
            // `$P.label` of a type with no `label` prop: its
            // `<label>` child, the last, a component of it (ADR
            // 0024, ADR 0075), read as any reference to one is; a
            // title, a caption and a short description the same.
            At::Elem(e)
                if let Some(child) = (!self.after_iface)
                    .then(|| rd.prop_child(self.cur_t, e, name))
                    .flatten() =>
            {
                self.step_to(child);
            }
            // `$B.label` of an extend that writes no label of
            // its own: its source's `<label>` child, which
            // keeps its markup and takes a change
            // (INHERITANCE-1.9, #2984).
            At::Elem(e)
                if let Some(child) = (!self.after_iface && name == "label")
                    .then(|| rd.extended_label_child(self.ar, self.cur_t, e))
                    .flatten() =>
            {
                self.step_to(child);
            }
            At::Elem(e) => {
                return self.prop_of(i, part, e, name);
            }
        }
        Ok(Next::On)
    }

    /// A prop of `e`, or of what it stands for, and the indices after it.
    fn prop_of(&mut self, i: usize, part: PathPart, e: ElemId, name: &str) -> Result<Next> {
        let rd = self.rd;
        let d = self.rd.dast;
        let t = self.t;
        let scope = self.scope;
        let m = self.m;
        let names = self.names;
        let parts = self.parts;
        let first = self.first;
        let display = self.display;
        // `$g.value` of a group of one: a prop the wrapper
        // lacks is its one component's; a setting of its
        // own (`hide`) stays its own (LISTS-2.4).
        let mut e = e;
        while !self.after_iface
            && let Some(child) = rd.one_stood_for(self.ar, self.cur_t, e, names[i])
        {
            self.steps.push(Step::Elem(child));
            e = child;
            self.at = At::Elem(child);
        }
        // A conditional in each case, showing the name
        // from inside it: a prop is of what its own cases
        // name (`$cc.r.numItems`, #5142).
        while self.after_iface
            && let Some(Step::Iface(_, path)) = self.steps.last()
            && let Some(&last) = path.last()
            && let Body::Choice(c) = rd.outlined(self.cur_t).elems[e.index()].body
            && rd.choice(c).reactive
            && let Some(&ib) = rd.choice(c).branches.first()
            && let Some(x) = rd.iface_member(ib, &[last])
            && (ib, x) != (self.cur_t, e)
        {
            self.cur_t = ib;
            e = x;
            self.at = At::Elem(x);
        }
        let component_type = rd.outlined(self.cur_t).elems[e.index()].component_type;
        // `$vl[k].displacement`: an entry of a list of
        // vectors is its displacement, so the name reads,
        // and writes, the entry itself (#4378); its
        // `value` is the same.
        let in_points = matches!(
            self.steps.last(),
            Some(Step::Item(Collection::ListPoints, _))
        );
        let itself = if in_points {
            component_type.entry_itself()
        } else if matches!(
            self.steps.as_slice(),
            [.., Step::Iter(_), Step::Elem(x)] if *x == e
        ) {
            // An entry of a list over a value (#2989).
            rd.item_itself(self.cur_t)
        } else {
            None
        };
        let name = match itself {
            Some(itself) if name == "value" => itself,
            _ => name,
        };
        // A selection that picks one letter stands for
        // it: its text is the letter (CHOICES-1.8).
        let name = if name == "text"
            && component_type.shows_its_one_number()
            && rd.one_pick(self.ar, self.cur_t, e) == Some(Some(crate::components::EntryKind::Text))
        {
            "value"
        } else {
            name
        };
        if component_type.entry_itself() == Some(name)
            && matches!(
                self.steps.last(),
                Some(Step::Item(Collection::ListPoints, _))
            )
            && d.part_indices(part).next().is_none()
        {
            return Ok(Next::Done);
        }
        let component_type = match rd.outlined(self.cur_t).elems[e.index()].body {
            // After `$c[k]` the component is a collected copy.
            Body::Collect {
                component_type: ck, ..
            } if self.steps.len() > 1 => ck,
            // After `$pl[k]` the component is the list's row
            // for that entry (ADR 0041, decision 4): a
            // vector list's a vector (`$vl[k].displacement`,
            // #4378).
            _ if matches!(
                self.steps.last(),
                Some(Step::Item(Collection::ListPoints, _))
            ) =>
            {
                rd.made_row_type(self.cur_t, e)
                    .unwrap_or_else(|| list_row_type(component_type))
            }
            // After `$l[$k]` of a list of components, one
            // of its items, all of one type.
            _ if matches!(self.steps.last(), Some(Step::Item(Collection::Items, _))) => rd
                .item_type_through(self.ar, self.cur_t, e)
                .unwrap_or(component_type),
            _ => component_type,
        };
        // `$l.points[1]`, `$l.points[$k][2]`, `$l.points[2].y`:
        // points of a list, by any index (ADR 0041). The prop is
        // found once per type and spelling (`prop_sel`).
        // An input's short description where it writes
        // none is the empty text, unless it is one the
        // cells core does not make.
        if name == "shortDescription"
            && crate::components::derived::input_short_description(component_type)
        {
            rd.short_description_is_empty(self.cur_t, e, &display.to_string())?;
        }
        // A name read as another (a vector list entry's
        // `value`, its `displacement`).
        let sel = if name != d.strings.get(names[i]).trim() {
            component_type.named_prop(name)
        } else {
            self.ar.prop_sel(rd.dast, component_type, names[i])
        };
        let sel = sel.filter(|_| rd.entries_as_written(self.ar, self.cur_t, e, name) != Some(None));
        // A shape made as a copy of one of its kind
        // (`<polygon extend="$rectangle"/>`) has the props
        // of its own tag only: no author-visible prop
        // its tag lacks (#5109).
        let sel = sel.filter(|_| {
            component_type.def().list.is_none()
                || rd.tag_has_prop(self.cur_t, e, component_type, name)
        });
        // An item of a list of components by an index
        // has the props of the list's type only: a
        // rectangle's width is none in a list of
        // polygons (LISTS-2.8, #4719).
        let list = match self.item_of {
            Some((lt, le, x)) if x == e => Some((lt, le)),
            _ if matches!(self.steps.last(), Some(Step::Item(Collection::Items, _))) => {
                Some((self.cur_t, e))
            }
            _ => None,
        };
        let held = match list {
            Some((lt, le)) => rd.items_type(self.ar, lt, le),
            // So has the item of an iteration.
            None => rd.settled.item_held_as.get(&(self.cur_t, e)).copied(),
        };
        let sel = sel.filter(|_| {
            held.is_none_or(|ty| ty == component_type || ty.named_prop(name).is_some())
        });
        // A name made for an entry by rule is still read,
        // with a warning that suggests the index form
        // (PROPERTIES-1.5, #3448).
        let of_prop = component_type.entry_of_prop(name);
        if (sel.is_some() || named_entry(name).is_some() || of_prop.is_some())
            && component_type.is_entry_name(name)
        {
            self.ar.warn_with(
                m,
                "cells-entry-name",
                &format!(
                    "`${display}` reads an entry by the name made for it, `{name}`, which is deprecated: read it by an index instead (as `$P[2]` or `$P.xs[2]` for a point's second coordinate, `$g.vertices[2]` for a polygon's second vertex)"
                ),
                Vec::from([
                    ("reference", format!("${display}")),
                    ("name", name.to_string()),
                ]),
            );
        }
        // A math's other name for its `numDimensions`,
        // retired: still read, with a warning (#3585).
        if name == "numListItems"
            && sel.is_some()
            && component_type.named_prop("numDimensions").is_some()
        {
            self.ar.warn_with(
                m,
                "cells-renamed-prop",
                &format!(
                    "`${display}`: the property `{name}` of a `<{}>` is deprecated: use `numDimensions` instead",
                    component_type.tag()
                ),
                Vec::from([
                    ("reference", format!("${display}")),
                    ("name", name.to_string()),
                    ("to", "numDimensions".to_string()),
                ]),
            );
        }
        // A prop of a name every branch declares as a
        // collection that this branch's lacks and
        // another's has (`$cc.x.displayDigits` of a
        // repeat and a `<selectFromSequence>`): that
        // one's, which sealing reports as missing in a
        // branch (`doenet-e0093`, ADR 0143).
        let (component_type, sel) = match (sel, self.steps.last()) {
            (None, Some(Step::Iface(cid, path))) if rd.iface_all_collections(*cid, path) => rd
                .choice(*cid)
                .branches
                .iter()
                .find_map(|&b| match rd.iface_hit(b, path) {
                    NameHit::One(x) => {
                        let ty = rd.outlined(b).elems[x.index()].component_type;
                        self.ar
                            .prop_sel(rd.dast, ty, names[i])
                            .map(|s| (ty, Some(s)))
                    }
                    _ => None,
                })
                .unwrap_or((component_type, None)),
            (sel, _) => (component_type, sel),
        };
        let prop_of = |sel| RefProp::of(component_type, sel);
        // `$c.nextControls[2]`, `$c.nextControls[2][1]`,
        // `$c.nextControls[2].x`: a point of a named
        // sequence of points, and `$c.controlVectors[2][2]`
        // the same, a group naming the sequence by its
        // second index (ADR 0091). Any index of the point
        // is an entry of the whole sequence (ADR 0041).
        if let Some((s, indices, side)) = rd.point_sequence(
            self.ar,
            t,
            scope,
            component_type,
            sel,
            names[i],
            part,
            display,
        )? {
            let mut indices = indices.into_iter();
            let Some(point) = indices.next() else {
                if i + 1 != parts.len() {
                    return Err(Error::PathTooDeep(display.to_string()));
                }
                self.prop = Some(prop_of(PropSel::At(PropAt::Sequence(s))));
                return Ok(Next::End);
            };
            let coord = match (indices.next(), parts.get(i + 1)) {
                (Some(expr), None) => Some(rd.plan_entry_index(self.ar, t, scope, expr, display)?),
                (None, Some(_)) => rd.coord_after(self.ar, t, scope, names, parts, i, &display)?,
                (None, None) => None,
                _ => return Err(Error::PathTooDeep(display.to_string())),
            };
            if indices.next().is_some() {
                return Err(Error::PathTooDeep(display.to_string()));
            }
            let point = rd.plan_entry_index(self.ar, t, scope, point, display)?;
            self.prop = Some(prop_of(PropSel::At(PropAt::Sequence(s))));
            // By a second index a value gives, inside the
            // group's sides at each point (#5265).
            if let Some(side) = side {
                let sides = ["controlVectorSides", "controlPointSides"]
                    [usize::from(d.strings.get(names[i]).trim() == "controlPoints")];
                let sides = component_type
                    .prop_index(sides)
                    .expect("a type with a group holds its sides");
                self.prop = Some(prop_of(PropSel::At(PropAt::Position(sides))));
                self.entries
                    .extend(
                        [Some(point), Some(side), coord]
                            .into_iter()
                            .flatten()
                            .map(|index| EntryIndex {
                                index,
                                width: EntryIndex::INSIDE,
                            }),
                    );
                return Ok(Next::End);
            }
            self.entries.push(EntryIndex {
                index: point,
                width: 2,
            });
            if let Some(coord) = coord {
                self.entries.push(EntryIndex {
                    index: coord,
                    width: 1,
                });
            }
            return Ok(Next::End);
        }
        // `$l.numbers[k]`: an entry of a value list, its
        // count known only to the build (ADR 0041); or of
        // one of its named sequences, `$s.means[2]` (ADR
        // 0086).
        let named = matches!(sel, Some(PropSel::At(PropAt::Sequence(_))));
        // `$A.rows.numItems`, `$A.columns.numItems`: how
        // many it has (LISTS-1.3, #3495).
        if let Some(PropSel::Derived { op, .. }) = sel
            && let Some(columns) = crate::components::derived::matrix_line(op)
            && i + 2 == parts.len()
            && d.part_indices(part).next().is_none()
            && d.strings.get(names[i + 1]).trim() == "numItems"
            && d.part_indices(parts[i + 1]).next().is_none()
            && let Some(count) = RefProp::named(
                component_type,
                if columns { "numColumns" } else { "numRows" },
            )
        {
            self.prop = Some(count);
            return Ok(Next::End);
        }
        if named || sel == Some(PropSel::At(PropAt::List)) && component_type.list_width() == 1 {
            let mut indices = d.part_indices(part);
            if let Some(first) = indices.next() {
                if indices.next().is_some() || i + 1 != parts.len() {
                    return Err(Error::PathTooDeep(display.to_string()));
                }
                let index = rd.plan_entry_index(self.ar, t, scope, first, display)?;
                self.entries.push(EntryIndex { index, width: 1 });
            } else if i + 1 != parts.len() {
                return Err(Error::PathTooDeep(display.to_string()));
            }
            self.prop = sel.map(prop_of);
            return Ok(Next::End);
        }
        // A list's points are as many as the element has: an
        // index past them is the missing value when built.
        let list = component_type
            .given_coords()
            .filter(|_| component_type.lists_points())
            .filter(|_| sel == Some(PropSel::At(PropAt::List)));
        let items = (sel == Some(PropSel::TableList))
            .then(|| component_type.table_points())
            .flatten();
        if list.is_some() || items.is_some() {
            let items = items.unwrap_or(&[]);
            let mut indices = d.part_indices(part);
            let Some(first) = indices.next() else {
                // `$poly.vertices.numItems`: how many
                // points, which the list counts itself
                // (`numVertices`, #3852).
                if let Some(&next) = parts.get(i + 1)
                    && i + 2 == parts.len()
                    && d.strings.get(names[i + 1]).trim() == "numItems"
                    && d.part_indices(next).next().is_none()
                    && let Some(len) = component_type
                        .list_len_prop()
                        .filter(|_| list.is_some())
                        .and_then(|n| RefProp::named(component_type, n))
                {
                    self.prop = Some(len);
                    return Ok(Next::End);
                }
                if i + 1 != parts.len() {
                    return Err(Error::PathTooDeep(display.to_string()));
                }
                self.prop = sel.map(prop_of);
                return Ok(Next::End);
            };
            let second = indices.next();
            if indices.next().is_some() {
                return Err(Error::PathTooDeep(display.to_string()));
            }
            let point = rd.plan_entry_index(self.ar, t, scope, first, display)?;
            // The coordinate: a second index, or `.x`, `.y`
            // after the point.
            let coord = match (second, parts.get(i + 1)) {
                (Some(expr), None) => Some(rd.plan_entry_index(self.ar, t, scope, expr, display)?),
                (None, Some(_)) => rd.coord_after(self.ar, t, scope, names, parts, i, &display)?,
                (None, None) => None,
                _ => return Err(Error::PathTooDeep(display.to_string())),
            };
            // A literal point is the element's own: of a
            // list, at any position (past the points it has
            // is the missing value when built); of a
            // table, one it has.
            let fixed = point
                .constant_value()
                .filter(|&k| k >= 1 && (list.is_some() || k as usize <= items.len()));
            let Some(k) = fixed else {
                // Any other is an entry of the whole list's
                // points (ADR 0041).
                let whole = match list {
                    Some(_) => PropSel::At(PropAt::List),
                    None => {
                        let flat: Vec<&str> = items.iter().flatten().copied().collect();
                        if flat.len() > crate::components::MAX_PARTS {
                            return Err(Error::Unsupported(format!(
                                "'${display}': an index other than a literal into more than {} points",
                                crate::components::MAX_PARTS / 2
                            )));
                        }
                        component_type.parts_sel(&flat)
                    }
                };
                self.prop = Some(prop_of(whole));
                self.entries.push(EntryIndex {
                    index: point,
                    width: 2,
                });
                if let Some(coord) = coord {
                    self.entries.push(EntryIndex {
                        index: coord,
                        width: 1,
                    });
                }
                return Ok(Next::End);
            };
            let k = k as usize;
            let point_sel = match list {
                Some(_) => PropSel::At(PropAt::Item(k)),
                None => component_type.parts_sel(&items[k - 1]),
            };
            let coord_sel = |j: usize| match list {
                Some(_) => PropSel::At(PropAt::Coord(k, j)),
                None => PropSel::At(PropAt::Position(point_sel.parts()[j] as usize)),
            };
            self.prop = Some(prop_of(match coord {
                None => point_sel,
                Some(coord) => match coord.entry_in(2) {
                    Some(j) => coord_sel(j - 1),
                    None => {
                        self.entries.push(EntryIndex {
                            index: coord,
                            width: 1,
                        });
                        point_sel
                    }
                },
            }));
            return Ok(Next::End);
        }
        // The coordinates of a point-valued prop: a combined prop
        // (`center`) or a list's point (`vertex3`).
        let given_item = |sel: Option<PropSel>| match sel {
            Some(PropSel::At(PropAt::Item(k))) => component_type.lists_points().then_some(k),
            _ => None,
        };
        let point_parts = matches!(sel, Some(PropSel::Parts { .. })) || given_item(sel).is_some();
        // Coordinate `j` (0-based) of the point-valued prop.
        let part_sel = |j: usize| match (sel, given_item(sel)) {
            (Some(s @ PropSel::Parts { .. }), _) => s
                .parts()
                .get(j)
                .map(|&pi| PropSel::At(PropAt::Position(pi as usize))),
            (_, Some(k)) => (j < 2).then_some(PropSel::At(PropAt::Coord(k, j))),
            _ => None,
        };
        // `$v.head.xs`, `$v.head.x`, `$c.center.coords`: a
        // name after a point-valued prop selects of that
        // point (#3163), as after a list's point.
        if point_parts && d.part_indices(part).next().is_none() && i + 2 == parts.len() {
            let whole_list = d.strings.get(names[i + 1]).trim() == "xs";
            // `$P.xs.numItems`: how many coordinates
            // the point has, its `numDimensions`
            // (#3852).
            if d.strings.get(names[i + 1]).trim() == "numItems"
                && d.part_indices(parts[i + 1]).next().is_none()
                && let Some(rp) = RefProp::named(component_type, "numDimensions")
            {
                self.prop = Some(rp);
                return Ok(Next::End);
            }
            let pick = rd.point_part(self.ar, t, scope, names[i + 1], parts[i + 1], &display)?;
            let n = match sel {
                Some(s @ PropSel::Parts { .. }) => s.parts().len(),
                _ => 2,
            };
            self.prop = match pick {
                None => sel
                    .map(|s| match s {
                        PropSel::Parts { idx, len, .. } => PropSel::Parts {
                            idx,
                            len,
                            list: whole_list,
                        },
                        s => s,
                    })
                    .map(prop_of),
                Some(index) => match index.entry_in(n) {
                    Some(k) => part_sel(k - 1).map(prop_of),
                    None => {
                        self.entries.push(EntryIndex { index, width: 1 });
                        sel.map(prop_of)
                    }
                },
            };
            return Ok(Next::End);
        }
        // `$l.point1[2]`: a coordinate of a point-valued prop.
        if let (true, Some(expr)) = (point_parts, d.part_indices(part).next()) {
            if d.part_indices(part).nth(1).is_some() || i + 1 != parts.len() {
                return Err(Error::PathTooDeep(display.to_string()));
            }
            let index = rd.plan_entry_index(self.ar, t, scope, expr, display)?;
            let n = match sel {
                Some(s @ PropSel::Parts { .. }) => s.parts().len(),
                _ => 2,
            };
            // A literal in range is that coordinate; any
            // other index an entry (ADR 0041).
            self.prop = match index.entry_in(n) {
                Some(k) => part_sel(k - 1).map(prop_of),
                None => {
                    self.entries.push(EntryIndex { index, width: 1 });
                    sel.map(prop_of)
                }
            };
            return Ok(Next::End);
        }
        // `$f.maxima[1][2]`, `$S.points[2]`: entries inside
        // the value a one-cell prop holds, entry then entry
        // (ADR 0041, decision 2: a sequence with no cap stays
        // inside the handle; a number is a sequence of one).
        // A matrix's `rows[2]`, `columns[2][1]`, derived
        // (CORE-REQUESTS row 73), the same.
        // One feedback (`$ans.feedbacks[2]`): an entry of
        // those given, not of their joined text.
        let sel = if component_type.canonical_prop(name) == "feedbacks"
            && d.part_indices(part).next().is_some()
        {
            component_type
                .derived_sel(crate::components::derived::FEEDBACK_ENTRIES)
                .or(sel)
        } else {
            sel
        };
        let in_handle = |s: PropSel| match s {
            PropSel::At(PropAt::Position(_)) => true,
            PropSel::Derived { op, .. } => {
                crate::components::derived::indexed_in_handle(op)
                    || crate::components::derived::pieces_split(op).is_some()
            }
            _ => false,
        };
        if let Some(one) = sel.filter(|&s| in_handle(s))
            && d.part_indices(part).next().is_some()
        {
            // `$eig.eigenvectors[1].x`, `$f.minima[1].x`:
            // a coordinate of an entry by its name, where
            // the entries are vectors or points (the
            // current core's `indexAliases`).
            let named_coords = component_type.entries_name_coords(name)
                || crate::components::types::POINTS_AS_MATH
                    .contains(&component_type.canonical_prop(name));
            let coord = match parts.get(i + 1) {
                None => None,
                Some(&next)
                    if i + 2 == parts.len()
                        && d.part_indices(part).count() == 1
                        && d.part_indices(next).next().is_none()
                        && named_coords =>
                {
                    match d.strings.get(names[i + 1]).trim() {
                        "x" => Some(1),
                        "y" => Some(2),
                        "z" => Some(3),
                        _ => {
                            return Err(Error::PathTooDeep(display.to_string()));
                        }
                    }
                }
                Some(_) => {
                    return Err(Error::PathTooDeep(display.to_string()));
                }
            };
            // A scalar has no entries (NAMES-1.3): one
            // number, boolean, text or function, or one
            // coordinate of a point (`$P.x`). An index into one names
            // nothing in any state, an error at load
            // (DIAGNOSTICS-2.7, #4547).
            // The words an element writes are entries, one each.
            let pieces = component_type.canonical_prop(name) == "functionSymbols"
                || one
                    .derived()
                    .is_some_and(|(op, _)| crate::components::derived::pieces_split(op).is_some());
            let scalar = !pieces
                && (matches!(one, PropSel::At(PropAt::Position(_)))
                    && component_type
                        .prop_type(name)
                        .filter(|pt| {
                            matches!(pt, crate::components::PropType::Is(_))
                        })
                        .and_then(|pt| pt.value_kind())
                        .is_some_and(|k| {
                            matches!(
                                k,
                                ValueKind::Number
                                    | ValueKind::Boolean
                                    | ValueKind::Text
                            )
                        })
                    || (point_coord(name).is_some()
                        && matches!(
                            component_type.default_sel(),
                            Some(PropSel::Parts { .. })
                        ))
                    || (component_type.holds_a_set()
                        && component_type.default_sel() == Some(one))
                    // One function (#5537).
                    || component_type.prop_is_a_function(name));
            // How many indices its value takes: a
            // matrix's two (a row, then an entry), a list
            // of points' two (a point, then a coordinate), a
            // text's pieces' or feedbacks' one.
            let depth = if component_type.def().flags.matrix
                && component_type.handle_sel() == Some(one)
                || named_coords
            {
                Some(2)
            } else if pieces {
                // A piece of a text is a text.
                Some(1)
            } else {
                None
            };
            for (j, expr) in d.part_indices(part).enumerate() {
                if depth.is_some_and(|n| j >= n) {
                    return Err(Error::NotIndexable(display.to_string()));
                }
                let index = rd.plan_entry_index(self.ar, t, scope, expr, display)?;
                if scalar {
                    return Err(match index.constant_value() {
                        Some(entry) => Error::NoEntry {
                            display: display.to_string(),
                            entry,
                            referent: format!("${}.{name}", rd.elem_label(self.cur_t, e)),
                            has: crate::error::Holds::OneValue,
                        },
                        None => Error::NotIndexable(display.to_string()),
                    });
                }
                // The value a math holds, by its name
                // (`$ms.value[1]`): past the entries it is
                // written with, as `$ms[1]` (DIAGNOSTICS-2.7).
                if component_type.handle_sel() == Some(one) {
                    let path: Option<Vec<usize>> = self
                        .entries
                        .iter()
                        .map(|x| {
                            x.index
                                .constant_value()
                                .filter(|&k| k >= 1)
                                .map(|k| k as usize)
                        })
                        .collect();
                    if let Some(path) = path
                        && let Some(n) = rd.written_entries_at(self.ar, self.cur_t, e, &path)
                    {
                        if self.after_iface
                            && (!path.is_empty()
                                || rd.some_branch_has_entry(self.ar, &self.steps, &index))
                        {
                            // One of another case, maybe.
                        } else if path.is_empty() {
                            let r = rd.entry_written(&index, n, self.cur_t, e, display);
                            rd.unless_it_changes(self.ar, m, (self.cur_t, e), r)?;
                        } else {
                            let r = rd.entry_written_at(&index, n, self.cur_t, e, display, &path);
                            rd.at_reference(self.ar, m, r)?;
                        }
                    }
                }
                self.entries.push(EntryIndex {
                    index,
                    width: if component_type.handle_sel() == Some(one) {
                        rd.width_inside(self.ar, self.cur_t, e, &self.entries)
                    } else if !self.entries.is_empty() {
                        EntryIndex::INSIDE
                    } else {
                        // A property's list may hold one value.
                        EntryIndex::IN_HANDLE
                    },
                });
            }
            if let Some(k) = coord {
                self.entries.push(EntryIndex {
                    index: IndexPlan::constant(k),
                    width: EntryIndex::INSIDE,
                });
            }
            self.prop = Some(prop_of(one));
            return Ok(Next::End);
        }
        if d.part_indices(part).next().is_some() {
            // An index on a prop the type lacks names
            // nothing, as the prop alone does (ADR 0046).
            if sel.is_none() {
                return Err(Error::UnknownProp {
                    name: rd.elem_label(self.cur_t, e),
                    tag: rd.written_tag(self.cur_t, e),
                    prop: component_type.canonical_prop(name).into(),
                });
            }
            return Err(Error::PathTooDeep(display.to_string()));
        }
        // A prop name, or a coordinate of a point-valued prop
        // (`$c.center.y`), which must end the path.
        if i + 1 != parts.len() {
            if !point_parts {
                if self.after_iface
                    && let Some(lacks) = rd.nearest_lacking(&self.steps, &names[i..], m)
                {
                    return Err(lacks);
                }
                // A name an item holds, after a
                // collection, with more after it: an
                // error that suggests an index (#5139).
                if sel.is_none() && component_type.lists_items() && !component_type.is_input() {
                    return Err(rd.collection_lacks(m, first + i, self.cur_t, e, name));
                }
                return Err(Error::PathTooDeep(display.to_string()));
            }
            let coord = d.strings.get(names[i + 1]).trim();
            let j = match coord {
                "x" | "1" => 0,
                "y" | "2" => 1,
                _ => return Err(Error::PathTooDeep(display.to_string())),
            };
            if i + 2 != parts.len() {
                return Err(Error::PathTooDeep(display.to_string()));
            }
            self.prop = part_sel(j).map(prop_of);
            return Ok(Next::End);
        }
        // `$a.patternMatch2`: an entry of a list a
        // property holds, as an index names it (#5872).
        if sel.is_none()
            && let Some((of, k)) = of_prop
            && let Some(whole) = component_type.resolve_prop(of)
        {
            self.entries.push(EntryIndex {
                index: IndexPlan::constant(k),
                width: EntryIndex::IN_HANDLE,
            });
            self.prop = Some(prop_of(whole));
            return Ok(Next::End);
        }
        // A matrix written as one, or an array, has no
        // coordinates either.
        if sel.is_none()
            && named_entry(name).is_some()
            && rd.holds_no_coordinates(self.ar, self.cur_t, e)
        {
            return Err(Error::UnknownProp {
                name: rd.elem_label(self.cur_t, e),
                tag: rd.written_tag(self.cur_t, e),
                prop: name.into(),
            });
        }
        // `$m.x2`, `$m.y`: an entry of the value a math
        // or a math input holds, by the current core's
        // names (ADR 0041).
        if sel.is_none()
            && let Some(k) = named_entry(name)
            && let Some(n) =
                rd.held_entries_at(self.ar, (self.cur_t, e), self.after_iface, &self.steps)
        {
            let index = IndexPlan::constant(k);
            self.prop =
                Some(rd.held_entry(index, n, (self.cur_t, e), display, &mut self.entries)?);
            return Ok(Next::End);
        }
        // A scalar written as one has no coordinates
        // (LISTS-1.3, #3241): `$m.x` of `x+1` names nothing,
        // nor does that of `(1,2)+(3,4)` not simplified.
        if sel.is_none()
            && named_entry(name).is_some()
            && (rd.holds_scalar(self.cur_t, e) || rd.writes_an_operation(self.cur_t, e))
        {
            return Err(Error::UnknownProp {
                name: rd.elem_label(self.cur_t, e),
                tag: rd.written_tag(self.cur_t, e),
                prop: name.into(),
            });
        }
        // A `<matrix>` has no coordinates: `.x` names
        // nothing on it (LISTS-1.3, #3241).
        // A repeat's value, where its `for` writes each
        // item as a tuple, reads its entry the same way
        // (LISTS-1.3, #3241). Over what isn't written
        // so the item's type is settled later, so the
        // name stays refused.
        if sel.is_none()
            && !component_type.def().flags.matrix
            && let Some(hsel) = component_type.handle_sel().or_else(|| {
                (rd.iteration_math_item(self.cur_t, e)
                    && named_entry(name).is_some_and(|k| {
                        (rd.entries_written_in_for(self.cur_t)).is_some_and(|n| k as usize <= n)
                    }))
                .then(|| component_type.default_sel())
                .flatten()
            })
            && let Some(k) = named_entry(name)
        {
            self.entries.push(EntryIndex {
                index: IndexPlan::constant(k),
                width: EntryIndex::COORDINATE,
            });
            self.prop = Some(prop_of(hsel));
            return Ok(Next::End);
        }
        let sel = sel.filter(|_| {
            use crate::components::values::list::{is_typed_list, names_nothing};
            let own = component_type.canonical_prop(name);
            // A selection that picks one is no collection
            // and has no count (CHOICES-1.8); a copy or an
            // extend of one is as its source (#5392).
            // So is a sampler of one value, which stands
            // for that number (#5693).
            let uncounted = own == "numItems"
                && (rd.selects_one(self.cur_t, e)
                    && (!matches!(
                        component_type.default_sel(),
                        Some(PropSel::At(PropAt::List))
                    ) || rd.makes_one_value(self.ar, self.cur_t, e, 0))
                    || component_type.tag().starts_with("sample")
                        && rd.samples_one_as_written(self.cur_t, e)
                        && rd.makes_one_value(self.ar, self.cur_t, e, 0));
            // The text, LaTeX and math of a selection's
            // number are that one number's: none where it
            // picks several, or picks no number (#5224).
            let shown = || {
                matches!(own, "text" | "latex" | "math")
                    && component_type.shows_its_one_number()
                    && rd
                        .one_pick(self.ar, self.cur_t, e)
                        .is_some_and(|kind| kind != Some(crate::components::EntryKind::Number))
            };
            // An attribute the core reads is no property
            // (LISTS-2.3).
            let unnamed = || {
                (component_type.prop_defs().iter())
                    .find(|p| p.name == own)
                    .is_some_and(|p| p.unnamed)
            };
            // A list's text and its older count name are
            // no props of it (LISTS-2.3).
            let of_no_list = || names_nothing(name) && is_typed_list(component_type);
            // The style number written on a collect is
            // for its entries, no property of it
            // (LISTS-2.3, #3850).
            let for_entries = || {
                own == "styleNumber" && component_type.gathers_components()
                    // Nor are a running reduction's style number
                    // and digits, which its results show by:
                    // each entry's, not the collection's
                    // (LISTS-2.3).
                    || matches!(
                        own,
                        "styleNumber"
                            | "displayDigits"
                            | "displayDecimals"
                            | "padZeros"
                    ) && component_type.def().flags.settings_for_entries
            };
            // What shows nothing has no `hidden` to read,
            // nor a `hide` (DIAGNOSTICS-2.7, #5057).
            let unshown =
                matches!(own, "hide" | "hidden") && component_type.tag() == "variantControl";
            !(uncounted || unshown || unnamed() || of_no_list() || for_entries() || shown())
        });
        // One that draws one value stands for that number
        // (CHOICES-1.8): its `value` and its `text` are
        // the number's, as it is read itself (#5687).
        if sel.is_none()
            && matches!(name, "value" | "text")
            && (component_type.tag().starts_with("sample")
                || component_type.tag().starts_with("select"))
            && matches!(
                component_type.default_sel(),
                Some(PropSel::At(PropAt::List))
            )
            && rd.makes_one_value(self.ar, self.cur_t, e, 0)
            && rd
                .one_pick(self.ar, self.cur_t, e)
                .is_some_and(|kind| kind == Some(crate::components::EntryKind::Number))
        {
            return Ok(Next::End);
        }
        let Some(sel) = sel else {
            return self.no_prop(i, e, name, component_type);
        };
        self.prop = Some(prop_of(sel));
        Ok(Next::End)
    }

    /// What a name `e` has no prop of is: nothing where some branch lacks it,
    /// else the error that says so.
    fn no_prop(
        &mut self,
        i: usize,
        e: ElemId,
        name: &str,
        component_type: ComponentType,
    ) -> Result<Next> {
        let rd = self.rd;
        let d = self.rd.dast;
        let m = self.m;
        let names = self.names;
        let first = self.first;
        // What some branch lacks names nothing
        // there, whatever the component of another
        // branch has (#4602).
        if self.after_iface
            && let Some(lacks) = rd.nearest_lacking(&self.steps, &names[i..], m)
        {
            return Err(lacks);
        }
        // An older count name is named as written,
        // not as the count it once was (#5256).
        let older = name != "text"
            && crate::components::values::list::names_nothing(name)
            && crate::components::values::list::is_typed_list(component_type);
        let (name, tag, prop): (String, String, String) = (
            rd.written_or_label(m, first + i, self.cur_t, e),
            rd.written_tag(self.cur_t, e),
            if older {
                name.into()
            } else {
                component_type.canonical_prop(name).into()
            },
        );
        if component_type.plays(Role::Group)
            && !self.after_iface
            && let Some(several) = rd.after_several(
                self.cur_t,
                &rd.outlined(self.cur_t).elems[e.index()].children,
                component_type,
                first + i,
                d.strings.get(names[i]),
                m,
            )
        {
            return Err(several);
        }
        // Nor a component of a group made from a
        // reference in error, that error the only
        // one (DIAGNOSTICS-2.4).
        if rd.group_of_an_error(self.ar, self.cur_t, e) {
            return Ok(Next::Found(self.ar.push_ref(RefPlan::nothing(m))));
        }
        // An input that repeats its cells is one
        // component, not a collection of them.
        let collection = older
            || component_type.lists_items()
                && !component_type.is_input()
                && !in_another_case(component_type, &prop);
        // A prop of its items, in their spelling,
        // after a list of values or of objects too
        // (`$l.x` → `$l[1].x`, LISTS-2.3, #5139).
        // A group has an error of its own, and one
        // read through a branch is the branches'.
        let spelled =
            (!older && !self.after_iface && (collection || !component_type.plays(Role::Group)))
                .then(|| {
                    let written = d.strings.get(names[i]).trim();
                    rd.item_spelled(self.ar, self.cur_t, e, component_type, written)
                })
                .flatten();
        Err(if collection || spelled.is_some() {
            rd.collection_lacks(
                m,
                first + i,
                self.cur_t,
                e,
                spelled.as_deref().unwrap_or(&prop),
            )
        } else {
            Error::UnknownProp { name, tag, prop }
        })
    }

    /// A name of answer `e` that tells its responses, and what follows it
    /// (ANSWERS-1.2).
    fn answer_record(
        &mut self,
        i: usize,
        part: PathPart,
        e: ElemId,
        name: &str,
        record: (bool, bool),
    ) -> Result<Next> {
        let rd = self.rd;
        let d = self.rd.dast;
        let t = self.t;
        let scope = self.scope;
        let m = self.m;
        let names = self.names;
        let parts = self.parts;
        let display = self.display;
        // `$a.submittedResponse[2]`: an entry of the one
        // response, a list held as one math (#3668), read
        // inside its handle as a math's entry is.
        if !record.0 && i + 1 == parts.len() && d.part_indices(part).next().is_some() {
            // A choice input that selects several: the text of
            // the choice at that place, live or as submitted
            // (#4551), the answer's own.
            let several = rd.records_list(self.ar, self.cur_t, e);
            let (x, sel) = if several {
                let ty = rd.outlined(self.cur_t).elems[e.index()].component_type;
                (
                    e,
                    ty.resolve_prop("response").expect("an answer's response"),
                )
            } else {
                rd.response_at(self.ar, self.cur_t, e, record, &[], display)?
            };
            if x != e {
                self.steps.push(Step::Elem(x));
            }
            let x_ty = rd.outlined(self.cur_t).elems[x.index()].component_type;
            let several_seq = several
                .then(|| {
                    x_ty.shape().sequence_position(if record.1 {
                        "submittedTexts"
                    } else {
                        "responseTexts"
                    })
                })
                .flatten();
            // A list of texts: its entries, one cell each, live
            // or as submitted (#3668).
            let entry_seq = rd
                .settled
                .entry_responses
                .get(&(self.cur_t, x))
                .and_then(|items| {
                    // Of booleans, the boolean entries.
                    let booleans = items.first().is_some_and(|&q| {
                        rd.ref_value_kind(self.ar, self.cur_t, q) == Some(ValueKind::Boolean)
                    });
                    let name = match (booleans, record.1) {
                        (false, true) => "submittedEntries",
                        (false, false) => "responseEntries",
                        (true, true) => "submittedFlags",
                        (true, false) => "responseFlags",
                    };
                    x_ty.shape().sequence_position(name)
                })
                .or(several_seq);
            // A text has no entries, and an entry's entry is
            // none: an error at the reference (NAMES-1.3).
            let textual = entry_seq.is_none() && rd.response_is_text(self.ar, self.cur_t, e, x);
            if textual || d.part_indices(part).count() > 1 {
                return Err(Error::NotIndexable(display.to_string()));
            }
            let (sel, width) = match entry_seq {
                Some(s) => (PropSel::At(PropAt::Sequence(s)), 1),
                None => (sel, EntryIndex::IN_HANDLE),
            };
            self.prop = Some(RefProp::of(x_ty, sel));
            for expr in d.part_indices(part) {
                let index = rd.plan_entry_index(self.ar, t, scope, expr, display)?;
                self.entries.push(EntryIndex { index, width });
            }
            self.at = At::Elem(x);
            return Ok(Next::End);
        }
        if d.part_indices(part).next().is_some() {
            return Err(Error::ResponsesByIndex {
                path: display.to_string(),
                record: name.to_string(),
            });
        }
        // A field is the path to the input, every name after
        // the record (`.sec1.m`), with no index.
        let field: &[StrId] = if record.0 { &names[i + 1..] } else { &[] };
        if !record.0 && i + 1 != parts.len() {
            return Err(Error::PathTooDeep(display.to_string()));
        }
        if record.0
            && parts[i + 1..]
                .iter()
                .any(|&p| d.part_indices(p).next().is_some())
        {
            // `$a.currentResponses.mi[2]`: an entry of a value
            // it records from outside it
            // (`<considerAsResponses>$mi`), the field the
            // reference written there (#3706), read inside its
            // handle. A text has no entries.
            let (&last, before) = parts.split_last().expect("a part after the record");
            if before[i + 1..]
                .iter()
                .all(|&p| d.part_indices(p).next().is_none())
                && let Ok((x, sel)) =
                    rd.response_at(self.ar, self.cur_t, e, record, &names[i + 1..], display)
                && x != e
                && rd.records_outside(self.cur_t, e, x)
            {
                if d.part_indices(last).count() > 1 {
                    return Err(Error::NotIndexable(display.to_string()));
                }
                let index = d.part_indices(last).next().expect("an index");
                let index = rd.plan_entry_index(self.ar, t, scope, index, display)?;
                // The input it records, of one value.
                let one = rd
                    .settled
                    .value_responses
                    .get(&(self.cur_t, e))
                    .into_iter()
                    .flatten()
                    .find(|&&(_, r)| r == x)
                    .and_then(|&(p, _)| rd.static_target(self.ar, self.cur_t, p))
                    .or_else(|| {
                        let made = rd.settled.answer_responses.get(&(self.cur_t, e))?;
                        let &((up, i), _) = made.iter().find(|(_, r)| *r == x)?;
                        Some((rd.template_up(self.cur_t, up), i))
                    })
                    .is_some_and(|(it, i)| rd.holds_one_entry(self.ar, it, i));
                if one || index.constant_value().is_some_and(|k| k < 1) {
                    return Err(Error::NoResponse(display.to_string()));
                }
                if rd.response_is_text(self.ar, self.cur_t, e, x) {
                    // A choice input selecting several, live: the
                    // text of the choice it selects at that
                    // place, read from the input (#3706).
                    let Some((ty, path, vsel)) = (!record.1)
                        .then(|| rd.several_choices_named(self.ar, self.cur_t, e, x))
                        .flatten()
                        .filter(|_| self.steps.iter().all(|s| matches!(s, Step::Elem(_))))
                    else {
                        return Err(Error::NoResponse(display.to_string()));
                    };
                    self.steps = path;
                    self.prop = Some(RefProp::of(ty, vsel));
                    self.entries.push(EntryIndex { index, width: 1 });
                    self.at = At::Elem(match self.steps.last() {
                        Some(&Step::Elem(c)) => c,
                        _ => unreachable!("a path of elements"),
                    });
                    return Ok(Next::End);
                }
                self.steps.push(Step::Elem(x));
                let x_ty = rd.outlined(self.cur_t).elems[x.index()].component_type;
                self.prop = Some(RefProp::of(x_ty, sel));
                self.entries.push(EntryIndex {
                    index,
                    width: EntryIndex::IN_HANDLE,
                });
                self.at = At::Elem(x);
                return Ok(Next::End);
            }
            // Its responses not yet made: planned again once
            // they are, as `response_at` says.
            if !rd.settled.answers_outlined {
                return Err(Error::NoResponse(display.to_string()));
            }
            // One the answer reads from outside it, by its path
            // (`$r[1].mi`, ANSWERS-2.1).
            if let Some(x) = rd.response_by_path(self.ar, (self.cur_t, e), m, i + 1) {
                let ty = rd.outlined(self.cur_t).elems[x.index()].component_type;
                let name = if record.1 { "submitted" } else { "response" };
                let sel = ty
                    .resolve_prop(name)
                    .ok_or_else(|| Error::NoResponse(display.to_string()))?;
                self.step_to(x);
                self.prop = Some(RefProp::of(ty, sel));
                return Ok(Next::End);
            }
            self.responses_from = Some((self.cur_t, e, record.1, self.steps.len()));
            return Ok(Next::Done);
        }
        let (x, sel) = rd.response_at(self.ar, self.cur_t, e, record, field, display)?;
        // What a line response is now, the line itself, so a line
        // can be made from it (TYPES-2.1, #4481).
        if !record.1
            && x != e
            && let Some((p, _)) = rd.object_response(self.ar, self.cur_t, x)
            && self.ar.refs[p.index()].hops == 0
            && self.steps.iter().all(|s| matches!(s, Step::Elem(_)))
            && let Some(&Step::Elem(line)) = self.ar.refs[p.index()].steps.last()
        {
            self.steps = self.ar.refs[p.index()].steps.clone();
            self.at = At::Elem(line);
            return Ok(Next::End);
        }
        if x != e {
            self.steps.push(Step::Elem(x));
        }
        self.at = At::Elem(x);
        self.prop = Some(RefProp::of(
            rd.outlined(self.cur_t).elems[x.index()].component_type,
            sel,
        ));
        Ok(Next::End)
    }

    /// The cells of spreadsheet `e` an address names (ADR 0134).
    fn sheet_cell(
        &mut self,
        i: usize,
        part: PathPart,
        e: ElemId,
        sheet: crate::components::containers::spreadsheet::placement::Sheet,
        address: GridAddress,
        read_as: Option<ReadAs>,
    ) -> Result<Next> {
        let rd = self.rd;
        let d = self.rd.dast;
        let t = self.t;
        let scope = self.scope;
        let names = self.names;
        let parts = self.parts;
        let display = self.display;
        let mut indices = Vec::new();
        for expr in d.part_indices(part) {
            indices.push(rd.plan_index(self.ar, t, scope, expr, display)?);
        }
        let unindexed = indices.is_empty();
        // A whole row or column an index names (`$s.rows[$n]`,
        // #3367), where a copy reads it as cells: the reference
        // ends at that index of the grid.
        let line = (indices.len() == 1
            && matches!(address, GridAddress::Rows | GridAddress::Columns)
            && (read_as != Some(ReadAs::Point) && self.ar.whole_grid
                || read_as == Some(ReadAs::Point) && self.ar.whole_points)
            && i + 1 == parts.len())
        .then(|| indices[0].clone());
        let placed = address.place(indices);
        // A whole row, column, range or grid, where a copy
        // reads it as cells: the reference ends at the grid,
        // and the copy reads the address from it.
        let whole = placed.is_none()
            && (read_as != Some(ReadAs::Point) && self.ar.whole_grid
                || read_as == Some(ReadAs::Point) && self.ar.whole_points)
            && (unindexed || line.is_some())
            && i + 1 == parts.len();
        if placed.is_none() && !whole {
            return Err(Error::UnsupportedFor {
                reason: "cells",
                message: format!("'${display}': a spreadsheet's whole row, column or range"),
            });
        }
        // Its grid, or its referent's for a linked extend, which
        // is the spreadsheet again (REFERENCES-1.9).
        let grid_of = |x: ElemId| {
            rd.outlined(self.cur_t).elems[x.index()]
                .children
                .iter()
                .find_map(|c| match c {
                    Child::Elem(k)
                        if rd.outlined(self.cur_t).elems[k.index()].component_type
                            == sheet.grid =>
                    {
                        Some(*k)
                    }
                    _ => None,
                })
        };
        let mut grid = grid_of(e);
        let mut sheet_e = e;
        for _ in 0..16 {
            if grid.is_some() {
                break;
            }
            let el = &rd.outlined(self.cur_t).elems[sheet_e.index()];
            let Some(p) = el
                .extend
                .filter(|_| el.copy == crate::dast::CopyKind::Extend)
            else {
                break;
            };
            match rd.static_target(self.ar, t, p) {
                Some((rt, re)) if rt == self.cur_t => {
                    sheet_e = re;
                    grid = grid_of(re);
                }
                _ => break,
            }
        }
        let grid = grid.ok_or_else(|| {
            Error::NoGridYet(format!(
                "'${display}': a cell of a spreadsheet whose grid isn't known where it is written"
            ))
        })?;
        if whole {
            self.step_to(grid);
            if let Some(line) = line {
                self.steps.push(Step::Iter(line));
            }
            return Ok(Next::End);
        }
        let (row, col) = placed.expect("a place");
        let Body::Repeat { template: rows } = rd.outlined(self.cur_t).elems[grid.index()].body
        else {
            return Err(Error::Internal("a spreadsheet's grid is a repeat".into()));
        };
        let item = ElemId::from_index(0);
        let Body::Repeat { template: cols } = rd.outlined(rows).elems[item.index()].body else {
            return Err(Error::Internal("a spreadsheet's row is a repeat".into()));
        };
        self.steps.push(Step::Elem(grid));
        self.steps.push(Step::Iter(row));
        self.steps.push(Step::Elem(item));
        self.steps.push(Step::Iter(col));
        self.steps.push(Step::Elem(item));
        self.cur_t = cols;
        self.at = At::Elem(item);
        // An evaluated cell (#2970): the place's text once its
        // formula is computed, its `text`, or that as a number.
        // A point in a cell: the place's text read as a point.
        if read_as == Some(ReadAs::Point) {
            if parts.len() > i + 1 {
                return Err(Error::Unsupported(format!(
                    "'${display}': a name after a point in a cell"
                )));
            }
            let place_ty = rd.outlined(cols).elems[item.index()].component_type;
            self.prop =
                Some(RefProp::named(place_ty, "point").ok_or_else(|| {
                    Error::Internal("a spreadsheet's place has its point".into())
                })?);
            return Ok(Next::End);
        }
        if read_as == Some(ReadAs::Evaluated) {
            let place_ty = rd.outlined(cols).elems[item.index()].component_type;
            let field = match names.get(i + 1).map(|&n| d.strings.get(n).trim()) {
                None => "evaluated",
                Some(f) if f.eq_ignore_ascii_case("text") => "evaluated",
                Some(f) if f.eq_ignore_ascii_case("number") => "evaluatedNumber",
                Some(_) => {
                    return Err(Error::Unsupported(format!(
                        "'${display}': an evaluated cell's property other than its text or number"
                    )));
                }
            };
            if parts.len() > i + 2
                || parts
                    .get(i + 1)
                    .is_some_and(|&p| d.part_indices(p).next().is_some())
            {
                return Err(Error::Unsupported(format!(
                    "'${display}': more after an evaluated cell's text or number"
                )));
            }
            self.prop = Some(RefProp::named(place_ty, field).ok_or_else(|| {
                Error::Internal("a spreadsheet's place has its evaluated text".into())
            })?);
            return Ok(Next::End);
        }
        Ok(Next::Done)
    }

    /// What an index reads into where the path stands at what holds one
    /// component: that component, through groups, iterations, options and cases
    /// of one (LISTS-2.4, CHOICES-1.8).
    fn find_one_held(&mut self, i: usize, part: PathPart, expr: &'s [NodeId]) -> Result<Next> {
        let rd = self.rd;
        let d = self.rd.dast;
        let t = self.t;
        let scope = self.scope;
        let m = self.m;
        let parts = self.parts;
        let first = self.first;
        let display = self.display;
        // One component stands for the iteration, and a select's one
        // option, the same in every pick, for the select: the index
        // reads into what it holds, through any number of them and
        // groups of one (LISTS-2.4, CHOICES-1.8, #4584).
        for _ in 0..16 {
            match self.at {
                At::Iteration if let Some(x) = rd.one_elem(self.cur_t) => {
                    self.step_to(x);
                }
                // One holding a group of several is told below.
                At::Elem(e)
                    if self.prop.is_none()
                        && !self.after_iface
                        && let Some((b, x)) = rd.sole_option(self.cur_t, e)
                        && rd.group_components(b, x).is_none() =>
                {
                    let picks = Step::Item(Collection::Picks, IndexPlan::constant(1));
                    self.steps.extend([picks, Step::InOption(b), Step::Elem(x)]);
                    self.cur_t = b;
                    self.at = At::Elem(x);
                }
                At::Elem(e)
                    if self.prop.is_none()
                        && !self.after_iface
                        && self.steps.iter().any(|s| !matches!(s, Step::Elem(_)))
                        && let Some(x) = rd.group_one_elem(self.cur_t, e)
                        && rd.entries_of_original(self.ar, self.cur_t, x)? != Some(0) =>
                {
                    self.step_to(x);
                }
                _ => break,
            }
        }
        // `$r[2][1]`: an iteration holding one component, a setup
        // aside, stands for it, and the index reads into it
        // (LISTS-2.4, #4713, #4546, #3794).
        // One holding only a `$ref` stands for what that names.
        // Holding several, it has no entries: the index names
        // nothing, an error that says to name the one meant.
        // `$c[1][2]`: an index after an item of a collect whose
        // source alone says what it gathers reads into that item as
        // where it is written, the value its copy has (LISTS-2.4).
        if let At::Elem(e) = self.at
            && self.prop.is_none()
            && self.entries.is_empty()
            && let [.., Step::Elem(c), Step::Item(Collection::Gathered, ip)] = &self.steps[..]
            && *c == e
            && self.steps[..self.steps.len() - 1]
                .iter()
                .all(|s| matches!(s, Step::Elem(_)))
            && matches!(
                rd.outlined(self.cur_t).elems[e.index()].body,
                Body::Collect { .. }
            )
            && let Some(k) = ip.constant_value().and_then(|k| usize::try_from(k).ok())
            && let Some(found) = rd.gathered_members(self.ar, self.cur_t, e)
            && let Some(&(mt, x)) = k.checked_sub(1).and_then(|k| found.get(k))
            && mt == self.cur_t
        {
            self.steps.truncate(self.steps.len() - 2);
            self.step_to(x);
        }
        if matches!(self.at, At::Iteration) {
            let held = rd
                .components(self.cur_t, &rd.outlined(self.cur_t).children)
                .collect::<Vec<_>>();
            match held[..] {
                [Child::Elem(x)] => {
                    self.step_to(*x);
                }
                [Child::Macro(id)]
                    if rd.within_written_iterations(self.cur_t, &self.steps)
                        && let Some(to) = rd.through_sole_ref(self.ar, self.cur_t, *id)? =>
                {
                    self.hops += to.hops - 1;
                    self.after_iface = to.after_iface;
                    (self.steps, self.cur_t, self.at) = (to.steps, to.t, At::Elem(to.e));
                }
                [_, _, ..] => {
                    let (pt, pe) = rd
                        .outlined(self.cur_t)
                        .parent
                        .expect("an iteration's template has a parent");
                    let tag = rd.written_tag(pt, pe);
                    let index = rd.plan_index(self.ar, t, scope, expr, display)?;
                    return Err(rd.index_into_several(m, self.cur_t, &held, &index, tag, true));
                }
                _ => return Err(Error::NotIndexable(display.to_string())),
            }
        }
        // `$s[2]` of a select of one option that picks one: its pick
        // is that option in every state, so the index reads into the
        // one component the option holds, a setup aside, whatever
        // its type (CHOICES-1.8, #4584, #4728).
        if let At::Elem(e) = self.at
            && !self.after_iface
            && self.prop.is_none()
            && i + 1 == parts.len()
            && let Some((b, x)) = rd.sole_option(self.cur_t, e)
        {
            // Holding a group of several, it holds no one component:
            // an error that says which option.
            if rd.group_components(b, x).is_some() {
                let Body::Choice(cid) = rd.outlined(self.cur_t).elems[e.index()].body else {
                    unreachable!("a sole option is a select's")
                };
                return Err(rd.index_into_branches(self.ar, self.cur_t, e, cid, display, m));
            }
            let picks = Step::Item(Collection::Picks, IndexPlan::constant(1));
            self.steps.extend([picks, Step::InOption(b), Step::Elem(x)]);
            self.cur_t = b;
            self.at = At::Elem(x);
        }
        // One holding only a `$ref`, or a conditional whose one
        // case is always shown holding one, stands for what that
        // names.
        if let At::Elem(e) = self.at
            && !self.after_iface
            && self.prop.is_none()
            && i + 1 == parts.len()
            && self.steps.iter().all(|s| matches!(s, Step::Elem(_)))
            && let Some((b, id)) = rd.sole_branch_ref(self.cur_t, e)
            && let Some(to) = rd.through_sole_ref(self.ar, b, id)?
        {
            self.hops += to.hops - 1;
            self.after_iface = to.after_iface;
            (self.steps, self.cur_t, self.at) = (to.steps, to.t, At::Elem(to.e));
        }
        // `$g[2]`: a group holding one component, a setup aside,
        // stands for it, and the index reads into it, through
        // groups of one (LISTS-2.4, #4584).
        while let At::Elem(e) = self.at
            && self.prop.is_none()
            && let Some(x) = (rd.group_one_elem(self.cur_t, e))
                .or_else(|| rd.module_one_elem(self.cur_t, e))
            // A math written with no entries takes no index: the
            // group's error, at the reference (NAMES-1.3).
            && rd.entries_of_original(self.ar, self.cur_t, x)? != Some(0)
        {
            // A conditional copying one the group references
            // (`<group>$cc</group>`, made a copy of it case by
            // case): the index reads into the one it copies.
            let followed = match rd.outlined(self.cur_t).elems[x.index()] {
                Elem {
                    body: Body::Choice(c),
                    extend: Some(p),
                    ..
                } if rd.choice(c).reactive => {
                    let plan = &self.ar.refs[p.index()];
                    match plan.steps.last() {
                        Some(&Step::Elem(y))
                            if plan.hops == 0
                                && plan.prop.is_none()
                                && plan.entries.is_empty()
                                && plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) =>
                        {
                            Some((plan.steps.clone(), y))
                        }
                        _ => None,
                    }
                }
                _ => None,
            };
            match followed {
                Some((path, y)) => {
                    self.steps = path;
                    self.at = At::Elem(y);
                }
                None => {
                    self.step_to(x);
                }
            }
        }
        // The group reached holds only a reference (`$h[1]` of a group
        // of `$g`, itself a group of `$s`): what that names.
        if let At::Elem(e) = self.at
            && !self.after_iface
            && self.prop.is_none()
            && self.entries.is_empty()
            && let Some(x) = rd.through_group_of_one_ref(self.ar, self.cur_t, e, &mut self.steps)?
        {
            self.at = x;
        }
        // Or a list each case declares by that name.
        if let At::Elem(e) = self.at
            && !self.after_iface
            && self.prop.is_none()
            && self.entries.is_empty()
            && self.steps.iter().all(|s| matches!(s, Step::Elem(_)))
            && let Some(to) = rd.branches_list_in_group(self.ar, self.cur_t, e)?
        {
            self.after_iface = true;
            (self.steps, self.cur_t, self.at) = (to.steps, to.t, At::Elem(to.e));
        }
        if let At::Elem(e) = self.at
            && rd.select_of_nothing(self.ar, self.cur_t, e)
        {
            return Ok(Next::End);
        }
        // `$s[1][2]`: a pick whose every option holds one component,
        // of types that join, stands for it, and the index reads
        // into it, through the choice's interface (LISTS-2.4,
        // #3894).
        if let At::SelectPick(cid) = self.at
            && let def = rd.choice(cid)
            && !def.branches.is_empty()
            && def.branches.iter().all(|&b| rd.one_elem(b).is_some())
            && rd.branches_type(&def.branches).is_some()
        {
            let b = def.branches[0];
            let x = rd.one_elem(b).expect("each option holds one");
            self.enter_cases(cid, b, x);
        }
        // `$a[1][2]`: an iteration that is a conditional whose cases
        // hold lists of points: the point the element made in each
        // case for it is (#4584).
        if let At::Elem(e) = self.at
            && !self.after_iface
            && self.prop.is_none()
            && self.entries.is_empty()
            && !self.steps.iter().all(|s| matches!(s, Step::Elem(_)))
            && let Body::Choice(cid) = rd.outlined(self.cur_t).elems[e.index()].body
            && rd.shows_lists_of_points(cid)
            && let Some(rest) = rd.names_after(m, first + i)
            && let index = rd.plan_index(self.ar, t, scope, expr, display)?
            && let Some(id) =
                rd.branch_item(self.ar, cid, &[], &index, &rest, self.hops, &self.steps)
        {
            self.steps.push(Step::Iface(cid, Box::new([id])));
            return Ok(Next::Found(self.path_alone()));
        }
        // `$cc[2]`, `$s[2]`: a conditional, or a select that picks
        // one, whose every branch shows one component of types that
        // join, stands for what it shows, and the index reads into
        // it through the choice's interface (#3163).
        if let At::Elem(e) = self.at
            && !self.after_iface
            && let Body::Choice(cid) = rd.outlined(self.cur_t).elems[e.index()].body
            && let def = rd.choice(cid)
            && (def.reactive || def.num_to_select == Some(1))
            // A conditional with no `<else>` shows nothing at times,
            // the missing value then (#4584).
            && !def.branches.is_empty()
            && def.branches.iter().all(|&b| rd.one_elem(b).is_some())
            // Of any type the branches join in: a scalar takes no
            // index, the error of any index into one (CHOICES-1.8,
            // #4584). A select's one option is the same in every
            // pick, whatever it holds.
            && rd.branches_alike(&def.branches).is_some()
            // Lists of points are read case by case, below: each is
            // a point of its own (#4584); not yet in an iteration.
            && !(self.steps.iter().all(|s| matches!(s, Step::Elem(_)))
                && rd.shows_lists_of_points(cid))
        {
            let b = def.branches[0];
            // A group of one there stands for its component, as
            // sealing takes it.
            let mut x = rd.one_elem(b).expect("each branch holds one");
            while let Some(y) = rd.group_one_elem(b, x) {
                x = y;
            }
            if !def.reactive {
                self.steps
                    .push(Step::Item(Collection::Picks, IndexPlan::constant(1)));
            }
            self.enter_cases(cid, b, x);
        }
        // `$cc[2]` of a conditional each case of which shows a
        // repeat or a select of several, of items that join: the
        // index is each case's, copied case by case (ADR 0143,
        // #4584).
        if let At::Elem(e) = self.at
            && !self.after_iface
            && let Body::Choice(cid) = rd.outlined(self.cur_t).elems[e.index()].body
            && rd.choice(cid).reactive
        {
            self.steps.push(Step::Iface(cid, Box::new([])));
            if let Some(p) = rd.index_each_case(
                self.ar,
                t,
                scope,
                self.hops,
                &self.steps,
                m,
                first + i,
                display,
            )? {
                return Ok(Next::Found(p));
            }
            self.steps.pop();
        }
        // `$cc[2]` where a branch holds nothing: the index is each
        // other branch's, read through the elements made for it,
        // and names nothing while that one is shown (#5514).
        if let At::Elem(e) = self.at
            && !self.after_iface
            && self.prop.is_none()
            && d.part_indices(part).count() == 1
            && let Body::Choice(cid) = rd.outlined(self.cur_t).elems[e.index()].body
            && rd.nothing_in_some(cid)
            && let Some(rest) = rd.names_after(m, first + i)
            && let index = rd.plan_index(self.ar, t, scope, expr, display)?
            && let Some(id) =
                rd.branch_item(self.ar, cid, &[], &index, &rest, self.hops, &self.steps)
        {
            let (branch, shown) = if rd.choice(cid).reactive {
                ("case", "shown")
            } else {
                self.steps
                    .push(Step::Item(Collection::Picks, IndexPlan::constant(1)));
                ("option", "picked")
            };
            self.steps.push(Step::Iface(cid, Box::new([id])));
            let message = format!(
                "'${}' names nothing while the {branch} {shown} holds nothing: it shows a blank then",
                d.macro_written(m)
            );
            self.ar.warn(rd.extend_mark(m), "doenet-i0054", &message);
            return Ok(Next::Found(self.path_alone()));
        }
        // `$cc[2]` of a conditional whose cases don't each hold one
        // component of one type: an error at the reference, decided
        // at load whatever is shown (CHOICES-1.8, `doenet-e0095`).
        if let At::Elem(e) = self.at
            && !self.after_iface
            && let Body::Choice(cid) = rd.outlined(self.cur_t).elems[e.index()].body
            && let def = rd.choice(cid)
            && !def.branches.is_empty()
            && ((def.reactive
                && !(def.branches.iter().all(|&b| rd.one_elem(b).is_some())
                    && rd.branches_one_type(&def.branches).is_some()))
                // A select that picks one stands for its pick too
                // (CHOICES-1.8): its options must hold one each, of
                // types that join.
                || (def.num_to_select == Some(1)
                    && !(def.branches.iter().all(|&b| rd.one_elem(b).is_some())
                        && rd.branches_one_type(&def.branches).is_some())))
        {
            return Err(rd.index_into_branches(self.ar, self.cur_t, e, cid, display, m));
        }
        Ok(Next::On)
    }

    /// An entry of what the path stands at: of a value, a list or a prop read
    /// already. Goes on where it has none: an index picks an item of it.
    fn entry(&mut self, i: usize, part: PathPart, expr: &'s [NodeId]) -> Result<Next> {
        let rd = self.rd;
        let d = self.rd.dast;
        let t = self.t;
        let scope = self.scope;
        let m = self.m;
        let names = self.names;
        let parts = self.parts;
        let first = self.first;
        let display = self.display;
        let At::Elem(e) = self.at else {
            if let At::SelectPick(cid) = self.at
                && let k = d
                    .part_indices(part)
                    .position(|x| std::ptr::eq(x, expr))
                    .unwrap_or(0)
                && let Some(e) =
                    rd.after_branches_of_several(self.ar, cid, first + i, Some(k), true, m)
            {
                return Err(e);
            }
            // Into unlike options: what the element made in each
            // for it reads (#3894).
            if let At::SelectPick(cid) = self.at
                && let Some(rest) = rd.names_after(m, first + i)
                && let index = rd.plan_index(self.ar, t, scope, expr, display)?
                && let Some(id) =
                    rd.branch_item(self.ar, cid, &[], &index, &rest, self.hops, &self.steps)
            {
                self.steps.push(Step::Iface(cid, Box::new([id])));
                return Ok(Next::Found(self.path_alone()));
            }
            if matches!(self.at, At::SelectPick(_)) {
                return Err(Error::Banned(format!(
                    "'${display}' reaches into a select's option by position; name the content and use $s[k].name"
                )));
            }
            return Err(Error::NotIndexable(display.to_string()));
        };
        // An index into a collect that gathers nothing, in error:
        // that error is the one cause, and the reference shows the
        // blank (DIAGNOSTICS-2.4, #4671).
        if rd.collects_nothing(self.cur_t, e) {
            // Or made from one that gathers, and not settled yet.
            if let Some(x) = rd.collect_it_extends(self.ar, self.cur_t, e)
                && matches!(self.steps.last(), Some(Step::Elem(last)) if *last == e)
            {
                let ip = rd.plan_index(self.ar, t, scope, expr, display)?;
                self.steps.pop();
                self.steps.push(Step::Elem(x));
                self.steps.push(Step::Item(Collection::Gathered, ip));
                self.at = At::Elem(x);
                return Ok(Next::Done);
            }
            return Ok(Next::Found(self.ar.push_ref(RefPlan::nothing(m))));
        }
        // `$p[2]`: a coordinate of a point (a `<math>` may be one).
        let ek = rd.outlined_elem(self.cur_t, e)?.component_type;
        // A set has no entries, and a matrix's value takes two
        // indices, a row then an entry (NAMES-1.3, #4547).
        if ek.holds_a_set() && self.prop.is_none() && self.entries.is_empty() {
            return Err(Error::NotIndexable(display.to_string()));
        }
        if ek.def().flags.matrix && self.entries.iter().filter(|x| x.in_handle()).count() >= 2 {
            return Err(Error::NotIndexable(display.to_string()));
        }
        // `$pl[2][1]`: a coordinate of an entry of a list of points,
        // as of the point alone (LISTS-2.3, #4546).
        if self.point_entry {
            return Err(Error::PathTooDeep(display.to_string()));
        }
        if self.prop.is_none()
            && self.entries.is_empty()
            && matches!(
                self.steps.last(),
                Some(Step::Item(Collection::ListPoints, _))
            )
            && let row = list_row_type(ek)
            && let Some(dsel @ PropSel::Parts { .. }) = row.default_sel()
        {
            if i + 1 != parts.len() {
                return Err(Error::PathTooDeep(display.to_string()));
            }
            let index = rd.plan_entry_index(self.ar, t, scope, expr, display)?;
            let parts_of = dsel.parts();
            rd.entry_written(&index, parts_of.len(), self.cur_t, e, display)?;
            self.point_entry = true;
            self.prop = Some(RefProp::of(
                row,
                match index.entry_in(parts_of.len()) {
                    Some(k) => PropSel::At(PropAt::Position(parts_of[k - 1] as usize)),
                    None => {
                        self.entries.push(EntryIndex { index, width: 1 });
                        dsel
                    }
                },
            ));
            return Ok(Next::Done);
        }
        // `$m[2]` of a math holding its entries: that entry's cell
        // (ADR 0064 §1).
        if self.prop.is_none()
            && let Some(n) =
                rd.held_entries_at(self.ar, (self.cur_t, e), self.after_iface, &self.steps)
        {
            if i + 1 != parts.len() {
                return Err(Error::PathTooDeep(display.to_string()));
            }
            let index = rd.plan_entry_index(self.ar, t, scope, expr, display)?;
            self.prop =
                Some(rd.held_entry(index, n, (self.cur_t, e), display, &mut self.entries)?);
            self.held_entry = true;
            return Ok(Next::Done);
        }
        // `$m[2][1]`: an entry inside the value an entry a math
        // holds (a tuple of tuples), a projection inside its handle
        // (#3163, ADR 0041, decision 2).
        if self.held_entry {
            if i + 1 != parts.len() {
                return Err(Error::PathTooDeep(display.to_string()));
            }
            let index = rd.plan_entry_index(self.ar, t, scope, expr, display)?;
            // Past the entries it is written with, each index
            // before it a literal (`$tt[1][3]`, DIAGNOSTICS-2.7).
            let path: Option<Vec<usize>> = self
                .entries
                .iter()
                .map(|x| {
                    x.index
                        .constant_value()
                        .filter(|&k| k >= 1)
                        .map(|k| k as usize)
                })
                .collect();
            if let Some(path) = path
                && !path.is_empty()
                && let Some(n) = rd.written_entries_at(self.ar, self.cur_t, e, &path)
            {
                let r = rd.entry_written_at(&index, n, self.cur_t, e, display, &path);
                rd.at_reference(self.ar, m, r)?;
            }
            self.entries.push(EntryIndex {
                index,
                width: EntryIndex::INSIDE,
            });
            return Ok(Next::Done);
        }
        // `$a.submittedResponses.ci[2]`: an entry of what a choice
        // input selecting several records, the text of the choice
        // at that place (#3706), read below from the response.
        if self.prop.is_none()
            && self.responses_from.is_some()
            && matches!(ek.response(), Some(ResponseKind::Index(_)))
            && let Some(vsel) = ek.resolve_prop("selectedValue")
        {
            if i + 1 != parts.len() {
                return Err(Error::PathTooDeep(display.to_string()));
            }
            let index = rd.plan_entry_index(self.ar, t, scope, expr, display)?;
            self.entries.push(EntryIndex { index, width: 1 });
            self.prop = Some(RefProp::of(ek, vsel));
            return Ok(Next::Done);
        }
        // `$m[2]`, `$m[1][2]`: an entry of the value a math or a
        // math input holds, entry then entry, a projection inside
        // its handle (ADR 0041, decisions 2 and 3).
        // A math value (a repeat's item over a math list, ADR
        // 0041) holds one alike.
        let hsel = ek.handle_sel().or_else(|| {
            ek.plays(Role::MathValue)
                .then(|| ek.default_sel())
                .flatten()
        });
        if let Some(hsel) = hsel
            && (self.prop.is_none() || self.entries.last().is_some_and(EntryIndex::in_handle))
        {
            if i + 1 != parts.len() {
                return Err(Error::PathTooDeep(display.to_string()));
            }
            let index = rd.plan_entry_index(self.ar, t, scope, expr, display)?;
            // A literal index past the entries it is written
            // with (DIAGNOSTICS-2.7, ADR 0105 §3).
            // After an interface name, the first branch's entries
            // are not every branch's: an error only where no
            // branch has the entry.
            if self.prop.is_none()
                && let Some(n) = rd.written_entries(self.ar, self.cur_t, e)
                && let Err(error) = rd.entry_written(&index, n, self.cur_t, e, display)
                && !(self.after_iface && rd.some_branch_has_entry(self.ar, &self.steps, &index))
            {
                rd.unless_it_changes(self.ar, m, (self.cur_t, e), Err(error))?;
            }
            // An entry inside one (`$tt[1][3]`), each index before
            // it a literal (#3075).
            let path: Option<Vec<usize>> = self
                .entries
                .iter()
                .map(|x| match x.index.constant_value() {
                    Some(k) if k >= 1 && x.in_handle() => Some(k as usize),
                    _ => None,
                })
                .collect();
            if self.prop == Some(RefProp::of(ek, hsel))
                && let Some(path) = path
                && !path.is_empty()
                && let Some(n) = rd.written_entries_at(self.ar, self.cur_t, e, &path)
            {
                let r = rd.entry_written_at(&index, n, self.cur_t, e, display, &path);
                rd.at_reference(self.ar, m, r)?;
            }
            self.entries.push(EntryIndex {
                index,
                width: rd.width_inside(self.ar, self.cur_t, e, &self.entries),
            });
            self.prop = Some(RefProp::of(ek, hsel));
            return Ok(Next::Done);
        }
        // `$l[k][j]`: an entry inside the value an entry of a value
        // list holds, a projection inside its handle (ADR 0041,
        // decisions 2 and 3), as of a math.
        if let Some(RefProp {
            sel: PropSel::At(PropAt::List),
            ..
        }) = self.prop
            && ek.list_width() == 1
            && self
                .entries
                .last()
                .is_some_and(|x| x.width == 1 || x.in_handle())
        {
            if i + 1 != parts.len() {
                return Err(Error::PathTooDeep(display.to_string()));
            }
            let index = rd.plan_entry_index(self.ar, t, scope, expr, display)?;
            // A number, a text or a boolean has no entries
            // (`$nl[2][1]`, NAMES-1.3, DIAGNOSTICS-2.7, #3816).
            if let Some(
                crate::components::EntryKind::Number
                | crate::components::EntryKind::Text
                | crate::components::EntryKind::Boolean,
            ) = ek.list_entry()
            {
                let written = rd.dast.macro_written(m);
                let entry = written
                    .rfind('[')
                    .map_or(&written[..], |end| &written[..end]);
                return Err(match index.constant_value() {
                    Some(k) => Error::NoEntry {
                        display: entry.to_string(),
                        entry: k,
                        referent: format!("${entry}"),
                        has: crate::error::Holds::OneValue,
                    },
                    None => Error::NotIndexable(entry.to_string()),
                });
            }
            // Past the entries of the tuple its entry is written
            // as (`$tl[2][3]` of `(1,2) (3,4)`, DIAGNOSTICS-2.7).
            let path: Option<Vec<usize>> = self
                .entries
                .iter()
                .map(|x| usize::try_from(x.index.constant_value()?).ok())
                .collect();
            if let Some(path) = path
                && let [k, inside @ ..] = &path[..]
                && let Some(n) = rd.written_item_entries(self.ar, self.cur_t, e, *k, inside)
            {
                let r = rd.entry_written_at(&index, n, self.cur_t, e, display, &path);
                rd.at_reference(self.ar, m, r)?;
            }
            self.entries.push(EntryIndex {
                index,
                width: EntryIndex::INSIDE,
            });
            return Ok(Next::Done);
        }
        // A group given by reference in a `<shuffle>` tells whether it
        // is one of several once its clones are made (#3894).
        if self.prop.is_none() && ek.orders_by_draw() {
            let waits = rd.elem_children(self.cur_t, e).into_iter().find(|&y| {
                let el = rd.elem(self.cur_t, y);
                el.clones_pending && el.node == NodeId::NONE && el.component_type.plays(Role::Group)
            });
            if let Some(y) = waits {
                return Err(Error::AwaitsClones {
                    template: self.cur_t.get(),
                    elem: y.get(),
                });
            }
        }
        // `$s[k]` of a `<sort>` or `<shuffle>` of components
        // (LISTS-2.5): the component it shows `k`-th, its child at the
        // position its `componentOrder` holds there.
        if self.prop.is_none()
            && let Some(order) = rd.orders_components(self.cur_t, e)
        {
            let index = rd.plan_entry_index(self.ar, t, scope, expr, display)?;
            let items = rd.items_shuffled(self.ar, self.cur_t, e).map(|x| x.len());
            if index.constant_value().is_none() && items.is_none() {
                return Err(Error::DynamicIndex(display.to_string()));
            }
            if let Some(n) = items
                && index.constant_value().is_some()
                && index.entry_in(n).is_none()
            {
                return Err(Error::NoEntry {
                    display: display.to_string(),
                    entry: index.constant_value().unwrap_or_default(),
                    referent: rd.elem_label(self.cur_t, e),
                    has: crate::error::Holds::Items(n),
                });
            }
            let q = self.ar.push_ref(RefPlan {
                then: None,
                hops: self.hops,
                steps: self.steps.clone(),
                prop: Some(RefProp::of(ek, order)),
                entries: vec![EntryIndex { index, width: 1 }],
                display: RefDisplay::Written,
                node: m,
            });
            self.steps.push(Step::Item(
                Collection::Items,
                IndexPlan {
                    terms: vec![IndexTerm::Cell(q, false)],
                },
            ));
            return Ok(Next::Done);
        }
        // `$l[k].hide`: a property of an entry the author wrote as
        // a component, at a literal place among the list's
        // children, is that component's (LISTS-1.5); and `$l[k]`
        // alone, of one that writes its `hide`, a reference to it,
        // hidden while it is (#2982). Not a sort's or a shuffle's,
        // whose `k`-th entry is the child the run puts there: a
        // property after it is the entry's (#4502).
        if self.prop.is_none()
            && !ek.def().flags.takes_no_whole_write
            && let Some(kids) = rd.authored_entries(self.cur_t, e)
            && let Some(k) = rd
                .plan_index(self.ar, t, scope, expr, display)?
                .entry_in(kids.len())
            && let WrittenEntry::Component(x) = kids[k - 1]
            && (i + 1 < parts.len() || {
                // Not a sort's or a shuffle's, whose entries are
                // its children in another order.
                let node = rd.outlined(self.cur_t).elems[x.index()].node;
                node != NodeId::NONE && rd.dast.attr_peek(node, "hide").is_some()
            })
        {
            self.ar.list_entries.insert(m);
            self.step_to(x);
            return Ok(Next::Done);
        }
        // `$l[k]`: an entry of a value list (ADR 0041), whose
        // count only the build knows.
        // So is one of a list of points whose count is a cell.
        let live_points = ek.lists_points() && ek.live_len().is_some() && !ek.holds_list_points();
        if let Some(dsel @ PropSel::At(PropAt::List)) = ek.default_sel()
            && (ek.list_width() == 1 || live_points)
        {
            // One value picked or sampled is that value, a scalar:
            // an index into it names nothing (#4547).
            if self.prop.is_none()
                && self.entries.is_empty()
                && rd.makes_one_value(self.ar, self.cur_t, e, 0)
            {
                return Err(Error::NotIndexable(display.to_string()));
            }
            // A sort or a shuffle of points holds points, two
            // cells an entry: `$s[k]` is the `k`-th point, and
            // `$s[k].x` its coordinate (LISTS-2.3, #4313).
            let points =
                self.prop.is_none() && (live_points || rd.orders_points(self.ar, self.cur_t, e, 0));
            // `$s[k].x`: its coordinate, read by the name after it.
            let coord_next = points
                && i + 2 == parts.len()
                && names
                    .get(i + 1)
                    .is_some_and(|&n| point_coord(rd.dast.strings.get(n)).is_some());
            // `$l[k].value[j]`: inside the entry, read by the
            // indices after it (#4378).
            let value_next = !points
                && i + 2 == parts.len()
                && rd.dast.strings.get(names[i + 1]).trim() == "value"
                && rd.dast.part_indices(parts[i + 1]).next().is_some();
            // `$s[k].anchor`: where the row a sort or a shuffle
            // makes for its `k`-th entry is drawn, which a drag of
            // that row moves (#4378).
            if !points
                && self.prop.is_none()
                && self.entries.is_empty()
                && i + 2 == parts.len()
                && rd.made_row_type(self.cur_t, e).is_some()
                && rd.literal_operands(self.ar, self.cur_t, e)
                && rd.dast.part_indices(parts[i + 1]).next().is_none()
                && ["anchor", "anchorX", "anchorY", "draggable"]
                    .iter()
                    .any(|a| {
                        rd.dast
                            .strings
                            .get(names[i + 1])
                            .trim()
                            .eq_ignore_ascii_case(a)
                    })
            {
                let ip = rd.plan_index(self.ar, t, scope, expr, display)?;
                self.steps.push(Step::Item(Collection::ListPoints, ip));
                return Ok(Next::Done);
            }
            if self.prop.is_some() || (i + 1 != parts.len() && !coord_next && !value_next) {
                return Err(Error::PathTooDeep(display.to_string()));
            }
            let index = rd.plan_entry_index(self.ar, t, scope, expr, display)?;
            let width = if points { 2 } else { 1 };
            self.entries.push(EntryIndex { index, width });
            self.prop = Some(RefProp::of(ek, dsel));
            return Ok(Next::Done);
        }
        // Its entries: its default prop's parts (a point's two), else
        // its `coords` (a tuple's, whose default is its value, #3417).
        if let Some(dsel @ PropSel::Parts { .. }) = ek
            .default_sel()
            .filter(|s| matches!(s, PropSel::Parts { .. }))
            .or_else(|| ek.resolve_prop("coords"))
        {
            if self.prop.is_some() || i + 1 != parts.len() {
                return Err(Error::PathTooDeep(display.to_string()));
            }
            let index = rd.plan_entry_index(self.ar, t, scope, expr, display)?;
            let parts_of = dsel.parts();
            // As many entries as its text has (a math held as a
            // tuple), else its parts (a point's two): a literal
            // past them can never give anything (DIAGNOSTICS-2.7).
            let n = rd
                .written_entries(self.ar, self.cur_t, e)
                .unwrap_or(parts_of.len());
            rd.entry_written(&index, n, self.cur_t, e, display)?;
            // A literal in range is that coordinate; any other
            // index is an entry of them, the missing value when it
            // names none (ADR 0041).
            self.prop = Some(RefProp::of(
                ek,
                match index.entry_in(n) {
                    Some(k) => PropSel::At(PropAt::Position(parts_of[k - 1] as usize)),
                    None => {
                        self.entries.push(EntryIndex { index, width: 1 });
                        dsel
                    }
                },
            ));
            return Ok(Next::Done);
        }
        // `$l[2]` of a list of components (LISTS-2.5): its item
        // at that place, a list of components in it flattened
        // (LISTS-2.5); a literal index only.
        if self.prop.is_none() && ek.plays(Role::ItemList) {
            // Of one made from a name the cases of a conditional
            // declare: that item of the case shown (#3840).
            if let Some((x, cid)) = rd.cases_listed(self.cur_t, e) {
                let mut shown = self.steps.clone();
                shown.push(Step::Elem(x));
                shown.push(Step::Iface(cid, Box::new([])));
                if let Some(p) =
                    rd.index_each_case(self.ar, t, scope, self.hops, &shown, m, first + i, display)?
                {
                    return Ok(Next::Found(p));
                }
            }
            let mut index = rd.plan_index(self.ar, t, scope, expr, display)?;
            let items = rd.list_items(self.cur_t, e);
            // The copy a `$s` of a sort of components becomes there,
            // as many items as it orders, isn't made yet.
            for c in &items {
                if let Child::Macro(id) = *c {
                    let node = rd.outlined(self.cur_t).ref_children[id.index()].node;
                    let q = rd.plan_ref_naming(self.ar, self.cur_t, e, node)?;
                    if self.ar.refs[q.index()].prop.is_none()
                        && rd
                            .static_target(self.ar, self.cur_t, q)
                            .is_some_and(|(rt, x)| rd.orders_components(rt, x).is_some())
                    {
                        return Err(Error::AwaitsClones {
                            template: self.cur_t.get(),
                            elem: e.get(),
                        });
                    }
                }
            }
            // An item a repeat or a select among them makes: its
            // iteration or its pick (LISTS-2.5).
            match rd.item_made_by(self.cur_t, &items, &index) {
                ItemMade::Iteration(x, template, ip) => {
                    self.steps.push(Step::Elem(x));
                    self.steps.push(Step::Iter(ip));
                    self.cur_t = template;
                    self.at = At::Iteration;
                    return Ok(Next::Done);
                }
                ItemMade::Pick(x, cid, ip) => {
                    self.steps.push(Step::Elem(x));
                    self.steps.push(Step::Item(Collection::Picks, ip));
                    self.at = At::SelectPick(cid);
                    return Ok(Next::Done);
                }
                ItemMade::Gathered(x, ip) => {
                    self.steps.push(Step::Elem(x));
                    self.steps.push(Step::Item(Collection::Gathered, ip));
                    self.at = At::Elem(x);
                    return Ok(Next::Done);
                }
                ItemMade::Ordered(x, order, index) => {
                    self.steps.push(Step::Elem(x));
                    let of = rd.outlined(self.cur_t).elems[x.index()].component_type;
                    let q = self.ar.push_ref(RefPlan {
                        then: None,
                        hops: self.hops,
                        steps: self.steps.clone(),
                        prop: Some(RefProp::of(of, order)),
                        entries: vec![EntryIndex { index, width: 1 }],
                        display: RefDisplay::Written,
                        node: m,
                    });
                    self.steps.push(Step::Item(
                        Collection::Items,
                        IndexPlan {
                            terms: vec![IndexTerm::Cell(q, false)],
                        },
                    ));
                    self.at = At::Elem(x);
                    return Ok(Next::Done);
                }
                ItemMade::PastAll(n) => {
                    let k = index.constant_value().unwrap_or_default();
                    return Err(Error::NoEntry {
                        display: display.to_string(),
                        entry: k,
                        referent: rd.elem_label(self.cur_t, e),
                        has: crate::error::Holds::Items(usize::try_from(n).unwrap_or(0)),
                    });
                }
                ItemMade::NotCounted => {
                    return Err(Error::Unsupported(format!(
                        "'${display}': an index into a <list> past a repeat whose count only the run knows"
                    )));
                }
                ItemMade::Written(k) => {
                    index = IndexPlan::constant(k);
                }
                ItemMade::NoneMade => {}
            }
            // An index only the run decides: one of its children,
            // as the build counts them, where they are its items.
            let Some(k) = index.constant_value() else {
                let flat = items.len()
                    == rd.outlined(self.cur_t).elems[e.index()]
                        .children
                        .iter()
                        .filter(|c| !matches!(c, Child::Text(_)))
                        .count();
                if !flat {
                    return Err(Error::DynamicIndex(display.to_string()));
                }
                self.steps.push(Step::Item(Collection::Items, index));
                return Ok(Next::Done);
            };
            let item = usize::try_from(k)
                .ok()
                .and_then(|k| k.checked_sub(1))
                .and_then(|k| items.get(k).cloned());
            self.ar.list_entries.insert(m);
            match item {
                Some(Child::Elem(x)) => {
                    self.step_to(x);
                    self.item_of = Some((self.cur_t, e, x));
                }
                // An item written as a reference: what it names,
                // from the list: an element of the template the
                // path is in, an iteration of a repeat there, or an
                // entry of what orders components (#5331).
                Some(Child::Macro(id)) => {
                    let node = rd.outlined(self.cur_t).ref_children[id.index()].node;
                    let q = rd.plan_ref_naming(self.ar, self.cur_t, e, node)?;
                    let plan = &self.ar.refs[q.index()];
                    let plain = plan.hops == 0
                        && plan.prop.is_none()
                        && plan.entries.is_empty()
                        && self.steps.iter().all(|s| matches!(s, Step::Elem(_)));
                    let named = plain
                        .then(|| rd.named_by_steps(self.cur_t, &plan.steps))
                        .flatten();
                    let Some((into, x)) = named else {
                        return Err(Error::Unsupported(format!(
                            "'${display}' names an item of a <list> that is a reference to no one component"
                        )));
                    };
                    // Its indices are read from where the list is.
                    self.steps = steps_from_below(self.ar, q, self.hops);
                    self.item_of = x.map(|x| (self.cur_t, e, x));
                    self.at = match (self.steps.last(), x) {
                        (Some(Step::Iter(_)), _) | (_, None) => At::Iteration,
                        (_, Some(x)) => At::Elem(x),
                    };
                    self.cur_t = into;
                }
                // Past its items (DIAGNOSTICS-2.7).
                _ => {
                    return Err(Error::NoEntry {
                        display: display.to_string(),
                        entry: k,
                        referent: rd.elem_label(self.cur_t, e),
                        has: crate::error::Holds::Items(items.len()),
                    });
                }
            }
            return Ok(Next::Done);
        }
        Ok(Next::On)
    }

    /// An item of what the path stands at, of the kind its body says.
    fn item(&mut self, i: usize, expr: &'s [NodeId], e: ElemId) -> Result<Next> {
        let rd = self.rd;
        let t = self.t;
        let scope = self.scope;
        let m = self.m;
        let parts = self.parts;
        let display = self.display;
        // The step's kind is the body's (ADR 0032, decision 5): the
        // build walks what the kind says and asks no type.
        match rd.outlined(self.cur_t).elems[e.index()].body {
            Body::Repeat { template } => {
                let ip = rd.plan_index(self.ar, t, scope, expr, display)?;
                // Past the iterations its DoenetML fixes: an error
                // at the reference (DIAGNOSTICS-2.7).
                if let Some(n) = rd.written_iterations(self.cur_t, e)
                    && let Some(k) = ip.constant_value()
                    && k > n
                {
                    let has = crate::error::Holds::Iterations(usize::try_from(n).unwrap_or(0));
                    let error = rd.past_made(m, self.cur_t, e, k, has);
                    rd.at_reference(self.ar, m, Err(error))?;
                    return Ok(Next::Found(rd.nothing(self.ar, m)));
                }
                // An index that an iteration's position gives,
                // past them in an iteration the DoenetML fixes:
                // an error at the reference, at the load
                // (DIAGNOSTICS-2.7, #3853).
                if let Some(n) = rd.written_iterations(self.cur_t, e)
                    && let Some(k) = rd.largest_index(t, &ip)
                    && k > n
                {
                    let has = crate::error::Holds::Iterations(usize::try_from(n).unwrap_or(0));
                    self.ar.error_at(m, &rd.past_made(m, self.cur_t, e, k, has));
                }
                self.steps.push(Step::Iter(ip));
                self.cur_t = template;
                self.at = At::Iteration;
            }
            // An item of a collect is no collect (`$c[1][1]`).
            Body::Collect { .. }
                if matches!(self.steps.last(), Some(Step::Item(Collection::Gathered, _))) =>
            {
                return Err(Error::NotIndexable(display.to_string()));
            }
            // A collect's item: still that component.
            Body::Collect { .. } => {
                let ip = rd.plan_index(self.ar, t, scope, expr, display)?;
                self.steps.push(Step::Item(Collection::Gathered, ip));
            }
            Body::Choice(cid)
                if !rd.choice(cid).reactive && (!self.after_iface || self.iface_single) =>
            {
                let ip = rd.plan_index(self.ar, t, scope, expr, display)?;
                // Which option a pick is comes from the seed, not a
                // cell.
                if ip.is_dynamic() {
                    return Err(Error::DynamicIndex(display.to_string()));
                }
                // Named in a pick, one that picks one stands for the
                // component it shows, which has no picks to index.
                if self.after_iface && rd.choice(cid).num_to_select == Some(1) {
                    let ty = rd.branches_type(&rd.choice(cid).branches);
                    if ty.is_some_and(|ty| {
                        matches!(
                            crate::components::PropType::Is(ty).value_kind(),
                            Some(ValueKind::Text | ValueKind::Number | ValueKind::Boolean)
                        )
                    }) {
                        return Err(Error::NotIndexable(display.to_string()));
                    }
                    return Err(Error::Unsupported(format!(
                        "'${display}' is an index into the one pick of a <select> in an option: name what its options hold, and index that"
                    )));
                }
                // A select of one pick is what it shows, so a name
                // after an index into it reads into the pick
                // (CHOICES-1.5): every option must hold one
                // component, all of one type (row 177).
                let def = rd.choice(cid);
                if def.num_to_select == Some(1)
                    && def.follows.is_none()
                    && i + 1 < parts.len()
                    && !(def.branches.iter().all(|&b| rd.one_elem(b).is_some())
                        && rd.branches_type(&def.branches).is_some())
                {
                    return Err(Error::Unsupported(format!(
                        "'${display}' reads into the pick of a select of one, so every option must hold one component, all of one type: name the content and use $s.name"
                    )));
                }
                // A literal index past the picks a written count
                // makes names nothing in any state: an error at the
                // reference (DIAGNOSTICS-2.7, #3075). Written as
                // content, it is boxed; in a tag's attribute, the
                // tag is still made, reading the blank.
                // A select of one pick stands for what it shows, so
                // an index into it reads into the pick (LISTS-2.4):
                // no count of picks bounds it.
                if let Some(n) = def.num_to_select.filter(|&n| n >= 2)
                    && let Some(k) = ip.constant_value()
                    && k > i64::from(n)
                {
                    let has = crate::error::Holds::Picks(n as usize);
                    let error = rd.past_made(m, self.cur_t, e, k, has);
                    rd.at_reference(self.ar, m, Err(error))?;
                    return Ok(Next::Found(rd.nothing(self.ar, m)));
                }
                // Likewise past them in an iteration whose
                // position gives the index (#3853).
                if let Some(n) = def.num_to_select.filter(|&n| n >= 2)
                    && let Some(k) = rd.largest_index(t, &ip)
                    && k > i64::from(n)
                {
                    let has = crate::error::Holds::Picks(n as usize);
                    self.ar.error_at(m, &rd.past_made(m, self.cur_t, e, k, has));
                }
                self.steps.push(Step::Item(Collection::Picks, ip));
                self.at = At::SelectPick(cid);
            }
            _ if rd.outlined(self.cur_t).elems[e.index()]
                .component_type
                .holds_list_points() =>
            {
                let ip = rd.plan_index(self.ar, t, scope, expr, display)?;
                self.steps.push(Step::Item(Collection::ListPoints, ip));
            }
            // A spreadsheet's cells are indexed through `cells`, a
            // solver's solutions through `solutions`, as the
            // current core's `indexThroughProperty` says.
            _ if let Some(through) =
                index_through(rd.outlined(self.cur_t).elems[e.index()].component_type) =>
            {
                let written = display.to_string();
                let base = written.split('[').next().unwrap_or(&written).to_string();
                return Err(Error::IndexThroughProp(
                    written,
                    rd.outlined(self.cur_t).elems[e.index()]
                        .component_type
                        .tag()
                        .to_string(),
                    through.into(),
                    base,
                ));
            }
            // A solveEquations' solutions are indexed through
            // `solutions` (LISTS-1.3).
            _ if let Some(through) =
                crate::components::operators::solve_equations::entries_through(
                    rd.outlined(self.cur_t).elems[e.index()].component_type,
                ) =>
            {
                let written = display.to_string();
                let base = written.split('[').next().unwrap_or(&written).to_string();
                return Err(Error::IndexThroughProp(
                    written,
                    rd.outlined(self.cur_t).elems[e.index()]
                        .component_type
                        .tag()
                        .to_string(),
                    through.into(),
                    base,
                ));
            }
            // A group of several, written or made from an
            // iteration: say what it holds.
            _ if let Some(held) = rd.group_components(self.cur_t, e) => {
                let index = rd.plan_index(self.ar, t, scope, expr, display)?;
                let tag = rd.written_tag(self.cur_t, e);
                return Err(rd.index_into_several(m, self.cur_t, &held, &index, tag, false));
            }
            // A group made from a reference in error holds
            // nothing, and an index after it is the blank, that
            // error the only one (DIAGNOSTICS-2.4, LISTS-2.4).
            _ if rd.group_of_an_error(self.ar, self.cur_t, e) => {
                return Ok(Next::Found(self.ar.push_ref(RefPlan::nothing(m))));
            }
            // A component with no value and no entries. A group of
            // one passes the index to it (NAMES-1.3), and a
            // collect or a repeat has items.
            // A `<list>` read before it settles as a typed list
            // (an extend planned while outlining, `<repeat
            // extend="$l[2]"/>`) names an entry, a value: the tag
            // made from it says so (COPIES-2.4, #4992).
            _ if crate::components::values::list::is_list(
                rd.outlined(self.cur_t).elems[e.index()].component_type,
            ) =>
            {
                return Err(Error::Unsupported(format!(
                    "'${display}': an entry of a <list> read before its type is settled"
                )));
            }
            _ if {
                let ty = rd.outlined(self.cur_t).elems[e.index()].component_type;
                ty.default_sel().is_none()
                    && !ty.plays(Role::Group)
                    && ty.structure_kind().is_none()
            } =>
            {
                return Err(Error::IndexSelectsNothing {
                    reference: rd.dast.reference_written(m),
                    tag: rd.written_tag(self.cur_t, e),
                });
            }
            _ => return Err(Error::NotIndexable(display.to_string())),
        }
        Ok(Next::On)
    }

    /// The plan of the path walked.
    fn plan(self) -> Result<RefId> {
        let Walk {
            rd,
            ar,
            t,
            scope,
            m,
            display,
            mut at,
            cur_t,
            hops,
            mut steps,
            mut prop,
            mut entries,
            after_iface,
            responses_from,
            ..
        } = self;
        let d = rd.dast;
        let whole = (d.case_lists()).is_some_and(|c| c.reads_whole(m));
        // The item of a repeat over objects is chosen among them cell by
        // cell, which a list of the object's (its vertices) is not: refused,
        // not a blank (#3825).
        // So is the whole of one where the items are drawn one by one, as
        // each may have its own count; an entry of it is read.
        let whole_of_several = matches!(steps.last(), Some(Step::Iface(cid, _))
            if rd.choice(*cid).by_iteration && rd.choice(*cid).branches.len() > 1)
            && entries.is_empty()
            && matches!(prop, Some(RefProp { sel: PropSel::At(PropAt::List), of })
                if of.entry_row().is_none());
        if whole_of_several
            || matches!(steps.last(), Some(&Step::Elem(x)) if x == ElemId::new(0))
                && rd.settled.chosen_items.contains(&cur_t)
                && (!entries.is_empty()
                    || matches!(prop, Some(RefProp { sel: PropSel::At(at), .. })
                    if !matches!(at, PropAt::Position(_))))
        {
            return Err(Error::Unsupported(format!(
                "'${display}' reads a list of the item of a <repeat> over several components"
            )));
        }
        // The input a field with an index reaches: its response, the one
        // that iteration holds, or the answer's own (ANSWERS-1.2).
        if let Some((answer_t, answer, submitted, n)) = responses_from {
            let none = || Error::NoResponse(display.to_string());
            // A literal index below 1 names no response (#3706).
            if entries
                .iter()
                .any(|x| x.index.constant_value().is_some_and(|k| k < 1))
            {
                return Err(none());
            }
            let At::Elem(x) = at else {
                return Err(none());
            };
            // An index on the input (`.mi[2]`) is an entry of its value, an
            // entry of the response: the one it names of the list it
            // records (#3706).
            let value_entry = !entries.is_empty()
                && prop.as_ref().is_some_and(|p| {
                    let x_ty = rd.outlined(cur_t).elems[x.index()].component_type;
                    x_ty.resolve_prop("value")
                        .or_else(|| {
                            matches!(x_ty.response(), Some(ResponseKind::Index(_)))
                                .then(|| x_ty.resolve_prop("selectedValue"))
                                .flatten()
                        })
                        .is_some_and(|v| p.sel == v)
                });
            if !value_entry && (prop.is_some() || !entries.is_empty()) {
                return Err(none());
            }
            // One value has no entry, not itself nor a blank.
            if value_entry && rd.holds_one_entry(ar, cur_t, x) {
                return Err(none());
            }
            let name = if submitted { "submitted" } else { "response" };
            let r = match rd.settled.iteration_responses.get(&(cur_t, x)) {
                Some(&(r, owner)) if owner == (answer_t, answer) => {
                    *steps.last_mut().expect("a path to the input") = Step::Elem(r);
                    r
                }
                _ if cur_t == answer_t => match rd.answer_response(answer_t, answer, (0, x)) {
                    Some(r) => {
                        steps.truncate(n);
                        steps.push(Step::Elem(r));
                        r
                    }
                    // An answer that reads its one input itself, with an
                    // index on it: its own response (#3706).
                    None if value_entry
                        && rd.answer_responses_of(answer_t, answer).is_empty()
                        && rd.elem_children(answer_t, answer).into_iter().any(|k| {
                            k == x
                                || rd
                                    .inputs_inside(answer_t, k)
                                    .is_some_and(|inside| inside.contains(&x))
                        }) =>
                    {
                        steps.truncate(n);
                        answer
                    }
                    None => return Err(none()),
                },
                _ => return Err(none()),
            };
            let ty = rd.outlined(cur_t).elems[r.index()].component_type;
            let mut sel = ty.resolve_prop(name).ok_or_else(none)?;
            if value_entry {
                // A list of its entries, one cell each, where the response
                // keeps one (#3668); else the entry inside the value.
                let choice = matches!(
                    rd.outlined(cur_t).elems[x.index()]
                        .component_type
                        .response(),
                    Some(ResponseKind::Index(_))
                );
                let entry_seq = if choice && r == answer {
                    // The answer's own record of its choice input: the
                    // texts of the choices chosen (#4551).
                    ty.shape().sequence_position(if submitted {
                        "submittedTexts"
                    } else {
                        "responseTexts"
                    })
                } else {
                    (rd.settled.entry_responses.contains_key(&(cur_t, r))
                        || choice && rd.recorded_choices(ar, cur_t, x).is_some())
                    .then(|| {
                        ty.shape().sequence_position(if submitted {
                            "submittedEntries"
                        } else {
                            "responseEntries"
                        })
                    })
                    .flatten()
                };
                if choice && entry_seq.is_none() {
                    return Err(Error::NotIndexable(display.to_string()));
                }
                let width = match entry_seq {
                    Some(seq) => {
                        sel = PropSel::At(PropAt::Sequence(seq));
                        1
                    }
                    None => EntryIndex::IN_HANDLE,
                };
                for entry in &mut entries {
                    entry.width = width;
                }
            }
            prop = Some(RefProp::of(ty, sel));
            at = At::Elem(r);
        }
        // A bare `$s` names the one option a select picks.
        if let (At::Elem(e), None, false) = (at, &prop, after_iface)
            && let Body::Choice(cid) = rd.outlined(cur_t).elems[e.index()].body
            && !rd.choice(cid).reactive
            && !ar.whole_select
        {
            rd.picks_one(cid, &display.to_string())?;
            steps.push(Step::Item(
                Collection::Picks,
                IndexPlan {
                    terms: vec![IndexTerm::Const(1)],
                },
            ));
        }
        // A pick whose options hold one component each, of types that differ
        // and join (a number beside a math), is read as the joined type,
        // through the choice's interface (CHOICES-1.5, #3856); of types
        // that join in none, it can't be read (#3875). An extend or a copy
        // decides by its own type.
        if prop.is_none()
            && !ar.case_copy
            && !ar.whole_select
            && let Some(cid) = rd.join_pick(cur_t, &mut steps)
            && d.macro_has_index(m)
            && let Some(error) = rd.unlike_pick(cid, m)
        {
            return Err(error);
        }
        // The interface name a path ends at is read through a stand-in of
        // its type: one none can be made for is refused here.
        if prop.is_none()
            && let Err(refused) = rd.iface_stand_in(&steps, ar)
        {
            // A name a branch lacks, or of types that differ, is that
            // every-branch error at the reference, whatever its type
            // (DIAGNOSTICS-2.7, #4745).
            if let Some(Step::Iface(cid, id)) = steps.last()
                && let Some(every) = rd.iface_name_differs(*cid, id, m)
            {
                return Err(every);
            }
            return Err(refused);
        }
        // A `$mi` in a `<when>` that names an input stands for the answer's
        // submitted copy of it (`Settled::submitted`), a fact outlining
        // settled: the path planned to the input is planned to the copy,
        // whose props the input's prop names.
        // A value's response is the answer's own, whatever path, through
        // an iteration or an index, the reference takes to the value
        // (#3679).
        let value_read = !ar.live_when && rd.settled.value_reads.contains(&(t, scope, m));
        let (hops, steps) = match rd.submitted((t, scope, m)).filter(|_| !ar.live_when) {
            // In an iteration: that iteration's copy, the path's last
            // element the response (ANSWERS-1.2).
            Some(r) if !value_read && steps.iter().any(|s| matches!(s, Step::Iter(_))) => {
                let mut steps = steps;
                *steps.last_mut().expect("a path to the input") = Step::Elem(r);
                (hops, steps)
            }
            Some(r) => (0, vec![Step::Elem(r)]),
            None => (hops, steps),
        };
        // One that stands for a value's response reads the response's own
        // value, the prop it named recorded there (ADR 0098).
        let (prop, entries) = if value_read {
            (None, Vec::new())
        } else {
            (prop, entries)
        };
        // A `$ti` in a text answer's `<when>`: the answer's submitted text.
        let text_read = rd.settled.text_reads.get(&(t, scope, m));
        let (hops, steps, prop) = match text_read.filter(|_| !ar.live_when) {
            Some(&a) => {
                let ty = rd.outlined(t).elems[a.index()].component_type;
                let sel = ty
                    .resolve_prop("submitted")
                    .ok_or_else(|| Error::Internal("an answer's submitted".into()))?;
                (0, vec![Step::Elem(a)], Some(RefProp::of(ty, sel)))
            }
            None => (hops, steps, prop),
        };
        // A list reading whole a collection every case names reads the list
        // made of it in each (#3840).
        let mut steps = steps;
        if prop.is_none()
            && entries.is_empty()
            && !rd.settled.case_lists.is_empty()
            && let Some(Step::Iface(cid, path)) = steps.last_mut()
            && let Some(&id) = rd.settled.case_lists.get(&(*cid, path.clone()))
            && rd
                .dast
                .case_lists()
                .is_some_and(|made| made.reads.contains(&m))
        {
            *path = Box::new([id]);
        }
        // So does one of a conditional itself, whose cases hold different
        // numbers of values (#4581).
        if prop.is_none()
            && entries.is_empty()
            && !rd.settled.case_lists.is_empty()
            && let Some(&Step::Elem(mut x)) = steps.last()
            && whole
        {
            // One that a group of one holds is what the group is (LISTS-2.4).
            let at = rd.template_up(t, hops);
            while let Some(k) = rd.one_held(at, x) {
                x = k;
            }
            if let Some((cid, id)) = rd.whole_list(&steps, at, x) {
                steps.pop();
                steps.push(Step::Elem(x));
                steps.push(Step::Iface(cid, Box::new([id])));
            }
        }
        let _p = crate::trace::tally("push");
        let plan = RefPlan {
            then: None,
            hops,
            steps,
            prop,
            entries,
            display: RefDisplay::Written,
            node: m,
        };
        Ok(ar.push_ref(plan))
    }
}
