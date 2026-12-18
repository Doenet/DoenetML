//! Planning, lists: what a reference or an element among a list's or an
//! operator's children contributes, told from the records alone (ADR 0041,
//! decisions 2, 5 and 9). A reference to a static sequence (a value list
//! whose count is a fact of the source, or a `<sequence>` or sampler whose
//! record counts it) contributes its entries, spliced;
//! a reference to one entry past such a list's end, one missing entry (ADR
//! 0046: a blank in a list, the missing value to an operator); anything
//! else, one value, as a reference always did.

use super::Planning;
use crate::compile::ir::record::{ListPiece, PieceFrag};
use crate::compile::*;

/// What a reference among a list's children contributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Splice {
    /// One value: the reference itself, as many cells as it names.
    Value,
    /// A literal index past the end of a static sequence (`$l[9]` of
    /// three): one entry, the missing value the reference reads (ADR 0046).
    Nothing,
    /// The `n` entries of a static sequence, each read as `$p[k]`.
    Entries(usize),
}

/// One entry a list's children contribute, in order: a piece of text (with
/// the position of its piece, which gives it), math text, or a reference
/// naming one value.
#[derive(Debug, Clone)]
pub(crate) enum ListEntry {
    Text(u32, String),
    Math(ExprId),
    Ref(RefId),
}

/// Planning, lists: how many entries a reference contributes, from the
/// records of what it names, never their plans (ADR 0029).
impl<'a> Planning<'a> {
    /// What plan `p`, planned from template `t` and read by element `e`,
    /// contributes among a list's children. A read of a sequence is
    /// recorded, so a box it names boxes `e` (ADR 0032).
    pub(super) fn splice(&mut self, t: TemplateId, e: ElemId, p: RefId) -> Splice {
        let points = self.rd.own_row(t, e).component_type.lists_points();
        let splice = self.splice_within(t, p, &mut Vec::new(), points);
        if splice != Splice::Value {
            crate::compile::read::record_read(&mut self.planned.reads, t, e, p);
        }
        // A literal index past an end the DoenetML fixes names nothing
        // in any state: an error where it is written (DIAGNOSTICS-2.7). One below 1
        // is reported where the reference is planned.
        if splice == Splice::Nothing {
            let plan = &self.ar.refs[p.index()];
            let past_end = plan
                .entries
                .first()
                .and_then(|x| x.index.constant_value())
                .is_some_and(|k| k >= 1);
            if past_end && plan.node != NodeId::NONE {
                let node = plan.node;
                let written = self.rd.dast.macro_written(node);
                self.ar.error_at(node, &Error::BadIndex(written));
            }
        }
        splice
    }

    fn splice_within(
        &self,
        t: TemplateId,
        p: RefId,
        visiting: &mut Vec<(TemplateId, ElemId)>,
        points: bool,
    ) -> Splice {
        let plan = &self.ar.refs[p.index()];
        let mut last = None;
        for step in &plan.steps {
            match step {
                Step::Elem(x) => last = Some(*x),
                // A reference that names nothing is one missing entry.
                Step::Iter(_) | Step::Item(..) | Step::Iface(..) | Step::Nothing => {
                    return Splice::Value;
                }
            }
        }
        let Some(x) = last else {
            return Splice::Value;
        };
        let rt = self.rd.template_up(t, plan.hops);
        let ty = self.rd.referent_row(rt, x).component_type;
        if !is_value_list(ty, points) {
            return Splice::Value;
        }
        // The list itself, by its default prop or its list prop by name.
        let names_list = match plan.prop {
            None => true,
            Some(rp) => rp.of == ty && rp.sel == PropSel::At(PropAt::List),
        };
        if !names_list {
            return Splice::Value;
        }
        let Some(n) = self.list_len(rt, x, visiting, points) else {
            return Splice::Value;
        };
        match &plan.entries[..] {
            [] => Splice::Entries(n),
            // `$l[k]`: one entry, or none past the end.
            [only] => match only.index.constant_value() {
                Some(_) if only.index.entry_in(n).is_none() => Splice::Nothing,
                _ => Splice::Value,
            },
            _ => Splice::Value,
        }
    }

