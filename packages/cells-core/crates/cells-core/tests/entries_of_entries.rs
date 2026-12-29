//! Entries of entries: what is written to them lands, and a coordinate's
//! name after an entry is that entry's (#4548, #4549, #4378, #4431).
#![allow(
    clippy::unwrap_used,
    reason = "a test of documents it writes itself: a missing name is the failure"
)]

use cells_core::testing::test_utils::load;
use cells_core::{Document, Request};

fn shown(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

fn drag(doc: &mut Document, name: &str, to: [f64; 2]) {
    let ask = |prop, value| Request {
        cell: doc.cell(name, prop).unwrap(),
        value,
    };
    let asked = [ask("x", to[0]), ask("y", to[1])];
    assert_eq!(doc.request(&asked).dropped, []);
}

#[test]
fn a_drag_writes_both_entries_however_deep() {
    let mut doc = load(
        r#"<math name="t">(((1,2),3),4)</math><list name="b" type="math">(1,2) 3</list>
           <graph><point name="P">($t[1][1][1], $t[1][1][2])</point>
           <point name="R">($b[1].x, $b[1][2])</point></graph><p name="p">$t|$b</p>"#,
    )
    .unwrap();
    drag(&mut doc, "P", [5.0, 6.0]);
    drag(&mut doc, "R", [7.0, 8.0]);
    assert_eq!(shown(&doc, "p"), "(((5, 6), 3), 4)|(7, 8), 3");
}

#[test]
fn an_entry_of_a_matrix_input_goes_to_its_box() {
    let mut doc = load(
        r#"<matrixInput name="mi" format="latex" prefill="\begin{matrix}1 & 2\\3 & 4\end{matrix}"/>
           <mathInput name="w" bindValueTo="$mi[2][1]"/><p name="p">$mi</p>"#,
    )
    .unwrap();
    let value = doc
        .parse_math_for(doc.resolve_path("w").unwrap(), "9")
        .unwrap();
    let cell = doc.cell("w", "expr").unwrap();
    assert_eq!(doc.request(&[Request { cell, value }]).dropped, []);
    assert_eq!(shown(&doc, "p"), "[[1, 2], [9, 4]]");
}
