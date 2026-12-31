//! A sort of an empty list of content holds nothing to compare, and
//! sorts nothing (LISTS-2.5, #4698).

use cells_core::testing::test_utils::load;

#[test]
fn a_sort_of_an_empty_list_of_content_is_empty() {
    let doc = load(
        r#"<list name="ec" type="content"/><div><sort name="s2" sortByProp="text">$ec</sort></div><p name="p">$s2.numItems</p>"#,
    )
    .unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "0");
}
