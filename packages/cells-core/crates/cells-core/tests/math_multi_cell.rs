//! A reference inside math that names a value of several cells (ADR
//! 0089): a point's coordinates in another point's coordinates, which
//! the point spec cannot say about a `<math>`. How symbolic math reads
//! such a value, and numeric math and text refusing it, are in
//! `src/components/values/math.spec.rs` and `number.spec.rs`.

use cells_core::testing::test_utils::load_error;

#[test]
fn a_point_in_a_points_coordinates_is_refused() {
    let src = r#"<point name="P">(1,2)</point><point name="Q">($P, 1)</point>"#;
    assert_eq!(load_error(src).0, "cells-arity-mismatch");
}
