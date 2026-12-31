//! A point whose attraction's threshold reads the point's coordinate in
//! two ways can still be dragged: the threshold says only when the
//! attraction acts, and the drag writes the coordinate (point.drag,
//! INTERACTION-1.2, #5221).

use cells_core::testing::test_utils::load;
mod common;
use common::{move_point, text};

fn drag_sets_h(threshold: &str) {
    let src = format!(
        r#"<number name="h">5</number>{threshold}<graph><point name="q">(2, $h)<attractTo threshold="$t"><point>(2, 3)</point></attractTo></point></graph><p name="p">$h</p>"#
    );
    let mut doc = load(&src).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code != "cells-request-reaches-its-source-twice"),
        "{:?}",
        doc.diagnostics()
    );
    move_point(&mut doc, "q", 2.0, 1.0);
    assert_eq!(text(&doc, "p"), "1");
    // Near the target, it is attracted to it.
    move_point(&mut doc, "q", 2.0, 3.05);
    assert_eq!(text(&doc, "p"), "3");
}

#[test]
fn a_threshold_reading_the_coordinate_twice() {
    drag_sets_h(r#"<number name="t">0.1*max($h, 1/$h)</number>"#);
}

#[test]
fn a_threshold_a_conditional_decides_from_the_coordinate() {
    drag_sets_h(
        r#"<number name="d">abs($h - 3)</number><number name="t"><conditionalContent><case condition="$d > 0.01 and $d < 0.5">0</case><else>0.1</else></conditionalContent></number>"#,
    );
}
