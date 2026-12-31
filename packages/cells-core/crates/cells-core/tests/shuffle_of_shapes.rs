//! A shuffle of objects read elsewhere as their entries (a polygon's
//! vertices, a circle) holds each whole, drawn, of one type where they are
//! built on one tag (LISTS-2.5, #5769).

use cells_core::testing::test_utils::load;

fn shown(src: &str) -> (String, Vec<String>) {
    let doc = load(src).unwrap();
    let p = doc.rendered_text(doc.resolve_path("p").unwrap());
    let codes = (doc.diagnostics().iter())
        .map(|d| d.code.to_string())
        .filter(|c| c != "doenet-a0001")
        .collect();
    (p, codes)
}

#[test]
fn polygons_of_three_tags_are_three_items() {
    let (p, codes) = shown(
        r#"<graph><shuffle name="s"><triangle/><rectangle/><polygon vertices="(0,0) (1,0) (0,1)"/></shuffle></graph><p name="p">$s.numItems</p>"#,
    );
    assert_eq!(p, "3");
    assert!(codes.is_empty(), "{codes:?}");
}

#[test]
fn circles_are_two_items() {
    let (p, codes) =
        shown(r#"<shuffle name="s"><circle/><circle/></shuffle><p name="p">$s.numItems</p>"#);
    assert_eq!(p, "2");
    assert!(codes.is_empty(), "{codes:?}");
}
