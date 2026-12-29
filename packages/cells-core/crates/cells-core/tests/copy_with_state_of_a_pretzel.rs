//! A copyWithState of a `<pretzel>` keeps its draws: the order of its
//! problems and the numbers drawn in each (#5035). The parser writes an
//! empty `_pretzelArranger` in the copy, which is no content of its own;
//! problems written in it would draw again, and are refused.

mod common;

use cells_core::testing::test_utils::load;
use common::text;

const PRETZEL: &str = r#"<pretzel name="p"><problem><statement><p>P1 <selectFromSequence name="n" to="1000000"/></p></statement><answer>A1</answer></problem><problem><statement><p>P2</p></statement><answer>A2</answer></problem><problem><statement><p>P3</p></statement><answer>A3</answer></problem><problem><statement><p>P4</p></statement><answer>A4</answer></problem></pretzel>"#;

#[test]
fn a_copy_with_state_of_a_pretzel_keeps_its_draws() {
    let doc = load(&format!(
        r#"{PRETZEL}<pretzel name="q" copyWithState="$p"/><p name="v">$p.n|$p.problemOrder|$p.answerProblems</p><p name="w">$q.n|$q.problemOrder|$q.answerProblems</p>"#
    ))
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "v"), text(&doc, "w"));
}

#[test]
fn problems_of_its_own_in_a_copy_with_state_of_a_pretzel_are_refused() {
    let doc = load(&format!(
        r#"{PRETZEL}<pretzel name="q" copyWithState="$p"><problem><statement><p>P9</p></statement><answer>A9</answer></problem></pretzel>"#
    ))
    .unwrap();
    assert!(doc.diagnostics().iter().any(|d| d.code == "doenet-e0069"));
}
