//! What is written in an answer with no input is compared with what is
//! typed in the input it adds, and is never shown in its place: an answer
//! of a repeat of text or of a hidden group showed it, or added no input
//! and earned nothing.

use cells_core::testing::test_utils::load;

mod common;
use common::v;

/// The credit of `typed` in answer `a`, whose content is not shown.
fn credit(source: &str, typed: &str) -> f64 {
    let mut doc = load(source).unwrap();
    let a = doc.resolve_path("a").unwrap();
    assert!(
        matches!(doc.rendered_text(a).as_str(), "" | "＿"),
        "{source}"
    );
    let input = doc.answer_inputs(a)[0];
    if doc.prop_cells(input, "expr").is_some() {
        let cell = doc.prop_cells(input, "expr").unwrap()[0];
        let value = doc.parse_math_for(input, typed).unwrap();
        doc.request(&[cells_core::Request { cell, value }]);
    } else {
        let id = doc.typed_text(typed);
        doc.act(input, "updateImmediateValue", &[id]);
        doc.act(input, "updateValue", &[]);
    }
    doc.submit(a);
    v(&doc, "a", "creditAchieved")
}

fn is_compared(attrs: &str, content: &str, right: &str, wrong: &str) {
    for source in [
        format!(r#"<answer name="a"{attrs}>{content}</answer>"#),
        format!(r#"<answer name="a"{attrs}><award>{content}</award></answer>"#),
    ] {
        let source = format!(r#"<setup><text name="t">cat</text></setup>{source}"#);
        assert_eq!(credit(&source, right), 1.0, "{source}");
        assert_eq!(credit(&source, wrong), 0.0, "{source}");
    }
}

/// Each iteration is one math of its text.
#[test]
fn a_repeat_of_math_text_is_a_list() {
    for (content, right) in [
        (r#"<repeat for="1 2" valueName="v">$v^2</repeat>"#, "1,4"),
        (
            r#"<repeat for="1 2" valueName="v"><math>$v</math>+1</repeat>"#,
            "2,3",
        ),
        (
            r#"<repeatForSequence to="2" valueName="v">2$v</repeatForSequence>"#,
            "2,4",
        ),
        (r#"<repeat for="1 2">5</repeat>"#, "5,5"),
    ] {
        is_compared("", content, right, "7,8");
    }
}

/// How a group shows is nothing to an answer.
#[test]
fn a_hidden_or_fixed_group_is_its_content() {
    for attr in ["hide", "fixed", r#"hide="false""#] {
        let content = format!("<group {attr}><math>2</math></group>");
        is_compared("", &content, "2", "3");
    }
}

/// Words in cases and options of a text answer are texts.
#[test]
fn words_in_cases_are_a_text() {
    for (content, right) in [
        (
            r#"<conditionalContent condition="true">cat</conditionalContent>"#,
            "cat",
        ),
        (
            r#"<conditionalContent><case condition="false">dog</case><else>cat</else></conditionalContent>"#,
            "cat",
        ),
        (
            r#"<conditionalContent><case condition="false">dog</case><else>$(t)s</else></conditionalContent>"#,
            "cats",
        ),
        ("<select><option>cat</option></select>", "cat"),
        (
            r#"the <conditionalContent condition="true">cat</conditionalContent>s"#,
            "the cats",
        ),
    ] {
        is_compared(r#" type="text""#, content, right, "dog");
    }
}

/// An iteration of several is no one item (LISTS-2.11): an error, where the
/// answer was shown.
#[test]
fn a_repeat_of_several_is_an_error() {
    let doc = load(r#"<answer name="a"><repeat for="1 2" valueName="v">$v, 3</repeat></answer>"#)
        .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported"),
        "{:?}",
        doc.diagnostics()
    );
    assert_eq!(doc.rendered_text(doc.resolve_path("a").unwrap()), "＿");
}
