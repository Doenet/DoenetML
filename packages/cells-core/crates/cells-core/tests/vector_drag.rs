//! A drag of one end of a vector holds the other where it is
//! (`vector.drag`), whatever its number of coordinates (#4851): in the
//! plane the reader's point group holds it; in one or three dimensions its
//! type's drag rule writes the other end with it, unless the end may not
//! be dragged alone.

mod common;

use cells_core::Request;
use cells_core::components::Asked;
use cells_core::testing::test_utils::load;
use common::*;

fn drag(doc: &mut cells_core::Document, name: &str, prop: &str, value: Vec<f64>) {
    let c = doc.resolve_path(name).unwrap();
    let asked = vec![Asked {
        prop: prop.to_string(),
        index: None,
        value,
    }];
    let written = doc.drag_rule(c, &asked).unwrap_or(asked);
    let mut reqs = Vec::new();
    for a in written {
        let cells = doc.prop_cells(c, &a.prop).unwrap();
        for (k, v) in cells.into_iter().zip(a.value) {
            reqs.push(Request { cell: k, value: v });
        }
    }
    doc.request(&reqs);
}

#[test]
fn a_drag_of_one_end_holds_the_other_in_one_and_three_dimensions() {
    for (src, tail, head) in [
        (r#"<vector name="v">7</vector>"#, vec![1.0], vec![4.0]),
        (
            r#"<vector name="v" displacement="3"/>"#,
            vec![1.0],
            vec![4.0],
        ),
        (
            r#"<vector name="v">(7,0,1)</vector>"#,
            vec![1.0, 2.0, 0.0],
            vec![4.0, 6.0, 1.0],
        ),
    ] {
        let mut doc = load(&format!(
            r#"<graph>{src}</graph><p name="p">$v.tail|$v.head</p>"#
        ))
        .unwrap();
        let before = text(&doc, "p");
        let head_before = before.split('|').nth(1).unwrap().to_string();
        drag(&mut doc, "v", "tail", tail.clone());
        let after = text(&doc, "p");
        assert_eq!(
            after.split('|').nth(1).unwrap(),
            head_before,
            "{src}: {before} -> {after}"
        );
        let tail_after = after.split('|').next().unwrap().to_string();
        drag(&mut doc, "v", "head", head.clone());
        let last = text(&doc, "p");
        assert_eq!(
            last.split('|').next().unwrap(),
            tail_after,
            "{src}: {after} -> {last}"
        );
    }
}

#[test]
fn an_end_that_may_not_be_dragged_alone_is_not_carried_by_the_rule() {
    let doc = load(
        r#"<graph><vector name="v" tailDraggable="false">7</vector></graph><p name="p">$v.tail|$v.head</p>"#,
    )
    .unwrap();
    let c = doc.resolve_path("v").unwrap();
    let asked = vec![Asked {
        prop: "tail".to_string(),
        index: None,
        value: vec![1.0],
    }];
    assert_eq!(doc.drag_rule(c, &asked), None);
}

/// A drag of one end in a graph writes no third coordinate, so one that is
/// a symbol, or has an exact form, stays math in both ends (#5322, #5326).
#[test]
fn a_drag_keeps_symbols_in_the_third_coordinate() {
    let mut doc = load(
        r#"<graph><vector name="u" tail="(0,0,a)" head="(1,2,pi)"/><vector name="w" head="(1,2,pi)" displacement="(1,1,a)"/></graph>
        <p name="p">$u.tail $u.head | $w.tail $w.head</p>"#,
    )
    .unwrap();
    drag(&mut doc, "u", "tail", vec![1.0, 1.0]);
    drag(&mut doc, "w", "head", vec![5.0, 6.0]);
    assert_eq!(
        text(&doc, "p"),
        "(1, 1, a) (1, 2, π) | (0, 1, -a + π) (5, 6, π)"
    );
    drag(&mut doc, "u", "head", vec![7.0, 8.0]);
    drag(&mut doc, "w", "tail", vec![2.0, 2.0]);
    assert_eq!(
        text(&doc, "p"),
        "(1, 1, a) (7, 8, π) | (2, 2, -a + π) (5, 6, π)"
    );
}

/// A vector or a point made from a math's `vector` is the math's entries,
/// however the math is written, and a drag writes them (#3444).
#[test]
fn a_drag_of_a_vector_made_from_a_maths_vector_moves_the_math() {
    let mut doc = load(
        r#"<setup><math name="c" format="latex">\begin{pmatrix}5\\6\end{pmatrix}</math><math name="w">(3,4)</math></setup>
           <graph><vector name="d" extend="$c.vector"/><vector name="e">$w.vector</vector><point name="k" extend="$w.vector"/></graph>
           <p name="p">$d $e $k $c.vector $w</p>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code.starts_with("doenet-a"))
    );
    assert_eq!(text(&doc, "p"), "(5, 6) (3, 4) (3, 4) (5, 6) (3, 4)");
    drag(&mut doc, "d", "head", vec![7.0, 8.0]);
    drag(&mut doc, "e", "head", vec![1.0, 9.0]);
    assert_eq!(text(&doc, "p"), "(7, 8) (1, 9) (1, 9) (7, 8) (1, 9)");
}

/// A drag of a point whose coordinates are entries of one math, each read
/// by its own reference to the math as a vector or a matrix, writes both
/// (#3444).
#[test]
fn a_drag_writes_every_entry_of_a_math_read_as_a_vector_or_a_matrix() {
    for (x, y) in [
        ("$c.vector[1]", "$c.vector[2]"),
        ("$c.matrix[1][1]", "$c.matrix[1][2]"),
        ("$c.x", "$c.matrix[1][2]"),
        ("$c.list[1]", "$c.list[2]"),
    ] {
        let mut doc = load(&format!(
            r#"<math name="c">(5,6)^T</math><point name="k" x="{x}" y="{y}"/><p name="p">$c.x $c.y</p>"#
        ))
        .unwrap();
        drag(&mut doc, "k", "xs", vec![7.0, 8.0]);
        assert_eq!(text(&doc, "p"), "7 8", "{x} {y}");
    }
}
