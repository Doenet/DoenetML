//! A point written as `($a)` of a selection that picks a literal count of
//! more than one: its coordinates are the picks, as of a sequence (#4849).

use cells_core::testing::test_utils::load;
mod common;

const PICKS: &str = r#"<selectFromSequence name="a" from="1" to="10" numToSelect="2"/>"#;

fn no_errors(doc: &cells_core::Document) {
    let errors: Vec<_> = doc
        .diagnostics()
        .iter()
        .filter(|d| !d.code.starts_with("doenet-a"))
        .map(|d| (d.code, d.message.clone()))
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
}

#[test]
fn a_point_of_two_picks_has_them_as_coordinates() {
    let doc = load(&format!(
        r#"{PICKS}<graph><point name="P">($a)</point></graph><p name="p">$P</p><p name="q">$a</p>"#
    ))
    .unwrap();
    no_errors(&doc);
    let picks = common::text(&doc, "q");
    assert_eq!(common::text(&doc, "p"), format!("({picks})"));
}

#[test]
fn two_picks_beside_another_coordinate_make_three() {
    let doc = load(&format!(
        r#"{PICKS}<graph><point name="P">($a, 5)</point></graph><p name="p">$P</p><p name="q">$a</p>"#
    ))
    .unwrap();
    no_errors(&doc);
    let picks = common::text(&doc, "q");
    assert_eq!(common::text(&doc, "p"), format!("({picks}, 5)"));
}

#[test]
fn one_pick_is_one_coordinate() {
    let doc = load(
        r#"<selectFromSequence name="a" from="3" to="3"/><graph><point name="P">($a, 5)</point></graph><p name="p">$P</p>"#,
    )
    .unwrap();
    no_errors(&doc);
    assert_eq!(common::text(&doc, "p"), "(3, 5)");
}
