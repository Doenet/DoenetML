//! A `<graph>`'s layout settings, as an image's (ADR 0078): texts settled
//! from its literal attributes. (A spec of `<graph>`, whose spec another
//! change holds for now.) An `<image>`'s and a `<video>`'s are in their
//! specs, `src/components/containers/image.spec.rs` and `video.spec.rs`,
//! and a `<curve>`'s spline form (ADR 0100) in
//! `src/components/geometry/curve.spec.rs`.

use cells_core::Document;
use cells_core::testing::test_utils::load_unpruned as load;

/// The text of `name`'s prop `prop`.
fn text(doc: &Document, name: &str, prop: &str) -> String {
    let c = doc.resolve_path(name).unwrap();
    let cells = doc.prop_cells(c, prop).unwrap();
    doc.text_value(cells[0])
}

#[test]
fn a_graph_is_laid_out_as_an_image() {
    let doc = load(
        r#"<graph name="g" />
           <graph name="s" size="small" horizontalAlign="left" displayMode="inline" />"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "g", "size"), "medium");
    assert_eq!(text(&doc, "g", "horizontalAlign"), "center");
    assert_eq!(text(&doc, "g", "displayMode"), "block");
    assert_eq!(text(&doc, "s", "size"), "small");
    assert_eq!(text(&doc, "s", "horizontalAlign"), "left");
    assert_eq!(text(&doc, "s", "displayMode"), "inline");
}
