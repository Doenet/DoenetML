//! A point or a vector copied from what a conditional shows, a math, holds
//! the case shown when it is made, as a math copied from it does
//! (COPIES-1.1): its coordinates are read of the conditional held, not of
//! `$cc` written again, which follows its case. Where a case holds a
//! math that is no pair, it says so where it is written (#3949).

mod common;
use cells_core::testing::test_utils::load;
use common::*;

/// The codes of what is said of the document, accessibility apart.
fn codes(doc: &cells_core::Document) -> Vec<&'static str> {
    (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect()
}

#[test]
fn a_point_copied_from_a_conditional_holds_the_case_it_was_made_from() {
    let mut doc = load(
        r#"<booleanInput name="b" prefill="true"/><conditionalContent name="cc"><case condition="$b"><math>(5,6)</math></case><else><math>(7,8)</math></else></conditionalContent><p name="p"><point copyWithState="$cc"/>|<point copy="$cc"/>|<vector copyWithState="$cc"/>|<math copyWithState="$cc"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "(5, 6)|(5, 6)|(5, 6)|(5, 6)");
    assert_eq!(codes(&doc), [""; 0]);
    set(&mut doc, "b", "value", 0.0);
    assert_eq!(text(&doc, "p"), "(5, 6)|(5, 6)|(5, 6)|(5, 6)");
}

#[test]
fn a_point_copied_from_a_case_that_is_no_tuple_stays_missing() {
    let mut doc = load(
        r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><math>(3,4)</math></case><else><math>hi</math></else></conditionalContent><p name="p"><point copyWithState="$cc"/></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "＿");
    // Said where the copy is written, whatever is shown (#3949).
    assert_eq!(codes(&doc), ["doenet-i0053"]);
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "＿");
}
