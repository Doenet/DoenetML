//! A periodic set with no period, or with no offsets, is a blank, its
//! period a blank and its `asList` empty (VALUES-2.3, #4933); an evaluation
//! with no arguments is a blank with an error (LISTS-1.7, #5390, #5981).

mod common;

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

#[test]
fn a_periodic_set_with_a_part_missing_is_a_blank() {
    let doc = load(
        r#"<periodicSet name="e" offsets="1"/><periodicSet name="f" period="7"/><p name="p">[$e.period] [$e.offsets] [$e.asList] [$f.asList] <boolean><periodicSet/> = <periodicSet/></boolean></p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "[＿] [1] [] [] false");
}

#[test]
fn an_evaluation_of_nothing_is_a_blank_with_an_error() {
    let doc = load(
        r#"<setup><function name="f" variables="x y">x+y</function><function name="g">2x</function></setup><p name="p">$$f()|$$g()|$$g(1)</p>"#,
    )
    .unwrap();
    let kinds: Vec<_> = doc.diagnostics().iter().map(|d| d.kind).collect();
    assert_eq!(kinds, [DiagnosticKind::Error; 2]);
    assert_eq!(common::text(&doc, "p"), "＿|＿|2");
}
