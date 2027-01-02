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
use crate::components::{PropType, TypeDecl};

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

/// Whose display settings a value shows by ([`Planning::shown_by`]).
#[derive(Debug, Clone, Copy)]
pub(crate) enum ShownBy {
    /// The component this names, as its own text shows.
    Itself(RefId),
    /// This text, the one component an iteration holds shows.
    Text(RefId),
    /// These settings, in their order (`DISPLAY_SETTINGS`), none for one
    /// not known to be written.
    Settings([Option<Setting>; 6]),
}

/// A display setting something writes.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Setting {
    /// As the DoenetML writes it.
    Written(f64),
    /// The prop that holds it.
    Of(RefId),
}

/// The element a reference reads where the DoenetML fixes it
/// ([`Planning::fixed_target`]).
struct FixedTarget {
    template: TemplateId,
    elem: ElemId,
    /// Reached by names alone, no pick or case on the way.
    named: bool,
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

/// What a component writes as its content, plain text.
pub(crate) struct WrittenText {
    /// What it reads it as: a `<text>`'s is its value as written.
    pub kind: ValueKind,
    pub text: String,
    /// How a `<math>`'s is read, where not as usual.
    pub opts: Option<crate::sym::ParseOpts>,
}

/// How many items a collection an operator, a list or a text reads has,
/// known only to the run.
#[derive(Debug, Clone, Copy)]
pub(crate) struct LiveCount {
    pub of: RefId,
    /// How many there are while `of` names nothing: of the one list an
    /// index names (`$c[$i]`), one, a blank item (LISTS-2.5); of what a
    /// conditional named whole shows, none (CHOICES-1.8).
    pub of_nothing: Option<f64>,
    /// Whether it is the case a conditional shows, 0 for none: one item, or
    /// none (CHOICES-1.8).
    pub shown: bool,
    /// How many items each one counted gives: the points of an iteration.
    pub each: usize,
}

impl LiveCount {
    /// The count reference `of` reads.
    pub(crate) fn of(of: RefId) -> Self {
        LiveCount {
            of,
            of_nothing: None,
            shown: false,
            each: 1,
        }
    }

    /// The port of `wiring` that holds it.
    pub(crate) fn port(self, wiring: &mut ElemWiring) -> crate::compile::ir::Port {
        let n = wiring.hidden(Source::reference(self.of));
        if self.shown {
            return wiring.hidden(Source::computed_k(OpSpec::Min, n, 1.0));
        }
        if self.each > 1 {
            return wiring.hidden(Source::computed_k(OpSpec::Mul, n, self.each as f64));
        }
        match self.of_nothing {
            Some(k) => wiring.hidden(Source::computed_k(OpSpec::BlankTo, n, k)),
            None => n,
        }
    }
}

/// What a `<group>` among a value list's children holds, to an author
/// (ADR 0076 §5, LISTS-2.11).
#[derive(Debug, Clone, PartialEq, Eq)]
enum GroupItem {
    /// One component, which the group stands in as: the path from the
    /// group down to it.
    One(Vec<ElemId>),
    /// Several components; `collection` when it holds a list or a
    /// collection, an item that would make a list of lists wherever it is.
    Several { collection: bool },
}

/// What a reference that names a choice stands for among a list's items
/// (LISTS-2.4).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChoiceItem {
    /// Not a choice each branch of which holds one value list.
    Other,
    /// A list of this many entries, whichever branch shows.
    Entries(usize),
    /// Lists of different lengths, or of one not told.
    Uneven,
}

/// One component a matrix's piece holds, as if written in the matrix
/// ([`Planning::placed_lines`]).
pub(crate) struct Placed {
    /// The component.
    pub(crate) piece: RefId,
    /// Where it is written.
    pub(crate) at: (TemplateId, ElemId),
    /// Its type, where it is a row or a column.
    pub(crate) line: Option<ComponentType>,
    /// Whether it is in a select's option: missing where that isn't the one
    /// picked.
    pub(crate) picked: bool,
    /// The conditionals it is in: the prop that says which case each shows,
    /// and the one that holds it.
    pub(crate) cases: Vec<(RefId, usize)>,
}

/// What [`Planning::place_within`] finds.
#[derive(Default)]
pub(crate) struct Placing {
    pub(crate) placed: Vec<Placed>,
    /// How many iterations of a repeat whose length a value gives it
    /// places: none where its reader can't leave those past the length out.
    pub(crate) live: usize,
    /// The length of each repeat it placed so.
    pub(crate) counts: Vec<RefId>,
}

/// Planning, lists: how many entries a reference contributes, from the
/// records of what it names, never their plans (ADR 0029).
impl<'a> Planning<'a> {
    /// What plan `p`, planned from template `t` and read by element `e`,
    /// contributes among a list's children. A read of a sequence is
    /// recorded, so a box it names boxes `e` (ADR 0032).
    pub(super) fn splice(&mut self, t: TemplateId, e: ElemId, p: RefId) -> Splice {
        let ty = self.rd.own_row(t, e).component_type;
        let points = ty.lists_points();
        let mut splice = self.splice_within(t, p, &mut Vec::new(), points);
        // The coordinates of a point an index names (`$r[2].A.xs`).
        if splice == Splice::Value
            && !points
            && let Some(n) = self.indexed_dims(t, p)
        {
            splice = Splice::Entries(n);
        }
        // One list by an index that may name none (`$r[$i]`): of a missing
        // one each entry is missing, and so is their sum; how many it lists
        // is what an index past the end changes, so nothing else splices it.
        if splice == Splice::Value
            && ty.reduces()
            && let Some(at) = self.indexed_list(t, p, false)
            && let Some(n) = self.indexed_len(at, &mut Vec::new(), false)
        {
            splice = Splice::Entries(n);
        }
        // A list of points whole (`$pg.vertices`, `$l` of a point list) among
        // the operands of an operator or a sort, which are points one by
        // one (`$pg.vertices[1]`): one entry per point, as many as the
        // source counts.
        if splice == Splice::Value
            && !points
            && let Some(n) = self.static_points(t, p)
        {
            splice = Splice::Entries(n);
        } else if splice == Splice::Value
            && let Some(n) = self.numbers_written(t, p)
        {
            splice = Splice::Entries(n);
        }
        // The points of a shape by an index into a repeat (`$r[$i].P.vertices`),
        // as many in each iteration.
        // A list of them too, among an operator's operands or a sort's: how
        // many is what an index past the end changes, so no list splices it.
        let orders = ty.resolve_prop("componentOrder").is_some();
        if splice == Splice::Value
            && let Some(n) = self.points_in_each(t, p, ty.reduces() || orders)
        {
            splice = Splice::Entries(n);
        }
        // Among a list's, an operator's or a text's children, and as what a
        // repeat is over, the entries are as many as the one named has: its
        // list has a live length then.
        let reads_all = ty.list_entry().is_some()
            || ty.reduces()
            || matches!(ty.structure_kind(), Some(StructureKind::Repeat { .. }))
            || PropType::Is(ty).value_kind() == Some(ValueKind::Text);
        if splice == Splice::Value && reads_all && !points {
            let error = self.need_live_lists(t, p, Error::Unsupported(String::new()));
            if matches!(error, Error::NeedLiveLists { .. }) {
                let node = self.rd.own_row(t, e).node;
                self.boxes.fail(error, Some(node));
            }
        }
        if splice != Splice::Value {
            crate::compile::read::record_read(&mut self.planned.reads, t, e, p);
        }
        if splice == Splice::Nothing {
            self.report_past_end(t, p);
        }
        splice
    }

    /// The shape whose point's coordinates reference `p` of template `t`
    /// names as a list, `$pg.vertices[2].xs`, and a plan of each: `p` is
    /// planned as the point, which alone is one value (`$pg.vertices[2]`),
    /// so the path as written tells them apart.
    fn vertex_coordinates(
        &self,
        t: TemplateId,
        p: RefId,
    ) -> Option<(TemplateId, ElemId, [RefPlan; 2])> {
        let plan = &self.ar.refs[p.index()];
        let d = self.rd.dast;
        let xs = d.macro_path(plan.node).last()?;
        if plan.then.is_some()
            || d.strings.get(*xs).trim() != "xs"
            || d.macro_ends_in_index(plan.node)
        {
            return None;
        }
        let rp = plan.prop?;
        let of = |sel: PropSel| {
            let mut one = plan.clone();
            one.prop = Some(RefProp::of(rp.of, sel));
            one
        };
        let coords = match (rp.sel, &plan.entries[..]) {
            (PropSel::At(PropAt::Item(k)), []) => {
                [0, 1].map(|j| of(PropSel::At(PropAt::Coord(k, j))))
            }
            // A line's or a segment's, whose table holds them.
            (PropSel::Parts { list: false, .. }, []) => match *rp.sel.parts() {
                [x, y] => [x, y].map(|i| of(PropSel::At(PropAt::Position(usize::from(i))))),
                _ => return None,
            },
            // By an index a value gives.
            (_, [EntryIndex { width: 2, .. }]) => [1, 2].map(|j| {
                let mut one = plan.clone();
                one.entries.push(EntryIndex {
                    index: IndexPlan::constant(j),
                    width: 1,
                });
                one
            }),
            _ => return None,
        };
        let (rt, x) = match plan.steps[..] {
            [Step::Elem(x)] => (self.rd.template_up(t, plan.hops), x),
            _ => self.rd.read_target(&self.ar, t, p)?,
        };
        Some((rt, x, coords))
    }

    /// How many coordinates reference `p` of template `t` names when it
    /// reads whole those of a point or a vector an index names: one in a
    /// repeat's iteration (`$r[2].A.xs`), or a point of a shape or a list
    /// (`$pg.vertices[2].xs`), where the DoenetML fixes it.
    pub(super) fn indexed_dims(&mut self, t: TemplateId, p: RefId) -> Option<usize> {
        if let Some((rt, x, _)) = self.vertex_coordinates(t, p) {
            match self.rd.written_spatial(&mut self.ar, rt, x, 0) {
                None => return Some(2),
                // Refused where the reference is read.
                Some(true) => return None,
                // As many as a value gives: refused, not read as one point.
                Some(false) => {}
            }
            let node = self.ar.refs[p.index()].node;
            let written = self.rd.dast.macro_written(node);
            self.ar.error_at(
                node,
                &Error::Unsupported(format!(
                    "'${written}' reads whole the coordinates of a point that a value may give three: read them by index"
                )),
            );
            return None;
        }
        let plan = &self.ar.refs[p.index()];
        let rp = plan.prop?;
        if !rp.sel.is_list_parts() || !plan.entries.is_empty() || plan.then.is_some() {
            return None;
        }
        if let [Step::Elem(x), Step::Item(Collection::ListPoints, _)] = plan.steps[..] {
            let rt = self.rd.template_up(t, plan.hops);
            // In space, or of as many as a value gives: not fixed here.
            let spatial = self.rd.written_spatial(&mut self.ar, rt, x, 0);
            return spatial.is_none().then_some(2);
        }
        let mut whole = plan.clone();
        whole.prop = None;
        let whole = self.ar.push_ref(whole);
        let (rt, x) = self.indexed_list(t, whole, false)?;
        let ty = self.rd.referent_row(rt, x).component_type;
        let n = self.fixed_dims(rt, x, ty)?;
        (1..=rp.sel.parts().len()).contains(&n).then_some(n)
    }

    /// How many numbers reference `p` of template `t` names when it reads
    /// whole a list of words an attribute writes, each a number
    /// (`$a.creditByAttempt`): one text to its reader, whose number would
    /// be none. None for any other.
    fn numbers_written(&self, t: TemplateId, p: RefId) -> Option<usize> {
        let plan = &self.ar.refs[p.index()];
        let Some(PropSel::Derived { op, .. }) = plan.prop.map(|rp| rp.sel) else {
            return None;
        };
        if !plan.entries.is_empty() || !crate::components::derived::echo_of(op)?.words {
            return None;
        }
        let name = crate::components::derived::DERIVED[op as usize].name;
        let (rt, x) = self.rd.read_target(&self.ar, t, p)?;
        let row = self.rd.referent_row(rt, x);
        let d = self.rd.dast;
        let a = d.attr_peek(row.attr_node(d, name), name)?;
        let text = crate::components::derived::words_shown(&self.rd.attr_text(a)?);
        let words: Vec<&str> = text.split(", ").collect();
        words
            .iter()
            .all(|w| w.parse::<f64>().is_ok_and(|v| !v.is_nan()))
            .then_some(words.len())
    }

    /// How many entries plan `p`, planned from template `t`, names when it
    /// names a static sequence; None when it names one value. Records
    /// nothing (unlike [`Self::splice`]).
    pub(super) fn static_entries(&self, t: TemplateId, p: RefId) -> Option<usize> {
        match self.splice_within(t, p, &mut Vec::new(), false) {
            Splice::Entries(n) => Some(n),
            _ => None,
        }
    }

    /// How many points reference `p`, planned from template `t`, names when
    /// it names a list of points whole, as many as the source counts.
    pub(super) fn static_points(&self, t: TemplateId, p: RefId) -> Option<usize> {
        match self.splice_within(t, p, &mut Vec::new(), true) {
            Splice::Entries(n) => Some(n),
            Splice::Nothing => None,
            Splice::Value => self.rd.array_items_of_plan(&self.ar, t, p).ok()?,
        }
    }

    /// An error at reference `p`, planned from template `t`, when it is a
    /// literal index past an end the DoenetML fixes (`$l[5]` of a list of
    /// three), which names nothing in any state (DIAGNOSTICS-2.7).
    /// Whether it gave one.
    pub(super) fn error_past_fixed_end(&mut self, t: TemplateId, p: RefId) -> bool {
        if self.splice_within(t, p, &mut Vec::new(), false) == Splice::Nothing
            || self.past_every_branch(t, p)
        {
            return self.report_past_end(t, p);
        }
        if let Some((node, error)) = self.past_gathered(t, p) {
            self.ar.error_at(node, &error);
            return true;
        }
        let past = self.past_fixed_points(t, p)
            || self.past_every_branch_s_points(p)
            || self.past_a_points_coordinates(t, p);
        if past {
            let node = self.ar.refs[p.index()].node;
            let written = self.rd.dast.macro_written(node);
            self.ar.error_at(node, &Error::IndexPastEnd(written));
        }
        past
    }

    /// The error of reference `p` of template `t`, with where it is written,
    /// when it is a literal index past what a collect gathers, as many as
    /// its source alone says (DIAGNOSTICS-2.7).
    fn past_gathered(&mut self, t: TemplateId, p: RefId) -> Option<(NodeId, Error)> {
        let plan = &self.ar.refs[p.index()];
        let at = plan
            .steps
            .iter()
            .position(|s| matches!(s, Step::Item(crate::components::Collection::Gathered, _)))?;
        let Step::Item(_, index) = &plan.steps[at] else {
            return None;
        };
        let k = index.constant_value()?;
        let node = plan.node;
        if !plan.steps[..at].iter().all(|s| matches!(s, Step::Elem(_)))
            || node == NodeId::NONE
            || self.rd.dast.kind(node) != NodeKind::Macro
        {
            return None;
        }
        let Some(&Step::Elem(x)) = plan.steps[..at].last() else {
            return None;
        };
        let rt = self.rd.template_up(t, plan.hops);
        if self.tables[rt.index()].is_box(x) {
            return None;
        }
        let n = self.rd.gathered_count(&mut self.ar, rt, x)?;
        if k <= n as i64 {
            return None;
        }
        Some((
            node,
            self.rd
                .past_made(node, rt, x, k, crate::error::Holds::Items(n)),
        ))
    }

    /// Whether reference `p` of template `t` is a literal index past the
    /// points a list of points' DoenetML fixes (`$pl[3]` of a list of two),
    /// read whole or through a property of the point (`$pl[3].coords[1]`):
    /// it names nothing in any state (DIAGNOSTICS-2.7, #3075).
    fn past_fixed_points(&self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        plan.node != NodeId::NONE
            && self.rd.dast.kind(plan.node) == NodeKind::Macro
            && self.past_points_of(t, p)
    }

    /// Whether reference `p` of template `t` is a literal index past the
    /// coordinates of a property that is a point (`$v.head[3]`,
    /// `$c.center[3]`), of a component whose DoenetML fixes how many it has:
    /// it names nothing in any state (DIAGNOSTICS-2.7, #5333). Not a
    /// coordinate by name (`.head.z`).
    fn past_a_points_coordinates(&self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        let Some(rp) = plan.prop else {
            return false;
        };
        if plan.node == NodeId::NONE || self.rd.dast.kind(plan.node) != NodeKind::Macro {
            return false;
        }
        let written = self.rd.dast.macro_written(plan.node);
        let k = match (rp.sel, &plan.entries[..]) {
            // Planned as an index into its two coordinates.
            (PropSel::Parts { list: false, .. }, [entry]) if entry.width == 1 => {
                match entry.index.constant_value() {
                    Some(k) if k > 2 => k as usize,
                    _ => return false,
                }
            }
            // Planned as that coordinate's own place.
            (PropSel::At(PropAt::Position(pi)), []) => {
                let name = written
                    .strip_suffix(']')
                    .and_then(|w| w.rsplit_once('['))
                    .and_then(|(w, _)| w.rsplit_once('.'))
                    .map(|(_, name)| name);
                let point = name.and_then(|name| RefProp::named(rp.of, name));
                match point.and_then(|q| {
                    let mut parts = q.sel.parts().iter();
                    parts.position(|&i| usize::from(i) == pi)
                }) {
                    Some(j) if j >= 2 => j + 1,
                    _ => return false,
                }
            }
            _ => return false,
        };
        if !written.ends_with(']') {
            return false;
        }
        self.fixed_target(t, p).is_some_and(|at| {
            let ty = self.rd.referent_row(at.template, at.elem).component_type;
            ty == rp.of
                && !self.tables[at.template.index()].is_box(at.elem)
                && match ty.prop_index("numDimensions") {
                    Some(_) => self.fixed_dims(at.template, at.elem, ty),
                    // In the plane, as a circle is.
                    None => Some(2),
                }
                .is_some_and(|n| k > n)
        })
    }

    /// Whether reference `p` is an index after a name every branch of a
    /// conditional gives a list of points (`$cc.q[4]`), past the end of each
    /// one's: the elements made for it in them (ADR 0143) all read past.
    fn past_every_branch_s_points(&self, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        let Some(Step::Iface(cid, path)) = plan.steps.last() else {
            return false;
        };
        self.rd.is_branch_item(*cid, path)
            && plan.node != NodeId::NONE
            && self.rd.dast.kind(plan.node) == NodeKind::Macro
            && self.rd.choice(*cid).branches.iter().all(|&b| {
                self.rd
                    .iface_member(b, path)
                    .and_then(|x| self.rd.own_row(b, x).extend)
                    .is_some_and(|q| self.past_points_of(b, q))
            })
    }

    /// Whether `p`, planned from template `t`, reads a point past those the
    /// list of points it names is written with.
    fn past_points_of(&self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        let [Step::Elem(x), Step::Item(_, index)] = &plan.steps[..] else {
            return false;
        };
        let (x, rt) = (*x, self.rd.template_up(t, plan.hops));
        if self.tables[rt.index()].is_box(x)
            || !is_value_list(self.rd.referent_row(rt, x).component_type, true)
        {
            return false;
        }
        let Some(k) = index.constant_value() else {
            return false;
        };
        k >= 1
            && self
                .list_len(rt, x, &mut Vec::new(), true)
                .is_some_and(|n| k as usize > n)
    }

    /// `$l[k]` alone, `p` planned from template `t`, of a typed list
    /// holding a component that writes its `hide` (#2982): the entry at
    /// `k` is counted as [`Self::list_len`] counts the list's pieces. Where
    /// it is that component, one entry, a reference to the component, so
    /// it is hidden while the component is. Where the place can't be
    /// counted (an index only the run knows, a reference before it whose
    /// entries aren't fixed), an error: which entry it is, and so whether
    /// it is hidden, isn't known at load. None to keep `p`.
    pub(super) fn entry_component(&mut self, t: TemplateId, p: RefId) -> Option<Result<RefId>> {
        self.entry_component_writing(t, p, "hide")
    }

