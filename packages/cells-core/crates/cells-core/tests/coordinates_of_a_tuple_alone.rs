//! `.x`, `.y` and `.z` are the coordinates of a tuple or a vector: a scalar,
//! a matrix, a set and an array have none (LISTS-1.3, #3241).

use cells_core::testing::test_utils::{load, load_unpruned};
mod common;
use common::{text, type_into};

#[test]
fn a_value_an_input_gives_has_coordinates_while_it_is_a_tuple() {
    let src = r#"<mathInput name="i" prefill="x+1"/><math name="m">$i</math><p name="z">$i.x|$m.x|$i.y|$m.y|$m[1]</p>"#;
    for mut doc in [load(src).unwrap(), load_unpruned(src).unwrap()] {
        assert_eq!(text(&doc, "z"), "＿|＿|＿|＿|＿");
        type_into(&mut doc, "i", "(3,4)");
        assert_eq!(text(&doc, "z"), "3|3|4|4|3");
        type_into(&mut doc, "i", "{3,4}");
        assert_eq!(text(&doc, "z"), "＿|＿|＿|＿|＿");
    }
}

#[test]
fn a_matrix_has_rows_and_no_coordinates() {
    let src = r#"<mathInput name="i" prefillLatex="\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}"/><math name="m">$i</math><p name="z">$i[1]|$m[1]|$i.x|$m.x|$i.y|$m.y</p>"#;
    let doc = load(src).unwrap();
    assert_eq!(text(&doc, "z"), "(1, 2)|(1, 2)|＿|＿|＿|＿");
}

#[test]
fn one_written_with_no_coordinates_is_an_error_at_the_reference() {
    for math in [
        r#"<math name="m" format="latex">\begin{bmatrix}1 & 2\\3 & 4\end{bmatrix}</math>"#,
        r#"<math name="m">[1,2]</math>"#,
        r#"<math name="m">x+1</math>"#,
    ] {
        let doc = load(&format!(r#"{math}<p name="z">$m.x</p>"#)).unwrap();
        assert!(
            doc.diagnostics().iter().any(|d| d.code == "doenet-e0106"),
            "{math}"
        );
    }
}
