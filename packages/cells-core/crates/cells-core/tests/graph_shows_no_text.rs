//! A graph adds no text to what holds it, as in the current core: a
//! reference drawn in it (`$q`, a `<polyline>`) is never read as a text,
//! so it gets no false `doenet-w0203` (#4870).

mod common;

use cells_core::testing::test_utils::load;

const CHOICE: &str =
    r#"<choiceInput><shortDescription>s</shortDescription><choice><m>x</m></choice></choiceInput>"#;

#[test]
fn a_graph_in_a_paragraph_adds_no_text() {
    let doc = load(&format!(
        r#"<graph><shortDescription>d</shortDescription><polyline name="q" vertices="(0,0) (1,1)"/></graph>
<p name="p">a <graph><shortDescription>d</shortDescription>$q<point>(1,2)</point></graph> b</p><p name="t">[$p.text]</p>{CHOICE}"#
    ))
    .unwrap();
    assert_eq!(common::text(&doc, "t"), "[a  b]");
    assert!(
        !doc.diagnostics().iter().any(|d| d.code == "doenet-w0203"),
        "{:?}",
        doc.diagnostics()
    );
}

#[test]
fn a_reference_drawn_in_a_graph_in_a_list_item_is_no_text() {
    let doc = load(&format!(
        r#"<graph><shortDescription>d</shortDescription><polyline name="q" vertices="(0,0) (1,1)"/></graph>
<ol><li><graph><shortDescription>d</shortDescription>$q</graph></li><li>{CHOICE}</li></ol>"#
    ))
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}