    /// `$l[k]` alone, as [`Self::entry_component`] finds it, where the
    /// entry is a component that writes attribute `attr`.
    pub(super) fn entry_component_writing(
        &mut self,
        t: TemplateId,
        p: RefId,
        attr: &str,
    ) -> Option<Result<RefId>> {
        let plan = &self.ar.refs[p.index()];
        let [only] = &plan.entries[..] else {
            return None;
        };
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return None;
        };
        if only.width != 1 || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return None;
        }
        let rt = self.rd.template_up(t, plan.hops);
        let row = self.rd.referent_row(rt, x);
        let ty = row.component_type;
        let names_list = match plan.prop {
            None => true,
            Some(rp) => rp.of == ty && rp.sel == PropSel::At(PropAt::List),
        };
        if !names_list
            || !crate::components::values::list::holds_sources(ty)
            || ty.def().flags.takes_no_whole_write
            || row.extend.is_some()
            || row.cloned
        {
            return None;
        }
        let k = only.index.constant_value();
        let pieces = self.parsed.record_ref(rt, x)?.list_pieces().to_vec();
        // The component a piece is, when it writes its `hide`: not a
        // `<group>`, whose hide is around the entry (INHERITANCE-2.4).
        let hiding = |pl: &Self, q: RefId| -> Option<ElemId> {
            let Some(&Step::Elem(c)) = pl.ar.refs[q.index()].steps.last() else {
                return None;
            };
            let row = pl.rd.referent_row(rt, c);
            if row.component_type.plays(Role::Group) {
                return None;
            }
            let node = row.node;
            (node != NodeId::NONE && pl.rd.dast.attr_peek(node, attr).is_some()).then_some(c)
        };
        if !pieces
            .iter()
            .any(|pc| matches!(pc, ListPiece::Element(q) if hiding(self, *q).is_some()))
        {
            return None;
        }
        let written = self.rd.dast.macro_written(self.ar.refs[p.index()].node);
        let unknown = || {
            Some(Err(Error::Unsupported(format!(
                "`${written}` may name a component written in the list with its own `hide`: which entry it is, and so whether it is hidden, isn't known at load (#2982)"
            ))))
        };
        let Some(k) = k.and_then(|k| usize::try_from(k).ok()) else {
            return unknown();
        };
        let mut before = 0usize;
        let mut visiting = vec![(rt, x)];
        for pc in &pieces {
            let (n, component) = match pc {
                ListPiece::Text(_) | ListPiece::Math(_) => (Some(1), None),
                ListPiece::Element(q) => match self.splice_within(rt, *q, &mut visiting, false) {
                    Splice::Entries(n) => (Some(n), None),
                    // A collect whose source says what it gathers: so
                    // many entries, each a gathered component, hidden
                    // where the collect is.
                    _ if let Some((qt, qx)) = self.rd.read_target(&self.ar, rt, *q)
                        && matches!(self.rd.referent_row(qt, qx).body, Body::Collect { .. })
                        && let Some(n) = self.rd.gathered_count(&mut self.ar, qt, qx) =>
                    {
                        (Some(n), None)
                    }
                    // One component, unless it lists entries not fixed (a
                    // collect, a repeat).
                    _ => {
                        let lists = self
                            .rd
                            .read_target(&self.ar, rt, *q)
                            .map(|(qt, qx)| self.rd.referent_row(qt, qx))
                            .is_none_or(|r| {
                                r.component_type.lists_entries() || !matches!(r.body, Body::Plain)
                            });
                        if lists {
                            (None, None)
                        } else {
                            (Some(1), hiding(self, *q))
                        }
                    }
                },
                ListPiece::Reference(q) => match self.splice_within(rt, *q, &mut visiting, false) {
                    Splice::Entries(n) => (Some(n), None),
                    // One value, unless it names a list whose entries
                    // aren't fixed.
                    _ => {
                        let list = self
                            .rd
                            .read_target(&self.ar, rt, *q)
                            .map(|(qt, qx)| self.rd.referent_row(qt, qx).component_type)
                            .is_none_or(|qty| qty.default_sel() == Some(PropSel::At(PropAt::List)));
                        (if list { None } else { Some(1) }, None)
                    }
                },
            };
            let Some(n) = n else {
                return unknown();
            };
            if k <= before + n {
                let c = component.filter(|_| n == 1)?;
                let mut named = self.ar.refs[p.index()].clone();
                named.entries.clear();
                named.prop = None;
                named.steps.push(Step::Elem(c));
                return Some(Ok(self.ar.push_ref(named)));
            }
            before += n;
        }
        None
    }

    /// The error at reference `p`, which [`Splice::Nothing`] found past a
    /// fixed end. One below 1 is reported where the reference is planned.
    fn report_past_end(&mut self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        // An element in error (a box) has no end the DoenetML fixes: its
        // error is where it is written, not past its end here.
        if self
            .fixed_target(t, p)
            .is_some_and(|at| self.tables[at.template.index()].is_box(at.elem))
        {
            return false;
        }
        let past_end = plan
            .entries
            .first()
            .and_then(|x| x.index.constant_value())
            .is_some_and(|k| k >= 1);
        if past_end && plan.node != NodeId::NONE && self.rd.dast.kind(plan.node) == NodeKind::Macro
        {
            let node = plan.node;
            let written = self.rd.dast.macro_written(node);
            let error = Error::IndexPastEnd(written);
            // One of a choice there only while its list has it (#3694): a
            // blank, not shown.
            if self.rd.dast.live_choice_macro(node).is_some() {
                return true;
            }
            // A tag between the brackets fixes the index too, but past the
            // end it is a warning (DIAGNOSTICS-2.2, #4187).
            if self.rd.has_fixed_tag_index(node) {
                // With the values its message's blanks read.
                self.ar
                    .warn_with(node, error.code(), &error.to_string(), error.args());
            } else {
                self.ar.error_at(node, &error);
            }
            return true;
        }
        false
    }

    /// The count of coordinates element `x` of template `rt`, of type
    /// `ty`, has, fixed at the load (#2989): its planned `numDimensions`
    /// when that is a constant, else what its DoenetML writes.
    fn fixed_dims(&self, rt: TemplateId, x: ElemId, ty: ComponentType) -> Option<usize> {
        let planned = ty.prop_index("numDimensions").and_then(|k| {
            match self.tables[rt.index()].plans.get(x.index())?.props.get(k)? {
                Source::Leaf(Leaf::Const(v)) => Some(*v as usize),
                _ => None,
            }
        });
        planned.or_else(|| self.rd.written_dims(rt, x))
    }

    /// Whether reference `p` of template `t` names nothing, or bare a
    /// component in error (a box).
    pub(super) fn names_error(&self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        plan.names_nothing()
            || plan.prop.is_none()
                && self
                    .rd
                    .read_target(&self.ar, t, p)
                    .is_some_and(|(rt, x)| self.tables[rt.index()].is_box(x))
    }

    /// The element reference `p` of template `t` reads, before its prop
    /// and entries, where the DoenetML fixes it: by names, through a module
    /// copy's interface, a select's one option, or a conditional's one case
    /// (LISTS-2.4, CHOICES-1.8, #4584).
    fn fixed_target(&self, t: TemplateId, p: RefId) -> Option<FixedTarget> {
        self.fixed_target_in(t, p, None)
    }

    /// [`Self::fixed_target`] where a choice of several branches the
    /// reference reads through shows branch `branch`; None through any such
    /// choice where `branch` is None.
    fn fixed_target_in(
        &self,
        t: TemplateId,
        p: RefId,
        branch: Option<usize>,
    ) -> Option<FixedTarget> {
        let plan = &self.ar.refs[p.index()];
        // Where the plan's names are looked up, or the branch a step
        // reaches.
        let mut template = self.rd.template_up(t, plan.hops);
        let mut last = None;
        let mut named = true;
        let mut in_another = false;
        for (i, step) in plan.steps.iter().enumerate() {
            match step {
                // After a name in several branches, planned in the first.
                Step::Elem(_) if in_another => return None,
                Step::Elem(x) => last = Some(*x),
                // The one component of the branch asked for.
                Step::Iface(cid, path)
                    if path.is_empty() && self.rd.choice(*cid).branches.len() > 1 =>
                {
                    named = false;
                    in_another = branch? > 0;
                    template = *self.rd.choice(*cid).branches.get(branch?)?;
                    let mut x = self.rd.one_elem(template)?;
                    while let Some(y) = self.rd.group_one_elem(template, x) {
                        x = y;
                    }
                    last = Some(x);
                }
                // The one of that name in the branch asked for (`$cc.x`).
                Step::Iface(cid, path) if self.rd.choice(*cid).branches.len() > 1 => {
                    named = false;
                    in_another = branch? > 0;
                    template = *self.rd.choice(*cid).branches.get(branch?)?;
                    last = Some(self.rd.iface_member(template, path)?);
                }
                // A name a module copy's interface carries (`$a.binary`):
                // what it names in the copy's one branch, whose entries are
                // fixed as a list written there is. The empty path is the
                // one component of a conditional's one case, which may not
                // show.
                Step::Iface(cid, path) if self.rd.choice(*cid).branches.len() == 1 => {
                    named &= !path.is_empty();
                    let (bt, be) = self.rd.iface_path_target(*cid, path)?;
                    // A list of a live length is one blank while no case is
                    // shown, as one named in several cases is (CHOICES-1.5).
                    if self.rd.choice(*cid).may_show_none()
                        && plan.prop.is_none()
                        && self.rd.own_row(bt, be).component_type.live_len().is_some()
                    {
                        return None;
                    }
                    template = bt;
                    last = Some(be);
                }
                Step::Item(Collection::Picks, _) => {
                    let row = self.rd.own_row(template, last?);
                    let Body::Choice(cid) = row.body else {
                        return None;
                    };
                    let def = self.rd.choice(cid);
                    if def.reactive || def.num_to_select != Some(1) && branch.is_none() {
                        return None;
                    }
                    // A pick of several options goes on by its interface.
                    let b = match def.branches[..] {
                        [b] => b,
                        _ if let Some(Step::InOption(b)) = plan.steps.get(i + 1) => *b,
                        [b, ..] if matches!(plan.steps.get(i + 1), Some(Step::Iface(..))) => b,
                        _ => return None,
                    };
                    named = false;
                    template = b;
                    last = None;
                }
                // In the pick of a select of one option, the step before.
                Step::InOption(b) => {
                    named = false;
                    template = *b;
                    last = None;
                }
                // An index into what each iteration holds (`$r[1][3]`): the
                // same DoenetML in every one.
                Step::Iter(ip) if !plan.entries.is_empty() && ip.constant_value().is_some() => {
                    let Body::Repeat { template: held } = self.rd.own_row(template, last?).body
                    else {
                        return None;
                    };
                    named = false;
                    template = held;
                    last = None;
                }
                Step::Iter(_)
                | Step::Item(..)
                | Step::Iface(..)
                | Step::Named(_)
                | Step::Nothing => return None,
            }
        }
        last.map(|elem| FixedTarget {
            template,
            elem,
            named,
        })
    }

    /// Whether reference `p` of template `t` names a list the DoenetML gives
    /// no entries.
    pub(super) fn has_no_entries(&self, t: TemplateId, p: RefId) -> bool {
        self.splice_within(t, p, &mut Vec::new(), false) == Splice::Entries(0)
    }

    fn splice_within(
        &self,
        t: TemplateId,
        p: RefId,
        visiting: &mut Vec<(TemplateId, ElemId)>,
        points: bool,
    ) -> Splice {
        // An answer's whole record of several responses
        // (`$a.submittedResponses`): one entry per response (#3706).
        if let Some((made, _)) = self.rd.record_responses(&self.ar, t, p) {
            return Splice::Entries(made.len());
        }
        // A choice showing a list stands for that list (LISTS-2.4).
        if let ChoiceItem::Entries(n) = self.choice_entries(t, p, visiting, points) {
            return Splice::Entries(n);
        }
        // One iteration's list, or one list gathered, is that list
        // (LISTS-2.4).
        if let Some(at) = self.indexed_list(t, p, true)
            && let Some(n) = self.indexed_len(at, visiting, points)
        {
            return Splice::Entries(n);
        }
        // A reference that names nothing is one missing entry.
        match self.fixed_target(t, p) {
            Some(at) => self.splice_at(p, at, visiting, points),
            None => Splice::Value,
        }
    }

    /// The element reference `p` of template `t` names whole through an
    /// index into a repeat (`$r[2]`, `$r[$i].l`), the same DoenetML in every
    /// iteration, or a literal one into what a collect gathers (`$c[2]`),
    /// where the DoenetML fixes it. None for any other reference, and,
    /// where `certain`, for an index into a repeat that is no literal within
    /// the count written.
    fn indexed_list(&self, t: TemplateId, p: RefId, certain: bool) -> Option<(TemplateId, ElemId)> {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() || plan.then.is_some() {
            return None;
        }
        self.indexed_elem(t, plan, certain)
    }

    /// The element the steps of `plan` name ([`Self::indexed_list`]).
    fn indexed_elem(
        &self,
        t: TemplateId,
        plan: &RefPlan,
        certain: bool,
    ) -> Option<(TemplateId, ElemId)> {
        let mut at = self.rd.template_up(t, plan.hops);
        let (mut last, mut indexed) = (None, false);
        for step in &plan.steps {
            match step {
                Step::Elem(x) => last = Some(*x),
                Step::Iter(ip) => {
                    let Body::Repeat { template } = self.rd.own_row(at, last?).body else {
                        return None;
                    };
                    if certain {
                        let k = usize::try_from(ip.constant_value()?).ok()?;
                        let n = self.items_written(at, last?, &mut Vec::new(), false)?;
                        if !(1..=n).contains(&k) {
                            return None;
                        }
                    }
                    (at, last, indexed) = (template, None, true);
                }
                Step::Item(Collection::Gathered, ip) => {
                    let k = usize::try_from(ip.constant_value()?).ok()?;
                    let found = self.rd.gathered_lists(at, last?)?;
                    let (bt, x) = *found.get(k.checked_sub(1)?)?;
                    (at, last, indexed) = (bt, Some(x), true);
                }
                _ => return None,
            }
        }
        if !indexed {
            return None;
        }
        match last {
            Some(x) => Some((at, x)),
            None => Some((at, self.rd.one_elem(at)?)),
        }
    }

    /// The type of the one list reference `p` of template `t` names whole
    /// by an index into a repeat ([`Self::indexed_list`]), or by any into
    /// what a collect gathers.
    pub(super) fn names_indexed_list(&self, t: TemplateId, p: RefId) -> Option<ComponentType> {
        let ty = match self.indexed_list(t, p, false) {
            Some((rt, x)) => self.rd.referent_row(rt, x).component_type,
            None => match self.lists_declared(p) {
                Some(lists) => {
                    let mut types =
                        (lists.iter()).map(|&(b, x)| self.rd.referent_row(b, x).component_type);
                    let first = types.next()?;
                    types.all(|ty| ty == first).then_some(first)?
                }
                None => self.gathered_type(t, p)?,
            },
        };
        (is_value_list(ty, false) || is_value_list(ty, true)).then_some(ty)
    }

    /// The type of the component reference `p` of template `t` names whole
    /// by an index into a collect, last (`$c[$i]`).
    fn gathered_type(&self, t: TemplateId, p: RefId) -> Option<ComponentType> {
        let plan = &self.ar.refs[p.index()];
        (plan.prop.is_none()
            && plan.entries.is_empty()
            && plan.then.is_none()
            && matches!(plan.steps.last(), Some(Step::Item(Collection::Gathered, _))))
        .then(|| self.rd.ref_target_type(&self.ar, t, p).ok().flatten())?
    }

    /// The lists reference `p` of template `t` names one of, whole, by an
    /// index into a repeat or into what a collect gathers. Empty where it
    /// names no such.
    pub(super) fn lists_by_index(&self, t: TemplateId, p: RefId) -> Vec<(TemplateId, ElemId)> {
        let plan = &self.ar.refs[p.index()];
        match (self.indexed_list(t, p, false), &plan.steps[..]) {
            (Some(at), _) => vec![at],
            (None, [Step::Elem(x), Step::Item(Collection::Gathered, _)]) => self
                .rd
                .gathered_lists(self.rd.template_up(t, plan.hops), *x)
                .map_or_else(Vec::new, <[_]>::to_vec),
            _ => Vec::new(),
        }
    }

    /// The lists an index only the run knows names one of, by reference
    /// `p` of template `t`, for the next compile to give a live length
    /// ([`Error::NeedLiveLists`]); `otherwise` where it names no such, or
    /// one can't have one.
    pub(super) fn need_live_lists(&self, t: TemplateId, p: RefId, otherwise: Error) -> Error {
        let lists = match self.ar.refs[p.index()].steps[..] {
            [.., Step::Iface(..)] => self.lists_declared(p).unwrap_or_default(),
            _ => self.lists_by_index(t, p),
        };
        let cap: Option<Vec<NodeId>> = lists
            .into_iter()
            .map(|(rt, x)| self.rd.referent_row(rt, x))
            .filter(|row| row.component_type.live_len().is_none())
            .map(|row| {
                (row.node != NodeId::NONE
                    && crate::components::values::list::can_be_live(row.component_type))
                .then_some(row.node)
            })
            .collect();
        match cap {
            Some(cap) if !cap.is_empty() => Error::NeedLiveLists {
                cap,
                otherwise: Box::new(otherwise),
            },
            _ => otherwise,
        }
    }

    /// Reference `p` of template `t` by an index into a repeat whose
    /// iterations each hold one repeat or collect (`$r[2]`): that one, named
    /// after the index, so what reads its items does.
    fn name_held_collection(&mut self, t: TemplateId, p: RefId) {
        if matches!(self.ar.refs[p.index()].steps.last(), Some(Step::Iter(_)))
            && let Some((rt, x)) = self.indexed_list(t, p, false)
            && matches!(
                self.rd.referent_row(rt, x).body,
                Body::Repeat { .. } | Body::Collect { .. }
            )
        {
            self.ar.refs[p.index()].steps.push(Step::Elem(x));
        }
    }

    /// The template and the element reference `p` of template `t` names
    /// whole, by names alone or through an index into a repeat.
    pub(super) fn whole_elem(&self, t: TemplateId, p: RefId) -> Option<(TemplateId, ElemId)> {
        let plan = &self.ar.refs[p.index()];
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return None;
        };
        if plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return Some((self.rd.template_up(t, plan.hops), x));
        }
        self.indexed_list(t, p, false)
    }

    /// How many points reference `p` of template `t` names, a list of them
    /// by an index into a repeat, the same DoenetML in
    /// each iteration: a shape's (`$r[$i].P.vertices`), or, where `whole`, a
    /// `<list>`'s (`$r[$i]`).
    fn points_in_each(&self, t: TemplateId, p: RefId, whole: bool) -> Option<usize> {
        if !self.rd.names_points_by_index(&self.ar, t, p) {
            return None;
        }
        let plan = &self.ar.refs[p.index()];
        let (rt, x) = self.indexed_elem(t, plan, false)?;
        match &plan.prop {
            Some(prop) => self.rd.points_in_prop(&self.ar, rt, x, prop).ok()?,
            None if whole => self.indexed_len((rt, x), &mut Vec::new(), true),
            None => None,
        }
    }

    /// The list of points reference `p` of template `t` names one of, or
    /// the shape whose points it names, by an index into a repeat
    /// (`$r[$i].P.vertices`) or a name every branch of a choice declares: of
    /// several, the first.
    pub(super) fn points_by_index(&self, t: TemplateId, p: RefId) -> Option<(TemplateId, ElemId)> {
        if !self.rd.names_points_by_index(&self.ar, t, p) {
            return None;
        }
        let plan = &self.ar.refs[p.index()];
        match plan.steps.last() {
            Some(Step::Iface(..)) if plan.prop.is_none() => {
                self.lists_declared(p)?.first().copied()
            }
            _ => self.indexed_elem(t, plan, false),
        }
    }

    /// How many entries value list `at` ([`Self::indexed_list`]) has.
    fn indexed_len(
        &self,
        (rt, x): (TemplateId, ElemId),
        visiting: &mut Vec<(TemplateId, ElemId)>,
        points: bool,
    ) -> Option<usize> {
        is_value_list(self.rd.referent_row(rt, x).component_type, points)
            .then(|| self.list_len(rt, x, visiting, points))
            .flatten()
    }

    /// The list reference `p` of template `t` stands for, where it names
    /// whole a select of one or a conditional with an else, each branch of
    /// which holds one value list.
    fn choice_entries(
        &self,
        t: TemplateId,
        p: RefId,
        visiting: &mut Vec<(TemplateId, ElemId)>,
        points: bool,
    ) -> ChoiceItem {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return ChoiceItem::Other;
        }
        // A name every branch declares (`$cc.x`): the list each names.
        if let Some(Step::Iface(cid, path)) = plan.steps.last()
            && !path.is_empty()
        {
            return self.named_entries(*cid, path, visiting, points);
        }
        let cid = match plan.steps[..] {
            [.., Step::Iface(cid, _)] => cid,
            [.., Step::Elem(_)] | [.., Step::Elem(_), Step::Item(Collection::Picks, _)] => {
                let Some((rt, x)) = self.choice_named(t, p) else {
                    return ChoiceItem::Other;
                };
                let Body::Choice(cid) = self.rd.referent_row(rt, x).body else {
                    return ChoiceItem::Other;
                };
                cid
            }
            _ => return ChoiceItem::Other,
        };
        let def = self.rd.choice(cid);
        let one = match def.reactive {
            // Named through its interface, its reader says what it is while
            // no case is shown (`PlanCtx::list_shown`).
            true if matches!(plan.steps.last(), Some(Step::Iface(..))) => {
                self.rd.one_component_each_case(cid)
            }
            true => self.rd.one_component_cases(cid),
            false => self.picks_one_list(cid),
        };
        if !one || def.branches.is_empty() {
            return ChoiceItem::Other;
        }
        let mut lens = Vec::with_capacity(def.branches.len());
        for &b in &def.branches {
            let Some(x) = self.rd.one_elem(b) else {
                return ChoiceItem::Other;
            };
            if !is_value_list(self.rd.referent_row(b, x).component_type, points) {
                return ChoiceItem::Other;
            }
            lens.push(self.list_len(b, x, visiting, points));
        }
        match lens[0] {
            Some(n) if lens.iter().all(|&k| k == Some(n)) => ChoiceItem::Entries(n),
            _ => ChoiceItem::Uneven,
        }
    }

    /// How many entries interface name `path` of choice `cid` stands for,
    /// where every branch names a list of as many and one is always shown.
    /// Lists of other lengths get live ones when sealing finds a reference
    /// that reads them (ADR 0143), which is no fixed number of entries.
    fn named_entries(
        &self,
        cid: ChoiceId,
        path: &[NameId],
        visiting: &mut Vec<(TemplateId, ElemId)>,
        points: bool,
    ) -> ChoiceItem {
        let def = self.rd.choice(cid);
        if !def.always_one() {
            return ChoiceItem::Other;
        }
        let mut lens = def.branches.iter().map(|&b| {
            let x = self.rd.iface_member(b, path)?;
            let ty = self.rd.referent_row(b, x).component_type;
            if !is_value_list(ty, points) || ty.live_len().is_some() {
                return None;
            }
            self.list_len(b, x, visiting, points)
        });
        match lens.next().flatten() {
            Some(n) if lens.all(|k| k == Some(n)) => ChoiceItem::Entries(n),
            _ => ChoiceItem::Other,
        }
    }

    /// The choice element reference `p` of template `t` names by a path of
    /// elements alone, itself or its pick.
    fn choice_named(&self, t: TemplateId, p: RefId) -> Option<(TemplateId, ElemId)> {
        let plan = &self.ar.refs[p.index()];
        let (mut rt, mut last) = (self.rd.template_up(t, plan.hops), None);
        for s in &plan.steps {
            match s {
                Step::Elem(x) => last = Some(*x),
                Step::Item(Collection::Picks, _) => {}
                // Of an iteration (`$r[1].cc`): in the repeat's body.
                Step::Iter(_) => {
                    let Body::Repeat { template } = self.rd.referent_row(rt, last.take()?).body
                    else {
                        return None;
                    };
                    rt = template;
                }
                _ => return None,
            }
        }
        let x = last?;
        // A list made from a choice (`<list extend="$s"/>`) is a list, not
        // the choice its referent is.
        let ty = self.rd.own_row(rt, x).component_type;
        ty.structure_kind().is_some().then_some((rt, x))
    }

    /// Reference `p`, one [`Self::choice_entries`] counts, as the list its
    /// choice shows.
    pub(super) fn shown_list(&mut self, t: TemplateId, p: RefId) -> RefId {
        let mut plan = self.ar.refs[p.index()].clone();
        if let Some(&Step::Elem(_)) = plan.steps.last()
            && let Some((rt, x)) = self.choice_named(t, p)
            && let Body::Choice(cid) = self.rd.referent_row(rt, x).body
        {
            plan.steps.push(match self.rd.choice(cid).reactive {
                true => Step::Iface(cid, Box::new([])),
                false => Step::Item(Collection::Picks, IndexPlan::constant(1)),
            });
            return self.ar.push_ref(plan);
        }
        p
    }

    /// Reference `p` of template `t`, naming whole a select of one, or a
    /// conditional with an else, each of whose options holds one list over a
    /// value, as the list it shows: one value a write reaches whole, of any
    /// count (ACTIONS-1.4, #4531). So is a list over a value in an
    /// iteration. None for any other.
    pub(super) fn one_pick_whole(&mut self, t: TemplateId, p: RefId) -> Option<RefId> {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        // A list over a value in an iteration (`$r[1].l`) is read by its
        // reference.
        if (plan.steps.iter()).any(|s| matches!(s, Step::Iter(_)))
            && let Some((rt, x)) = self.rd.target_in_iterations(&self.ar, t, p)
            && crate::components::values::over_value::is_over_value(
                self.rd.referent_row(rt, x).component_type,
            )
        {
            return Some(p);
        }
        // A conditional is read through its interface already.
        let cid = match plan.steps.last() {
            Some(Step::Iface(cid, path)) if path.is_empty() => *cid,
            // A list of each case's, by the name they give it.
            Some(Step::Iface(cid, path)) => {
                let whole = (self.rd.choice(*cid).branches.iter()).all(|&b| {
                    self.rd.iface_member(b, path).is_some_and(|k| {
                        crate::components::values::over_value::is_over_value(
                            self.rd.referent_row(b, k).component_type,
                        )
                    })
                });
                return whole.then_some(p);
            }
            _ => {
                let (rt, x) = self.choice_named(t, p)?;
                let Body::Choice(cid) = self.rd.referent_row(rt, x).body else {
                    return None;
                };
                cid
            }
        };
        let def = self.rd.choice(cid);
        let whole = def.always_one()
            && !def.branches.is_empty()
            && def.branches.iter().all(|&b| {
                self.rd.one_elem(b).is_some_and(|k| {
                    crate::components::values::over_value::is_over_value(
                        self.rd.referent_row(b, k).component_type,
                    )
                })
            });
        whole.then(|| self.shown_list(t, p))
    }

    /// What the conditional reference `p` of template `t` names bare, or one
    /// written there, shows as an item of a list, read through its interface:
    /// one value, or a list, whose items they are (CHOICES-1.8, LISTS-2.5).
    /// None for anything else.
    pub(super) fn shown_item(&mut self, t: TemplateId, p: RefId) -> Option<RefId> {
        let cid = self.choice_shown(t, p)?;
        let mut plan = self.ar.refs[p.index()].clone();
        plan.steps.push(Step::Iface(cid, Box::new([])));
        Some(self.ar.push_ref(plan))
    }

    /// Reference `p` of template `t`, naming whole a select of one each of
    /// whose options holds a list, as the list it shows, whose items a
    /// capped list reads one by one. None for any other.
    fn picked_list(&mut self, t: TemplateId, p: RefId) -> Option<RefId> {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let (rt, x) = self.choice_named(t, p)?;
        let Body::Choice(cid) = self.rd.referent_row(rt, x).body else {
            return None;
        };
        let def = self.rd.choice(cid);
        if def.reactive || def.num_to_select != Some(1) {
            return None;
        }
        let q = self.shown_list(t, p);
        // Read through the interface of the branch picked.
        let mut plan = self.ar.refs[q.index()].clone();
        plan.steps.push(Step::Iface(cid, Box::new([])));
        let q = self.ar.push_ref(plan);
        self.lists_in_cases(q)?;
        Some(q)
    }

    /// Whether reference `p` of template `t` names bare a conditional with no
    /// else, one [`Self::shown_item`] reads: it shows nothing at times.
    fn shows_none_at_times(&self, t: TemplateId, p: RefId) -> bool {
        self.choice_in_groups(t, p)
            .is_some_and(|cid| !self.rd.choice(cid).conditions.iter().any(Option::is_none))
    }

    /// Whether reference `p` of template `t` names whole a select, or a pick
    /// of it, one of whose options holds such a conditional alone: how many
    /// items it has is then known only as it runs.
    fn picks_none_at_times(&self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return false;
        }
        let Some((rt, x)) = self.choice_named(t, p) else {
            return false;
        };
        let Body::Choice(cid) = self.rd.referent_row(rt, x).body else {
            return false;
        };
        let def = self.rd.choice(cid);
        !def.reactive
            && def.branches.iter().any(|&b| {
                (self.rd.one_elem(b).and_then(|k| self.choice_of(b, k)))
                    .is_some_and(|c| !self.rd.choice(c).conditions.iter().any(Option::is_none))
            })
    }

    /// Whether reference `p` of template `t` names bare a conditional each
    /// case of which has a condition written `false`.
    pub(super) fn never_shows(&self, t: TemplateId, p: RefId) -> bool {
        self.choice_shown(t, p).is_some_and(|cid| {
            self.rd.choice(cid).conditions.iter().all(|c| {
                c.and_then(|a| self.rd.attr_text(a))
                    .is_some_and(|v| v.trim().eq_ignore_ascii_case("false"))
            })
        })
    }

    /// Whether reference `p` of template `t` names bare a conditional one of
    /// whose cases holds a list of a live length.
    fn shows_live_list(&self, t: TemplateId, p: RefId) -> bool {
        self.choice_in_groups(t, p).is_some_and(|cid| {
            self.rd.choice(cid).branches.iter().any(|&b| {
                self.rd.one_elem(b).is_some_and(|x| {
                    let ty = self.rd.referent_row(b, x).component_type;
                    ty.live_len().is_some()
                })
            })
        })
    }

    /// The conditional reference `p` of template `t` names bare, each case of
    /// which holds one component of types that join.
    fn choice_shown(&self, t: TemplateId, p: RefId) -> Option<ChoiceId> {
        let plan = &self.ar.refs[p.index()];
        if !matches!(plan.steps.last(), Some(&Step::Elem(_)))
            || plan.prop.is_some()
            || !plan.entries.is_empty()
        {
            return None;
        }
        let (rt, x) = self.choice_named(t, p)?;
        self.choice_of(rt, x)
    }

    /// [`Self::choice_shown`], or that of the conditional a group of one
    /// that `p` names holds (LISTS-2.4).
    fn choice_in_groups(&self, t: TemplateId, p: RefId) -> Option<ChoiceId> {
        self.choice_shown(t, p).or_else(|| {
            let plan = &self.ar.refs[p.index()];
            let &Step::Elem(mut x) = plan.steps.last()? else {
                return None;
            };
            if plan.prop.is_some() || !plan.entries.is_empty() {
                return None;
            }
            let rt = self.last_step_in(t, p)?;
            while let Some(k) = self.rd.one_held(rt, x) {
                x = k;
            }
            self.choice_of(rt, x)
        })
    }

    /// The conditional element `x` of template `rt` is, each case of which
    /// holds one component of types that join.
    fn choice_of(&self, rt: TemplateId, x: ElemId) -> Option<ChoiceId> {
        let row = self.rd.referent_row(rt, x);
        // A `<feedback>` shows by a choice too, and is itself. A copy a
        // reference makes (`<group>$k</group>`) is as what it names.
        let written = match self.rd.own_row(rt, x).node {
            n if n != NodeId::NONE && self.rd.dast.is_macro(n) => row.source(),
            n => n,
        };
        if written != NodeId::NONE && self.rd.dast.str(written) != "conditionalContent" {
            return None;
        }
        match row.body {
            // One no copy is made of (a graph) has no value to be an item.
            Body::Choice(cid)
                if self.rd.one_component_each_case(cid)
                    && self.rd.choice(cid).branches.iter().all(|&b| {
                        self.rd
                            .one_elem(b)
                            .is_none_or(|x| self.rd.referent_row(b, x).component_type.copyable())
                    }) =>
            {
                Some(cid)
            }
            _ => None,
        }
    }

    /// The conditional that reference `p` of template `t`, to a group, names
    /// through groups of one; None for any other reference.
    pub(super) fn conditional_in_groups(&mut self, t: TemplateId, p: RefId) -> Option<RefId> {
        let q = self.through_one(t, p).unwrap_or(p);
        // Or refers to (`<group>$k</group>`).
        let q = self.rd.through_groups_of_a_ref(&mut self.ar, t, q);
        q.ok()
            .filter(|&q| q != p && self.choice_shown(t, q).is_some())
    }

    /// The conditional with no else that `pieces`, a list's children, are
    /// alone: a reference to its `choice`, 0 while it shows nothing.
    pub(super) fn shown_at_times(&mut self, t: TemplateId, pieces: &[ListPiece]) -> Option<RefId> {
        let [ListPiece::Reference(p) | ListPiece::Element(p)] = *pieces else {
            return None;
        };
        let p = self.conditional_in_groups(t, p).unwrap_or(p);
        let mut plan = self.ar.refs[p.index()].clone();
        // The list made in each case of what it holds, where they hold
        // different numbers of values (#4581).
        let p = if let Some(cid) = self.rd.whole_cases_list(&plan) {
            if self.rd.choice(cid).conditions.iter().any(Option::is_none) {
                return None;
            }
            plan.steps.pop();
            self.ar.push_ref(plan.clone())
        } else if self.shows_none_at_times(t, p) {
            p
        } else {
            return None;
        };
        let (rt, x) = self.choice_named(t, p)?;
        let ty = self.rd.referent_row(rt, x).component_type;
        plan.prop = Some(RefProp::named(ty, "choice")?);
        Some(self.ar.push_ref(plan))
    }

    /// For a count of what the conditional reference `p` of template `t`
    /// names whole, or reads one component of, shows: a reference to its
    /// `choice`, 0 while it shows nothing, and how many each case shows, a
    /// list its items (CHOICES-1.8). None where it is one whatever is shown,
    /// or is no conditional; an error where the DoenetML doesn't say how
    /// many a case holds.
    pub(super) fn count_shown(
        &mut self,
        t: TemplateId,
        p: RefId,
    ) -> Option<Result<(RefId, Vec<usize>)>> {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let whole = match plan.steps.last() {
            Some(Step::Iface(_, path)) if path.is_empty() => false,
            Some(Step::Elem(_)) => true,
            _ => return None,
        };
        let mut plan = plan.clone();
        if !whole {
            plan.steps.pop();
        }
        let q = self.ar.push_ref(plan.clone());
        let (rt, x) = self.choice_named(t, q)?;
        let row = self.rd.referent_row(rt, x);
        let Body::Choice(cid) = row.body else {
            return None;
        };
        let (def, ty) = (self.rd.choice(cid), row.component_type);
        if !def.reactive {
            return None;
        }
        let counts: Option<Vec<usize>> = def
            .branches
            .iter()
            .map(|&b| self.count_in_case(b))
            .collect();
        let Some(counts) = counts.filter(|c| c.len() < crate::limits::MAX_VEC_IN - 1) else {
            return Some(Err(Error::Unsupported(
                "a <count> of a <conditionalContent> a case of which holds several values, a list of a length a value gives, or a reference: write each case's in a <list>"
                    .into(),
            )));
        };
        if def.conditions.iter().any(Option::is_none) && counts.iter().all(|&n| n == 1) {
            return None;
        }
        plan.prop = Some(RefProp::named(ty, "choice")?);
        Some(Ok((self.ar.push_ref(plan), counts)))
    }

    /// Whether reference `p`, written bare (`$cc`), names a reactive
    /// conditional whose cases show different numbers of values, none
    /// while no case is shown counted too: how many it gives is what the
    /// document's values decide (#5180). False where a count isn't known.
    pub(super) fn counts_vary(&mut self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || plan.node == NodeId::NONE
            || self.rd.dast.macro_path(plan.node).len() != 1
        {
            return false;
        }
        let cid = match plan.steps.last() {
            Some(&Step::Iface(cid, _)) => cid,
            Some(&Step::Elem(_)) => {
                let Some((rt, x)) = self.choice_named(t, p) else {
                    return false;
                };
                match self.rd.referent_row(rt, x).body {
                    Body::Choice(cid) => cid,
                    _ => return false,
                }
            }
            _ => return false,
        };
        if !self.rd.choice(cid).reactive {
            return false;
        }
        // Only where a reader decides which case is shown (DIAGNOSTICS-2.9).
        self.choice_counts(cid, 0)
            .is_some_and(|(counts, by_reader)| by_reader && counts.windows(2).any(|w| w[0] != w[1]))
    }

    /// Whether a condition of the choice `cid` reads an input, by any
    /// chain of references: a reader decides which case is shown.
    fn conditions_read_an_input(&self, cid: ChoiceId) -> bool {
        let def = self.rd.choice(cid);
        let (t, e) = def.at;
        let scope = self.rd.own_row(t, e).name_scope;
        def.conditions.iter().flatten().any(|&a| {
            let nodes = self.rd.dast.attr_children(a).to_vec();
            self.rd.reads_an_input(t, scope, &nodes)
        })
    }

    /// The numbers of values the choice `cid` may show, each case's, a
    /// conditional alone in a case by its own, and 0 for none shown where
    /// no `<else>` is; None where one isn't known.
    fn choice_counts(&self, cid: ChoiceId, depth: usize) -> Option<(Vec<usize>, bool)> {
        let def = self.rd.choice(cid);
        if depth > 8 {
            return None;
        }
        let mut by_reader = self.conditions_read_an_input(cid);
        let mut counts = Vec::new();
        for &b in &def.branches {
            match self.count_in_case(b) {
                Some(n) => counts.push(n),
                None => {
                    let x = self.rd.one_elem(b)?;
                    let Body::Choice(inner) = self.rd.referent_row(b, x).body else {
                        return None;
                    };
                    let (inner, reader) = self.choice_counts(inner, depth + 1)?;
                    counts.extend(inner);
                    by_reader |= reader;
                }
            }
        }
        if !def.conditions.iter().any(Option::is_none) {
            counts.push(0);
        }
        Some((counts, by_reader))
    }

    /// How many case `b` of a conditional shows, whatever the document's
    /// values are ([`Self::count_shown`]): a list its items, another
    /// component or text of one item one. None where that isn't known.
    fn count_in_case(&self, b: TemplateId) -> Option<usize> {
        match (self.rd.values_held(b), self.rd.one_elem(b)) {
            (0, _) => Some(0),
            (1, Some(mut x)) => {
                // A group of one component stands for it (LISTS-2.4).
                while let Some(k) = self.rd.one_held(b, x) {
                    x = k;
                }
                let row = self.rd.referent_row(b, x);
                let ty = row.component_type;
                if ty.live_len().is_some() || ty.plays(crate::components::Role::ItemList) {
                    return None;
                }
                for points in [false, true] {
                    if is_value_list(ty, points) {
                        return self.list_len(b, x, &mut Vec::new(), points);
                    }
                }
                match row.body {
                    Body::Repeat { .. } | Body::Collect { .. } => None,
                    // One in the case: as many whatever it shows.
                    Body::Choice(cid) if self.rd.choice(cid).reactive => {
                        let def = self.rd.choice(cid);
                        let mut counts = def.branches.iter().map(|&b| self.count_in_case(b));
                        let n = counts.next()??;
                        (def.conditions.iter().any(Option::is_none) && counts.all(|k| k == Some(n)))
                            .then_some(n)
                    }
                    _ => (!ty.lists_items() && !ty.stands_for_its_one()).then_some(1),
                }
            }
            (1, None) => (!self.rd.holds_a_reference(b)).then_some(1),
            _ => None,
        }
    }

    /// The list the conditional reference `p` of template `t` names bare
    /// shows, read through its interface, whether or not a case always is:
    /// each case holds one list, all of a length.
    pub(super) fn list_shown(&mut self, t: TemplateId, p: RefId) -> Option<RefId> {
        let (rt, x) = self.choice_named(t, p)?;
        let Body::Choice(cid) = self.rd.referent_row(rt, x).body else {
            return None;
        };
        let mut plan = self.ar.refs[p.index()].clone();
        if !self.rd.choice(cid).reactive
            || plan.prop.is_some()
            || !plan.entries.is_empty()
            || !matches!(plan.steps.last(), Some(&Step::Elem(_)))
        {
            return None;
        }
        plan.steps.push(Step::Iface(cid, Box::new([])));
        let q = self.ar.push_ref(plan);
        matches!(
            self.choice_entries(t, q, &mut Vec::new(), false),
            ChoiceItem::Entries(_)
        )
        .then_some(q)
    }

    /// Whether reference `p` of template `t` is past the end of what every
    /// branch of the choice it reads through holds ([`Splice::Nothing`] in
    /// each).
    fn past_every_branch(&self, t: TemplateId, p: RefId) -> bool {
        let several = self.ar.refs[p.index()].steps.iter().find_map(|s| match s {
            Step::Iface(cid, _) => Some(self.rd.choice(*cid).branches.len()).filter(|&n| n > 1),
            _ => None,
        });
        several.is_some_and(|n| {
            (0..n).all(|b| {
                self.fixed_target_in(t, p, Some(b)).is_some_and(|at| {
                    self.splice_at(p, at, &mut Vec::new(), false) == Splice::Nothing
                })
            })
        })
    }

    /// Whether element `x` of template `t` writes no `categories` and
    /// counts only references to lists that are always empty.
    fn finds_none(
        &self,
        t: TemplateId,
        x: ElemId,
        visiting: &mut Vec<(TemplateId, ElemId)>,
    ) -> bool {
        let (row, d) = (self.rd.own_row(t, x), self.rd.dast);
        if row.node == NodeId::NONE
            || row.extend.is_some()
            || d.attr_peek(row.node, "categories").is_some()
            || d.attr_peek(row.node, "copy").is_some()
        {
            return false;
        }
        self.parsed.record_ref(t, x).is_some_and(|record| {
            record.list_pieces().iter().all(|piece| match *piece {
                ListPiece::Reference(q) => {
                    self.splice_within(t, q, visiting, false) == Splice::Entries(0)
                }
                _ => false,
            })
        })
    }

    /// [`Self::splice_within`] of reference `p`, which reads `at`.
    fn splice_at(
        &self,
        p: RefId,
        at: FixedTarget,
        visiting: &mut Vec<(TemplateId, ElemId)>,
        points: bool,
    ) -> Splice {
        let plan = &self.ar.refs[p.index()];
        let (rt, mut x) = (at.template, at.elem);
        // A wrapper of one read whole is its component (LISTS-2.4).
        if plan.prop.is_none() && plan.entries.is_empty() {
            while let Some(k) = self.rd.one_held(rt, x) {
                x = k;
            }
        }
        let ty = self.rd.referent_row(rt, x).component_type;
        // A choice input's `choiceTexts` (or `choiceOrder`), one per
        // choice: as many entries as the choices written in it, when
        // nothing else (a repeat, a shuffle) gives it choices (#2995); its
        // label and descriptions give none.
        if let Some(rp) = plan.prop
            && rp.of == ty
            && plan.entries.is_empty()
            && matches!(rp.sel, PropSel::At(PropAt::Sequence(i))
                if matches!(ty.response(), Some(crate::components::ResponseKind::Index(_)))
                    && crate::components::ListShape::new(ty, None).sequence_is_full(i))
        {
            let type_of = |k: ElemId| self.rd.own_row(rt, k).component_type;
            let mut kids = self.rd.elem_children(rt, x);
            kids.retain(|&k| !crate::components::DESCRIBING.contains(&type_of(k)));
            let choices = kids
                .iter()
                .filter(|&&k| type_of(k).tag() == "choice")
                .count();
            // Those of a `<conditionalContent>` come and go (#4447).
            let (d, node) = (self.rd.dast, self.rd.own_row(rt, x).written());
            let come_and_go = node != NodeId::NONE
                && d.children(node)
                    .iter()
                    .any(|&k| d.choice_cases(k).is_some());
            return if choices == kids.len() && choices > 0 && !come_and_go {
                Splice::Entries(choices)
            } else {
                Splice::Value
            };
        }
        // A named sequence beside points the table holds (a line's
        // `variables`), as many entries as those points.
        if let Some(rp) = plan.prop
            && rp.of == ty
            && plan.entries.is_empty()
            && matches!(rp.sel, PropSel::At(PropAt::Sequence(_)))
            && let Some(points) = ty.table_points()
        {
            return Splice::Entries(points.len());
        }
        // A point's or a vector's `xs`, read whole (`$P.xs`, #2989): one
        // entry per coordinate, as many as it has, fixed at the load.
        if let Some(rp) = plan.prop
            && rp.of == ty
            && plan.entries.is_empty()
            && rp.sel.is_list_parts()
            // A circle's center and the like have two.
            && let Some(n) = self.fixed_dims(rt, x, ty).or_else(|| {
                ty.prop_index("numDimensions")
                    .is_none()
                    .then_some(rp.sel.parts().len())
            })
            && (1..=rp.sel.parts().len()).contains(&n)
        {
            return Splice::Entries(n);
        }
        // The categories a tally finds in what it counts: none, where that
        // is always empty (#3075).
        if let Some(rp) = plan.prop
            && rp.of == ty
            && matches!(rp.sel, PropSel::At(PropAt::Sequence(_)))
            && &*rp.name() == "categories"
            && self.finds_none(rt, x, visiting)
        {
            return match &plan.entries[..] {
                [] => Splice::Entries(0),
                [only] if only.index.constant_value().is_some() => Splice::Nothing,
                _ => Splice::Value,
            };
        }
        // A math's `list`, its entries: as many as it holds, when it holds
        // them in cells of its own (`$g[1].list`, #3163).
        if let Some(rp) = plan.prop
            && plan.entries.is_empty()
            && is_entries_list(Some(rp))
            && let Some(n) =
                (self.rd.held_entries(&self.ar, rt, x)).or_else(|| self.rd.kept_entries(rt, x))
        {
            return Splice::Entries(n);
        }
        // As many as its attributes say (a slider's `items`, of the range
        // written).
        if let Some(rp) = plan.prop
            && rp.of == ty
            && plan.entries.is_empty()
            && let PropSel::At(PropAt::Sequence(i)) = rp.sel
            && let Some(name) = ty.list().and_then(|l| l.sequences.get(i))
            && let Some(Some(n)) = self.rd.entries_as_written(&self.ar, rt, x, name)
        {
            return Splice::Entries(n);
        }
        // A slider's `items`, one per number written in it (slider.items).
        if let Some(rp) = plan.prop
            && rp.of == ty
            && let Some(is_item) = ty.item_child()
            && plan.entries.is_empty()
            && matches!(rp.sel, PropSel::At(PropAt::Sequence(_)))
        {
            // An extend has its referent's, along the chain of them.
            let (mut rt, mut x) = (rt, x);
            for _ in 0..64 {
                let numbers = (self.rd.own_row(rt, x).children.iter())
                    .filter(|c| match c {
                        Child::Elem(k) => is_item(self.rd.own_row(rt, *k).component_type),
                        // A reference, one of its values each (#4271).
                        Child::Macro(_) => true,
                        Child::Text(_) => false,
                    })
                    .count();
                let next = self
                    .rd
                    .own_row(rt, x)
                    .extend
                    .and_then(|q| self.rd.read_target(&self.ar, rt, q));
                match next {
                    Some(at) if numbers == 0 => (rt, x) = at,
                    _ => return Splice::Entries(numbers),
                }
            }
            return Splice::Value;
        }
        // A `<functionIterates>`' iterates, or them after its initial value,
        // one entry per iterate when `numIterates` is a number written
        // (functionIterates.collection, CORE-REQUESTS row 124).
        if ty.def().machinery == Some(crate::components::Machinery::FunctionIterates) {
            let Some(first) = iterates_first(ty, plan.prop) else {
                return Splice::Value;
            };
            let node = self.rd.referent_row(rt, x).node;
            let Some(n) = self
                .rd
                .dast
                .attr_peek(node, "numIterates")
                .and_then(|a| self.rd.attr_text(a))
                .and_then(|text| text.trim().parse::<f64>().ok())
            else {
                return Splice::Value;
            };
            let n = if n.is_nan() {
                0
            } else {
                n.floor().clamp(0.0, 10_000.0) as usize
            } + first;
            return match &plan.entries[..] {
                [] => Splice::Entries(n),
                [only] => match only.index.constant_value() {
                    Some(_) if only.index.entry_in(n).is_none() => Splice::Nothing,
                    _ => Splice::Value,
                },
                _ => Splice::Value,
            };
        }
        // A sort of points gives points, those of a list among its operands
        // each one of them (#4717).
        let points = points || self.rd.orders_only_points(rt, x);
        let points_in_order = points && self.rd.orders_only_points(rt, x);
        // A list of maths among points (`<list>(1,2) (3,4)</list>`): a point
        // from each (#2989).
        let points = points
            && !(plan.entries.is_empty()
                && ty.list_entry() == Some(crate::components::EntryKind::Math)
                && is_value_list(ty, false));
        if !points_in_order && !is_value_list(ty, points) {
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
            // A pick or a case read whole is one value, as it always was:
            // a conditional may show none of its cases.
            [] if !at.named => Splice::Value,
            [] => Splice::Entries(n),
            // `$l[k]`: one entry, or none past the end.
            [only] => match only.index.constant_value() {
                Some(_) if only.index.entry_in(n).is_none() => Splice::Nothing,
                _ => Splice::Value,
            },
            _ => Splice::Value,
        }
    }

    /// Whether reference `q` of template `t` names, by a path of names
    /// alone and read whole, a repeat (a structural sequence among them) or
    /// a collect: a collection whose count is a cell, or a capped list,
    /// which an operator listing its operands lists as the live entries of
    /// a capped list.
    fn live_collection(&self, t: TemplateId, q: RefId) -> bool {
        // The values a choice input that selects several has chosen likewise
        // (#3691), and a text's items, words or characters (#2988).
        if self.live_iterates(t, q)
            || self.rd.live_sequence(&self.ar, t, q).is_some()
            || self.rd.pieces_count(&self.ar, q).is_some()
            // A point's coordinates, as many as it has (`$P.xs`, #2989).
            || self.rd.names_live_coordinates(&self.ar, t, q)
            // A list input's entries, as many as were entered.
            || self.rd.names_list_input(&self.ar, t, q)
        {
            return true;
        }
        let plan = &self.ar.refs[q.index()];
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || !matches!(plan.steps.last(), Some(Step::Elem(_)))
        {
            return false;
        }
        let Some((rt, x)) = self.rd.read_target(&self.ar, t, q) else {
            return false;
        };
        let row = self.rd.referent_row(rt, x);
        // A capped list read whole lists its live entries likewise.
        matches!(row.body, Body::Repeat { .. } | Body::Collect { .. })
            || plan.prop.is_none() && row.component_type.live_len().is_some()
    }

    /// Whether reference `q` of template `t` names, by a path of names
    /// alone, the iterates of a `<functionIterates>` whose `numIterates`
    /// is not written as a number (its `iterates` or its
    /// `allIteratesWithInitial`): a collection whose count is a cell
    /// (CORE-REQUESTS row 176).
    pub(super) fn live_iterates(&self, t: TemplateId, q: RefId) -> bool {
        use crate::components::structure::function_iterates::{count_written, iterates_count};
        let plan = &self.ar.refs[q.index()];
        if !plan.entries.is_empty() || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return false;
        }
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return false;
        };
        let row = self.rd.referent_row(self.rd.template_up(t, plan.hops), x);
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
            .rd
            .dast
            .attr_peek(row.node, "numIterates")
            .and_then(|a| self.rd.attr_text(a));
        !count_written(written.as_deref())
    }

    /// Whether reference `q` of template `t` names a repeat or a collect
    /// whole ([`Self::live_collection`], not a capped list).
    pub(super) fn counted_collection(&self, t: TemplateId, q: RefId) -> bool {
        self.live_collection(t, q)
            && (self.rd.read_target(&self.ar, t, q)).is_some_and(|(rt, x)| {
                matches!(
                    self.rd.referent_row(rt, x).body,
                    Body::Repeat { .. } | Body::Collect { .. }
                )
            })
    }

    /// How many items the repeat reference `q` of template `t` names whole
    /// makes, where the DoenetML fixes it: a count written (`length="40"`),
    /// pieces written in `for`, or a `for` that names a list of as many
    /// entries as its record tells. A list that reads the repeat holds
    /// exactly those, none of them past its end. None for any other, and
    /// for more than an operator reads.
    pub(super) fn written_items(
        &self,
        t: TemplateId,
        q: RefId,
        visiting: &mut Vec<(TemplateId, ElemId)>,
        points: bool,
    ) -> Option<usize> {
        if !self.counted_collection(t, q) {
            return None;
        }
        let (rt, x) = self.rd.read_target(&self.ar, t, q)?;
        self.items_written(rt, x, visiting, points)
    }

    /// [`Self::written_items`] of repeat `x` of template `t`.
    fn items_written(
        &self,
        t: TemplateId,
        x: ElemId,
        visiting: &mut Vec<(TemplateId, ElemId)>,
        points: bool,
    ) -> Option<usize> {
        let (rt, x) = self.rd.linked_member(&self.ar, t, x);
        // One in error is the one blank (DIAGNOSTICS-2.5).
        if self.tables[rt.index()].is_box(x) {
            return Some(1);
        }
        let row = self.rd.own_row(rt, x);
        // A collect of values whose source alone says what it gathers:
        // one entry each, as many as it gathers.
        if let Body::Collect { component_type, .. } = row.body
            && !component_type.lists_entries()
            && component_type.live_len().is_none()
            && component_type
                .typing()
                .is_some_and(|k| k.kind == crate::components::types::TypeKind::Value)
        {
            let mut ar = self.ar.apart();
            return self
                .rd
                .gathered_count(&mut ar, rt, x)
                .filter(|&n| n < crate::limits::MAX_WIDE_VEC_IN);
        }
        if row.cloned
            || row.extend.is_some()
            || !matches!(row.body, Body::Repeat { .. })
            || !matches!(
                row.component_type.structure_kind(),
                Some(crate::components::StructureKind::Repeat { .. })
            )
        {
            return None;
        }
        let n = match self.rd.written_iterations(rt, x) {
            Some(n) => usize::try_from(n).ok(),
            // Asked through itself (`<list name="l">$r[2]</list>` in the
            // `for` of `r`), it tells nothing: a cycle, reported as one.
            None if self.counting.borrow().contains(&(rt, x)) => None,
            None => {
                self.counting.borrow_mut().push((rt, x));
                let n = self.entries_of_for(rt, x, visiting, points);
                self.counting.borrow_mut().pop();
                n
            }
        };
        n.filter(|&n| n < crate::limits::MAX_WIDE_VEC_IN)
    }

    /// How many entries the one value list that repeat `x` of template
    /// `t` names in its `for` has, when its record tells.
    fn entries_of_for(
        &self,
        t: TemplateId,
        x: ElemId,
        visiting: &mut Vec<(TemplateId, ElemId)>,
        points: bool,
    ) -> Option<usize> {
        let d = self.rd.dast;
        let row = self.rd.own_row(t, x);
        // One the compile makes itself writes no `for`.
        if row.node == NodeId::NONE || !tag_of(d, row).is_some_and(|tag| tag == "repeat") {
            return None;
        }
        let [m] = super::repeat_literal::refs_of_for(d, row.attr_node(d, "for"))?[..] else {
            return None;
        };
        // Planned apart: the repeat's own plan reads it, and reports it.
        let mut ar = self.ar.apart();
        let p = self.rd.plan_ref(&mut ar, t, row.name_scope, m).ok()?;
        let plan = &ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let (rt, l) = self.rd.read_target(&ar, t, p)?;
        self.rd.referent_row(rt, l).component_type.list_entry()?;
        self.list_len(rt, l, visiting, points)
    }

    /// Whether piece reference `q` of template `t` lists live entries: a
    /// repeat or a collect whose count is a cell, or (`lists`) a capped
    /// list with no count of its own (a selection of a known count has
    /// one, and splices as its entries).
    pub(super) fn live_piece(
        &self,
        t: TemplateId,
        q: RefId,
        visiting: &mut Vec<(TemplateId, ElemId)>,
        points: bool,
        lists: bool,
    ) -> bool {
        self.counted_collection(t, q) && self.written_items(t, q, visiting, points).is_none()
            || lists
                && self.live_collection(t, q)
                && !self.counted_collection(t, q)
                && matches!(self.splice_within(t, q, visiting, points), Splice::Value)
            || lists && self.live_in_cases(q)
    }

    /// Whether reference `q` names whole a list of a live length every
    /// branch of a choice declares (ADR 0143): as many as the shown one's.
    fn live_in_cases(&self, q: RefId) -> bool {
        let plan = &self.ar.refs[q.index()];
        plan.prop.is_none()
            && plan.entries.is_empty()
            && matches!(plan.steps.last(), Some(Step::Iface(cid, path))
            if !path.is_empty()
                && self.rd.choice(*cid).branches.iter().any(|&b| {
                    self.rd.iface_member(b, path).is_some_and(|x| {
                        self.rd.referent_row(b, x).component_type.live_len().is_some()
                    })
                }))
    }

    /// Whether reference `p` names whole a list of maths, not a sort of
    /// points.
    fn names_maths(&self, t: TemplateId, p: RefId) -> bool {
        self.rd.names_math_list(&self.ar, t, p)
            && !(self.rd.read_target(&self.ar, t, p))
                .is_some_and(|(rt, x)| self.rd.orders_only_points(rt, x))
    }

    /// How many entries value list `x` of template `t` has, when its
    /// record tells: one per piece of text, the entries each reference and
    /// element child among its children contributes, less as many as its
    /// list declares (`from_children`) and cut at its `maxNumber`; a bare
    /// copy's, its referent's. None for one in a loop
    /// of lists, or one whose children did not parse.
    pub(super) fn list_len(
        &self,
        t: TemplateId,
        x: ElemId,
        visiting: &mut Vec<(TemplateId, ElemId)>,
        points: bool,
    ) -> Option<usize> {
        // In a choice shown again (`<conditionalContent extend="$cc"/>`), as
        // many as the list it is made from.
        let (t, x) = self.rd.linked_member(&self.ar, t, x);
        if visiting.contains(&(t, x)) {
            return None;
        }
        // A list of a spreadsheet's places read as points: one each (#5253).
        if let Some(places) = self.rd.grid_point_list(t, x) {
            if self.rd.grid_line_length(t, x).is_some() {
                return None;
            }
            return Some(places.len());
        }
        // A clone in a copied container (a module copy's `$a.binary`) has
        // no record of its own: as many entries as its original.
        let row = self.rd.own_row(t, x);
        // So has a copy of a type that counts its own (a
        // `<selectFromSequence copy="$s" sort/>`) that writes nothing its
        // count reads: its record holds none of its referent's attributes
        // (#5392). A selection's or a sample's count reads only how many
        // it draws; a sequence's, every parameter.
        let bare_counted = row.component_type.def().static_count.is_some()
            && (row.node == NodeId::NONE || {
                let tag = row.component_type.tag();
                let draws = tag.starts_with("select") || tag.starts_with("sample");
                self.rd.dast.attrs(row.node).all(|a| {
                    let name = self.rd.dast.attr_name(a);
                    let counts = if draws {
                        &["numToSelect", "numSamples"][..]
                    } else {
                        &["from", "to", "step", "length", "exclude", "type"][..]
                    };
                    !counts.iter().any(|c| c.eq_ignore_ascii_case(name))
                })
            })
            // And one of positions counted by the target its referent
            // writes (`<indexOf extend="$i"/>`, #5358).
            || row.component_type.plays(Role::IndexPositions)
                && row.node != NodeId::NONE
                && row.extend.is_some()
                && self.rd.dast.attr_peek(row.node, "target").is_none();
        if (row.cloned && self.parsed.record_ref(t, x).is_none() || bare_counted)
            && let Some(q) = row.extend
        {
            visiting.push((t, x));
            let n = match self.splice_within(t, q, visiting, points) {
                Splice::Entries(n) => Some(n),
                // A list of a pick or a case, copied with it: the original
                // is that one, whether it shows or not.
                Splice::Value if self.ar.refs[q.index()].prop.is_none() => self
                    .fixed_target(t, q)
                    .filter(|at| !at.named && self.ar.refs[q.index()].entries.is_empty())
                    .and_then(|at| self.list_len(at.template, at.elem, visiting, points)),
                Splice::Value | Splice::Nothing => None,
            };
            visiting.pop();
            return n;
        }
        let record = self.parsed.record_ref(t, x)?;
        let el = self.rd.referent_row(t, x);
        // A sequence or a sampler counts its own (a copy's are its
        // referent's, merged into its record).
        if let Some(count) = el.component_type.def().static_count {
            return count(record);
        }
        // A list that lists the items of a collection among its operands
        // as entries of a capped list (ADR 0129, amended): no count the
        // record tells, so a reference to it is one value of its live
        // entries, as a selection's of a computed count is.
        if el.component_type.live_len().is_some() {
            // One whose `maxNumber` follows a value (list.max-number).
            if record.limit_is_live(el.component_type) {
                return None;
            }
            // One of a conditional alone, which may show nothing or lists of
            // other lengths (#4273).
            if let [ListPiece::Reference(q) | ListPiece::Element(q)] = record.list_pieces()
                && (self.shows_none_at_times(t, *q) || self.shows_live_list(t, *q))
            {
                return None;
            }
            let pieces = match el.component_type.def().counted_entries {
                Some(counted) => (counted.pieces)(record),
                None => record.list_pieces().to_vec(),
            };
            // A capped list among them counts only where it has no count
            // of its own (a selection of a known count has one).
            visiting.push((t, x));
            let live = pieces.iter().any(|piece| match piece {
                ListPiece::Reference(q) | ListPiece::Element(q) => {
                    self.live_piece(t, *q, visiting, points, true)
                        // The one an index names, as long as that one is.
                        || self
                            .names_indexed_list(t, *q)
                            .is_some_and(|ty| ty.live_len().is_some())
                }
                _ => false,
            });
            visiting.pop();
            // A module's attribute (ADR 0117, amended): each copy of the
            // module may give it as many entries as it writes, not its
            // default's, so it counts none the record tells either.
            if live || self.rd.declares_module_attr(&self.ar, t, x) {
                return None;
            }
        }
        visiting.push((t, x));
        // The items of a repeat whose count the DoenetML fixes, one entry
        // each in a list that lists them.
        let lists_items = el.component_type.live_len().is_some();
        let one = |q: RefId, visiting: &mut Vec<_>| {
            (lists_items.then(|| self.written_items(t, q, visiting, points)))
                .flatten()
                // The points an index names, as many whichever it is.
                .or_else(|| self.points_in_each(t, q, true))
                // And a shape's.
                .or_else(|| {
                    self.ar.refs[q.index()].prop?;
                    self.rd.array_items_of_plan(&self.ar, t, q).ok()?
                })
                .unwrap_or(1)
        };
        // A sequence counted from an attribute's entries (ADR 0078).
        if let Some(counted) = el.component_type.def().counted_entries {
            let mut n = 0;
            for piece in &(counted.pieces)(record) {
                n += match piece {
                    ListPiece::Text(_) | ListPiece::Math(_) => 1,
                    ListPiece::Reference(q) | ListPiece::Element(q) => {
                        match self.splice_within(t, *q, visiting, points) {
                            // The entries of a value not told to hold them
                            // (`$m.list`): no count.
                            Splice::Value if is_entries_list(self.ar.refs[q.index()].prop) => {
                                visiting.pop();
                                return None;
                            }
                            Splice::Value => one(*q, visiting),
                            Splice::Nothing => 1,
                            Splice::Entries(k) => k,
                        }
                    }
                };
            }
            visiting.pop();
            return (counted.count)(record, n);
        }
        let pieces = record.list_pieces();
        // Of a type some of whose children are no entries (a chart's title),
        // those that are.
        let kept: Vec<ListPiece>;
        let types = || {
            // Each its type, and whether it is hidden as written.
            let of = |piece: &ListPiece| match piece {
                ListPiece::Element(q) => match self.fixed_target(t, *q) {
                    Some(at) => {
                        let row = self.rd.referent_row(at.template, at.elem);
                        let hidden = row.node != NodeId::NONE
                            && self
                                .rd
                                .dast
                                .attr(row.node, "hide")
                                .and_then(|a| self.rd.attr_text(a))
                                .is_some_and(|text| {
                                    let text = text.trim();
                                    text.is_empty() || text.eq_ignore_ascii_case("true")
                                });
                        (Some(row.component_type), hidden)
                    }
                    None => (None, false),
                },
                _ => (None, false),
            };
            pieces.iter().map(of).collect::<Vec<_>>()
        };
        let pieces =
            match crate::components::values::chart::which_are_values(el.component_type, types) {
                None => pieces,
                Some(which) => {
                    kept = (pieces.iter().zip(which))
                        .filter(|&(_, is)| is)
                        .map(|(p, _)| p.clone())
                        .collect();
                    &kept[..]
                }
            };
        let n = match (pieces, el.extend) {
            // A copy with no children of its own has its referent's.
            ([], Some(q)) => match self.splice_within(t, q, visiting, points) {
                Splice::Entries(n) => Some(n),
                // A shape's points (`extend="$pg.vertices"`), as many as
                // its source counts.
                Splice::Value if points && el.component_type.lists_points() => {
                    self.rd.array_items_of_plan(&self.ar, t, q).ok()?
                }
                _ => None,
            },
            _ => {
                // What a list extends of a property comes before its own.
                let of_prop = (el.extend)
                    .filter(|q| {
                        self.ar.refs[q.index()].prop.is_some()
                            && el.component_type.lists_entries()
                            && self.rd.module_attr(&self.ar, t, x).is_none()
                    })
                    .map(ListPiece::Reference);
                let mut n = 0;
                for piece in of_prop.iter().chain(pieces) {
                    n += match piece {
                        ListPiece::Text(_) | ListPiece::Math(_) => 1,
                        // Iterations each holding a list, in a list made by
                        // extend: their entries (#3853).
                        ListPiece::Reference(q)
                            if self.rd.extends_as_content(t, x)
                                && let Some((_, k)) =
                                    self.iterations_len(t, *q, visiting, points) =>
                        {
                            k
                        }
                        ListPiece::Reference(q) | ListPiece::Element(q) => {
                            match self.splice_within(t, *q, visiting, points) {
                                // A list of points reads a collect as the
                                // points it gathers (#3847), and a repeat
                                // as its iterations': no count told here.
                                Splice::Value
                                    if points
                                        && el.component_type.lists_points()
                                        && self.counted_collection(t, *q) =>
                                {
                                    match self.rd.gathered_points(&self.ar, t, *q) {
                                        Some(k) => k,
                                        None => {
                                            visiting.pop();
                                            return None;
                                        }
                                    }
                                }
                                // A shape's points (`$pg.vertices`), as many
                                // as its source counts.
                                Splice::Value
                                    if points
                                        && el.component_type.lists_points()
                                        && let Ok(Some(k)) =
                                            self.rd.array_items_of_plan(&self.ar, t, *q) =>
                                {
                                    k
                                }
                                // A group that holds nothing is no item
                                // (LISTS-2.4).
                                Splice::Value if self.empty_group(t, *q) => 0,
                                Splice::Value => one(*q, visiting),
                                Splice::Nothing => 1,
                                Splice::Entries(k) => k,
                            }
                        }
                    };
                }
                let less = el.component_type.list_from_children().unwrap_or(0);
                // An extend of a list has its referent's entries before its
                // own (REFERENCES-1.6), a property's counted above; one a
                // module's attribute gives has its own alone (ADR 0117,
                // #4206).
                // A matrix's row or column a copy writes entries in has
                // those alone (COPIES-1.10, #4966).
                let replaces =
                    el.copy.unlinked() && el.component_type.def().flags.copy_replaces_entries;
                match el.extend {
                    Some(q)
                        if self.ar.refs[q.index()].prop.is_none()
                            && !replaces
                            && self.rd.module_attr(&self.ar, t, x).is_none() =>
                    {
                        match self.splice_within(t, q, visiting, points) {
                            Splice::Entries(k) => Some(k + n.saturating_sub(usize::from(less))),
                            _ => None,
                        }
                    }
                    _ => Some(n.saturating_sub(usize::from(less))),
                }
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

    /// An operator's operands `pieces`: references written side by side are
    /// one, their product, as in a list (LISTS-1.6, #5686, #5718), where
    /// each is a number or a math; of other values (points, texts,
    /// booleans) each is its own.
    pub(super) fn split_joined(&self, t: TemplateId, pieces: Vec<ListPiece>) -> Vec<ListPiece> {
        let mut out = Vec::with_capacity(pieces.len());
        for piece in pieces {
            let ListPiece::Math(frags) = &piece else {
                out.push(piece);
                continue;
            };
            let refs: Option<Vec<RefId>> = frags
                .iter()
                .map(|f| match f {
                    PieceFrag::Ref(p) => Some(*p),
                    PieceFrag::Text(_) => None,
                })
                .collect();
            let numeric = |&p: &RefId| {
                matches!(
                    self.rd.ref_value_kind(&self.ar, t, p),
                    Some(ValueKind::Number | ValueKind::Math)
                )
            };
            match refs {
                Some(refs) if refs.len() > 1 && !refs.iter().all(numeric) => {
                    out.extend(refs.into_iter().map(ListPiece::Reference))
                }
                _ => out.push(piece),
            }
        }
        out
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
        // Whether `e` converts its entries to a value type (LISTS-2.8): a
        // typed list, where a group of several cannot be one entry.
        // The list a `<list type=…>` makes, not an operator that lists its
        // results (a `<tally>`, a `<cumulativeSum>`).
        let own = self.rd.own_row(t, e).component_type;
        let pieces = match own.joins_references() {
            true => self.split_joined(t, pieces),
            false => pieces,
        };
        // A capped typed list over a collection whose count is a cell
        // converts as its type does (ADR 0129, amended).
        let capped = own.live_len().is_some();
        let converts = match own.type_decl() {
            TypeDecl::ListOf(entry) => {
                let typed = crate::components::values::list::of_entry(entry);
                typed == Some(own)
                    || typed.and_then(crate::components::values::list::capped_of) == Some(own)
            }
            _ => false,
        };
        // A list of components, a `<sort>` or a `<shuffle>` of them, typed
        // by what is written in it (LISTS-2.5): a group holding a list is
        // an error there too (LISTS-2.11).
        let lists = converts || own.type_decl() == TypeDecl::ByElement;
        // A repeat or a collect beside other items of a typed list: as many
        // entries as it makes, known only when built, among entries the
        // list fixes (#4176). Refused, not read as one entry.
        let mut pieces = pieces;
        // Where values are computed over, a group holding one reference to a
        // list is that list, as a group with the list written in it is
        // (LISTS-2.4, LISTS-1.7, #5355).
        if !lists {
            for piece in pieces.iter_mut() {
                if let ListPiece::Reference(p) | ListPiece::Element(p) = *piece
                    && let Some(q) = self.list_a_group_names(t, p)
                {
                    *piece = ListPiece::Reference(q);
                }
            }
        }
        for piece in pieces.iter() {
            if let ListPiece::Reference(p) | ListPiece::Element(p) = *piece
                && self.picks_none_at_times(t, p)
            {
                return Err(Error::Unsupported(
                    "an item that is a <select> of an <option> holding a <conditionalContent> that may show nothing: give that an <else>"
                        .into(),
                ));
            }
        }
        // The texts or booleans a repeat shows are read one an iteration,
        // where one that shows nothing would be a blank item (#5955).
        use crate::components::EntryKind;
        if converts && matches!(own.list_entry(), Some(EntryKind::Text | EntryKind::Boolean)) {
            for piece in pieces.iter() {
                if let ListPiece::Reference(p) | ListPiece::Element(p) = *piece
                    && self.ar.refs[p.index()].prop.is_none()
                    && let Some((rt, x)) = self.rd.read_target(&self.ar, t, p)
                    && self.rd.iterations_may_show_none(rt, x)
                {
                    return Err(Error::Unsupported(
                        "a list of the texts or booleans of a repeat whose iterations hold a <conditionalContent> that may show nothing: give that an <else>"
                            .into(),
                    ));
                }
            }
        }
        // A conditional or a pick that shows a repeat or a collect is a list
        // whose count only its case tells (LISTS-2.5): refused at the
        // reference, which is one blank.
        for piece in pieces.iter_mut() {
            if let ListPiece::Reference(p) = *piece
                && self.rd.collection_in_a_choice(&self.ar, t, p)
            {
                let plan = &self.ar.refs[p.index()];
                let (node, shown) = (plan.node, display_of(self.rd.dast, plan));
                if node != NodeId::NONE {
                    let error = Error::Unsupported(format!(
                        "`${shown}`, a choice that shows a <repeat> or a <collect>, among items: write the choice inside the <repeat>, or a <list> in each case"
                    ));
                    self.ar.error_at(node, &error);
                }
                *piece = ListPiece::Reference(self.nothing_ref(p));
            }
        }
        for piece in pieces.iter_mut() {
            // A group of one conditional is it, and nothing while it shows
            // nothing (LISTS-2.4, #4457).
            if let ListPiece::Reference(p) | ListPiece::Element(p) = piece
                && let Some(q) = self.conditional_in_groups(t, *p)
            {
                *p = q;
            }
            // A group of one reference is the value it names (LISTS-2.4).
            if let ListPiece::Reference(p) | ListPiece::Element(p) = *piece
                && (converts || !lists)
                && let Some(q) = self.value_in_groups(t, p)
            {
                *piece = ListPiece::Reference(q);
            }
            if let ListPiece::Reference(p) | ListPiece::Element(p) = *piece {
                if matches!(piece, ListPiece::Reference(_)) {
                    self.rd.name_chosen(&mut self.ar, t, p);
                    self.name_held_collection(t, p);
                }
                let shown = self
                    .shown_item(t, p)
                    .or_else(|| capped.then(|| self.picked_list(t, p)).flatten());
                if let Some(q) = shown {
                    *piece = ListPiece::Reference(q);
                } else if let Some(q) = self.blank_valueless(t, e, piece, p) {
                    *piece = ListPiece::Reference(q);
                } else if let Some(q) = self.blank_point_among_numbers(t, e, piece, p) {
                    *piece = ListPiece::Reference(q);
                } else {
                    self.read_shown_equation(t, e, p);
                }
            }
        }
        if converts && !capped && pieces.len() > 1 {
            // A reference to a collect of texts or booleans, which are
            // read as entries only as a capped list's last (#3847): its
            // values are no list of maths to read in one. An error at the
            // reference, which is one blank entry; not the list's, which a
            // paragraph's text reads (a box would box it too).
            for piece in pieces.iter_mut() {
                if let ListPiece::Reference(p) = *piece {
                    let plan = &self.ar.refs[p.index()];
                    if plan.prop.is_none()
                        && plan.entries.is_empty()
                        && plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
                        && let Some(&Step::Elem(x)) = plan.steps.last()
                        && let Body::Collect { component_type, .. } = self
                            .rd
                            .referent_row(self.rd.template_up(t, plan.hops), x)
                            .body
                        && matches!(
                            PropType::Is(component_type).value_kind(),
                            Some(ValueKind::Text | ValueKind::Boolean)
                        )
                    {
                        let node = plan.node;
                        let error = Error::Unsupported(format!(
                            "a collect of <{}>s before other items of a list: write it last in the list",
                            component_type.tag()
                        ));
                        if node != NodeId::NONE {
                            self.ar.error_at(node, &error);
                        }
                        *piece = ListPiece::Reference(self.nothing_ref(p));
                    }
                }
            }
            for piece in &pieces {
                if let ListPiece::Element(p) = piece {
                    let plan = &self.ar.refs[p.index()];
                    if let Some(&Step::Elem(x)) = plan.steps.last() {
                        let rt = self.rd.template_up(t, plan.hops);
                        let row = self.rd.referent_row(rt, x);
                        // A list written as a whole, over a value of its
                        // own, is one list its writes count (ACTIONS-1.4).
                        let over_value = row.component_type.is_over_value()
                            || row.component_type.plays(Role::WrittenTexts)
                            || row.component_type.plays(Role::WrittenBooleans);
                        if matches!(row.body, Body::Repeat { .. } | Body::Collect { .. })
                            && !over_value
                        {
                            return Err(Error::Unsupported(format!(
                                "a <{}> beside other items of a typed <list>: write it alone in the list",
                                self.rd.dast.str(row.node)
                            )));
                        }
                    }
                }
            }
        }
        for (k, piece) in pieces.into_iter().enumerate() {
            let piece_kind = match &piece {
                ListPiece::Element(p) => ListPiece::Element(*p),
                _ => ListPiece::Text(String::new()),
            };
            match piece {
                ListPiece::Text(text) => entries.push(ListEntry::Text(k as u32, text)),
                // One cut out of brackets that don't match is a blank, as
                // one of text alone is (LISTS-1.6, #4389).
                piece @ ListPiece::Math(_) if piece.cut_out_of_brackets() => {
                    entries.push(ListEntry::Text(k as u32, "\u{ff3f}".into()));
                }
                ListPiece::Math(frags) => {
                    entries.push(ListEntry::Math(self.piece_math(t, e, &frags)?))
                }
                // An input written as an item stands for a value, which it
                // isn't: an error at the input, which shows the blank
                // (REFERENCES-1.11), as written alone or as a group's one
                // component.
                ListPiece::Element(p) if let Some(input) = self.written_input(t, p) => {
                    self.input_as_item(t, e, input);
                    entries.push(ListEntry::Ref(self.nothing_ref(p)));
                }
                // A repeat whose iterations are each an input likewise: one
                // error, at the input as written, and a blank for each
                // iteration, or one where only the run knows how many.
                ListPiece::Element(p) if let Some(input) = self.repeated_input(t, p) => {
                    // A copy of one has its error at the copy (#5340).
                    let plan = &self.ar.refs[p.index()];
                    let at = self.rd.template_up(t, plan.hops);
                    let copy = matches!(plan.steps.last(), Some(&Step::Elem(x))
                        if self.tables[at.index()].is_box(x));
                    if !copy {
                        self.input_as_item(t, e, input);
                    }
                    let n = self
                        .written_items(t, p, &mut Vec::new(), false)
                        .unwrap_or(1);
                    let blank = self.nothing_ref(p);
                    entries.extend((0..n).map(|_| ListEntry::Ref(blank)));
                }
                ListPiece::Reference(p) | ListPiece::Element(p) => match self.group_item(t, p) {
                    // A group of one is its component (ADR 0076 §5): the
                    // entry reads it, as written where it is.
                    Some(GroupItem::One(path)) => {
                        let mut q = self.ar.refs[p.index()].clone();
                        let rt = self.rd.template_up(t, q.hops);
                        if let (ListPiece::Element(_), Some(&last)) = (&piece_kind, path.last()) {
                            q.node = self.rd.referent_row(rt, last).node;
                        }
                        q.steps.extend(path.into_iter().map(Step::Elem));
                        let q = self.ar.push_ref(q);
                        self.push_spliced(t, e, q, &mut entries)?;
                    }
                    // A group of a list, or of several where the entries
                    // are values, is not one value: an error at the item,
                    // which shows the blank (LISTS-2.11, DIAGNOSTICS-2.5).
                    // Elsewhere a group of several is one component.
                    Some(GroupItem::Several { collection })
                        if (collection && lists) || converts =>
                    {
                        // Marked at the item as written: the `<group>`
                        // itself, or the reference to it.
                        let plan = &self.ar.refs[p.index()];
                        let node = match (&piece_kind, plan.steps.last()) {
                            (ListPiece::Element(_), Some(&Step::Elem(x))) => {
                                let rt = self.rd.template_up(t, plan.hops);
                                self.rd.referent_row(rt, x).node
                            }
                            _ => plan.node,
                        };
                        let error = match plan.steps.last() {
                            Some(Step::Iter(_)) => Error::IterationOfSeveral,
                            _ => Error::ListOfLists,
                        };
                        if node != NodeId::NONE {
                            self.ar.error_at(node, &error);
                        }
                        entries.push(ListEntry::Ref(self.nothing_ref(p)));
                    }
                    // A group whose one reference names a repeat or a
                    // collect is a list (LISTS-2.11): an error at the
                    // group, which shows the blank.
                    None if self.group_names_collection(t, p) => {
                        let plan = &self.ar.refs[p.index()];
                        let node = match (&piece_kind, plan.steps.last()) {
                            (ListPiece::Element(_), Some(&Step::Elem(x))) => {
                                let rt = self.rd.template_up(t, plan.hops);
                                self.rd.referent_row(rt, x).node
                            }
                            _ => plan.node,
                        };
                        if node != NodeId::NONE {
                            self.ar.error_at(node, &Error::ListOfLists);
                        }
                        entries.push(ListEntry::Ref(self.nothing_ref(p)));
                    }
                    // A group that holds nothing is no item (LISTS-2.4).
                    None if converts && self.empty_group(t, p) => {}
                    // A conditional a case of which holds several values
                    // likewise (LISTS-2.4).
                    None if converts && self.case_of_several(t, p) => {
                        let plan = &self.ar.refs[p.index()];
                        let node = match (&piece_kind, plan.steps.last()) {
                            (ListPiece::Element(_), Some(&Step::Elem(x))) => {
                                let rt = self.rd.template_up(t, plan.hops);
                                self.rd.referent_row(rt, x).node
                            }
                            _ => plan.node,
                        };
                        if node != NodeId::NONE {
                            self.ar.error_at(node, &Error::CaseOfSeveral);
                        }
                        entries.push(ListEntry::Ref(self.nothing_ref(p)));
                    }
                    // A list made by extend or copy from iterations the
                    // DoenetML counts, each holding a list of a count it
                    // fixes: their entries, as `$r[1] $r[2]` reads them
                    // (LISTS-2.5, #3853). Written in a list, it is a list
                    // of lists (LISTS-2.11).
                    None if self.rd.extends_as_content(t, e)
                        && let Some(each) = self.spliced_iterations(t, p) =>
                    {
                        for q in each {
                            self.push_spliced(t, e, q, &mut entries)?;
                        }
                    }
                    // A reference to a repeat whose iterations each hold a
                    // collection would make its items lists: an error at
                    // the reference, which shows the blank (LISTS-2.11).
                    // So would a collect of lists. A chart's items may be
                    // lists, its series (DIAGNOSTICS-2.1).
                    None if !crate::components::values::chart::items_may_be_lists(
                        self.rd.own_row(t, e).component_type,
                    ) && let Some(error) = self.list_of_lists(t, p) =>
                    {
                        let plan = &self.ar.refs[p.index()];
                        let node = match (&piece_kind, plan.steps.last()) {
                            (ListPiece::Element(_), Some(&Step::Elem(x))) => {
                                let rt = self.rd.template_up(t, plan.hops);
                                self.rd.referent_row(rt, x).node
                            }
                            _ => plan.node,
                        };
                        if node != NodeId::NONE {
                            self.ar.error_at(node, &error);
                        }
                        entries.push(ListEntry::Ref(self.nothing_ref(p)));
                    }
                    // A repeat whose iterations each hold text beside a
                    // reference (`$v^2` with no tag around it) likewise:
                    // the text would be left out.
                    None if converts && self.repeats_with_text(t, p) => {
                        let plan = &self.ar.refs[p.index()];
                        let node = match (&piece_kind, plan.steps.last()) {
                            (ListPiece::Element(_), Some(&Step::Elem(x))) => {
                                let rt = self.rd.template_up(t, plan.hops);
                                self.rd.referent_row(rt, x).node
                            }
                            _ => plan.node,
                        };
                        if node != NodeId::NONE {
                            self.ar.error_at(node, &Error::Unsupported("a repeat in a list of values, each of its iterations a component and text beside it: write one of them, or each in a tag".into()));
                        }
                        entries.push(ListEntry::Ref(self.nothing_ref(p)));
                    }
                    // A select of several whose picks hold lists likewise:
                    // one error and one blank, at the first.
                    None if let Some(first) = self.pick_of_a_collection(t, p) => {
                        if first {
                            let plan = &self.ar.refs[p.index()];
                            let mut whole = plan.clone();
                            whole.steps.pop();
                            if whole.node != NodeId::NONE {
                                let shown = format!("`${}`", display_of(self.rd.dast, &whole));
                                self.ar.error_at(whole.node, &Error::SelectOfLists(shown));
                            } else if let Some(&Step::Elem(x)) = whole.steps.last() {
                                // One written in the list: marked at it.
                                let rt = self.rd.template_up(t, whole.hops);
                                let node = self.rd.referent_row(rt, x).node;
                                if node != NodeId::NONE {
                                    self.ar.error_at(node, &Error::ListOfLists);
                                }
                            }
                            entries.push(ListEntry::Ref(self.nothing_ref(p)));
                        }
                    }
                    Some(GroupItem::Several { .. }) | None => {
                        self.push_spliced(t, e, p, &mut entries)?;
                    }
                },
            }
        }
        entries.truncate(cut_at(entries.len(), max));
        Ok(entries)
    }

    /// Whether reference `p` of template `t` names bare a `<group>` that
    /// holds nothing.
    fn empty_group(&self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || !matches!(plan.steps.last(), Some(Step::Elem(_)))
        {
            return false;
        }
        let Some((rt, x)) = self.rd.read_target(&self.ar, t, p) else {
            return false;
        };
        let row = self.rd.referent_row(rt, x);
        row.component_type.tag() == "group"
            && matches!(row.body, Body::Plain)
            && row.children.iter().all(|c| match c {
                Child::Text(id) => self.rd.dast.strings.get(*id).trim().is_empty(),
                _ => false,
            })
    }

    /// Whether reference `p` of template `t` names bare a conditional a case
    /// of which holds several components, or text a list would split.
    fn case_of_several(&self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || !matches!(plan.steps.last(), Some(&Step::Elem(_)))
        {
            return false;
        }
        let Some((rt, x)) = self.choice_named(t, p) else {
            return false;
        };
        let Body::Choice(cid) = self.rd.referent_row(rt, x).body else {
            return false;
        };
        let def = self.rd.choice(cid);
        def.reactive && def.branches.iter().any(|&b| self.rd.values_held(b) > 1)
    }

    /// What the one reference in the group reference `p` names reads, where
    /// that is one value, or the one component of the iteration it names, as read from `t` by the group's own name.
    fn value_in_groups(&mut self, t: TemplateId, p: RefId) -> Option<RefId> {
        let held = self.rd.through_groups_of_one(&mut self.ar, t, p).ok()?;
        // Of a group written with one component, only a select's pick: any
        // other is the group's item (`GroupItem::One`).
        let pick = (held != p).then(|| self.rd.pick_of(&mut self.ar, t, held));
        let q = match pick.flatten() {
            Some(pick) => pick,
            None => self.rd.through_groups_of_a_ref(&mut self.ar, t, p).ok()?,
        };
        let q = Some(q).filter(|&q| q != p);
        // (A plan not taken stays: truncating here would clear what
        // planning has walked.)
        let q = q.filter(|&q| {
            matches!(
                self.rd.ref_value_kind(&self.ar, t, q),
                Some(ValueKind::Math | ValueKind::Number | ValueKind::Text | ValueKind::Boolean)
            ) && !self.rd.names_a_list_value(&self.ar, t, q)
        })?;
        let of = &self.ar.refs[p.index()];
        let (node, display) = (of.node, of.display.clone());
        let mut plan = self.ar.refs[q.index()].clone();
        (plan.node, plan.display) = (node, display);
        Some(self.ar.push_ref(plan))
    }

    /// Whether element reference `p` names a `<group>` whose one child is a
    /// reference to a repeat or a collect (`<group>$r</group>`).
    fn group_names_collection(&mut self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        if !matches!(plan.steps.last(), Some(Step::Elem(_))) {
            return false;
        }
        let Some((rt, x)) = self.rd.read_target(&self.ar, t, p) else {
            return false;
        };
        let el = self.rd.referent_row(rt, x);
        if el.component_type.type_decl() != TypeDecl::ByElement
            || el.component_type.structure_kind().is_none()
            || !matches!(el.body, Body::Plain)
        {
            return false;
        }
        let mut kids = el.children.iter().filter(|c| match c {
            Child::Text(id) => !self.rd.dast.strings.get(*id).trim().is_empty(),
            _ => true,
        });
        let (Some(&Child::Macro(id)), None) = (kids.next(), kids.next()) else {
            return false;
        };
        let node = self.rd.ref_children(rt)[id.index()].node;
        let Ok(at) = self.rd.plan_ref(&mut self.ar, rt, x, node) else {
            return false;
        };
        let q = &self.ar.refs[at.index()];
        if q.prop.is_some() || !q.entries.is_empty() {
            return false;
        }
        if !matches!(q.steps.last(), Some(Step::Elem(_))) {
            return false;
        }
        let Some((qt, y)) = self.rd.read_target(&self.ar, rt, at) else {
            return false;
        };
        // A selection of one is its value, no list (CHOICES-1.8).
        self.is_collection(self.rd.referent_row(qt, y))
            && !self.rd.makes_one_value(&self.ar, qt, y, 0)
    }

    /// A reference like `p` that names nothing: one blank entry (ADR 0046).
    pub(super) fn nothing_ref(&mut self, p: RefId) -> RefId {
        let mut q = self.ar.refs[p.index()].clone();
        q.steps = vec![Step::Nothing];
        q.prop = None;
        q.entries.clear();
        self.ar.push_ref(q)
    }

    /// The node and tag of the input written element reference `p` names,
    /// alone or as a written group's one component.
    fn written_input(&self, t: TemplateId, p: RefId) -> Option<(NodeId, &'static str)> {
        let plan = &self.ar.refs[p.index()];
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return None;
        };
        self.input_at(self.rd.template_up(t, plan.hops), x)
    }

    /// The node and tag of the input that is all each iteration holds of
    /// the written repeat that element reference `p` names.
    fn repeated_input(&self, t: TemplateId, p: RefId) -> Option<(NodeId, &'static str)> {
        let plan = &self.ar.refs[p.index()];
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return None;
        };
        let row = self.rd.referent_row(self.rd.template_up(t, plan.hops), x);
        // An input's cells are no items (a `<matrixInput>`).
        let Body::Repeat { template } = row.body else {
            return None;
        };
        if row.component_type.is_input() {
            return None;
        }
        self.input_at(template, self.rd.one_elem(template)?)
    }

    /// The node and tag of element `x` of template `t`, or of a group's one
    /// component, when it is an input the author wrote.
    fn input_at(&self, t: TemplateId, x: ElemId) -> Option<(NodeId, &'static str)> {
        let mut el = self.rd.referent_row(t, x);
        if let Some(GroupItem::One(path)) = self.group_holds(t, el) {
            el = self.rd.referent_row(t, *path.last()?);
        }
        (el.component_type.is_input() && el.node != NodeId::NONE)
            .then(|| (el.node, el.component_type.tag()))
    }

    /// The error of `input`, its node and tag, written as an item of `e`.
    fn input_as_item(&mut self, t: TemplateId, e: ElemId, input: (NodeId, &'static str)) {
        let (node, tag) = input;
        // The tag as written, not the typed list it settles as.
        let row = self.rd.own_row(t, e);
        let own = match row.node {
            NodeId::NONE => row.component_type.tag().to_string(),
            n => crate::compile::stages::lint::tag_written(self.rd.dast, n),
        };
        self.ar.error_at(
            node,
            &Error::InputNotShown {
                input: tag.into(),
                tag: own,
            },
        );
    }

    /// The entries reference `p` among list `e`'s children contributes,
    /// pushed onto `entries`: a static sequence's spliced, else one.
    fn push_spliced(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
        entries: &mut Vec<ListEntry>,
    ) -> Result<()> {
        // One whose branches' lists differ in length would change how many
        // entries the list has: refused where it is, not read as one entry.
        let points = self.rd.own_row(t, e).component_type.lists_points();
        let uneven = self.choice_entries(t, p, &mut Vec::new(), points) == ChoiceItem::Uneven;
        // Each of a live length: as many as the shown one's (ADR 0143).
        if uneven && let Some(all) = self.lists_shown(p) {
            if all {
                entries.push(ListEntry::Ref(p));
                return Ok(());
            }
            return Err(self.need_live_lists(
                t,
                p,
                Error::Unsupported(
                    "an item of a list that is a choice whose branches hold lists of different lengths"
                        .into(),
                ),
            ));
        }
        if uneven {
            let node = match self.choice_named(t, p) {
                _ if self.ar.refs[p.index()].node != NodeId::NONE => self.ar.refs[p.index()].node,
                Some((rt, x)) => self.rd.referent_row(rt, x).node,
                None => NodeId::NONE,
            };
            if node != NodeId::NONE {
                self.ar.error_at(
                    node,
                    &Error::Unsupported(
                        "an item of a list that is a choice whose branches hold lists of different lengths"
                            .into(),
                    ),
                );
            }
            entries.push(ListEntry::Ref(self.nothing_ref(p)));
            return Ok(());
        }
        match self.splice(t, e, p) {
            // Past the end, the reference reads the missing value: a
            // blank entry (ADR 0046).
            Splice::Value | Splice::Nothing => entries.push(ListEntry::Ref(p)),
            Splice::Entries(n) => {
                // More than an element has ports for: lists of lists that
                // double are not spelled out.
                let total = entries.len() + n;
                if total > usize::from(u16::MAX) {
                    return Err(Error::TooLarge(format!(
                        "this <{}> lists {total} items, more than one element reads; list fewer",
                        self.rd.own_row(t, e).planned_as.tag(),
                    )));
                }
                for k in 1..=n {
                    entries.push(ListEntry::Ref(self.entry_ref(t, p, k)));
                }
            }
        }
        Ok(())
    }

    /// The lists the branches of a choice hold or declare that interface
    /// reference `p` names whole (`$cc.x`), where each has one: each its
    /// branch and element.
    pub(super) fn lists_declared(&self, p: RefId) -> Option<Vec<(TemplateId, ElemId)>> {
        let plan = &self.ar.refs[p.index()];
        let Some(Step::Iface(cid, path)) = plan.steps.last() else {
            return None;
        };
        if path.is_empty() {
            return self.lists_in_cases(p);
        }
        if plan.prop.is_some() || !plan.entries.is_empty() || plan.then.is_some() {
            return None;
        }
        (self.rd.choice(*cid).branches.iter())
            .map(|&b| {
                let NameHit::One(x) = self.rd.iface_hit(b, path) else {
                    return None;
                };
                let ty = self.rd.referent_row(b, x).component_type;
                (is_value_list(ty, false) || ty.lists_points()).then_some((b, x))
            })
            .collect()
    }

    /// The lists the cases of the conditional hold whose interface reference
    /// `p` reads whole ([`Self::shown_item`]), where each holds one: each its
    /// branch and element.
    pub(super) fn lists_in_cases(&self, p: RefId) -> Option<Vec<(TemplateId, ElemId)>> {
        let plan = &self.ar.refs[p.index()];
        let Some(Step::Iface(cid, path)) = plan.steps.last() else {
            return None;
        };
        if !path.is_empty() || plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        (self.rd.choice(*cid).branches.iter())
            .map(|&b| {
                let x = self.rd.one_elem(b)?;
                is_value_list(self.rd.referent_row(b, x).component_type, false).then_some((b, x))
            })
            .collect()
    }

    /// Whether each of [`Self::lists_in_cases`] has a live length; None where
    /// `p` reads no such.
    fn lists_shown(&self, p: RefId) -> Option<bool> {
        Some(self.lists_in_cases(p)?.into_iter().all(|(b, x)| {
            self.rd
                .referent_row(b, x)
                .component_type
                .live_len()
                .is_some()
        }))
    }

    /// Whether reference `p`, planned from template `t`, names a `<group>`
    /// holding several components (no list), or one with no value.
    pub(super) fn names_group_kept(&self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return false;
        }
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return false;
        };
        let rt = self.rd.template_up(t, plan.hops);
        match self.group_holds(rt, self.rd.referent_row(rt, x)) {
            Some(GroupItem::Several { collection }) => !collection,
            Some(GroupItem::One(_)) => self.rd.kept_whole(rt, x),
            None => false,
        }
    }

    /// How many components the `<group>` of several that reference `p`
    /// names, or that each iteration of the repeat it names is, holds, and
    /// the tag of the first; None for anything else.
    pub(super) fn held_by_group(&self, t: TemplateId, p: RefId) -> Option<(usize, String)> {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return None;
        }
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return None;
        };
        let (mut rt, mut x) = (self.rd.template_up(t, plan.hops), x);
        if let Body::Repeat { template } = self.rd.referent_row(rt, x).body {
            (rt, x) = (template, self.rd.one_elem(template)?);
        }
        if !matches!(
            self.group_holds(rt, self.rd.referent_row(rt, x)),
            Some(GroupItem::Several { collection: false })
        ) {
            return None;
        }
        let held = self.rd.group_components(rt, x)?;
        let first = match held[0] {
            Child::Elem(y) => self.rd.written_tag(rt, *y),
            _ => "number".to_string(),
        };
        Some((held.len(), first))
    }

    /// Whether reference `p` names, by its path alone, a repeat whose
    /// iterations each hold a component and text beside it.
    pub(super) fn repeats_with_text(&self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return false;
        }
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return false;
        };
        let row = self.rd.referent_row(self.rd.template_up(t, plan.hops), x);
        let Body::Repeat { template } = row.body else {
            return false;
        };
        !row.component_type.is_input() && self.rd.holds_text_beside(template)
    }

    /// The list, the repeat, the collect, or the text or boolean, that reference `p`, planned from
    /// template `t`, names through a group holding one reference to it and
    /// nothing else, as deep as such groups go (LISTS-2.4, #5355): as
    /// written in the group. None for any other reference.
    pub(super) fn list_a_group_names(&mut self, t: TemplateId, p: RefId) -> Option<RefId> {
        let q = (self.rd)
            .through_groups_of_a_ref(&mut self.ar, t, p)
            .ok()
            .filter(|q| *q != p)?;
        let (rd, ar) = (&self.rd, &self.ar);
        (rd.names_a_list_value(ar, t, q)
            || matches!(
                rd.ref_value_kind(ar, t, q),
                Some(ValueKind::Text | ValueKind::Boolean)
            )
            || rd.names_iterations(ar, t, q, false)
            || rd.names_a_collect(ar, t, q))
        .then_some(q)
    }

    /// What the `<group>` reference `p`, planned from template `t`, names
    /// holds, when it names a group by its path alone (ADR 0076 §5,
    /// LISTS-2.11): `None` for anything else.
    fn group_item(&self, t: TemplateId, p: RefId) -> Option<GroupItem> {
        let plan = &self.ar.refs[p.index()];
        // One iteration of a repeat whose iterations each hold several
        // components (`$r[2]`) is as a group of them (LISTS-2.4, #4586).
        if plan.prop.is_none()
            && plan.entries.is_empty()
            && let [names @ .., Step::Iter(_)] = &plan.steps[..]
            && let Some((rt, x)) = self.rd.target_of_steps(t, plan.hops, names)
            && let Body::Repeat { template } = self.rd.referent_row(rt, x).body
        {
            let shown = self.rd.values_held(template);
            return (shown > 1).then_some(GroupItem::Several { collection: false });
        }
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || !matches!(plan.steps.last(), Some(Step::Elem(_)))
        {
            return None;
        }
        let (rt, x) = self.rd.read_target(&self.ar, t, p)?;
        let el = self.rd.referent_row(rt, x);
        // A list of components holding a group of several is a list of
        // lists where values are read (LISTS-2.11).
        if el.component_type.plays(Role::ItemList)
            && el.children.iter().any(|c| match c {
                Child::Elem(y) => matches!(
                    self.group_holds(rt, self.rd.referent_row(rt, *y)),
                    Some(GroupItem::Several { .. })
                ),
                _ => false,
            })
        {
            // An error where entries are values; a list of components, a
            // shuffle or a sort keeps the group whole.
            return Some(GroupItem::Several { collection: false });
        }
        self.group_holds(rt, el)
    }

    /// What group `el` of template `t` holds, or `None` when `el` is no
    /// group or holds nothing but text.
    fn group_holds(&self, t: TemplateId, el: &Elem) -> Option<GroupItem> {
        let ty = el.component_type;
        if ty.type_decl() != TypeDecl::ByElement
            || ty.structure_kind().is_none()
            || !matches!(el.body, Body::Plain)
        {
            return None;
        }
        // Text that is not blank is one of what the group holds: with a
        // component beside it, the group holds several.
        let mut comps = self.rd.components(t, &el.children);
        match (comps.next(), comps.next()) {
            (None, _) => None,
            (Some(Child::Elem(y)), None) => {
                let child = self.rd.referent_row(t, *y);
                // A selection of one is its value (CHOICES-1.8).
                if self.is_collection(child) && !self.rd.makes_one_value(&self.ar, t, *y, 0) {
                    return Some(GroupItem::Several { collection: true });
                }
                Some(match self.group_holds(t, child) {
                    Some(GroupItem::One(mut path)) => {
                        path.insert(0, *y);
                        GroupItem::One(path)
                    }
                    Some(several) => several,
                    None => GroupItem::One(vec![*y]),
                })
            }
            // Text that would split into several pieces is a list
            // (LISTS-2.11): `<group>a, b, c</group>`.
            (Some(Child::Text(id)), None)
                if crate::components::values::list::split_pieces(self.rd.dast.strings.get(*id))
                    .iter()
                    .filter(|p| !p.trim().is_empty())
                    .count()
                    > 1 =>
            {
                Some(GroupItem::Several { collection: true })
            }
            // One `$ref` child: what it names is decided when it resolves.
            (Some(Child::Macro(_) | Child::Text(_)), None) => None,
            (Some(_), Some(_)) => {
                let collection = el.children.iter().any(|c| match c {
                    Child::Elem(y) => self.is_collection(self.rd.referent_row(t, *y)),
                    _ => false,
                });
                Some(GroupItem::Several { collection })
            }
        }
    }

    /// Whether reference `p`, planned from template `t`, is one of the
    /// picks a select named whole gives a list (`select_picks`), and it is
    /// a collection: Some, whether it is the first (LISTS-2.11).
    fn pick_of_a_collection(&self, t: TemplateId, p: RefId) -> Option<bool> {
        let plan = &self.ar.refs[p.index()];
        let [
            ..,
            Step::Elem(x),
            Step::Item(crate::components::Collection::Picks, index),
        ] = &plan.steps[..]
        else {
            return None;
        };
        // A select of one stands for its pick (LISTS-2.4).
        let rt = self.rd.template_up(t, plan.hops);
        let Body::Choice(cid) = self.rd.referent_row(rt, *x).body else {
            return None;
        };
        if self.picks_one_list(cid) {
            return None;
        }
        let ty = self.rd.ref_target_type(&self.ar, t, p).ok()??;
        // Not one the author names by its index (`$s[1]`).
        let named = plan.node != NodeId::NONE && self.rd.dast.macro_has_index(plan.node);
        (!named && plan.prop.is_none() && plan.entries.is_empty())
            .then_some(index.constant_value() == Some(1))
            .filter(|_| ty.entry_row().is_some() || ty.lists_items())
    }

    /// Whether select `cid` picks one, read as a list's item: one of
    /// `numToSelect` 1 written, or a reference to a number the DoenetML
    /// fixes at 1, a collection of one whose list is its items there
    /// (LISTS-1.3, #3893, #4531).
    fn picks_one_list(&self, cid: ChoiceId) -> bool {
        let def = self.rd.choice(cid);
        def.num_to_select == Some(1)
            || def.num_to_select.is_none()
                && def.count_at.is_some_and(|a| {
                    let (t, e) = def.at;
                    let scope = self.rd.own_row(t, e).name_scope;
                    self.rd.known_number(t, scope, a) == Some(1.0)
                })
    }

    /// The error of reading one by one the items of what reference `p` of
    /// template `t` names by its path alone, where each is a list: a repeat
    /// ([`Self::repeat_of_collections`]) or a collect of lists (LISTS-2.11).
    pub(super) fn list_of_lists(&mut self, t: TemplateId, p: RefId) -> Option<Error> {
        if self.repeat_of_collections(t, p) {
            let shown = display_of(self.rd.dast, &self.ar.refs[p.index()]);
            return Some(Error::RepeatOfLists(format!("`${shown}`")));
        }
        let plan = &self.ar.refs[p.index()];
        let shown = || format!("${}", display_of(self.rd.dast, plan));
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return None;
        }
        let (rt, x) = self.rd.read_target(&self.ar, t, p)?;
        let Body::Collect { component_type, .. } = self.rd.referent_row(rt, x).body else {
            return None;
        };
        (is_value_list(component_type, false) || is_value_list(component_type, true))
            .then(|| Error::CollectOfLists(format!("`{}`", shown()), shown()))
    }

    /// How many entries the iterations of the repeat `p`, planned from `t`,
    /// names whole give a list, when the DoenetML fixes how many it makes
    /// and each holds one list of values of a count it fixes, written or by
    /// a reference: as `$r[1] $r[2]` gives (LISTS-2.5, #3853).
    fn iterations_len(
        &self,
        t: TemplateId,
        p: RefId,
        visiting: &mut Vec<(TemplateId, ElemId)>,
        points: bool,
    ) -> Option<(i64, usize)> {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some()
            || !plan.entries.is_empty()
            || plan.then.is_some()
            || !plan.steps.iter().all(|s| matches!(s, Step::Elem(_)))
        {
            return None;
        }
        let &Step::Elem(x) = plan.steps.last()? else {
            return None;
        };
        let rt = self.rd.template_up(t, plan.hops);
        let row = self.rd.referent_row(rt, x);
        if row.cloned
            || row.extend.is_some()
            || !matches!(row.body, Body::Repeat { .. })
            || !matches!(
                row.component_type.structure_kind(),
                Some(crate::components::StructureKind::Repeat { .. })
            )
        {
            return None;
        }
        let n = self.rd.written_iterations(rt, x)?;
        if !(1..=crate::limits::MAX_WIDE_VEC_IN as i64).contains(&n) {
            return None;
        }
        let mut first = plan.clone();
        first.steps.push(Step::Iter(IndexPlan::constant(1)));
        let Body::Repeat { template } = row.body else {
            return None;
        };
        let at = match self.indexed_elem(t, &first, true) {
            Some(at) => at,
            // An iteration of a bare name alone (`$x`): what it names.
            None => {
                let (hops, y) = self.bare_iteration(template)?;
                (self.rd.template_up(template, hops), y)
            }
        };
        let list = self.rd.referent_row(at.0, at.1);
        if !is_value_list(list.component_type, false)
            || list.component_type.live_len().is_some()
            || !matches!(list.body, Body::Plain)
        {
            return None;
        }
        let each = self.indexed_len(at, visiting, points)?;
        Some((n, usize::try_from(n).ok()? * each))
    }

    /// The one bare name (`$x`) template `t`, an iteration, holds, naming
    /// what is outside it: how far up, and the element.
    fn bare_iteration(&self, t: TemplateId) -> Option<(u32, ElemId)> {
        let d = self.rd.dast;
        let mut held = self
            .rd
            .template_children(t)
            .iter()
            .filter(|c| !matches!(c, Child::Text(id) if d.strings.get(*id).trim().is_empty()));
        let (Some(&Child::Macro(id)), None) = (held.next(), held.next()) else {
            return None;
        };
        let node = self.rd.ref_children(t)[id.index()].node;
        let path = d.macro_path(node);
        if path.len() != 1 || d.macro_has_index(node) {
            return None;
        }
        let (hops, y) = self.rd.lookup(t, ROOT_SCOPE, path[0]).ok()??;
        (hops > 0).then_some((hops, y))
    }

    /// A reference to each iteration of the repeat `p`, planned from `t`,
    /// names whole, where a list reads their entries
    /// ([`Self::iterations_len`]): of a bare name, what it names, the same
    /// in each.
    fn spliced_iterations(&mut self, t: TemplateId, p: RefId) -> Option<Vec<RefId>> {
        let (n, _) = self.iterations_len(t, p, &mut Vec::new(), false)?;
        let base = self.ar.refs[p.index()].clone();
        let rt = self.rd.template_up(t, base.hops);
        let &Step::Elem(x) = base.steps.last()? else {
            return None;
        };
        let Body::Repeat { template } = self.rd.referent_row(rt, x).body else {
            return None;
        };
        let mut first = base.clone();
        first.steps.push(Step::Iter(IndexPlan::constant(1)));
        let bare = match self.indexed_elem(t, &first, true) {
            Some(_) => None,
            None => self.bare_iteration(template),
        };
        Some(
            (1..=n)
                .map(|i| {
                    let mut q = base.clone();
                    match bare {
                        // From `t`: up to the repeat's template, then on
                        // from there as the name goes up from its iteration.
                        Some((hops, y)) => {
                            q.hops = base.hops + hops - 1;
                            q.steps = vec![Step::Elem(y)];
                        }
                        None => q.steps.push(Step::Iter(IndexPlan::constant(i))),
                    }
                    self.ar.push_ref(q)
                })
                .collect(),
        )
    }

    /// Whether reference `p`, planned from template `t`, names a repeat
    /// by its path alone whose iterations each hold a collection
    /// ([`Self::is_collection`]): its items would be lists (LISTS-2.11).
    fn repeat_of_collections(&mut self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return false;
        }
        // Through an index (`$r[2].l`) it names one component.
        if !plan.steps.iter().all(|s| matches!(s, Step::Elem(_))) {
            return false;
        }
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return false;
        };
        let rt = self.rd.template_up(t, plan.hops);
        let row = self.rd.referent_row(rt, x);
        // An input stands for its value (REFERENCES-1.11): a matrix
        // input's rows are no iterations of its (#5150).
        if row.component_type.is_input() {
            return false;
        }
        let Body::Repeat { template } = row.body else {
            return false;
        };
        if self
            .rd
            .template_elems(template)
            .into_iter()
            .any(|y| self.is_collection(self.rd.referent_row(template, y)))
        {
            return true;
        }
        // An iteration holding only a reference to one (`$x` of a list).
        let mut kids = self
            .rd
            .template_children(template)
            .iter()
            .filter(|c| match c {
                Child::Text(id) => !self.rd.dast.strings.get(*id).trim().is_empty(),
                _ => true,
            });
        let (Some(&Child::Macro(id)), None) = (kids.next(), kids.next()) else {
            return false;
        };
        let node = self.rd.ref_children(template)[id.index()].node;
        let n = self.ar.refs.len();
        let named = self
            .rd
            .plan_ref(&mut self.ar, template, ROOT_SCOPE, node)
            .ok()
            .filter(|&q| {
                let q = &self.ar.refs[q.index()];
                q.prop.is_none() && q.entries.is_empty()
            })
            .and_then(|q| self.rd.read_target(&self.ar, template, q))
            .is_some_and(|(qt, y)| self.is_collection(self.rd.referent_row(qt, y)));
        self.ar.truncate_refs(n);
        named
    }

    /// Whether `el` holds any number of components: a repeat, a collect, a
    /// select of other than one pick (CHOICES-1.8), a list.
    fn is_collection(&self, el: &Elem) -> bool {
        match el.body {
            Body::Repeat { .. } | Body::Collect { .. } => true,
            Body::Choice(cid) => {
                let c = self.rd.choice(cid);
                !c.reactive && c.num_to_select != Some(1)
            }
            Body::Plain => {
                is_value_list(el.component_type, false) || el.component_type.plays(Role::ItemList)
            }
        }
    }

    /// Whether `p` names a conditional whole, one value or none, whose row
    /// is hidden with it or with what its case holds.
    pub(super) fn is_conditional(&self, t: TemplateId, p: RefId) -> bool {
        let plan = &self.ar.refs[p.index()];
        plan.prop.is_none()
            && plan.entries.is_empty()
            && (self.rd.ref_target_type(&self.ar, t, p))
                .is_ok_and(|ty| ty.is_some_and(|ty| ty.choice_prop().is_some()))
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
        wide: bool,
    ) {
        let Some(row) = self.rd.own_row(t, e).component_type.entry_row() else {
            return;
        };
        // A point written in a list with a constraint keeps its own
        // coordinates, and the entry is where the list puts it: a row of
        // its own, as a reference's is (point.constraints, #5332).
        let constrained = self.rd.constrains_its_points(t, e);
        let children = self.rd.elem_children(t, e);
        let capped = self.rd.own_row(t, e).component_type.live_len().is_some();
        let mut rows = Vec::new();
        // A capped list with a piece of a live count, or of several entries
        // (a sort): where each entry comes from is found by its pieces.
        let points = row.entry_ports().len() == 2;
        if capped
            && pieces.iter().any(|piece| {
                matches!(piece, ListPiece::Reference(q) | ListPiece::Element(q)
                if self.live_piece(t, *q, &mut Vec::new(), points, wide)
                    || self.is_conditional(t, *q)
                    || self.written_items(t, *q, &mut Vec::new(), points).is_some()
                    || matches!(
                        self.splice_within(t, *q, &mut Vec::new(), points),
                        Splice::Entries(_)
                    ))
            })
        {
            rows.extend((0..).zip(pieces).filter_map(|(at, piece)| match piece {
                ListPiece::Reference(q) | ListPiece::Element(q) => Some((at, EntryOf::Piece(*q))),
                ListPiece::Text(_) | ListPiece::Math(_) => None,
            }));
        }
        let mut k = 0;
        for piece in pieces {
            k += match piece {
                ListPiece::Text(_) | ListPiece::Math(_) => 1,
                // A collection whose count is a cell, in a capped list: as
                // many entries as it lists (ADR 0129, amended); a capped
                // list too where it lists its entries (`wide`).
                ListPiece::Reference(q) | ListPiece::Element(q)
                    if capped
                        && self.live_piece(
                            t,
                            *q,
                            &mut Vec::new(),
                            row.entry_ports().len() == 2,
                            wide,
                        ) =>
                {
                    // What follows it has no place of its own: it moves
                    // up to the collection's count.
                    break;
                }
                // A repeat whose count the DoenetML fixes: its items.
                ListPiece::Reference(q) | ListPiece::Element(q)
                    if capped
                        && let Some(m) = self.written_items(t, *q, &mut Vec::new(), points) =>
                {
                    m
                }
                ListPiece::Reference(q) | ListPiece::Element(q) => {
                    match self.splice_within(t, *q, &mut Vec::new(), row.entry_ports().len() == 2) {
                        // An entry past a list's end is one missing entry
                        // (ADR 0046).
                        Splice::Nothing => 1,
                        // A component's entries, named whole: hidden while
                        // it is (#4278).
                        Splice::Entries(m) => {
                            let plan = &self.ar.refs[q.index()];
                            if !capped && m > 0 && plan.prop.is_none() && plan.entries.is_empty() {
                                for j in k..(k + m).min(n) {
                                    if let Ok(j) = u32::try_from(j) {
                                        rows.push((j, EntryOf::HiddenWith(*q)));
                                    }
                                }
                            }
                            m
                        }
                        // The points of a repeat, a collect or a shape's
                        // list, each its own entry.
                        Splice::Value
                            if points
                                && !capped
                                && let Some(m) = self.points_given(t, e, *q) =>
                        {
                            if self.ar.refs[q.index()].prop.is_none() {
                                rows.extend(
                                    (k..(k + m).min(n))
                                        .map(|j| (j as u32, EntryOf::HiddenWith(*q))),
                                );
                            }
                            m
                        }
                        Splice::Value => {
                            if points && k < n && self.rd.may_have_no_coords(&mut self.ar, t, *q) {
                                rows.push((k as u32, EntryOf::MayBeNone));
                            }
                            let plan = &self.ar.refs[q.index()];
                            if let (ListPiece::Element(_), 0, [Step::Elem(x)], None, true) = (
                                piece,
                                plan.hops,
                                &plan.steps[..],
                                plan.prop,
                                plan.entries.is_empty(),
                            ) && !constrained
                                && children.contains(x)
                                && stands_as_row(self.rd.owned_row(t, e, *x).component_type, row)
                                && k < n
                            {
                                rows.push((k as u32, EntryOf::Elem(*x)));
                            } else if let (
                                ListPiece::Reference(_) | ListPiece::Element(_),
                                None,
                                true,
                            ) = (piece, plan.prop, plan.entries.is_empty())
                                && k < n
                            {
                                rows.push((k as u32, EntryOf::StyleOf(*q)));
                                // And its hide (INHERITANCE-2.4), but for a
                                // component whose bare reference is its
                                // value (REFERENCES-1.3).
                                let shown_as_itself = self
                                    .rd
                                    .ref_target_type(&self.ar, t, *q)
                                    .ok()
                                    .flatten()
                                    .is_some_and(|ty| !ty.bare_reference_is_value());
                                if !capped && shown_as_itself {
                                    rows.push((k as u32, EntryOf::HiddenWith(*q)));
                                }
                            } else if plan
                                .prop
                                .is_none_or(|rp| rp.sel == PropSel::At(PropAt::List))
                                && plan.entries.len() == 1
                                && k < n
                            {
                                // An entry of a list (`$l[2]`).
                                rows.push((k as u32, EntryOf::StyleOf(*q)));
                            } else if k < n
                                && (plan.prop)
                                    .is_some_and(|rp| rp.of.credit_digits(rp.sel).is_some())
                            {
                                // A credit, shown by its own setting.
                                rows.push((k as u32, EntryOf::StyleOf(*q)));
                            }
                            1
                        }
                    }
                }
            };
        }
        self.tables[t.index()].plans[e.index()].entry_elems = rows;
    }

    /// The rows of list `e` of template `t`, whose own constraints apply to
    /// each: whether one did is the list's port `used` gives, in their
    /// order.
    pub(super) fn constrained_rows(&mut self, t: TemplateId, e: ElemId, used: &[Port]) {
        let rows = &mut self.tables[t.index()].plans[e.index()].entry_elems;
        rows.extend((0u32..).zip(used.iter().map(|&p| EntryOf::Constrained(p))));
    }

    /// A list of components `e` of template `t` (a `<sort>` or
    /// `<shuffle>` of them, LISTS-2.5): its children, the components
    /// written in it and the copies its references make, are its rows as
    /// they stand.
    pub(super) fn component_rows(&mut self, t: TemplateId, e: ElemId) {
        self.tables[t.index()].plans[e.index()].keeps_children = true;
    }

    /// Every copy of a list of components with the rows it has: the clones
    /// of its referent's children, which it shows in the same order
    /// (LISTS-2.5). One outlining gave none is refused: its entries are
    /// positions, never shown as the list's.
    pub(super) fn copy_component_rows(&mut self) {
        let mut kept: HashSet<(TemplateId, ElemId)> = HashSet::default();
        let mut waiting = Vec::new();
        for (t, tb) in self.tables.iter().enumerate() {
            let t = TemplateId::from_index(t);
            for (e, plan) in tb.plans.iter().enumerate() {
                let e = ElemId::from_index(e);
                if plan.keeps_children {
                    kept.insert((t, e));
                } else if let Some(p) = plan.extend
                    && self
                        .rd
                        .own_row(t, e)
                        .component_type
                        .resolve_prop("componentOrder")
                        .is_some()
                    && !tb.is_box(e)
                {
                    waiting.push((t, e, p));
                }
            }
        }
        // A copy of a copy after the one it copies.
        while !kept.is_empty() && !waiting.is_empty() {
            let mut found = Vec::new();
            waiting.retain(|&(t, e, p)| {
                let of = match self.rd.ref_target(&self.ar, t, p) {
                    Ok((_, Some(of))) => kept.contains(&of),
                    _ => false,
                };
                if of {
                    found.push((t, e));
                }
                !of
            });
            if found.is_empty() {
                break;
            }
            for (t, e) in found {
                kept.insert((t, e));
                if self.rd.own_row(t, e).children.is_empty() {
                    let tag = self.rd.own_row(t, e).component_type.tag();
                    self.box_in_place(
                        t,
                        e,
                        Error::Unsupported(format!("a copy of a <{tag}> of components here")),
                    );
                } else {
                    self.component_rows(t, e);
                }
            }
        }
    }

    /// Whose display settings the value reference `p` of template `t` names
    /// shows by, in a text as on the page (LISTS-1.5): of an entry of a
    /// list (`$l[2]`), the first of the item written there, the list, and
    /// what the value comes from that writes one; of a component or its
    /// prop, the component or what it extends. None where none writes one:
    /// the usual digits.
    pub(super) fn shown_by(&mut self, t: TemplateId, p: RefId) -> Option<ShownBy> {
        self.shown_by_within(t, p, 0)
    }

    /// What the containers around what `p` names write of the display
    /// settings, by which a text of it shows where nothing else says
    /// ([`Self::shown_by`]; INHERITANCE-1.5, #3214). Not for a copy, which
    /// takes no container's of its source.
    pub(super) fn settings_around_named(
        &mut self,
        t: TemplateId,
        p: RefId,
    ) -> Option<crate::document::Around<RefId>> {
        let mut owner = self.ar.refs[p.index()].clone();
        owner.prop = None;
        owner.entries.clear();
        let owner = self.ar.push_ref(owner);
        let (rt, x) = self.rd.read_target(&self.ar, t, owner)?;
        self.settings_around(t, rt, x)
    }

    /// The display settings the component `p` names, of type `ty`, holds.
    pub(super) fn settings_held(&mut self, p: RefId, ty: ComponentType) -> [Option<Setting>; 6] {
        crate::document::DISPLAY_SETTINGS.map(|name| {
            let at = ty.prop_index(name)?;
            let mut held = self.ar.refs[p.index()].clone();
            held.prop = Some(RefProp::of(ty, PropSel::At(PropAt::Position(at))));
            // Not given, rather than the usual default an author's
            // `$m.displayDigits` reads, where that is its own default too:
            // what its containers write then fills it (#3214).
            let usual = !crate::components::has_own_display_defaults(ty)
                && !ty.def().flags.shows_rounded_digits;
            if usual {
                let spelled = format!("{}.{name}", self.ar.ref_display(self.rd.dast, p));
                held.display = RefDisplay::Spelled(spelled.into());
            }
            Some(Setting::Of(self.ar.push_ref(held)))
        })
    }

    /// The digits a response shows by, where reference `p` of template `t`
    /// names one: an answer, which stands for its response, a prop of it
    /// that is one, or a response it records. What the answer writes as
    /// `displayDigitsForResponses`, else 10
    /// (answer.display-digits-for-responses). And those a credit shows by.
    pub(super) fn response_digits(&mut self, t: TemplateId, p: RefId) -> Option<Setting> {
        let plan = &self.ar.refs[p.index()];
        if plan.then.is_some() {
            return None;
        }
        let prop = plan.prop;
        let mut owner = plan.clone();
        owner.prop = None;
        owner.entries.clear();
        if let Some(digits) = self.credit_digits(t, p) {
            return Some(Setting::Of(digits));
        }
        let owner = self.ar.push_ref(owner);
        let (_, Some((rt, x))) = self.rd.ref_target(&self.ar, t, owner).ok()? else {
            return None;
        };
        let ty = self.rd.referent_row(rt, x).component_type;
        let of_answer = ty.def().machinery == Some(crate::components::Machinery::Answer);
        let answer = if ty.plays(Role::Response) {
            let (at, a, _) = self.rd.enclosing_row(rt, x)?;
            (at == rt).then_some(a)?
        } else if of_answer
            && prop.is_none_or(|rp| {
                let name = rp.name();
                matches!(
                    &*name,
                    "response" | "submitted" | "currentResponses" | "submittedResponses"
                )
            })
        {
            x
        } else {
            return None;
        };
        const NAME: &str = "displayDigitsForResponses";
        let usual = Some(Setting::Written(10.0));
        let Some(node) = self.setting_node(rt, answer, NAME) else {
            return usual;
        };
        let written = self.rd.dast.attr_peek(node, NAME)?;
        if let Some(text) = self.rd.attr_text(written) {
            let digits = text.trim().parse().ok().filter(|v: &f64| v.is_finite());
            return digits.map(Setting::Written).or(usual);
        }
        // One a value gives, which its echo holds.
        let mut of = self.ar.refs[owner.index()].clone();
        if !of_answer {
            *of.steps.last_mut()? = Step::Elem(answer);
        }
        let of = self.ar.push_ref(of);
        let held = self.rd.plan_with_prop(&mut self.ar, t, of, NAME);
        held.ok().map(Setting::Of).or(usual)
    }

    /// The digits a credit shows by, where reference `p` of template `t`
    /// names one: its component's `displayDigitsForCreditAchieved`.
    pub(super) fn credit_digits(&mut self, t: TemplateId, p: RefId) -> Option<RefId> {
        let rp = self.ar.refs[p.index()].prop?;
        rp.of.credit_digits(rp.sel)?;
        // No plan of the answer whole, which one in an option can't give
        // (`$o.a.creditAchieved`).
        (self.rd)
            .plan_with_prop(&mut self.ar, t, p, "displayDigitsForCreditAchieved")
            .ok()
    }

    /// The list a repeat goes over (`for="$l"`), read from template `t`,
    /// where reference `p` names the value of an iteration of it; None
    /// where `p` names anything else, or the repeat goes over more.
    fn gone_over(&mut self, t: TemplateId, p: RefId) -> Option<RefId> {
        let (rt, x) = self.rd.static_target(&self.ar, t, p)?;
        if !self.rd.own_row(rt, x).is_iteration_value() {
            return None;
        }
        let (ot, oe) = self.rd.outlined_parent(rt)?;
        let ty = self.rd.own_row(rt, x).component_type;
        ty.prop_index("displayDigits")?;
        // One that holds its own entry's settings shows by those (#3214).
        let held = |name: &&str| {
            (ty.prop_index(name))
                .and_then(|pi| self.tables[rt.index()].plans.get(x.index())?.props.get(pi))
                .is_some_and(|s| !matches!(s, Source::Leaf(Leaf::Const(v)) if v.is_nan()))
        };
        if crate::document::DISPLAY_SETTINGS.iter().any(held) {
            return None;
        }
        let row = self.rd.own_row(ot, oe);
        let (d, scope) = (self.rd.dast, row.name_scope);
        let m = self
            .rd
            .single_macro(d.attr_peek(row.attr_node(d, "for"), "for")?)?;
        let list = self.rd.plan_ref(&mut self.ar, ot, scope, m).ok()?;
        let hops = self.ar.refs[p.index()].hops + 1;
        let mut list = self.ar.refs[list.index()].clone();
        list.hops += hops;
        list.prop = None;
        list.entries.clear();
        Some(self.ar.push_ref(list))
    }

    fn shown_by_within(&mut self, t: TemplateId, p: RefId, depth: u8) -> Option<ShownBy> {
        // No more than a chain of references a cycle would not end.
        if depth > 16 {
            return None;
        }
        if let Some(digits) = self.response_digits(t, p) {
            let mut by = [None; 6];
            by[0] = Some(digits);
            return Some(ShownBy::Settings(by));
        }
        let plan = self.ar.refs[p.index()].clone();
        if plan.then.is_some() {
            return None;
        }
        let mut owner = plan.clone();
        owner.prop = None;
        owner.entries.clear();
        let gathered = |step| matches!(step, &Step::Item(Collection::Gathered, _));
        if plan.entries.is_empty()
            && plan
                .steps
                .last()
                .is_some_and(|step| matches!(step, Step::Iter(_)) || gathered(step))
        {
            // An iteration, of a repeat or a sequence that writes some, or
            // as the one component it holds shows; so what a collect
            // gathers (`$c[1]`).
            owner.steps.pop();
            let owner = self.ar.push_ref(owner);
            if let Some(by) = self.settings_written(t, owner) {
                return Some(ShownBy::Settings(by));
            }
            let ty = self.rd.ref_target_type(&self.ar, t, p).ok()??;
            ty.prop_index("displayDigits")?;
            if plan.prop.is_some() {
                return None;
            }
            let mut text = plan;
            text.prop = Some(super::ctx::shown_text(ty)?);
            text.display = RefDisplay::Prop(Box::new(text.display), "text");
            return Some(ShownBy::Text(self.ar.push_ref(text)));
        }
        let hops = plan.hops;
        let owner = self.ar.push_ref(owner);
        let of_list = (plan.prop).is_none_or(|rp| rp.sel == PropSel::At(PropAt::List));
        let place = match &plan.entries[..] {
            [one] if of_list => one.index.constant_value(),
            _ => None,
        }
        .and_then(|k| usize::try_from(k).ok())
        .filter(|&k| k > 0);
        let Some(k) = place else {
            // The value of a repeat's iteration: by what the list it goes
            // over writes (LISTS-1.5, #5931).
            if plan.entries.is_empty()
                && plan.prop.is_none_or(|rp| rp.name() == "value")
                && let Some(list) = self.gone_over(t, owner)
                && let Some(by) = self.settings_written(t, list)
            {
                return Some(ShownBy::Settings(by));
            }
            // A component, or its value, shows as the component does, by its
            // type's own digits where it writes none (a math input's ten):
            // as its text, else, where the document keeps none, by the
            // settings it holds.
            if plan.entries.is_empty()
                && plan.prop.is_none_or(|rp| rp.name() == "value")
                && let Ok(Some(ty)) = self.rd.ref_target_type(&self.ar, t, owner)
                && ty.prop_index("displayDigits").is_some()
            {
                if let Some(shown) = super::ctx::shown_text(ty) {
                    let mut text = plan;
                    text.prop = Some(shown);
                    text.display = RefDisplay::Prop(Box::new(text.display), "text");
                    return Some(ShownBy::Text(self.ar.push_ref(text)));
                }
                return Some(ShownBy::Settings(self.settings_held(p, ty)));
            }
            return self.settings_written(t, owner).map(ShownBy::Settings);
        };
        let (rt, x) = self.rd.static_target(&self.ar, t, owner)?;
        let piece = self.piece_of_entry(rt, x, k);
        // Its plan is the list's: read from here.
        let piece = piece.map(|(piece, j, written)| {
            let mut plan = self.ar.refs[piece.index()].clone();
            plan.hops += hops;
            (self.ar.push_ref(plan), j, written)
        });
        // What is written on the item, then on the list.
        if let Some((item, None, true)) = piece
            && self
                .rd
                .static_target(&self.ar, t, item)
                .is_some_and(|at| self.writes_settings(at))
        {
            return Some(ShownBy::Itself(item));
        }
        if let Some(by) = self.settings_written(t, owner) {
            return Some(ShownBy::Settings(by));
        }
        // Then what the value brings with it.
        match piece? {
            (item, None, _) => {
                let plan = &self.ar.refs[item.index()];
                if plan.prop.is_none()
                    && plan.entries.is_empty()
                    && let Some((rt, x)) = self.rd.static_target(&self.ar, t, item)
                    && self
                        .rd
                        .referent_row(rt, x)
                        .component_type
                        .prop_index("displayDigits")
                        .is_some()
                {
                    return Some(ShownBy::Itself(item));
                }
                self.shown_by_within(t, item, depth + 1)
            }
            (list, Some(j), _) => {
                let entry = self.entry_ref(t, list, j);
                self.shown_by_within(t, entry, depth + 1)
            }
        }
    }

    /// The kind of the entry reference `p` of template `t` names in a list
    /// that orders its operands (a `<sort>`), all of one kind: that kind,
    /// where only what it lists tells it. None for any other.
    pub(super) fn operands_kind(&mut self, t: TemplateId, p: RefId) -> Option<ValueKind> {
        let plan = &self.ar.refs[p.index()];
        let hops = plan.hops;
        let of_list = (plan.prop).is_none_or(|rp| rp.sel == PropSel::At(PropAt::List));
        if !of_list || plan.entries.len() != 1 || plan.then.is_some() {
            return None;
        }
        let mut whole = plan.clone();
        whole.prop = None;
        whole.entries.clear();
        let whole = self.ar.push_ref(whole);
        let (rt, x) = self.rd.static_target(&self.ar, t, whole)?;
        let mut all = None;
        for piece in self.parsed.record_ref(rt, x)?.list_pieces().to_vec() {
            let (ListPiece::Reference(q) | ListPiece::Element(q)) = piece else {
                return None;
            };
            let mut one = self.ar.refs[q.index()].clone();
            one.hops += hops;
            let whole = one.prop.is_none() && one.entries.is_empty();
            if whole && self.counted_collection(rt, q) {
                let gathered = self
                    .rd
                    .static_target(&self.ar, rt, q)
                    .is_some_and(|(rt, x)| {
                        matches!(self.rd.referent_row(rt, x).body, Body::Collect { .. })
                    });
                let first = IndexPlan::constant(1);
                one.steps.push(match gathered {
                    true => Step::Item(Collection::Gathered, first),
                    false => Step::Iter(first),
                });
            }
            let one = self.ar.push_ref(one);
            let kind = self.rd.ref_value_kind(&self.ar, t, one)?;
            if *all.get_or_insert(kind) != kind {
                return None;
            }
        }
        all
    }

    /// The piece of list `x` of template `t` that gives its entry `k`
    /// (1-based): the reference naming it, planned in `t`; the entry's place
    /// among those it gives, where it is a list; and whether it is written
    /// there as an element. None for text, or where what comes before gives
    /// as many entries as only the run knows, or of a list whose entries are
    /// not its pieces in their order (a `<sort>`).
    fn piece_of_entry(
        &self,
        t: TemplateId,
        x: ElemId,
        k: usize,
    ) -> Option<(RefId, Option<usize>, bool)> {
        if !in_written_order(self.rd.referent_row(t, x).component_type) {
            return None;
        }
        // What the lists it extends hold comes before its own.
        let mut lists = vec![x];
        while let own = self.rd.own_row(t, lists[lists.len() - 1])
            && !own.cloned
            && let Some(q) = own.extend
        {
            let plan = &self.ar.refs[q.index()];
            let (rt, of) = self.rd.read_target(&self.ar, t, q)?;
            if rt != t || plan.prop.is_some() || lists.contains(&of) {
                return None;
            }
            lists.push(of);
        }
        let mut pieces = Vec::new();
        for &list in lists.iter().rev() {
            pieces.extend(self.parsed.record_ref(t, list)?.list_pieces());
        }
        let mut left = k;
        for piece in pieces {
            let (q, written) = match piece {
                ListPiece::Text(_) | ListPiece::Math(_) => {
                    left -= 1;
                    if left == 0 {
                        return None;
                    }
                    continue;
                }
                ListPiece::Element(q) => (*q, true),
                ListPiece::Reference(q) => (*q, false),
            };
            if let Splice::Entries(n) = self.splice_within(t, q, &mut Vec::new(), false) {
                if left <= n {
                    return Some((q, Some(left), written));
                }
                left -= n;
                continue;
            }
            // A repeat whose count the DoenetML fixes: its items.
            if let Some(n) = self.written_items(t, q, &mut Vec::new(), false) {
                if left <= n {
                    return Some((q, Some(left), written));
                }
                left -= n;
                continue;
            }
            if self.live_piece(t, q, &mut Vec::new(), false, true) {
                return Some((q, Some(left), written));
            }
            left -= 1;
            if left == 0 {
                return Some((q, None, written));
            }
        }
        None
    }

    /// Whether element `x` of template `t` writes a display setting.
    fn writes_settings(&self, (t, x): (TemplateId, ElemId)) -> bool {
        let node = self.rd.own_row(t, x).node;
        node != NodeId::NONE
            && crate::document::DISPLAY_SETTINGS
                .iter()
                .any(|name| self.rd.dast.attr_peek(node, name).is_some())
    }

    /// The display settings of the nearest of what reference `p` names and
    /// what that extends that writes any, in their order: none for one
    /// its type has not.
    fn settings_written(&mut self, t: TemplateId, p: RefId) -> Option<[Option<Setting>; 6]> {
        let mut p = p;
        for _ in 0..16 {
            // By names alone: the levels of each extend are added below.
            let (rt, x) = self.rd.static_target(&self.ar, t, p)?;
            if self.writes_settings((rt, x)) {
                let ty = self.rd.own_row(rt, x).component_type;
                let node = self.rd.own_row(rt, x).node;
                return Some(crate::document::DISPLAY_SETTINGS.map(|name| {
                    let attr = self.rd.dast.attr_peek(node, name)?;
                    if let Some(text) = self.rd.attr_text(attr) {
                        return match text.trim().to_ascii_lowercase().as_str() {
                            "" | "true" => Some(Setting::Written(1.0)),
                            "false" => Some(Setting::Written(0.0)),
                            number => number.parse().ok().map(Setting::Written),
                        };
                    }
                    let mut plan = self.ar.refs[p.index()].clone();
                    plan.prop = Some(match ty.prop_index(name) {
                        // One no reference names (a sequence's) too.
                        Some(at) => RefProp::of(ty, PropSel::At(PropAt::Position(at))),
                        None => RefProp::named(ty, name)?,
                    });
                    Some(Setting::Of(self.ar.push_ref(plan)))
                }));
            }
            let q = self.rd.own_row(rt, x).extend?;
            let hops = self.ar.refs[p.index()].hops;
            let mut plan = self.ar.refs[q.index()].clone();
            plan.hops += hops;
            plan.prop = None;
            plan.entries.clear();
            p = self.ar.push_ref(plan);
        }
        None
    }

    /// The math the point or vector reference `p` of template `t` names is,
    /// where that is all it is: `<point>$m</point>` with nothing but a name,
    /// however many such lead to it, or an entry of a list over a value. A
    /// list holding `$P` reads the math itself, so a write to a coordinate
    /// reaches it once (#2989).
    pub(super) fn point_math(&mut self, t: TemplateId, p: RefId) -> Option<RefId> {
        let mut p = p;
        // No more than a chain of references a cycle would not end.
        for _ in 0..32 {
            let plan = self.ar.refs[p.index()].clone();
            if plan.prop.is_some_and(|rp| !rp.is_own_parts())
                || !plan.entries.is_empty()
                || plan.then.is_some()
            {
                return None;
            }
            if let [Step::Elem(list), Step::Iter(_)]
            | [Step::Elem(list), Step::Iter(_), Step::Elem(_)] = plan.steps[..]
            {
                let rt = self.rd.template_up(t, plan.hops);
                let ty = self.rd.referent_row(rt, list).component_type;
                let mut q = plan;
                q.steps.truncate(2);
                q.steps.push(Step::Elem(ElemId::from_index(0)));
                q.prop = Some(crate::components::values::over_value::point_entry(ty)?);
                return Some(self.ar.push_ref(q));
            }
            let (rt, e) = self.rd.static_target(&self.ar, t, p)?;
            let row = self.rd.referent_row(rt, e);
            if !matches!(
                row.component_type.text_kind(),
                Some(crate::components::TextKind::Coords(..))
            ) {
                return (self.rd.ref_value_kind(&self.ar, t, p) == Some(ValueKind::Math))
                    .then_some(p);
            }
            let (node, d) = (row.node, self.rd.dast);
            if node == NodeId::NONE
                || !d
                    .attrs(node)
                    .all(|a| matches!(d.attr_name(a), "name" | "styleNumber"))
            {
                return None;
            }
            let mut content = d
                .children(node)
                .iter()
                .copied()
                .filter(|&n| d.kind(n) != NodeKind::Text || !d.str(n).trim().is_empty());
            let (Some(m), None) = (content.next(), content.next()) else {
                return None;
            };
            if d.kind(m) != NodeKind::Macro {
                return None;
            }
            let scope = self.rd.child_scope(rt, e);
            let q = self.rd.plan_ref(&mut self.ar, rt, scope, m).ok()?;
            // Seen from `t`.
            let mut q = self.ar.refs[q.index()].clone();
            q.hops += plan.hops;
            p = self.ar.push_ref(q);
        }
        None
    }

    /// The items of the list of components reference `p`, planned from
    /// template `t`, names, each a reference to it: none where `p` names
    /// no such list, or one with an item written as a reference.
    /// A reference to each iteration of the repeat reference `p` names,
    /// whose iterations hold only components kept whole, where its count is
    /// written literally (LISTS-2.5, #3163); none for anything else.
    pub(super) fn iteration_refs(&mut self, t: TemplateId, p: RefId) -> Option<Vec<RefId>> {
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
        if !self.rd.iterations_kept_whole(rt, x) {
            return None;
        }
        let n = self.rd.iterations_at_load(rt, x)?;
        if !(1..crate::limits::MAX_VEC_IN as i64).contains(&n) {
            return None;
        }
        Some(
            (1..=n)
                .map(|k| {
                    let mut q = plan.clone();
                    q.steps.push(Step::Iter(IndexPlan::constant(k)));
                    self.ar.push_ref(q)
                })
                .collect(),
        )
    }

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
        let items = self.rd.list_items(rt, x);
        self.child_refs(&plan, (rt, x), &items)
    }

    /// A reference to each of `items`, children of the element `x` of
    /// template `rt` that `plan` names, as `plan` is written: a `$ref` among
    /// them is one to what it names. None where one is text.
    pub(super) fn child_refs(
        &mut self,
        plan: &RefPlan,
        (rt, x): (TemplateId, ElemId),
        items: &[Child],
    ) -> Option<Vec<RefId>> {
        let mut out = Vec::new();
        for item in items {
            let q = match *item {
                Child::Elem(i) => {
                    let mut q = plan.clone();
                    q.steps.push(Step::Elem(i));
                    q
                }
                Child::Macro(id) => {
                    let node = self.rd.ref_children(rt)[id.index()].node;
                    let named = self.rd.plan_ref_naming(&mut self.ar, rt, x, node).ok()?;
                    let mut q = self.ar.refs[named.index()].clone();
                    q.hops += plan.hops;
                    q
                }
                Child::Text(s) if self.rd.dast.strings.get(s).trim().is_empty() => continue,
                Child::Text(_) => return None,
            };
            out.push(self.ar.push_ref(q));
        }
        Some(out)
    }

    /// A reference to each component the collect reference `p` names whole
    /// gathers, each where it is written, where its source alone says
    /// which ([`crate::compile::read::SourceReader::gathered_members`]) and each
    /// is in a template around `t`'s; none for any other reference.
    pub(super) fn gathered_item_refs(
        &mut self,
        t: TemplateId,
        p: RefId,
        drawn: bool,
    ) -> Option<Vec<RefId>> {
        let plan = &self.ar.refs[p.index()];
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
        if !matches!(self.rd.referent_row(rt, x).body, Body::Collect { .. }) {
            if let Some(picks) = self.each_pick(t, p) {
                return Some(picks);
            }
            if drawn {
                return None;
            }
            let q = self.always_one_in(t, p)?;
            // A list there is several, which it does not stand for.
            let list = matches!(self.ar.refs[q.index()].steps.last(), Some(&Step::Elem(x))
            if (self.last_step_in(t, q)).is_some_and(|rt| {
                self.rd.referent_row(rt, x).component_type.plays(Role::ItemList)
            }));
            return (!list).then(|| vec![q]);
        }
        let members = self.rd.gathered_members(&mut self.ar, rt, x)?;
        let mut out = Vec::with_capacity(members.len());
        for (mt, me) in members {
            // How many templates up from `t` the member's is.
            let mut hops = 0;
            let mut at = t;
            while at != mt {
                at = self.rd.outlined_parent(at)?.0;
                hops += 1;
            }
            out.push(self.ar.push_ref(RefPlan::made(
                hops,
                vec![Step::Elem(me)],
                None,
                RefDisplay::Spelled("(a component the collect gathers)".into()),
            )));
        }
        Some(out)
    }

    /// A reference to each pick of the `<select>` `p` names, where how many it
    /// makes is written and each option holds one component (LISTS-2.5,
    /// #5316).
    fn each_pick(&mut self, t: TemplateId, p: RefId) -> Option<Vec<RefId>> {
        let plan = self.ar.refs[p.index()].clone();
        let &Step::Elem(x) = plan.steps.last()? else {
            return None;
        };
        let rt = self.rd.template_up(t, plan.hops);
        let Body::Choice(cid) = self.rd.referent_row(rt, x).body else {
            return None;
        };
        let def = self.rd.choice(cid);
        let n = def.num_to_select.filter(|_| !def.reactive)?;
        if !def.branches.iter().all(|&b| self.rd.one_elem(b).is_some()) {
            return None;
        }
        let pick = |k: u32| {
            let mut q = plan.clone();
            let k = IndexPlan::constant(k.into());
            q.steps.push(Step::Item(Collection::Picks, k));
            self.rd.join_pick(rt, &mut q.steps);
            q
        };
        let picks: Vec<RefPlan> = (1..=n).map(pick).collect();
        Some(picks.into_iter().map(|q| self.ar.push_ref(q)).collect())
    }

    /// The one component `<group>` or `<conditionalContent>` `p` names holds,
    /// of one type whichever case is shown, where one always is: a case with
    /// no condition, or one written `true` (LISTS-2.5, #5316).
    fn always_one_in(&mut self, t: TemplateId, p: RefId) -> Option<RefId> {
        let Some(q) = self.target_through_one(t, p) else {
            // A group of one reference: what that names.
            let plan = self.ar.refs[p.index()].clone();
            let &Step::Elem(x) = plan.steps.last()? else {
                return None;
            };
            let row = self.rd.referent_row(self.rd.template_up(t, plan.hops), x);
            if !row.component_type.plays(Role::Group) || !matches!(row.body, Body::Plain) {
                return None;
            }
            let rt = self.rd.template_up(t, plan.hops);
            let held = row.children.clone();
            return match self.child_refs(&plan, (rt, x), &held)?[..] {
                [q] => Some(q),
                _ => None,
            };
        };
        if let Some(&Step::Iface(cid, _)) = self.ar.refs[q.index()].steps.last() {
            let def = self.rd.choice(cid);
            let shown = def.conditions.iter().any(|c| match *c {
                None => true,
                Some(a) => {
                    (self.rd.attr_text(a)).is_some_and(|c| c.trim().eq_ignore_ascii_case("true"))
                }
            });
            if !shown {
                return None;
            }
        }
        Some(q)
    }

    /// How many points reference `p` in list `e` of template `t` gives,
    /// where it names whole several that are no list's entries, as
    /// [`Self::point_entries`] reads them.
    fn points_given(&mut self, t: TemplateId, e: ElemId, p: RefId) -> Option<usize> {
        if let Ok(Some(n)) = self.rd.array_items_of_plan(&self.ar, t, p) {
            return Some(n);
        }
        if let Some(points) = self.repeat_point_refs(t, p) {
            return Some(points.len());
        }
        let reader = self.rd.own_row(t, e).node;
        match self.rd.collect_points(&mut self.ar, t, p, reader) {
            CollectPoints::Each(points) => Some(points.len()),
            _ => None,
        }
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
        for mut piece in pieces {
            // A group of one conditional is it (LISTS-2.4, #4457).
            if let ListPiece::Reference(p) | ListPiece::Element(p) = &mut piece
                && let Some(q) = self.conditional_in_groups(t, *p)
            {
                *p = q;
            }
            match piece {
                ListPiece::Text(text) => {
                    let mut toks = Vec::new();
                    crate::compile::ir::expr::tokenize(&text, &mut toks).map_err(|reason| {
                        Error::BadMath {
                            text: text.clone(),
                            reason,
                        }
                    })?;
                    out.push(GivenPoint::Tuple(self.piece_point(t, &toks, &text)?));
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
                            PieceFrag::Ref(p) => {
                                let p = self.blank_boolean(t, *p).unwrap_or(*p);
                                toks.push(Token::Cell(p));
                            }
                        }
                    }
                    out.push(GivenPoint::Tuple(self.piece_point(t, &toks, &spelled)?));
                }
                // A group of several is not one point: an error at the
                // item, which is a missing point (LISTS-2.11).
                ListPiece::Reference(p) | ListPiece::Element(p)
                    if matches!(self.group_item(t, p), Some(GroupItem::Several { .. })) =>
                {
                    let plan = &self.ar.refs[p.index()];
                    let node = match (&piece, plan.steps.last()) {
                        (ListPiece::Element(_), Some(&Step::Elem(x))) => {
                            let rt = self.rd.template_up(t, plan.hops);
                            self.rd.referent_row(rt, x).node
                        }
                        _ => plan.node,
                    };
                    let error = match plan.steps.last() {
                        Some(Step::Iter(_)) => Error::IterationOfSeveral,
                        _ => Error::ListOfLists,
                    };
                    if node != NodeId::NONE {
                        self.ar.error_at(node, &error);
                    }
                    out.push(GivenPoint::Ref(self.nothing_ref(p)));
                }
                // An object or notation with no value (a `<line>`, an
                // `<atom>`, an `<m>`): a type mix, a blank point with a
                // warning at it, as `<point>` makes it (#3263).
                ListPiece::Reference(p) | ListPiece::Element(p)
                    if let Some(q) = self.blank_valueless(t, e, &piece, p) =>
                {
                    out.push(GivenPoint::Ref(q));
                }
                // As many points as only the run knows, held as one math or
                // gathered: a list of a live length in the next compile.
                ListPiece::Reference(p) | ListPiece::Element(p)
                    if self.rd.own_row(t, e).component_type == Role::PointValues.ty()
                        && self.rd.own_row(t, e).node != NodeId::NONE
                        && (self.rd.names_points_as_math(&self.ar, t, p) || {
                            let reader = self.rd.own_row(t, e).node;
                            matches!(
                                self.rd.collect_points(&mut self.ar, t, p, reader),
                                CollectPoints::Live
                            )
                        }) =>
                {
                    return Err(Error::NeedLiveLists {
                        cap: vec![self.rd.own_row(t, e).node],
                        otherwise: Box::new(crate::compile::read::live_points()),
                    });
                }
                ListPiece::Reference(p) | ListPiece::Element(p) => match self.splice(t, e, p) {
                    // An entry past a list's end: a missing point (ADR 0046).
                    Splice::Nothing => out.push(GivenPoint::Ref(p)),
                    Splice::Entries(_)
                        if self.names_maths(t, p)
                            && !self.rd.names_pairs(&mut self.ar, t, p, 0) =>
                    {
                        return Err(crate::compile::read::points_in_a_math());
                    }
                    Splice::Entries(n) => {
                        for k in 1..=n {
                            out.push(GivenPoint::Ref(self.entry_ref(t, p, k)));
                        }
                    }
                    // A list of maths as many as the source doesn't count:
                    // refused, not read as one point (#2989).
                    Splice::Value if self.names_maths(t, p) => {
                        return Err(crate::compile::read::points_in_a_math());
                    }
                    // One a conditional shows at times, or a list of a live
                    // length in its cases: a list of a live length in the
                    // next compile (CHOICES-1.8).
                    Splice::Value
                        if self.rd.own_row(t, e).component_type == Role::PointValues.ty()
                            && self.rd.own_row(t, e).node != NodeId::NONE
                            && (self.shows_none_at_times(t, p)
                                || self.rd.names_live_points(&self.ar, t, p)) =>
                    {
                        return Err(Error::NeedLiveLists {
                            cap: vec![self.rd.own_row(t, e).node],
                            otherwise: Box::new(crate::compile::read::live_points()),
                        });
                    }
                    Splice::Value => match self.rd.array_items_of_plan(&self.ar, t, p)? {
                        Some(n) => out.extend((0..n).map(|k| GivenPoint::Item(p, k))),
                        None if self.rd.names_live_points(&self.ar, t, p) => {
                            return Err(crate::compile::read::live_points());
                        }
                        // One list of them by an index the source doesn't bound,
                        // not read as its first point: with a live length in
                        // the next compile.
                        None if self.rd.names_points_by_index(&self.ar, t, p) => {
                            return Err(self.need_live_lists(
                                t,
                                p,
                                crate::compile::read::live_points(),
                            ));
                        }
                        None => match self.repeat_point_refs(t, p) {
                            Some(points) => out.extend(points.into_iter().map(GivenPoint::Ref)),
                            // As many points as only the run knows: a list
                            // of a live length in the next compile.
                            None if self.rd.names_repeat_of_points(&self.ar, t, p)
                                || (self.rd).names_repeat_of_several_points(&mut self.ar, t, p) =>
                            {
                                let otherwise = crate::compile::read::live_points();
                                let row = self.rd.own_row(t, e);
                                return Err(
                                    if row.component_type == Role::PointValues.ty()
                                        && row.node != NodeId::NONE
                                    {
                                        Error::NeedLiveLists {
                                            cap: vec![row.node],
                                            otherwise: Box::new(otherwise),
                                        }
                                    } else {
                                        otherwise
                                    },
                                );
                            }
                            // A collect's points, where its source counts
                            // them (#3847); else refused, not read as one
                            // point.
                            None => {
                                let reader = self.rd.own_row(t, e).node;
                                match self.rd.collect_points(&mut self.ar, t, p, reader) {
                                    CollectPoints::Not => out.push(GivenPoint::Ref(p)),
                                    CollectPoints::Each(refs) => {
                                        out.extend(refs.into_iter().map(GivenPoint::Ref));
                                    }
                                    CollectPoints::Live | CollectPoints::NoPoints => {
                                        return Err(crate::compile::read::collect_as_points());
                                    }
                                }
                            }
                        },
                    },
                },
            }
        }
        out.truncate(cut_at(out.len(), max));
        Ok(out)
    }

    /// Reference `p` of list `e` of template `t`, where it names whole a
    /// component with no value that has one to show: in a list of maths,
    /// a `<line>`'s equation, as a `<math>` reads it (REFERENCES-2.2,
    /// #4166), and an object's math where it stands in as a text (an
    /// `<ion>`'s, #4654); in a list of texts, the text it shows (an
    /// `<ion>`'s name, #4970).
    fn read_shown_equation(&mut self, t: TemplateId, e: ElemId, p: RefId) {
        use crate::components::types::TypeKind;
        let own = self.rd.own_row(t, e).component_type;
        let TypeDecl::ListOf(entry) = own.type_decl() else {
            return;
        };
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return;
        }
        let Some(ty) = self.rd.ref_target_type(&self.ar, t, p).ok().flatten() else {
            return;
        };
        let Some(typing) = ty.typing() else {
            return;
        };
        if ty.def().default_prop.is_some() {
            return;
        }
        // What it shows, and whether that is a text.
        let shown = typing.stands_in.map(|si| {
            (
                si.prop(),
                PropType::Is(si.ty()).value_kind() == Some(ValueKind::Text),
            )
        });
        let name = match (entry.tag(), shown) {
            ("math", Some(("equation", _))) => "equation",
            ("math", Some((_, true))) if typing.kind == TypeKind::Object => "math",
            ("text", Some((prop, true))) => prop,
            _ => return,
        };
        if let Some(prop) = RefProp::named(ty, name) {
            self.ar.ref_mut(p).prop = Some(prop);
        }
    }

    /// Reference `p` of template `t` where it names a boolean, read as a
    /// point or as a number in one: a type mix, warned at it, and a
    /// reference naming nothing (VALUES-1.4, #4541). None for any other.
    fn blank_boolean(&mut self, t: TemplateId, p: RefId) -> Option<RefId> {
        if self.rd.ref_value_kind(&self.ar, t, p) != Some(ValueKind::Boolean) {
            return None;
        }
        let shown = crate::compile::display_of(self.rd.dast, &self.ar.refs[p.index()]);
        let message = crate::compile::read::boolean_as_number(&shown);
        // A `<boolean>` written in the list is warned at, as written: its
        // piece's reference was made by the compile, at no node.
        let plan = &self.ar.refs[p.index()];
        let at = match plan.steps.last() {
            Some(&Step::Elem(x)) if plan.node == NodeId::NONE => {
                let rt = self.rd.template_up(t, plan.hops);
                Some(self.rd.referent_row(rt, x).node)
            }
            _ => None,
        };
        let p = match at.filter(|&n| n != NodeId::NONE) {
            Some(node) => {
                let mut written = self.ar.refs[p.index()].clone();
                written.node = node;
                self.ar.push_ref(written)
            }
            None => p,
        };
        Some(self.ar.mix_ref(p, &message))
    }

    /// Piece `piece`, reference `p`, of list `e` of template `t`, where
    /// the list holds points, vectors or intervals and it names an object
    /// or notation with no value (a `<line>`, an `<atom>`, an `<m>`): a
    /// type mix, warned at it, and a reference naming nothing, a blank,
    /// as the list's tag makes it (#3263). None for anything else.
    fn blank_valueless(
        &mut self,
        t: TemplateId,
        e: ElemId,
        piece: &ListPiece,
        p: RefId,
    ) -> Option<RefId> {
        let own = self.rd.own_row(t, e).component_type;
        let what = crate::components::values::list::blanks_valueless(own)?;
        if let Some(q) = self.blank_boolean(t, p) {
            return Some(q);
        }
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let ty = self
            .rd
            .ref_target_type(&self.ar, t, p)
            .ok()
            .flatten()
            .filter(|ty| crate::components::values::boolean::valueless(ty.tag()))?;
        let node = match (piece, plan.steps.last()) {
            (ListPiece::Element(_), Some(&Step::Elem(x))) => {
                let rt = self.rd.template_up(t, plan.hops);
                self.rd.referent_row(rt, x).node
            }
            _ => plan.node,
        };
        let message = format!(
            "a <{}> is no {what}: it has no value a <{what}> can read. To read one of its properties, name it and write $name.prop",
            ty.tag()
        );
        if node != NodeId::NONE {
            self.ar.warn(node, "doenet-w0203", &message);
        }
        Some(self.nothing_ref(p))
    }

    /// Reference `p` of list `e` of template `t`, a list of numbers, where
    /// it names a point or a vector whole: no number, a blank with a
    /// warning at it, as a `<number>` makes it (LISTS-2.8, VALUES-1.4,
    /// #4971). None for any other.
    fn blank_point_among_numbers(
        &mut self,
        t: TemplateId,
        e: ElemId,
        piece: &ListPiece,
        p: RefId,
    ) -> Option<RefId> {
        let own = self.rd.own_row(t, e).component_type;
        if !matches!(own.type_decl(), TypeDecl::ListOf(x) if x.tag() == "number") {
            return None;
        }
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let ty = self.rd.ref_target_type(&self.ar, t, p).ok().flatten()?;
        if PropType::Is(ty).value_kind() != Some(ValueKind::Point) {
            return None;
        }
        let node = match (piece, plan.steps.last()) {
            (ListPiece::Element(_), Some(&Step::Elem(x))) => {
                let rt = self.rd.template_up(t, plan.hops);
                self.rd.referent_row(rt, x).node
            }
            _ => plan.node,
        };
        let message = format!(
            "a <{}> is no number: a <number> can't read its coordinates. To read one, name it and write $name.x",
            ty.tag()
        );
        if node != NodeId::NONE {
            self.ar.warn(node, "doenet-w0203", &message);
        }
        Some(self.nothing_ref(p))
    }

    /// The points of the repeat reference `p` names by names alone, one
    /// per iteration, each a reference to that iteration's point, when the
    /// repeat is a sequence of points whose count is written literally
    /// (`<repeatForSequence from="1" to="24">` of a `<point>`); None
    /// otherwise. A count that follows a value is no count to splice.
    pub(super) fn repeat_point_refs(&mut self, t: TemplateId, p: RefId) -> Option<Vec<RefId>> {
        let plan = self.ar.refs[p.index()].clone();
        if plan.prop.is_some() {
            return None;
        }
        let (st, se) = self.rd.read_target(&self.ar, t, p)?;
        let point = self
            .rd
            .point_per_iteration(st, se, crate::components::Role::ListPoint.ty())?;
        let row = self.rd.referent_row(st, se);
        let n = match tag_of(self.rd.dast, row) {
            Some("repeatForSequence") => self.rd.literal_sequence_count(row)?,
            // A repeat over one sequence counted literally (`for="$s"`).
            Some("repeat") => {
                let d = self.rd.dast;
                let [m] = super::repeat_literal::refs_of_for(d, row.attr_node(d, "for"))?[..]
                else {
                    return None;
                };
                let s = self.rd.plan_ref(&mut self.ar, st, row.name_scope, m).ok()?;
                let (qt, qe) = self.rd.read_target(&self.ar, st, s)?;
                let seq = self.rd.referent_row(qt, qe);
                if tag_of(d, seq) != Some("sequence") {
                    return None;
                }
                self.rd.literal_sequence_count(seq)?
            }
            _ => return None,
        };
        if !(n.is_finite() && n >= 0.0 && n <= crate::limits::MAX_VEC_IN as f64) {
            return None;
        }
        let mut out = Vec::with_capacity(n as usize);
        for k in 1..=n as i64 {
            let mut q = plan.clone();
            q.steps.push(Step::Iter(IndexPlan::constant(k)));
            q.steps.push(Step::Elem(point));
            out.push(self.ar.push_ref(q));
        }
        Some(out)
    }

    /// The one component each iteration of the repeat reference `p`
    /// names holds (a `<line>` in each), with its type, and one reference
    /// per iteration when its count is written literally and at most
    /// `cap`; no references when it isn't, or follows a value (which no
    /// reader of a fixed number of them may read whole). None for a
    /// reference to anything else, or a repeat whose iterations hold other
    /// than one component.
    pub(super) fn repeat_object_refs(
        &mut self,
        t: TemplateId,
        p: RefId,
        cap: usize,
    ) -> Option<(ComponentType, Option<Vec<RefId>>)> {
        let (row, x, ty) = self.repeat_object(t, p)?;
        let d = self.rd.dast;
        // Its count, written literally and within `cap`; else no count
        // known to fit, and no references.
        let n = match tag_of(d, row) {
            Some("repeatForSequence") => self
                .rd
                .literal_sequence_count(row)
                .filter(|n| n.is_finite() && *n >= 0.0 && *n <= cap as f64),
            // One whose iterations DoenetML fixes (`for="1 2"`, #5093).
            _ => self
                .rd
                .read_target(&self.ar, t, p)
                .and_then(|(st, se)| self.rd.iterations_at_load(st, se))
                .map(|n| n as f64)
                .filter(|n| *n >= 0.0 && *n <= cap as f64),
        };
        let Some(n) = n else {
            return Some((ty, None));
        };
        let refs = self.object_of_each(p, x, n as usize);
        Some((ty, Some(refs)))
    }

    /// The first `n` of the one component each iteration of the repeat
    /// reference `p` names holds, whatever its count, with its type: past
    /// the count, the missing value. None as for
    /// [`Self::repeat_object_refs`].
    pub(super) fn first_repeat_objects(
        &mut self,
        t: TemplateId,
        p: RefId,
        n: usize,
    ) -> Option<(ComponentType, Vec<RefId>)> {
        let (_, x, ty) = self.repeat_object(t, p)?;
        Some((ty, self.object_of_each(p, x, n)))
    }

    /// The repeat reference `p` names, and the one component each of its
    /// iterations holds, with its type.
    fn repeat_object(&self, t: TemplateId, p: RefId) -> Option<(&'a Elem, ElemId, ComponentType)> {
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let (st, se) = self.rd.read_target(&self.ar, t, p)?;
        let row = self.rd.referent_row(st, se);
        let Body::Repeat { template } = row.body else {
            return None;
        };
        if !matches!(
            row.component_type.structure_kind(),
            Some(crate::components::StructureKind::Repeat { .. })
        ) {
            return None;
        }
        let d = self.rd.dast;
        let mut one = None;
        for ch in self.rd.template_children(template) {
            match *ch {
                Child::Elem(x) if one.is_none() => one = Some(x),
                Child::Text(s) if d.strings.get(s).trim().is_empty() => {}
                _ => return None,
            }
        }
        let x = one?;
        Some((row, x, self.rd.own_row(template, x).component_type))
    }

    /// A reference to component `x` of each of the first `n` iterations of
    /// the repeat `p` names.
    fn object_of_each(&mut self, p: RefId, x: ElemId, n: usize) -> Vec<RefId> {
        let plan = self.ar.refs[p.index()].clone();
        (1..=n as i64)
            .map(|k| {
                let mut q = plan.clone();
                q.steps.push(Step::Iter(IndexPlan::constant(k)));
                q.steps.push(Step::Elem(x));
                self.ar.push_ref(q)
            })
            .collect()
    }

    /// A piece of a point list, `(a, b)`, `⟨a, b⟩` or arithmetic over such
    /// (`(1,2)+(1,1)`, LISTS-1.6), as its two coordinates.
    fn piece_point(&mut self, t: TemplateId, toks: &[Token], text: &str) -> Result<[Source; 2]> {
        let bad = || Error::BadMath {
            text: text.to_string(),
            reason: crate::error::NO_PAIR.into(),
        };
        let Some(entries) = crate::compile::ir::expr::vector_entries(toks) else {
            let [x, y] = self
                .rd
                .vector_point(&mut self.ar, t, toks)?
                .ok_or_else(bad)?;
            return Ok([x, y].map(|c| self.rd.plan_vector_coord(&mut self.ar, t, c)));
        };
        if entries.len() != 2 {
            return Err(bad());
        }
        self.rd
            .point_from_entries(&mut self.ar, t, &entries, MathSrc(&[]))
    }

    /// The template the last step of reference `p` of template `t` is in:
    /// past an index into a repeat, an iteration's; past the pick of a
    /// select of one option, that option's. None where no one template is.
    fn last_step_in(&self, t: TemplateId, p: RefId) -> Option<TemplateId> {
        let plan = &self.ar.refs[p.index()];
        let mut at = self.rd.template_up(t, plan.hops);
        let mut last = None;
        for step in &plan.steps {
            match step {
                Step::Elem(x) => last = Some(*x),
                Step::Iter(_) => {
                    let Body::Repeat { template } = self.rd.own_row(at, last?).body else {
                        return None;
                    };
                    (at, last) = (template, None);
                }
                Step::Item(Collection::Picks, _) => {
                    let Body::Choice(cid) = self.rd.own_row(at, last?).body else {
                        return None;
                    };
                    let [only] = self.rd.choice(cid).branches[..] else {
                        return None;
                    };
                    (at, last) = (only, None);
                }
                Step::InOption(b) => (at, last) = (*b, None),
                _ => return None,
            }
        }
        Some(at)
    }

    /// Bare reference `p`, planned from template `t`, to a wrapper of one,
    /// as a reference to the component the wrapper stands for (ACTIONS-1.6,
    /// LISTS-2.4); None for any other reference.
    pub(in crate::compile) fn through_one(&mut self, t: TemplateId, p: RefId) -> Option<RefId> {
        let mut plan = self.ar.refs[p.index()].clone();
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return None;
        }
        let &Step::Elem(mut x) = plan.steps.last()? else {
            return None;
        };
        let rt = self.last_step_in(t, p)?;
        let before = plan.steps.len();
        while let Some(k) = self.rd.one_held(rt, x) {
            plan.steps.push(Step::Elem(k));
            x = k;
        }
        (plan.steps.len() > before).then(|| self.ar.push_ref(plan))
    }

    /// Bare reference `p`, planned from template `t`, as an action's
    /// target: [`through_one`](Self::through_one), then, at a reactive
    /// choice (a `<conditionalContent>`) each of whose cases holds one
    /// element, all of one type, the one its chosen case holds, read
    /// through its interface (ACTIONS-1.3, ACTIONS-1.6; ADR 0076 §5).
    pub(in crate::compile) fn target_through_one(
        &mut self,
        t: TemplateId,
        p: RefId,
    ) -> Option<RefId> {
        let q = self.through_one(t, p);
        let mut plan = self.ar.refs[q.unwrap_or(p).index()].clone();
        if plan.prop.is_some() || !plan.entries.is_empty() {
            return q;
        }
        let Some(&Step::Elem(x)) = plan.steps.last() else {
            return q;
        };
        let Some(cid) = self
            .last_step_in(t, p)
            .and_then(|rt| self.rd.reactive_choice_of_ones_from(rt, x, 1))
        else {
            return q;
        };
        plan.steps.push(Step::Iface(cid, Box::new([])));
        Some(self.ar.push_ref(plan))
    }

    /// Plan `p`, which names a value list, with entry `k` taken: `$p[k]`.
    pub(super) fn entry_ref(&mut self, t: TemplateId, p: RefId, k: usize) -> RefId {
        // Entry `k` of the list a choice shows, or its branches name.
        let whole = &self.ar.refs[p.index()];
        let named = whole.prop.is_none()
            && whole.entries.is_empty()
            && matches!(whole.steps.last(), Some(Step::Iface(_, path)) if !path.is_empty());
        if named
            || self.lists_shown(p) == Some(true)
            || [false, true].into_iter().any(|points| {
                matches!(
                    self.choice_entries(t, p, &mut Vec::new(), points),
                    ChoiceItem::Entries(_)
                )
            })
        {
            let whole = self.shown_list(t, p);
            if let Ok(Some(ty)) = self.rd.ref_target_type(&self.ar, t, whole) {
                let mut plan = self.ar.refs[whole.index()].clone();
                plan.prop = Some(RefProp::of(ty, PropSel::At(PropAt::List)));
                plan.entries.push(EntryIndex {
                    index: IndexPlan::constant(k as i64),
                    width: ty.list_width().max(1) as u8,
                });
                return self.ar.push_ref(plan);
            }
        }
        if let Some((.., coords)) = self.vertex_coordinates(t, p)
            && let Some(one) = coords.into_iter().nth(k.wrapping_sub(1))
        {
            return self.ar.push_ref(one);
        }
        // Entry `k` of a point's `xs` (#2989) is its coordinate `k`, by
        // position, which a write reaches as the point's own.
        if let Some(rp) = self.ar.refs[p.index()].prop
            && rp.sel.is_list_parts()
            && self.ar.refs[p.index()].entries.is_empty()
            && let Some(&part) = rp.sel.parts().get(k.wrapping_sub(1))
        {
            let mut one = self.ar.refs[p.index()].clone();
            one.prop = Some(RefProp::of(
                rp.of,
                PropSel::At(PropAt::Position(part as usize)),
            ));
            return self.ar.push_ref(one);
        }
        // Entry `k` of an answer's whole record is its response `k`.
        if let Some(one) = self.rd.record_entry(&self.ar, t, p, k) {
            return self.ar.push_ref(one);
        }
        // Entry `k` of the words an attribute writes is that word.
        if self.numbers_written(t, p).is_some() {
            let mut plan = self.ar.refs[p.index()].clone();
            plan.entries.push(EntryIndex {
                index: IndexPlan::constant(k as i64),
                width: EntryIndex::IN_HANDLE,
            });
            return self.ar.push_ref(plan);
        }
        // Entry `k` of one iteration's list, or of one gathered.
        let ty = match self.indexed_list(t, p, false) {
            Some((rt, x)) => Some(self.rd.referent_row(rt, x).component_type),
            None => self
                .gathered_type(t, p)
                .filter(|ty| ty.live_len().is_some()),
        };
        if let Some(ty) = ty {
            let mut plan = self.ar.refs[p.index()].clone();
            plan.prop = Some(RefProp::of(ty, PropSel::At(PropAt::List)));
            plan.entries.push(EntryIndex {
                index: IndexPlan::constant(k as i64),
                width: ty.list_width().max(1) as u8,
            });
            return self.ar.push_ref(plan);
        }
        // An entry of a wrapper of one is its component's (LISTS-2.4).
        let p = self.through_one(t, p).unwrap_or(p);
        // An entry of a math's `list` is that entry of what it holds.
        if is_entries_list(self.ar.refs[p.index()].prop) {
            let mut plan = self.ar.refs[p.index()].clone();
            plan.prop = None;
            let whole = self.ar.push_ref(plan);
            if let Ok(q) = self.rd.plan_entry(&mut self.ar, t, whole, k as i64) {
                return q;
            }
            // Of a value it holds in no cells of its own (a `<round>` of a
            // tuple): that entry inside the value (#4872).
            let mut plan = self.ar.refs[p.index()].clone();
            plan.entries.push(EntryIndex {
                index: IndexPlan::constant(k as i64),
                width: EntryIndex::IN_HANDLE,
            });
            return self.ar.push_ref(plan);
        }
        let mut plan = self.ar.refs[p.index()].clone();
        // A `<functionIterates>`' entry `k` is entry `k` inside the list
        // its iterates (or them after its initial value) hold.
        if let Some(x) = plan.steps.iter().rev().find_map(|s| match s {
            Step::Elem(x) => Some(*x),
            _ => None,
        }) {
            let ty = self
                .rd
                .referent_row(self.rd.template_up(t, plan.hops), x)
                .component_type;
            if iterates_first(ty, plan.prop).is_some() {
                if plan.prop.is_none() {
                    let at = function_iterates_at().iterates;
                    plan.prop = Some(RefProp::of(ty, PropSel::At(PropAt::Position(at))));
                }
                plan.entries.push(EntryIndex {
                    index: IndexPlan::constant(k as i64),
                    width: EntryIndex::IN_HANDLE,
                });
                return self.ar.push_ref(plan);
            }
        }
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
        let of_points = self
            .rd
            .read_target(&self.ar, t, p)
            .is_some_and(|(rt, x)| self.rd.orders_only_points(rt, x));
        let width = if of_points {
            2
        } else {
            plan.prop.map_or(1, |rp| match rp.sel {
                // A named sequence's entries are its own, one value each or
                // points, whatever the type's list holds (a cobweb's
                // `correctVertices`, beside its vertices).
                PropSel::At(PropAt::Sequence(i)) => {
                    crate::components::ListShape::new(rp.of, None).sequence_width(i) as u8
                }
                _ => rp.of.list_width().max(1) as u8,
            })
        };
        plan.entries.push(EntryIndex {
            index: IndexPlan::constant(k as i64),
            width,
        });
        self.ar.push_ref(plan)
    }

    /// Math text with references inside its brackets (`($a, 2)`) as an
    /// expression, its references its leaves.
    fn piece_math(&mut self, t: TemplateId, e: ElemId, frags: &[PieceFrag]) -> Result<ExprId> {
        let mut toks = Vec::new();
        // The text of each, a reference's filled in once it is known.
        let mut texts = Vec::new();
        for frag in frags {
            match frag {
                PieceFrag::Text(text) => {
                    crate::compile::ir::expr::tokenize(text, &mut toks).map_err(|reason| {
                        Error::BadMath {
                            text: text.clone(),
                            reason,
                        }
                    })?;
                    texts.push(Ok(text));
                }
                PieceFrag::Ref(p) => {
                    texts.push(Err(toks.len()));
                    toks.push(Token::Cell(*p));
                }
            }
        }
        for i in 0..toks.len() {
            if let Some(q) = self.rd.list_beside(&mut self.ar, t, &toks, i) {
                toks[i] = Token::Cell(q);
            }
        }
        let mut spelled = String::new();
        for text in texts {
            match text {
                Ok(text) => spelled.push_str(text),
                Err(i) => {
                    if let Token::Cell(p) = toks[i] {
                        spelled.push(' ');
                        spelled.push_str(&crate::sym::engine::leaf_name(p.get(), false));
                        spelled.push(' ');
                    }
                }
            }
        }
        // A list in the piece's brackets is its items there, as in a
        // `<math>`'s (LISTS-2.9).
        crate::compile::read::note_brackets(&mut self.ar, &toks);
        let id = self.rd.parse_tokens(&mut self.ar, &toks, MathSrc(&[]))?;
        let text = match self.piece_read_opts(t, e, frags) {
            Some(opts) => SymText::SpelledAs(spelled, Box::new(opts)),
            None => SymText::Spelled(spelled),
        };
        self.ar.sym_text.insert(id, text);
        Ok(id)
    }

    /// How element `e`, a list, reads the text of its items: as its own
    /// attributes say, and a matrix's row or column as its matrix's do.
    pub(super) fn read_opts_of(&self, t: TemplateId, e: ElemId) -> Option<crate::sym::ParseOpts> {
        self.rd.list_read_opts(&self.line_settings_writers(t, e))
    }

    /// [`Self::settings_writers`] of list `e`, then, for a matrix's row or
    /// column, those of its matrix (#5364).
    fn line_settings_writers(&self, t: TemplateId, e: ElemId) -> Vec<NodeId> {
        let mut writers = self.settings_writers(t, e);
        // A copy's row is read as the copy says, where that says
        // (INHERITANCE-1.8, COPIES-1.1).
        let ((at, ae), _) = self.sits(t, e);
        if let Some((mt, me)) = self.matrix_of_line(at, ae) {
            writers.extend(self.settings_writers(mt, me));
        }
        writers
    }

    /// What the composite piece `p` of a matrix holds, each as if written
    /// in its place (PLACEMENT-1.1, #5381): what a group, the options of a
    /// select, the cases of a conditional and a repeat of a known count
    /// hold, in order. None for a piece that holds no row or column; an
    /// error for one that holds anything beside them this can't place.
    pub(super) fn placed_lines(&mut self, t: TemplateId, p: RefId) -> Result<Option<Vec<Placed>>> {
        let plan = self.ar.refs[p.index()].clone();
        // One pick of a select of several comes on its own.
        let (steps, pick) = match &plan.steps[..] {
            [steps @ .., Step::Item(Collection::Picks, index)] => (steps, index.constant_value()),
            steps => (steps, None),
        };
        let elems = steps.iter().all(|s| matches!(s, Step::Elem(_)));
        let Some(&Step::Elem(x)) = steps.last() else {
            return Ok(None);
        };
        if plan.prop.is_some() || !plan.entries.is_empty() || !elems || plan.hops != 0 {
            return Ok(None);
        }
        let mut placing = Placing::default();
        let whole = if steps.len() == plan.steps.len() {
            self.place_within(t, p, (t, x), &[], &mut placing)
        } else {
            let Body::Choice(cid) = self.rd.own_row(t, x).body else {
                return Ok(None);
            };
            let Some(pick) = pick else { return Ok(None) };
            let mut plan = plan.clone();
            plan.steps.pop();
            let select = self.ar.push_ref(plan);
            self.place_pick(t, select, cid, pick, &[], &mut placing)
        };
        let out = placing.placed;
        if !out.iter().any(|placed| placed.line.is_some()) {
            return Ok(None);
        }
        if !whole {
            return Err(Error::Unsupported(
                "rows or columns of a <matrix> beside text, a reference or a <repeat> of a length a value gives, in a <group>, a <select> or a <conditionalContent>".into(),
            ));
        }
        Ok(Some(out))
    }

    /// Adds to `out` what element `x` of template `at`, which `p` names,
    /// holds ([`Self::placed_lines`]), there while each of `cases` is the
    /// case shown. False where some of it can't be placed.
    pub(super) fn place_within(
        &mut self,
        t: TemplateId,
        p: RefId,
        (at, x): (TemplateId, ElemId),
        cases: &[(RefId, usize)],
        out: &mut Placing,
    ) -> bool {
        use crate::components::StructureKind;
        let row = self.rd.own_row(at, x);
        let ty = row.component_type;
        if ty.is_aside() {
            return true;
        }
        let line =
            |ty: ComponentType| (ty.def().flags.internal && ty.lists_entries()).then_some(ty);
        match (&row.body, ty.structure_kind()) {
            (Body::Choice(cid), _) => {
                let def = self.rd.choice(*cid);
                let (reactive, branches) = (def.reactive, def.branches.clone());
                let picks = match (reactive, def.num_to_select) {
                    (true, _) => 1,
                    (false, Some(n)) => n as usize,
                    (false, None) => return false,
                };
                let shown = match (reactive, ty.choice_prop()) {
                    (true, Some(prop)) => {
                        let mut plan = self.ar.refs[p.index()].clone();
                        plan.prop = Some(RefProp::of(ty, PropSel::At(PropAt::Position(prop))));
                        Some(self.ar.push_ref(plan))
                    }
                    (true, None) => return false,
                    (false, _) => None,
                };
                let mut whole = true;
                if !reactive {
                    for pick in 1..=picks as i64 {
                        whole &= self.place_pick(t, p, *cid, pick, cases, out);
                    }
                    return whole;
                }
                for (i, &b) in branches.iter().enumerate() {
                    let mut cases = cases.to_vec();
                    cases.extend(shown.map(|shown| (shown, i + 1)));
                    let steps = [
                        Step::Item(Collection::Picks, IndexPlan::constant(i as i64 + 1)),
                        Step::InOption(b),
                    ];
                    let held = self.rd.template_children(b);
                    whole &= self.place_children(t, p, (b, held), &steps, &cases, out);
                }
                whole
            }
            (Body::Plain, Some(StructureKind::Transparent { choice: None })) => {
                let held = &row.children;
                self.place_children(t, p, (at, held), &[], cases, out)
            }
            (Body::Repeat { template }, _) => {
                let held = self.rd.template_children(*template);
                let of_each = self.repeat_object_refs(t, p, crate::limits::MAX_VEC_IN);
                // One whose length a value gives: as many as are read of
                // it, each missing past the length.
                if out.live > 0
                    && !matches!(of_each, Some((_, Some(_))))
                    && self.rd.iterations_at_load(at, x).is_none()
                {
                    let Some(prop) = ty.count_prop() else {
                        return false;
                    };
                    let mut count = self.ar.refs[p.index()].clone();
                    count.prop = Some(RefProp::of(ty, PropSel::At(PropAt::Position(prop))));
                    out.counts.push(self.ar.push_ref(count));
                    let before = out.placed.len();
                    let whole = (1..=out.live as i64).all(|k| {
                        let steps = [Step::Iter(IndexPlan::constant(k))];
                        self.place_children(t, p, (*template, held), &steps, cases, out)
                    });
                    for placed in &mut out.placed[before..] {
                        placed.picked = true;
                    }
                    return whole;
                }
                match of_each {
                    // A conditional, a group or another repeat in each.
                    Some((ty, Some(refs))) if ty.structure_kind().is_some() => {
                        let one = self.repeat_object(t, p).map(|(_, one, _)| one);
                        one.is_some_and(|one| {
                            (refs.into_iter())
                                .all(|q| self.place_within(t, q, (*template, one), cases, out))
                        })
                    }
                    Some((ty, Some(refs))) => {
                        let at = self
                            .repeat_object(t, p)
                            .map_or((at, x), |(_, one, _)| (*template, one));
                        out.placed.extend(refs.into_iter().map(|p| Placed {
                            piece: p,
                            at,
                            line: line(ty),
                            picked: false,
                            cases: cases.to_vec(),
                        }));
                        true
                    }
                    Some((ty, None)) if line(ty).is_some() => {
                        // Told as rows this can't place.
                        out.placed.push(Placed {
                            piece: p,
                            at: (at, x),
                            line: line(ty),
                            picked: false,
                            cases: cases.to_vec(),
                        });
                        false
                    }
                    Some(_) => false,
                    // Several components in each iteration.
                    None => {
                        let Some(n) = self.rd.iterations_at_load(at, x) else {
                            return false;
                        };
                        (1..=n).all(|k| {
                            let steps = [Step::Iter(IndexPlan::constant(k))];
                            self.place_children(t, p, (*template, held), &steps, cases, out)
                        })
                    }
                }
            }
            _ => {
                out.placed.push(Placed {
                    piece: p,
                    at: (at, x),
                    line: line(ty),
                    picked: false,
                    cases: cases.to_vec(),
                });
                true
            }
        }
    }

    /// [`Self::place_within`] of what pick `pick`, from 1, of the select `p`
    /// names holds, whichever option that is.
    fn place_pick(
        &mut self,
        t: TemplateId,
        p: RefId,
        cid: ChoiceId,
        pick: i64,
        cases: &[(RefId, usize)],
        out: &mut Placing,
    ) -> bool {
        let before = out.placed.len();
        let mut whole = true;
        for b in self.rd.choice(cid).branches.clone() {
            let steps = [
                Step::Item(Collection::Picks, IndexPlan::constant(pick)),
                Step::InOption(b),
            ];
            let held = self.rd.template_children(b);
            whole &= self.place_children(t, p, (b, held), &steps, cases, out);
        }
        for placed in &mut out.placed[before..] {
            placed.picked = true;
        }
        whole
    }

    /// [`Self::place_within`] of each of the children `held` of template
    /// `at`, reached from `p` by `steps`.
    fn place_children(
        &mut self,
        t: TemplateId,
        p: RefId,
        (at, held): (TemplateId, &[Child]),
        steps: &[Step],
        cases: &[(RefId, usize)],
        out: &mut Placing,
    ) -> bool {
        let mut whole = true;
        for child in held {
            whole &= match *child {
                Child::Text(s) => self.rd.dast.strings.get(s).trim().is_empty(),
                Child::Macro(_) => false,
                Child::Elem(x) => {
                    let mut plan = self.ar.refs[p.index()].clone();
                    plan.steps.extend(steps.iter().cloned());
                    plan.steps.push(Step::Elem(x));
                    let q = self.ar.push_ref(plan);
                    self.place_within(t, q, (at, x), cases, out)
                }
            };
        }
        whole
    }

    /// The entries of the row or column of a matrix `p` names in a case or
    /// an option ([`Self::placed_lines`]), and whether a value gives how many
    /// of them it has: the first `cap`, then. None where that isn't known.
    pub(super) fn placed_entries(
        &mut self,
        t: TemplateId,
        p: RefId,
        cap: usize,
    ) -> Option<(Vec<ListEntry>, bool)> {
        let mut at = t;
        let mut last = None;
        for step in &self.ar.refs[p.index()].steps {
            match step {
                Step::InOption(b) => at = *b,
                Step::Elem(x) => last = Some(*x),
                // What an iteration holds is in the repeat's template.
                Step::Iter(_) => {
                    let Body::Repeat { template } = self.rd.own_row(at, last?).body else {
                        return None;
                    };
                    at = template;
                }
                _ => {}
            }
        }
        let &Step::Elem(elem) = self.ar.refs[p.index()].steps.last()? else {
            return None;
        };
        let target = FixedTarget {
            template: at,
            elem,
            // As if written in the matrix: whether it is there is told apart.
            named: true,
        };
        let ty = self.rd.own_row(at, elem).component_type;
        let live = ty.live_len().is_some();
        let n = match self.splice_at(p, target, &mut Vec::new(), false) {
            _ if live => cap,
            Splice::Entries(n) => n,
            Splice::Value | Splice::Nothing => return None,
        };
        let entry = |k: usize| {
            let mut plan = self.ar.refs[p.index()].clone();
            plan.prop = Some(RefProp::of(ty, PropSel::At(PropAt::List)));
            plan.entries.push(EntryIndex {
                index: IndexPlan::constant(k as i64),
                width: ty.list_width().max(1) as u8,
            });
            ListEntry::Ref(self.ar.push_ref(plan))
        };
        Some(((1..=n).map(entry).collect(), live))
    }

    /// The matrix element `e` is a row or a column of; none for another.
    fn matrix_of_line(&self, t: TemplateId, e: ElemId) -> Option<(TemplateId, ElemId)> {
        // A line of a matrix is a list its matrix alone makes.
        if !self.rd.own_row(t, e).component_type.def().flags.internal {
            return None;
        }
        // Through what it may be placed by (PLACEMENT-1.1, #5381).
        let mut around = self.rd.enclosing_row(t, e);
        while let Some((at, ae, row)) = around {
            if row.component_type.def().flags.matrix {
                return Some((at, ae));
            }
            if row.component_type.structure_kind().is_none() {
                break;
            }
            around = self.rd.enclosing_row(at, ae);
        }
        None
    }

    /// How a math list's entry mixing text and references, `frags`, is
    /// read (#2986): as its list's `splitSymbols` and `functionSymbols`
    /// say, as its text entries are, with the references its
    /// `referencesAreFunctionSymbols` names function symbols. None for an
    /// entry of another element's list, or read by default.
    fn piece_read_opts(
        &self,
        t: TemplateId,
        e: ElemId,
        frags: &[PieceFrag],
    ) -> Option<crate::sym::ParseOpts> {
        use crate::compile::spell_math;
        let row = self.rd.own_row(t, e);
        if row.component_type.list_entry() != Some(crate::components::EntryKind::Math)
            && !row.component_type.def().flags.matrix
        {
            return None;
        }
        let d = self.rd.dast;
        let mut opts = self.read_opts_of(t, e).unwrap_or_default();
        // Its own, else the matrix's of a row or a column (#5364).
        if let Some(a) = (self.line_settings_writers(t, e).into_iter())
            .find_map(|n| d.attr(n, "referencesAreFunctionSymbols"))
        {
            let listed: Vec<String> = d
                .attr_children(a)
                .iter()
                .filter(|&&n| d.kind(n) == NodeKind::Macro)
                .map(|&n| spell_math(d, &[n]))
                .collect();
            opts.ref_functions = frags
                .iter()
                .filter_map(|f| match f {
                    PieceFrag::Ref(p) => Some(self.ar.refs[p.index()].node),
                    PieceFrag::Text(_) => None,
                })
                .enumerate()
                .filter(|&(_, n)| n != NodeId::NONE && listed.contains(&spell_math(d, &[n])))
                .map(|(i, _)| i as u32)
                .collect();
        }
        (!opts.is_default()).then_some(opts)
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
/// A `<functionIterates>`' props, by position.
fn function_iterates_at() -> crate::components::prop::function_iterates::Props<usize> {
    crate::components::prop::function_iterates::Props::AT
}

/// For a `<functionIterates>` of type `ty`, read by `prop`: how many
/// entries come before its iterates, 0 for its `iterates` (its default
/// prop) and 1 for its `allIteratesWithInitial`; None for another prop
/// or type.
fn iterates_first(ty: ComponentType, prop: Option<RefProp>) -> Option<usize> {
    if ty.def().machinery != Some(crate::components::Machinery::FunctionIterates) {
        return None;
    }
    let at = function_iterates_at();
    match prop {
        None => Some(0),
        Some(rp) if rp.of != ty => None,
        Some(rp) if rp.sel == PropSel::At(PropAt::Position(at.iterates)) => Some(0),
        Some(rp) if rp.sel == PropSel::At(PropAt::Position(at.allIteratesWithInitial)) => Some(1),
        _ => None,
    }
}

/// Whether elements of type `ty` are lists of values, of points when
/// `points`: a math holding a tuple is none.
pub(in crate::compile) fn is_value_list(ty: ComponentType, points: bool) -> bool {
    (ty.def().static_count.is_some()
        || ty.def().counted_entries.is_some()
        || ty.def().children.kind == crate::components::ChildrenKind::List
            && ty.list_from_children().is_some())
        && ty
            .list_entry()
            .is_some_and(|k| (k == crate::components::EntryKind::Point) == points)
}

/// Whether the entries of a list of type `ty` are what it is written with,
/// in that order: a list of values, not one that orders or computes them.
pub(in crate::compile) fn in_written_order(ty: ComponentType) -> bool {
    use crate::components::Role;
    [
        Role::NumberValues,
        Role::MathValues,
        Role::TextValues,
        Role::BooleanValues,
        Role::PointValues,
        Role::CappedNumberValues,
        Role::CappedMathValues,
        Role::CappedTextValues,
        Role::CappedBooleanValues,
        Role::CappedPointValues,
        Role::ItemList,
    ]
    .into_iter()
    .any(|role| ty.plays(role))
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

/// Whether an element child of type `child` is an entry's row of type
/// `row` as it stands: one of the row's type, or the value tag the row
/// holds the value of (a `<math>` for a math value, a `<number>` for a
/// number, a `<text>`, a `<boolean>`), so the entry the author wrote is
/// drawn as written, hidden where it is hidden (LISTS-1.5), and its props
/// are an index's (`$l[1].hide`).
fn stands_as_row(child: ComponentType, row: ComponentType) -> bool {
    use crate::components::Role;
    child == row
        || matches!(
            (child.tag(), row),
            ("math", r) if r == Role::MathValue.ty()
        )
        || matches!((child.tag(), row), ("number", r) if r == Role::Value.ty())
        || matches!((child.tag(), row), ("text", r) if r == Role::TextValue.ty())
        || matches!((child.tag(), row), ("boolean", r) if r == Role::BooleanValue.ty())
}

/// The tag element `row` is written as: a rebuilt copy's, its source's;
/// None for one the compiler made.
pub(super) fn tag_of<'d>(d: &'d crate::dast::Dast, row: &Elem) -> Option<&'d str> {
    let node = if row.source() != NodeId::NONE {
        row.source()
    } else {
        row.node
    };
    (!node.is_none() && d.kind(node) == NodeKind::Element).then(|| d.str(node))
}

/// Whether `prop` is a math's derived `list`, the list of its entries.
fn is_entries_list(prop: Option<RefProp>) -> bool {
    matches!(prop, Some(RefProp { sel: PropSel::Derived { op, .. }, .. })
    if matches!(
        crate::components::derived::DERIVED[op as usize].spec,
        crate::program::OpSpec::Sym(SymKind::EntriesList)
    ))
}
