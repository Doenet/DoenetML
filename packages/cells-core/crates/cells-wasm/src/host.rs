//! The host's flags, as the worker applies them to a loaded core: the
//! document's `readOnly`, and what the bridge reads to withhold what the
//! display flags hide. `maxNumAttempts` and `autoSubmit` are load options,
//! the constructor's.

use crate::Core;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl Core {
    /// The host's `readOnly` flag: a read-only core refuses every request
    /// and action, and changes nothing.
    pub fn set_read_only(&mut self, read_only: bool) {
        self.doc.set_read_only(read_only);
    }

    /// Every variant the document may be, whether or not it was loaded as
    /// one, as JSON: `{allPossibleVariants, allVariantNames}` (ADR 0085),
    /// what a host lists before it picks a variant.
    pub fn all_possible_variants_json(&self) -> String {
        let (all, names) = self.doc.all_possible_variants();
        serde_json::json!({ "allPossibleVariants": all, "allVariantNames": names }).to_string()
    }

    /// The tag the element component `idx` was made from was written with
    /// (a `<feedback>` is a `<conditionalContent>`), for the bridge's
    /// display flags; None for a component made from no element.
    pub fn written_tag(&self, idx: u32) -> Option<String> {
        if (idx as usize) >= self.doc.n_components() {
            return None;
        }
        self.doc
            .written_tag(cells_core::CompIdx::new(idx))
            .map(str::to_string)
    }

    /// Attribute `name` of component `idx` as written, else as the nearest
    /// of its referents writes it, one given by a reference (`switchable="$b"`)
    /// as what it now holds: for the bridge, which has only the text.
    pub fn attr_through(&self, idx: u32, name: &str) -> Option<String> {
        if (idx as usize) >= self.doc.n_components() {
            return None;
        }
        self.doc.attr_through(cells_core::CompIdx::new(idx), name)
    }
}