    /// How many entries value list `x` of template `t` has, when its
    /// record tells: one per piece of text, the entries each reference and
    /// element child among its children contributes, less as many as its
    /// list declares (`from_children`) and cut at its `maxNumber`; a bare
    /// copy's, its referent's. None for one in a loop
    /// of lists, or one whose children did not parse.
    fn list_len(
        &self,
        t: TemplateId,
        x: ElemId,
        visiting: &mut Vec<(TemplateId, ElemId)>,
        points: bool,
    ) -> Option<usize> {
        if visiting.contains(&(t, x)) {
            return None;
        }
        let record = self.parsed.record_ref(t, x)?;
        let el = self.rd.referent_row(t, x);
        // A sequence or a sampler counts its own (a copy's are its
        // referent's, merged into its record).
        if let Some(count) = el.component_type.def().static_count {
            return count(record);
        }
        visiting.push((t, x));
        // A sequence counted from an attribute's entries (ADR 0078).
        if let Some(counted) = el.component_type.def().counted_entries {
            let mut n = 0;
            for piece in &(counted.pieces)(record) {
                n += match piece {
                    ListPiece::Text(_) | ListPiece::Math(_) => 1,
                    ListPiece::Reference(q) | ListPiece::Element(q) => {
                        match self.splice_within(t, *q, visiting, points) {
                            Splice::Value | Splice::Nothing => 1,
                            Splice::Entries(k) => k,
                        }
                    }
                };
            }
            visiting.pop();
            return Some((counted.count)(record, n));
        }
        let pieces = record.list_pieces();
        let n = match (pieces, el.extend) {
            // A copy with no children of its own has its referent's.
            ([], Some(q)) => match self.splice_within(t, q, visiting, points) {
                Splice::Entries(n) => Some(n),
                _ => None,
            },
            _ => {
                let mut n = 0;
                for piece in pieces {
                    n += match piece {
                        ListPiece::Text(_) | ListPiece::Math(_) => 1,
                        ListPiece::Reference(q) | ListPiece::Element(q) => {
                            match self.splice_within(t, *q, visiting, points) {
                                Splice::Value | Splice::Nothing => 1,
                                Splice::Entries(k) => k,
                            }
                        }
                    };
                }
                let less = el.component_type.list_from_children().unwrap_or(0);
                Some(n.saturating_sub(usize::from(less)))
            }
        };
        visiting.pop();
        let max = el
            .component_type
            .list_max_attr()
            .and_then(|a| record.literal(a, f64::INFINITY).ok())
            .unwrap_or(f64::INFINITY);
        n.map(|n| cut_at(n, max))
    }

    /// The entries `pieces`, the children of element `e` of template `t`,
    /// contribute (ADR 0041, decision 9): a reference to a static sequence
    /// spliced into its entries, one past such a list's end dropped, and a
    /// piece with references inside its brackets parsed as math. At most
    /// `max` of them (a list's `maxNumber`).
    pub(super) fn list_entries(
        &mut self,
        t: TemplateId,
        e: ElemId,
        pieces: Vec<ListPiece>,
        max: f64,
    ) -> Result<Vec<ListEntry>> {
        let mut entries = Vec::with_capacity(pieces.len());
        for (k, piece) in pieces.into_iter().enumerate() {
            let element = matches!(piece, ListPiece::Element(_));
            match piece {
                ListPiece::Text(text) => entries.push(ListEntry::Text(k as u32, text)),
                ListPiece::Math(frags) => entries.push(ListEntry::Math(self.piece_math(&frags)?)),
                ListPiece::Reference(p) | ListPiece::Element(p) => {
                    // A wrapper of one component is that component
                    // (LISTS-2.5), before it is spliced.
                    self.unwrap_sole(t, p);
                    let splice = self.splice(t, e, p);
                    match splice {
                        // An item with no one value (a group of several, a
                        // repeat): an error at the item, which is a blank
                        // entry, while the rest of the list stands (LISTS-1).
                        Splice::Value if self.refuse_valueless(t, e, p, element) => {
                            entries.push(ListEntry::Ref(p))
                        }
                        // Past the end, the reference reads the missing value:
                        // a blank entry (ADR 0046).
                        Splice::Value | Splice::Nothing => entries.push(ListEntry::Ref(p)),
                        Splice::Entries(n) => {
                            for k in 1..=n {
                                entries.push(ListEntry::Ref(self.entry_ref(t, p, k)));
                            }
                        }
                    }
                }
            }
        }
        entries.truncate(cut_at(entries.len(), max));
        Ok(entries)
    }

