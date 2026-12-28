//! A component's style (ADR 0084): its style number, and the style that
//! number names in its scope's table with its own override attributes
//! over it, as the JavaScript core's `styleNumber` and `selectedStyle`.

use super::*;
use crate::style::{OVERRIDES, Scope, Style, StyleTables, checked_value};

/// Styles, as a reader resolves them.
impl Document {
    /// Whether a reader may drag `c` (INHERITANCE-1.1, 1.2, 1.3): its
    /// `draggable` is not 0, and neither `fixed` nor `fixLocation` holds
    /// it (ADR 0087). What a renderer draws as movable.
    pub fn movable(&self, c: CompIdx) -> bool {
        let ty = self.component_type(c);
        let cells = self.comp_cells(c);
        let value = |pi: Option<usize>| {
            pi.and_then(|pi| cells.get(pi))
                .map(|&k| self.cells[k.index()])
        };
        let set = |v: Option<f64>| v.is_some_and(|v| v != 0.0 && !v.is_nan());
        // A value drawn at its anchor holds its flag as an echo (ADR 0124).
        let draggable = match ty.prop_index("draggable") {
            Some(pi) => value(Some(pi)),
            None => self
                .echo_cell(c, "draggable")
                .map(|k| self.cells[k.index()]),
        };
        draggable != Some(0.0) && !set(value(ty.hold_prop(0))) && !set(value(ty.hold_prop(1)))
    }

    /// The style number of `c` (INHERITANCE-1.5): the nearest of it and its
    /// sources that writes `styleNumber` (a literal or a reference), else
    /// its parent's, and so on up; with none written, its own
    /// default: 1 for a graphical object, and for what is inside one (a
    /// label takes its object's style), else 0, the page's text. A 0 on a
    /// graphical object or around it is passed over, as style 0 draws no
    /// graphics. Also the cells read.
    pub fn style_number(&self, c: CompIdx) -> (f64, Vec<CellIdx>) {
        let mut reads = Vec::new();
        let mut graphical = false;
        let mut at = Some(c);
        while let Some(p) = at {
            graphical |= self.component_type(p).draws_in_style_colors();
            let mut k = Some(p);
            while let Some(r) = k {
                // A cell of `p`'s own holds this whole walk. Of a source,
                // only what it writes counts: its cell holds its own
                // answer, its default or its container's included.
                if (self.gives_style_number(r) || (r == p && self.has_own_style_cell(p)))
                    && let Some(v) = self.own_style_number(r, &mut reads)
                {
                    // Style 0 draws no graphics: a 0 written on what draws
                    // in a style's colors, or around it, is read as if it
                    // weren't written (INHERITANCE-1.5): its referent's,
                    // then its container's, decides.
                    if v != 0.0 || !graphical {
                        return (v, reads);
                    }
                }
                k = self.style_source(r);
            }
            at = self.parent(p);
        }
        (if graphical { 1.0 } else { 0.0 }, reads)
    }

    /// What `c` takes its `styleNumber` from before its container: its
    /// referent, or, for a made row of a list, what the row names.
    fn style_source(&self, c: CompIdx) -> Option<CompIdx> {
        let components = &self.components;
        components
            .referent(c)
            .or_else(|| components.style_from.get(&c).copied())
    }

    /// Whether `styleNumber` as `c` has it is one that it writes: it writes
    /// one that counts, or it has no node to write it on (a clone of a
    /// copy, a made row of a list) and a source of it does. The cell of
    /// such a clone reads what was copied with it, not its original's
    /// (INHERITANCE-1.7).
    fn gives_style_number(&self, c: CompIdx) -> bool {
        let mut at = Some(c);
        while let Some(k) = at {
            if self.writes_own_style_number(k) {
                return true;
            }
            at = self
                .style_source(k)
                .filter(|_| self.components.dast_node[k.index()] == crate::dast::NodeId::NONE);
        }
        false
    }

