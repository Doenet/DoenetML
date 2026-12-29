//! A sort's order held while a reader drags (ADR 0120 A20, #4314).

mod common;
use cells_core::testing::test_utils::{load, load_unpruned};
use common::*;

#[test]
fn a_sorts_order_is_held_while_pinned() {
    let mut doc = load_unpruned(
        r#"<graph><point name="A">(1,1)</point><point name="B">(3,1)</point>
<sort name="s" sortByComponent="1">$A $B</sort></graph>
<point name="P" extend="$s[1]" />"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "P", "x"), 1.0);
    doc.pin_sorts(true);
    move_point(&mut doc, "A", 5.0, 5.0);
    // Held: the first is still A, past B.
    assert_eq!(v(&doc, "P", "x"), 5.0);
    doc.pin_sorts(false);
    assert_eq!(v(&doc, "P", "x"), 3.0);
}

#[test]
fn a_sort_of_values_is_held_too_and_a_pruned_load_holds() {
    let mut doc = load(
        r#"<graph><point name="A">(1,1)</point><point name="B">(3,1)</point></graph>
<sort name="s">$A.x $B.x</sort><number name="f">$s[1]</number>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "f", "value"), 1.0);
    doc.pin_sorts(true);
    move_point(&mut doc, "A", 5.0, 5.0);
    assert_eq!(v(&doc, "f", "value"), 5.0);
    doc.pin_sorts(false);
    assert_eq!(v(&doc, "f", "value"), 3.0);
}

#[test]
fn a_shuffle_has_no_pin_to_set() {
    let mut doc = load(r#"<shuffle name="s">1 2 3</shuffle>"#).unwrap();
    assert!(doc.pin_sorts(true).changed.is_empty());
}

