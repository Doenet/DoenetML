//! The positions an `<indexOf>` or a `<searchSorted>` of a list target
//! gives are shown separated by commas unless `displayWithCommas` (or
//! `asList`, as it was written before) is false (LISTS-1.1).

use cells_core::testing::test_utils::load;

fn shown(doenet: &str) -> String {
    let doc = load(&format!(
        r#"<list type="number" name="l">10 20 30</list><p name="p">{doenet}</p>"#
    ))
    .unwrap();
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.message.clone())
        .collect();
    assert!(errors.is_empty(), "{doenet}: {errors:?}");
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

#[test]
fn positions_are_shown_with_commas_unless_written_otherwise() {
    assert_eq!(shown(r#"<indexOf target="20 30">$l</indexOf>"#), "2, 3");
    assert_eq!(
        shown(r#"<indexOf target="20 30" displayWithCommas="false">$l</indexOf>"#),
        "23"
    );
    assert_eq!(
        shown(r#"<indexOf target="20 30" asList="false">$l</indexOf>"#),
        "23"
    );
    assert_eq!(
        shown(r#"<searchSorted target="15 25" asList="false">$l</searchSorted>"#),
        "23"
    );
    // One target is one number, whatever is written.
    assert_eq!(
        shown(r#"<indexOf target="20" asList="false">$l</indexOf>"#),
        "2"
    );
}
