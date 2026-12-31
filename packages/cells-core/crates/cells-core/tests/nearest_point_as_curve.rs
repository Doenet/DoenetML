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

fn near_to(doc: &cells_core::Document, name: &str, x: f64, y: f64, tol: f64) {
    let at = (v(doc, name, "x"), v(doc, name, "y"));
    assert!(
        (at.0 - x).abs() < tol && (at.1 - y).abs() < tol,
        "{name} is at {at:?}, not ({x}, {y})"
    );
}

/// A point constrained to a parametric curve goes to its nearest point,
/// over its parameter from `parMin` to `parMax`, as the current core's
/// (#5258): `(t^2, t)` nearest (5, 2) at `t` where `4t^3 - 18t - 4 = 0`.
#[test]
fn a_point_goes_to_the_nearest_point_of_a_parametric_curve() {
    let mut doc = load(
        r#"<graph><shortDescription>g</shortDescription>
             <curve name="c" variable="t">(t^2,t)</curve>
             <curve name="d" parMin="-1" parMax="1"><function variables="s">s^3</function><function variables="s">sin(2s)</function></curve>
             <point name="P" x="5" y="2"><constrainTo>$c</constrainTo></point>
             <point name="Q" x="7" y="1"><constrainTo>$d</constrainTo></point></graph>"#,
    )
    .unwrap();
    near_to(&doc, "P", 4.9493, 2.2247, 1e-3);
    // Held at the end of its range.
    // sin 2.
    near_to(&doc, "Q", 1.0, 0.909_297_426_825_681_7, 1e-6);
    move_point(&mut doc, "P", -3.0, 0.0);
    near_to(&doc, "P", 0.0, 0.0, 1e-6);
}

/// A point constrained to a curve through points goes to the nearest
/// point of its spline, past its last point where it is extrapolated
/// (#5258); one constrained to a copy written in the constraint, to the
/// copy's.
#[test]
fn a_point_goes_to_the_nearest_point_of_a_spline_and_of_a_copy() {
    let mut doc = load(
        r#"<graph><shortDescription>g</shortDescription>
             <curve name="c" through="(-6,0) (0,0) (6,3)" splineTension="0"/>
             <curve name="d" through="(0,0) (1,1)" extrapolateForward><bezierControls>(-0.2,-0.2) (-0.2,-0.2)</bezierControls></curve>
             <curve name="e" flipFunction><function variables="u">u^4-5u^2</function></curve>
             <point name="P" x="-3" y="4"><constrainTo>$c</constrainTo></point>
             <point name="R" x="8" y="6"><constrainTo>$d</constrainTo></point>
             <point name="S" x="5" y="3"><constrainTo><curve extend="$e" nearestPointAsCurve/></constrainTo></point></graph>"#,
    )
    .unwrap();
    near_to(&doc, "P", -3.0, 0.0, 1e-6);
    near_to(&doc, "R", 7.0, 7.0, 1e-6);
    near_to(&doc, "S", 5.02, 2.42, 1e-2);
    move_point(&mut doc, "P", 3.0, 4.0);
    near_to(&doc, "P", 4.0, 2.0, 1e-6);
}

/// A function returning a pair is drawn as a parametric curve, its
/// parameter from -10 to 10, and a point constrained to it goes to that
/// curve's nearest point, within the function's domain (#5258); one whose
/// pair holds a reference is refused.
#[test]
fn a_point_goes_to_the_nearest_point_of_a_function_of_a_pair() {
    let doc = load(
        r#"<graph><shortDescription>g</shortDescription>
             <function name="f" variables="s">(s^3,s)</function>
             <function name="g" domain="[0,1]" variables="t">(t,t^2)</function>
             <point name="R" x="9" y="-1"><constrainTo>$f</constrainTo></point>
             <point name="S" x="3" y="5"><constrainTo>$g</constrainTo></point></graph>"#,
    )
    .unwrap();
    // s^3 nearest (9, -1) where 3s^5 + s = 27s^2 - 1 has its root near 2.06.
    near_to(&doc, "R", 8.76, 2.06, 1e-2);
    near_to(&doc, "S", 1.0, 1.0, 1e-6);
    let refused = load(
        r#"<number name="a">2</number><graph><shortDescription>g</shortDescription>
             <function name="f" variables="s">(s^3,$a s)</function>
             <point name="R" x="9" y="-1"><constrainTo>$f</constrainTo></point></graph>"#,
    )
    .unwrap();
    assert!(
        refused
            .diagnostics()
            .iter()
            .any(|d| d.code == "cells-unsupported"),
        "a pair holding a reference is refused"
    );
}
