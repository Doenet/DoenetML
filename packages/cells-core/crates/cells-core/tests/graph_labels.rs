//! A graph's labels (#3344): `<xLabel>` and `<yLabel>` are types of their
//! own, so the viewer knows which axis each labels; a `<label>` placed in
//! a graph has an anchor, as a text in a graph has.

mod common;
use cells_core::testing::test_utils::load;

#[test]
fn an_x_label_and_a_y_label_are_types_of_their_own() {
    let doc = load(
        r#"<graph><shortDescription>axes</shortDescription>
             <xLabel name="xl">time</xLabel><yLabel name="yl">height</yLabel></graph>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    let tag = |name: &str| doc.component_type(doc.resolve_path(name).unwrap()).tag();
    assert_eq!(tag("xl"), "xLabel");
    assert_eq!(tag("yl"), "yLabel");
}

#[test]
fn a_label_in_a_graph_has_an_anchor() {
    let doc = load(
        r#"<graph><shortDescription>a label</shortDescription>
             <label name="l" anchor="(1,2)" positionFromAnchor="left">hi</label>
             <point name="P">(3,4)<label name="pl">P</label></point></graph>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(doc.value("l", "anchorX"), Some(1.0));
    assert_eq!(doc.value("l", "anchorY"), Some(2.0));
    // A point's label is its owner's, never drawn or dragged by itself:
    // its anchor holds no value.
    assert!(doc.value("pl", "anchorX").is_none_or(f64::is_nan));
}
