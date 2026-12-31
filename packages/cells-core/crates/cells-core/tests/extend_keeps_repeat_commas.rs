//! An extend of a paragraph holding a `<repeat displayWithCommas="false">`
//! shows what the paragraph shows, its iterations with nothing between
//! them (REFERENCES-2.1, LISTS-1.1, #4643).

use cells_core::testing::test_utils::load;
mod common;

#[test]
fn an_extend_of_a_paragraph_keeps_its_repeats_display() {
    let doc = load(
        r#"<p name="p2"><repeat displayWithCommas="false" for="1 2" valueName="v"><number>$v</number></repeat></p><p name="e" extend="$p2"/>
        <p name="q"><repeat asList="false" for="3 4" valueName="v"><number>$v</number></repeat></p><p name="f" extend="$q"/>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p2"), "12");
    assert_eq!(common::text(&doc, "e"), "12");
    assert_eq!(common::text(&doc, "f"), "34");
}
