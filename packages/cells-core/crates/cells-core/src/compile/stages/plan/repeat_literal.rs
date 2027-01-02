//! `<repeat for="1 2 3">`: a repeat over a literal list in its `for`, an
//! anonymous static list (ADR 0074). The parser's normalizer has made each
//! piece an element of the repeat's `type` (`<math>1</math>`, by default
//! math, or `number`, `text`, `boolean`), or left a lone reference as it
//! is. One iteration per piece; the item `valueName` names is a value of
//! that type, the piece the iteration's position names.

use super::iterates::{repeat_products, repeat_values};
use super::lists::Setting;
use super::repeat_group::is_plain_group;
use super::{ListEntry, LiveCount, Planning, is_value_list};
use crate::compile::ir::record::ListPiece;
use crate::compile::read::SourceReader;
use crate::compile::*;
use crate::components::EntryKind;

/// How the items of a collection only the run counts are read.
enum LiveItems {
    /// One component each iteration of a repeat of the first type holds,
    /// this element of its body, of this type.
    Iterations(ComponentType, ElemId, ComponentType),
    /// What a collect of the first type gathers, of the second.
    Gathered(ComponentType, ComponentType),
    /// The entries of a value (a list input's, a text's words): how many it
    /// has, how wide a step to one is, and what they are.
    Counted(RefProp, u8, EntryKind),
    /// The entries of a list of this type, named by an index or not.
    Listed(ComponentType, bool),
    /// What a conditional of one case shows, one value or nothing: its
    /// `choice`, 1 while it shows it and 0 while nothing (VALUES-2.5).
    Shown(RefId),
}

/// A collection among the items of a `for` whose own items only the run
/// counts: the reference to it, and how they are read.
struct LiveSpan {
    p: RefId,
    items: LiveItems,
}

/// The most values written in a `for`: each iteration chooses its own among
/// them with one operator.
pub(super) const MOST_VALUES: usize = crate::limits::MAX_WIDE_VEC_IN - 1;

/// The kind of value a `<repeat>` whose `for` is a literal list iterates
/// over: by its pieces' tag, else its `type` (math by default, as the
/// normalizer reads it); None when `for` is one reference (`$l`) or
/// absent. Reads `type`, so the attribute is not refused as unread.
pub(in crate::compile) fn literal_for(rd: &SourceReader<'_>, row: &Elem) -> Option<EntryKind> {
    let d = rd.dast;
    if let Some(kind) = typed_sequence(rd, row) {
        return Some(kind);
    }
    let el = row.attr_node(d, "for");
    let a = d.attr_peek(el, "for")?;
    // Pieces the normalizer made elements; a lone reference, or references
    // alone, it leaves as written.
    let pieces = d.attr_children(a);
    if !pieces.iter().any(|&n| d.kind(n) == NodeKind::Element) {
        return None;
    }
    let kind = |tag: &str| match tag {
        "number" => EntryKind::Number,
        "text" => EntryKind::Text,
        "boolean" => EntryKind::Boolean,
        _ => EntryKind::Math,
    };
    let written = d
        .attr(row.attr_node(d, "type"), "type")
        .and_then(|t| rd.attr_text(t));
    Some(
        match pieces.iter().find(|&&n| d.kind(n) == NodeKind::Element) {
            Some(&n) => kind(d.str(n)),
            None => kind(written.as_deref().unwrap_or("math").trim()),
        },
    )
}

/// Whether the parser says the brackets in the `for` of the `<repeat>` at
/// `row` don't all match (`doenet-i0058`), so it split it ignoring them.
/// The parser's node for it is written inside the repeat; nodes are
/// written after what they hold, so it is among the repeat's nodes and not
/// among those of a repeat inside it.
pub(in crate::compile) fn for_brackets_unmatched(d: &crate::dast::Dast, row: &Elem) -> bool {
    let n = row.node;
    if n == NodeId::NONE || d.kind(n) != NodeKind::Element {
        return false;
    }
    let holds = |m: NodeId, e: NodeId| first_node(d, m) <= e && e < m;
    let Some(said) = d
        .parse_errors()
        .iter()
        .find(|e| repeat_for_brackets_warning(e) && holds(n, e.node))
    else {
        return false;
    };
    let inner = |m: NodeId| {
        d.kind(m) == NodeKind::Element
            && d.str(m).eq_ignore_ascii_case("repeat")
            && holds(m, said.node)
    };
    !(said.node.index() + 1..n.index()).any(|k| inner(NodeId::new(k as u32)))
}

/// Whether parser's node `e` says the brackets in the `for` of a
/// `<repeat>` of maths don't all match: a warning, which the error at
/// that `for` replaces ([`for_brackets_unmatched`]).
pub(in crate::compile) fn repeat_for_brackets_warning(e: &crate::dast::ParseError) -> bool {
    e.code.as_deref() == Some("doenet-i0058")
        && e.severity == crate::dast::Severity::Warning
        && e.args
            .iter()
            .any(|(k, v)| k == "componentType" && v.eq_ignore_ascii_case("repeat"))
}

/// The first node of the subtree at `n`, its attributes' included.
fn first_node(d: &crate::dast::Dast, n: NodeId) -> NodeId {
    let attrs = d.attrs(n).flat_map(|a| d.attr_children(a).iter().copied());
    let kids = d.children(n).iter().copied().chain(attrs);
    kids.min().map_or(n, |k| first_node(d, k).min(k))
}

