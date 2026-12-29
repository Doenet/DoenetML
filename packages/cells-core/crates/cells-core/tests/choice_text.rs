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
    assert_eq!(text(&doc, "p2"), "x is x²");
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
    assert_eq!(text(&doc, "p"), "＿|0|0");
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[2.0]);
    assert_eq!(text(&doc, "p"), "d e|2|3");
}

/// A choice of one `<m>`, `<me>` or `<men>` holds a math, as one of a
/// `<math>` does: its text that math's text, which the input's value
/// reads as math, and its `math` the LaTeX read as math, a blank where it
/// doesn't parse (#3723).
#[test]
fn a_choice_of_math_notation_holds_its_math() {
    let mut doc = cells_core::testing::test_utils::load(
        r#"<choiceInput name="ci"><choice><math>x + x</math></choice><choice><m>y+y</m></choice><choice><me>z+z</me></choice><choice><men>u+u</men></choice><choice><m>\frac{</m></choice></choiceInput>
           <p name="p">$ci|<math extend="$ci" simplify/></p><p name="q">$ci.choiceTexts</p><p name="r">$ci.choiceMaths</p>"#,
    )
    .unwrap();
    assert_eq!(
        common::text(&doc, "q"),
        "x + x, y + y, z + z, u + u, \\frac{"
    );
    assert_eq!(common::text(&doc, "r"), "x + x, y + y, z + z, u + u, ＿");
    let ci = doc.resolve_path("ci").unwrap();
    for (i, shown) in [(2.0, "y + y|2 y"), (3.0, "z + z|2 z"), (4.0, "u + u|2 u")] {
        doc.act(ci, "updateSelectedIndices", &[i]);
        assert_eq!(common::text(&doc, "p"), shown);
    }
}
