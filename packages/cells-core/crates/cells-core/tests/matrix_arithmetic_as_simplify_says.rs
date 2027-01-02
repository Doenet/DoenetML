//! What `simplify` and `expand` work out of matrices, tuples and vectors
//! (math.simplify, math.expand, #4327).

mod common;

use cells_core::testing::test_utils::load;
use common::text;

fn shows(attr: &str, cases: &[(&str, &str)]) {
    for (math, want) in cases {
        let doc = load(&format!(
            r#"<setup><math name="B" format="latex">\begin{{bmatrix}}1 & 2\\3 & 4\end{{bmatrix}}</math><math name="c" format="latex">\begin{{bmatrix}}5\\6\end{{bmatrix}}</math></setup><p name="p"><math {attr}>{math}</math></p>"#
        ))
        .unwrap();
        assert_eq!(text(&doc, "p"), *want, "{attr} {math}");
    }
}

#[test]
fn a_full_simplify_multiplies_a_matrix_and_what_is_beside_it() {
    shows(
        "simplify",
        &[
            ("$B(5,6)", "(17, 39)"),
            ("⟨5,6⟩$B", "⟨23, 34⟩"),
            ("x$B(5,6)+(1,2)", "(17 x + 1, 39 x + 2)"),
            ("$B$B(5,6)", "(95, 207)"),
            ("$B(5,6,7)", "[[1, 2], [3, 4]] (5, 6, 7)"),
        ],
    );
}

#[test]
fn numbers_alone_leave_them_in_the_order_written() {
    shows(
        r#"simplify="numbers""#,
        &[
            ("$B/2", "[[1, 2], [3, 4]]/2"),
            ("$B+$B", "[[1, 2], [3, 4]] + [[1, 2], [3, 4]]"),
            ("$B^2", "[[1, 2], [3, 4]]²"),
            ("$B$c", "[[1, 2], [3, 4]] [[5], [6]]"),
            ("$c$B", "[[5], [6]] [[1, 2], [3, 4]]"),
            ("$B(5,6)", "[[1, 2], [3, 4]] (5, 6)"),
            ("⟨5,6⟩$B", "⟨5, 6⟩ [[1, 2], [3, 4]]"),
            ("2*3$B", "6 [[1, 2], [3, 4]]"),
        ],
    );
}

#[test]
fn expand_divides_a_tuple_as_it_divides_a_matrix() {
    shows(
        "expand",
        &[
            ("(5,6)/2", "(5/2, 3)"),
            ("⟨5,6⟩/2", "⟨5/2, 3⟩"),
            ("$B/2", "[[1/2, 1], [3/2, 2]]"),
        ],
    );
}
