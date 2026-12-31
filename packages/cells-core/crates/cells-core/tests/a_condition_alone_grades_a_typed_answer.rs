//! A `<when>` that is all an answer holds beside its input is the answer's
//! condition, whatever the input's type (answer.when-condition, #3667): not
//! a value the response is compared with.

use cells_core::testing::test_utils::load;
use cells_core::{Document, Request};

/// The answer's credit once `value` is entered in `bi` and submitted.
fn submit(doc: &mut Document, value: f64) -> f64 {
    let input = doc.resolve_path("bi").unwrap();
    let cell = doc.prop_cells(input, "value").unwrap()[0];
    doc.request(&[Request { cell, value }]);
    let answer = doc.resolve_path("ans").unwrap();
    doc.act(answer, "submitAnswer", &[]);
    doc.value("ans", "creditAchieved").unwrap()
}

/// `$bi` compared with itself was right whatever was entered, and `not $bi`
/// always wrong.
#[test]
fn beside_a_boolean_input() {
    for (when, credits) in [
        ("<when>$bi</when>", [0.0, 1.0, 0.0]),
        ("<when>not $bi</when>", [1.0, 0.0, 1.0]),
        ("<group><when>$bi = false</when></group>", [1.0, 0.0, 1.0]),
        ("<when></when>", [0.0, 0.0, 0.0]),
    ] {
        let mut doc = load(&format!(
            r#"<answer name="ans"><booleanInput name="bi"/>{when}</answer>"#
        ))
        .unwrap();
        assert_eq!(
            [0.0, 1.0, 0.0].map(|v| submit(&mut doc, v)),
            credits,
            "{when}"
        );
    }
}

#[test]
fn beside_a_text_input() {
    for (when, credits) in [
        ("$bi = hi", [1.0, 0.0, 0.0]),
        ("$bi != hi", [0.0, 1.0, 1.0]),
        ("$bi = hi or $bi = yo", [1.0, 0.0, 1.0]),
    ] {
        let mut doc = load(&format!(
            r#"<answer name="ans"><textInput name="bi"/><when>{when}</when></answer>"#
        ))
        .unwrap();
        let got = ["hi", "no", "yo"].map(|text| {
            let value = doc.intern(text);
            submit(&mut doc, value)
        });
        assert_eq!(got, credits, "{when}");
    }
}
