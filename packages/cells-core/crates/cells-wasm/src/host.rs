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
}
