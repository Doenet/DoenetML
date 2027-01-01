//! A list holding a select whose `numToSelect` is a reference to a number
//! the DoenetML fixes at 1, or a copy of it, is the items of the one list
//! it picks, not a list of lists (LISTS-1.3, #3893, #4531).

use cells_core::testing::test_utils::load;

fn shown(src: &str) -> (String, Vec<String>) {
    let doc = load(src).unwrap();
    let errors = doc
        .diagnostics()
        .iter()
        .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
        .map(|d| d.code.to_string())
        .collect();
    (doc.rendered_text(doc.resolve_path("p").unwrap()), errors)
}

#[test]
fn a_list_of_a_select_of_one_by_a_number_is_its_pick_s_items() {
    let (p, errors) = shown(
        r#"<number name="n">1</number>
        <setup><select name="sel" numToSelect="$n"><option><list type="math">1 2</list></option></select><select name="c" copy="$sel"/></setup>
        <p name="p"><list name="w">$sel</list>|<list name="wc">$c</list>|$w.numItems, $wc.numItems</p>"#,
    );
    assert_eq!(p, "1, 2|1, 2|2, 2");
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn one_by_a_number_of_two_is_still_a_list_of_lists() {
    let (_, errors) = shown(
        r#"<number name="n">2</number>
        <setup><select name="sel" numToSelect="$n" withReplacement><option><list type="math">1 2</list></option></select></setup>
        <p name="p"><list name="w">$sel</list></p>"#,
    );
    assert_eq!(errors, ["cells-list-of-lists"]);
}
