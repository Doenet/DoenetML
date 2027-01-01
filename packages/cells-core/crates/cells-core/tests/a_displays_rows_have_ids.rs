//! An `<md>` or an `<mdn>` is sent the html id of each row it shows, in
//! order (`rowHtmlIds`): a `<ref>` to a row links to that id, and the row is
//! no element of its own.

use std::collections::HashMap;

use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use cells_core::{Document, Request};

/// The `rowHtmlIds` of each display, as JSON, in the order sent.
fn row_ids(view: &mut View, doc: &Document) -> Vec<String> {
    fn within(value: &serde_json::Value, out: &mut Vec<String>) {
        match value {
            serde_json::Value::Object(map) => {
                out.extend(map.get("rowHtmlIds").map(ToString::to_string));
                map.values().for_each(|v| within(v, out));
            }
            serde_json::Value::Array(all) => all.iter().for_each(|v| within(v, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    within(&serde_json::to_value(view.tree(doc)).unwrap(), &mut out);
    out
}

fn view(doc: &Document) -> View {
    View::new(doc, DisplayFlags::default(), HashMap::new())
}

#[test]
fn each_row_shown_in_order() {
    for (source, ids) in [
        (
            r#"<mdn><mrow name="r1">x</mrow><mrow name="r2">y</mrow></mdn>"#,
            r#"["r1","r2"]"#,
        ),
        (
            r#"<md name="d"><mrow name="r1">x</mrow><mrow hide name="r2">y</mrow><group><mrow name="r3">z</mrow></group></md>"#,
            r#"["r1","r3"]"#,
        ),
        (
            r#"<mdn><repeatForSequence name="r" length="2"><mrow name="w">x</mrow></repeatForSequence></mdn>"#,
            r#"["r:1.w","r:2.w"]"#,
        ),
    ] {
        let doc = load(source).unwrap();
        assert_eq!(row_ids(&mut view(&doc), &doc), [ids], "{source}");
    }
}

#[test]
fn none_with_no_rows_shown() {
    for source in [
        "<md>x</md>",
        "<me>x</me>",
        "<m>x</m>",
        "<men>x</men>",
        "<md><mrow hide>x</mrow></md>",
    ] {
        let doc = load(source).unwrap();
        assert!(row_ids(&mut view(&doc), &doc).is_empty(), "{source}");
    }
}

/// A row shown or hidden as the reader works comes and goes.
#[test]
fn they_follow_what_is_shown() {
    let mut doc = load(
        r#"<booleanInput name="b"/><md><mrow name="r1">x</mrow><mrow name="r2" hide="$b">y</mrow></md>"#,
    )
    .unwrap();
    let mut view = view(&doc);
    assert_eq!(row_ids(&mut view, &doc), [r#"["r1","r2"]"#]);
    let cell = doc.cell("b", "value").unwrap();
    let outcome = doc.request(&[Request { cell, value: 1.0 }]);
    let sent = serde_json::to_string(&view.after_tick(&doc, &outcome)).unwrap();
    assert!(sent.contains(r#""rowHtmlIds":["r1"]"#), "{sent}");
}
