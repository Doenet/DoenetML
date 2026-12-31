//! A component's style (ADR 0084): its style number, and the style that
//! number names in its scope's table with its own override attributes
//! over it, as the JavaScript core's `styleNumber` and `selectedStyle`.

use super::*;
use crate::style::{
    LiveSettings, OVERRIDES, ReaderOverrides, Scope, Style, StyleTables, checked_value,
};
use std::borrow::Cow;

/// A style, every key and its value.
type StyleMap = serde_json::Map<String, serde_json::Value>;

/// What a document's style tables are made of besides its source, and the
/// tables made so, in place of the load's.
#[derive(Debug, Clone, Default)]
pub(super) struct Restyled {
    /// The reader's overrides, the last layer of every scope's table
    /// (`set_style_overrides`, INHERITANCE-1.13).
    reader: Option<ReaderOverrides>,
    /// The values the author wrote as references, as they are now
    /// (#4203).
    live: LiveSettings,
    /// The tables, where either gives something.
    tables: Option<std::sync::Arc<StyleTables>>,
}

/// Styles, as a reader resolves them.
impl Document {
    /// Whether `comp`'s drag flag for a request on its prop `prop`
    /// (`drag_flag`) is false now, so the core API
    /// refuses the request (ADR 0120, #3369).
    /// A value drawn at its anchor has its `draggable` as an echo, planned
    /// where read or given by a value (`echo_cell`).
    pub fn is_drag_refused(&self, comp: CompIdx, prop: &str, item: bool, alone: bool) -> bool {
        // Its own `fixed`, set: a reference fixed where it sits, whose
        // cells are its source's, which that doesn't hold
        // (INHERITANCE-1.6, #5802). Where the cells asked for are held, the
        // hold itself refuses the request, and says it is fixed.
        if let Some(pi) = self.component_type(comp).hold_prop(0)
            && let Some(&cell) = self.comp_cells(comp).get(pi)
            && let v = self.cells[cell.index()]
            && v != 0.0
            && !v.is_nan()
            && !self.all_held(comp, prop)
        {
            return true;
        }
        match self
            .drag_flag(comp, prop, item, alone)
            .and_then(|flag| self.prop_cells(comp, flag))
        {
            Some(cells) => cells.iter().any(|c| self.cells[c.index()] == 0.0),
            // What it holds is no drag: an entry in an input that may not
            // be moved is still written.
            None => {
                matches!(prop, "anchor" | "positionFromAnchor")
                    && self.anchored_draggable(comp) == Some(false)
            }
        }
    }

    /// Whether every cell of prop `prop` of `comp`, and of each prop a
    /// request on it may write in its place (its drag's, a value's
    /// expression, a typed edit's value), is held now; false for one with
    /// none.
    fn all_held(&self, comp: CompIdx, prop: &str) -> bool {
        let held = |name: &str| {
            self.prop_cells(comp, name)
                .map(|cells| !cells.is_empty() && cells.iter().all(|&c| self.is_held(c)))
        };
        let instead: &[&str] = match prop {
            "value" | "immediateValue" => &["value", "expr"],
            _ => &[],
        };
        held(prop) == Some(true)
            && held(self.write_prop(comp, prop)) == Some(true)
            && instead.iter().all(|name| held(name) != Some(false))
    }

