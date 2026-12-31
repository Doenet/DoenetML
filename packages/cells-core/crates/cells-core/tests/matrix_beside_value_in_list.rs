//! A `<matrix>` is an object, though its value is a math: beside a number
//! or a math in a list or a sort with no `type` it is a type mix, an
//! error at the tag (LISTS-2.5, #5151). A matrix input referenced there
//! is its value, a math (#5150).

use cells_core::testing::test_utils::load;
mod common;

fn mix(src: &str) -> bool {
    let doc = load(src).unwrap();
    doc.diagnostics().iter().any(|d| d.code == "doenet-e0076")
}

#[test]
fn a_matrix_beside_a_number_or_a_math_is_a_mix() {
    let m = r#"<matrix name="M"><row>1 2</row></matrix>"#;
    assert!(mix(&format!(
        r#"<p><list><number>1</number> $M</list></p>{m}"#
    )));
    assert!(mix(
        r#"<p><list><math>x</math><matrix><row>1 2</row></matrix></list></p>"#
    ));
    assert!(mix(&format!(
        r#"<p><sort><number>1</number> $M</sort></p>{m}"#
    )));
    assert!(!mix(&format!(r#"<p><list>$M $M</list></p>{m}"#)));
    assert!(!mix(
        r#"<p><list>1 $mi</list></p><matrixInput name="mi" prefill="(a,b)"/>"#
    ));
}
