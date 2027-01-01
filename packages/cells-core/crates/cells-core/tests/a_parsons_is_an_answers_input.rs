//! A `<parsons>` in an answer, or naming it with `forAnswer`, is its input:
//! an answer with one and nothing to check is drawn, earns nothing and
//! records its submissions (parsons.correct, ANSWERS-1.2, #5244), as one
//! named by a `<mathInput forAnswer>` is.

mod common;

use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use std::collections::HashMap;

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
        // A `type` on one holding only a problem is ignored, with a
        // warning (parsons.correct, #5244).
        .filter(|d| d.code.starts_with("cells-") && d.code != "cells-attribute-ignored")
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
        format!(r#"<answer name="a" type="text"><parsons>{PARSONS}</answer>"#),
        format!(r#"<answer name="a" type="boolean"><parsons>{PARSONS}</answer>"#),
        format!(r#"<answer name="a" type="text" handGraded><parsons>{PARSONS}</answer>"#),
        format!(r#"<parsons forAnswer="$a">{PARSONS}<answer name="a" type="text"/>"#),
        format!(r#"<answer name="b"><parsons>{PARSONS}</answer><answer name="a" copy="$b"/>"#),
    ] {
        assert_eq!(submitted(&answer), blank, "{answer}");
    }
    assert_eq!(
        submitted(r#"<mathInput name="mi" forAnswer="$a"/><answer name="a"/>"#),
        ("0|3|1".to_string(), 0)
    );
}

/// One that reads the problem only in a condition, or has nothing to check,
/// makes no input of its type beside it.
#[test]
fn a_text_answer_holding_one_makes_no_input() {
    for answer in [
        format!(r#"<answer name="a" type="text"><parsons>{PARSONS}</answer>"#),
        format!(
            r#"<answer name="a" type="text"><parsons name="p">{PARSONS}<award><when>$p.correct</when></award></answer>"#
        ),
        r#"<textInput name="t" forAnswer="$a"/><answer name="a" type="text"/>"#.to_string(),
    ] {
        let doc = load(&answer).unwrap();
        let refused: Vec<_> = (doc.diagnostics().iter())
            // A `type` on one holding only a problem is ignored, with a
            // warning (parsons.correct, #5244).
            .filter(|d| d.code.starts_with("cells-") && d.code != "cells-attribute-ignored")
            .collect();
        assert!(refused.is_empty(), "{answer}: {refused:?}");
        let drawn = View::new(&doc, DisplayFlags::default(), HashMap::new()).tree(&doc);
        let boxes = (drawn.elements.iter())
            .filter(|(_, e)| matches!(e, Element::Component { component_type, .. } if component_type == "textInput"))
            .count();
        assert_eq!(
            boxes,
            usize::from(answer.starts_with("<textInput")),
            "{answer}"
        );
    }
}

/// Beside an input of the answer, each is a response (ANSWERS-1.2), the
/// empty solution a blank.
#[test]
fn an_input_beside_one_is_a_response_too() {
    for check in [
        "",
        "<award>3</award>",
        "<award><when>$mi = 3</when></award>",
    ] {
        let mut doc = load(&format!(
            r#"<answer name="a"><mathInput name="mi"/><parsons>{PARSONS}{check}</answer><p name="q">$a.creditAchieved|$a.submittedResponses|$a.numResponses</p>"#
        ))
        .unwrap();
        common::type_into(&mut doc, "mi", "3");
        let answer = doc.resolve_path("a").unwrap();
        assert_eq!(doc.act(answer, "submitAnswer", &[]).dropped, []);
        let credit = usize::from(!check.is_empty());
        assert_eq!(
            common::text(&doc, "q"),
            format!("{credit}|3, \u{ff3f}|2"),
            "{check}"
        );
    }
}
