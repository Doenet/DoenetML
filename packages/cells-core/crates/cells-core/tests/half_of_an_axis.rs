//! A graph's `displayXAxis` and `displayYAxis` take the words `full`,
//! `none`, `positiveOnly` and `negativeOnly` as well as true and false, a
//! reference to a text read as them; the property is whether any of the
//! axis is drawn (graph.half-axis, #5630).

use std::collections::HashMap;

use cells_core::Document;
use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::Value;

/// Each graph's x axis, drawn or not, and how much of it.
fn axes(doc: &Document, name: &str) -> (Value, Value, Value, Value) {
    let mut view = View::new(doc, DisplayFlags::default(), HashMap::new());
    let root = view.tree(doc);
    let c = doc.resolve_path(name).unwrap();
    let Element::Component { properties: p, .. } = &root.elements[&view.id_of(c).unwrap()] else {
        panic!("an error box");
    };
    (
        p["displayXAxis"].clone(),
        p["xAxisPortion"].clone(),
        p["displayYAxis"].clone(),
        p["yAxisPortion"].clone(),
    )
}

fn codes(doc: &Document) -> Vec<(String, String)> {
    doc.diagnostics()
        .iter()
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| (d.code.to_string(), d.attribute.clone().unwrap_or_default()))
        .collect()
}

fn v(b: bool, portion: &str) -> (Value, Value) {
    (Value::from(b), Value::from(portion))
}

#[test]
fn the_words_written() {
    let doc = load(
        r#"<graph name="g1" displayXAxis="positiveOnly" displayYAxis="negativeOnly"/>
        <graph name="g2" displayXAxis="NegativeOnly" displayYAxis="positiveonly"/>
        <graph name="g3" displayXAxis="full" displayYAxis="none"/>
        <graph name="e" extend="$g1"/><graph name="w" extend="$g1" displayXAxis="false"/>"#,
    )
    .unwrap();
    assert!(codes(&doc).is_empty(), "{:?}", codes(&doc));
    let x = |n: &str| {
        let (a, b, _, _) = axes(&doc, n);
        (a, b)
    };
    let y = |n: &str| {
        let (_, _, a, b) = axes(&doc, n);
        (a, b)
    };
    assert_eq!(x("g1"), v(true, "positiveOnly"));
    assert_eq!(y("g1"), v(true, "negativeOnly"));
    assert_eq!(x("g2"), v(true, "negativeOnly"));
    assert_eq!(y("g2"), v(true, "positiveOnly"));
    assert_eq!(x("g3"), v(true, "full"));
    assert_eq!(y("g3").0, Value::from(false));
    assert_eq!(x("e"), v(true, "positiveOnly"));
    assert_eq!(x("w").0, Value::from(false));
    assert_eq!(doc.value("g3", "displayYAxis"), Some(0.0));
    assert_eq!(doc.value("g1", "displayYAxis"), Some(1.0));
}

#[test]
fn turned_off_and_on_through_an_input_half_is_drawn_in_full() {
    let src = r#"<graph name="g" displayXAxis="negativeOnly"/><booleanInput name="b" bindValueTo="$g.displayXAxis"/>"#;
    let mut doc = load(src).unwrap();
    let set = |doc: &mut Document, value: f64| {
        let cell = doc.cell("b", "value").unwrap();
        let _ = doc.request(&[cells_core::Request { cell, value }]);
        let (a, b, _, _) = axes(doc, "g");
        (a, b)
    };
    assert_eq!(set(&mut doc, 1.0), v(true, "negativeOnly"));
    assert_eq!(set(&mut doc, 0.0).0, Value::from(false));
    assert_eq!(set(&mut doc, 1.0), v(true, "full"));
    let saved = doc.save_state();
    let mut doc = load(src).unwrap();
    doc.restore_state(&saved).unwrap();
    let (a, b, _, _) = axes(&doc, "g");
    assert_eq!((a, b), v(true, "full"));
}

#[test]
fn a_text_that_is_none_of_the_words_is_a_warning_and_the_axis_is_drawn() {
    let doc = load(
        r#"<text name="w">foo</text><text name="t">true</text><text name="p">positiveOnly</text>
        <graph name="g1" displayXAxis="$w"/><graph name="g2" displayXAxis="$t"/>
        <graph name="g3" displayXAxis="$p"/><graph name="g4" displayXAxis="$t = true"/>"#,
    )
    .unwrap();
    let warned: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0279")
        .map(|d| d.message.clone())
        .collect();
    assert_eq!(warned.len(), 2, "{warned:?}");
    assert!(warned[0].contains("the text `foo`"), "{warned:?}");
    for (g, portion) in [
        ("g1", "full"),
        ("g2", "full"),
        ("g3", "positiveOnly"),
        ("g4", "full"),
    ] {
        let (a, b, _, _) = axes(&doc, g);
        assert_eq!((a, b), v(true, portion), "{g}");
    }
}

#[test]
fn a_text_that_can_change_is_an_info_unless_a_choice_input_always_holds_a_word() {
    let doc = load(
        r#"<choiceInput name="c1" preselectChoice="1"><choice>positiveOnly</choice><choice>none</choice></choiceInput>
        <choiceInput name="c2"><choice>full</choice><choice>none</choice></choiceInput>
        <textInput name="ti"/><text name="t">none</text><updateValue target="$t" type="text" newValue="foo"/>
        <graph name="g1" displayXAxis="$c1"/><graph name="g2" displayXAxis="$c2"/>
        <graph name="g3" displayXAxis="$ti"/><graph name="g4" displayXAxis="$t"/>"#,
    )
    .unwrap();
    let infos = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-w0279")
        .count();
    assert_eq!(infos, 3, "{:?}", codes(&doc));
    let (a, b, _, _) = axes(&doc, "g1");
    assert_eq!((a, b), v(true, "positiveOnly"));
    assert_eq!(axes(&doc, "g4").0, Value::from(false));
}

#[test]
fn a_conditional_that_shows_nothing_is_as_if_not_written() {
    let mut doc = load(
        r#"<booleanInput name="b"/><conditionalContent name="w" hide><case condition="$b"><text>positiveOnly</text></case></conditionalContent>
        <graph name="g" displayXAxis="$w"/>"#,
    )
    .unwrap();
    let (a, b, _, _) = axes(&doc, "g");
    assert_eq!((a, b), v(true, "full"));
    let cell = doc.cell("b", "value").unwrap();
    let _ = doc.request(&[cells_core::Request { cell, value: 1.0 }]);
    let (a, b, _, _) = axes(&doc, "g");
    assert_eq!((a, b), v(true, "positiveOnly"));
}
