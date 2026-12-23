//! A choice's `text` is its children's text joined, through markup: a
//! tag around text (`<em>`) shows its children's, one between delimiters
//! (`<q>`) between them, as the choice shows in text (`rendered_text`).
//! A label's text likewise.

mod common;
use cells_core::Document;
use cells_core::testing::test_utils::load;

fn text(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn a_choices_text_joins_through_markup() {
    let doc = load(
        r#"<choiceInput name="ci" inline><label>Pick</label>
             <choice name="c1">dark <em>blue</em></choice>
             <choice name="c2">x is <math>x^2</math></choice>
             <choice name="c3"><alert>very <c>bold</c></alert> and <q>quoted</q></choice>
           </choiceInput>
           <p name="p1">$c1.text</p><p name="p2">$c2.text</p><p name="p3">$c3.text</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p1"), "dark blue");
    assert_eq!(text(&doc, "p2"), "x is x^2");
    assert_eq!(text(&doc, "p3"), "very bold and \"quoted\"");
    assert_eq!(text(&doc, "p1"), text(&doc, "c1"));
}

#[test]
fn a_labels_text_joins_through_markup() {
    let doc = load(
        r#"<mathInput name="mi"><label name="l">Your <em>answer</em></label></mathInput>
           <p name="p">$l</p><p name="q">$mi.label</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "p"), "Your answer");
    assert_eq!(text(&doc, "q"), "Your answer");
}

/// A choice of a `<lorem>` is its words, separated by spaces, as it shows:
/// its `text`, and the input's `selectedValue` when it is chosen
/// (CORE-REQUESTS row 79).
#[test]
fn a_choice_of_a_lorem_is_its_words() {
    let mut doc = load(
        r#"<choiceInput name="ci"><choice name="a"><lorem generateWords="3"/></choice>
             <choice><lorem generateWords="3"/></choice></choiceInput>
           <text name="v" extend="$ci.selectedValue"/>"#,
    )
    .unwrap();
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[1.0]);
    let words = text(&doc, "a");
    assert_eq!(words.split(' ').count(), 3, "{words}");
    assert_eq!(text(&doc, "v"), words);
}

/// A text made by extending a choice input's selected value is a text of
/// it: its words and characters follow the choice (#2988).
#[test]
fn a_text_extending_the_selected_value_counts_its_words() {
    let mut doc = load(
        r#"<choiceInput name="ci"><choice>a b c</choice><choice>d e</choice></choiceInput>
           <p name="p"><text name="t" extend="$ci.selectedValue"/>|$t.numWords|$t.numCharacters</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "|0|0");
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[2.0]);
    assert_eq!(text(&doc, "p"), "d e|2|3");
}
