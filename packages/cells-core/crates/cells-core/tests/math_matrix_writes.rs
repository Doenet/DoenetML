//! A write to a math's `matrix`, `rows` or `columns`, a row or an entry of
//! one, lands in the math, its shape kept (#2987).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

fn after(math: &str, bound: &str, typed: &str) -> String {
    let src = format!(
        r#"<setup>{math}</setup><mathInput name="i" bindValueTo="{bound}"/><p name="t">$w</p>"#
    );
    let mut doc = load(&src).unwrap();
    let input = doc.resolve_path("i").unwrap();
    let typed = doc.parse_math_latex_for(input, typed).unwrap();
    doc.request(&[req(&doc, "i", "expr", typed)]);
    text(&doc, "t")
}

const M: &str = r#"<math name="w" format="latex">\begin{bmatrix}1&2\\3&4\end{bmatrix}</math>"#;
const V: &str = r#"<math name="w">(a,b)</math>"#;

#[test]
fn an_entry_a_row_a_column_and_the_whole_are_written() {
    assert_eq!(after(M, "$w.matrix[1][2]", "9"), "[[1, 9], [3, 4]]");
    assert_eq!(
        after(M, "$w.matrix[2]", r"\begin{bmatrix}7&8\end{bmatrix}"),
        "[[1, 2], [7, 8]]"
    );
    assert_eq!(after(M, "$w.columns[2]", "(7,8)"), "[[1, 7], [3, 8]]");
    assert_eq!(
        after(M, "$w.matrix", r"\begin{bmatrix}9&8\\7&6\end{bmatrix}"),
        "[[9, 8], [7, 6]]"
    );
}

#[test]
fn a_vector_stays_a_vector() {
    assert_eq!(after(V, "$w.matrix[2][1]", "c"), "(a, c)");
}

#[test]
fn another_size_is_refused() {
    assert_eq!(
        after(M, "$w.matrix", r"\begin{bmatrix}9&8\end{bmatrix}"),
        "[[1, 2], [3, 4]]"
    );
    assert_eq!(after(M, "$w.matrix[2]", "(1,2,3)"), "[[1, 2], [3, 4]]");
}
