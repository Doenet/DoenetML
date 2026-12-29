//! A text extending what holds no component but text, a group of one text
//! or a conditional whose cases hold only text, is the text shown
//! (LISTS-2.4, CHOICES-1.8, #5015).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::set;

fn shows(doc: &Document) -> String {
    common::text(doc, "p")
}

#[test]
fn a_text_from_a_group_of_text_is_that_text() {
    let doc = load(r#"<group name="g">hello</group><p name="p"><text extend="$g"/></p>"#).unwrap();
    assert_eq!(shows(&doc), "hello");
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

#[test]
fn a_text_from_a_conditional_of_text_follows_the_case_shown() {
    let mut doc = load(
        r#"<booleanInput name="b"/><conditionalContent name="cc"><case condition="$b">hi</case><else>bye</else></conditionalContent>
        <p name="p"><text name="t" extend="$cc"/>|$t.numCharacters</p>"#,
    )
    .unwrap();
    assert_eq!(shows(&doc), "bye|3");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(shows(&doc), "hi|2");
}

/// What holds a component, or more than text, is not read so: a group of
/// a text element is that element, as before.
#[test]
fn a_group_of_a_text_element_is_that_element() {
    let doc =
        load(r#"<group name="g"><text>hello</text></group><p name="p"><text extend="$g"/></p>"#)
            .unwrap();
    assert_eq!(shows(&doc), "hello");
}
