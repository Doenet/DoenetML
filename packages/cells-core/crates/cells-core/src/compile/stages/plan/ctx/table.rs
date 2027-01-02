//! Planning, a tabular's layout (#4023, `docs/tags/tabular.md`): the
//! settings a tabular, a row, a cell and a column write, and where a cell
//! and a column land, read as written. A setting written as a literal is
//! settled when planned (ADR 0089), from the element and the tabular
//! around it, and one written with a reference follows it as the document
//! runs (#4032), as the view draws them (`view/layout.rs`), by the rules
//! both read ([`table_layout`]).

use super::*;
use crate::components::TablePart;
use crate::components::containers::table_layout::{self, TableRead, Words};

/// Where a cell of a tabular starts, as planning sees it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CellColumn {
    /// It is in no tabular's row: no column applies.
    Outside,
    /// Only a build knows: a repeat, a choice or a reference among the
    /// cells before it in its row.
    Varies,
    /// It starts in column `start` (from 1) and covers `span` columns.
    At { start: usize, span: usize },
}

/// The cells written before one in its row, as planning sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum CellsBefore {
    /// It is in no tabular's row: no column applies.
    Outside,
    /// Only a build knows: a repeat, a choice or a reference is among them.
    Varies,
    /// These, in order.
    Cells(Vec<ElemId>),
}

/// What the `<column>`s of the tabular around a cell set, as planning sees
/// them.
#[derive(Debug, Clone)]
pub(crate) enum ColumnSetting {
    /// What each `<column>` at that column sets it to, the one that wins
    /// first; empty when none sets it.
    Set(Vec<LayoutSetting>),
    /// Only a build knows.
    Varies,
}

/// A layout setting as an element gives it.
#[derive(Debug, Clone)]
pub(crate) enum LayoutSetting {
    /// A word it writes.
    Word(&'static str),
    /// The text an attribute that holds a reference reads
    /// (ATTRIBUTES-1.2, #4032), which may be no word.
    Text(Source),
}

impl PlanCtx<'_, '_> {
    /// The element's own layout setting `name` (`hAlign`, a border): the
    /// word it writes, in any case, else none. A word it does not take is
    /// an error at the attribute, read as not written (DIAGNOSTICS-2.8).
    pub(crate) fn own_layout_setting(&mut self, name: &str) -> Option<&'static str> {
        let values = table_layout::setting_words(name)?;
        let text = self.written_attr_text(name)?;
        let word = table_layout::vocabulary(&text, values);
        if word.is_none() {
            self.error_not_boxing(&Error::BadKeyword {
                attr: name.into(),
                text: text.trim().into(),
                allowed: values.join(", "),
            });
        }
        word
    }

    /// The text the element's own layout setting `name` reads, where its
    /// attribute holds a reference (`hAlign="$a"`, ATTRIBUTES-1.2, #4032),
    /// for its private prop [`table_layout::read_prop`]; None where it
    /// holds none. An info at it where a reader decides it
    /// (DIAGNOSTICS-2.9).
    pub(crate) fn layout_setting_read(
        &mut self,
        name: &str,
        wiring: &mut ElemWiring,
    ) -> Result<Option<Source>> {
        if self.written_attr_text(name).is_some() {
            return Ok(None);
        }
        let Some(nodes) = self.written_attr_nodes(name) else {
            return Ok(None);
        };
        // A text that can't change and is none of the setting's words: a
        // warning, as at any setting of words (ATTRIBUTES-1.4).
        if let Some(words) = crate::components::containers::table_layout::setting_words(name)
            && let Some(fixed) = self.attr_fixed_text(name)
            && !crate::components::containers::table_layout::takes(name, &fixed)
        {
            let (message, args) = super::super::display::text_not_a_word(name, &fixed, words);
            self.warn_at_attribute(name, "doenet-w0279", &message, &args);
        }
        self.info_if_reader_can_unset(name);
        // A list's spaces part its items.
        if !matches!(name, "widths" | "margins" | "vAligns")
            && let Some(number) =
                crate::components::values::text::number_computed(self, wiring, &nodes)?
        {
            return Ok(Some(number));
        }
        let children = ValueChildren {
            nodes: nodes.into(),
            value: ChildValue::Math,
            element: None,
            references: 1,
        };
        self.content_joined(&children, wiring, crate::components::values::text::text_of)
    }

