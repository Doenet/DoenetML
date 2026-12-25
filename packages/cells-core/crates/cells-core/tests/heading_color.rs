//! The color of a boxed or collapsible division's heading, for the credit
//! of what is inside it, as the current core's `titleColor`: only a
//! division that aggregates its scores, or a step of a cascade, has any
//! (CORE-REQUESTS row 244); in the viewer's load as in the whole one.

use cells_core::testing::test_utils::{load, load_unpruned};
use cells_core::view::{DisplayFlags, View};
use serde_json::Value;

/// The `titleColor` of component `S` once the answer `A`, if any, is
/// submitted.
fn color(source: &str) -> String {
    let colors = [load, load_unpruned].map(|load| {
        let mut doc = load(source).unwrap();
        if let Some(answer) = doc.resolve_path("A") {
            doc.submit(answer);
        }
        let id = doc.resolve_path("S").unwrap().index();
        let mut view = View::new(&doc, DisplayFlags::default(), Default::default());
        let flat = serde_json::to_value(view.flat_dast(&doc)).unwrap();
        let props = flat["elements"]
            .as_object()
            .unwrap()
            .values()
            .map(|e| &e["data"])
            .find(|data| data["id"] == Value::from(id))
            .unwrap();
        props["props"]["titleColor"].as_str().unwrap().to_string()
    });
    assert_eq!(colors[0], colors[1], "{source}");
    colors[0].clone()
}

const RIGHT: &str =
    r#"<answer name="A"><mathInput prefill="x"/><award><math>x</math></award></answer>"#;
const HAND: &str = r#"<answer name="A" handGraded><mathInput prefill="x"/></answer>"#;
const PROBLEM: &str = "<problem><p>A problem.</p></problem>";

#[test]
fn a_heading_is_completed_by_the_credit_its_division_tracks() {
    let (gray, green) = ("var(--mainGray)", "var(--lightGreen)");
    for (open, close, content, want) in [
        // One that does not aggregate has none, whatever is inside.
        (r#"<section name="S" boxed>"#, "</section>", PROBLEM, gray),
        (r#"<section name="S" boxed>"#, "</section>", RIGHT, gray),
        (
            r#"<section name="S" collapsible>"#,
            "</section>",
            PROBLEM,
            gray,
        ),
        (r#"<theorem name="S" boxed>"#, "</theorem>", PROBLEM, gray),
        // One that does, its answers', or all with nothing to score.
        (r#"<problem name="S" boxed>"#, "</problem>", RIGHT, green),
        (
            r#"<problem name="S" boxed>"#,
            "</problem>",
            "<p>a</p>",
            green,
        ),
        (
            r#"<problem name="S" boxed>"#,
            "</problem>",
            "<answer>x</answer>",
            gray,
        ),
        (
            r#"<section name="S" boxed aggregateScores>"#,
            "</section>",
            RIGHT,
            green,
        ),
        // A step of a cascade too.
        (
            r#"<cascade><section name="S" boxed>"#,
            "</section></cascade>",
            RIGHT,
            green,
        ),
        // A hand-graded answer's credit waits for its grader where a
        // division around asks for credit.
        (r#"<problem name="S" boxed>"#, "</problem>", HAND, green),
        (
            r#"<section completedColorRequiresCredit><problem name="S" boxed>"#,
            "</problem></section>",
            HAND,
            gray,
        ),
    ] {
        let source = format!("{open}{content}{close}");
        assert_eq!(color(&source), want, "{source}");
    }
}
