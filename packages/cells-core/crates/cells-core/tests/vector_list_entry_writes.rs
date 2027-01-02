//! A change through a reference to an entry of a list of vectors (#5313,
//! #4920): to its head or tail, it goes to the entry as to a vector. An
//! entry a vector written in the list gives is that vector, by index in
//! the list or in a list holding it; one written as text keeps its tail
//! as the list's, through a reload, drawn or not.

mod common;

use cells_core::testing::test_utils::load;

/// Types each `(input, value)` into `doc`, none dropped.
fn type_all(doc: &mut cells_core::Document, entries: &[(&str, &str)]) {
    for &(name, value) in entries {
        let t = common::type_into(doc, name, value);
        assert!(t.dropped.is_empty(), "{name}: dropped {:?}", t.dropped);
    }
}

#[test]
fn a_change_to_the_head_of_an_entry_written_as_a_vector_goes_to_the_vector() {
    let src = r#"<list name="vl" type="vector">(1,2) <vector name="v" tail="(1,1)" head="(4,5)"/></list>
    <list name="w" type="vector">$vl (5,6)</list>
    <p name="t">$v.tail $v.head | $w[2].tail $w[2].head</p><p name="p">$vl | $w</p>
    <p><mathInput name="i" bindValueTo="$vl[2].head"/><mathInput name="j" bindValueTo="$w[2].head"/></p>"#;
    let mut doc = load(src).unwrap();
    assert_eq!(common::text(&doc, "t"), "(1, 1) (4, 5) | (1, 1) (4, 5)");
    type_all(&mut doc, &[("i", "(7,8)")]);
    assert_eq!(common::text(&doc, "t"), "(1, 1) (7, 8) | (1, 1) (7, 8)");
    type_all(&mut doc, &[("j", "(2,3)")]);
    assert_eq!(common::text(&doc, "t"), "(1, 1) (2, 3) | (1, 1) (2, 3)");
    assert_eq!(
        common::text(&doc, "p"),
        "(1, 2), (1, 2) | (1, 2), (1, 2), (5, 6)"
    );
}

#[test]
fn a_change_to_the_tail_or_head_of_an_entry_written_as_text_moves_it_outside_a_graph() {
    let src = r#"<list name="vl" type="vector">(3,4) (1,1)</list>
    <p name="q">$vl[1].tail $vl[1].head | $vl[2].tail $vl[2].head</p>
    <p><mathInput name="hx" bindValueTo="$vl[1].head[1]"/><mathInput name="ty" bindValueTo="$vl[1].tail[2]"/><mathInput name="h" bindValueTo="$vl[2].head"/></p>"#;
    let mut doc = load(src).unwrap();
    type_all(&mut doc, &[("hx", "9")]);
    assert_eq!(common::text(&doc, "q"), "(0, 0) (9, 4) | (0, 0) (1, 1)");
    // Its tail alone: the displacement kept.
    type_all(&mut doc, &[("hx", "3"), ("ty", "7"), ("h", "(5,6)")]);
    let want = "(0, 7) (3, 11) | (0, 0) (5, 6)";
    assert_eq!(common::text(&doc, "q"), want);
    let mut again = load(src).unwrap();
    again.restore_state(&doc.save_state()).unwrap();
    assert_eq!(common::text(&again, "q"), want);
}

/// A point made from the head or the tail of an entry is dragged: that its
/// `fixed` takes no change is of that property alone (#4998).
#[test]
fn a_point_made_from_the_head_of_an_entry_moves_it() {
    let src = r#"<list name="l" type="vector">(1,2) <vector name="v" tail="(1,1)" head="(4,5)"/></list>
    <point name="A" extend="$l[2].head"/><point name="B" extend="$l[1].tail"/>
    <p name="p">$l[1].tail $l[1].head $v.tail $v.head</p>"#;
    let mut doc = load(src).unwrap();
    for (name, to) in [("A", 6.0), ("B", 3.0)] {
        let c = doc.resolve_path(name).unwrap();
        let moved = ["x", "y"].map(|p| cells_core::Request {
            cell: doc.prop_cells(c, p).unwrap()[0],
            value: to,
        });
        assert!(doc.request(&moved).dropped.is_empty(), "{name}");
    }
    assert_eq!(common::text(&doc, "p"), "(3, 3) (4, 5) (1, 1) (6, 6)");
}
