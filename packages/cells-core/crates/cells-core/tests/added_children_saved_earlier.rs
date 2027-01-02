//! What an earlier alpha saved of added children is restored as it was
//! (ADR 0148): which button made each addition was a number there, and a
//! target with one button had no record of it, though a copy of that button
//! is a second one now (#6021, #6016). The saves were recorded from the
//! last commit that wrote them so.

use cells_core::testing::test_utils::load;
use cells_core::{Child, CompIdx, Document};
use serde_json::Value;

fn text(doc: &Document, c: CompIdx) -> String {
    let mut out = String::new();
    for child in doc.children(c) {
        match child {
            Child::Text(t) => out.push_str(t),
            Child::Component(k) if doc.component_type(k).tag() == "number" => {
                let value = doc.component_type(k).prop_index("value").unwrap();
                out.push_str(&doc.cells[doc.comp_cells(k)[value].index()].to_string());
            }
            Child::Component(k) => out.push_str(&text(doc, k)),
        }
    }
    out
}

/// What the targets of `shows` show in `doc`, written as it is.
fn shown(doc: &Document, shows: &str) -> String {
    let names = shows.split(' ').map(|s| s.split('=').next().unwrap());
    let all = names.map(|n| format!("{n}={}", text(doc, doc.resolve_path(n).unwrap())));
    all.collect::<Vec<_>>().join(" ")
}

#[test]
fn it_shows_what_it_showed_and_takes_more() {
    let cases: Value =
        serde_json::from_str(include_str!("added_children_saved_earlier.json")).unwrap();
    for case in cases.as_array().unwrap() {
        let (src, shows) = (
            case["source"].as_str().unwrap(),
            case["shows"].as_str().unwrap(),
        );
        let mut doc = load(src).unwrap();
        doc.restore_state(&case["saved"].to_string()).unwrap();
        assert_eq!(shown(&doc, shows), shows, "{src}");
        // Saved again, and after another press of each button.
        for name in ["", "one", "two", "s.one", "c.one", "r[2].one"] {
            if let Some(button) = doc.resolve_path(name).filter(|_| !name.is_empty()) {
                let before = shown(&doc, shows);
                doc.act(button, "trigger", &[]);
                assert_ne!(shown(&doc, shows), before, "{name} in {src}");
            }
            let mut again = load(src).unwrap();
            again.restore_state(&doc.save_state()).unwrap();
            assert_eq!(shown(&again, shows), shown(&doc, shows), "{name} in {src}");
        }
    }
}