    /// An info at layout setting `name` where a reader decides it and can
    /// leave it no value it takes, read as not written (DIAGNOSTICS-2.9).
    pub(crate) fn info_if_reader_can_unset(&mut self, name: &str) {
        if !self.reader_keeps_it_readable(name) {
            self.info_if_reader_decides(
                name,
                crate::diagnostics::Meanwhile::Unwritten,
                &format!("`{name}` is read from what a reader enters. While that is no value it takes, it is read as not written."),
            );
        }
    }

    /// Whether layout setting `name` is text around one input whose every
    /// value is known (a slider's, a choice input's,
    /// [`Self::texts_a_reader_gives`]) and gives one the setting takes.
    fn reader_keeps_it_readable(&mut self, name: &str) -> bool {
        let Some(nodes) = self.written_attr_nodes(name) else {
            return false;
        };
        let d = self.p.rd.dast;
        let (mut before, mut after, mut input) = (String::new(), String::new(), None);
        for n in nodes {
            match d.kind(n) {
                crate::dast::NodeKind::Text if input.is_none() => before.push_str(d.str(n)),
                crate::dast::NodeKind::Text => after.push_str(d.str(n)),
                crate::dast::NodeKind::Macro if input.is_none() => input = Some(n),
                _ => return false,
            }
        }
        let Some(input) = input else { return false };
        let scope = self.p.rd.own_row(self.t, self.e).name_scope;
        let Ok(p) = self.p.rd.plan_ref(&mut self.p.ar, self.t, scope, input) else {
            return false;
        };
        self.texts_a_reader_gives(p).is_some_and(|texts| {
            (texts.iter()).all(|text| table_layout::takes(name, &format!("{before}{text}{after}")))
        })
    }

    /// Setting `name` as the element's row gives it: its nearest ancestor
    /// that is no structure, when that is a `<row>`.
    pub(crate) fn row_layout_setting(&mut self, name: &str) -> Option<LayoutSetting> {
        let (t, e) = self.layout_parent(self.t, self.e, TablePart::Row)?;
        self.setting_of(t, e, name)
    }

    /// Setting `name` as the tabular around the element gives it: the
    /// element's nearest ancestor that is no structure, or its row's.
    pub(crate) fn tabular_layout_setting(&mut self, name: &str) -> Option<LayoutSetting> {
        let (t, e) = self.tabular_around()?;
        self.setting_of(t, e, name)
    }

    /// The column the cell starts in and how many it covers: after the
    /// cells written before it in its row, each covering its `colSpan`
    /// (`tabular.num-columns`).
    fn cell_column(&self) -> CellColumn {
        let before = match self.cells_before() {
            CellsBefore::Outside => return CellColumn::Outside,
            CellsBefore::Varies => return CellColumn::Varies,
            CellsBefore::Cells(before) => before,
        };
        let covers =
            |e: ElemId| table_layout::col_span(self.attr_text_of(self.t, e, "colSpan").as_deref());
        CellColumn::At {
            start: 1 + before.into_iter().map(covers).sum::<usize>(),
            span: covers(self.e),
        }
    }

    /// The cells written before the cell in its row.
    fn cells_before(&self) -> CellsBefore {
        let rd = &self.p.rd;
        let Some((pt, pe, parent)) = rd.enclosing_row(self.t, self.e) else {
            return CellsBefore::Outside;
        };
        if parent.component_type.table_part() != Some(TablePart::Row) || pt != self.t {
            // In a structure in a row: where it lands is a build's.
            return match self.layout_parent(self.t, self.e, TablePart::Row) {
                Some(_) => CellsBefore::Varies,
                None => CellsBefore::Outside,
            };
        }
        if self.tabular_around().is_none() {
            return CellsBefore::Outside;
        }
        let mut before = Vec::new();
        for child in &parent.children {
            match *child {
                Child::Elem(k) if k == self.e => return CellsBefore::Cells(before),
                Child::Elem(k) => {
                    let row = rd.owned_row(pt, pe, k);
                    if row.component_type.table_part() == Some(TablePart::Cell) {
                        before.push(k);
                    } else if row.component_type.structure_kind().is_some() {
                        return CellsBefore::Varies;
                    }
                }
                Child::Macro(_) => return CellsBefore::Varies,
                Child::Text(_) => {}
            }
        }
        CellsBefore::Varies
    }

