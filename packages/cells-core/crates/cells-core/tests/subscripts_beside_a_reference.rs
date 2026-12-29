//! A subscripted symbol in a math with a reference (`x_1 + $k`), and a
//! reference in a subscript or the power of a subscripted symbol (`x_$k`,
//! `x_1^$k`), as the current core reads them.

use cells_core::testing::test_utils::{load, load_unpruned};

mod common;
use common::{text, type_into};

/// `content` in a paragraph beside a math input `k` of 2, loaded pruned and
/// not: what it shows at 2, then with `typed` in the input, with no
/// diagnostic.
fn shows(content: &str, at_two: &str, typed: &str, after: &str) {
    let source = format!(r#"<mathInput name="k" prefill="2"/><p name="z">{content}</p>"#);
    for doc in [load(&source), load_unpruned(&source)] {
        let mut doc = doc.unwrap();
        let codes: Vec<_> = doc
            .diagnostics()
            .iter()
            .map(|d| d.code.to_string())
            .collect();
        assert!(
            !codes.iter().any(|c| c.starts_with("cells-")),
            "{content}: {codes:?}"
        );
        assert_eq!(text(&doc, "z"), at_two, "{content}");
        type_into(&mut doc, "k", typed);
        assert_eq!(text(&doc, "z"), after, "{content} with {typed}");
    }
}

#[test]
fn a_subscripted_symbol_beside_a_reference() {
    shows("<math>x_1+$k</math>", "x₁ + 2", "a", "x₁ + a");
    shows("<math>x_1^$k</math>", "x₁²", "n", "x₁^n");
    shows("<math simplify>x_1$k+x_1</math>", "3 x₁", "4", "5 x₁");
    shows("<boolean>x_1+$k = 2+x_1</boolean>", "true", "3", "false");
}

#[test]
fn a_reference_in_a_subscript() {
    shows("<math>x_$k</math>", "x₂", "n", "x_n");
    shows("<math>a_($k)+b</math>", "a₂ + b", "3", "a₃ + b");
    shows("<math>y_$k^2</math>", "y₂²", "3", "y₃²");
    shows(r#"<math format="latex">x_{$k}</math>"#, "x₂", "5", "x₅");
    shows(
        r#"<list type="math">x_$k, y_1^$k</list>"#,
        "x₂, y₁²",
        "5",
        "x₅, y₁⁵",
    );
    shows("<sum>x_$k 3</sum>", "x₂ + 3", "4", "x₄ + 3");
}

#[test]
fn a_function_of_a_subscripted_variable() {
    let formula = r#"<setup><function name="f" variables="x_1">x_1^$k</function></setup>"#;
    shows(
        &format!(r#"{formula}$$f(3) <evaluate function="$f" input="4"/>"#),
        "9 16",
        "3",
        "27 64",
    );
}
