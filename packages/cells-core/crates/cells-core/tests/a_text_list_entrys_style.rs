//! An entry of a list of texts has the list's `styleNumber`, as it has the
//! list's `hide`: it is no component with one of its own.

use cells_core::testing::test_utils::load;

#[test]
fn is_the_lists() {
    let doc = load(
        r#"<list name="t" type="text" styleNumber="2">a b</list><p name="p">$t[1].styleNumber $t[2].styleNumber</p>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "2 2");
}
