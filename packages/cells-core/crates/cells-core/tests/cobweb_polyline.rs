//! `<cobwebPolyline>`'s placed vertices are saved (`cobwebpolyline.test.ts`,
//! "moved vertices are kept through a reload"): the initial point it holds
//! itself and each vertex as placed.

mod common;
use cells_core::testing::test_utils::load_unpruned;
use common::*;

const SOURCE: &str = r#"<function name="f">x/2</function>
    <graph><cobwebPolyline name="cw" function="$f" numPoints="3"/></graph>"#;

fn vertices(doc: &cells_core::Document) -> Vec<f64> {
    ["x1", "y1", "x2", "y2", "x3", "y3"]
        .iter()
        .map(|p| v(doc, "cw", p))
        .collect()
}

#[test]
fn moved_vertices_are_kept_through_a_reload() {
    let mut doc = load_unpruned(SOURCE).unwrap();
    move_points(
        &mut doc,
        "cw",
        &[("x1", "y1"), ("x2", "y2"), ("x3", "y3")],
        &[(2.0, 0.0), (2.0, 1.0), (1.0, 1.0)],
    );
    assert_eq!(vertices(&doc), [2.0, 0.0, 2.0, 1.0, 1.0, 1.0]);
    let saved = doc.save_state();
    let mut fresh = load_unpruned(SOURCE).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(vertices(&fresh), [2.0, 0.0, 2.0, 1.0, 1.0, 1.0]);
}