    /// Attribute `name` of element `e` of template `t` as literal text;
    /// none when not written, or written with a reference.
    fn attr_text_of(&self, t: TemplateId, e: ElemId, name: &str) -> Option<String> {
        let rd = &self.p.rd;
        let node = rd.own_row(t, e).attr_node(rd.dast, name);
        if node == NodeId::NONE {
            return None;
        }
        rd.attr_text(rd.dast.attr_peek(node, name)?)
    }

    /// Whether element `e` of template `t` writes attribute `name` with a
    /// reference.
    fn attr_is_given(&self, t: TemplateId, e: ElemId, name: &str) -> bool {
        let rd = &self.p.rd;
        let node = rd.own_row(t, e).attr_node(rd.dast, name);
        node != NodeId::NONE
            && rd
                .dast
                .attr_peek(node, name)
                .is_some_and(|a| rd.attr_text(a).is_none())
    }

    /// Setting `name` as the `<column>` the cell takes it from writes it:
    /// the one at the column it starts in, or at the last it covers when
    /// `last`, the later of two at one column winning
    /// (`tabular.column-placement`).
    ///
    /// Where a `colSpan` or a `colNum` that decides it is written with a
    /// reference (#4032), it is read as the document runs.
    pub(crate) fn cell_column_setting(
        &mut self,
        wiring: &mut ElemWiring,
        name: &str,
        last: bool,
    ) -> ColumnSetting {
        if let Some(live) = self.live_column_setting(wiring, name, last) {
            return ColumnSetting::Set(vec![LayoutSetting::Text(live)]);
        }
        let column = self.cell_column();
        if column == CellColumn::Outside {
            return ColumnSetting::Set(Vec::new());
        }
        let Some(columns) = self.tabular_columns() else {
            return ColumnSetting::Varies;
        };
        let written: Vec<(usize, LayoutSetting)> = columns
            .iter()
            .filter_map(|&(landed, t, e)| Some((landed?, self.setting_of(t, e, name)?)))
            .collect();
        if written.is_empty() {
            return ColumnSetting::Set(Vec::new());
        }
        let CellColumn::At { start, span } = column else {
            return ColumnSetting::Varies;
        };
        let at = if last { start + span - 1 } else { start };
        ColumnSetting::Set(
            written
                .into_iter()
                .rev()
                .filter(|&(landed, _)| landed == at)
                .map(|(_, setting)| setting)
                .collect(),
        )
    }

    /// [`Self::cell_column_setting`] where which `<column>` the cell is in
    /// is read as the document runs: a `colSpan` of a cell before it in
    /// its row or its own, or a `<column>`'s `colNum`, holds a reference.
    /// None where none does, no `<column>` writes the setting, or only a
    /// build knows what is there.
    fn live_column_setting(
        &mut self,
        wiring: &mut ElemWiring,
        name: &str,
        last: bool,
    ) -> Option<Source> {
        let CellsBefore::Cells(mut spans) = self.cells_before() else {
            return None;
        };
        let columns = self.tabular_columns()?;
        let live = (columns.iter()).any(|&(_, t, e)| self.attr_is_given(t, e, "colNum"))
            || (spans.iter().chain([&self.e])).any(|&k| self.attr_is_given(self.t, k, "colSpan"));
        let written = |&(_, t, e): &(Option<usize>, TemplateId, ElemId)| {
            self.attr_text_of(t, e, name).is_some() || self.attr_is_given(t, e, name)
        };
        if !live || !columns.iter().any(written) {
            return None;
        }
        // Not read: not made (ADR 0127).
        if !self.reads_prop(name) {
            return Some(Source::absent());
        }
        let read = TableRead::Column {
            words: match name {
                "hAlign" => Words::HAlign,
                _ => Words::Border,
            },
            before: u8::try_from(spans.len()).ok()?,
            columns: u8::try_from(columns.len()).ok()?,
            last,
        };
        spans.push(self.e);
        let mut inputs = Vec::with_capacity(read.n_in());
        for k in spans {
            inputs.push(self.text_of_attr(self.t, k, "colSpan"));
        }
        for (_, t, e) in columns {
            inputs.push(self.text_of_attr(t, e, "colNum"));
            inputs.push(self.text_of_attr(t, e, name));
        }
        Some(table_read(wiring, read, inputs))
    }