    /// Whether reference (or, with `element`, element child) `p`, planned
    /// from template `t` and read for its value as an item of list `e`, names a component with no
    /// default prop, so no one value (a group, a repeat): then it is
    /// refused at the item with an error and reads the missing value, a
    /// blank entry, as LISTS-1's cases say, rather than failing the list.
    fn refuse_valueless(&mut self, t: TemplateId, e: ElemId, p: RefId, element: bool) -> bool {
        if self.ar.refs[p.index()].prop.is_some() {
            return false;
        }
        let Some((rt, x)) = self.rd.static_target(&self.ar, t, p) else {
            return false;
        };
        let ty = self.rd.referent_row(rt, x).component_type;
        let refused = if ty.plays(Role::Group) {
            match self.sole_child(rt, x) {
                // A group holding one collection (LISTS-2.11); a wrapper
                // of any other one component is that component (LISTS-2.5,
                // `unwrap_sole`).
                Some(only) => is_collection(self.rd.referent_row(rt, only).component_type),
                // A group of several is one content item, but in a list
                // whose `type` converts its entries (LISTS-2.8).
                None => self.converts_entries(t, e),
            }
        } else {
            // A repeat by reference whose iterations each hold a
            // collection; one written in the list is its items
            // (PLACEMENT-1.1), and any other type with no value is read as
            // it is read elsewhere (VALUES-1.4, LISTS-2.8).
            !element && ty.default_prop().is_none() && self.iterations_hold_collections(rt, x)
        };
        if !refused {
            return false;
        }
        let plan = &self.ar.refs[p.index()];
        // An element child's plan names no node: the error marks the
        // element as written.
        let node = if element {
            self.rd.referent_row(rt, x).node
        } else {
            plan.node
        };
        if node == NodeId::NONE {
            return false;
        }
        let shown = if element {
            format!("this <{}>", ty.tag())
        } else {
            format!("`${}`", display_of(self.rd.dast, plan))
        };
        self.ar.error_at(node, &Error::ListOfLists(shown));
        let plan = self.ar.ref_mut(p);
        plan.steps = vec![Step::Nothing];
        plan.hops = 0;
        true
    }

    /// Whether list `e` of template `t` writes a `type` that converts its
    /// entries (a value type, `point`, `vector`, `interval`: LISTS-2.8),
    /// where a group of several can't be one item (LISTS-2.11).
    fn converts_entries(&self, t: TemplateId, e: ElemId) -> bool {
        let node = self.rd.own_row(t, e).node;
        node != NodeId::NONE
            && self.rd.dast.attr(node, "type").is_some_and(|a| {
                self.rd
                    .attr_text(a)
                    .is_some_and(|ty| !ty.trim().eq_ignore_ascii_case("content"))
            })
    }

    /// Reference (or element child) `p` of template `t`, when it names a
    /// `<group>` holding one component and nothing else, made to name that
    /// component (LISTS-2.5: a wrapper of one is that component); a group
    /// holding a collection is left, to be refused (LISTS-2.11).
    fn unwrap_sole(&mut self, t: TemplateId, p: RefId) {
        if self.ar.refs[p.index()].prop.is_some() {
            return;
        }
        let Some((rt, mut x)) = self.rd.static_target(&self.ar, t, p) else {
            return;
        };
        while self
            .rd
            .referent_row(rt, x)
            .component_type
            .plays(Role::Group)
            && let Some(only) = self.sole_child(rt, x)
            && !is_collection(self.rd.referent_row(rt, only).component_type)
        {
            self.ar.ref_mut(p).steps.push(Step::Elem(only));
            x = only;
        }
    }

