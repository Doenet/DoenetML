//! A long session in one document: what a student's session accumulates
//! that nothing reclaims (Doenet/DoenetML#3022). Session memory only grows
//! today: every distinct value a symbolic `<math>` takes is a new
//! expression in the engine, and every text a `<textInput>` is given is a
//! new runtime string.
//!
//! The counts are exact and recorded in `long_session.json` beside this
//! file: a change that moves one, up or down, fails here until the file is
//! rewritten in the same change (`SPEC_UPDATE=1`, as the components' cost
//! snapshots are), so the difference shows in its diff. What a session
//! keeps is bounded besides (#3023, `document/reclaim.rs`): the strings
//! 5,000 keystrokes leave are under 1 MiB, and the expressions 10,000
//! drags leave are few, whatever the number of drags.
//!
//! The wasm side, linear memory over the same drives and over reloads in
//! one instance, is `scripts/wasm-memory.mjs --session`.

use std::collections::BTreeMap;
use std::path::PathBuf;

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

fn recorded_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/long_session.json")
}

/// Compare `now` with what `long_session.json` records under `test`, or
/// record it with `SPEC_UPDATE=1`.
fn check(test: &str, now: BTreeMap<&str, usize>) {
    // The tests share the file, so one reads and rewrites it at a time.
    static FILE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _file = FILE.lock().unwrap_or_else(|e| e.into_inner());
    let path = recorded_path();
    let mut all: BTreeMap<String, BTreeMap<String, usize>> = std::fs::read_to_string(&path)
        .ok()
        .map(|t| serde_json::from_str(&t).unwrap())
        .unwrap_or_default();
    let now: BTreeMap<String, usize> = now.into_iter().map(|(k, v)| (k.into(), v)).collect();
    if std::env::var_os("SPEC_UPDATE").is_some() {
        all.insert(test.into(), now);
        std::fs::write(&path, serde_json::to_string_pretty(&all).unwrap() + "\n").unwrap();
        return;
    }
    let recorded = all.get(test).unwrap_or_else(|| {
        panic!("{test} has nothing recorded in {path:?}: run with SPEC_UPDATE=1 to record it")
    });
    assert_eq!(
        &now, recorded,
        "{test}: the session's counts changed from what {path:?} records. If the change is \
         intended, rerun with SPEC_UPDATE=1 and commit the new file with it."
    );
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
    // What the session holds, not one expression per drag (#3023).
    let after = doc.math.engine.len();
    assert!(after <= 32, "{after} expressions after {DRAGS} drags");
    check(
        "symbolic_drags",
        BTreeMap::from([
            ("drags", DRAGS),
            ("engine_after_load", loaded),
            ("engine_after_drags", doc.math.engine.len()),
        ]),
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
    // Every prefix is interned once (the `<text>` echoes the same string),
    // and the ones nothing holds are reclaimed (#3023): what is left is the
    // last few prefixes, not n(n + 1)/2 bytes.
    let kept = runtime_string_bytes(&doc);
    assert!(kept < 1 << 20, "{kept} bytes after {KEYS} keystrokes");
    check(
        "text_input_keystrokes",
        BTreeMap::from([
            ("keystrokes", KEYS),
            ("strings_after_load", strings),
            ("string_bytes_after_load", bytes),
            (
                "strings_after_keystrokes",
                doc.session.runtime_strings.len(),
            ),
            ("string_bytes_after_keystrokes", runtime_string_bytes(&doc)),
        ]),
    );
}
