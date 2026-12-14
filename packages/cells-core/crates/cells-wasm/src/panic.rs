//! What a panic leaves for the worker to report. A panic in wasm is a trap,
//! which reaches JavaScript as `RuntimeError: unreachable`: true, and useless
//! to an author. The hook installed at instantiation records the panic's
//! message, with its file and line, where the worker reads it after the trap
//! (`take_last_panic_message`) and puts it on the viewer's failure screen.
//! The worker then drops the instance, which the trap left with its borrows
//! held and its stack pointer where the panic left it, and instantiates the module
//! afresh (`__wbg_reset_state`, `cells/loadCellsCore.ts`).

#[cfg(feature = "test-trap")]
use crate::Core;
use std::cell::RefCell;
use std::panic;
use wasm_bindgen::prelude::*;

thread_local! {
    /// The message of the latest panic on this thread, until it is taken.
    static LAST_PANIC_MESSAGE: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Install the hooks, once per instance: wasm-bindgen runs it when the
/// module is instantiated, so every entry point, the free functions as well
/// as `Core`'s methods, records its panics.
///
/// The recording hook wraps the printing one, so both run: installed the
/// other way round, `set_once` (itself a `set_hook`) would replace it.
#[wasm_bindgen(start)]
pub fn install_panic_hooks() {
    console_error_panic_hook::set_once();
    static RECORDING: std::sync::Once = std::sync::Once::new();
    RECORDING.call_once(|| {
        let printing = panic::take_hook();
        panic::set_hook(Box::new(move |info| {
            record(info.to_string());
            printing(info);
        }));
    });
}

fn record(message: String) {
    LAST_PANIC_MESSAGE.with(|slot| *slot.borrow_mut() = Some(message));
}

/// The message of the latest panic on this thread, clearing it, so a later
/// failure cannot report a stale cause.
///
/// A free function, not a method: it is read just after a trap, and the
/// trapping method's glue held a borrow of its `Core` that the trap never
/// released, so any method of that `Core` would throw "recursive use of an
/// object" instead of answering.
#[wasm_bindgen]
pub fn take_last_panic_message() -> Option<String> {
    LAST_PANIC_MESSAGE.with(|slot| slot.borrow_mut().take())
}

#[cfg(feature = "test-trap")]
#[wasm_bindgen]
impl Core {
    /// Panic with `message`, in a method that holds this core mutably
    /// borrowed, as a bug in a tick would: for the worker's test of its
    /// recovery from a trap. Only in the test build (`test-trap`: no shipped
    /// export panics on purpose, ADR 0114, proposed in #3117).
    pub fn panic_for_test(&mut self, message: &str) {
        panic!("{message}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The store-and-clear contract. The hook itself is not installed here:
    /// `set_hook` is process-global, and `cargo test` runs tests that panic
    /// on other threads.
    #[test]
    fn take_returns_the_recorded_message_once() {
        record("panicked at src/lib.rs:1:1:\nboom".into());
        assert!(take_last_panic_message().unwrap().contains("boom"));
        assert!(take_last_panic_message().is_none());
    }
}