    /// `read` of the element's own attribute `name`, where that holds a
    /// reference (#4032).
    pub(crate) fn live_own(
        &mut self,
        wiring: &mut ElemWiring,
        name: &str,
        read: TableRead,
    ) -> Option<Wire> {
        if !self.attr_is_given(self.t, self.e, name) {
            return None;
        }
        let text = self.text_of_attr(self.t, self.e, name);
        Some(table_read(wiring, read, vec![text]).into())
    }

    /// [`Self::columns_reach`] as the document runs, where a `<column>`'s
    /// `colNum` holds a reference (#4032).
    pub(crate) fn live_columns_reach(&mut self, wiring: &mut ElemWiring) -> Option<Wire> {
        let columns = self.columns_of(self.t, self.e)?;
        if !(columns.iter()).any(|&(_, t, e)| self.attr_is_given(t, e, "colNum")) {
            return None;
        }
        let n = u8::try_from(columns.len()).ok()?;
        let nums = columns
            .into_iter()
            .map(|(_, t, e)| self.text_of_attr(t, e, "colNum"))
            .collect();
        Some(table_read(wiring, TableRead::Reach { n }, nums).into())
    }

    /// Layout attribute `name` of the element, a `<sideBySide>` or an
    /// `<sbsGroup>`: as it writes it, else as the nearest of what it is made
    /// from does (REFERENCES-1.5, COPIES-1.1).
    pub(crate) fn own_layout(
        &mut self,
        name: &str,
        wiring: &mut ElemWiring,
    ) -> Result<Option<LayoutGiven>> {
        if let Some(read) = self.layout_setting_read(name, wiring)? {
            return Ok(Some(LayoutGiven::Read(read)));
        }
        Ok(match self.p.layout_written(self.t, self.e, name) {
            None => None,
            Some(Some(text)) => Some(LayoutGiven::Text(text)),
            // What it is made from reads it, or passes on what that reads.
            Some(None) => (self.elem().extend)
                .zip(self.layout_read_at(name))
                .map(|(p, at)| LayoutGiven::Read(Source::port_of(p, at))),
        })
    }

    /// Layout attribute `name` of the `<sbsGroup>` the element, a
    /// `<sideBySide>`, sits in ([`Self::own_layout`]): of a clone, the one
    /// the clone sits in (INHERITANCE-1.7).
    pub(crate) fn group_layout(&mut self, name: &str) -> Option<LayoutGiven> {
        let ((t, e), placed) = self.p.sits(self.t, self.e);
        let (gt, ge) = self.p.sbs_group_around(t, e)?;
        if let Some(text) = self.p.layout_written(gt, ge, name)? {
            return Some(LayoutGiven::Text(text));
        }
        let read = (self.p)
            .ancestor_prop(
                t,
                e,
                table_layout::shares_a_layout,
                table_layout::read_prop(name)?,
            )
            .flatten()?;
        if let Source::Flow(Flow::Alias(Arg::Ref(p, _))) = &read {
            self.p.keep_placed(*p, placed);
        }
        Some(LayoutGiven::Read(read))
    }

    /// The port of the prop that holds what a reference in the element's
    /// layout attribute `name` reads.
    pub(crate) fn layout_read_at(&self, name: &str) -> Option<usize> {
        self.component_type()
            .prop_index(table_layout::read_prop(name)?)
    }

