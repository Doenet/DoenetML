//! A reference to responses of undecided types, in a choice, is the one
//! error; its input has its choices (TYPES-2.3, DIAGNOSTICS-2.5, #5848).

mod common;

use cells_core::testing::test_utils::load;
use common::text;

#[test]
fn the_choice_input_is_made() {
    for read in ["$a.currentResponses", "b $a"] {
        let doc = load(&format!(
            r#"<answer name="a"><award><when><repeat for="1 2" valueName="v"><math isResponse>$v</math></repeat><text isResponse>hi</text></when></award></answer>
            <choiceInput name="ci"><choice>{read}</choice><choice><math>x</math></choice></choiceInput><p name="p">$ci.numChoices</p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), "2", "{read}");
        let codes: Vec<&str> = (doc.diagnostics().iter())
            .map(|d| d.code)
            .filter(|c| !c.contains("-a"))
            .collect();
        assert_eq!(codes, ["doenet-e0091"], "{read}");
    }
}
