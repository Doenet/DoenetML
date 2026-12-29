//! A pretzel's list properties hold one entry per problem where a
//! reference reads them (#4908).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

#[test]
fn a_pretzels_lists_hold_one_entry_per_problem() {
    let src = r#"<pretzel name="z">
  <problem><statement>1+1</statement><answer>2</answer></problem>
  <problem><statement>1+2</statement><answer>3</answer></problem>
  <problem><statement>1+3</statement><answer>4</answer></problem>
</pretzel>
<p name="p"><count>$z.problemOrder</count>|<count>$z.answerProblems</count>|<count>$z.currentResponses</count></p>"#;
    let doc = load(src).unwrap();
    assert_eq!(text(&doc, "p"), "3|3|3");
}
