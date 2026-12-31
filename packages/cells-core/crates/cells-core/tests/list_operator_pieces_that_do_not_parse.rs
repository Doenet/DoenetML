//! A piece among a list operator's items that doesn't parse is a blank,
//! with the warning the same text gives in a `<math>`, at the tag; a
//! category that doesn't parse is an error at `categories`; and a blank
//! equals no category, which the info says (TYPES-2.6, VALUES-1.2,
//! VALUES-2.5, #4616).

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

fn shown(tag: &str) -> (String, Vec<(DiagnosticKind, String)>) {
    let src = format!(r#"<setup><math name="e"/></setup><p name="p">{tag}</p>"#);
    let doc = load(&src).unwrap();
    let diagnostics = doc
        .diagnostics()
        .iter()
        .map(|d| (d.kind, d.code.to_string()))
        .collect();
    (
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        diagnostics,
    )
}

const BAD: &str = "cells-bad-math";
const OUTSIDE: &str = "doenet-i0050";

fn warned(code: &str) -> (DiagnosticKind, String) {
    (DiagnosticKind::Warning, code.to_string())
}

#[test]
fn a_piece_that_does_not_parse_warns_at_the_tag() {
    for (tag, value) in [
        (r#"<indexOf target="y ＿">x² y</indexOf>"#, "2, 0"),
        (
            r#"<searchSorted target="1" side="right">1 1 x²</searchSorted>"#,
            "3",
        ),
        ("<sort>x² 1 ＿ a</sort>", "1, a, ＿, ＿"),
        ("<sortIndices>＿ a+＿ x² b</sortIndices>", "4, 1, 2, 3"),
        ("<tally>x² ＿ x</tally>", "1"),
    ] {
        assert_eq!(shown(tag), (value.to_string(), vec![warned(BAD)]), "{tag}");
    }
}

#[test]
fn a_blank_piece_warns_nowhere() {
    assert_eq!(shown("<sort>a+＿ b</sort>"), ("b, a + ＿".into(), vec![]));
}

#[test]
fn a_category_that_does_not_parse_is_an_error_at_it_and_a_blank_equals_none() {
    let (value, diagnostics) = shown(r#"<tally categories="x²">＿ $e</tally>"#);
    assert_eq!(value, "0");
    assert_eq!(
        diagnostics,
        [
            (DiagnosticKind::Error, BAD.to_string()),
            (DiagnosticKind::Info, OUTSIDE.to_string())
        ]
    );
    // Two blank categories are no repeated category.
    let (value, diagnostics) = shown(r#"<tally categories="＿ ＿">＿</tally>"#);
    assert_eq!(value, "0, 0");
    assert_eq!(diagnostics, [(DiagnosticKind::Info, OUTSIDE.to_string())]);
}
