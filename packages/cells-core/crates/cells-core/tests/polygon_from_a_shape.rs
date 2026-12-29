//! A `<polygon>` made from a rectangle or a triangle (REFERENCES-2.2,
//! #5109): a copy of it, so it has its vertices, a drag of it moves its
//! source, and its settings are its source's.

mod common;

use cells_core::PointRequest;
use cells_core::testing::test_utils::load;
use common::set;

fn shown(doc: &cells_core::Document) -> String {
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn a_polygon_of_a_rectangle_or_a_triangle_has_its_vertices() {
    let doc = load(
        r#"<graph><rectangle name="r" vertices="(0,0) (2,3)"/><polygon name="pr" extend="$r"/>
           <triangle name="t" vertices="(5,0) (9,0) (5,3)"/><polygon name="pt" extend="$t"/></graph>
           <p name="p">$pr.vertices|$pt.vertices|$pr.numVertices</p>"#,
    )
    .unwrap();
    assert_eq!(
        shown(&doc),
        "(0, 0), (2, 0), (2, 3), (0, 3)|(5, 0), (9, 0), (5, 3)|4"
    );
    assert!(
        doc.diagnostics().iter().all(|d| d.code != "doenet-e0065"),
        "{:?}",
        doc.diagnostics()
    );
}

#[test]
fn a_vertex_of_a_polygon_of_a_triangle_moves_the_triangles() {
    let mut doc = load(
        r#"<graph><triangle name="t" vertices="(0,0) (4,0) (0,3)"/><polygon name="pt" extend="$t"/></graph>
           <p name="p">$t.vertices|$pt.vertices</p>"#,
    )
    .unwrap();
    let c = doc
        .prop_cells(doc.resolve_path("pt").unwrap(), "vertex2")
        .unwrap();
    let tick = doc.request_points(&[PointRequest {
        cells: [c[0], c[1]],
        values: [5.0, 1.0],
    }]);
    assert!(tick.dropped.is_empty(), "{:?}", tick.dropped);
    assert_eq!(shown(&doc), "(0, 0), (5, 1), (0, 3)|(0, 0), (5, 1), (0, 3)");
}

#[test]
fn a_polygon_of_a_rectangle_shares_its_settings() {
    let mut doc = load(
        r#"<rectangle name="s"/> <polygon extend="$s" name="r"/>
           <booleanInput name="i" bindValueTo="$r.fixLocation"/>
           <p name="p">$s.fixLocation $r.fixLocation</p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc), "false false");
    set(&mut doc, "i", "value", 1.0);
    assert_eq!(shown(&doc), "true true");
    set(&mut doc, "i", "value", 0.0);
    assert_eq!(shown(&doc), "false false");
}

/// It has a polygon's props only: a rectangle's own (`width`) names
/// nothing on it, as on any polygon, so no author-visible prop is one a
/// polygon lacks.
#[test]
fn a_polygon_of_a_rectangle_has_no_width() {
    let doc = load(
        r#"<graph><rectangle name="r" vertices="(0,0) (2,3)"/><polygon name="pr" extend="$r"/></graph>
           <p name="p">$pr.width|$pr.numVertices|$r.width</p>"#,
    )
    .unwrap();
    assert_eq!(shown(&doc), "＿|4|2");
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert!(codes.contains(&"doenet-e0106"), "{codes:?}");
}
