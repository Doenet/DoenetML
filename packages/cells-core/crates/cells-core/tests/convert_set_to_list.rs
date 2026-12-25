//! A `<convertSetToList>` compares in any order, as a `<list unordered>`
//! of the set's elements does (convertSetToList.unordered, #4722).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn a_converted_set_compares_in_any_order() {
    let doc = load(
        r#"<setup><convertSetToList name="c">{1,2,3}</convertSetToList><math name="m">$c</math><convertSetToList name="e" extend="$c"/><list name="l" type="math">3 2 1</list></setup>
        <p name="p"><boolean>$c = <list>3 2 1</list></boolean> <boolean>$c = (3,2,1)</boolean> <boolean>$c = $l</boolean> <boolean>$l = $c</boolean> <boolean>$m = $l</boolean> <boolean>$e = $l</boolean></p>
        <p name="q"><boolean>$c = <list>1 2 4</list></boolean> <boolean>$c = <list>3 2</list></boolean> <boolean>$c != $l</boolean></p>"#,
    )
    .unwrap();
    println!("{}", common::text(&doc, "p"));
    assert_eq!(common::text(&doc, "q"), "false false false");
    assert_eq!(common::text(&doc, "p"), "true false true true true true");
}
