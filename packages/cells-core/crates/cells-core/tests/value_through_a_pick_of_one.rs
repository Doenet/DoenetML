//! A value made from a select that picks one, among options that each hold
//! one component, is what the pick shows: a conditional there follows its
//! case, a select there its pick, and options that each name the same
//! select that select's pick (CHOICES-1.8, #5015).

mod common;

use cells_core::testing::test_utils::load;
use common::{set, text};

#[test]
fn a_pick_holding_a_conditional_follows_its_case() {
    let mut doc = load(
        r#"<booleanInput name="b"><label>b</label></booleanInput><select name="s"><option><conditionalContent><case condition="$b"><math>1</math></case><else><math>3</math></else></conditionalContent></option></select><p name="p"><math extend="$s"/></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "3");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "1");
}

#[test]
fn a_pick_holding_a_select_is_the_pick_within() {
    let doc = load(
        r#"<select name="s"><option><select><option><math>5</math></option></select></option></select><p name="p"><math extend="$s"/></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "5");
}

#[test]
fn options_naming_the_same_select_are_its_pick() {
    let doc = load(
        r#"<setup><select name="s3"><option><math>x</math></option></select><select name="s2"><option>$s3</option><option>$s3</option></select><select name="s1"><option>$s2</option><option>$s2</option></select></setup><p name="p"><math extend="$s1"/></p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "x");
}
