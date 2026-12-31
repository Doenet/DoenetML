//! A label's text is a text's where a text is read and nowhere else: in a
//! `<number>`, a `<math>` or an `<integer>` a label is a blank, with an error
//! at it, by reference or written there alone (REFERENCES-2.2, VALUES-1.4,
//! #4976).

mod common;

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

/// What `q` shows, and the errors.
fn shown(content: &str) -> (String, usize) {
    let doc = load(&format!(
        r#"<label name="k">3</label><setup><group name="g"><label>4</label></group></setup>
           <graph><point name="P">(1,2)<label>5</label></point></graph><math name="m">x</math>
           <p name="q">{content}</p>"#
    ))
    .unwrap();
    let errors = (doc.diagnostics().iter())
        .filter(|d| d.kind == DiagnosticKind::Error)
        .inspect(|d| assert_eq!(d.code, "doenet-w0203", "{}", d.message))
        .count();
    (common::text(&doc, "q"), errors)
}

#[test]
fn a_label_in_a_number_or_a_math_is_a_blank_with_an_error() {
    for tag in ["number", "integer", "math"] {
        for content in ["$k", "<label>3</label>", "$g"] {
            let written = format!("<{tag}>{content}</{tag}>");
            assert_eq!(shown(&written), ("＿".into(), 1), "{written}");
        }
    }
    assert_eq!(shown("<math>1+$k</math>"), ("1 + ＿".into(), 1));
    assert_eq!(shown("<number>1+$k</number>"), ("＿".into(), 1));
}

#[test]
fn a_label_as_text_a_property_or_a_label_is_none() {
    assert_eq!(
        shown("<text>$k</text> <text><label>3</label></text>"),
        ("3 3".into(), 0)
    );
    // A property is a text, which a number reads.
    assert_eq!(
        shown("<number>$P.label</number> <math>$k.value</math>"),
        ("5 3".into(), 0)
    );
    // Beside other content, it labels the value.
    assert_eq!(shown("<number><label>N</label>4</number>"), ("4".into(), 0));
}
