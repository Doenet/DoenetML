//! A change to a label whose one literal text is inside inline markup
//! (`<label><em>Hello</em></label>`) lands in the markup, as one to a label
//! of the text alone does: an `<updateValue>`'s and what is typed into an
//! input bound to it, drawn and saved (INHERITANCE-1.9, #5791).

mod common;

use std::collections::HashMap;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

/// The input `a`'s label as the view draws it.
fn drawn(doc: &Document) -> serde_json::Value {
    let mut view = View::new(doc, DisplayFlags::default(), HashMap::new());
    let root = serde_json::to_value(view.tree(doc)).unwrap();
    let id = view.id_of(doc.resolve_path("a").unwrap()).unwrap();
    root["elements"][id.to_string()]["properties"]["label"].clone()
}

/// The text drawn under element `name`, through the elements it holds.
fn drawn_text(doc: &Document, name: &str) -> String {
    let mut view = View::new(doc, DisplayFlags::default(), HashMap::new());
    let root = serde_json::to_value(view.tree(doc)).unwrap();
    let id = view.id_of(doc.resolve_path(name).unwrap()).unwrap();
    fn walk(root: &serde_json::Value, id: &str, out: &mut String) {
        for child in root["elements"][id]["children"]
            .as_array()
            .into_iter()
            .flatten()
        {
            match child {
                serde_json::Value::String(t) => out.push_str(t),
                serde_json::Value::Number(k) => walk(root, &k.to_string(), out),
                _ => {}
            }
        }
    }
    let mut out = String::new();
    walk(&root, &id.to_string(), &mut out);
    out
}

fn type_text(doc: &mut Document, name: &str, s: &str) {
    let input = doc.resolve_path(name).unwrap();
    let id = doc.typed_text(s);
    doc.act(input, "updateImmediateValue", &[id]);
    doc.act(input, "updateValue", &[]);
}

#[test]
fn a_change_lands_in_the_markup() {
    let src = r#"<textInput name="a"><label><em>Hello</em></label></textInput><p name="p">$a.label</p>
<updateValue name="ua" target="$a.label" newValue="Bye" type="text"/><textInput name="tb" bindValueTo="$a.label"/>"#;
    let mut doc = load(src).unwrap();
    assert!(
        (doc.diagnostics().iter()).all(|d| d.code != "doenet-w0223"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(common::text(&doc, "p"), "Hello");
    assert_eq!(drawn(&doc), "Hello");
    let ua = doc.resolve_path("ua").unwrap();
    doc.act(ua, "updateValue", &[]);
    assert_eq!(common::text(&doc, "p"), "Bye");
    assert_eq!(drawn(&doc), "Bye");
    assert_eq!(drawn_text(&doc, "p"), "Bye");
    type_text(&mut doc, "tb", "Yes");
    assert_eq!(common::text(&doc, "p"), "Yes");
    let saved = doc.save_state();
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(common::text(&fresh, "p"), "Yes");
}

#[test]
fn in_a_q_it_lands_between_the_quotes() {
    let src = r#"<textInput name="a"><label><q><em>Hi</em></q></label></textInput><p name="p">$a.label</p>
<updateValue name="ua" target="$a.label" newValue='"Ho"' type="text"/>"#;
    let mut doc = load(src).unwrap();
    assert!(
        (doc.diagnostics().iter()).all(|d| d.code != "doenet-w0223"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(common::text(&doc, "p"), "\u{201c}Hi\u{201d}");
    assert_eq!(drawn(&doc), "\u{201c}Hi\u{201d}");
    let ua = doc.resolve_path("ua").unwrap();
    doc.act(ua, "updateValue", &[]);
    assert_eq!(common::text(&doc, "p"), "\u{201c}Ho\u{201d}");
    // The `<q>` drawn holds the text, its renderer adding the quotes.
    assert_eq!(drawn_text(&doc, "p"), "Ho");
    assert_eq!(drawn(&doc), "\u{201c}Ho\u{201d}");
}
