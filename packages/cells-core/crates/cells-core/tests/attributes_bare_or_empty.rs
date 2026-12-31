//! An attribute written with no value is that attribute written `"true"`,
//! but a text or a list, an error read as not written; one written empty is read as not written, with a
//! warning at it (ATTRIBUTES-1.1, DIAGNOSTICS-2.8, #5065, #5099, #5105).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

/// The level and code of each diagnostic of `doc` but the accessibility
/// ones.
fn told(doc: &cells_core::Document) -> Vec<String> {
    (doc.diagnostics().iter())
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| format!("{:?} {}", d.kind, d.code))
        .collect()
}

/// A text or a list written with no value is an error at it, read as not
/// written (#5065, as decided on #5267).
#[test]
fn a_text_attribute_with_no_value_is_an_error_read_as_not_written() {
    let doc = load(r#"<textInput name="ti" prefill/><p name="p">$ti</p>"#).unwrap();
    assert_eq!(text(&doc, "p"), "");
    assert_eq!(told(&doc), ["Error doenet-e0072"]);
}

#[test]
fn a_number_attribute_with_no_value_is_an_error_and_not_read() {
    let doc = load(r#"<p name="p"><number displayDigits>1.23456</number></p><p name="q"><sequence from="1" to="3" step/></p>"#).unwrap();
    assert_eq!(text(&doc, "p"), "1.23");
    assert!(
        text(&doc, "q").starts_with("1, 2, 3"),
        "{}",
        text(&doc, "q")
    );
    let told = told(&doc);
    assert_eq!(told.len(), 2, "{told:?}");
    assert!(told.iter().all(|t| t.starts_with("Error")), "{told:?}");
}

#[test]
fn a_number_attribute_written_empty_is_not_written_with_a_warning() {
    let doc = load(r#"<p name="p"><number displayDigits="">1.23456</number></p>"#).unwrap();
    assert_eq!(text(&doc, "p"), "1.23");
    let told = told(&doc);
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].starts_with("Warning"), "{told:?}");
}

#[test]
fn a_boolean_written_empty_is_not_written_with_a_warning() {
    let doc = load(
        r#"<p name="q" hide="">b</p><p name="r" hide>c</p><p name="s">$q.hidden $r.hidden</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "s"), "false true");
    let told = told(&doc);
    assert_eq!(told.len(), 1, "{told:?}");
    assert!(told[0].starts_with("Warning"), "{told:?}");
}
