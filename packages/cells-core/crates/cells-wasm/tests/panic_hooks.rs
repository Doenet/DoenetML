//! The hooks the binding installs at instantiation record a panic's
//! message where the worker reads it after a trap (#3038). One test, in a
//! binary of its own: a panic hook is process-wide, and another test that
//! panics or sets one would race it.

#[test]
fn the_installed_hooks_record_a_panics_message_once() {
    assert_eq!(cells_wasm::take_last_panic_message(), None);
    // As wasm-bindgen runs it when the module is instantiated.
    cells_wasm::install_panic_hooks();
    let caught = std::panic::catch_unwind(|| panic!("a core bug, on purpose"));
    assert!(caught.is_err());
    let message = cells_wasm::take_last_panic_message().unwrap_or_default();
    assert!(
        message.contains("a core bug, on purpose") && message.contains("panic_hooks.rs"),
        "{message}"
    );
    // A read clears it, so a later failure cannot report a stale cause.
    assert_eq!(cells_wasm::take_last_panic_message(), None);
}
