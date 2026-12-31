//! A text that is a number is that number (VALUES-1.4), read in a
//! `<selectRandomNumbers>`'s `from` and `to`, and through a group of one
//! (LISTS-2.4), not the text's internal string (#5342).

use cells_core::testing::test_utils::load;

#[test]
fn is_the_number_it_writes() {
    let doc = load(
        r#"<text name="t">3</text>
<p name="a"><selectRandomNumbers type="discreteUniform" from="$t" to="$t"/></p>
<setup><group name="h"><text>3</text></group></setup>
<p name="b"><number>$h</number></p>"#,
    )
    .unwrap();
    for n in ["a", "b"] {
        assert_eq!(doc.rendered_text(doc.resolve_path(n).unwrap()), "3", "{n}");
    }
}
