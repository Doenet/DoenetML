//! What is a `<latex>` in one branch of a choice and a text in another is a
//! text (CHOICES-1.5). Read as a math, the LaTeX was a blank, with no word
//! of it: a conditional is the math its case writes, and a name of both is
//! an error, as it was before the two were one type (#5615).

mod common;

use cells_core::testing::test_utils::load;
use common::{set, text};

fn doc(read: &str) -> cells_core::Document {
    load(&format!(
        r#"<booleanInput name="b"/><setup><conditionalContent name="cc"><case condition="$b"><text name="x">3/4</text></case><else><latex name="x">\frac12</latex></else></conditionalContent></setup><p name="p">{read}</p>"#
    ))
    .unwrap()
}

#[test]
fn a_conditional_is_the_math_of_its_case() {
    for (read, latex, words) in [
        ("<math>$cc+1</math>", "1/2 + 1", "3/4 + 1"),
        ("<number>$cc</number>", "0.5", "0.75"),
        ("<text>$cc</text>", r"\frac12", "3/4"),
        ("<text>$cc.x a</text>", r"\frac12 a", "3/4 a"),
    ] {
        let mut doc = doc(read);
        assert_eq!(text(&doc, "p"), latex, "{read}");
        set(&mut doc, "b", "value", 1.0);
        assert_eq!(text(&doc, "p"), words, "{read}");
    }
}

#[test]
fn a_name_of_both_is_an_error_where_a_math_is_read() {
    for read in [
        "<math>$cc.x</math>",
        "<math extend=\"$cc.x\"/>",
        "<number>$cc.x</number>",
        "<mathList>$cc.x 2</mathList>",
        "<sum>$cc.x 1</sum>",
    ] {
        let codes: Vec<_> = (doc(read).diagnostics().iter()).map(|d| d.code).collect();
        assert!(codes.contains(&"doenet-e0094"), "{read}: {codes:?}");
    }
    let codes: Vec<_> = (doc("<math extend=\"$cc\"/>").diagnostics().iter())
        .map(|d| d.code)
        .collect();
    assert!(
        codes.iter().any(|c| c.starts_with("doenet-e006")),
        "{codes:?}"
    );
}

#[test]
fn a_text_input_bound_to_it_holds_the_latex() {
    let doc = doc("<textInput name=\"ti\" bindValueTo=\"$cc.x\"/><text>$ti</text>");
    assert!(text(&doc, "p").contains(r"\frac12"));
}
