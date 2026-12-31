//! A number's copy of a text input, or of its value, holds the number the
//! text reads as when it is copied (COPIES-2.2), as its extend reads it; a
//! text that is no number leaves it missing. One of a `<text>` whose
//! content makes its value is that content again, live (COPIES-1.6).

mod common;
use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::*;

fn type_text(doc: &mut Document, name: &str, s: &str) {
    let id = doc.typed_text(s);
    let t = set(doc, name, "value", id);
    assert!(t.dropped.is_empty(), "dropped {:?}", t.dropped);
}

#[test]
fn a_copy_of_an_input_holds_and_one_of_a_text_made_from_it_follows() {
    let mut doc = load(
        r#"<textInput name="ti" prefill="3"/><setup><text name="t">$ti</text></setup><p name="p"><number copy="$ti.value"/>|<number copy="$ti"/>|<number copy="$t"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "3|3|3");
    type_text(&mut doc, "ti", "5");
    assert_eq!(text(&doc, "p"), "3|3|5");
}

#[test]
fn a_number_copied_from_a_text_input_is_the_number_it_holds() {
    let doc = load(
        r#"<textInput name="ti" prefill="5"/><p name="p"><number copy="$ti"/>|<integer copy="$ti"/>|<number copyWithState="$ti"/>|<number extend="$ti"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "5|5|5|5");
    // The extend follows what a reader types, which may be no number: an
    // info at load there; the copies hold 5 (REFERENCES-1.4, #5180).
    let codes: Vec<&str> = (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect();
    assert_eq!(codes, ["doenet-i0053"], "{:?}", doc.diagnostics());
}

#[test]
fn a_number_copied_from_a_text_that_is_no_number_is_missing() {
    let doc = load(r#"<textInput name="ti" prefill="abc"/><p name="p"><number copy="$ti"/></p>"#)
        .unwrap();
    assert_eq!(text(&doc, "p"), "＿");
}
