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
