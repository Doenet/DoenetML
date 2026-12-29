//! A pretzel, a matching and a card sort send whether they show their
//! correctness and color it (answer.show-correctness,
//! answer.color-correctness), which their renderers read.

use std::collections::HashMap;

use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::Value;

/// Prop `prop` of the element named `name` in the view of `doenet`.
fn sent(doenet: &str, name: &str, prop: &str) -> Value {
    let doc = load(doenet).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = view.tree(&doc);
    let id = view.id_of(doc.resolve_path(name).unwrap()).unwrap();
    match &root.elements[&id] {
        Element::Component {
            properties: data_props,
            ..
        } => data_props.get(prop).cloned().unwrap_or(Value::Null),
        Element::Error { .. } => panic!("an error box"),
    }
}

const PRETZEL: &str = "<problem><statement>1+1</statement><answer>2</answer></problem>\
    <problem><statement>2+2</statement><answer>4</answer></problem>";

#[test]
fn a_pretzel_sends_its_correctness_settings() {
    let shown = format!(r#"<pretzel name="pz">{PRETZEL}</pretzel>"#);
    assert_eq!(sent(&shown, "pz", "showCorrectness"), Value::from(true));
    assert_eq!(sent(&shown, "pz", "colorCorrectness"), Value::from(true));
    let hidden = format!(r#"<pretzel name="pz" showCorrectness="false">{PRETZEL}</pretzel>"#);
    assert_eq!(sent(&hidden, "pz", "showCorrectness"), Value::from(false));
    assert_eq!(sent(&hidden, "pz", "colorCorrectness"), Value::from(false));
    let plain = format!(r#"<pretzel name="pz" colorCorrectness="false">{PRETZEL}</pretzel>"#);
    assert_eq!(sent(&plain, "pz", "showCorrectness"), Value::from(true));
    assert_eq!(sent(&plain, "pz", "colorCorrectness"), Value::from(false));
}

#[test]
fn a_matching_and_a_card_sort_send_whether_they_show_correctness() {
    let matching = r#"<matching name="m" showCorrectness="false">
        <pair><premise>a</premise><response>1</response></pair>
        <pair><premise>b</premise><response>2</response></pair></matching>"#;
    assert_eq!(sent(matching, "m", "showCorrectness"), Value::from(false));
    let card_sort = r#"<cardSort name="c">
        <pile><card>a</card></pile><pile><card>b</card></pile></cardSort>"#;
    assert_eq!(sent(card_sort, "c", "showCorrectness"), Value::from(true));
}
