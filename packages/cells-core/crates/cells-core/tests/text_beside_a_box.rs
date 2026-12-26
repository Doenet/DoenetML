//! What holds a component in error is shown around it, whatever else the
//! document reads (DIAGNOSTICS-1.2).

mod common;

use cells_core::testing::test_utils::load;
use common::text;

/// A `.text` read anywhere gives every container a text of its own, which
/// reads what it holds: a component in error there is left out of it, and
/// the container stays.
#[test]
fn a_paragraph_stays_around_an_error_when_a_text_is_read() {
    for (held, shows) in [
        (r#"<p name="p">C <math extend="$m">+1</math> e</p>"#, "C  e"),
        (
            r#"<p name="p">C <number>1</number> <text extend="$m">1</text></p>"#,
            "C 1 ",
        ),
        (
            r#"<section name="p"><p>C <math extend="$m">+1</math></p></section>"#,
            "C ",
        ),
    ] {
        for read in ["$m.text", "<text>$m.text</text>", "$m"] {
            let doc = load(&format!(r#"<math name="m">x</math>{held}<p>{read}</p>"#)).unwrap();
            let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
            assert_eq!(codes, ["doenet-e0057"], "{held}");
            assert_eq!(text(&doc, "p"), shows, "{held} {read}");
        }
    }
}
