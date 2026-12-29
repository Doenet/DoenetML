//! What a reference to a choice, and to the texts of an input's choices,
//! reads (choiceInput.choice-reference, #2995, #3979).

mod common;

use cells_core::testing::test_utils::load;
use common::text;

/// A label adds no choice, so the texts of the choices are as many as the
/// choices, read by a named text too.
#[test]
fn a_labelled_choice_inputs_texts_are_read_whole() {
    let doc = load(
        r#"<choice name="c">cat</choice><choiceInput name="ci"><label>l</label><choice>cow</choice><choice copy="$c"/></choiceInput>
<text name="t">$ci.choiceTexts</text><p name="p">$t</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "cow, cat");
}

/// A bare `$c` of a choice is whether it was submitted wherever it is
/// written, never a copy of the choice.
#[test]
fn a_bare_reference_to_a_choice_is_whether_it_was_submitted() {
    let mut doc = load(
        r#"<answer name="a"><choiceInput name="ci"><choice name="c1" credit="1">cat</choice><choice name="c2">dog</choice></choiceInput></answer>
<p name="p">$c1 $c2|<text>a $c1</text>|<group>$c1</group>|$c1.text</p>
<p name="q"><conditionalContent condition="1=1">$c1</conditionalContent>|<repeatForSequence length="2" valueName="v">$c1</repeatForSequence></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "false false|a false|false|cat");
    assert_eq!(text(&doc, "q"), "false|false, false");
    let ci = doc.resolve_path("ci").unwrap();
    doc.act(ci, "updateSelectedIndices", &[1.0]);
    let a = doc.resolve_path("a").unwrap();
    doc.act(a, "submitAnswer", &[]);
    assert_eq!(text(&doc, "p"), "true false|a true|true|cat");
    assert_eq!(text(&doc, "q"), "true|true, true");
}

/// So is one named through a copy of what holds the choice.
#[test]
fn a_choice_of_a_copied_section_is_no_copy_either() {
    let doc = load(
        r#"<section name="s"><choiceInput name="ci"><choice name="c">cat</choice></choiceInput></section>
<section name="s2" extend="$s"/><section name="s3" extend="$s2"/>
<p name="p">$s.c|$s2.c|$s3.c</p><choiceInput name="cj">$s3.c<choice>cow</choice></choiceInput>
<p name="q">$cj.choiceTexts</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "false|false|false");
    assert_eq!(text(&doc, "q"), "cow");
}
