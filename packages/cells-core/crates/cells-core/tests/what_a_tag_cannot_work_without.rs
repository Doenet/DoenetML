//! A `<lorem>` told no count and `<paginatorControls>` naming no paginator
//! are errors at them, boxed (DIAGNOSTICS-2.1); controls naming something
//! else are an error at `paginator` (DIAGNOSTICS-2.8, #5557).

use cells_core::testing::test_utils::load;

fn errors(src: &str) -> Vec<String> {
    let doc = load(src).unwrap();
    doc.diagnostics()
        .iter()
        .filter(|d| format!("{:?}", d.kind) == "Error")
        .map(|d| d.code.to_string())
        .collect()
}

#[test]
fn each_is_an_error() {
    assert_eq!(errors("<p>[<lorem/>]</p>"), ["cells-missing-attribute"]);
    assert_eq!(errors("<paginatorControls/>"), ["cells-missing-attribute"]);
    assert_eq!(
        errors(
            r#"<section name="s"><title>T</title><p>c</p></section><paginatorControls paginator="$s"/>"#
        ),
        ["cells-bad-attribute-value"]
    );
}

#[test]
fn and_written_they_are_none() {
    assert!(errors(r#"<p><lorem generateWords="2"/></p><lorem name="l" generateSentences="1"/><lorem extend="$l"/>"#).is_empty());
    assert!(
        errors(r#"<paginator name="p"><p>a</p></paginator><paginatorControls paginator="$p"/>"#)
            .is_empty()
    );
}
