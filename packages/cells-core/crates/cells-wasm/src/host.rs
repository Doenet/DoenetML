//! The host's flags, as the worker sets them on a loaded core.

use crate::Core;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
impl Core {
    /// The host's `readOnly` flag: a read-only core refuses every request
    /// and action, and changes nothing.
    pub fn set_read_only(&mut self, read_only: bool) {
        self.doc.set_read_only(read_only);
    }
}
