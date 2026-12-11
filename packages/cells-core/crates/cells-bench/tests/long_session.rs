//! A long session in one document: what a student's session accumulates
//! that nothing reclaims (Doenet/DoenetML#3022). Session memory only grows
//! today: every distinct value a symbolic `<math>` takes is a new
//! expression in the engine, and every text a `<textInput>` is given is a
//! new runtime string. Each test drives one of them and holds the growth
//! to a ceiling just above today's, so a change that grows it further
//! fails here, and the change that reclaims it (#3023) lowers the ceiling.
//!
//! The wasm side, linear memory over the same drives and over reloads in
//! one instance, is `scripts/wasm-memory.mjs --session`.

use cells_core::Request;
use cells_core::testing::test_utils::load;

/// The bytes of the strings interned since load.
fn runtime_string_bytes(doc: &cells_core::Document) -> usize {
    doc.session.runtime_strings.iter().map(String::len).sum()
}

fn cell(doc: &cells_core::Document, path: &str) -> cells_core::CellIdx {
    let (comp, prop) = path.split_once('.').unwrap();
    let c = doc.resolve_path(comp).unwrap();
    doc.prop_cells(c, prop).unwrap()[0]
}

/// Drags a point 10,000 times, to a new place each time, under one
/// symbolic `<math>` of its coordinate.
#[test]
fn symbolic_drags() {
    const DRAGS: usize = 10_000;
    let mut doc = load(
        r#"<graph><point name="p">(1, 2)</point></graph>
        <math name="m" simplify>$p.x x^2 + 1</math>"#,
    )
    .unwrap();
    let x = cell(&doc, "p.x");
    let loaded = doc.math.engine.len();
    for k in 0..DRAGS {
        let t = doc.request(&[Request {
            cell: x,
            value: 2.0 + k as f64 / 8.0,
        }]);
        assert!(!t.changed.is_empty());
    }
    let grew = doc.math.engine.len() - loaded;
    eprintln!("symbolic drags: engine {loaded} after load, +{grew} after {DRAGS} drags");
    // Today: one expression per distinct drag (10,000). #3023's goal is
    // under twice the engine after load.
    assert!(
        grew <= DRAGS + DRAGS / 20,
        "the engine grew by {grew} expressions over {DRAGS} drags"
    );
}

/// Types 5,000 characters into a `<textInput>` echoed by a `<text>`, one
/// keystroke at a time, as the bridge sends them: each prefix interned,
/// then requested.
#[test]
fn text_input_keystrokes() {
    const KEYS: usize = 5_000;
    let mut doc = load(
        r#"<textInput name="ti" />
        <text name="t">$ti</text>"#,
    )
    .unwrap();
    let value = cell(&doc, "ti.value");
    let (strings, bytes) = (
        doc.session.runtime_strings.len(),
        runtime_string_bytes(&doc),
    );
    let mut typed = String::new();
    for k in 0..KEYS {
        typed.push(char::from(b'a' + (k % 26) as u8));
        let v = doc.intern(&typed);
        doc.request(&[Request {
            cell: value,
            value: v,
        }]);
    }
    let strings = doc.session.runtime_strings.len() - strings;
    let bytes = runtime_string_bytes(&doc) - bytes;
    eprintln!("textInput keystrokes: +{strings} strings, +{bytes} bytes after {KEYS} keystrokes");
    // Today every prefix is interned once (the `<text>` echoes the same
    // string): 5,000 strings, and bytes quadratic in the typed length,
    // n(n + 1)/2 = 12,502,500. #3023's goal is under 1 MB.
    let quadratic = KEYS * (KEYS + 1) / 2;
    assert!(
        bytes <= quadratic + quadratic / 20,
        "the runtime strings grew by {bytes} bytes over {KEYS} keystrokes"
    );
    assert!(
        strings <= KEYS + KEYS / 20,
        "{strings} strings over {KEYS} keystrokes"
    );
}
