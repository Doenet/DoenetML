//! A group of several components that each option of a select names is made
//! again by a reference to the name (REFERENCES-1.3, CHOICES-1.5, #3894).

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;
mod common;
use common::{set, text};

const OPTIONS: &str = r#"<option><group name="go"><text>a</text><math name="m">$v</math></group></option><option><group name="go"><text>a</text><math name="m">$v</math></group></option>"#;

#[test]
fn a_reference_and_an_extend_show_what_the_picked_one_holds() {
    let mut doc = load(&format!(
        r#"<mathInput name="v" prefill="x"/><setup><select name="s">{OPTIONS}</select><select name="t" numToSelect="2">{OPTIONS}</select><group name="k">$s.go</group></setup>
<p name="p">$s.go</p><p name="q"><group name="g" extend="$s.go"/>|$g.m</p><p name="r">$t[2].go|$k</p>"#
    ))
    .unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == DiagnosticKind::Error)
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(text(&doc, "p"), "ax");
    assert_eq!(text(&doc, "q"), "ax|x");
    assert_eq!(text(&doc, "r"), "ax|ax");
    set(&mut doc, "v", "value", 3.0);
    assert_eq!(text(&doc, "p"), "a3");
    assert_eq!(text(&doc, "q"), "a3|3");
}

/// A component of one value is made from no group of two, an error at it.
#[test]
fn a_value_made_from_one_is_an_error() {
    let src = r#"<setup><select name="s"><option><group name="go"><text>a</text><text>b</text></group></option></select><group name="k">$s.go</group></setup><p><text extend="$s.go"/><point extend="$k"/></p>"#;
    let doc = load(src).unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == DiagnosticKind::Error)
        .map(|d| d.code)
        .collect();
    assert_eq!(errors, ["doenet-e0065", "doenet-e0065"]);
}
