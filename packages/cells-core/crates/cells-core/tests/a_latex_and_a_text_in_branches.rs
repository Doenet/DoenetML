//! A latex and a text in the branches of a choice are one type, a text:
//! a latex shows its LaTeX (CHOICES-1.5, REFERENCES-2.2, #5615).

use cells_core::testing::test_utils::load;
mod common;
use common::text as shown;

/// `source` loads with no error, and `p` shows `expected`.
fn check(source: &str, expected: &str) {
    let doc = load(source).unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.code != "doenet-a0003")
        .map(|d| (d.code, &d.message))
        .collect();
    assert!(errors.is_empty(), "{source}: {errors:?}");
    assert_eq!(shown(&doc, "p"), expected, "{source}");
}

#[test]
fn by_name_and_for_a_text_made_from_the_choice() {
    // A `<pluralize>` is a text too.
    check(
        r#"<booleanInput name="b"/><setup><conditionalContent name="cc"><case condition="$b"><latex name="x">a</latex></case><else><pluralize name="x">dog</pluralize></else></conditionalContent></setup><p name="p">$x|<text extend="$x"/>|<text extend="$cc"/></p>"#,
        "dogs|dogs|dogs",
    );
    // With no names in the cases.
    check(
        r#"<booleanInput name="b"/><setup><conditionalContent name="cc"><case condition="$b"><latex>a</latex></case><else><text>b</text></else></conditionalContent></setup><p name="p">$cc|<text extend="$cc"/>|$cc.value</p>"#,
        "b|b|b",
    );
    // The latex shown is its LaTeX, in a select.
    check(
        r#"<setup><select name="s"><option><latex name="x">\frac12</latex></option><option><text name="x">\frac12</text></option></select></setup><p name="p">$x|$s.x|<text extend="$s"/></p>"#,
        r"\frac12|\frac12|\frac12",
    );
    // In a repeat, reading an input.
    check(
        r#"<booleanInput name="b"/><textInput name="ti" prefill="z"/><repeatForSequence length="1"><conditionalContent><case condition="$b"><latex name="x">$ti</latex></case><else><text name="x">$ti q</text></else></conditionalContent><p name="p">$x</p></repeatForSequence>"#,
        "z q",
    );
    // In a list, as in the branches.
    check(
        r#"<list name="p"><latex>\frac12</latex><text>b</text></list>"#,
        r"\frac12, b",
    );
}
