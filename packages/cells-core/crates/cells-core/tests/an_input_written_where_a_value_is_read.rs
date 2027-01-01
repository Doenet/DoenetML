//! An input written as a tag in a `<text>`, a `<boolean>`, a `<when>` or a
//! `<collect>`, which show none of what is written in them, is one error, at
//! the input, and the rest is made (REFERENCES-1.11, #5340).

mod common;
use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::{dast_json, load};
use common::text;

#[test]
fn it_is_one_error_at_the_input() {
    for (written, input) in [
        ("<text><textInput/></text>", "textInput"),
        ("<text>a <textInput/></text>", "textInput"),
        ("<boolean><booleanInput/></boolean>", "booleanInput"),
        ("<setup><when><textInput/></when></setup>", "textInput"),
        (
            r#"<collect componentType="math"><mathInput/></collect>"#,
            "mathInput",
        ),
    ] {
        let src = format!(r#"<p>{written}</p><p name="p">after</p>"#);
        let doc = load(&src).unwrap();
        let dast = cells_core::dast::load(dast_json(&src).as_bytes()).unwrap();
        let errors: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind == DiagnosticKind::Error)
            .collect();
        let [error] = &errors[..] else {
            panic!("{written}: {errors:?}");
        };
        assert_eq!(error.code, "doenet-e0100", "{written}");
        assert_eq!(dast.str(error.node.unwrap()), input, "{written}");
        assert_eq!(text(&doc, "p"), "after");
    }
}

/// The answer whose condition holds it stands, a question lost: the section
/// it is in has no credit for it (#4818).
#[test]
fn an_answer_whose_condition_holds_it_is_still_counted() {
    for when in [
        "<mathInput/> = 3",
        "<mathInput/>",
        "1 = 1 and <booleanInput/>",
    ] {
        let doc = load(&format!(
            r#"<section name="s" aggregateScores><answer name="a"><award><when>{when}</when></award></answer></section><p name="p">$s.creditAchieved</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "0", "{when}");
        let codes: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind == DiagnosticKind::Error)
            .map(|d| d.code)
            .collect();
        assert_eq!(codes, ["doenet-e0100"], "{when}");
    }
}