    /// The text attribute `name` of element `e` of template `t`, the
    /// element or one of the tabular around it, holds: the literal, or what
    /// a reference in it reads; the missing value where not written.
    fn text_of_attr(&mut self, t: TemplateId, e: ElemId, name: &str) -> Source {
        if let Some(text) = self.attr_text_of(t, e, name) {
            return Source::Leaf(Leaf::GivenText(Some(self.intern(&text))));
        }
        if !self.attr_is_given(t, e, name) {
            return Source::absent();
        }
        if (t, e) == (self.t, self.e) {
            let ty = self.component_type();
            return table_layout::read_prop(name)
                .and_then(|prop| ty.prop_index(prop))
                .map_or_else(Source::absent, |at| Source::own(Port::saturating(at)));
        }
        self.read_prop_of(t, e, name).unwrap_or_else(Source::absent)
    }

    /// Whether the document reads the element's prop `name` (ADR 0127): a
    /// derived prop it does not read is never planned.
    pub(crate) fn reads_prop(&self, name: &str) -> bool {
        let ty = self.component_type();
        ty.prop_index(name)
            .is_some_and(|i| !crate::compile::unread_derived(ty.prop_defs()[i]))
    }

    /// Whether the document reads the element's prop `name` and may write
    /// it too: an `<updateValue>` names one of it as its target, or an
    /// input is bound to one.
    pub(crate) fn writes_prop(&self, name: &str) -> bool {
        use crate::dast::{NodeId, NodeKind, same_attr};
        let d = self.p.rd.dast;
        let names = |m: NodeId| {
            d.kind(m) == NodeKind::Macro
                && (d.macro_path(m).last())
                    .is_some_and(|&part| same_attr(d.strings.get(part).trim(), name))
        };
        self.reads_prop(name)
            && (NodeId::below(d.len()))
                .filter(|&n| d.kind(n) == NodeKind::Element)
                .any(|n| {
                    d.attrs(n).any(|a| {
                        ["target", "bindValueTo"]
                            .iter()
                            .any(|w| same_attr(w, d.attr_name(a)))
                            && d.attr_children(a).iter().any(|&m| names(m))
                    })
                })
    }

    /// The furthest column a `<column>` of the tabular lands at, 0 with
    /// none; None when only a build knows (a column inside a repeat or a
    /// choice). For the tabular itself.
    pub(crate) fn columns_reach(&self) -> Option<usize> {
        let (t, e) = (self.t, self.e);
        let columns = self.columns_of(t, e)?;
        Some(
            columns
                .iter()
                .filter_map(|&(at, _, _)| at)
                .max()
                .unwrap_or(0),
        )
    }

    /// The `<column>`s of the tabular around the element, each with the
    /// column it lands at.
    fn tabular_columns(&self) -> Option<Vec<(Option<usize>, TemplateId, ElemId)>> {
        let (t, e) = self.tabular_around()?;
        self.columns_of(t, e)
    }

    /// The `<column>`s of tabular `e` of template `t`, in order, each
    /// with the column it lands at; None when one is in a structure, where
    /// only a build knows how many there are.
    fn columns_of(
        &self,
        t: TemplateId,
        e: ElemId,
    ) -> Option<Vec<(Option<usize>, TemplateId, ElemId)>> {
        let rd = &self.p.rd;
        let tabular = rd.own_row(t, e);
        let mut nums = Vec::new();
        let mut cols = Vec::new();
        for child in &tabular.children {
            let Child::Elem(k) = *child else { continue };
            let row = rd.owned_row(t, e, k);
            if row.component_type.table_part() == Some(TablePart::Column) {
                let node = row.attr_node(rd.dast, "colNum");
                let text = (node != NodeId::NONE)
                    .then(|| rd.dast.attr_peek(node, "colNum"))
                    .flatten()
                    .and_then(|a| rd.attr_text(a));
                nums.push(table_layout::col_num(text.as_deref()));
                cols.push(k);
            } else if row.component_type.structure_kind().is_some()
                && holds_column(rd.dast, row.node)
            {
                return None;
            }
        }
        Some(
            table_layout::place_columns(nums)
                .into_iter()
                .zip(cols)
                .map(|(at, k)| (at, t, k))
                .collect(),
        )
    }