    /// Whether element `e` of template `t` is a repeat whose iterations
    /// hold a collection (a repeat or a list), so that its items would be
    /// lists (LISTS-2.11).
    fn iterations_hold_collections(&self, t: TemplateId, e: ElemId) -> bool {
        let Ok(el) = self.rd.outlined_elem(t, e) else {
            return false;
        };
        if !matches!(el.body, Body::Repeat { .. }) || el.node == NodeId::NONE {
            return false;
        }
        let d = self.rd.dast;
        d.children(el.node).iter().any(|&k| {
            d.kind(k) == NodeKind::Element
                && ComponentType::from_tag(d.str(k)).is_some_and(is_collection)
        })
    }

    /// The one element child of element `e` of template `t`, when it has
    /// nothing else under it but blank text: a wrapper of one component.
    fn sole_child(&self, t: TemplateId, e: ElemId) -> Option<ElemId> {
        let el = self.rd.outlined_elem(t, e).ok()?;
        let mut only = None;
        for ch in &el.children {
            match *ch {
                Child::Elem(k) if only.is_none() => only = Some(k),
                Child::Text(s) if self.rd.dast.strings.get(s).trim().is_empty() => {}
                _ => return None,
            }
        }
        only
    }

    /// The entries of value list `e` of template `t` that are its element
    /// children as they stand (ADR 0041, decision 4), recorded on its plan
    /// for a build to make them the entries' rows: a child of the type the
    /// list's entries are, contributing one entry. `pieces` are its
    /// children, `n` how many entries they make.
    pub(super) fn element_rows(
        &mut self,
        t: TemplateId,
        e: ElemId,
        pieces: &[ListPiece],
        n: usize,
    ) {
        let Some(row) = self.rd.own_row(t, e).component_type.entry_row() else {
            return;
        };
        let children = self.rd.elem_children(t, e);
        let mut rows = Vec::new();
        let mut k = 0;
        for piece in pieces {
            k += match piece {
                ListPiece::Text(_) | ListPiece::Math(_) => 1,
                ListPiece::Reference(q) | ListPiece::Element(q) => {
                    match self.splice_within(t, *q, &mut Vec::new(), row.entry_ports().len() == 2) {
                        // An entry past a list's end is one missing entry
                        // (ADR 0046).
                        Splice::Nothing => 1,
                        Splice::Entries(m) => m,
                        Splice::Value => {
                            let plan = &self.ar.refs[q.index()];
                            if let (ListPiece::Element(_), 0, [Step::Elem(x)], None, true) = (
                                piece,
                                plan.hops,
                                &plan.steps[..],
                                plan.prop,
                                plan.entries.is_empty(),
                            ) && children.contains(x)
                                && self.rd.owned_row(t, e, *x).component_type == row
                                && k < n
                            {
                                rows.push((k as u32, *x));
                            }
                            1
                        }
                    }
                }
            };
        }
        self.tables[t.index()].plans[e.index()].entry_elems = rows;
    }

    /// A list of components `e` of template `t` (a `<sort>` or
    /// `<shuffle>` of them, LISTS-2.5): its children, the components
    /// written in it and the copies its references make, are its rows as
    /// they stand.
    pub(super) fn component_rows(&mut self, t: TemplateId, e: ElemId) {
        self.tables[t.index()].plans[e.index()].keeps_children = true;
    }

