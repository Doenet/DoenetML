//! A `styleNumber` read from what a reader enters is an info at the
//! attribute at load, whatever its value is then (INHERITANCE-1.5,
//! DIAGNOSTICS-2.9, #2983); and a point drawn as text outside a graph is
//! in the text color of the style around it (INHERITANCE-1.13).

use std::collections::HashMap;

use cells_core::DiagnosticKind;
use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
mod common;
use common::type_into;

/// The infos at a `styleNumber`: each its code and the value a 0 gives way
/// to, where it says one.
fn infos(src: &str) -> Vec<(String, Option<String>)> {
    let doc = load(src).unwrap();
    doc.diagnostics()
        .iter()
        .filter(|d| d.kind == DiagnosticKind::Info && d.attribute.as_deref() == Some("styleNumber"))
        .map(|d| {
            let using = d
                .message
                .split("using value `")
                .nth(1)
                .map(|s| s.trim_end_matches('`').to_string());
            (d.code.to_string(), using)
        })
        .collect()
}

fn i0048(using: &str) -> (String, Option<String>) {
    ("doenet-i0048".into(), Some(using.into()))
}

fn unwritten() -> (String, Option<String>) {
    ("cells-setting-default".into(), None)
}

/// A `styleNumber` on an object drawn as text says nothing of itself; one
/// a reader can make 0 has its info there too (#5961).
#[test]
fn a_style_on_an_object_drawn_as_text_is_reported_as_anywhere() {
    for tag in ["point", "vector", "line", "angle", "function", "parabola"] {
        assert_eq!(infos(&format!(r#"<p><{tag} styleNumber="3"/></p>"#)), []);
        assert_eq!(
            infos(&format!(
                r#"<mathInput name="n" prefill="2"/><p><{tag} styleNumber="$n"/></p>"#
            )),
            [i0048("1")],
            "{tag}"
        );
    }
    let zero = load(r#"<p><point styleNumber="0">(1,2)</point></p>"#).unwrap();
    assert!(zero.diagnostics().iter().any(|d| d.code == "doenet-e0108"));
}

#[test]
fn a_style_0_a_reader_can_enter_is_an_info_where_it_is_written() {
    // On a graphical object and on a group around one: a 0 is read as
    // not written, the default style 1 then.
    assert_eq!(
        infos(
            r#"<mathInput name="n" prefill="0"/><graph><point name="P" styleNumber="$n"/></graph><group styleNumber="$n"><graph><point name="Q"/></graph></group>"#
        ),
        [i0048("1"), i0048("1")]
    );
    // A copy's, its source's style.
    assert_eq!(
        infos(
            r#"<mathInput name="mi" prefill="0"/><graph><point name="S" styleNumber="4"/><point name="C" extend="$S" styleNumber="$mi"/></graph>"#
        ),
        [i0048("4")]
    );
    // In a graph of a style of its own, that style.
    assert_eq!(
        infos(
            r#"<mathInput name="n" prefill="2"/><graph styleNumber="3"><point styleNumber="$n">(1,2)</point></graph>"#
        ),
        [i0048("3")]
    );
    // In each iteration of a repeat, once.
    assert_eq!(
        infos(
            r#"<mathInput name="n" prefill="2"/><repeatForSequence from="1" to="2"><graph><point styleNumber="$n"/></graph></repeatForSequence>"#
        ),
        [i0048("1")]
    );
}

#[test]
fn a_style_number_a_reader_can_enter_on_text_is_an_info() {
    assert_eq!(
        infos(
            r#"<mathInput name="sn" prefill="1"/><p><m>x</m>|<m styleNumber="$sn">z</m></p><me styleNumber="$sn">v</me><text styleNumber="$sn">t</text>"#
        ),
        [unwritten(), unwritten(), unwritten()]
    );
}

#[test]
fn no_info_where_no_reader_can_leave_a_style_number_it_takes() {
    assert_eq!(
        infos(
            r#"<slider name="s" from="1" to="4" step="1"/><graph><point styleNumber="$s"/></graph>"#
        ),
        []
    );
    assert_eq!(
        infos(r#"<number name="n">2</number><graph><point styleNumber="$n"/></graph>"#),
        []
    );
}

#[test]
fn a_point_drawn_as_text_takes_the_text_color_of_the_style_around_it() {
    let mut doc = load(
        r#"<mathInput name="sn" prefill="2"/><p><text name="t" styleNumber="$sn">a</text></p><group styleNumber="$sn"><point name="P" styleNumber="5">(1,2)</point></group><p><point name="R">(3,4)</point></p>"#,
    )
    .unwrap();
    let color = |doc: &cells_core::Document, name: &str| {
        let mut view = View::new(doc, DisplayFlags::default(), HashMap::new());
        let root = view.tree(doc);
        let c = doc.resolve_path(name).unwrap();
        match &root.elements[&view.id_of(c).unwrap()] {
            Element::Component { properties, .. } => properties
                .get("selectedStyle")
                .map(|s| s["textColor"].clone()),
            Element::Error { .. } => panic!("an error box"),
        }
    };
    assert_eq!(color(&doc, "P"), color(&doc, "t"));
    assert!(color(&doc, "P").is_some());
    // None written around it: the page's text color.
    assert_eq!(color(&doc, "R"), None);
    type_into(&mut doc, "sn", "3");
    assert_eq!(color(&doc, "P"), color(&doc, "t"));
}
