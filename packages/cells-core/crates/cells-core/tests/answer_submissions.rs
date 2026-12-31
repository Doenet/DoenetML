//! An answer's submissions: one with no award grades nothing, so any
//! change to its response makes it not just submitted (#4824); an answer
//! and an extend of it are one answer, which a container's check work
//! submits once (#5154).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn enter(doc: &mut Document, input: &str, latex: &str) {
    let mi = doc.resolve_path(input).unwrap();
    let h = doc.parse_math_latex_for(mi, latex).unwrap();
    doc.act(mi, "updateImmediateValue", &[h]);
    doc.act(mi, "updateValue", &[]);
}

#[test]
fn a_change_to_the_response_of_an_answer_with_no_award_ends_just_submitted() {
    let mut doc = load(
        r#"<answer name="a"><mathInput name="mi"/></answer><p name="p">$a.justSubmitted $a.submittedResponse</p>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    enter(&mut doc, "mi", "3");
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(common::text(&doc, "p"), "true 3");
    enter(&mut doc, "mi", "4");
    assert_eq!(common::text(&doc, "p"), "false 3");
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(common::text(&doc, "p"), "true 4");
}

#[test]
fn a_containers_check_work_submits_an_answer_and_its_extend_once() {
    let mut doc = load(
        r#"<section name="s" sectionWideCheckWork><answer name="a"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><answer name="e" extend="$a"/></section>
<p name="p">$s.numSubmissions $a.numSubmissions $e.numSubmissions $a.creditAchieved</p>"#,
    )
    .unwrap();
    enter(&mut doc, "mi", "x");
    let s = doc.resolve_path("s").unwrap();
    doc.act(s, "submitAllAnswers", &[]);
    assert_eq!(common::text(&doc, "p"), "1 1 1 1");
}
