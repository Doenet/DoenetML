//! Two contradictory constraints on a point (ADR 0080), applied in
//! document order, the second to the first one's result, as the current
//! core's `point.test.ts` has them. A point's other constraints are its
//! spec, `src/components/geometry/point.spec.rs`; this one is not, because
//! its drag does not round-trip: the point is constrained again when read.

mod common;
use cells_core::testing::test_utils::load_unpruned;
use common::*;

fn xy(doc: &cells_core::Document, name: &str) -> (f64, f64) {
    (v(doc, name, "x"), v(doc, name, "y"))
}

#[test]
fn two_contradictory_grids_apply_in_order_and_again_on_a_drag() {
    let mut doc = load_unpruned(
        r#"<graph><point name="P" xs="1 3.1">
             <constrainToGrid dx="2" dy="2"/>
             <constrainToGrid dx="2" dy="2" xoffset="1" yoffset="1"/>
           </point></graph>"#,
    )
    .unwrap();
    // The second wins, from where the first put the point.
    assert_eq!(xy(&doc, "P"), (3.0, 5.0));
    assert_eq!(v(&doc, "P", "constraintUsed"), 1.0);
    // A drag writes the constrained point, constrained again when read,
    // as in the current core.
    move_point(&mut doc, "P", 3.0, 2.9);
    assert_eq!(xy(&doc, "P"), (7.0, 5.0));
}