/// The references of a `<repeat>`'s `for` when it is references and
/// nothing else, one or several.
pub(in crate::compile) fn refs_of_for(d: &crate::dast::Dast, el: NodeId) -> Option<Vec<NodeId>> {
    let a = d.attr_peek(el, "for")?;
    let mut macros = Vec::new();
    for &n in d.attr_children(a) {
        match d.kind(n) {
            NodeKind::Macro => macros.push(n),
            NodeKind::Text if d.str(n).trim().is_empty() => {}
            NodeKind::Other => {}
            _ => return None,
        }
    }
    (!macros.is_empty()).then_some(macros)
}

/// The kind of value a component of type `ty` is when a repeat's `for`
/// names it whole and it is one value (REPEATS-2.1): a number, a text or a
/// boolean, one item. None for anything else, a math included, whose
/// entries are its items (ADR 0041, decision 2).
pub(in crate::compile) fn one_value_kind(ty: ComponentType) -> Option<EntryKind> {
    use crate::components::TextKind;
    if ty.def().list.is_some()
        || ty.structure_kind().is_some()
        || ty.handle_sel().is_some()
        || ty
            .typing()
            .is_none_or(|t| t.kind != crate::components::types::TypeKind::Value)
    {
        return None;
    }
    match ty.text_kind()? {
        TextKind::Number(_) => Some(EntryKind::Number),
        TextKind::Text(_) => Some(EntryKind::Text),
        TextKind::Boolean(_) => Some(EntryKind::Boolean),
        _ => None,
    }
}

/// The kind of value a `<repeatForSequence>` whose values are counted when
/// compiled iterates over (ADR 0074); None for any other element.
fn typed_sequence(rd: &SourceReader<'_>, row: &Elem) -> Option<EntryKind> {
    use crate::components::values::typed_sequence::SeqKind;
    if !row.component_type.counts_sequence_when_compiled() {
        return None;
    }
    let d = rd.dast;
    let written = d
        .attr_peek(row.attr_node(d, "type"), "type")
        .and_then(|a| rd.attr_text(a));
    // Numbers when it excludes some (#3003).
    Some(SeqKind::of(written.as_deref()).entry())
}

/// The number an element piece's text is, when it is a plain one.
fn plain_number(d: &crate::dast::Dast, n: NodeId) -> Option<f64> {
    let kids = d.children(n);
    if !kids.iter().all(|&k| d.kind(k) == NodeKind::Text) {
        return None;
    }
    let text: String = kids.iter().map(|&k| d.str(k)).collect();
    text.trim().parse::<f64>().ok().filter(|v| v.is_finite())
}

/// The row type of an item of `kind`: a number, a text, a boolean or a
/// math value.
pub(in crate::compile) fn item_type(kind: EntryKind) -> ComponentType {
    match kind {
        EntryKind::Number => Role::Value,
        EntryKind::Text => Role::TextValue,
        EntryKind::Boolean => Role::BooleanValue,
        _ => Role::MathValue,
    }
    .ty()
}

