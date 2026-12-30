//! A best-fit line leaves out a point that is there with a coordinate that
//! is no number, a symbol or a blank (`(a, 5)`, `(, 4)`), with a warning at
//! `data` where it is written there; a point that isn't there blanks the
//! line (bestFitLine.not-points, #5463).

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn p(doc: &Document) -> String {
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

fn left_out(doc: &Document) -> usize {
    doc.diagnostics()
        .iter()
        .filter(|d| d.code == "cells-data-point-left-out")
        .count()
}

#[test]
fn points_written_with_a_symbol_or_a_blank_are_left_out_with_a_warning() {
    let doc = load(
        r#"<graph><bestFitLine name="l" data="(1,2) (a,5) (3,6) (,4)"/><bestFitLine name="m" data="(a,b) (,1)"/></graph>
    <p name="p">$l.equation | $m.equation</p>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "y = 2 x | ＿");
    assert_eq!(left_out(&doc), 2);
}

#[test]
fn numbers_named_pi_and_e_are_no_symbols() {
    let doc =
        load(r#"<graph><bestFitLine name="l" data="(pi,2) (e,5) (3,6)"/></graph><p name="p">$l.equation</p>"#)
            .unwrap();
    assert_eq!(left_out(&doc), 0);
}

#[test]
fn a_blank_coordinate_of_a_collected_point_is_left_out() {
    let doc = load(
        r#"<setup><collect name="ps" componentType="point" from="$g"/></setup>
    <graph name="g"><point name="A">(a,b)</point><point name="B">(1,2)</point><point name="C">(c,2)</point><point name="D">(1,6)</point><point name="E">(1,d)</point><point name="F">(7,3)</point><point name="H">(7+f,3+g)</point><point name="J">(7,-1)</point><point name="K">(,-1)</point><bestFitLine name="l" data="$ps"/></graph>
    <p name="p">$l.equation</p>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "y = -0.5 x + 4.5");
}

#[test]
fn a_coordinate_a_reader_clears_leaves_the_point_out() {
    let mut doc = load(
        r#"<mathInput name="i" prefill="4"/>
    <graph><point name="A">(1,2)</point><point name="B">(3,6)</point><point name="C">(5,$i)</point><bestFitLine name="l" data="$A $B $C"/></graph>
    <p name="p">$l.equation</p>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "y = 0.5 x + 2.5");
    let i = doc.resolve_path("i").unwrap();
    let h = doc.parse_math("").unwrap();
    doc.act(i, "updateImmediateValue", &[h]);
    doc.act(i, "updateValue", &[]);
    assert_eq!(p(&doc), "y = 2 x");
}

#[test]
fn a_number_in_data_is_an_error_not_a_point_left_out() {
    let doc = load(
        r#"<graph><bestFitLine name="l" data="1 2 3"/><bestFitLine name="m" data="(1,2) 3"/></graph><p name="p">$l.equation | $m.equation</p>"#,
    )
    .unwrap();
    assert_eq!(p(&doc), "＿ | ＿");
    assert_eq!(left_out(&doc), 0);
}
