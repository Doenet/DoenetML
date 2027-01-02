//! Whether an input holds a list has one answer (LISTS-1.7): as its own
//! `list` says, else as what it extends does; `list="false"` holds one
//! value, as an input with no `list` does.

use cells_core::testing::test_utils::load;

/// The codes of `source`'s diagnostics, in order.
fn codes(source: &str) -> Vec<String> {
    let doc = load(source).unwrap();
    (doc.diagnostics().iter())
        .map(|d| d.code.to_string())
        .collect()
}

#[test]
fn an_extend_of_a_list_input_is_compared_as_one() {
    let answer = r#"<answer><award><when>$i = <list>1 2</list></when></award></answer>"#;
    let own = codes(&format!(r#"<mathInput name="i" list/>{answer}"#));
    let extended = codes(&format!(
        r#"<setup><mathInput name="z" list/></setup><mathInput name="i" extend="$z"/>{answer}"#
    ));
    assert_eq!(own, extended);
    assert!(
        !own.iter().any(|c| c == "cells-list-never-equal"),
        "{own:?}"
    );
}

#[test]
fn a_property_of_an_extended_list_input_is_no_coordinate() {
    let read = "<p>$i.x</p>";
    let own = codes(&format!(r#"<mathInput name="i" list/>{read}"#));
    let extended = codes(&format!(
        r#"<setup><mathInput name="z" list/></setup><mathInput name="i" extend="$z"/>{read}"#
    ));
    assert_eq!(own, extended);
}

#[test]
fn one_that_says_false_is_as_one_with_no_list() {
    for (attrs, read) in [
        (
            "",
            r#"<answer><award><when>$i = <list>1 2</list></when></award></answer>"#,
        ),
        ("", r#"<updateValue target="$i" newValue="1,2"/>"#),
        (r#"prefill="1,2""#, "<p>$i</p>"),
        ("", "<p>$i.x</p>"),
    ] {
        let plain = codes(&format!(r#"<mathInput name="i" {attrs}/>{read}"#));
        let off = codes(&format!(
            r#"<mathInput name="i" list="false" {attrs}/>{read}"#
        ));
        assert_eq!(plain, off, "{attrs} {read}");
    }
}
