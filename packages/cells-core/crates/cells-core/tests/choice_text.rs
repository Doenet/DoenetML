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
