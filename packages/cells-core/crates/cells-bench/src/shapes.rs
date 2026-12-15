//! The synthetic shapes, which live with the performance gate
//! (`cells_gate::shapes`, built without the core's `testing`), and the
//! fingerprint the benches compare evaluators by.

pub use cells_gate::shapes::*;

use cells_core::Document;

/// A hash of every component's live props by tree path, independent of how
/// cells are laid out: two cores that hold the same values give the same
/// hash, whatever their cell indices.
pub fn fingerprint(doc: &Document) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |bytes: &[u8]| {
        for &b in bytes {
            h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
        }
    };
    for (path, c) in crate::script::tree(doc) {
        eat(path.as_bytes());
        for (i, def) in doc.component_type(c).prop_defs().iter().enumerate() {
            // A dead prop is not computed (ADR 0019): its value is no
            // difference.
            if !doc.is_live(doc.comp_cells(c)[i]) {
                continue;
            }
            eat(def.name.as_bytes());
            let v = doc.cells[doc.comp_cells(c)[i].index()];
            // All NaNs alike, so a NaN's payload is not a difference.
            let v = if v.is_nan() { f64::NAN } else { v };
            eat(&v.to_bits().to_le_bytes());
        }
    }
    h
}
