//! A reference to a `<matrixInput>` in a list or a sort is one entry, its
//! matrix: an input referenced in a list is its value (REFERENCES-1.11,
//! LISTS-1.3, #5150).

use cells_core::testing::test_utils::load;
mod common;

#[test]
fn a_matrix_input_in_a_list_is_one_entry() {
    let doc = load(
        r#"<p name="p1"><list name="l">1 $mi</list></p><p name="p2"><sort>$mi 1</sort></p><p name="p3">$l.numItems</p> <matrixInput name="mi" prefill="(a,b)"/>"#,
    )
    .unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(common::text(&doc, "p3"), "2");
    assert!(!common::text(&doc, "p1").contains('＿'));
    assert!(!common::text(&doc, "p2").contains('＿'));
}
