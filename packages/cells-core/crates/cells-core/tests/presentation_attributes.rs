//! Presentation attributes a renderer reads and the core does not (#3399,
//! #3400): an answer's check-work button and correctness settings, and a
//! choice input's placeholder, are accepted, not "nothing reads it".

use cells_core::testing::test_utils::load;

#[test]
fn an_answers_and_a_choice_inputs_presentation_is_accepted() {
    let doc = load(
        r#"<answer name="a" submitLabel="Go" submitLabelNoCorrectness="Save"
             forceFullCheckWorkButton forceSmallCheckWorkButton colorInputsSeparately>
             <mathInput name="mi"/><award><when>$mi = x</when></award>
           </answer>
           <choiceInput name="ci" placeHolder="Pick one">
             <label>c</label><choice>a</choice><choice>b</choice>
           </choiceInput>"#,
    )
    .unwrap();
    let refused: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-unsupported-attribute")
        .collect();
    assert!(refused.is_empty(), "{refused:?}");
}
