//! A `<searchSorted>` or an `<indexOf>` with several targets and no items
//! written gives 0 for each, with a warning at it, as with one target
//! (searchSorted.nothing-to-search, #5773).

use cells_core::testing::test_utils::load;

#[test]
fn several_targets_and_no_items_is_a_warning_at_each() {
    let doc = load(r#"<p name="p"><searchSorted target="1 2 3"/> <indexOf target="1 2 3"/></p>"#)
        .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "0, 0, 0 0, 0, 0"
    );
    let found: Vec<_> = (doc.diagnostics().iter())
        .map(|d| (d.code.to_string(), d.message.clone()))
        .collect();
    assert_eq!(
        found,
        [
            (
                "doenet-w0268".to_string(),
                "`<searchSorted>` has no items to compute from.".to_string()
            ),
            (
                "doenet-w0268".to_string(),
                "`<indexOf>` has no items to compute from.".to_string()
            ),
        ]
    );
}

#[test]
fn items_written_are_no_warning() {
    let doc = load(r#"<p name="p"><searchSorted target="1 2">5</searchSorted></p>"#).unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "1, 1");
    assert!(doc.diagnostics().is_empty());
}
