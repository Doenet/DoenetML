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

/// Beside an input of a text, boolean or choice answer too: both are
/// responses, in the order written, each recorded once, and the answer is
/// graded as without it.
#[test]
fn a_parsons_beside_an_input_of_any_type_is_a_response() {
    let parsons = P.replace("FOR", "");
    let choices = r#"<choice credit="1">x</choice><choice>z</choice>"#;
    for (attrs, input, check, credit) in [
        (
            r#" type="text""#,
            r#"<textInput name="i" prefill="h"/>"#,
            "<award>h</award>",
            "1",
        ),
        ("", r#"<textInput name="i" prefill="h"/>"#, "", "0"),
        (
            r#" type="boolean""#,
            r#"<booleanInput name="i" prefill="true"/>"#,
            "<award><when>$i</when></award>",
            "1",
        ),
        (
            "",
            &format!(r#"<choiceInput name="i" preselectChoice="1">{choices}</choiceInput>"#),
            "",
            "1",
        ),
    ] {
        let value = match input {
            i if i.contains("text") => "h",
            i if i.contains("boolean") => "true",
            _ => "x",
        };
        for (inside, seen) in [
            (format!("{input}{parsons}"), format!("{value}, 1, 2")),
            (format!("{parsons}{input}"), format!("1, 2, {value}")),
        ] {
            let src = format!(
                r#"<answer name="ans"{attrs}>{inside}{check}</answer>
                   <p name="p">$ans.submittedResponses|$ans.numResponses|$ans.creditAchieved</p>"#
            );
            let mut doc = load(&src).unwrap();
            let (ans, a) = (
                doc.resolve_path("ans").unwrap(),
                doc.resolve_path("a").unwrap(),
            );
            doc.act(a, "updateArrangement", &[1.0, 2.0, 0.0, 0.0]);
            doc.act(ans, "submitAnswer", &[]);
            let shown = doc.rendered_text(doc.resolve_path("p").unwrap());
            assert_eq!(shown, format!("{seen}|2|{credit}"), "{src}");
            assert_eq!(doc.answer_recorded(ans).len(), 2, "{src}");
        }
    }
}
