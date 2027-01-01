//! A `<collect>` whose `from` is two references is an error at `from`,
//! not at the whole collect (DIAGNOSTICS-2.8, #5519).

use cells_core::testing::test_utils::load;
mod common;

#[test]
fn a_from_of_two_references_is_an_error_at_it() {
    let doc = load(
        r#"<section name="v"><p>a</p></section><section name="w"><p>b</p></section><setup><collect name="c" from="$v $w" componentType="p"/></setup><p name="end">end</p>"#,
    )
    .unwrap();
    let bad: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.code == "cells-bad-collect")
        .collect();
    assert_eq!(bad.len(), 1);
    assert_eq!(bad[0].attribute.as_deref(), Some("from"));
    assert_eq!(common::text(&doc, "end"), "end");
}
