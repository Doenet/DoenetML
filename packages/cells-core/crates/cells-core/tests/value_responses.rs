//! Values an answer records as responses (ADR 0098): what an award's
//! `referencesAreResponses` or an answer's `<considerAsResponses>` names,
//! and, where an answer has no response else, every value its whens read,
//! as the current core makes them its potential responses. Credit follows
//! the submitted copies, so it changes only on submit.

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_error};
use common::{move_point, type_into, v};

fn submit(doc: &mut Document, name: &str) {
    let a = doc.resolve_path(name).unwrap();
    doc.submit(a);
    assert_eq!(reference::check(doc), None);
}

#[test]
fn the_values_a_when_reads_are_responses_where_nothing_else_is() {
    let mut doc = load(
        r#"<graph><point name="P">(-3.9,4.5)</point></graph>
           <answer name="ans"><award><when>$P.x > 0 and $P.y > 0</when></award></answer>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "ans", "creditAchieved"), 0.0);
    move_point(&mut doc, "P", 5.9, 3.5);
    // Not yet submitted: the credit is what was submitted.
    assert_eq!(v(&doc, "ans", "creditAchieved"), 0.0);
    assert_eq!(v(&doc, "ans", "justSubmitted"), 0.0);
    submit(&mut doc, "ans");
    assert_eq!(v(&doc, "ans", "creditAchieved"), 1.0);
    assert_eq!(v(&doc, "ans", "justSubmitted"), 1.0);
    move_point(&mut doc, "P", -1.0, 3.5);
    assert_eq!(v(&doc, "ans", "creditAchieved"), 1.0);
    assert_eq!(v(&doc, "ans", "justSubmitted"), 0.0);
    submit(&mut doc, "ans");
    assert_eq!(v(&doc, "ans", "creditAchieved"), 0.0);
}

#[test]
fn points_named_as_responses_are_recorded_as_tuples() {
    let mut doc = load(
        r#"<point name="goal1">(-4.1, 7.4)</point>
           <point name="goal2">(6.8, 9.1)</point>
           <graph>
             <point name="A" x="4.9" y="-1.1"/>
             <point name="B" x="-2.3" y="-3.4"/>
           </graph>
           <answer name="ans">
             <award matchPartial unorderedCompare referencesAreResponses="$A $B">
               <when>($A, $B) = ($goal1, $goal2)</when>
             </award>
           </answer>"#,
    )
    .unwrap();
    let check = |doc: &mut Document, credit: f64| {
        submit(doc, "ans");
        assert!(
            (v(doc, "ans", "creditAchieved") - credit).abs() < 1e-12,
            "{} for {credit}",
            v(doc, "ans", "creditAchieved")
        );
    };
    check(&mut doc, 0.0);
    move_point(&mut doc, "A", -4.1, 7.4);
    check(&mut doc, 0.5);
    move_point(&mut doc, "B", 6.8, 9.1);
    check(&mut doc, 1.0);
    // Order does not matter.
    move_point(&mut doc, "A", 6.8, 9.1);
    move_point(&mut doc, "B", -4.1, 7.4);
    check(&mut doc, 1.0);
}

#[test]
fn consider_as_responses_records_a_point_and_the_when_reads_live_values() {
    let mut doc = load(
        r#"<point name="goal">(-4.1, 7.4)</point>
           <number name="d2">($A.x - $goal.x)^2 + ($A.y - $goal.y)^2</number>
           <graph><point name="A">(4.9, -1.1)</point></graph>
           <answer name="ans">
             <award><when>$d2 < 4</when></award>
             <considerAsResponses>$A</considerAsResponses>
           </answer>"#,
    )
    .unwrap();
    move_point(&mut doc, "A", -4.0, 7.0);
    assert_eq!(v(&doc, "ans", "justSubmitted"), 0.0);
    submit(&mut doc, "ans");
    assert_eq!(v(&doc, "ans", "creditAchieved"), 1.0);
    assert_eq!(v(&doc, "ans", "justSubmitted"), 1.0);
    // Moving the point it records makes it no longer just submitted.
    move_point(&mut doc, "A", 4.0, 7.0);
    assert_eq!(v(&doc, "ans", "justSubmitted"), 0.0);
}

#[test]
fn consider_as_responses_names_inputs() {
    let mut doc = load(
        r#"<mathInput name="P"/><mathInput name="Q"/>
           <answer name="a">
             <considerAsResponses>$P $Q</considerAsResponses>
             <award><when>$Q > $P</when></award>
           </answer>"#,
    )
    .unwrap();
    type_into(&mut doc, "P", "2");
    type_into(&mut doc, "Q", "3");
    submit(&mut doc, "a");
    assert_eq!(v(&doc, "a", "creditAchieved"), 1.0);
    let a = doc.resolve_path("a").unwrap();
    assert_eq!(doc.answer_inputs(a).len(), 2);
}

#[test]
fn consider_as_responses_naming_an_entry_or_a_text_is_refused() {
    for src in [
        r#"<number name="n">3</number><list type="number" name="l">5 6</list>
           <answer><considerAsResponses>$n $l[2]</considerAsResponses>
             <award><when>$n = 3</when></award></answer>"#,
        r#"<number name="n">3</number><text name="t">hi</text>
           <answer><considerAsResponses>$t</considerAsResponses>
             <award><when>$n = 3</when></award></answer>"#,
    ] {
        let (code, message) = load_error(src);
        assert_eq!(code, "cells-unsupported", "{src}");
        assert!(message.contains("considerAsResponses"), "{src}: {message}");
    }
}

#[test]
fn an_answer_records_each_value_with_or_without_an_input() {
    let mut doc = load(
        r#"<number name="n">3</number><mathInput name="mi"/>
           <answer name="a"><considerAsResponses>$n</considerAsResponses>
             <award><when>$mi = $n</when></award></answer>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    assert_eq!(doc.answer_inputs(a).len(), 1);
    let recorded = doc.answer_recorded(a);
    assert_eq!(recorded.len(), 2);
    assert!(recorded[0].1.is_some() && recorded[1].1.is_none());
    type_into(&mut doc, "mi", "3");
    submit(&mut doc, "a");
    assert_eq!(v(&doc, "a", "creditAchieved"), 1.0);
    assert_eq!(doc.cells[recorded[1].0.index()], 3.0);
}
