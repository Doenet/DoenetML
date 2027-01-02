//! What is written in a curve and does nothing there is a warning at it
//! (#5305, #4967).

use cells_core::testing::test_utils::load;

/// The codes the curves `xml` in a graph load with, accessibility's left out.
fn codes(xml: &str) -> Vec<&'static str> {
    let doc = load(&format!(
        r#"<setup><function name="f">x^2</function><label name="l">L</label></setup><graph decorative>{xml}</graph>"#
    ))
    .unwrap();
    (doc.diagnostics().iter())
        .map(|d| d.code)
        .filter(|c| !c.starts_with("doenet-a"))
        .collect()
}

const IGNORED: &str = "cells-curve-content-ignored";

#[test]
fn a_function_or_a_formula_beside_through_is_a_warning() {
    for content in [
        "<function>x^2</function>",
        "x^2",
        "$f",
        "(x, x^2)",
        "<piecewiseFunction><function>x</function></piecewiseFunction>",
    ] {
        let curve = format!(r#"<curve through="(1,2) (3,4)">{content}</curve>"#);
        assert_eq!(codes(&curve), [IGNORED], "{content}");
    }
}

#[test]
fn controls_without_through_are_a_warning() {
    let curve = "<curve>x^2<bezierControls>(1,1)</bezierControls></curve>";
    assert_eq!(codes(curve), [IGNORED]);
}

#[test]
fn what_a_curve_uses_is_none() {
    for curves in [
        r#"<curve through="(1,2) (3,4)"><label>a</label><bezierControls>(1,1)</bezierControls></curve>"#,
        r#"<curve through="(1,2) (3,4)">$l</curve>"#,
        r#"<curve><function>x^2</function><label>a</label></curve>"#,
        // The source's function is in use in the source.
        r#"<curve name="c">x^2</curve><curve copy="$c" through="(1,2) (3,4)"/>"#,
    ] {
        assert!(codes(curves).is_empty(), "{curves}: {:?}", codes(curves));
    }
}

#[test]
fn each_point_among_the_controls_is_a_warning() {
    let curve = r#"<curve through="(0,0) (2,2)"><bezierControls><point>(1,2)</point><math>(7,8)</math><point>(1,3)</point></bezierControls></curve>"#;
    assert_eq!(codes(curve), ["doenet-w0107", "doenet-w0107"]);
}
