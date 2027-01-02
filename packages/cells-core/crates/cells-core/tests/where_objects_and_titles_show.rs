//! What a line's direction, a hidden object, a solution's title, a value
//! named as an object, values with commas in a boolean and a block of
//! choices in an `<m>` come to (#5995).

use std::collections::HashMap;

use cells_core::Document;
use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::{Value, json};

mod common;
use common::text;

/// Asks for `to` at the ports `[x, y]` of `name`.
fn ask(doc: &mut Document, name: &str, [x, y]: [&str; 2], to: [f64; 2]) {
    let requests: Vec<_> = [(x, to[0]), (y, to[1])]
        .into_iter()
        .map(|(prop, value)| cells_core::Request {
            cell: doc.cell(name, prop).unwrap(),
            value,
        })
        .collect();
    doc.request(&requests);
}

/// The props the view sends for what `path` names.
fn props(doc: &Document, path: &str) -> serde_json::Map<String, Value> {
    let mut view = View::new(doc, DisplayFlags::default(), HashMap::new());
    let root = view.tree(doc);
    let id = view.id_of(doc.resolve_path(path).unwrap()).unwrap();
    match root.elements.get(&id) {
        Some(Element::Component { properties, .. }) => properties.clone().into_iter().collect(),
        _ => panic!("no element for {path}"),
    }
}

/// A vector a line is parallel or perpendicular to turns with it, as long
/// as it was.
#[test]
fn a_vector_turned_by_a_line_keeps_its_length() {
    for (attr, x, y) in [("parallelTo", 0.0, 5.0), ("perpendicularTo", -5.0, 0.0)] {
        let mut doc = load(&format!(
            r#"<graph><vector name="v" tail="(1,1)" displacement="(3,4)"/><line name="l" through="(0,0)" {attr}="$v"/></graph>"#
        ))
        .unwrap();
        ask(&mut doc, "l", ["x2", "y2"], [0.0, 2.0]);
        let now = |prop: &str| doc.value("v", prop).unwrap();
        let (dx, dy) = (now("headX") - now("tailX"), now("headY") - now("tailY"));
        assert!(
            (dx - x).abs() < 1e-12 && (dy - y).abs() < 1e-12,
            "{attr}: {dx}, {dy}"
        );
        assert_eq!((now("tailX"), now("tailY")), (1.0, 1.0), "{attr}");
    }
}

/// One in a hidden group too; the others keep their numbers.
#[test]
fn a_hidden_object_has_no_control() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true"/><graph name="g" addControls>
            <point name="P" hide="$b">(1,2)</point><group hide="$b"><point>(3,4)</point></group><point>(5,6)</point></graph>"#,
    )
    .unwrap();
    let numbers = |doc: &Document| -> Vec<Value> {
        props(doc, "g")["graphicalDescendantsForControls"]
            .as_array()
            .unwrap()
            .iter()
            .map(|p| p["pointNumber"].clone())
            .collect()
    };
    assert_eq!(numbers(&doc), [json!(3)]);
    let cell = doc.cell("b", "value").unwrap();
    doc.request(&[cells_core::Request { cell, value: 0.0 }]);
    assert_eq!(numbers(&doc), [json!(1), json!(2), json!(3)]);
}

#[test]
fn a_solution_is_headed_by_its_title() {
    for (tag, word) in [("solution", "Solution"), ("givenAnswer", "Answer")] {
        let doc = load(&format!(
            r#"<number name="n">2</number><{tag} name="a"><title>Why $n</title><p>x</p></{tag}><{tag} name="b"><p>y</p></{tag}>
            <{tag} name="c"><title hide>Z</title></{tag}><p name="p">$a.title|$b.title</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), format!("Why 2|{word}"));
        for (name, heading) in [("a", "Why 2"), ("b", word), ("c", word)] {
            assert_eq!(props(&doc, name)["sectionName"], heading, "{tag} {name}");
        }
    }
}

/// An error at the value, not one at the object beside it, which still
/// works; an entry of a list of points, a component, is an object.
#[test]
fn a_coordinate_is_no_object_to_click() {
    let doc = load(
        r#"<graph><point name="P">(1,2)</point><point name="Q">(3,4)</point></graph><number name="n">0</number>
        <updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$Q $P.x"/>
        <updateValue target="$n" newValue="$n+2" triggerWhenObjectsFocused="$P.y"/>"#,
    )
    .unwrap();
    let said: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.code == "cells-bad-attribute-value")
        .map(|d| d.message.clone())
        .collect();
    assert_eq!(said.len(), 2, "{said:?}");
    assert!(
        said[0].contains("$P.x") && said[1].contains("$P.y"),
        "{said:?}"
    );
    let click = |name: &str| doc.click_target(doc.resolve_path(name).unwrap());
    assert!(click("Q") && !click("P"));
}

/// But a text keeps its commas, and values in brackets are one.
#[test]
fn values_with_commas_in_a_boolean_are_no_list() {
    let boolean = |content: &str| {
        let doc = load(&format!(
            r#"<setup><list name="l">1 2</list><text name="t">a, b</text><math name="m">(1,2)</math></setup><p name="p"><boolean>{content}</boolean></p>"#
        ))
        .unwrap();
        let error = (doc.diagnostics().iter()).any(|d| d.message.contains("<list>1, 2</list>"));
        (error, text(&doc, "p"))
    };
    for bad in ["1, 2 = $l", "$l != 1, 2", "$m = (1,2) and not (1, 2 = $l)"] {
        assert!(boolean(bad).0, "{bad}");
    }
    let doc = load(r#"<number name="n">1</number><boolean>$n, 2 = 3</boolean>"#).unwrap();
    let said = |d: &cells_core::Diagnostic| d.message.contains("<list>$n, 2</list>");
    assert!(
        doc.diagnostics().iter().any(said),
        "{:?}",
        doc.diagnostics()
    );
    for good in ["$t = a, b", "$m = (1, 2)", "<list>1, 2</list> = $l"] {
        assert_eq!(boolean(good), (false, "true".into()), "{good}");
    }
}

#[test]
fn a_block_of_choices_is_not_in_the_latex() {
    let of = |inline: &str| {
        let doc = load(&format!(
            r#"<m name="m">x = <choiceInput {inline} preselectChoice="1"><choice>a</choice><choice>b</choice></choiceInput> + y</m><p name="p">$m.latex</p>"#
        ))
        .unwrap();
        let said = doc.diagnostics().iter().any(|d| d.code == "doenet-w0125");
        (said, text(&doc, "p"))
    };
    let squeezed = |(said, s): (bool, String)| (said, s.split_whitespace().collect::<String>());
    assert_eq!(squeezed(of("")), (true, "x=+y".into()));
    assert_eq!(squeezed(of(r#"inline="false""#)), (true, "x=+y".into()));
    assert_eq!(squeezed(of("inline")), (false, "x=a+y".into()));
}
