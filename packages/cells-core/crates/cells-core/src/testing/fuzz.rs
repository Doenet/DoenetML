//! What the fuzz targets run (`fuzz/fuzz_targets/`), as plain functions,
//! so the nightly fuzzer and the stable test that replays its findings
//! (`tests/fuzz_regressions.rs`) run the same code.
//!
//! Each takes bytes from outside the core, as a host passes them, and must
//! return: an error or a diagnostic for bad input, never a panic, a stack
//! overflow, or an allocation past the size budget. Each runs on a 1 MB
//! stack, wasm32's, so a recursion a native 8 MB stack would hide fails
//! here as it would in a browser.

use crate::{CompIdx, Document, LoadOptions, Request};

/// The stack each input runs on: wasm32's.
pub const STACK: usize = 1 << 20;

/// Runs `f` on a thread with a [`STACK`]-byte stack, re-raising its panic.
pub fn on_small_stack(f: impl FnOnce() + Send) {
    std::thread::scope(|s| {
        let worker = std::thread::Builder::new()
            .stack_size(STACK)
            .spawn_scoped(s, f)
            .expect("a thread");
        if let Err(panic) = worker.join() {
            std::panic::resume_unwind(panic);
        }
    });
}

/// The bytes a host hands the loader, either wire format: load them.
pub fn load(bytes: &[u8]) {
    on_small_stack(|| {
        let _ = Document::from_bytes(bytes);
    });
}

/// Math text an author writes: load it as a `<math>`, a `<number>` and
/// an attribute value.
pub fn math_text(text: &str) {
    use crate::testing::dast::{document, el};
    on_small_stack(|| {
        let dast = document([
            el("math").name("m").text(text),
            el("number").name("n").text(text),
            el("point").name("p").attr("x", text),
        ]);
        let _ = Document::load_dast(dast, LoadOptions::default());
    });
}

/// What a student can do to a loaded document: an input of
/// [`load_and_tick`], split from its DAST.
#[derive(Debug, Clone, Copy)]
enum Act {
    /// A request on the `cell`th interactive cell.
    Request { cell: usize, value: f64 },
    /// A submit of component `comp` (any component: the core decides
    /// what an answer is).
    Submit(usize),
    /// A press of component `comp`.
    Trigger(usize),
    /// Save the session and restore it into the document.
    SaveRestore,
}

/// The values a request asks for: the edges a student or a buggy host can
/// reach, then any number the bytes spell.
const VALUES: [f64; 12] = [
    0.0,
    1.0,
    -1.0,
    2.0,
    3.0,
    0.5,
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    1e9,
    -1e300,
    1e-300,
];

/// The acts `bytes` spell, three bytes each (a kind, then two of
/// argument), at most 64.
fn acts(bytes: &[u8]) -> Vec<Act> {
    bytes
        .as_chunks::<3>()
        .0
        .iter()
        .take(64)
        .map(|&[kind, lo, hi]| {
            let arg = u16::from_le_bytes([lo, hi]) as usize;
            match kind % 8 {
                0..=4 => Act::Request {
                    cell: arg,
                    value: match kind / 8 {
                        k if (k as usize) < VALUES.len() => VALUES[k as usize],
                        k => f64::from(k) * 7.5 - 100.0 + f64::from(hi),
                    },
                },
                5 => Act::Submit(arg),
                6 => Act::Trigger(arg),
                _ => Act::SaveRestore,
            }
        })
        .collect()
}

/// How many components the acts of one [`load_and_tick`] input may tick
/// through, each act counting the document's components: past it, the
/// rest are dropped. A tick that rebuilds costs as many components as the
/// document has, and a student who retypes a count fed to a repeat
/// rebuilds at each act (#3576), so 64 acts on a large document run for
/// minutes, which the nightly reports as a hang though each act is
/// bounded. A small document still runs all 64.
const WORK: usize = 50_000;

/// A document and what a student does to it: `bytes` is a four-byte
/// little-endian length, that many bytes of DAST (either wire format),
/// then the acts ([`acts`]). Each act runs as a tick, a rebuild included;
/// none may panic, and a failed rebuild leaves a document that takes the
/// next act.
pub fn load_and_tick(bytes: &[u8]) {
    let Some((len, rest)) = bytes.split_first_chunk::<4>() else {
        return;
    };
    let len = u32::from_le_bytes(*len) as usize;
    if rest.len() < len {
        return;
    }
    let (dast, acts_bytes) = rest.split_at(len);
    on_small_stack(|| {
        let Ok(mut doc) = Document::from_bytes(dast) else {
            return;
        };
        let mut work = 0;
        for act in acts(acts_bytes) {
            if work > WORK {
                break;
            }
            work += doc.n_components();
            match act {
                Act::Request { cell, value } => {
                    let cells = doc.interactive_cells();
                    if cells.is_empty() {
                        continue;
                    }
                    let cell = cells[cell % cells.len()];
                    let _ = doc.request(&[Request { cell, value }]);
                }
                Act::Submit(c) | Act::Trigger(c) if doc.n_components() == 0 => {
                    let _ = c;
                }
                Act::Submit(c) => {
                    let _ = doc.submit(CompIdx::from_index(c % doc.n_components()));
                }
                Act::Trigger(c) => {
                    let _ = doc.trigger(CompIdx::from_index(c % doc.n_components()));
                }
                Act::SaveRestore => {
                    let state = doc.save_state();
                    doc.restore_state(&state)
                        .unwrap_or_else(|e| panic!("a saved state does not restore: {e}"));
                }
            }
        }
    });
}

/// An input of [`load_and_tick`]: `dast` and the acts `acts`.
pub fn tick_input(dast: &[u8], acts: &[u8]) -> Vec<u8> {
    let mut out = (dast.len() as u32).to_le_bytes().to_vec();
    out.extend_from_slice(dast);
    out.extend_from_slice(acts);
    out
}
