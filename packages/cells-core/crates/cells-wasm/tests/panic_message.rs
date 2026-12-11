//! A panic's message is recorded where the worker reads it after a trap
//! (#3038), by a hook every entry point installs. One test, in a binary of
//! its own: a panic hook is process-wide, and another test that panics or
//! sets one would race it.

use cells_core::testing::dast::{Node, build, el};

#[test]
fn a_panic_is_recorded_once_an_entry_point_ran() {
    assert_eq!(cells_wasm::take_last_panic_message(), None);
    // Any export that may run the core installs the hook.
    let dast = build([Node::from(el("document").child(el("p").text("hi")))]);
    assert!(cells_wasm::diagnose_json(&dast.to_binary()).is_ok());
    let caught = std::panic::catch_unwind(|| panic!("a core bug, on purpose"));
    assert!(caught.is_err());
    let message = cells_wasm::take_last_panic_message().unwrap_or_default();
    assert!(
        message.contains("a core bug, on purpose") && message.contains("panic_message.rs"),
        "{message}"
    );
    // A read clears it, so a later failure cannot report a stale cause.
    assert_eq!(cells_wasm::take_last_panic_message(), None);
}
