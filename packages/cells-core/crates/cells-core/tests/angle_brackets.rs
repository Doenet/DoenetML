//! A vector with `displayWithAngleBrackets` shows its value as `⟨1, 2⟩`
//! wherever math reads it (vector.value, #3428).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::{cells, set, set_unchecked, type_into, v};

fn shows(doc: &Document) -> String {
    common::text(doc, "t")
}

#[test]
fn a_vectors_value_keeps_its_angle_brackets_in_math() {
    let doc = load(
        r#"<vector name="v" displayWithAngleBrackets>(1,2)</vector>
        <vector extend="$v" name="w" displayWithAngleBrackets="false"/><vector extend="$v" name="u"/>
        <p name="t">$v.latex|<math>$v</math>|<math>2$v</math>|<math>($v,3)</math>|$v|$v.displacement|$v.head|<math>$u</math>|<math>$w</math>|$w.latex</p>"#,
    )
    .unwrap();
    assert_eq!(
        shows(&doc),
        "\\left\\langle 1, 2 \\right\\rangle|⟨1, 2⟩|2 ⟨1, 2⟩|(⟨1, 2⟩, 3)|⟨1, 2⟩|⟨1, 2⟩|(1, 2)|⟨1, 2⟩|(1, 2)|\\left( 1, 2 \\right)"
    );
}

#[test]
fn the_brackets_follow_a_value() {
    let mut doc = load(
        r#"<booleanInput name="b"/><vector name="v" displayWithAngleBrackets="$b">(1,2,3)</vector>
        <p name="t">$v.latex|<math>$v</math>|$v</p>"#,
    )
    .unwrap();
    assert_eq!(shows(&doc), "\\left( 1, 2, 3 \\right)|(1, 2, 3)|(1, 2, 3)");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(
        shows(&doc),
        "\\left\\langle 1, 2, 3 \\right\\rangle|⟨1, 2, 3⟩|⟨1, 2, 3⟩"
    );
}

/// An action that names the setting changes every place that shows it.
#[test]
fn a_setting_an_action_writes_is_followed() {
    let mut doc = load(
        r#"<vector name="v">(1,2)</vector><updateValue name="go" target="$v.displayWithAngleBrackets" newValue="true" type="boolean"/>
        <p name="t">$v.latex|<math>$v</math></p>"#,
    )
    .unwrap();
    assert_eq!(shows(&doc), "\\left( 1, 2 \\right)|(1, 2)");
    set_unchecked(&mut doc, "v", "displayWithAngleBrackets", 1.0);
    assert_eq!(shows(&doc), "\\left\\langle 1, 2 \\right\\rangle|⟨1, 2⟩");
}

#[test]
fn what_is_typed_into_a_bound_input_moves_it() {
    let mut doc = load(
        r#"<graph><vector name="v" displayWithAngleBrackets>(1,2)</vector></graph>
        <mathInput name="mi" bindValueTo="$v"/><p name="t"><math>$v</math></p>"#,
    )
    .unwrap();
    type_into(&mut doc, "mi", "(5,7)");
    assert_eq!(shows(&doc), "⟨5, 7⟩");
    assert_eq!((v(&doc, "v", "x"), v(&doc, "v", "y")), (5.0, 7.0));
    assert_eq!(cells(&doc, "v", "displacement").len(), 2);
}

/// A vector's magnitude takes a change, and refuses a negative one, which
/// would reverse the vector (#3427).
#[test]
fn a_negative_magnitude_is_refused() {
    let mut doc = load(
        r#"<graph><vector name="v" head="(5,4)" tail="(1,1)"/></graph>
           <mathInput name="m" bindValueTo="$v.magnitude"/>"#,
    )
    .unwrap();
    set(&mut doc, "m", "value", 10.0);
    assert_eq!(v(&doc, "v", "headX"), 9.0);
    set(&mut doc, "m", "value", -3.0);
    assert_eq!(v(&doc, "v", "headX"), 9.0);
    assert_eq!(v(&doc, "v", "magnitude"), 10.0);
}
