//! The binary wire format (`CDST`), as a host hands it to the loader.
#![no_main]
libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    let mut bytes = b"CDST".to_vec();
    bytes.extend_from_slice(data.strip_prefix(b"CDST").unwrap_or(data));
    cells_core::testing::fuzz::load(&bytes);
});
