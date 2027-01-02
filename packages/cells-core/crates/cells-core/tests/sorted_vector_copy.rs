//! A copy or an extend of an entry of a sort of vectors is a vector with
//! its operand's tail and head, not its displacement from the origin
//! (#4917, COPIES-1.5).

mod common;

use cells_core::testing::test_utils::load;
use common::*;

fn doc(ops: &str, c: &str) -> cells_core::Document {
    load(&format!(
        r#"<graph><vector name="u" tail="(1,1)">(2,3)</vector><vector name="v" tail="(0,2)">(1,1)</vector></graph>
        <setup><sort name="s" sortByProp="x">{ops}</sort></setup><graph>{c}</graph>
        <p name="q">$c.tail $c.head</p><mathInput name="mi" bindValueTo="$u.tail"/>"#
    ))
    .unwrap()
}

#[test]
fn a_copy_of_a_sorted_vector_holds_its_operands_tail_and_head() {
    let mut d = doc("$v $u", r#"<vector name="c" copy="$s[2]"/>"#);
    assert_eq!(text(&d, "q"), "(1, 1) (3, 4)");
    type_into(&mut d, "mi", "(7,7)");
    assert_eq!(text(&d, "q"), "(1, 1) (3, 4)");
}

/// Where a reader moved it is in the saved work.
#[test]
fn a_moved_copy_of_a_sorted_vector_is_where_it_was_after_a_reload() {
    let src = r#"<vector name="c" copy="$s[2]"/><mathInput name="t" bindValueTo="$c.tail"/>"#;
    let mut d = doc("$v $u", src);
    type_into(&mut d, "t", "(5,6)");
    assert_eq!(text(&d, "q"), "(5, 6) (7, 9)");
    let mut again = doc("$v $u", src);
    again.restore_state(&d.save_state()).unwrap();
    assert_eq!(text(&again, "q"), "(5, 6) (7, 9)");
}

#[test]
fn an_extend_of_a_sorted_vector_follows_its_operands_tail() {
    let mut d = doc("$u $v", r#"<vector name="c" extend="$s[2]"/>"#);
    assert_eq!(text(&d, "q"), "(1, 1) (3, 4)");
    type_into(&mut d, "mi", "(7,7)");
    assert_eq!(text(&d, "q"), "(7, 7) (9, 10)");
}

#[test]
fn an_operand_written_in_place_is_still_refused() {
    let d = doc(
        "$u <vector>(5,5)</vector>",
        r#"<vector name="c" copy="$s[1]"/>"#,
    );
    assert!(
        d.diagnostics()
            .iter()
            .any(|x| x.code == "cells-unsupported")
    );
}

/// Where a graph draws the sort's vectors as they are (#5818), what shows one
/// by its place, or all of them, loads: it took the page down.
#[test]
fn a_reference_to_vectors_a_graph_draws_in_a_sort_shows_them() {
    for order in ["sort", "shuffle"] {
        let d = load(&format!(
            r#"<graph><{order} name="s"><vector tail="(1,1)" displacement="(3,4)"/><vector tail="(2,0)" displacement="(1,2)"/></{order}></graph>
            <p name="one">$s[1]</p><p name="tail">$s[1].tail</p><p name="all">$s</p><graph>$s[2]</graph><graph>$s</graph>"#
        ))
        .unwrap();
        let shown = ["one", "tail", "all"].map(|n| text(&d, n));
        let first = ["(1, 2)", "(2, 0)", "(1, 2), (3, 4)"];
        let other = ["(3, 4)", "(1, 1)", "(3, 4), (1, 2)"];
        assert!(
            shown == first || order == "shuffle" && shown == other,
            "{order}: {shown:?}"
        );
        assert!(
            d.diagnostics()
                .iter()
                .all(|d| d.code != "cells-path-too-deep")
        );
    }
}