    /// Whether `c` itself writes a `styleNumber` that counts: a reference,
    /// or a literal that is a number, and not a 0 where it draws in a
    /// style's colors, which is read as if it weren't written.
    fn writes_own_style_number(&self, c: CompIdx) -> bool {
        match self.attr_text(c, "styleNumber") {
            Some(text) => text.trim().parse::<f64>().is_ok_and(|v| {
                v.is_finite()
                    && (v.round() != 0.0 || !self.component_type(c).draws_in_style_colors())
            }),
            None => self.references_style(c),
        }
    }

    /// Whether `c`'s `styleNumber` cell is its own: a bare reference
    /// (`$n`) has the cells of its referent, and a list's row that of what
    /// it names.
    fn has_own_style_cell(&self, c: CompIdx) -> bool {
        let cell = |k: CompIdx| {
            let pi = self.component_type(k).prop_index("styleNumber")?;
            self.comp_cells(k).get(pi).copied()
        };
        let source = self.style_source(c).and_then(cell);
        cell(c).is_some_and(|own| Some(own) != source)
    }

    /// Whether `c`, what it refers to, or what is around it, writes a
    /// `styleNumber`: a literal, or a reference (`styleNumber="$sn"`,
    /// #4227). A style number planned from no attribute (a default, or
    /// one the walk gives) is not written.
    pub(crate) fn writes_style_number(&self, c: CompIdx) -> bool {
        let mut at = Some(c);
        while let Some(p) = at {
            let mut k = Some(p);
            while let Some(r) = k {
                if self.attr_text(r, "styleNumber").is_some() || self.references_style(r) {
                    return true;
                }
                k = self.components.referent(r);
            }
            at = self.parent(p);
        }
        false
    }

    /// Whether `c`'s node writes a `styleNumber` that is no literal.
    fn references_style(&self, c: CompIdx) -> bool {
        self.components
            .dast_node
            .get(c.index())
            .is_some_and(|&node| {
                node != crate::dast::NodeId::NONE
                    && self.loaded.literal_attrs.references_style(node)
            })
    }

    /// `styleNumber` as `k` has it: its cell where it has one that holds a
    /// value (ADR 0126: one a reference gives, or that a reference reads,
    /// is the whole walk's), else what it writes, a literal, rounded as an
    /// integer attribute is. A constant nothing reads holds no value
    /// (ADR 0123).
    fn own_style_number(&self, k: CompIdx, reads: &mut Vec<CellIdx>) -> Option<f64> {
        if let Some(pi) = self.component_type(k).prop_index("styleNumber")
            && let Some(&cell) = self.comp_cells(k).get(pi)
        {
            reads.push(cell);
            let v = self.cells[cell.index()];
            if !v.is_nan() {
                return Some(v.round());
            }
        }
        let text = self.attr_text(k, "styleNumber")?;
        text.trim()
            .parse::<f64>()
            .ok()
            .filter(|v| !v.is_nan())
            .map(f64::round)
    }

    /// The style tables: the load's, with the reader's overrides over
    /// them where there are any.
    fn style_tables(&self) -> &StyleTables {
        self.reader_styles.as_deref().unwrap_or(&self.loaded.styles)
    }

    /// Give the reader's style overrides (`styleOverrides`,
    /// INHERITANCE-1.13): `json` as the host gives them, `{ palette?,
    /// styles? }`, the last layer of every scope's table; none, `null` or
    /// nothing to override clears them. Error for JSON that doesn't parse.
    pub fn set_style_overrides(&mut self, json: Option<&str>) -> Result<(), String> {
        let parsed = match json {
            Some(text) => {
                let v: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
                crate::style::ReaderOverrides::of(&v)
            }
            None => None,
        };
        self.reader_styles = parsed.map(|r| std::sync::Arc::new(r.over(&self.loaded.styles)));
        // A style's words, read through a reference, follow the reader's
        // styles too (ADR 0126, decision 2).
        if !self.built.program.style_texts.is_empty() {
            let tables = self.style_tables().clone();
            let built = &mut self.built;
            built.program.restyle(&tables, &mut built.sym);
            self.recompute();
        }
        Ok(())
    }

