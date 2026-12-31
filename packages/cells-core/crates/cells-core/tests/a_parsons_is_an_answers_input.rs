//! A `<parsons>` in an answer, or naming it with `forAnswer`, is its input:
//! an answer with one and nothing to check is drawn, earns nothing and
//! records its submissions (parsons.correct, ANSWERS-1.2, #5244), as one
//! named by a `<mathInput forAnswer>` is.

mod common;

use cells_core::testing::test_utils::load;

const PARSONS: &str = r#"<label>a</label><block>x</block><block>y</block></parsons>"#;

fn submitted(doc: &str) -> (String, usize) {
    let mut doc = load(&format!(
        r#"{doc}<p name="q">$a.creditAchieved|$a.submittedResponses|$a.numSubmissions</p>"#
    ))
    .unwrap();
    assert_eq!(common::text(&doc, "q"), "0|\u{ff3f}|0");
    if doc.resolve_path("mi").is_some() {
        common::type_into(&mut doc, "mi", "3");
    }
    let answer = doc.resolve_path("a").unwrap();
    assert_eq!(doc.act(answer, "submitAnswer", &[]).dropped, []);
    let refused = (doc.diagnostics().iter())
        .filter(|d| d.code.starts_with("cells-"))
        .count();
    (common::text(&doc, "q"), refused)
}

#[test]
fn an_answer_with_an_input_and_nothing_to_check_records_it() {
    let blank = ("0|\u{ff3f}|1".to_string(), 0);
    for answer in [
        format!(r#"<answer name="a"><parsons>{PARSONS}</answer>"#),
        format!(r#"<answer name="a" handGraded><parsons>{PARSONS}</answer>"#),
        format!(r#"<parsons forAnswer="$a">{PARSONS}<answer name="a"/>"#),
        format!(r#"<answer name="b"><parsons>{PARSONS}</answer><answer name="a" copy="$b"/>"#),
    ] {
        assert_eq!(submitted(&answer), blank, "{answer}");
    }
    assert_eq!(
        submitted(r#"<mathInput name="mi" forAnswer="$a"/><answer name="a"/>"#),
        ("0|3|1".to_string(), 0)
    );
}
