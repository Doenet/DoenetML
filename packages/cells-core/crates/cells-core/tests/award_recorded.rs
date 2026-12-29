//! An award's `awarded`, `fractionSatisfied` and `creditAchieved` are
//! what its answer's last submission left, as its credit is: typing
//! without submitting changes none of them (tags/answer.md, #3009).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

#[test]
fn an_awards_values_hold_until_the_next_submission() {
    let mut doc = load(
        r#"<answer name="b"><mathInput name="mj"/><award name="h" credit="0.5"><when><isNumber>$mj</isNumber></when></award></answer>
<p name="p">$h.awarded $h.fractionSatisfied $h.creditAchieved</p>"#,
    )
    .unwrap();
    let b = doc.resolve_path("b").unwrap();
    assert_eq!(text(&doc, "p"), "false 0 0");
    type_into(&mut doc, "mj", "5");
    // Not yet submitted.
    assert_eq!(text(&doc, "p"), "false 0 0");
    doc.submit(b);
    assert_eq!(text(&doc, "p"), "true 1 0.5");
    type_into(&mut doc, "mj", "x");
    assert_eq!(text(&doc, "p"), "true 1 0.5");
    assert_eq!(v(&doc, "b", "credit"), 0.5);
    doc.submit(b);
    assert_eq!(text(&doc, "p"), "false 0 0");
    // Kept through a reload.
    type_into(&mut doc, "mj", "7");
    doc.submit(b);
    type_into(&mut doc, "mj", "y");
    let mut again = load(
        r#"<answer name="b"><mathInput name="mj"/><award name="h" credit="0.5"><when><isNumber>$mj</isNumber></when></award></answer>
<p name="p">$h.awarded $h.fractionSatisfied $h.creditAchieved</p>"#,
    )
    .unwrap();
    again.restore_state(&doc.save_state()).unwrap();
    assert_eq!(text(&again, "p"), "true 1 0.5");
}
