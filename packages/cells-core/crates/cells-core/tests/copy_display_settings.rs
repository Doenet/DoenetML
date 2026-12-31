//! A copy that holds a value (a copy of a property, of a list's entry, of
//! a math made from one) keeps the display settings it was shown with
//! when it was made, as its source's change (COPIES-1.5, #4418).

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

fn enter_math(doc: &mut Document, name: &str, s: &str) {
    let h = doc.parse_math(s).unwrap();
    let c = doc.resolve_path(name).unwrap();
    doc.act(c, "updateImmediateValue", &[h]);
    doc.act(c, "updateValue", &[]);
}

#[test]
fn a_copy_of_a_list_entry_keeps_the_digits_it_was_shown_with() {
    let mut doc = load(
        r#"<mathInput name="dd" prefill="6"/>
           <list name="l" type="math"><math name="e" displayDigits="$dd">2.7182818</math> 3.14159265</list>
           <math name="m" copy="$l[1]"/>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "e"), "2.71828");
    assert_eq!(shown(&doc, "m"), "2.71828");
    enter_math(&mut doc, "dd", "2");
    assert_eq!(shown(&doc, "e"), "2.7");
    assert_eq!(shown(&doc, "m"), "2.71828");
}

#[test]
fn a_copy_of_a_math_made_from_a_property_keeps_the_digits_it_was_shown_with() {
    let mut doc = load(
        r#"<mathInput name="k" prefill="4"/>
           <point name="P" displayDigits="$k">(1.23456,2)</point>
           <math extend="$P.x" name="c"/>
           <p><math name="cc" copy="$c"/><math name="c5" copy="$c" displayDigits="5"/></p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "c"), "1.235");
    assert_eq!(shown(&doc, "cc"), "1.235");
    assert_eq!(shown(&doc, "c5"), "1.2346");
    enter_math(&mut doc, "k", "2");
    assert_eq!(shown(&doc, "c"), "1.2");
    assert_eq!(shown(&doc, "cc"), "1.235");
    assert_eq!(shown(&doc, "c5"), "1.2346");
}
