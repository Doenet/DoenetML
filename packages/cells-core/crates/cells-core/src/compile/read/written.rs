//! Well-formedness on written entries (ADR 0105 §3): a literal index into
//! an element written with its entries names one of them, or is an error
//! at load (`cells-no-entry`, DIAGNOSTICS-2.7).
//!
//! This is a check, not an analysis. It reads two literals the author
//! wrote, the element's own text and the index, and no fact about a value:
//! an element that takes its value from somewhere else (an `extend`, a
//! reference in its text) is not written with its entries, and any index
//! into it loads, the missing value where it names nothing (ADR 0041).

use crate::compile::*;

impl SourceReader<'_> {
    /// How many entries element `e` of template `t` is written with: a
    /// `<math>` whose own text is a parenthesized tuple has its entries,
    /// one whose own text has no brackets or top-level commas none. `None`
    /// for an element not written with its entries: one with an `extend`
    /// or no text of its own, a reference in its text, a bracketed value,
    /// any other type.
    pub(in crate::compile) fn written_entries(&self, t: TemplateId, e: ElemId) -> Option<usize> {
        let el = self.elem(t, e);
        if el.node == NodeId::NONE
            || el.extend.is_some()
            || !matches!(el.planned_as.def().settle, Some(Settle::FromMathText(_)))
        {
            return None;
        }
        let mt = self.math_text(self.dast.children(el.node)).ok()?;
        if !mt.macros.is_empty() {
            return None;
        }
        let toks = mt.tokens();
        // No text of its own is no entries written, not none.
        if toks.is_empty() {
            return None;
        }
        if let Some(entries) = expr::tuple_entries(toks) {
            return Some(entries.len());
        }
        let bracketed = toks
            .iter()
            .any(|t| t.opens() || t.closes() || *t == Token::Comma);
        (!bracketed).then_some(0)
    }

    /// An error when `index` is a written literal that names none of the
    /// `n` entries element `e` is written with, or holds in cells of its
    /// own (DIAGNOSTICS-2.7). An index that is not a literal is never one.
    pub(in crate::compile) fn entry_written(
        &self,
        index: &IndexPlan,
        n: usize,
        t: TemplateId,
        e: ElemId,
        display: impl std::fmt::Display,
    ) -> Result<()> {
        let Some(entry) = index.constant_value() else {
            return Ok(());
        };
        if index.entry_in(n).is_some() {
            return Ok(());
        }
        let has = match n {
            0 => "has no entries".to_string(),
            1 => "has 1 entry".to_string(),
            n => format!("has {n} entries"),
        };
        Err(Error::NoEntry {
            display: display.to_string(),
            entry,
            referent: format!("${}", self.elem_label(t, e)),
            has,
        })
    }
}
