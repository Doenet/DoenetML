//! A collect copied from a collect in error reports nothing of its own:
//! the error is reported once, at its cause (DIAGNOSTICS-2.4, #5012).

use cells_core::testing::test_utils::load;

#[test]
fn a_collect_copied_from_one_in_error_reports_nothing_more() {
    let doc = load(
        r#"<setup><boolean name="b">true</boolean></setup><p name="o"><collect name="bad" copy="$b"/></p><p name="p"><collect copy="$bad"/></p>"#,
    )
    .unwrap();
    let errors: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.code == "cells-bad-collect")
        .map(|d| d.message.clone())
        .collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(errors[0].contains("`$b`"), "{errors:?}");
}
