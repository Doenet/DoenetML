//! A `<when>` that is all an answer compares is its condition, and what it
//! reads are the answer's responses (answer.when-condition, ANSWERS-2.1),
//! however it is written there.

use cells_core::testing::test_utils::load;

mod common;
use common::{text, type_into};

const SHOWN: &str = r#"<p name="p">$a.creditAchieved|$a.submittedResponses|$a.numResponses</p>"#;

/// The answer is right once `x` is typed in `mi`, and records it.
fn records(written: &str) {
    let mut doc = load(&format!("{written}{SHOWN}")).unwrap();
    assert_eq!(text(&doc, "p"), "0|＿|1", "{written}");
    type_into(&mut doc, "mi", "x");
    let a = doc.resolve_path("a").unwrap();
    assert_eq!(doc.act(a, "submitAnswer", &[]).dropped, []);
    assert_eq!(text(&doc, "p"), "1|x|1", "{written}");
}

#[test]
fn a_bare_when_is_an_award_of_its_own() {
    records(r#"<mathInput name="mi"/><answer name="a"><when>$mi = x</when></answer>"#);
    records(r#"<answer name="a"><mathInput name="mi"/><when>$mi = x</when></answer>"#);
}

#[test]
fn so_is_one_in_a_group_or_named_by_one() {
    let input = r#"<mathInput name="mi"/>"#;
    let named = r#"<setup><group name="g"><when>$mi = x</when></group></setup>"#;
    for answer in [
        r#"<answer name="a"><group><when>$mi = x</when></group></answer>"#,
        r#"<answer name="a"><award><group><when>$mi = x</when></group></award></answer>"#,
        r#"<answer name="a">$g</answer>"#,
        r#"<answer name="a"><award>$g</award></answer>"#,
    ] {
        records(&format!("{input}{named}{answer}"));
    }
}

#[test]
fn so_is_one_in_each_case_of_a_conditional() {
    let cases = r#"<conditionalContent><case condition="true"><when>$mi = x</when></case><else><when>$mi = y</when></else></conditionalContent>"#;
    let input = r#"<mathInput name="mi"/>"#;
    records(&format!(r#"{input}<answer name="a">{cases}</answer>"#));
    records(&format!(
        r#"{input}<answer name="a"><award>{cases}</award></answer>"#
    ));
}

/// An input in a repeat outside the answer is read by its path
/// (`$a.submittedResponses.r[1].mi`, ANSWERS-1.2, ANSWERS-2.1).
#[test]
fn a_response_in_a_repeat_outside_the_answer_is_read_by_its_path() {
    let mut doc = load(
        r#"<repeat name="r" for="1 2"><mathInput name="mi"/></repeat><answer name="a"><award><when>$r[1].mi = x and $r[2].mi = y</when></award></answer>
        <p name="p">$a.submittedResponses.r[1].mi|$a.currentResponses.r[2].mi|$a.submittedResponses.r[2].mi</p>"#,
    )
    .unwrap();
    type_into(&mut doc, "r[1].mi", "x");
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    type_into(&mut doc, "r[2].mi", "y");
    assert_eq!(text(&doc, "p"), "x|y|＿");
}
