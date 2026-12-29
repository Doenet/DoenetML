//! A cell where a math or a number reads it is its math (tabular.md,
//! #4034).

use cells_core::testing::test_utils::load;

fn shown(doenet: &str, name: &str) -> String {
    let doc = load(doenet).unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{doenet}: {errors:?}");
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn a_cell_in_a_math_or_a_number_is_its_math() {
    let doc = r#"<tabular><row><cell name="c">7</cell><cell name="d">x</cell></row></tabular>
    <p name="p"><math>$c+1</math> <number>$c+1</number> <math>$d^2</math></p>"#;
    assert_eq!(shown(doc, "p"), "7 + 1 8 x²");
}
