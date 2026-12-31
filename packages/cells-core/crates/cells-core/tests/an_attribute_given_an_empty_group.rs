//! An attribute that takes one value, given a reference to an empty
//! `<group>`, is as if it were written empty: read as not written, with a
//! warning at it (VALUES-1.7, #5716).

mod common;

use cells_core::testing::test_utils::load;

fn warned(source: &str) -> (cells_core::Document, Vec<String>) {
    let doc = load(&format!(
        r#"<setup><group name="E"> </group></setup>{source}"#
    ))
    .unwrap();
    let mut warned = Vec::new();
    for d in doc.diagnostics() {
        if d.code == "doenet-e0072" {
            assert!(
                d.message.contains("a `<group>` with nothing"),
                "{}",
                d.message
            );
            warned.push(d.attribute.clone().unwrap());
        } else {
            assert!(d.code.starts_with("doenet-a"), "{}: {}", d.code, d.message);
        }
    }
    warned.sort();
    (doc, warned)
}

#[test]
fn a_selection_and_a_sequence_take_their_defaults() {
    let (doc, attrs) = warned(
        r#"<p name="q"><selectFromSequence from="4" to="4" numToSelect="$E"/>|<sequence to="3" step="$E"/>|<number displayDigits="$E">1.23456</number></p>"#,
    );
    assert_eq!(common::text(&doc, "q"), "4|1, 2, 3|1.23");
    assert_eq!(attrs, ["displayDigits", "numToSelect", "step"]);
}

#[test]
fn a_graph_and_what_it_holds_are_drawn_as_by_default() {
    let (doc, attrs) = warned(
        r#"<graph name="g" xMin="$E" grid="$E" showBorder="$E"><circle name="c" radius="$E"/><point name="P" draggable="$E">(1,2)</point></graph>"#,
    );
    assert_eq!(common::v(&doc, "g", "xMin"), -10.0);
    assert_eq!(common::v(&doc, "c", "radius"), 1.0);
    assert_eq!(common::v(&doc, "P", "draggable"), 1.0);
    assert_eq!(attrs, ["draggable", "grid", "radius", "showBorder", "xMin"]);
}

#[test]
fn a_list_is_left_as_it_is() {
    // No entry, as anywhere in a list.
    let doc = load(r#"<group name="E"/><p name="q"><sequence to="3" exclude="$E"/></p>"#).unwrap();
    assert!(!doc.diagnostics().iter().any(|d| d.code == "doenet-e0072"));
}
