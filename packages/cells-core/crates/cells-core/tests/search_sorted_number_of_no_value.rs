//! A number of no value in a list of numbers (`x`) goes after the others,
//! so a `<searchSorted>` of a list with one before another item is out of
//! order, with its warning (searchSorted.unsorted, LISTS-2.5, #5772).

use cells_core::testing::test_utils::load;

#[test]
fn before_another_item_it_is_out_of_order() {
    let doc = load(
        r#"<list name="a" type="number">1 x 9</list><list name="b" type="number">9 x 1</list><list name="c" type="number">1 9 x</list><p name="p"><searchSorted target="4">$a</searchSorted> <searchSorted target="4">$b</searchSorted> <searchSorted target="4">$c</searchSorted></p>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("p").unwrap()), "0 0 2");
    let codes: Vec<_> = doc
        .diagnostics()
        .iter()
        .map(|d| d.code.to_string())
        .collect();
    assert_eq!(codes, ["doenet-w0164", "doenet-w0164"]);
}