    /// The tabular around the element: its nearest ancestor that is no
    /// structure, or that row's when it is a `<row>`.
    fn tabular_around(&self) -> Option<(TemplateId, ElemId)> {
        let (t, e, ty) = self.non_structure_parent(self.t, self.e)?;
        match ty.table_part() {
            Some(TablePart::Tabular) => Some((t, e)),
            Some(TablePart::Row) => {
                let (t, e, ty) = self.non_structure_parent(t, e)?;
                (ty.table_part() == Some(TablePart::Tabular)).then_some((t, e))
            }
            _ => None,
        }
    }

    /// Element `e`'s nearest ancestor that is no structure, when it is of
    /// part `part` of a tabular.
    fn layout_parent(
        &self,
        t: TemplateId,
        e: ElemId,
        part: TablePart,
    ) -> Option<(TemplateId, ElemId)> {
        let (t, e, found) = self.non_structure_parent(t, e)?;
        (found.table_part() == Some(part)).then_some((t, e))
    }

    /// Whether a reference can reach the element: it, or what it is in, has
    /// a name.
    pub(crate) fn can_be_named(&self) -> bool {
        let rd = &self.p.rd;
        let (mut t, mut e) = (self.t, self.e);
        if rd.own_row(t, e).name != StrId::NONE {
            return true;
        }
        while let Some((at, ae, row)) = rd.enclosing_row(t, e) {
            if row.name != StrId::NONE {
                return true;
            }
            (t, e) = (at, ae);
        }
        false
    }

    /// Element `e`'s nearest ancestor that is no structure (a group, a
    /// repeat, a choice): the parent the current core expands it into.
    fn non_structure_parent(
        &self,
        mut t: TemplateId,
        mut e: ElemId,
    ) -> Option<(TemplateId, ElemId, ComponentType)> {
        while let Some((at, ae, row)) = self.p.rd.enclosing_row(t, e) {
            let ty = row.component_type;
            if ty.structure_kind().is_none() {
                return Some((at, ae, ty));
            }
            (t, e) = (at, ae);
        }
        None
    }

    /// Layout setting `name` as element `e` of template `t` gives it, the
    /// tabular around the element, its row or one of its `<column>`s: a
    /// word of its vocabulary, or the text a reference in it reads; none
    /// otherwise.
    fn setting_of(&mut self, t: TemplateId, e: ElemId, name: &str) -> Option<LayoutSetting> {
        let rd = &self.p.rd;
        let values = table_layout::setting_words(name)?;
        let row = rd.own_row(t, e);
        let node = row.attr_node(rd.dast, name);
        if node == NodeId::NONE {
            return None;
        }
        if let Some(text) = rd.attr_text(rd.dast.attr_peek(node, name)?) {
            return table_layout::vocabulary(&text, values).map(LayoutSetting::Word);
        }
        self.read_prop_of(t, e, name).map(LayoutSetting::Text)
    }

    /// The text a reference in attribute `name` of element `e` of template
    /// `t`, the tabular around the element, its row, one of its
    /// `<column>`s or a cell beside it, reads: its private prop's
    /// ([`table_layout::read_prop`]).
    fn read_prop_of(&mut self, t: TemplateId, e: ElemId, name: &str) -> Option<Source> {
        let rd = &self.p.rd;
        let ty = rd.own_row(t, e).component_type;
        let prop = table_layout::read_prop(name)?;
        let at = ty.prop_index(prop)?;
        // How many templates up `t` is: the element is under the tabular.
        let (mut hops, mut from) = (0u32, (self.t, self.e));
        while from.0 != t {
            let (at, ae, _) = rd.enclosing_row(from.0, from.1)?;
            hops += u32::from(at != from.0);
            from = (at, ae);
        }
        let plan = RefPlan {
            then: None,
            hops,
            steps: vec![Step::Elem(e)],
            prop: Some(RefProp::of(
                ty,
                crate::components::PropSel::At(crate::components::PropAt::Position(at)),
            )),
            entries: Vec::new(),
            display: RefDisplay::Spelled(
                format!("(the {name} of the enclosing <{}>)", ty.tag()).into(),
            ),
            node: NodeId::NONE,
        };
        Some(Source::reference(self.p.ar.push_ref(plan)))
    }
}

