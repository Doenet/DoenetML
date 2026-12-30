//! An entry of a list, or of a list operator's results, shows by the
//! list's display settings as a reader changes them, and those settings
//! are no property of the list itself (LISTS-2.3).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn an_entrys_text_follows_the_digits_a_reader_sets() {
    let src = r#"<mathInput name="ddi" prefill="3"/><setup><number name="dd">$ddi</number></setup>
        <list name="l" displayDigits="$dd">1.23456 3.70368</list>
        <cumulativeSum name="c" displayDigits="$dd">1.23456 2.46912</cumulativeSum>
        <p name="p">$l[2].text|$l[2].latex|$c[2].text|<text>$c[2].text</text></p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(common::text(&doc, "p"), "3.7|3.7|3.7|3.7");
    common::type_into(&mut doc, "ddi", "1");
    assert_eq!(common::text(&doc, "p"), "4|4|4|4");
}

#[test]
fn a_list_operators_digits_and_style_number_are_no_property_of_it() {
    let src = r#"<cumulativeSum name="c" displayDigits="2">1.23456 2.46912</cumulativeSum>
        <p name="p">$c.displayDigits|$c.styleNumber|$c.fixed|$c[2].displayDigits</p>"#;
    let doc = load(src).unwrap();
    assert_eq!(common::text(&doc, "p"), "＿|＿|false|2");
    let mut codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "doenet-e0106")
        .map(|d| d.message.clone())
        .collect();
    codes.sort();
    assert_eq!(codes.len(), 2, "{codes:?}");
    assert!(codes[0].contains("displayDigits") && codes[1].contains("styleNumber"));
}
