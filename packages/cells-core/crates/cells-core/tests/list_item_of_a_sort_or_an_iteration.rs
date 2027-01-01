//! A property after an index into a list, of an item a sort or an iteration
//! of a repeat gives, is that item's (LISTS-2.3, #5331), also read from
//! inside a repeat, and only one the list's type has (LISTS-2.8).

mod common;
use cells_core::testing::test_utils::load;
use common::text;

const ATOMS: &str = r#"<sort name="so" sortByProp="atomicNumber"><atom symbol="O"/><atom symbol="N"/></sort>
    <repeatForSequence name="r" length="2" valueName="v"><atom atomicNumber="$v"/></repeatForSequence>
    <list name="l">$so[1] $r[2]</list>"#;

#[test]
fn a_property_of_the_item_is_read() {
    let doc = load(&format!(r#"{ATOMS}<p name="p">$l[1].name $l[2].name</p>"#)).unwrap();
    assert_eq!(text(&doc, "p"), "Nitrogen Helium");
}

#[test]
fn a_property_is_read_from_inside_repeats() {
    let doc = load(&format!(
        r#"{ATOMS}<p name="p"><repeat for="1 2"><repeat for="1"><text>$l[1].name $l[2].name</text></repeat></repeat></p>"#
    ))
    .unwrap();
    assert_eq!(text(&doc, "p"), "Nitrogen Helium, Nitrogen Helium");
}

/// The index of the iteration the list is in is that one's, read from a
/// repeat further in.
#[test]
fn an_index_in_the_list_is_read_where_the_list_is() {
    let doc = load(
        r#"<p name="p"><repeatForSequence length="2" valueName="w"><group>
        <setup><repeatForSequence name="r" length="2" valueName="v"><atom atomicNumber="$v+$w"/></repeatForSequence><list name="l">$r[$w]</list></setup>
        <repeat for="1"><text>$l[1].name</text></repeat></group></repeatForSequence></p>"#,
    )
    .unwrap();
    let shown = text(&doc, "p");
    assert!(
        shown.contains("Helium") && shown.contains("Beryllium"),
        "{shown}"
    );
}

#[test]
fn a_property_the_lists_type_lacks_is_none() {
    let doc = load(
        r#"<graph><repeatForSequence name="r" length="2" valueName="v"><rectangle center="($v,0)" width="2"/></repeatForSequence></graph>
        <graph><list name="l" type="polygon">$r[1]</list></graph><p name="p">$l[1].width $l[1].numVertices</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "＿ 4");
}
