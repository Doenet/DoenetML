//! The responses of a copy of an answer: its source's in their order, then
//! those of what is written in it (COPIES-1.10, ANSWERS-1.2, #5857).

mod common;

use cells_core::testing::test_utils::load;
use common::text;

const TWO: &str = r#"<answer name="c"><mathInput name="mi" prefill="x"/><textInput name="ti" prefill="t"/><award credit="0.5"><when>$ti = a</when></award></answer>"#;

#[test]
fn an_input_added_comes_after_its_source_s() {
    let doc = load(
        r#"<answer name="a"><mathInput name="mi" prefill="x"/><award><when>$mi = x</when></award></answer>
        <answer name="c" copy="$a"><textInput name="ti" prefill="t"/><award credit="0.5"><when>$ti = a</when></award></answer>
        <p name="p">$c.currentResponses</p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p"), "x, t");
}

/// All the responses of a copy that adds nothing are its own, which was
/// one response alone.
#[test]
fn a_copy_s_record_is_whole() {
    let doc = load(&format!(
        r#"{TWO}<answer name="s" copy="$c"/><answer name="u" copyWithState="$c"/><answer name="w" copy="$s"/>
        <p name="p">[$s.submittedResponses] $s.currentResponses | $u.currentResponses | $w.currentResponses</p>"#
    ))
    .unwrap();
    assert_eq!(text(&doc, "p"), "[] x, t | x, t | x, t");
}

#[test]
fn so_is_one_in_a_copied_section() {
    let doc = load(&format!(
        r#"<section name="z">{TWO}</section><section name="s" copy="$z"/><p name="p">$s.c.currentResponses</p>"#
    ))
    .unwrap();
    assert_eq!(text(&doc, "p"), "x, t");
}

/// A list or a math made from them, which is planned before the copy has
/// its own.
#[test]
fn what_is_made_from_a_copy_s_responses_reads_them() {
    let doc = load(&format!(
        r#"{TWO}<answer name="s" copy="$c"/>
        <p name="p"><list extend="$s.currentResponses"/> | <math extend="$s.currentResponses.mi"/> | $s.currentResponses</p>"#
    ))
    .unwrap();
    assert_eq!(text(&doc, "p"), "x, t | x | x, t");
}
