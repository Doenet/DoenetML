//! A math written around a conditional of a math or a text reads the case
//! shown, a text as a math (CHOICES-1.8, #5017).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

const DOC: &str = r#"<booleanInput name="b"><label>b</label></booleanInput><conditionalContent name="mixed"><case condition="$b"><math>1</math></case><else><text>2</text></else></conditionalContent><p name="p"><math>$mixed</math></p><p name="q"><math>$mixed+3</math></p>"#;

#[test]
fn a_math_of_a_conditional_of_a_math_or_a_text_reads_the_case_shown() {
    let mut doc = load(DOC).unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    let p = doc.resolve_path("p").unwrap();
    let q = doc.resolve_path("q").unwrap();
    assert_eq!(doc.rendered_text(p), "2");
    assert_eq!(doc.rendered_text(q), "2 + 3");
    doc.request(&[req(&doc, "b", "value", 1.0)]);
    assert_eq!(doc.rendered_text(p), "1");
    assert_eq!(doc.rendered_text(q), "1 + 3");
}
