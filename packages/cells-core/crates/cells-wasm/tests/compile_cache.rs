//! The binding's compile-cache exports reach the core's cache (#3132): a
//! load keeps its source's compile, `set_compile_cache_capacity` bounds it,
//! and `clear_compile_cache` empties it. The cache is per thread, and each
//! test runs on its own.

use cells_core::testing::test_utils::dast_json;
use cells_wasm::{Core, clear_compile_cache, compile_cache_len, set_compile_cache_capacity};

fn load(source: &str) -> Core {
    Core::new(
        dast_json(source).into_bytes(),
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    )
    .unwrap_or_else(|_| panic!("loads"))
}

#[test]
fn a_load_keeps_its_compile_and_clear_forgets_it() {
    clear_compile_cache();
    let _a = load("<number name=\"n\">1</number>");
    assert_eq!(compile_cache_len(), 1);
    // The same source again takes the kept compile: still one.
    let _b = load("<number name=\"n\">1</number>");
    assert_eq!(compile_cache_len(), 1);
    let _c = load("<number name=\"n\">2</number>");
    assert_eq!(compile_cache_len(), 2);
    clear_compile_cache();
    assert_eq!(compile_cache_len(), 0);
}

#[test]
fn the_capacity_bounds_the_cache_and_zero_turns_it_off() {
    clear_compile_cache();
    set_compile_cache_capacity(1);
    let _a = load("<number>1</number>");
    let _b = load("<number>2</number>");
    assert_eq!(compile_cache_len(), 1);
    set_compile_cache_capacity(0);
    assert_eq!(compile_cache_len(), 0);
    let _c = load("<number>3</number>");
    assert_eq!(compile_cache_len(), 0);
}
