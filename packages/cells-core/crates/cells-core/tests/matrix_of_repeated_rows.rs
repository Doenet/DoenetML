//! A repeat of rows in a matrix makes its rows, each the matrix's row,
//! read with its own `splitSymbols` (PLACEMENT, ADR 0055, #5093).

use cells_core::testing::test_utils::load;

fn shown(doc: &str) -> String {
    let doc = load(doc).unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn a_repeat_of_rows_makes_the_matrix_rows() {
    assert_eq!(
        shown(
            r#"<p name="p"><matrix><repeat for="1 2" valueName="v"><row splitSymbols="false">$v xy</row></repeat></matrix></p>"#
        ),
        "[[1, xy], [2, xy]]"
    );
}

#[test]
fn rows_written_and_repeated_together() {
    assert_eq!(
        shown(
            r#"<p name="p"><matrix><row>0 0</row><repeat for="1 2" valueName="v"><row>$v $v</row></repeat></matrix></p>"#
        ),
        "[[0, 0], [1, 1], [2, 2]]"
    );
}
