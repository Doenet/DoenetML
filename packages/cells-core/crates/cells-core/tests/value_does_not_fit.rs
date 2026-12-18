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

/// Each source loads, refused with the error or, for a referent with no
/// value at all, with `cells-no-default-prop`: the text input's planner
/// may refuse such a referent before the types are compared.
fn refused_either_way(sources: &[&str]) {
    for src in sources {
        let codes = codes(src);
        assert!(
            codes.contains(&CODE) || codes.contains(&"cells-no-default-prop"),
            "{src}: {codes:?}"
        );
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
/// a math input, or a group of one of those.
#[test]
fn a_text_input_bound_to_a_value_that_is_not_a_text_is_refused() {
    refused(&[
        r#"<number name="g">3</number><textInput bindValueTo="$g"/>"#,
        r#"<math name="g">x</math><textInput bindValueTo="$g"/>"#,
        r#"<boolean name="g">true</boolean><textInput bindValueTo="$g"/>"#,
        r#"<mathInput name="g"/><textInput bindValueTo="$g"/>"#,
        r#"<group name="g"><number>1</number></group><textInput bindValueTo="$g"/>"#,
        r#"<group name="g"><math>x</math></group><textInput bindValueTo="$g"/>"#,
    ]);
}

/// A text input bound to a graphical or structural component, or to a
/// repeat or a collect, which is a list and not one text (ADR 0076 §5).
#[test]
fn a_text_input_bound_to_a_component_or_a_list_is_refused() {
    refused_either_way(&[
        r#"<graph name="g"/><textInput bindValueTo="$g"/>"#,
        r#"<graph><line name="g" through="(0,0) (1,1)"/></graph><textInput bindValueTo="$g"/>"#,
        r#"<section name="g"><text>x</text></section><textInput bindValueTo="$g"/>"#,
        r#"<repeat name="g" for="1 2" valueName="v"><text>$v</text></repeat><textInput bindValueTo="$g"/>"#,
        r#"<p name="q"><text>a</text></p><collect name="g" from="$q" componentType="text"/><textInput bindValueTo="$g"/>"#,
    ]);
}

/// A text extending a list (a repeat, a collect, a sequence) is refused:
/// a list is not one text (ADR 0076 §5). Before, the text read one of
/// the list's ports as it was held, and a debug build panicked.
#[test]
fn a_text_extending_a_list_is_refused() {
    refused(&[
        r#"<repeat name="g" for="1 2" valueName="v"><text>$v</text></repeat><text extend="$g"/>"#,
        r#"<p name="q"><text>a</text><text>b</text></p><collect name="g" from="$q" componentType="text"/><text extend="$g"/>"#,
        r#"<sequence name="g" from="1" to="3"/><text extend="$g"/>"#,
        r#"<sequence name="g" type="letters" from="a" to="c"/><text extend="$g"/>"#,
    ]);
    accepted(&[
        r#"<text name="g">x</text><text extend="$g"/>"#,
        r#"<boolean name="b">true</boolean><conditionalContent name="g"><case condition="$b"><text>yes</text></case><else><text>no</text></else></conditionalContent><text extend="$g"/>"#,
    ]);
}

/// A math answer's response is not a text.
#[test]
fn a_math_answer_in_a_text_place_is_refused() {
    refused(&[
        r#"<answer name="g">x</answer><textInput bindValueTo="$g"/>"#,
        r#"<answer name="g">x</answer><p><text>$g</text></p>"#,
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
        r#"<answer name="g"><textInput name="ti"/><award><when>$ti = hi</when></award></answer><textInput bindValueTo="$g"/>"#,
        r#"<answer name="g">x</answer><p><math>$g</math></p>"#,
        r#"<answer name="g"><booleanInput name="b"/><award><when>$b</when></award></answer><p><text>$g</text></p>"#,
    ]);
}

/// An element extending one of another type whose port it reads is a text
/// where its own is not, or the other way round, is refused with the
/// build's own error (`doenet-e0065`, REFERENCES-2.2): `<label
/// extend="$m"/>`, a `<list>` from a group of maths. Before, a debug build
/// panicked in the seal's type check first.
#[test]
fn an_extend_whose_port_does_not_fit_is_refused_at_load() {
    for src in [
        r#"<math name="m">x</math><label extend="$m"/>"#,
        r#"<group name="g"><math>1</math><math>x</math></group><p><list name="l" extend="$g"/></p>"#,
    ] {
        let codes = codes(src);
        assert!(codes.contains(&"doenet-e0065"), "{src}: {codes:?}");
    }
}

/// A copy (`copy=`) holds the value its referent has when it is made, as
/// that value is held: a text's copy of a number, or a number's of a text,
/// would read one as the other, so it is refused until a seed of the
/// converted value is made. A copy of the same type is unchanged.
#[test]
fn a_copy_of_another_kind_is_refused() {
    for src in [
        r#"<number name="n">3</number><text copy="$n"/>"#,
        r#"<math name="m">1</math><text copy="$m"/>"#,
        r#"<text name="t">3</text><number copy="$t"/>"#,
    ] {
        let codes = codes(src);
        assert!(codes.contains(&"cells-unsupported"), "{src}: {codes:?}");
    }
    for src in [
        r#"<number name="n">3</number><number copy="$n"/>"#,
        r#"<text name="t">a</text><text copy="$t"/>"#,
    ] {
        let codes = codes(src);
        assert!(!codes.contains(&"cells-unsupported"), "{src}: {codes:?}");
    }
}
