//! A hand-graded answer (ADR 0098): it records what is submitted and earns
//! nothing, and a cascade counts it complete once what it last submitted
//! is not blank.

mod common;

use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_error, load_unpruned};
use cells_core::{CompIdx, Document, Request};

/// The input answer `name` types into (its first).
fn input_of(doc: &Document, name: &str) -> CompIdx {
    let a = doc.resolve_path(name).unwrap();
    doc.answer_inputs(a)[0]
}

/// Type `s` into answer `name`'s text input and submit the answer.
fn submit_text(doc: &mut Document, name: &str, s: &str) {
    let input = input_of(doc, name);
    let id = doc.intern(s);
    let cell = doc.prop_cells(input, "value").unwrap()[0];
    doc.request(&[Request { cell, value: id }]);
    doc.submit(doc.resolve_path(name).unwrap());
    assert_eq!(reference::check(doc), None);
}

/// Type math `s` into answer `name`'s math input and submit the answer.
fn submit_math(doc: &mut Document, name: &str, s: &str) {
    let input = input_of(doc, name);
    let value = if s.trim().is_empty() {
        f64::NAN
    } else {
        doc.parse_math_for(input, s).unwrap()
    };
    let cell = doc.prop_cells(input, "expr").unwrap()[0];
    doc.request(&[Request { cell, value }]);
    doc.submit(doc.resolve_path(name).unwrap());
    assert_eq!(reference::check(doc), None);
}

fn value(doc: &Document, path: &str, prop: &str) -> f64 {
    doc.value(path, prop).unwrap()
}

#[test]
fn a_hand_graded_answer_with_nothing_to_check_types_into_an_input_and_earns_nothing() {
    let mut doc = load_unpruned(
        r#"<answer handGraded name="m"/>
           <answer handGraded name="t" type="text"/>
           <answer handGraded name="x">x</answer>"#,
    )
    .unwrap();
    for name in ["m", "t", "x"] {
        assert_eq!(value(&doc, name, "handGraded"), 1.0, "{name}");
        assert_eq!(value(&doc, name, "responded"), 0.0, "{name}");
    }
    submit_math(&mut doc, "m", "x+1");
    submit_text(&mut doc, "t", "because");
    submit_math(&mut doc, "x", "x");
    for name in ["m", "t", "x"] {
        assert_eq!(value(&doc, name, "creditAchieved"), 0.0, "{name}");
        assert_eq!(value(&doc, name, "responded"), 1.0, "{name}");
        assert_eq!(value(&doc, name, "numSubmissions"), 1.0, "{name}");
    }
    // A blank response, or white space, is no response.
    submit_math(&mut doc, "m", "");
    submit_text(&mut doc, "t", "   ");
    assert_eq!(value(&doc, "m", "responded"), 0.0);
    assert_eq!(value(&doc, "t", "responded"), 0.0);
}

#[test]
fn an_answer_with_nothing_to_check_is_refused_unless_hand_graded() {
    for src in [r#"<answer name="a"/>"#, r#"<answer name="a" type="text"/>"#] {
        assert_eq!(load_error(src).0, "cells-unsupported", "{src}");
    }
    let (code, message) = load_error(r#"<boolean name="b"/><answer name="a" handGraded="$b"/>"#);
    assert_eq!(code, "cells-unsupported");
    assert!(message.contains("handGraded"), "{message}");
}

#[test]
fn a_cascade_counts_a_hand_graded_step_complete_once_answered() {
    let mut doc = load(
        r#"<cascade name="w">
  <section name="s1"><p name="p"><answer name="ans">2</answer></p></section>
  <section name="s2"><p name="p"><answer handGraded name="ans" type="text"/></p></section>
  <section name="s3"><p name="p"><answer name="ans">-1</answer></p></section>
</cascade>"#,
    )
    .unwrap();
    assert_eq!(value(&doc, "w", "numCompleted"), 0.0);
    submit_math(&mut doc, "s1.p.ans", "2");
    assert_eq!(value(&doc, "w", "numCompleted"), 1.0);
    submit_text(&mut doc, "s2.p.ans", "   ");
    assert_eq!(value(&doc, "w", "numCompleted"), 1.0);
    submit_text(&mut doc, "s2.p.ans", "because it is");
    assert_eq!(value(&doc, "w", "numCompleted"), 2.0);
    // Its score is untouched.
    assert_eq!(value(&doc, "s2", "creditAchieved"), 0.0);
    submit_math(&mut doc, "s3.p.ans", "-1");
    assert_eq!(value(&doc, "w", "numCompleted"), 3.0);
    submit_text(&mut doc, "s2.p.ans", "");
    assert_eq!(value(&doc, "w", "numCompleted"), 1.0);
}

#[test]
fn a_text_answer_compares_with_a_text_child_that_extends() {
    let mut doc = load(
        r#"<text name="h">hello there</text>
           <answer name="a"><text extend="$h"/></answer>"#,
    )
    .unwrap();
    submit_text(&mut doc, "a", " hello  there ");
    assert_eq!(value(&doc, "a", "creditAchieved"), 1.0);
    submit_text(&mut doc, "a", "hellothere");
    assert_eq!(value(&doc, "a", "creditAchieved"), 0.0);
}

#[test]
fn a_hand_graded_choice_is_answered_once_one_is_chosen_and_a_box_at_once() {
    // Unpruned: `responseHasBeenSubmitted` is read by nothing in it.
    let mut doc = load_unpruned(
        r#"<cascade name="w">
  <section name="s1"><p name="p"><answer handGraded name="ans">
    <choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput>
  </answer></p></section>
  <section name="s2"><p name="p"><answer handGraded name="ans">
    <booleanInput name="bi"/><award><boolean>true</boolean></award>
  </answer></p></section>
  <section name="s3"><p name="p"><answer name="ans">2</answer></p></section>
</cascade>"#,
    )
    .unwrap();
    let submit = |doc: &mut Document, name: &str| {
        doc.submit(doc.resolve_path(name).unwrap());
        assert_eq!(reference::check(doc), None);
    };
    submit(&mut doc, "s1.p.ans");
    assert_eq!(value(&doc, "s1.p.ans", "responseHasBeenSubmitted"), 1.0);
    assert_eq!(value(&doc, "w", "numCompleted"), 0.0);
    common::set(&mut doc, "s1.p.ans.ci", "selectedIndex", 2.0);
    submit(&mut doc, "s1.p.ans");
    assert_eq!(value(&doc, "w", "numCompleted"), 1.0);
    // The box left alone is an answer as it stands.
    submit(&mut doc, "s2.p.ans");
    assert_eq!(value(&doc, "w", "numCompleted"), 2.0);
    assert_eq!(value(&doc, "s2.p.ans", "creditAchieved"), 0.0);
}
