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

/// How many responses the last submission recorded: none before the
/// first, then one per problem, as the current core's.
#[test]
fn num_submitted_responses_counts_the_problems_once_submitted() {
    let mut doc = cells_core::testing::test_utils::load(
        r#"<pretzel name="p"><problem><statement><p>P1</p></statement><answer>A1</answer></problem><problem><statement><p>P2</p></statement><answer>A2</answer></problem><problem><statement><p>P3</p></statement><answer>A3</answer></problem></pretzel><p name="n">$p.numSubmittedResponses</p>"#,
    )
    .unwrap();
    let shown = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("n").unwrap());
    assert_eq!(shown(&doc), "0");
    let p = doc.resolve_path("p").unwrap();
    doc.act(p, "submitAnswer", &[]);
    assert_eq!(shown(&doc), "3");
}