    /// The scope whose table styles `c`: that of its nearest ancestor that
    /// is one.
    fn style_scope(&self, c: CompIdx) -> Scope {
        let tables: &StyleTables = self.style_tables();
        let mut at = self.parent(c);
        while let Some(p) = at {
            let node = self.components.dast_node[p.index()];
            if node != crate::dast::NodeId::NONE
                && let Some(scope) = tables.scope(node)
            {
                return scope.clone();
            }
            at = self.parent(p);
        }
        tables
            .scope(crate::dast::Dast::ROOT)
            .cloned()
            .unwrap_or_else(StyleTables::fallback)
    }

    /// The heading colors of section `c` (ADR 0084), as JSON: `light`
    /// and `dark`, each the colors of its completed, in-progress and
    /// not-started states; none for a component that is no section.
    pub fn heading_colors(&self, c: CompIdx) -> Option<String> {
        let mut k = Some(c);
        // A copy of a section has its referent's colors.
        while let Some(r) = k {
            let n = self.components.dast_node[r.index()];
            if n != crate::dast::NodeId::NONE
                && let Some(h) = self.style_tables().heading_colors(n)
            {
                return Some(h.to_string());
            }
            k = self.components.referent(r);
        }
        None
    }

    /// The style of `c` (`selectedStyle`), every key, as JSON: the style
    /// its style number names in its scope, with the override attributes
    /// it, or the nearest of its referents, writes over it. Also the cells
    /// read.
    pub fn selected_style(&self, c: CompIdx) -> (String, Vec<CellIdx>) {
        let (n, mut reads) = self.style_number(c);
        let style = self.selected_style_numbered(c, n, &mut reads);
        (style, reads)
    }

    /// The style number `c` writes itself, a literal or a reference's
    /// value ([`own_style_number`](Self::own_style_number)), none where it
    /// writes none; and the cells read.
    pub(crate) fn written_style_number(&self, c: CompIdx) -> (Option<f64>, Vec<CellIdx>) {
        let mut reads = Vec::new();
        if self.attr_text(c, "styleNumber").is_none() {
            return (None, reads);
        }
        let n = self.own_style_number(c, &mut reads);
        (n, reads)
    }

    /// [`selected_style`](Self::selected_style) in style number `n`: a
    /// chart's series takes its own, or the chart's and one more for each
    /// series before it (CORE-REQUESTS row 199).
    pub(crate) fn selected_style_numbered(
        &self,
        c: CompIdx,
        n: f64,
        reads: &mut Vec<CellIdx>,
    ) -> String {
        let mut style: Style = self.style_scope(c).style(n);
        let mut over = Style::default();
        for (i, key) in OVERRIDES.into_iter().enumerate() {
            let mut k = Some(c);
            while let Some(r) = k {
                // Written as a reference: its value, read as the text a
                // literal would be (#3010); one the key can't take, or
                // none, is read as not written.
                if let Some(&cell) = self.components.style_cells.get(&(r, i as u8)) {
                    reads.push(cell);
                    if let Some(text) = self.style_cell_text(key, cell)
                        && let Ok(val) = checked_value(key, &text, false)
                    {
                        over.set(key, val, None);
                    }
                    break;
                }
                if let Some(text) = self.attr_text(r, key.name()) {
                    // A value it can't take is an error at load, and the
                    // style keeps its own (DIAGNOSTICS-2.8); one written
                    // empty is read as not written.
                    if !text.trim().is_empty()
                        && let Ok(val) = checked_value(key, &text, false)
                    {
                        over.set(key, val, None);
                    }
                    break;
                }
                k = self.components.referent(r);
            }
        }
        over.derive_missing_words();
        style.assign(&over);
        style.resolved_json().to_string()
    }

    /// The value of style override `key`'s cell as the text a literal
    /// would be; none for no value.
    fn style_cell_text(&self, key: crate::style::Key, cell: CellIdx) -> Option<String> {
        let v = self.cells[cell.index()];
        if crate::program::is_missing(v) || v.is_nan() {
            return None;
        }
        Some(match key.kind() {
            crate::style::table::Kind::Text => self.text_value(cell),
            crate::style::table::Kind::Boolean => (v != 0.0).to_string(),
            crate::style::table::Kind::Number => v.to_string(),
        })
    }
}

#[cfg(test)]
#[path = "styles.test.rs"]
mod tests;
