//! Math text an author writes, in a `<math>`, a `<number>` and an
//! attribute.
#![no_main]
libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        cells_core::testing::fuzz::math_text(text);
    }
});
