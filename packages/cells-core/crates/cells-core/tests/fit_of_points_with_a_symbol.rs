//! A best-fit line leaves out a point with a coordinate that is a symbol or
//! a blank, with a warning at `data` however the point is given
//! (bestFitLine.not-points, #5463).

mod common;

use cells_core::testing::test_utils::load;
use common::text;

/// How many warnings that it leaves one out a fit to `data` has, beside
/// `rest`, and its equation.
fn fit(rest: &str, data: &str) -> (usize, String) {
    let doc = load(&format!(
        r#"{rest}<graph><bestFitLine name="l" data="{data}"/></graph><p name="p">$l.equation</p>"#
    ))
    .unwrap();
    let told = (doc.diagnostics().iter())
        .filter(|d| d.code == "cells-data-point-left-out")
        .inspect(|d| assert_eq!(d.attribute.as_deref(), Some("data")))
        .count();
    (told, text(&doc, "p"))
}

const COLLECT: &str = r#"<setup><collect name="ps" componentType="point" from="$g"/></setup>"#;

#[test]
fn one_left_out_is_told() {
    for symbol in ["(a,5)", "(,5)", "(7+f,3)"] {
        let points = format!(
            r#"<graph name="g"><point name="A">(1,2)</point><point name="B">(3,6)</point><point name="C">{symbol}</point></graph>"#
        );
        for data in ["$ps", "$A $B $C"] {
            let (told, line) = fit(&format!("{COLLECT}{points}"), data);
            assert_eq!((told, &*line), (1, "y = 2 x"), "{symbol} {data}");
        }
    }
}

#[test]
fn one_that_is_a_number_or_may_become_one_is_not() {
    for point in [
        r#"<point name="C">(5,10)</point>"#,
        r#"<point name="C">(pi,2pi)</point>"#,
        r#"<point name="C">(5,10,c)</point>"#,
        r#"<point name="C">(5,a)</point><mathInput bindValueTo="$C.y"><label>y</label></mathInput>"#,
        r#"<point name="C">(5,a)</point><updateValue target="$C.y" newValue="10"><label>go</label></updateValue>"#,
    ] {
        let points = format!(
            r#"<section name="g"><graph><point>(1,2)</point><point>(3,6)</point></graph>{point}</section>"#
        );
        assert_eq!(fit(&format!("{COLLECT}{points}"), "$ps").0, 0, "{point}");
    }
}
