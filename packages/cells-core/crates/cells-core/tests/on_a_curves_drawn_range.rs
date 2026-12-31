//! A point constrained to a function's curve is held to what is drawn of
//! it, from a written `parMin` to a written `parMax` (curve.constraint-target,
//! #5302), written on the curve or on the one it copies or extends.

use cells_core::testing::test_utils::load;
mod common;
use common::{move_point, set, text};

/// The point constrained to `curve`, named `c`, among `curves`, once
/// dragged to `to`.
fn held(curves: &str, to: (f64, f64)) -> String {
    let mut doc = load(&format!(
        r#"<graph>{curves}<point name="P" x="1" y="1"><constrainTo>$c</constrainTo></point></graph><p name="p">$P</p>"#
    ))
    .unwrap();
    move_point(&mut doc, "P", to.0, to.1);
    text(&doc, "p")
}

#[test]
fn it_stops_at_the_ends_drawn() {
    let ends = r#"parMin="-1" parMax="2""#;
    for (curves, to, want) in [
        (
            format!(r#"<curve name="c" {ends}>x^2</curve>"#),
            (3.0, 1.0),
            "(2, 4)",
        ),
        (
            format!(r#"<curve name="c" {ends}>x^2</curve>"#),
            (-4.0, 1.0),
            "(-1, 1)",
        ),
        (
            format!(r#"<curve name="c" flipFunction {ends}>x^2</curve>"#),
            (1.0, 3.0),
            "(4, 2)",
        ),
        (
            format!(r#"<curve name="c" nearestPointAsCurve {ends}>x^2</curve>"#),
            (3.0, 9.0),
            "(2, 4)",
        ),
        (
            format!(r#"<curve name="b" {ends}>x^2</curve><curve name="c" extend="$b"/>"#),
            (3.0, 1.0),
            "(2, 4)",
        ),
        (
            format!(r#"<curve name="b" {ends}>x^2</curve><curve name="c" copy="$b"/>"#),
            (3.0, 1.0),
            "(2, 4)",
        ),
        // Neither end written, and one that is no number, read as not
        // written: on past the graph's edge.
        (
            r#"<curve name="c">x^2</curve>"#.into(),
            (20.0, 1.0),
            "(20, 400)",
        ),
        (
            r#"<curve name="c" parMax="a">x^2</curve>"#.into(),
            (20.0, 1.0),
            "(20, 400)",
        ),
    ] {
        assert_eq!(held(&curves, to), want, "{curves}");
    }
}

#[test]
fn it_follows_an_end_a_reader_sets() {
    let mut doc = load(
        r#"<mathInput name="b" prefill="2"/><graph><curve name="c" parMin="0" parMax="$b">x^2</curve><point name="P" x="1" y="5"><constrainTo>$c</constrainTo></point></graph><p name="p">$P</p>"#,
    )
    .unwrap();
    move_point(&mut doc, "P", 2.5, 1.0);
    assert_eq!(text(&doc, "p"), "(2, 4)");
    set(&mut doc, "b", "value", 1.0);
    assert_eq!(text(&doc, "p"), "(1, 1)");
    set(&mut doc, "b", "value", 3.0);
    assert_eq!(text(&doc, "p"), "(2, 4)");
}
