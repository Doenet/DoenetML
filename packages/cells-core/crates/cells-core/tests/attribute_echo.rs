//! An attribute read back as a prop (ADR 0122): `$m.expand` is what the
//! element writes, read as the current core shows it, else the default.

mod common;
use cells_core::Document;
use cells_core::testing::test_utils::load;

fn text(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn a_maths_attributes_are_read_back() {
    let doc = load(
        r#"<math name="m" simplify expand splitSymbols="false" format="LaTeX">x</math>
           <math name="d">x</math>
           <p name="pm">$m.simplify $m.expand $m.splitSymbols $m.format $m.renderMode $m.createVectors</p>
           <p name="pd">$d.simplify $d.expand $d.splitSymbols $d.format</p>"#,
    )
    .unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "pm"), "full true false latex inline false");
    assert_eq!(text(&doc, "pd"), "none false true text");
}
