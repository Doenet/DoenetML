//! Prose written in an answer with its input: `<p>Name: <textInput/></p>`
//! holds the input (ANSWERS-1.2), and words beside the input and the award
//! that can't be read as its type are content equal to nothing, an error at
//! the answer that leaves the rest of it standing (ANSWERS-1.3, #5964).

use cells_core::{DiagnosticKind as Kind, Document, testing::test_utils::load};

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

/// The diagnostics of text that can't be read, or is of another type.
fn unread(doc: &Document) -> Vec<Kind> {
    (doc.diagnostics().iter())
        .filter(|d| matches!(d.code, "cells-bad-math" | "doenet-w0203"))
        .map(|d| d.kind)
        .collect()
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
        // A `<math>` has its own warning (math.content).
        let kind = match answer.contains("<math>") {
            true => Kind::Warning,
            false => Kind::Error,
        };
        assert_eq!(unread(&doc), [kind], "{answer}");
    }
}

/// Such words are neither true nor false: no response equals them.
#[test]
fn words_beside_a_boolean_input_equal_nothing() {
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
        (
            r#"<answer name="a"><booleanInput/><award>Is it?</award><award credit="0.5">false</award></answer>"#,
            0.5,
        ),
        (r#"<answer name="a">Is it <booleanInput/></answer>"#, 0.0),
        (
            r#"<answer name="a">Is it <booleanInput prefill="true"/></answer>"#,
            0.0,
        ),
        (r#"<answer name="a" type="boolean">Is it?</answer>"#, 0.0),
        // A reference of another type is a blank, false here (VALUES-1.4).
        (
            r#"<number name="n">2</number><answer name="a"><booleanInput/><award>$n + 0</award></answer>"#,
            1.0,
        ),
    ] {
        let (got, doc) = earned(answer, "");
        assert_eq!(got, credit, "{answer}");
        assert_eq!(unread(&doc), [Kind::Error], "{answer}");
    }
}
