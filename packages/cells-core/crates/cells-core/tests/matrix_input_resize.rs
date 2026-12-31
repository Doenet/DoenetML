//! A matrix input resized by a value (#5249): a matrix of another size
//! written whole to it, by an `<updateValue>` or a math input bound to it,
//! resizes the grid and fills it (a tuple a column), unless its size
//! controls aren't shown; and a row a resize adds to one bound to a math
//! holds its `defaultEntry`.
//!
//! Why it earns CI time: the resize takes a rebuild between the size and
//! the boxes, the one write the document asks again after a rebuild; a
//! regression leaves the boxes blank or resizes an input meant to keep
//! its size.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::*;

fn type_latex(doc: &mut Document, name: &str, s: &str) {
    let c = doc.resolve_path(name).unwrap();
    let h = doc.parse_math_latex_for(c, s).unwrap();
    doc.act(c, "updateImmediateValue", &[h]);
    doc.act(c, "updateValue", &[]);
}

fn click(doc: &mut Document, name: &str) {
    let c = doc.resolve_path(name).unwrap();
    doc.act(c, "updateValue", &[]);
}

#[test]
fn a_matrix_of_another_size_resizes_a_matrix_input() {
    let mut doc = load(
        r#"<matrixInput name="m" prefill="1"/><updateValue name="u" target="$m" newValue="(9,8,7)"/><p name="p">$m.numRows $m.numColumns</p><p name="q">$m</p>
        <matrixInput name="n" prefill="(1,2)"/><mathInput name="mi" bindValueTo="$n"/><p name="r">$n.numRows $n.numColumns</p><p name="s">$n</p>"#,
    )
    .unwrap();
    click(&mut doc, "u");
    assert_eq!(text(&doc, "p"), "3 1");
    assert_eq!(text(&doc, "q"), "[[9], [8], [7]]");
    type_latex(&mut doc, "mi", r"\begin{bmatrix}3 & 4 & 5\end{bmatrix}");
    assert_eq!(text(&doc, "r"), "1 3");
    assert_eq!(text(&doc, "s"), "[[3, 4, 5]]");
}

#[test]
fn without_size_controls_a_matrix_of_another_size_is_refused() {
    let mut doc = load(
        r#"<matrixInput name="m" prefill="(1,2)" showSizeControls="false"/><updateValue name="u" target="$m" newValue="(9,9,9)"/>
        <mathInput name="mi" bindValueTo="$m"/><p name="p">$m.numRows $m.numColumns</p><p name="q">$m</p>"#,
    )
    .unwrap();
    type_latex(&mut doc, "mi", r"\begin{bmatrix}3 & 4 & 5\end{bmatrix}");
    click(&mut doc, "u");
    assert_eq!(text(&doc, "p"), "2 1");
    assert_eq!(text(&doc, "q"), "[[1], [2]]");
    // One of its size is taken.
    type_latex(&mut doc, "mi", "(7,8)");
    assert_eq!(text(&doc, "q"), "[[7], [8]]");
}

#[test]
fn a_row_added_to_one_bound_to_a_math_holds_default_entry() {
    let mut doc = load(
        r#"<mathInput name="y" prefill="(a,b)"/><matrixInput name="m" bindValueTo="$y" defaultEntry="0"/><updateValue name="u" target="$m.numRows" newValue="3"/><p name="p">$y</p>
        <mathInput name="y2" prefill="(a,b)"/><matrixInput name="m2" bindValueTo="$y2"/><updateValue name="u2" target="$m2.numRows" newValue="3"/><p name="p2">$y2</p>"#,
    )
    .unwrap();
    click(&mut doc, "u");
    click(&mut doc, "u2");
    assert_eq!(text(&doc, "p"), "(a, b, 0)");
    assert_eq!(text(&doc, "p2"), "(a, b, ＿)");
}
