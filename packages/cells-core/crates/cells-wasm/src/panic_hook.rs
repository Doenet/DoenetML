//! What a panic said (#3038). A panic in wasm is a trap, which reaches
//! JavaScript as `RuntimeError: unreachable`: nothing about what broke.
//! `console_error_panic_hook` prints the real message to the console, which
//! an author never opens, so the hook here also records it, where the
//! worker reads it after a trap ([`take_last_panic_message`]) to report the
//! failure, drop the trapped instance and start a fresh one. A panic is a
//! core bug (ADR 0114); this is how one is seen when it happens.

use std::cell::RefCell;
use std::sync::Once;

thread_local! {
    /// The message of the most recent panic, until it is read.
    static LAST_PANIC: RefCell<Option<String>> = const { RefCell::new(None) };
}

static INSTALLED: Once = Once::new();

/// Install the hooks, once: every export that may run the core calls this
/// first. `console_error_panic_hook::set_once` replaces whatever hook was
/// installed, so it goes on first, and the recording hook wraps it: both
/// run, recording first. The other order leaves only the printing one.
pub(crate) fn install() {
    console_error_panic_hook::set_once();
    INSTALLED.call_once(|| {
        let print = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            LAST_PANIC.with(|slot| *slot.borrow_mut() = Some(info.to_string()));
            print(info);
        }));
    });
}

/// The message of the most recent panic on this thread, if one happened
/// since the last read, which clears it so a later failure cannot report a
/// stale cause. The store is per thread, and there is one core per worker.
pub(crate) fn take() -> Option<String> {
    LAST_PANIC.with(|slot| slot.borrow_mut().take())
}
