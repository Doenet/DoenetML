//! A document and what a student does to it: requests, submits, presses,
//! and a save restored (`cells_core::testing::fuzz::load_and_tick`).
#![no_main]
libfuzzer_sys::fuzz_target!(|data: &[u8]| {
    cells_core::testing::fuzz::load_and_tick(data);
});

// Three changes in four move whole elements, and one is libFuzzer's own, of
// bytes, which the first can't make of an input that isn't a tree.
libfuzzer_sys::fuzz_mutator!(|data: &mut [u8], size: usize, max_size: usize, seed: u32| {
    let changed = (seed % 4 != 0)
        .then(|| cells_core::testing::mutate::mutate_ticked(&data[..size], &data[..size], seed.into()))
        .flatten()
        .filter(|out| out.len() <= max_size);
    match changed {
        Some(out) => {
            data[..out.len()].copy_from_slice(&out);
            out.len()
        }
        None => libfuzzer_sys::fuzzer_mutate(data, size, max_size),
    }
});

// Parts of one document put in another; 0, none, where either isn't a tree.
libfuzzer_sys::fuzz_crossover!(|data1: &[u8], data2: &[u8], out: &mut [u8], seed: u32| {
    match cells_core::testing::mutate::mutate_ticked(data1, data2, seed.into()) {
        Some(made) if made.len() <= out.len() => {
            out[..made.len()].copy_from_slice(&made);
            made.len()
        }
        _ => 0,
    }
});
