//! A whole reference given to a prop whose type is a text where the
//! reference's is not, or the other way round, is refused with
//! `cells-value-does-not-fit` (ADR 0076 §4, ADR 0105). Before, the prop
//! took the value as it was held: in a debug build the seal's type check
//! panicked, and in a release build a `<textInput>` bound to a number read
//! the number as a string id. Found by seeding the fuzzer with references
//! in value places.

use cells_core::testing::test_utils::load;

const CODE: &str = "cells-value-does-not-fit";

fn codes(src: &str) -> Vec<&'static str> {
    let doc = load(src).unwrap_or_else(|e| panic!("{src}: {e}"));
    doc.diagnostics().iter().map(|d| d.code).collect()
}

/// Each source loads, refused with the error.
fn refused(sources: &[&str]) {
    for src in sources {
        let codes = codes(src);
        assert!(codes.contains(&CODE), "{src}: {codes:?}");
    }
}

/// Each source loads without the error.
fn accepted(sources: &[&str]) {
    for src in sources {
        let codes = codes(src);
        assert!(!codes.contains(&CODE), "{src}: {codes:?}");
    }
}

/// A text input bound to what is not a text: a number, a math, a boolean,
/// a math input, or a graphical or structural component, which is not a
/// text either.
#[test]
fn a_text_input_bound_to_a_value_that_is_not_a_text_is_refused() {
    refused(&[
        r#"<number name="g">3</number><textInput bindValueTo="$g"/>"#,
        r#"<math name="g">x</math><textInput bindValueTo="$g"/>"#,
        r#"<boolean name="g">true</boolean><textInput bindValueTo="$g"/>"#,
        r#"<mathInput name="g"/><textInput bindValueTo="$g"/>"#,
        r#"<group name="g"><number>1</number></group><textInput bindValueTo="$g"/>"#,
        r#"<group name="g"><math>x</math></group><textInput bindValueTo="$g"/>"#,
        r#"<graph name="g"/><textInput bindValueTo="$g"/>"#,
        r#"<graph><line name="g" through="(0,0) (1,1)"/></graph><textInput bindValueTo="$g"/>"#,
        r#"<section name="g"><text>x</text></section><textInput bindValueTo="$g"/>"#,
    ]);
}

/// A math input bound to a text: a choice input's choice, a text input.
#[test]
fn a_math_input_bound_to_a_text_is_refused() {
    refused(&[
        r#"<choiceInput name="g"><choice>a</choice><choice>b</choice></choiceInput><mathInput bindValueTo="$g"/>"#,
        r#"<textInput name="g"/><mathInput bindValueTo="$g"/>"#,
    ]);
}

/// Where both are texts, or neither is, nothing changes.
#[test]
fn a_binding_of_the_same_kind_is_accepted() {
    accepted(&[
        r#"<text name="g">hi</text><textInput bindValueTo="$g"/>"#,
        r#"<textInput name="g"/><textInput bindValueTo="$g"/>"#,
        r#"<number name="g">3</number><mathInput bindValueTo="$g"/>"#,
        r#"<math name="g">x</math><mathInput bindValueTo="$g"/>"#,
        r#"<number name="g">3</number><p><text>$g</text></p>"#,
        r#"<number name="g">3</number><p><math>$g</math></p>"#,
    ]);
}
