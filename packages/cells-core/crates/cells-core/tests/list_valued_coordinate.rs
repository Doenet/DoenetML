//! A math whose value is a list (a `<convertSetToList>`) among a point's
//! coordinates is one coordinate, shown in its brackets, and a drag writes
//! only the others (#4534, #4315).

mod common;

use cells_core::PointRequest;
use cells_core::testing::test_utils::load;
use common::*;

#[test]
fn a_list_valued_math_is_one_coordinate_and_a_drag_writes_the_other() {
    let mut doc = load(
        r#"<convertSetToList name="k">{1, 2}</convertSetToList><list name="l">$k <math>3</math></list>
        <graph><point name="P">($l)</point><point name="Q">($l, 7)</point></graph><point name="W">($k, 3)</point>
        <p name="q">$P|$Q|$W|$W.numDimensions</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code != "cells-unsupported")
    );
    assert_eq!(text(&doc, "q"), "((1, 2), 3)|((1, 2), 3, 7)|((1, 2), 3)|2");
    let p = PointRequest {
        cells: [doc.cell("P", "x").unwrap(), doc.cell("P", "y").unwrap()],
        values: [8.0, 9.0],
    };
    let t = doc.request_points(&[p]);
    assert_eq!(t.dropped.len(), 1);
    assert_eq!(text(&doc, "q"), "((1, 2), 9)|((1, 2), 9, 7)|((1, 2), 3)|2");
}
