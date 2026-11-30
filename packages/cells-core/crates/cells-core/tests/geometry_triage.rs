//! Geometry found wrong by the parity triage: a rectangle whose size reads
//! its other size, and whole drags against a constrained defining point.

mod common;
use cells_core::Document;
use cells_core::testing::test_utils::load_unpruned as load;
use common::*;

const V: [(&str, &str); 4] = [("x1", "y1"), ("x2", "y2"), ("x3", "y3"), ("x4", "y4")];

/// The shape's first `n` vertices.
fn vertices(doc: &Document, name: &str, n: usize) -> Vec<(f64, f64)> {
    V[..n]
        .iter()
        .map(|&(x, y)| (v(doc, name, x), v(doc, name, y)))
        .collect()
}

/// `height="$R.width"`: each axis is its own pair, so the height reads
/// the width without a loop, and the rectangle stays square. (A corner
/// drag of it writes the height back through the width, about the
/// center the rectangle had before the drag: not yet the current
/// core's.)
#[test]
fn a_size_may_read_the_other_size() {
    for src in [
        r#"<graph><rectangle name="R" width="4" height="$R.width"/></graph>"#,
        r#"<graph><rectangle name="R" height="4" width="$R.height"/></graph>"#,
    ] {
        let mut doc = load(src).unwrap();
        assert_eq!(
            vertices(&doc, "R", 4),
            [(0., 0.), (4., 0.), (4., 4.), (0., 4.)]
        );
        move_points(&mut doc, "R", &V, &[(5., 3.), (9., 3.), (9., 7.), (5., 7.)]);
        assert_eq!(
            vertices(&doc, "R", 4),
            [(5., 3.), (9., 3.), (9., 7.), (5., 7.)]
        );
        assert_eq!((v(&doc, "R", "width"), v(&doc, "R", "height")), (4., 4.));
    }
}

/// A whole drag of a rectangle by two corners, one constrained to a grid:
/// the other moves by the same shift, as the current core's movePolygon.
#[test]
fn a_whole_drag_keeps_the_corners_together_against_a_constraint() {
    let mut doc = load(
        r#"<graph>
             <point name="P">(1,3)<constrainToGrid dx="3" dy="2"/></point>
             <point name="Q">(6,5)</point>
             <rectangle vertices="$P $Q" name="r"/>
           </graph>"#,
    )
    .unwrap();
    assert_eq!(vertices(&doc, "r", 4)[0], (0., 4.));
    move_points(
        &mut doc,
        "r",
        &V,
        &[(-8., -9.), (-2., -9.), (-2., -8.), (-8., -8.)],
    );
    assert_eq!(vertices(&doc, "r", 4)[0], (-9., -8.));
    assert_eq!(vertices(&doc, "r", 4)[2], (-3., -7.));
}

/// The same for a regular polygon given by two adjacent vertices.
#[test]
fn a_whole_drag_keeps_two_vertices_together_against_a_constraint() {
    let mut doc = load(
        r#"<graph>
             <point name="P">(1,3)<constrainToGrid dx="3" dy="2"/></point>
             <point name="Q">(6,5)</point>
             <regularPolygon numSides="3" vertices="$P $Q" name="p"/>
           </graph>"#,
    )
    .unwrap();
    let to: Vec<(f64, f64)> = vertices(&doc, "p", 3)
        .iter()
        .map(|&(x, y)| (x - 7., y - 4.6))
        .collect();
    move_points(&mut doc, "p", &V[..3], &to);
    let got = vertices(&doc, "p", 2);
    assert_close!(got[0].0, -6.);
    assert_close!(got[0].1, 0.);
    assert_close!(got[1].0, 0.);
    assert_close!(got[1].1, 1.);
}

/// A line through a point with a slope, its second point dragged onto the
/// first: the slope is undefined and the points coincide, as the current
/// core has them, not missing.
#[test]
fn a_slope_line_dragged_to_one_point_keeps_its_points() {
    let mut doc = load(
        r#"<graph><line name="l" through="$p" slope="$m"/></graph>
           <point name="p">(1,7)</point><mathInput name="m" prefill="1"/>"#,
    )
    .unwrap();
    move_points(&mut doc, "l", &[("x2", "y2")], &[(1., 12.)]);
    assert_eq!(v(&doc, "l", "slope"), f64::INFINITY);
    move_points(&mut doc, "l", &[("x2", "y2")], &[(1., 7.)]);
    assert_eq!((v(&doc, "l", "x2"), v(&doc, "l", "y2")), (1., 7.));
    assert!(v(&doc, "l", "slope").is_nan());
}