/// Planning, a `<repeat>` over a literal list. Reads the repeat's `for` and
/// what outlining settled of its item, never another element's plan (ADR
/// 0029).
impl Planning<'_> {
    /// A repeat over the pieces of its `for` (`kind` values): its count the
    /// number of pieces, a constant; each piece a hidden port of the
    /// repeat, planned where the repeat sits; its item's value a choose
    /// over them by the iteration's position.
    pub(super) fn plan_repeat_for_literal(
        &mut self,
        t: TemplateId,
        e: ElemId,
        kind: EntryKind,
    ) -> Result<()> {
        let row = self.rd.own_row(t, e).clone();
        let scope = row.name_scope;
        let d = self.rd.dast;
        if typed_sequence(&self.rd, &row).is_some() {
            // Its values are given by their positions, which literal
            // parameters fix, so what a reader writes to one with
            // `fixed="false"` is saved by its position (SAVING-2.1). With
            // no `fixed` written on it or around it, they are fixed, as
            // what a tag generates is (INHERITANCE-2.3).
            let pieces = self.typed_sequence_pieces(&row, kind)?;
            let held = self.rd.nearest_attr(t, e, "fixed", true).is_none();
            return self.plan_repeat_over_pieces(t, e, kind, pieces, true, held);
        }
        let a = d
            .attr(row.attr_node(d, "for"), "for")
            .expect("a literal `for`");
        let mut pieces = Vec::new();
        // Pieces that are lists of a length that follows a value: their
        // positions among `pieces` and their references (REPEATS-2.1).
        let mut spans = Vec::new();
        // Plain numbers stay numbers, of any type (ADR 0043): a math list
        // of them is numbers, unless one piece is no number.
        let numbers = kind == EntryKind::Math
            && d.attr_children(a).iter().all(|&n| match d.kind(n) {
                NodeKind::Element => plain_number(d, n).is_some(),
                NodeKind::Text => d.str(n).trim().is_empty(),
                _ => false,
            });
        for &n in d.attr_children(a) {
            if numbers && d.kind(n) == NodeKind::Element {
                // Given, not constant: an item written in `for` is
                // authored, so it takes a change (INHERITANCE-2.3, #3819).
                pieces.push(Source::given(plain_number(d, n).expect("a number")));
                continue;
            }
            match d.kind(n) {
                // A reference to a static sequence is its entries (ADR
                // 0041, decision 9).
                NodeKind::Macro => {
                    let p = self.rd.plan_ref(&mut self.ar, t, scope, n)?;
                    // One that names nothing is no item (DIAGNOSTICS-2.4).
                    if self.ar.refs[p.index()].names_nothing() {
                        continue;
                    }
                    // A collection whose items only the run counts (`$s` of
                    // a `<sequence length="$n">`): its items, as many as it
                    // has now, in its place.
                    if let Some(span) = self.live_span(t, p) {
                        crate::compile::read::record_read(&mut self.planned.reads, t, e, p);
                        spans.push((pieces.len(), span));
                        pieces.push(Source::absent());
                        continue;
                    }
                    // A conditional of one case that shows one value: it,
                    // or no item while it shows nothing (VALUES-2.5,
                    // #5253).
                    if let Some(Ok((choice, counts))) = self.count_shown(t, p)
                        && counts == [1]
                    {
                        crate::compile::read::record_read(&mut self.planned.reads, t, e, p);
                        let span = LiveSpan {
                            p,
                            items: LiveItems::Shown(choice),
                        };
                        spans.push((pieces.len(), span));
                        pieces.push(Source::absent());
                        continue;
                    }
                    // A group is its items, in its place (REPEATS-2.1).
                    if let Some(refs) = self.group_items_of(t, e, p)? {
                        for q in refs {
                            pieces.push(self.piece_ref(kind, q));
                        }
                        continue;
                    }
                    // One whose iterations hold what isn't read one by one.
                    if self.counted_collection(t, p) && self.static_entries(t, p).is_none() {
                        return Err(Error::Unsupported(
                            "<repeat for> of a repeat whose iterations hold text or several components, beside other items"
                                .into(),
                        ));
                    }
                    let spliced =
                        self.list_entries(t, e, vec![ListPiece::Reference(p)], f64::INFINITY)?;
                    for entry in spliced {
                        let ListEntry::Ref(p) = entry else {
                            unreachable!("a reference splices references")
                        };
                        pieces.push(self.piece_ref(kind, p));
                    }
                }
                NodeKind::Element => pieces.push(self.literal_piece(t, scope, kind, n)?),
                NodeKind::Text if d.str(n).trim().is_empty() => {}
                _ => {
                    return Err(Error::Unsupported(
                        "<repeat for> of text that is no list of values".into(),
                    ));
                }
            }
        }
        if !spans.is_empty() {
            return self.plan_repeat_over_spans(t, e, kind, pieces, &spans);
        }
        self.plan_repeat_over_pieces(t, e, kind, pieces, true, false)
    }

    /// What bare reference `p`, planned from template `t`, names when it
    /// is a collection whose items only the run counts (`$s` of a
    /// `<sequence length="$n">`, a repeat of its own content, a collect, a
    /// list of a live length): a reference to the collection, and how its
    /// items are read. A group that holds one repeat stands for it
    /// (LISTS-2.4).
    fn live_span(&mut self, t: TemplateId, p: RefId) -> Option<LiveSpan> {
        let at = |of, items| Some(LiveSpan { p: of, items });
        let plan = &self.ar.refs[p.index()];
        if plan.prop.is_none()
            && plan.entries.is_empty()
            && let Some((rt, re)) = self.rd.static_target(&self.ar, t, p)
        {
            let row = self.rd.referent_row(rt, re);
            let ty = row.component_type;
            if is_plain_group(row)
                && let Some(x) = self.group_of_one_repeat(rt, re)
            {
                let mut inner = self.ar.refs[p.index()].clone();
                inner.steps.pop();
                inner.steps.push(Step::Elem(x));
                let inner = self.ar.push_ref(inner);
                return self.live_span(t, inner);
            }
            if let Body::Collect { component_type, .. } = row.body {
                return at(p, LiveItems::Gathered(ty, component_type));
            }
            if let Some((bt, x)) = self.rd.one_per_iteration(rt, re) {
                let item = self.rd.referent_row(bt, x).component_type;
                return at(p, LiveItems::Iterations(ty, x, item));
            }
            if ty.count_prop().is_some()
                && self.static_entries(t, p).is_none()
                && let Some((_, [one])) = self.rd.body_rows(rt, re)
                && one_value_kind(one.component_type).is_some()
            {
                let item = one.component_type;
                return at(p, LiveItems::Iterations(ty, ElemId::new(0), item));
            }
        }
        if self.rd.names_list_input(&self.ar, t, p) {
            let (rt, re) = self.rd.static_target(&self.ar, t, p)?;
            let ty = self.rd.referent_row(rt, re).component_type;
            let count = RefProp::of(ty, ty.resolve_prop("numListItems")?);
            let width = EntryIndex::IN_HANDLE;
            return at(p, LiveItems::Counted(count, width, EntryKind::Math));
        }
        if let Some((count, width, kind)) = self.rd.counted_entries(&self.ar, t, p) {
            return at(p, LiveItems::Counted(count, width, kind));
        }
        let (ty, by_index) = self.live_list(t, p)?;
        at(p, LiveItems::Listed(ty, by_index))
    }

    /// When bare reference `p`, planned from template `t`, names a list
    /// of values whose length only the run knows (ADR 0129), by its name
    /// or by an index (`$c[$i]`): its type, and whether by an index.
    fn live_list(&self, t: TemplateId, p: RefId) -> Option<(ComponentType, bool)> {
        let base = &self.ar.refs[p.index()];
        if base.prop.is_some() || !base.entries.is_empty() {
            return None;
        }
        let (ty, by_index) = match self.rd.static_target(&self.ar, t, p) {
            Some((rt, re)) => (self.rd.referent_row(rt, re).component_type, false),
            None => (self.names_indexed_list(t, p)?, true),
        };
        (ty.live_len().is_some()
            && ty.list_width() == 1
            && is_value_list(ty, false)
            && self.static_entries(t, p).is_none())
        .then_some((ty, by_index))
    }

    /// How many items `span` has, read from where the repeat over it sits
    /// or, `inside`, from its body.
    fn live_len(&mut self, span: &LiveSpan, inside: bool) -> Option<LiveCount> {
        let gathered = crate::components::Collection::Gathered;
        let at = |k| PropSel::At(PropAt::Position(k));
        if let LiveItems::Shown(choice) = span.items {
            let mut counted = self.ar.refs[choice.index()].clone();
            if inside {
                counted = self.ar.one_down(&counted);
                counted.node = NodeId::NONE;
            }
            return Some(LiveCount {
                of: self.ar.push_ref(counted),
                of_nothing: None,
                shown: false,
                each: 1,
            });
        }
        let (ty, count, by_index) = match span.items {
            LiveItems::Iterations(ty, ..) => (ty, at(ty.count_prop()?), false),
            LiveItems::Gathered(ty, _) => {
                let count = ty.aggregate_prop(crate::components::AggOp::Count, gathered)?;
                (ty, at(count), false)
            }
            LiveItems::Counted(count, ..) => (count.of, count.sel, false),
            LiveItems::Listed(ty, by_index) => (ty, at(ty.live_len()?), by_index),
            LiveItems::Shown(_) => unreachable!("counted above"),
        };
        let mut counted = self.ar.refs[span.p.index()].clone();
        if inside {
            counted = self.ar.one_down(&counted);
            counted.node = NodeId::NONE;
        }
        counted.prop = Some(RefProp::of(ty, count));
        Some(LiveCount {
            of: self.ar.push_ref(counted),
            of_nothing: by_index.then_some(1.0),
            shown: false,
            each: 1,
        })
    }

    /// The item of `span` that `index` counts to, a value read as `kind`
    /// from the body of the repeat over it.
    fn live_item(&mut self, span: &LiveSpan, index: IndexPlan, kind: EntryKind) -> Result<Source> {
        let base = self.ar.refs[span.p.index()].clone();
        let spelled = display_of(self.rd.dast, &base);
        let mut plan = self.ar.one_down(&base);
        let unfit = |ty: ComponentType| {
            Error::Unsupported(format!(
                "a <repeat for> of a collection of <{}>s beside other items, read as another type",
                ty.tag()
            ))
        };
        let item = match span.items {
            // What it shows, read whole, from the body.
            LiveItems::Shown(_) => {
                plan.node = NodeId::NONE;
                let q = self.ar.push_ref(plan);
                return Ok(self.piece_ref(kind, q));
            }
            LiveItems::Iterations(_, x, item) => {
                plan.steps.push(Step::Iter(index));
                plan.steps.push(Step::Elem(x));
                Some(item)
            }
            LiveItems::Gathered(_, item) => {
                let gathered = crate::components::Collection::Gathered;
                plan.steps.push(Step::Item(gathered, index));
                Some(item)
            }
            LiveItems::Counted(_, width, of) => {
                if kind != EntryKind::Math && of != kind {
                    return Err(unfit(item_type(of)));
                }
                plan.entries.push(EntryIndex { index, width });
                None
            }
            LiveItems::Listed(ty, _) => {
                if kind != EntryKind::Math && ty.list_entry() != Some(kind) {
                    return Err(unfit(ty));
                }
                plan.entries.push(EntryIndex { index, width: 1 });
                plan.prop = Some(RefProp::of(ty, PropSel::At(PropAt::List)));
                None
            }
        };
        if let Some(item) = item {
            // A value alone is read so, and of the kind of the others or
            // as the math it is or writes.
            if kind != EntryKind::Math && one_value_kind(item) != Some(kind) {
                return Err(unfit(item));
            }
            // One that holds a list or several is no one value.
            let sel = (item.default_sel())
                .filter(|_| !is_value_list(item, false) && item.structure_kind().is_none())
                .ok_or_else(|| unfit(item))?;
            plan.prop = Some(RefProp::of(item, sel));
        }
        plan.display = RefDisplay::Spelled(format!("{spelled}[i]").into());
        plan.node = NodeId::NONE;
        let q = self.ar.push_ref(plan);
        Ok(self.piece_ref(kind, q))
    }

    /// A repeat over `pieces` of `kind`, among them lists whose lengths
    /// follow values (`spans`: their positions and references, the piece
    /// there a placeholder): as many iterations as the other pieces and
    /// the lists' entries now; iteration `i` the piece whose entries reach
    /// past `i - 1` first, a list's entry `i` less the entries before it.
    fn plan_repeat_over_spans(
        &mut self,
        t: TemplateId,
        e: ElemId,
        kind: EntryKind,
        pieces: Vec<Source>,
        spans: &[(usize, LiveSpan)],
    ) -> Result<()> {
        let own_type = self.rd.own_row(t, e).component_type;
        let n = pieces.len();
        if n > MOST_VALUES {
            return Err(Error::Unsupported(format!(
                "<repeat for> of more than {MOST_VALUES} values",
            )));
        }
        // What follows such a list is counted on from its length, which is
        // none while the index names no list.
        if let [before @ .., _] = spans
            && before
                .iter()
                .any(|(_, span)| matches!(span.items, LiveItems::Listed(_, true)))
        {
            return Err(Error::Unsupported(
                "<repeat for> of a list by an index that a value gives, before another list whose length changes: write it last"
                    .into(),
            ));
        }
        let span_at = |k: usize| spans.iter().position(|(at, _)| *at == k);
        let mut wiring = ElemWiring::of(own_type);
        let pieces = self.fit_pieces(t, e, kind, pieces, &mut wiring)?;
        let ports: Vec<Option<Port>> = pieces
            .into_iter()
            .enumerate()
            .map(|(k, s)| span_at(k).is_none().then(|| wiring.hidden(s)))
            .collect();
        // As many iterations as the other pieces and each list's entries.
        let mut count = wiring.hidden(Source::constant((n - spans.len()) as f64));
        for (_, span) in spans {
            let len = self
                .live_len(span, false)
                .expect("a list of live length")
                .port(&mut wiring);
            count = wiring.hidden(Source::op(
                OpSpec::Add,
                vec![Arg::Own(count), Arg::Own(len)],
            ));
        }
        wiring.set_public_sources(prop::repeat_for::Props {
            count: Source::own(count),
            numItems: Source::own(prop::repeat_for::Props::PORTS.count),
            values: repeat_values(),
            products: repeat_products(),
            hide: self.repeat_hide(t, e),
        });
        self.tables[t.index()].plans[e.index()].props = wiring.finish().0;
        let Some((sub, body)) = self.rd.body_rows(t, e) else {
            return Err(Error::Unsupported(format!(
                "a copy of a <{}> whose body could not be built",
                self.rd.own_row(t, e).component_type.tag()
            )));
        };
        let item = body
            .first()
            .filter(|x| x.node == NodeId::NONE && x.component_type == item_type(kind))
            .map(|x| x.component_type);
        let Some(item) = item.filter(|_| self.has_item(t, e)) else {
            return Ok(());
        };
        let [port] = item.entry_ports()[..] else {
            unreachable!("a value's row has one entry port")
        };
        let repeat = self.ar.push_ref(RefPlan::made(
            1,
            vec![Step::Elem(e)],
            None,
            RefDisplay::Spelled("(repeat)".into()),
        ));
        let n_table = item.prop_defs().len();
        // Hidden ports of the item after its table: the position, then
        // what each piece needs.
        let mut hidden = vec![Source::Leaf(Leaf::Scope(ScopeConst::IterIndex))];
        let push = |hidden: &mut Vec<Source>, s: Source| {
            hidden.push(s);
            Arg::Own(Port::table(n_table + hidden.len() - 1))
        };
        let iter = Arg::Own(Port::table(n_table));
        let mut values = Vec::with_capacity(n);
        let mut conditions = Vec::with_capacity(n);
        // The entries before piece `k`: the other pieces, and each list's
        // length read from the item.
        let mut ones_before = 0i64;
        let mut lens_before: Vec<RefId> = Vec::new();
        let mut end = push(&mut hidden, Source::constant(0.0));
        for (k, port_k) in ports.iter().enumerate() {
            match port_k {
                Some(at) => {
                    values.push(push(&mut hidden, Source::port_of(repeat, at.index())));
                    let one = push(&mut hidden, Source::constant(1.0));
                    end = push(&mut hidden, Source::op(OpSpec::Add, vec![end, one]));
                    ones_before += 1;
                }
                None => {
                    let span = &spans[span_at(k).expect("a span")].1;
                    let len = self.live_len(span, true).expect("a list of live length");
                    let index = self
                        .iteration_index(body)
                        .expect("an index beside the item");
                    let mut terms = vec![
                        IndexTerm::Cell(index, false),
                        IndexTerm::Const(-ones_before),
                    ];
                    terms.extend(lens_before.iter().map(|&l| IndexTerm::Cell(l, true)));
                    let value = self.live_item(span, IndexPlan { terms }, kind)?;
                    values.push(push(&mut hidden, value));
                    let mut at = push(&mut hidden, Source::reference(len.of));
                    if let Some(k) = len.of_nothing {
                        // One blank item while the index names no list.
                        let one = Source::op(OpSpec::BlankTo, vec![at, Arg::Const(k)]);
                        at = push(&mut hidden, one);
                    }
                    end = push(&mut hidden, Source::op(OpSpec::Add, vec![end, at]));
                    lens_before.push(len.of);
                }
            }
            conditions.push(push(&mut hidden, Source::op(OpSpec::Le, vec![iter, end])));
        }
        let which = push(
            &mut hidden,
            Source::op(
                OpSpec::Vec(VecOp::First {
                    n: crate::limits::byte(n),
                }),
                conditions,
            ),
        );
        let mut args = vec![which];
        args.extend(values);
        let value = Source::op(
            OpSpec::Vec(VecOp::Choose {
                n: crate::limits::byte(n),
            }),
            args,
        );
        let mut props: Vec<Source> = (0..n_table)
            .map(|i| {
                if i == port {
                    value.clone()
                } else {
                    Source::absent()
                }
            })
            .collect();
        props.extend(hidden);
        self.tables[sub.index()].plans[0].props = props;
        Ok(())
    }

    /// The values of a `<repeatForSequence>` of letters (`kind` a text)
    /// or math, counted from its literal parameters as a `<sequence>` of
    /// that type counts them (ADR 0074): each letters' string interned, a
    /// text; each expression a given math. A parameter that is no literal
    /// is refused, as for a static sequence of that type.
    fn typed_sequence_pieces(&mut self, row: &Elem, kind: EntryKind) -> Result<Vec<Source>> {
        use crate::components::values::typed_sequence::{TypedParams, letter_run, math_values};
        let d = self.rd.dast;
        // Read, so none is refused as unread.
        d.attr(row.attr_node(d, "type"), "type");
        let text = |name: &str| -> Result<Option<String>> {
            let Some(a) = d.attr(row.attr_node(d, name), name) else {
                return Ok(None);
            };
            match self.rd.attr_text(a) {
                Some(text) => Ok(Some(text)),
                None => Err(Error::Unsupported(format!(
                    "<repeatForSequence type=\"{}\"> whose `{name}` follows a value",
                    if kind == EntryKind::Text {
                        "letters"
                    } else {
                        "math"
                    }
                ))),
            }
        };
        let (from, to, step) = (text("from")?, text("to")?, text("step")?);
        let length = match text("length")? {
            None => None,
            Some(l) => Some(l.trim().parse::<f64>().map_err(|_| Error::BadValue {
                attr: "length".into(),
                text: l.trim().into(),
            })?),
        };
        let exclude = text("exclude")?
            .map(|x| crate::components::values::list::split_pieces(&x))
            .unwrap_or_default();
        let params = TypedParams {
            from,
            to,
            step,
            length,
            exclude,
        };
        Ok(if kind == EntryKind::Number {
            // Numbers: the run its parameters give, less the excluded.
            let number = |name: &str, v: &Option<String>| -> Result<Option<f64>> {
                v.as_deref()
                    .map(|s| {
                        s.trim().parse::<f64>().map_err(|_| Error::BadValue {
                            attr: name.into(),
                            text: s.trim().into(),
                        })
                    })
                    .transpose()
            };
            let excluded = (params.exclude.iter())
                .map(|x| crate::components::values::structural_sequence::excluded_number(x))
                .collect::<Result<Vec<f64>>>()?;
            let given = (
                number("from", &params.from)?,
                number("to", &params.to)?,
                number("step", &params.step)?,
                params.length,
            );
            let Some((from, step, n)) =
                crate::program::sequence_parameters(given.0, given.1, given.2, given.3)
            else {
                return Ok(Vec::new());
            };
            // A count rounded up ends at `to` (CHOICES-2.5).
            let last = crate::program::sequence_last(given, (from, step, n));
            (0..n.max(0.0).min((MOST_VALUES + 1) as f64) as usize)
                .map(|k| match last {
                    Some(last) if (k + 1) as f64 == n => last,
                    _ => from + k as f64 * step,
                })
                .filter(|v| !excluded.iter().any(|x| (x - v).abs() < 1e-10))
                .map(Source::constant)
                .collect()
        } else if kind == EntryKind::Text {
            let run = letter_run(&params)?;
            run.numbers()?
                .into_iter()
                .map(|v| {
                    let letters = crate::program::texts::letters(v as u64, run.lowercase);
                    Source::Leaf(Leaf::GivenText(Some(self.ar.intern_literal(d, &letters))))
                })
                .collect()
        } else {
            math_values(&params)?
                .into_iter()
                .map(|tree| Source::Leaf(Leaf::given_math(Some(tree))))
                .collect()
        })
    }

    /// A repeat over `pieces`, values of `kind` each planned where the
    /// repeat sits: its count their number, a constant; each piece a
    /// hidden port of the repeat; its item's value a choose over them by
    /// the iteration's position. When `authored`, a piece written as a
    /// value is given by its position, so a change to it is saved by that
    /// position and a reload keeps it (INHERITANCE-2.3, #3819). When
    /// `held`, no request passes a piece: each is shown only.
    pub(super) fn plan_repeat_over_pieces(
        &mut self,
        t: TemplateId,
        e: ElemId,
        kind: EntryKind,
        pieces: Vec<Source>,
        authored: bool,
        held: bool,
    ) -> Result<()> {
        let own_type = self.rd.own_row(t, e).component_type;
        let n = pieces.len();
        if n > MOST_VALUES {
            return Err(Error::Unsupported(format!(
                "<repeat for> of more than {MOST_VALUES} values",
            )));
        }
        let mut wiring = ElemWiring::of(own_type);
        let named: Vec<Option<RefId>> = pieces.iter().map(|s| self.piece_named(s)).collect();
        let settings = self.settings_of_pieces(t, &named);
        let pieces = self.fit_pieces(t, e, kind, pieces, &mut wiring)?;
        let ports: Vec<Port> = pieces
            .into_iter()
            .enumerate()
            .map(|(k, s)| {
                let id = GivenId::Children(k as u32);
                match s {
                    Source::Leaf(Leaf::Given(v, _)) if authored => {
                        wiring.hidden_wire(Wire::given(id, v))
                    }
                    Source::Leaf(Leaf::GivenText(Some(text))) if authored => {
                        wiring.hidden_wire(Wire::given_text(id, text))
                    }
                    s @ Source::Leaf(Leaf::GivenMath(Some(_))) if authored => {
                        wiring.hidden_wire(Wire::given_as(id, s))
                    }
                    s => wiring.hidden(s),
                }
            })
            .collect();
        let ports: Vec<Port> = if held {
            (ports.into_iter())
                .map(|port| wiring.hidden(Source::computed(OpSpec::Shown, vec![port])))
                .collect()
        } else {
            ports
        };
        // Each by its name in the repeat's own table: a type of its own (a
        // `<repeatForSequence>` counted when compiled) has a table of its
        // own, so none lands on another prop (its `fixed`, #4847).
        let count_at = own_type.prop_index("count").map(Port::table);
        let by_name = [
            ("count", Some(Source::constant(n as f64))),
            ("numItems", count_at.map(Source::own)),
            ("values", Some(repeat_values())),
            ("products", Some(repeat_products())),
            ("hide", Some(self.repeat_hide(t, e))),
        ];
        for (name, source) in by_name {
            if let (Some(i), Some(source)) = (own_type.prop_index(name), source) {
                wiring.set_prop(Port::table(i), source.into());
            }
        }
        // The authored pieces, saved by their positions.
        if !wiring.given().is_empty() {
            self.planned.given.insert((t, e), wiring.given().clone());
        }
        self.tables[t.index()].plans[e.index()].props = wiring.finish().0;
        // The item, element 0 of the body when `valueName` names one, of
        // the type outlining settled: the piece at its position.
        let Some((sub, body)) = self.rd.body_rows(t, e) else {
            return Err(Error::Unsupported(format!(
                "a copy of a <{}> whose body could not be built",
                self.rd.own_row(t, e).component_type.tag()
            )));
        };
        let item = body
            .first()
            .filter(|x| x.node == NodeId::NONE && x.component_type == item_type(kind))
            .map(|x| x.component_type);
        let Some(item) = item.filter(|_| self.has_item(t, e)) else {
            return Ok(());
        };
        let [port] = item.entry_ports()[..] else {
            unreachable!("a value's row has one entry port")
        };
        let repeat = self.ar.push_ref(RefPlan::made(
            1,
            vec![Step::Elem(e)],
            None,
            RefDisplay::Spelled("(repeat)".into()),
        ));
        let n_table = item.prop_defs().len();
        // Hidden ports of the item after its table: the position, then
        // an alias of each piece (a text is read by the choose only as
        // its own port).
        let mut hidden = vec![Source::Leaf(Leaf::Scope(ScopeConst::IterIndex))];
        hidden.extend(ports.iter().map(|p| Source::port_of(repeat, p.index())));
        let mut args = vec![Arg::Own(Port::table(n_table))];
        args.extend((0..n).map(|k| Arg::Own(Port::table(n_table + 1 + k))));
        let value = match (n, kind) {
            // No pieces (a `for` naming nothing): an item no iteration
            // makes, a blank of its kind.
            (0, EntryKind::Text) => Source::Leaf(Leaf::GivenText(None)),
            (0, _) => Source::constant(crate::program::MISSING),
            _ => Source::op(
                OpSpec::Vec(VecOp::Choose {
                    n: crate::limits::byte(n),
                }),
                args,
            ),
        };
        let mut props: Vec<Source> = (0..n_table)
            .map(|i| {
                if i == port {
                    value.clone()
                } else {
                    Source::absent()
                }
            })
            .collect();
        // Each item shows by the display settings of what its piece names:
        // the view by `piece_of` below, a text of it by the props here
        // (#3214).
        for (at, name) in crate::document::DISPLAY_SETTINGS.iter().enumerate() {
            let Some(pi) = item.prop_index(name) else {
                continue;
            };
            if let Some(by) = self.setting_by_piece(&settings, at, Port::table(n_table)) {
                props[pi] = by;
            }
        }
        props.extend(hidden);
        let named = named
            .into_iter()
            .map(|p| {
                let plan = self.ar.refs[p?.index()].clone();
                let mut plan = self.ar.one_down(&plan);
                plan.node = NodeId::NONE;
                Some(self.ar.push_ref(plan))
            })
            .collect();
        let row = &mut self.tables[sub.index()].plans[0];
        row.props = props;
        row.set_piece_of(named);
        Ok(())
    }

    /// Display setting `at` of a repeat's item, as its pieces have it
    /// (`settings`, of the template the repeat is in): a choose over them by
    /// the iteration's position, its port `position`. None where no piece
    /// has one.
    pub(super) fn setting_by_piece(
        &mut self,
        settings: &[[Option<Setting>; 6]],
        at: usize,
        position: Port,
    ) -> Option<Source> {
        if settings.iter().all(|by| by[at].is_none()) {
            return None;
        }
        let mut args = vec![Arg::Own(position)];
        for by in settings {
            args.push(match by[at] {
                Some(Setting::Written(v)) => Arg::Const(v),
                Some(Setting::Of(p)) => {
                    let plan = self.ar.refs[p.index()].clone();
                    let mut plan = self.ar.one_down(&plan);
                    plan.node = NodeId::NONE;
                    Arg::Ref(self.ar.push_ref(plan), Sel::Whole)
                }
                None => Arg::Const(f64::NAN),
            });
        }
        // The same for each, written once.
        if let Arg::Const(v) = args[1]
            && (args[1..].iter()).all(|a| matches!(a, Arg::Const(w) if *w == v))
        {
            return Some(Source::constant(v));
        }
        let n = crate::limits::byte(settings.len());
        Some(Source::op(OpSpec::Vec(VecOp::Choose { n }), args))
    }

    /// The display settings each of the pieces `named` of a repeat of
    /// template `t` shows by, as its own text does
    /// ([`Planning::shown_by`]); none where the document writes none.
    pub(super) fn settings_of_pieces(
        &mut self,
        t: TemplateId,
        named: &[Option<RefId>],
    ) -> Vec<[Option<Setting>; 6]> {
        use super::lists::ShownBy;
        if !self.settings_said.contains(&true) {
            return Vec::new();
        }
        (named.iter())
            .map(|&p| {
                let Some(p) = p else {
                    return [None; 6];
                };
                let of = match self.shown_by(t, p) {
                    Some(ShownBy::Settings(by)) => return by,
                    Some(ShownBy::Itself(item)) => item,
                    Some(ShownBy::Text(_)) => p,
                    None => return [None; 6],
                };
                let mut whole = self.ar.refs[of.index()].clone();
                whole.prop = None;
                let whole = self.ar.push_ref(whole);
                match self.rd.ref_target_type(&self.ar, t, whole) {
                    Ok(Some(ty)) => self.settings_held(whole, ty),
                    _ => [None; 6],
                }
            })
            .collect()
    }

    /// The reference piece `source` of a literal `for` is, alone
    /// ([`Self::piece_ref`]), whose place is fixed.
    fn piece_named(&self, source: &Source) -> Option<RefId> {
        let p = match source {
            Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) => *p,
            Source::Flow(Flow::SymExpr(id, Post::None)) => match self.ar.sym_text.get(id)? {
                SymText::Piece(p) => *p,
                _ => return None,
            },
            _ => return None,
        };
        let plan = &self.ar.refs[p.index()];
        let fixed = plan.then.is_none()
            && !plan.names_nothing()
            && (plan.entries.iter()).all(|entry| entry.index.constant_value().is_some());
        fixed.then_some(p)
    }

    /// `pieces` of a repeat over values of `kind`, each one that is a
    /// reference to a value of another type read as `kind`, as a typed
    /// `<list>` reads its entries (REPEATS-2.1, repeat.type, LISTS-2.8): a
    /// text as the number it writes, a number or a math as the text it
    /// shows, a math as its number; a type mix where a boolean meets
    /// another type, with a warning (VALUES-1.4). Any conversion's hidden
    /// ports are the repeat's, in `wiring`.
    fn fit_pieces(
        &mut self,
        t: TemplateId,
        e: ElemId,
        kind: EntryKind,
        mut pieces: Vec<Source>,
        wiring: &mut ElemWiring,
    ) -> Result<Vec<Source>> {
        // A math piece is a math cell already (`piece_ref`), which reads a
        // text as the expression it writes.
        if kind == EntryKind::Math
            || !pieces
                .iter()
                .any(|s| matches!(s, Source::Flow(Flow::Alias(Arg::Ref(_, Sel::Whole)))))
        {
            return Ok(pieces);
        }
        let record = self.parsed.record(t, e)?;
        let mut ctx = super::ctx::PlanCtx::new(self, t, e, record, Vec::new(), None);
        for piece in &mut pieces {
            let Source::Flow(Flow::Alias(Arg::Ref(p, Sel::Whole))) = *piece else {
                continue;
            };
            if let Some(fit) = crate::components::values::fit_entry(&mut ctx, wiring, kind, p)? {
                *piece = fit;
            } else if kind == EntryKind::Number
                && ctx.entry_kind(&ListEntry::Ref(p)) == Some(ValueKind::Math)
            {
                // A math is its number, as `<number>$m</number>` reads it.
                *piece = Source::op(
                    OpSpec::Sym(SymKind::Evaluate),
                    vec![Arg::Ref(p, Sel::Whole)],
                );
            }
        }
        Ok(pieces)
    }

    /// A piece that is reference `p`: its value, as a math cell when the
    /// pieces are math (a number among them made one), so the choose over
    /// them holds one kind.
    pub(super) fn piece_ref(&mut self, kind: EntryKind, p: RefId) -> Source {
        if kind != EntryKind::Math {
            return Source::reference(p);
        }
        let id = self.ar.arena.push(Expr::Cell(p));
        self.ar.sym_text.insert(id, SymText::Piece(p));
        Source::sym_expr(id, Post::None)
    }

    /// A piece of a literal `for`, an element the normalizer made: one
    /// reference alone, or its text as a value of `kind`.
    fn literal_piece(
        &mut self,
        t: TemplateId,
        scope: ElemId,
        kind: EntryKind,
        n: NodeId,
    ) -> Result<Source> {
        let d = self.rd.dast;
        // An evaluation (`$$f(1)`) is a piece itself, no element made of one.
        let kids = match d.str(n) {
            "evaluate" => std::slice::from_ref(&n),
            _ => d.children(n),
        };
        let lone = kids
            .iter()
            .filter(|&&k| !(d.kind(k) == NodeKind::Text && d.str(k).trim().is_empty()))
            .copied()
            .collect::<Vec<_>>();
        if let [m] = lone[..]
            && d.kind(m) == NodeKind::Macro
        {
            let p = self.rd.plan_ref(&mut self.ar, t, scope, m)?;
            return Ok(self.piece_ref(kind, p));
        }
        let text = || {
            kids.iter()
                .filter(|&&k| d.kind(k) == NodeKind::Text)
                .map(|&k| d.str(k))
                .collect::<String>()
        };
        let no_refs = kids.iter().all(|&k| d.kind(k) == NodeKind::Text);
        Ok(match kind {
            EntryKind::Number => self.rd.plan_scalar(&mut self.ar, t, scope, kids)?,
            EntryKind::Math => {
                let id = match self.rd.plan_sym_math(&mut self.ar, t, scope, kids) {
                    // A piece of a `for` split ignoring its brackets, which
                    // the parser says: a blank (LISTS-1.6, #4691).
                    Err(Error::BadMath { .. })
                        if crate::components::values::list::brackets_ignored(d, kids) =>
                    {
                        self.text_math("").expect("no text is the blank")
                    }
                    id => id?,
                };
                // Written as math alone, it is the author's value, which a
                // write changes as it does a number's (INTERACTION-1.7).
                let written = no_refs
                    .then(|| self.ar.sym_text.get(&id))
                    .flatten()
                    .and_then(|text| text.parse_tree(d, &mut crate::sym::Engine::new()).ok());
                match written {
                    Some(tree) => Source::Leaf(Leaf::given_math(Some(tree))),
                    None => Source::sym_expr(id, Post::None),
                }
            }
            EntryKind::Text if no_refs => {
                Source::Leaf(Leaf::GivenText(Some(self.ar.intern_literal(d, &text()))))
            }
            EntryKind::Boolean if no_refs => {
                Source::given(if text().trim().eq_ignore_ascii_case("true") {
                    1.0
                } else {
                    0.0
                })
            }
            _ => {
                return Err(Error::Unsupported(
                    "<repeat for> of a text or boolean mixing text and references".into(),
                ));
            }
        })
    }
}
