//! A point list written as arithmetic over pairs and points (ADR 0083):
//! `2(2,-3)+(3,4)`, `$P+2$m`, each coordinate the same arithmetic over the
//! coordinates, as the current core evaluates the vector. A point's own is
//! its spec, `src/components/geometry/point.spec.rs`.

mod common;
use common::v;

use cells_core::testing::test_utils::load;

/// A point list's items are the pieces between spaces outside brackets,
/// each a point of vector arithmetic or a reference.
///
/// Not a polygon or polyline spec case: each fails the spec runner's
/// round trip, a request on the shape's center (`cx`, `cy`) landing
/// elsewhere than asked, since `$P` and `3$P` move by different shifts
/// when `P` moves.
#[test]
fn a_polygon_of_vector_arithmetic() {
    let doc = load(
        r#"<math name="m" fixed>(-3,2)</math>
           <graph>
             <point name="P">(2,1)</point>
             <polygon vertices="2(2,-3)+(3,4) 3$P $P+2$m" name="pg" />
             <polyline vertices="$P 3$P ( 1 , 2 )" name="pl" />
           </graph>"#,
    )
    .unwrap();
    let vertex = |n: &str, k: usize| (v(&doc, n, &format!("x{k}")), v(&doc, n, &format!("y{k}")));
    assert_eq!(vertex("pg", 1), (7.0, -2.0));
    assert_eq!(vertex("pg", 2), (6.0, 3.0));
    assert_eq!(vertex("pg", 3), (-4.0, 5.0));
    assert_eq!(vertex("pl", 1), (2.0, 1.0));
    assert_eq!(vertex("pl", 2), (6.0, 3.0));
    assert_eq!(vertex("pl", 3), (1.0, 2.0));
}
