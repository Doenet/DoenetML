//! An input written among a math's text is an error at the input, and the
//! math is made with a blank in its place (REFERENCES-1.11,
//! DIAGNOSTICS-2.5), with nothing more said.

mod common;
use common::*;

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

#[test]
fn an_input_among_a_maths_text_is_a_blank() {
    for (math, shown) in [
        ("<math>1 + <mathInput/></math>", "1 + ＿"),
        ("<math>1 + <mathInput/> + 2</math>", "1 + ＿ + 2"),
        ("<math><mathInput/> + 2</math>", "＿ + 2"),
        ("<math>(1, <mathInput/>)</math>", "(1, ＿)"),
        ("<number>1 + <mathInput/></number>", "＿"),
    ] {
        let source = format!(r#"<p name="p">{math}</p>"#);
        let doc = load(&source).unwrap();
        assert_eq!(text(&doc, "p"), shown, "{math}");
        let said: Vec<_> = (doc.diagnostics().iter())
            .filter(|d| d.kind != DiagnosticKind::Accessibility)
            .map(|d| d.code)
            .collect();
        assert_eq!(said, ["doenet-e0100"], "{math}");
    }
}