/// What a layout attribute of a `<sideBySide>` or an `<sbsGroup>` holds.
pub(crate) enum LayoutGiven {
    /// The text written.
    Text(String),
    /// What the reference in it reads.
    Read(Source),
}

impl LayoutGiven {
    /// The text written; none for a reference.
    pub(crate) fn text(self) -> Option<String> {
        match self {
            LayoutGiven::Text(text) => Some(text),
            LayoutGiven::Read(_) => None,
        }
    }
}

/// The layout of side by sides that are made from others.
impl Planning<'_> {
    /// The `<sbsGroup>` whose layout `<sideBySide>` `e` of template `t`
    /// falls back on: its nearest ancestor that is no other structure.
    pub(in crate::compile::stages::plan) fn sbs_group_around(
        &self,
        mut t: TemplateId,
        mut e: ElemId,
    ) -> Option<(TemplateId, ElemId)> {
        loop {
            let (at, ae, row) = self.rd.enclosing_row(t, e)?;
            if table_layout::shares_a_layout(row.component_type) {
                return Some((at, ae));
            }
            row.component_type.structure_kind()?;
            (t, e) = (at, ae);
        }
    }

    /// Layout attribute `name` as the nearest of element `e` of template
    /// `t` and what it is made from writes it, link by link: `Some(None)`
    /// for one that holds a reference.
    fn layout_written(&self, t: TemplateId, e: ElemId, name: &str) -> Option<Option<String>> {
        (self.settings_writers(t, e).into_iter())
            .find_map(|node| self.rd.dast.attr_peek(node, name))
            .map(|a| self.rd.attr_text(a))
    }

    /// Whether `<sideBySide>` `e` of template `t`, made from what `p` names
    /// with nothing of its own, is laid out where it stands and not as its
    /// source is: one of the two is in an `<sbsGroup>` (INHERITANCE-1.7),
    /// and that of `e` is not the other's again, in a copied container.
    pub(in crate::compile::stages::plan) fn laid_out_where_it_stands(
        &mut self,
        t: TemplateId,
        e: ElemId,
        p: RefId,
    ) -> bool {
        if !table_layout::lays_out_panels(self.rd.own_row(t, e).component_type)
            || !self.extends_a_written_tag(t, p)
        {
            return false;
        }
        let Some((st, se)) = self.rd.static_target(&self.ar, t, p) else {
            return false;
        };
        let (own, theirs) = (self.sbs_group_around(t, e), self.sbs_group_around(st, se));
        let Some((gt, ge)) = own else {
            return theirs.is_some();
        };
        let group = self.rd.own_row(gt, ge);
        !(group.cloned
            && (group.extend).and_then(|q| self.rd.static_target(&self.ar, gt, q)) == theirs)
    }
}

/// `read` of the texts `inputs`, each a hidden port of `wiring`.
fn table_read(wiring: &mut ElemWiring, read: TableRead, inputs: Vec<Source>) -> Source {
    let ports: Vec<Port> = inputs.into_iter().map(|s| wiring.hidden(s)).collect();
    Source::computed(
        OpSpec::Sym(crate::program::SymKind::TableSetting(read)),
        ports,
    )
}

/// Whether the DAST under `node` writes a `<column>`, not counting one in
/// a tabular or a spreadsheet of its own.
fn holds_column(d: &crate::dast::Dast, node: NodeId) -> bool {
    if node == NodeId::NONE {
        return true;
    }
    d.children(node).iter().any(|&c| {
        d.kind(c) == crate::dast::NodeKind::Element && {
            let tag = d.str(c);
            if tag.eq_ignore_ascii_case("column") {
                true
            } else if tag.eq_ignore_ascii_case("tabular") || tag.eq_ignore_ascii_case("spreadsheet")
            {
                false
            } else {
                holds_column(d, c)
            }
        }
    })
}
