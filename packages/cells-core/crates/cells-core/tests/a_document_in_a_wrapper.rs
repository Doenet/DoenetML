//! A document whose body is put in a repeat or in a case does what it does
//! on its own (PLACEMENT-1.1).

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn text(doc: &Document, name: &str) -> String {
    let c = (doc.resolve_path(name)).unwrap_or_else(|| panic!("no {name}"));
    doc.rendered_text(c)
}

/// The text of `<p name="p">` in `body`, on its own and in an iteration.
fn alone_and_in_a_repeat(before: &str, body: &str) -> [String; 2] {
    let alone = load(&format!("{before}{body}")).unwrap();
    let repeated = load(&format!(
        r#"{before}<repeat name="r" for="1">{body}</repeat>"#
    ))
    .unwrap();
    [text(&alone, "p"), text(&repeated, "r[1].p")]
}

/// A setting a copy or an extend takes from what it is made from is read by
/// a reference in an iteration too: a repeat, unlike a list, writes none of
/// its own over it (COPIES-1.9).
#[test]
fn a_copy_s_settings_are_read_in_an_iteration() {
    for how in ["copy", "extend"] {
        let digits = alone_and_in_a_repeat(
            r#"<mathInput name="d" prefill="5"/>"#,
            &format!(
                r#"<number name="n" displayDigits="$d">1.23456789</number><number name="c" {how}="$n"/>
                <p name="p">$c.displayDigits $c.text</p>"#
            ),
        );
        assert_eq!(digits, ["5 1.2346", "5 1.2346"], "{how}");
        let compared = alone_and_in_a_repeat(
            r#"<booleanInput name="u" prefill="true"/>"#,
            &format!(
                r#"<list name="l" type="number" unordered="$u">1 2</list><list name="c" {how}="$l"/>
                <p name="p"><boolean>$c = <list type="number">2 1</list></boolean></p>"#
            ),
        );
        assert_eq!(compared, ["true", "true"], "{how}");
    }
}

/// What an answer in a case recorded of a point is the math it is shown as
/// elsewhere, not a point, which refused the whole document (ANSWERS-1.2).
#[test]
fn a_submitted_point_is_shown_in_a_case() {
    let mut doc = load(
        r#"<conditionalContent name="cc" condition="true"><point name="P">(1,2)</point>
        <answer name="ans"><award><when>$P = (1,2)</when></award></answer>
        <p name="p">$ans.submittedResponse</p></conditionalContent>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "cc.p"), "＿");
    let answer = doc.resolve_path("cc.ans").unwrap();
    doc.submit(answer);
    assert_eq!(text(&doc, "cc.p"), "(1, 2)");
}

/// A code is given its text in any of them, for what is in it, as in the
/// section (`feedback.codes`); one in a case or a repeat is for that alone.
#[test]
fn a_feedback_code_is_defined_in_a_wrapper() {
    let codes = |wrapped: &str| {
        let doc = load(wrapped).unwrap();
        (doc.diagnostics().iter())
            .filter(|d| d.code == "cells-unknown-feedback-code")
            .count()
    };
    let define = r#"<setup><feedbackDefinition code="lost" text="You lost pi"/></setup>"#;
    let answer = r#"<answer><mathInput/><award feedbackCodes="Lost">x</award></answer>"#;
    for (open, close, outside) in [
        ("<group>", "</group>", 0),
        ("<module>", "</module>", 0),
        ("<section>", "</section>", 1),
        (r#"<repeat for="1 2">"#, "</repeat>", 1),
        (r#"<select><option>"#, "</option></select>", 1),
        (
            r#"<conditionalContent condition="true">"#,
            "</conditionalContent>",
            1,
        ),
        (
            r#"<conditionalContent><case condition="true"><group>"#,
            "</group></case></conditionalContent>",
            1,
        ),
    ] {
        assert_eq!(
            codes(&format!("{open}{define}{answer}{close}")),
            0,
            "{open}"
        );
        assert_eq!(
            codes(&format!("{open}{define}{close}{answer}")),
            outside,
            "{open}"
        );
    }
}
