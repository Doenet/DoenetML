//! Prose written in an answer with its input: `<p>Name: <textInput/></p>`
//! holds the input (ANSWERS-1.2), and words beside the input and the award
//! that are no math are content equal to nothing, a warning at the answer,
//! not an error that takes the answer with it (DIAGNOSTICS-2.1).

use cells_core::{Document, testing::test_utils::load};

/// What answer `a` of `source` earns once `typed` is entered in its input,
/// nothing where that is empty.
fn earned(source: &str, typed: &str) -> (f64, Document) {
    let mut doc = load(source).unwrap();
    let a = doc.resolve_path("a").unwrap();
    let inputs = doc.answer_inputs(a);
    assert_eq!(inputs.len(), 1, "{source}");
    let input = inputs[0];
    if typed.is_empty() {
        // Submitted as it is.
    } else if let Some(cells) = doc.prop_cells(input, "expr") {
        let cell = cells[0];
        let value = doc.parse_math_for(input, typed).unwrap();
        doc.request(&[cells_core::Request { cell, value }]);
    } else {
        let id = doc.typed_text(typed);
        doc.act(input, "updateImmediateValue", &[id]);
        doc.act(input, "updateValue", &[]);
    }
    doc.submit(a);
    (doc.value("a", "creditAchieved").unwrap(), doc)
}

/// Such a text or boolean answer made a second input, and was an error for
/// one the core couldn't build.
#[test]
fn an_input_in_a_paragraph_is_the_answers() {
    for (answer, typed) in [
        (
            r#"<answer name="a" type="text"><p>Name: <textInput/></p><award>cat</award></answer>"#,
            "cat",
        ),
        (
            r#"<answer name="a" type="text"><p>Name: <textInput name="i"/></p><award><when>$i = cat</when></award></answer>"#,
            "cat",
        ),
        (
            r#"<answer name="a"><div><p>Name: <textInput/></p></div><award><text>cat</text></award></answer>"#,
            "cat",
        ),
        (
            r#"<answer name="a" type="text"><p><textInput/></p>cat</answer>"#,
            "cat",
        ),
        (
            r#"<answer name="a" type="boolean"><p>Is it? <booleanInput prefill="true"/></p><award>true</award></answer>"#,
            "",
        ),
        (
            r#"<answer name="a"><p>Is it? <mathInput/></p><award>x</award></answer>"#,
            "x",
        ),
    ] {
        let (credit, doc) = earned(answer, typed);
        assert_eq!(credit, 1.0, "{answer}");
        assert!(
            doc.diagnostics()
                .iter()
                .all(|d| !d.code.starts_with("cells-")),
            "{answer}"
        );
    }
}

#[test]
fn words_that_are_no_math_equal_nothing() {
    for (answer, credit) in [
        (
            r#"<answer name="a">What is it? <mathInput/><award>x</award></answer>"#,
            1.0,
        ),
        (
            r#"<answer name="a">What is it? <mathInput name="i"/><award><when>$i = x</when></award></answer>"#,
            1.0,
        ),
        (
            r#"<answer name="a"><award>What is it?</award><award credit="0.5">x</award></answer>"#,
            0.5,
        ),
        (
            r#"<answer name="a"><award><math>What is it?</math></award><award credit="0.5">x</award></answer>"#,
            0.5,
        ),
        (r#"<answer name="a">What is it?</answer>"#, 0.0),
        (r#"<answer name="a" matchBlanks>What is it?</answer>"#, 0.0),
    ] {
        let (got, doc) = earned(answer, "x");
        assert_eq!(got, credit, "{answer}");
        let warned = (doc.diagnostics().iter())
            .filter(|d| d.code == "cells-bad-math")
            .count();
        assert_eq!(warned, 1, "{answer}");
    }
}

/// It was an error box in place of the answer. What can't be read is false
/// in a boolean answer, as in a `<boolean>` (VALUES-1.4).
#[test]
fn words_beside_a_boolean_input_leave_the_answer() {
    for (answer, credit) in [
        (
            r#"<answer name="a">Is it? <booleanInput prefill="true"/><award>true</award></answer>"#,
            1.0,
        ),
        (
            r#"<answer name="a" type="boolean">Is it: <booleanInput name="i" prefill="true"/><award><when>$i</when></award></answer>"#,
            1.0,
        ),
        (
            r#"<answer name="a"><booleanInput prefill="true"/><award>Is it?</award><award credit="0.5">true</award></answer>"#,
            0.5,
        ),
        (r#"<answer name="a" type="boolean">Is it?</answer>"#, 1.0),
    ] {
        let (got, doc) = earned(answer, "");
        assert_eq!(got, credit, "{answer}");
        let warned = (doc.diagnostics().iter())
            .filter(|d| d.code == "cells-bad-math")
            .count();
        assert_eq!(warned, 1, "{answer}");
    }
}
