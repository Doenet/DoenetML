//! Planning, a tabular's layout (#4023, `docs/tags/tabular.md`): the
//! settings a tabular, a row, a cell and a column write, and where a cell
//! and a column land, read as written. A setting written as a literal is
//! settled when planned (ADR 0089), from the element and the tabular
//! around it, and one written with a reference follows it as the document
//! runs (#4032), as the view draws them (`view/layout.rs`), by the rules
//! both read ([`table_layout`]).

use super::*;
use crate::components::TablePart;
use crate::components::containers::table_layout;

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
        self.info_if_reader_decides(
            name,
            crate::diagnostics::Meanwhile::Unwritten,
            &format!("`{name}` is read from what a reader enters. While that is no value it takes, it is read as not written."),
        );
        let children = ValueChildren {
            nodes: nodes.into(),
            value: ChildValue::Math,
            element: None,
            references: 1,
        };
        self.content_joined(&children, wiring, crate::components::values::text::text_of)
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
        let rd = &self.p.rd;
        let span = table_layout::col_span(self.written_attr_text("colSpan").as_deref());
        let Some((pt, pe, parent)) = rd.enclosing_row(self.t, self.e) else {
            return CellColumn::Outside;
        };
        if parent.component_type.table_part() != Some(TablePart::Row) || pt != self.t {
            // In a structure in a row: where it lands is a build's.
            return match self.layout_parent(self.t, self.e, TablePart::Row) {
                Some(_) => CellColumn::Varies,
                None => CellColumn::Outside,
            };
        }
        if self.tabular_around().is_none() {
            return CellColumn::Outside;
        }
        let mut start = 1;
        for child in &parent.children {
            match *child {
                Child::Elem(k) if k == self.e => return CellColumn::At { start, span },
                Child::Elem(k) => {
                    let row = rd.owned_row(pt, pe, k);
                    if row.component_type.table_part() == Some(TablePart::Cell) {
                        let node = row.attr_node(rd.dast, "colSpan");
                        let text = (node != NodeId::NONE)
                            .then(|| rd.dast.attr_peek(node, "colSpan"))
                            .flatten()
                            .and_then(|a| rd.attr_text(a));
                        start += table_layout::col_span(text.as_deref());
                    } else if row.component_type.structure_kind().is_some() {
                        return CellColumn::Varies;
                    }
                }
                Child::Macro(_) => return CellColumn::Varies,
                Child::Text(_) => {}
            }
        }
        CellColumn::Varies
    }

    /// Setting `name` as the `<column>` the cell takes it from writes it:
    /// the one at the column it starts in, or at the last it covers when
    /// `last`, the later of two at one column winning
    /// (`tabular.column-placement`).
    pub(crate) fn cell_column_setting(&mut self, name: &str, last: bool) -> ColumnSetting {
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

    /// Whether the document reads the element's prop `name` (ADR 0127): a
    /// derived prop it does not read is never planned.
    pub(crate) fn reads_prop(&self, name: &str) -> bool {
        let ty = self.component_type();
        ty.prop_index(name)
            .is_some_and(|i| !crate::compile::unread_derived(ty.prop_defs()[i]))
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
        let ty = row.component_type;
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
        Some(LayoutSetting::Text(Source::reference(
            self.p.ar.push_ref(plan),
        )))
    }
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