    /// The items of the list of components reference `p`, planned from
    /// template `t`, names, each a reference to it: none where `p` names
    /// no such list, or one with an item written as a reference.
    pub(super) fn item_refs(&mut self, t: TemplateId, p: RefId) -> Option<Vec<RefId>> {
        let plan = self.ar.refs[p.index()].clone();
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return None;
        }
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return None;
        };
        let rt = self.rd.template_up(t, plan.hops);
        if !self
            .rd
            .referent_row(rt, x)
            .component_type
            .plays(Role::ItemList)
        {
            return None;
        }
        let mut out = Vec::new();
        for item in self.rd.list_items(rt, x) {
            let Child::Elem(i) = item else {
                return None;
            };
            let mut q = plan.clone();
            q.steps.push(Step::Elem(i));
            out.push(self.ar.push_ref(q));
        }
        Some(out)
    }

    /// The points `pieces`, the children of point list `e` of template
    /// `t`, contribute (ADR 0041, decision 9): a piece of text or math
    /// text is a pair (`(1,2)`, `($a, 2)`); a reference or an element
    /// child the point it names, a point list's points spliced, a list
    /// prop's points (`$pg.vertices`) one per item, and an entry past such
    /// a list's end a missing point (ADR 0046). At most `max` of them (`maxNumber`).
    pub(super) fn point_entries(
        &mut self,
        t: TemplateId,
        e: ElemId,
        pieces: Vec<ListPiece>,
        max: f64,
    ) -> Result<Vec<GivenPoint>> {
        let mut out = Vec::with_capacity(pieces.len());
        for piece in pieces {
            let element = matches!(piece, ListPiece::Element(_));
            match piece {
                ListPiece::Text(text) => {
                    let mut toks = Vec::new();
                    crate::compile::ir::expr::tokenize(&text, &mut toks).map_err(|reason| {
                        Error::BadMath {
                            text: text.clone(),
                            reason,
                        }
                    })?;
                    out.push(GivenPoint::Tuple(self.piece_point(&toks, &text)?));
                }
                ListPiece::Math(frags) => {
                    let mut toks = Vec::new();
                    let mut spelled = String::new();
                    for frag in &frags {
                        match frag {
                            PieceFrag::Text(text) => {
                                crate::compile::ir::expr::tokenize(text, &mut toks).map_err(
                                    |reason| Error::BadMath {
                                        text: text.clone(),
                                        reason,
                                    },
                                )?;
                                spelled.push_str(text);
                            }
                            PieceFrag::Ref(p) => toks.push(Token::Cell(*p)),
                        }
                    }
                    out.push(GivenPoint::Tuple(self.piece_point(&toks, &spelled)?));
                }
                ListPiece::Reference(p) | ListPiece::Element(p) => match self.splice(t, e, p) {
                    // An entry past a list's end: a missing point (ADR 0046).
                    Splice::Nothing => out.push(GivenPoint::Ref(p)),
                    Splice::Entries(n) => {
                        for k in 1..=n {
                            out.push(GivenPoint::Ref(self.entry_ref(t, p, k)));
                        }
                    }
                    // A composite with no one point (a group of several,
                    // a repeat): an error at the item, a missing point
                    // (LISTS-2.11).
                    Splice::Value if self.refuse_valueless(t, e, p, element) => {
                        out.push(GivenPoint::Ref(p))
                    }
                    Splice::Value => match self.rd.array_items_of_plan(&self.ar, t, p)? {
                        Some(n) => out.extend((0..n).map(|k| GivenPoint::Item(p, k))),
                        None => out.push(GivenPoint::Ref(p)),
                    },
                },
            }
        }
        out.truncate(cut_at(out.len(), max));
        Ok(out)
    }

    /// A piece of a point list, `(a, b)`, as its two coordinates.
    fn piece_point(&mut self, toks: &[Token], text: &str) -> Result<[Source; 2]> {
        let bad = || Error::BadMath {
            text: text.to_string(),
            reason: "a point list's entry is a pair, `(a, b)`".into(),
        };
        let entries = crate::compile::ir::expr::tuple_entries(toks).ok_or_else(bad)?;
        if entries.len() != 2 {
            return Err(bad());
        }
        self.rd
            .point_from_entries(&mut self.ar, &entries, MathSrc(&[]))
    }

    /// Plan `p`, which names a value list, with entry `k` taken: `$p[k]`.
    pub(super) fn entry_ref(&mut self, t: TemplateId, p: RefId, k: usize) -> RefId {
        let mut plan = self.ar.refs[p.index()].clone();
        if plan.prop.is_none()
            && let Some(x) = plan.steps.iter().rev().find_map(|s| match s {
                Step::Elem(x) => Some(*x),
                _ => None,
            })
        {
            let ty = self
                .rd
                .referent_row(self.rd.template_up(t, plan.hops), x)
                .component_type;
            plan.prop = Some(RefProp::of(ty, PropSel::At(PropAt::List)));
        }
        let width = plan.prop.map_or(1, |rp| rp.of.list_width().max(1) as u8);
        plan.entries.push(EntryIndex {
            index: IndexPlan::constant(k as i64),
            width,
        });
        self.ar.push_ref(plan)
    }

    /// Math text with references inside its brackets (`($a, 2)`) as an
    /// expression, its references its leaves.
    fn piece_math(&mut self, frags: &[PieceFrag]) -> Result<ExprId> {
        let mut toks = Vec::new();
        let mut spelled = String::new();
        for frag in frags {
            match frag {
                PieceFrag::Text(text) => {
                    crate::compile::ir::expr::tokenize(text, &mut toks).map_err(|reason| {
                        Error::BadMath {
                            text: text.clone(),
                            reason,
                        }
                    })?;
                    spelled.push_str(text);
                }
                PieceFrag::Ref(p) => {
                    toks.push(Token::Cell(*p));
                    spelled.push(' ');
                    spelled.push_str(&crate::sym::engine::leaf_name(p.get(), false));
                    spelled.push(' ');
                }
            }
        }
        let id = self.rd.parse_tokens(&mut self.ar, &toks, MathSrc(&[]))?;
        self.ar.sym_text.insert(id, SymText::Spelled(spelled));
        Ok(id)
    }

    /// A piece of text parsed as math, as written (`1+1`, `pi`, `x`); None
    /// when it is no math.
    pub(super) fn text_math(&mut self, text: &str) -> Option<ExprId> {
        let mut toks = Vec::new();
        crate::compile::ir::expr::tokenize(text, &mut toks).ok()?;
        let id = self
            .rd
            .parse_tokens(&mut self.ar, &toks, MathSrc(&[]))
            .ok()?;
        self.ar
            .sym_text
            .insert(id, SymText::Spelled(text.to_string()));
        Some(id)
    }
}

