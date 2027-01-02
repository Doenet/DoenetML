//! An operator with nothing on one side in what an answer is checked against
//! is one warning, at the tag that holds the text (`answer.compare`,
//! `boolean.written-blanks`, #3490); the words a text is compared with are
//! no math, and hold no blank.

use cells_core::testing::test_utils::load;

/// The texts the blank warnings of `source` quote.
fn warned(source: &str) -> Vec<String> {
    let doc = load(source).unwrap();
    let blanks = doc.diagnostics().iter();
    let blanks = blanks.filter(|d| d.code == "cells-missing-operand");
    blanks
        .map(|d| d.message.split('\'').nth(1).unwrap().to_string())
        .collect()
}

#[test]
fn a_blank_in_an_award_is_one_warning() {
    for (source, text) in [
        ("<answer>A+</answer>", "A+"),
        ("<answer><award>A+</award></answer>", "A+"),
        ("<answer><mathInput/><award>x^</award></answer>", "x^"),
        ("<answer><award><math>A+</math></award></answer>", "A+"),
        ("<answer><award matchBlanks>A+</award></answer>", "A+"),
        (
            r#"<answer><mathInput name="m"/><award><when>$m = A+</when></award></answer>"#,
            "… = A+",
        ),
        // One the document names plans its condition twice.
        (
            r#"<answer><mathInput name="m"/><award><when name="w">$m = A+</when></award></answer>$w"#,
            "… = A+",
        ),
        (
            r#"<mathInput name="m"/><answer><when>$m = A+</when></answer>"#,
            "… = A+",
        ),
    ] {
        assert_eq!(warned(source), [text], "{source}");
    }
}

#[test]
fn a_text_compared_holds_no_blank() {
    for source in [
        r#"<textInput name="t"/><boolean>$t = A+</boolean>"#,
        r#"<textInput name="t"/><boolean>not (A+ = $t)</boolean>"#,
        r#"<answer><textInput name="t"/><award><when>$t = A+ or $t = B+</when></award></answer>"#,
        "<answer><textInput/><award>A+</award></answer>",
        r#"<answer type="text"><award>A+</award></answer>"#,
        "<answer><mathInput/><award>()</award></answer>",
        r#"<answer><mathInput name="m"/><award><when>$m = 2+()</when></award></answer>"#,
    ] {
        assert_eq!(warned(source), [""; 0], "{source}");
    }
    // The maths beside a text are maths.
    let source = r#"<textInput name="t"/><boolean>$t = A+ and 2+ = 3</boolean>"#;
    assert_eq!(warned(source), ["… = A+ and 2+ = 3"]);
}
