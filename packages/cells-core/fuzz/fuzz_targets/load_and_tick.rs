//! A document and what a student does to it: requests, submits, presses,
//! and a save restored (`cells_core::testing::fuzz::load_and_tick`).
#![no_main]
libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    cells_core::testing::fuzz::load_and_tick(data);
});
