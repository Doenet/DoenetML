//! DAST JSON, as a host hands it to the loader.
#![no_main]
libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    // The binary format has its own target.
    if !data.starts_with(b"CDST") {
        cells_core::testing::fuzz::load(data);
    }
});
