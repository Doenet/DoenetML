//! A graph's axis label written as literal text is state, as a `<text>`'s:
//! what an input bound to the graph's `xLabel` or an `<updateValue>` writes
//! is kept, and saved (#3000).

use std::collections::HashMap;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

/// The graph `g`'s `xLabel` as the view draws it.
fn drawn(doc: &Document) -> serde_json::Value {
    let mut view = View::new(doc, DisplayFlags::default(), HashMap::new());
    let root = serde_json::to_value(view.flat_dast(doc)).unwrap();
    let id = view.id_of(doc.resolve_path("g").unwrap()).unwrap();
    root["elements"][id.to_string()]["data"]["props"]["xLabel"].clone()
}

fn label(doc: &Document, prop: &str) -> String {
    doc.text_value(doc.cell("g", prop).unwrap())
}

fn type_text(doc: &mut Document, name: &str, s: &str) {
    let input = doc.resolve_path(name).unwrap();
    let id = doc.typed_text(s);
    doc.act(input, "updateImmediateValue", &[id]);
    doc.act(input, "updateValue", &[]);
}

#[test]
fn an_axis_label_of_literal_text_takes_what_is_typed_and_keeps_it() {
    let src = r#"<graph name="g"><xLabel>x</xLabel></graph>
    <textInput name="tx" bindValueTo="$g.xLabel"/><textInput name="ty" bindValueTo="$g.yLabel"/>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(label(&doc, "xLabel"), "x");
    assert_eq!(drawn(&doc), "x");
    type_text(&mut doc, "tx", "time");
    assert_eq!(drawn(&doc), "time");
    type_text(&mut doc, "ty", "height");
    assert_eq!(
        (label(&doc, "xLabel"), label(&doc, "yLabel")),
        ("time".into(), "height".into())
    );
    let saved = doc.save_state();
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(
        (label(&fresh, "xLabel"), label(&fresh, "yLabel")),
        ("time".into(), "height".into())
    );
}

#[test]
fn an_update_value_writes_an_axis_label_of_literal_text() {
    let src = r#"<graph name="g"><xLabel>x</xLabel></graph>
    <updateValue name="uvx" target="$g.xLabel" type="text" newValue="s"><label>x-label</label></updateValue>"#;
    let mut doc = load(src).unwrap();
    let uv = doc.resolve_path("uvx").unwrap();
    doc.act(uv, "updateValue", &[]);
    assert_eq!(label(&doc, "xLabel"), "s");
}
