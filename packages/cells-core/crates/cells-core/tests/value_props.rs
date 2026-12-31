//! Props a value has as the current core names them (VALUES-2.10,
//! NAMES-2.2): a text's `numCharacters` and a line's camelCase intercepts.

use cells_core::Document;
use cells_core::testing::test_utils::load;
mod common;
use common::text as shown;

fn codes(doc: &Document) -> Vec<&str> {
    doc.diagnostics().iter().map(|d| d.code).collect()
}

/// A text's `numCharacters` counts its value, each run of spaces one
/// space, at its ends too.
#[test]
fn a_texts_num_characters_counts_its_value() {
    let doc = load(r#"<text name="t">  a   b  </text><p name="p">$t.numCharacters</p>"#).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    // " a b ": its runs of spaces one space, at its ends too (VALUES-2.10).
    assert_eq!(shown(&doc, "p"), "5");
}

/// A line's intercepts are `xIntercept` and `yIntercept`; the
/// all-lowercase spelling names nothing.
#[test]
fn a_lines_intercepts_are_camel_case() {
    let doc = load(
        r#"<line name="l" through="(0,1) (1,2)"/><p name="y">$l.yIntercept</p><p name="x">$l.xIntercept</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(shown(&doc, "y"), "1");
    assert_eq!(shown(&doc, "x"), "-1");
    let lower = load(r#"<line name="l" through="(0,1) (1,2)"/><p>$l.yintercept</p>"#).unwrap();
    assert!(
        codes(&lower).contains(&"doenet-e0106"),
        "{:?}",
        codes(&lower)
    );
}
