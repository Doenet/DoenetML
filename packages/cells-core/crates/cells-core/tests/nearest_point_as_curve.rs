//! Where a function or a curve has `nearestPointAsCurve`, a point
//! constrained to it goes to the nearest point of its graph, not the one
//! it is over, as the current core's.

mod common;

use cells_core::testing::test_utils::load;
use common::{move_point, v};

fn near(doc: &cells_core::Document, name: &str, x: f64, y: f64) {
    let at = (v(doc, name, "x"), v(doc, name, "y"));
    assert!(
        (at.0 - x).abs() < 1e-6 && (at.1 - y).abs() < 1e-6,
        "{name} is at {at:?}, not ({x}, {y})"
    );
}

#[test]
fn a_point_goes_to_the_nearest_point_of_a_graph() {
    // (3, 0) is nearest (1, 1) on y = x^2, and over (3, 9).
    let mut doc = load(
        r#"<graph><shortDescription>g</shortDescription>
             <function name="f" nearestPointAsCurve>x^2</function>
             <curve name="c" nearestPointAsCurve="true">x^2</curve>
             <curve name="d">$f</curve>
             <curve name="e" flipFunction nearestPointAsCurve>x^2</curve>
             <function name="h" nearestPointAsCurve domain="[2,3]">x^2</function>
             <curve name="k" nearestPointAsCurve="false">$f</curve>
             <point name="A">(3,0)<constrainTo>$f</constrainTo></point>
             <point name="B">(3,0)<constrainTo>$c</constrainTo></point>
             <point name="C">(3,0)<constrainTo>$d</constrainTo></point>
             <point name="D">(0,3)<constrainTo>$e</constrainTo></point>
             <point name="E">(3,0)<constrainTo>$k</constrainTo></point>
             <point name="F">(3,0)<constrainTo>$h</constrainTo></point>
             <point name="G">(3,0)<attractTo threshold="2.3">$f</attractTo></point>
             <point name="H">(3,0)<attractTo threshold="2.2">$f</attractTo></point></graph>"#,
    )
    .unwrap();
    for name in ["A", "B", "C", "D", "G"] {
        near(&doc, name, 1.0, 1.0);
    }
    near(&doc, "E", 3.0, 9.0);
    near(&doc, "F", 2.0, 4.0);
    near(&doc, "H", 3.0, 0.0);
    move_point(&mut doc, "A", -3.0, 0.0);
    near(&doc, "A", -1.0, 1.0);
    move_point(&mut doc, "A", 0.0, -4.0);
    near(&doc, "A", 0.0, 0.0);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}

/// `<piecewiseFunction>`: `x` on [0, 1], 9 on (3, 4], none between.
const PIECES: &str = r#"<piecewiseFunction name="f"><function domain="[0,1]">x</function><function domain="(3,4]">9</function></piecewiseFunction>"#;

/// A `<piecewiseFunction>` is ridden as it is evaluated, the point held in
/// its domain.
#[test]
fn a_point_rides_a_piecewise_function() {
    let mut doc = load(&format!(
        r#"{PIECES}<graph><shortDescription>g</shortDescription>
             <point name="A" x="0.5" y="7"><constrainTo>$f</constrainTo></point>
             <point name="D" x="6" y="2"><constrainTo>$f</constrainTo></point>
             <point name="E" x="0.5" y="0.7"><attractTo>$f</attractTo></point></graph>"#
    ))
    .unwrap();
    near(&doc, "A", 0.5, 0.5);
    near(&doc, "D", 4.0, 9.0);
    near(&doc, "E", 0.5, 0.5);
    move_point(&mut doc, "E", 3.5, 8.9);
    near(&doc, "E", 3.5, 9.0);
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
}
