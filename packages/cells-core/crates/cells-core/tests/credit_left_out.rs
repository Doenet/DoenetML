//! What a document's credit leaves out: an answer broken by an author's
//! error, an extend of nothing among them (DIAGNOSTICS-2.5, #4818), and an
//! answer inside a solution (#5236).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn enter(doc: &mut Document, input: &str, latex: &str) {
    let mi = doc.resolve_path(input).unwrap();
    let h = doc.parse_math_latex_for(mi, latex).unwrap();
    doc.act(mi, "updateImmediateValue", &[h]);
    doc.act(mi, "updateValue", &[]);
}

fn submit(doc: &mut Document, answer: &str) {
    let a = doc.resolve_path(answer).unwrap();
    doc.act(a, "submitAnswer", &[]);
}

#[test]
fn an_extend_of_nothing_is_left_out_of_the_score() {
    let mut doc = load(
        r#"<document name="d"><problem name="pr"><answer><foo/></answer><answer extend="$nothing"/><answer name="b"><mathInput name="m"/><award>1</award></answer></problem>
<p name="p">$pr.creditAchieved $d.creditAchieved</p></document>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "0 0");
    enter(&mut doc, "m", "1");
    submit(&mut doc, "b");
    assert_eq!(common::text(&doc, "p"), "1 1");
}

#[test]
fn an_answer_in_a_solution_is_left_out_of_the_score() {
    let mut doc = load(
        r#"<document name="d"><answer name="a"><mathInput name="ma"/><award>1</award></answer><solution name="s"><answer name="b"><mathInput name="mb"/><award>2</award></answer></solution><p name="p">$d.creditAchieved</p></document>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "0");
    enter(&mut doc, "ma", "1");
    submit(&mut doc, "a");
    assert_eq!(common::text(&doc, "p"), "1");
    submit(&mut doc, "b");
    assert_eq!(common::text(&doc, "p"), "1");
}
