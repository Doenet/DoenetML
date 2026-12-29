//! line.drag / circle.drag (#4168): points a reader can drag to where a
//! `<line>` or a `<circle>` isn't made are an info at `through` at load:
//! a line's two points at one place, or both held to a grid; a circle's
//! three in one line. Points only free drags could bring there have none.

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

const UNMAKES: &str = "cells-reader-unmakes-shape";

fn infos(src: &str) -> usize {
    load(src)
        .unwrap()
        .diagnostics()
        .iter()
        .filter(|d| d.kind == DiagnosticKind::Info && d.code == UNMAKES)
        .count()
}

#[test]
fn a_line_whose_points_a_reader_can_put_at_one_place_has_an_info() {
    let line = |a: &str, b: &str| {
        format!(
            r#"<graph><point name="A">{a}</point><point name="B">{b}</point><line through="$A $B"/></graph>"#
        )
    };
    assert_eq!(infos(&line("(1,2)", "(1,2)")), 1);
    assert_eq!(
        infos(&line("(1,2)<constrainToGrid/>", "(3,4)<constrainToGrid/>")),
        1
    );
    assert_eq!(infos(&line("(1,2)", "(3,4)")), 0);
    assert_eq!(infos(&line("(1,2)<constrainToGrid/>", "(3,4)")), 0);
    // Points no reader moves.
    assert_eq!(
        infos(
            r#"<graph><point name="A" fixed>(1,2)</point><point name="B" fixed>(1,2)</point><line through="$A $B"/></graph>"#
        ),
        0
    );
}

#[test]
fn a_circle_whose_points_are_in_a_line_at_load_has_an_info() {
    let circle = |c: &str| {
        format!(
            r#"<graph><point name="A">(0,0)</point><point name="B">(1,1)</point><point name="C">{c}</point><circle name="c" through="$A $B $C"/></graph><p name="p">$c.area</p>"#
        )
    };
    assert_eq!(infos(&circle("(2,2)")), 1);
    assert_eq!(infos(&circle("(0,2)")), 0);
}