/// Whether a type is a list of values whose count follows its children's
/// (ADR 0041, a static sequence): a value list's, cut at its `maxNumber`,
/// or a list operator's (`<sort>`, `<cumulativeSum>`, `<differences>`),
/// as its list declares (`from_children`).
fn is_value_list(ty: ComponentType, points: bool) -> bool {
    (ty.def().static_count.is_some()
        || ty.def().counted_entries.is_some()
        || ty.def().children.kind == crate::components::ChildrenKind::List
            && ty.list_from_children().is_some())
        && ty
            .list_entry()
            .is_some_and(|k| (k == crate::components::EntryKind::Point) == points)
}

/// `n` entries cut at `maxNumber` `max`: none below 1, the whole entries
/// below a fractional one.
fn cut_at(n: usize, max: f64) -> usize {
    if max.is_nan() || max >= n as f64 {
        n
    } else if max < 1.0 {
        0
    } else {
        max.floor() as usize
    }
}

/// Whether a component of type `ty` is a collection, which a list item
/// can't be without making a list of lists (LISTS-2.11): a list, a
/// repeat, a selection, a collect.
fn is_collection(ty: ComponentType) -> bool {
    !ty.plays(Role::Group)
        && (ty.list_entry().is_some()
            // A `<list>` as written, settled later as the typed list of
            // its entries.
            || matches!(ty.def().settle, Some(crate::components::Settle::ListByEntry(_)))
            || ty.lists_items()
            || ty.structure_kind().is_some()
            || ty.tag().starts_with("select"))
}
