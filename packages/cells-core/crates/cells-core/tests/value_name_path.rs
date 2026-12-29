//! A repeat's value and index are reached by the names its `valueName`
//! and `indexName` give them, after the iteration: `r[1].v`, `r[1].i`. A
//! value a bare copy in the iteration shows (`$v`) is named by that copy,
//! which a reader works: a click on a copied `<updateValue>` changes what
//! its original changes (repeats.md, a copy of an item).

use cells_core::testing::test_utils::load;

#[test]
fn a_value_and_an_index_are_reached_through_the_iteration() {
    let doc = load(
        r#"<p><repeat for="1 2" valueName="v" indexName="i" name="r"><math name="m">$v</math></repeat></p>"#,
    )
    .unwrap();
    for path in ["r[1].v", "r[2].v", "r[1].i", "r[2].m"] {
        assert!(doc.resolve_path(path).is_some(), "{path}");
    }
    assert_ne!(doc.resolve_path("r[1].v"), doc.resolve_path("r[2].v"));
}

#[test]
fn a_copied_button_in_an_iteration_is_clicked_by_the_value_name() {
    let mut doc = load(
        r#"<list name="m">11 22 33 44</list>
<repeatForSequence from="2" to="3" valueName="i" name="items"><updateValue target="$m[$i]" newValue="99" type="number"><label>b$i</label></updateValue></repeatForSequence>
<p name="p">$m</p>
<repeat for="$items" valueName="v" name="r">$v</repeat>"#,
    )
    .unwrap();
    let shown = |doc: &cells_core::Document| doc.rendered_text(doc.resolve_path("p").unwrap());
    let c = doc.resolve_path("r[1].v").unwrap();
    doc.act(c, "updateValue", &[]);
    assert_eq!(shown(&doc), "11, 99, 33, 44");
    let c = doc.resolve_path("r[2].v").unwrap();
    doc.act(c, "updateValue", &[]);
    assert_eq!(shown(&doc), "11, 99, 99, 44");
}