    /// The `draggable` of a value drawn at its anchor: its echo's, else as
    /// written, its source's for a copy; none for one that writes none, and
    /// for a type with no anchor.
    pub(crate) fn anchored_draggable(&self, comp: CompIdx) -> Option<bool> {
        self.component_type(comp).anchor_props()?;
        let written = self.attr_through(comp, "draggable")?;
        Some(!written.trim().eq_ignore_ascii_case("false"))
    }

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
            None => self.anchored_draggable(c).map(|d| f64::from(u8::from(d))),
        };
        draggable != Some(0.0) && !set(value(ty.hold_prop(0))) && !set(value(ty.hold_prop(1)))
    }

    /// The style number of `c` (INHERITANCE-1.5): the nearest of it and its referents
    /// that writes `styleNumber` (a literal, or a cell when its type has
    /// one), else its parent's, and so on up; with none written, its own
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
                // One that writes none, nor any of its referents, has none
                // to give where nothing names the part a write could set: a
                // cell of its holds what is around where it is planned, not
                // around `c` (`$n` in a styled `<pre>`), and a pruned load
                // keeps no such cell.
                if !self.loaded.literal_attrs.names_style_number() && !self.style_written_through(r)
                {
                    k = self.style_referent(r);
                    continue;
                }
                if let Some(v) = self.own_style_number(r, &mut reads) {
                    // Style 0 draws no graphics: a 0 written on what draws
                    // in a style's colors, or around it, is read as if it
                    // weren't written (INHERITANCE-1.5): its referent's,
                    // then its container's, decides.
                    if v != 0.0 || !graphical {
                        return (v, reads);
                    }
                }
                k = self.style_referent(r);
            }
            at = self.parent(p);
        }
        (if graphical { 1.0 } else { 0.0 }, reads)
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
                k = self.style_referent(r);
            }
            at = self.parent(p);
        }
        false
    }

    /// What `c` takes its style from: its referent, or, for a row of a list,
    /// the component its reference names (`<list>$B</list>`), of its type
    /// or one it stands for,
    /// whose style, where it is a constant, no cell of a row holds.
    fn style_referent(&self, c: CompIdx) -> Option<CompIdx> {
        self.referent(c).or_else(|| self.row_stands_for(c))
    }

    /// The component a row of a list made for an entry stands for, the one
    /// its reference names (`<list>$B</list>`), where it is of the row's
    /// type or one it stands for in a list of points (a `<vector>`,
    /// LISTS-1.4, #5803), or of a copy of a list the source's row at its
    /// place (#5800): whose style, label and hold it has.
    pub(crate) fn row_stands_for(&self, c: CompIdx) -> Option<CompIdx> {
        let made = self.components.dast_node[c.index()] == crate::dast::NodeId::NONE;
        let list = self.parent(c)?;
        if !made || self.component_type(list).entry_row().is_none() {
            return None;
        }
        let Some(&of) = self.components.settings_from.get(&c) else {
            // A row of a copy of a list stands for the row of its source at
            // its place (#5800).
            return self.copied_row(c);
        };
        let (ty, of_ty) = (self.component_type(c), self.component_type(of));
        let styled_as = (ty.style_prop()).and_then(|pi| ty.row_setting_of(of_ty, pi));
        styled_as.is_some().then_some(of)
    }

    /// What entry `c` stands for, whose label and hold it has
    /// (INHERITANCE-1.9, INHERITANCE-1.1, #5800): of a row, as
    /// [`row_stands_for`](Self::row_stands_for) finds it; of what a
    /// reference to one entry makes (`$s[2]`), that entry's row.
    pub(crate) fn entry_stands_for(&self, c: CompIdx) -> Option<CompIdx> {
        if let Some(&(list, j)) = self.components.entry_of.get(&c) {
            let row = self.component_children(list).nth(j as usize)?;
            return (row != c && self.component_type(row) == self.component_type(c)).then_some(row);
        }
        self.row_stands_for(c)
    }

    /// Whether `c` or one of its referents writes a `styleNumber`, a
    /// literal or a reference: a clone of what writes one (a module's
    /// copy) holds its value in a cell of its own.
    fn style_written_through(&self, c: CompIdx) -> bool {
        let mut k = Some(c);
        for _ in 0..64 {
            let Some(r) = k else { return false };
            if self.attr_text(r, "styleNumber").is_some() || self.references_style(r) {
                return true;
            }
            k = self.style_referent(r);
        }
        true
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

    /// The style tables: the load's, or those made with the values
    /// written as references and the reader's overrides, where there are
    /// any.
    fn style_tables(&self) -> &StyleTables {
        (self.restyled.tables.as_deref()).unwrap_or(&self.loaded.styles)
    }

    /// Make the tables again from the source, the values written as
    /// references and the reader's overrides, and the words the program
    /// reads from them: the cells whose words changed.
    pub(super) fn restyle(&mut self) -> Vec<CellIdx> {
        let Restyled { reader, live, .. } = &self.restyled;
        let settled = match &self.loaded.style_source {
            Some(compiled) if !live.is_empty() => {
                // What the compile found is all that is said: made anew
                // from the reader's values, the tables say nothing (step D).
                let mut quiet = crate::diagnostics::Sink::discarding();
                Some(crate::style::settle(&compiled.dast, live, &mut quiet))
            }
            _ => None,
        };
        let tables = match reader {
            Some(r) => Some(r.over(settled.as_ref().unwrap_or(&self.loaded.styles))),
            None => settled,
        };
        self.restyled.tables = tables.map(std::sync::Arc::new);
        self.restyle_words()
    }

    /// Make the words the program reads from the style tables again: a
    /// style's words, read through a reference, follow the tables (ADR
    /// 0126, decision 2). The cells that changed.
    fn restyle_words(&mut self) -> Vec<CellIdx> {
        let mut changed = Vec::new();
        if self.built.program.style_texts.is_empty() {
            return changed;
        }
        let tables = self.style_tables().clone();
        let built = &mut self.built;
        built.program.restyle(&tables, &mut built.sym);
        let mut sym = crate::program::SymRun {
            state: &mut built.sym,
            engine: &mut self.math.engine,
            texts: Some(crate::program::Texts {
                strings: &mut built.strings,
                interned: &mut built.interned,
                added: &mut self.session.runtime_strings,
                typed: &self.session.typed,
            }),
        };
        (built.program).run_all_tracking(&mut sym, &mut built.cells, &mut changed);
        changed
    }

    /// After a rebuild, whose program has the words of the load's tables:
    /// those of the tables made since.
    pub(super) fn restyle_rebuilt(&mut self) {
        if self.restyled.tables.is_some() {
            self.restyle_words();
        }
    }

    /// The values a `<styleDefinition>` or a `<stylePalette>` writes as a
    /// reference, as they are now: a blank one has none.
    fn live_settings(&self) -> LiveSettings {
        (self.components.scope_style_cells.iter())
            .filter_map(|(&at, &cell)| {
                let kind = crate::style::setting_key(at.1)
                    .map_or(crate::style::table::Kind::Text, |key| key.kind());
                Some((at, self.style_cell_text(kind, cell)?))
            })
            // Those a repeat or a case puts there now (#4195).
            .chain(
                (self.components.placed_styles.iter())
                    .filter(|(_, gates)| gates.iter().all(|g| self.cells[g.index()] == 1.0))
                    .map(|&(node, _)| ((node, crate::style::PLACED), String::new())),
            )
            .collect()
    }

    /// Where a tick changed a value a `<styleDefinition>` or a
    /// `<stylePalette>` writes as a reference, the scopes' tables made
    /// again, and what reads their words (#4203), folded into `out`.
    pub(super) fn follow_styles(&mut self, out: &mut crate::tick::TickOutcome) {
        // What a repeat or a case put there may be gone.
        if self.components.scope_style_cells.is_empty()
            && self.components.placed_styles.is_empty()
            && self.restyled.live.is_empty()
        {
            return;
        }
        let live = self.live_settings();
        if live == self.restyled.live {
            return;
        }
        self.restyled.live = live;
        let words = self.restyle();
        if !out.rebuilt {
            let seen: crate::fx::HashSet<CellIdx> = out.changed.iter().copied().collect();
            out.changed
                .extend(words.into_iter().filter(|c| !seen.contains(c)));
        }
        // A repeat may count, or a condition compare, a style's words.
        if !self.structure_settled() {
            match self.rebuild() {
                Ok(passes) => {
                    out.rebuilt = true;
                    out.rebuild_passes += passes;
                    out.changed.clear();
                }
                Err(e) => self.refuse(out, &e, &[]),
            }
        }
    }

    /// Give the reader's style overrides (`styleOverrides`,
    /// INHERITANCE-1.13): `json` as the host gives them, `{ palette?,
    /// styles? }`, the last layer of every scope's table; none, `null` or
    /// nothing to override clears them. Error for JSON that doesn't parse.
    pub fn set_style_overrides(&mut self, json: Option<&str>) -> Result<(), String> {
        let parsed = match json {
            Some(text) => {
                let v: serde_json::Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
                ReaderOverrides::of(&v)
            }
            None => None,
        };
        self.restyled.reader = parsed;
        self.restyle();
        Ok(())
    }

    /// The scope whose table styles `c`: that of its nearest ancestor that
    /// is one.
    fn style_scope(&self, c: CompIdx) -> Cow<'_, Scope> {
        let tables: &StyleTables = self.style_tables();
        let mut at = self.parent(c);
        while let Some(p) = at {
            let node = self.components.dast_node[p.index()];
            if node != crate::dast::NodeId::NONE
                && let Some(scope) = tables.scope(node)
            {
                return Cow::Borrowed(scope);
            }
            at = self.parent(p);
        }
        tables
            .scope(crate::dast::Dast::ROOT)
            .map_or_else(|| Cow::Owned(StyleTables::fallback()), Cow::Borrowed)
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
            k = self.referent(r);
        }
        None
    }

    /// The style of `c` (`selectedStyle`), every key, as JSON: the style
    /// its style number names in its scope, with the override attributes
    /// it, or the nearest of its referents, writes over it. Also the cells
    /// read.
    pub fn selected_style(&self, c: CompIdx) -> (String, Vec<CellIdx>) {
        let (style, reads) = self.selected_style_map(c);
        (serde_json::Value::Object(style).to_string(), reads)
    }

    /// [`selected_style`](Self::selected_style) as a value, which the view
    /// reads for each element it describes, at every tick that moves one.
    pub(crate) fn selected_style_map(&self, c: CompIdx) -> (StyleMap, Vec<CellIdx>) {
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
    ) -> StyleMap {
        // What the scope's table is made of: a change of one draws `c`
        // again (#4203).
        reads.extend(self.components.scope_style_cells.values());
        reads.extend((self.components.placed_styles.iter()).flat_map(|(_, gates)| gates));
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
                    if let Some(text) = self.style_cell_text(key.kind(), cell)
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
                k = self.referent(r);
            }
        }
        over.derive_missing_words();
        style.assign(&over);
        style.resolved_map()
    }

    /// The value of a style setting's cell, one that takes a `kind`, as the
    /// text a literal would be; none for no value.
    fn style_cell_text(&self, kind: crate::style::table::Kind, cell: CellIdx) -> Option<String> {
        let v = self.cells[cell.index()];
        if crate::program::is_missing(v) || v.is_nan() {
            return None;
        }
        Some(match kind {
            crate::style::table::Kind::Text => self.text_value(cell),
            crate::style::table::Kind::Boolean => (v != 0.0).to_string(),
            crate::style::table::Kind::Number => v.to_string(),
        })
    }
}

#[cfg(test)]
#[path = "styles.test.rs"]
mod tests;
