//! A text's runs of spaces are one space, at its ends too (VALUES-2.10,
//! #21): the value of a `<text>` is what it shows, spaces that meet where
//! it holds another are one, a text of only spaces is one space, and an
//! input's literal `prefill` reads as a text does.
//!
//! Why it earns CI time: these values reach comparisons, `numCharacters`
//! and what a student submits; one place that keeps the spaces written
//! makes two texts that look the same differ.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn value(doc: &Document, name: &str) -> String {
    doc.text_value(doc.cell(name, "value").unwrap())
}

#[test]
fn a_texts_runs_of_spaces_are_one_space() {
    let doc = load(
        "<text name=\"t\">  a   b  </text><text name=\"n\">a   b\n   c  </text>\
         <text name=\"s\">   </text><p name=\"p\">$t.numCharacters</p>",
    )
    .unwrap();
    assert_eq!(value(&doc, "t"), " a b ");
    assert_eq!(value(&doc, "n"), "a b c ");
    assert_eq!(value(&doc, "s"), " ");
    assert_eq!(common::text(&doc, "p"), "5");
}

#[test]
fn spaces_that_meet_in_a_join_are_one() {
    let doc = load(
        r#"<text name="t">hello </text><text name="u">$t there</text><textInput name="ti" prefill="  a  b "/>"#,
    )
    .unwrap();
    assert_eq!(value(&doc, "u"), "hello there");
    assert_eq!(value(&doc, "ti"), " a b ");
}
