//! The texts of a labelled choice input's choices, read whole (#2995).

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
