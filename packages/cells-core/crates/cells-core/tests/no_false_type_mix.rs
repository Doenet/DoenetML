//! Content nothing reads as a value gets no `doenet-w0203` (DIAGNOSTICS-2.1).

use cells_core::testing::test_utils::load;
mod common;
use common::text as shown;

/// A `<ref>` in a paragraph whose text a `<shortDescription>`'s reference
/// makes read is its link text there, with no diagnostic (#4870).
#[test]
fn a_ref_in_a_paragraph_read_as_text_is_its_link_text() {
    let doc = load(
        r#"<p name="p"><text name="g">a</text> <ref to="https://example.org">site</ref></p>
        <graph><shortDescription>The graph of $g</shortDescription></graph>
        <p name="t">[$p.text]</p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "p"), "a site");
    assert_eq!(shown(&doc, "t"), "[a site]");
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert!(!codes.contains(&"doenet-w0203"), "{codes:?}");
}

/// An `<ndash/>` or a `<br/>` in a table's cell is drawn, and nothing it
/// shows is read as math (#4871).
#[test]
fn a_dash_or_a_break_in_a_cell_is_no_math() {
    let doc = load(
        r#"<tabular name="t">
          <row><cell>April 1<ndash/>April 9</cell><cell>3</cell></row>
          <row><cell>Amount<br/>due</cell><cell>4</cell></row>
        </tabular>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc, "t"), "April 1–April 93Amount due4");
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert!(!codes.contains(&"doenet-w0203"), "{codes:?}");
}
