//! Planning, a tabular's layout (#4023, `docs/tags/tabular.md`): the
//! settings a tabular, a row, a cell and a column write, and where a cell
//! and a column land, read as written. Layout settings are literals (ADR
//! 0089: a reference in one is refused), so each property they make is
//! settled when planned, from the element and the tabular around it, as
//! the view draws them (`view/layout.rs`), by the rules both read
//! ([`table_layout`]).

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
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ColumnSetting {
    /// No `<column>` sets it at that column.
    Unset,
    /// The `<column>` at that column sets it so.
    Set(&'static str),
    /// Only a build knows.
    Varies,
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

    /// Setting `name` as the element's row writes it, valid: its nearest
    /// ancestor that is no structure, when that is a `<row>`.
    pub(crate) fn row_layout_setting(&self, name: &str) -> Option<&'static str> {
        let (t, e) = self.layout_parent(self.t, self.e, TablePart::Row)?;
        self.layout_attr(t, e, name)
    }

    /// Setting `name` as the tabular around the element writes it, valid:
    /// the element's nearest ancestor that is no structure, or its row's.
    pub(crate) fn tabular_layout_setting(&self, name: &str) -> Option<&'static str> {
        let (t, e) = self.tabular_around()?;
        self.layout_attr(t, e, name)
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
    pub(crate) fn cell_column_setting(&self, name: &str, last: bool) -> ColumnSetting {
        let column = self.cell_column();
        if column == CellColumn::Outside {
            return ColumnSetting::Unset;
        }
        let Some(columns) = self.tabular_columns() else {
            return ColumnSetting::Varies;
        };
        let written: Vec<(usize, &'static str)> = columns
            .iter()
            .filter_map(|&(landed, t, e)| Some((landed?, self.layout_attr(t, e, name)?)))
            .collect();
        if written.is_empty() {
            return ColumnSetting::Unset;
        }
        let CellColumn::At { start, span } = column else {
            return ColumnSetting::Varies;
        };
        let at = if last { start + span - 1 } else { start };
        written
            .iter()
            .filter(|&&(landed, _)| landed == at)
            .map(|&(_, word)| word)
            .next_back()
            .map_or(ColumnSetting::Unset, ColumnSetting::Set)
    }

    /// Whether the document reads the element's prop `name` (ADR 0127): a
    /// derived prop it does not read is never planned.
    pub(crate) fn reads_prop(&self, name: &str) -> bool {
        let ty = self.component_type();
        ty.prop_index(name)
            .is_some_and(|i| !crate::compile::unread_derived(&ty.prop_defs()[i]))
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

    /// Layout setting `name` as element `e` of template `t` writes it, a
    /// word of its vocabulary; none otherwise.
    fn layout_attr(&self, t: TemplateId, e: ElemId, name: &str) -> Option<&'static str> {
        let rd = &self.p.rd;
        let values = table_layout::setting_words(name)?;
        let node = rd.own_row(t, e).attr_node(rd.dast, name);
        if node == NodeId::NONE {
            return None;
        }
        let text = rd.attr_text(rd.dast.attr_peek(node, name)?)?;
        table_layout::vocabulary(&text, values)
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
