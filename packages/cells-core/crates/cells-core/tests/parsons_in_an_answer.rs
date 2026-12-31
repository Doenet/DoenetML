//! A `<parsons>` in an `<answer>`, or naming it with `forAnswer`, is a
//! response of the answer: what it records at a submission is its
//! solution order (`valueToRecordOnSubmit`), and the answer's awards read
//! it, as the current core's (#5244).

use cells_core::testing::test_utils::load;

fn run(src: &str) -> Vec<String> {
    let mut doc = load(src).unwrap();
    let refused: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| format!("{} {}", d.code, d.message))
        .collect();
    assert!(refused.is_empty(), "{refused:?}");
    let shown = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    let mut out = vec![shown(&doc)];
    let ans = doc.resolve_path("ans").unwrap();
    doc.act(ans, "submitAnswer", &[]);
    out.push(shown(&doc));
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "updateArrangement", &[1.0, 2.0, 0.0, 0.0]);
    out.push(shown(&doc));
    doc.act(ans, "submitAnswer", &[]);
    out.push(shown(&doc));
    out
}

const P: &str =
    r#"<parsons name="a"FOR><label>a</label><block>o</block><block>q</block></parsons>"#;
const AFTER: &str =
    r#"<p name="p">[$ans.submittedResponses] $ans.numSubmissions $ans.creditAchieved</p>"#;
// Before a submission a blank (ANSWERS-1.2); submitted empty, the blank;
// arranged, unchanged until submitted; then the order and its credit.
const SEEN: [&str; 4] = ["[＿] 0 0", "[＿] 1 0", "[＿] 1 0", "[1, 2] 2 1"];

#[test]
fn a_parsons_in_an_answer_is_its_response() {
    let src = format!(
        r#"<answer name="ans">{}<award><when>$a.correct</when></award></answer>{AFTER}"#,
        P.replace("FOR", "")
    );
    assert_eq!(run(&src), SEEN);
}

#[test]
fn a_parsons_naming_an_answer_with_for_answer_is_its_response() {
    let src = format!(
        r#"{}<answer name="ans"><award><when>$a.correct</when></award></answer>{AFTER}"#,
        P.replace("FOR", r#" forAnswer="$ans""#)
    );
    assert_eq!(run(&src), SEEN);
}
