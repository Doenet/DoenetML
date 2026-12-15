//! What a student types into a `<textInput>` is not interned: the input
//! holds its current text, which each keystroke replaces, beside an id of
//! its own (`program::Typed`). These tests hold what interning gave for
//! free: what is typed is read back across ticks, rebuilds and reloads; a
//! copy of it keeps its text when the input moves on; and texts compare by
//! content, never by id.

mod common;

use cells_core::testing::reference;
use cells_core::testing::test_utils::{dast_json, load};
use cells_core::{Document, LoadOptions, Request};
use common::{type_into, v};

/// Type `s` into `name`, as the worker does: a typed text, then a request.
fn type_text(doc: &mut Document, name: &str, s: &str) {
    let id = doc.typed_text(s);
    let cell = doc
        .cell(name, "value")
        .unwrap_or_else(|| panic!("no {name}.value"));
    let t = doc.request(&[Request { cell, value: id }]);
    assert!(t.dropped.is_empty(), "{name} dropped {s:?}");
}

fn text(doc: &Document, name: &str) -> String {
    doc.text_value(doc.cell(name, "value").unwrap())
}

/// Typing, deleting and typing again: the echo follows each keystroke, a
/// condition on the text holds by its content, nothing is interned, and
/// the session holds two texts (the current one and the one before)
/// however much is typed.
#[test]
fn typing_deleting_and_retyping() {
    let mut doc = load(
        r#"<textInput name="ti"/><text name="echo">$ti</text>
        <boolean name="isAb">$ti = ab</boolean>"#,
    )
    .unwrap();
    let interned = doc.session.runtime_strings.len();
    for (typed, is_ab) in [
        ("a", false),
        ("ab", true),
        ("abc", false),
        ("ab", true),
        ("a", false),
        ("", false),
        ("ab", true),
        ("abd", false),
    ] {
        type_text(&mut doc, "ti", typed);
        assert_eq!(text(&doc, "ti"), typed);
        assert_eq!(text(&doc, "echo"), typed);
        assert_eq!(v(&doc, "isAb", "value"), f64::from(is_ab), "{typed:?}");
        assert!(doc.typed_held().0 <= 2);
    }
    assert_eq!(doc.session.runtime_strings.len(), interned);
    assert_eq!(reference::check(&doc), None);
}

/// Two inputs typed the same text hold different ids, and still compare
/// equal: a text is compared by its content.
#[test]
fn equal_typed_texts_compare_equal() {
    let mut doc = load(
        r#"<textInput name="a"/><textInput name="b"/>
        <boolean name="same">$a = $b</boolean>"#,
    )
    .unwrap();
    type_text(&mut doc, "a", "kiwi");
    type_text(&mut doc, "b", "kiw");
    assert_eq!(v(&doc, "same", "value"), 0.0);
    type_text(&mut doc, "b", "kiwi");
    assert_ne!(v(&doc, "a", "value"), v(&doc, "b", "value"));
    assert_eq!(v(&doc, "same", "value"), 1.0);
}

/// A typed text equals a text computed after it was typed, which is
/// interned under an id of its own: equal texts compare equal whatever
/// their ids. With `Eq` on ids (before ADR 0116) this did not hold.
#[test]
fn a_typed_text_equals_a_text_computed_later() {
    let mut doc = load(
        r#"<textInput name="ti"/><textInput name="b"/>
        <text name="joined">$b wins</text>
        <boolean name="same">$ti = $joined</boolean>"#,
    )
    .unwrap();
    type_text(&mut doc, "ti", "red wins");
    assert_eq!(v(&doc, "same", "value"), 0.0);
    // `joined` makes "red wins" now, after it was typed into `ti`.
    type_text(&mut doc, "b", "red");
    assert_eq!(text(&doc, "joined"), "red wins");
    assert_ne!(v(&doc, "ti", "value"), v(&doc, "joined", "value"));
    assert_eq!(v(&doc, "same", "value"), 1.0);
    type_text(&mut doc, "b", "blue");
    assert_eq!(v(&doc, "same", "value"), 0.0);
}

/// An iteration whose count drops keeps what was typed in it, and shows it
/// again when the count comes back, after other keystrokes elsewhere.
#[test]
fn a_removed_iteration_keeps_what_was_typed() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/>
        <repeatForSequence name="r" length="$n"><textInput name="ti"/><text name="t">$ti</text></repeatForSequence>"#,
    )
    .unwrap();
    type_text(&mut doc, "r[2].ti", "second");
    type_text(&mut doc, "r[2].ti", "second one");
    type_text(&mut doc, "r[1].ti", "first");
    type_into(&mut doc, "n", "1");
    assert!(doc.cell("r[2].ti", "value").is_none());
    type_text(&mut doc, "r[1].ti", "first again");
    type_into(&mut doc, "n", "2");
    assert_eq!(text(&doc, "r[2].ti"), "second one");
    assert_eq!(text(&doc, "r[2].t"), "second one");
    assert_eq!(text(&doc, "r[1].t"), "first again");
    // And it is typed into again.
    type_text(&mut doc, "r[2].ti", "second two");
    assert_eq!(text(&doc, "r[2].t"), "second two");
}

/// A submitted response is a copy of what was typed: it keeps its text as
/// the student types on, and the credit is the submitted text's.
#[test]
fn a_submitted_response_keeps_its_text() {
    let mut doc = load(
        r#"<answer name="a" type="text"><textInput name="ti"/><award>hello</award></answer>
        <text name="sub">$a.submittedResponse</text>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    type_text(&mut doc, "ti", "hell");
    type_text(&mut doc, "ti", "hello");
    doc.submit(a);
    assert_eq!(v(&doc, "a", "creditAchieved"), 1.0);
    assert_eq!(text(&doc, "sub"), "hello");
    for typed in ["hello ", "hello t", "hello th"] {
        type_text(&mut doc, "ti", typed);
        assert_eq!(text(&doc, "sub"), "hello");
        assert_eq!(v(&doc, "a", "creditAchieved"), 1.0);
    }
    doc.submit(a);
    assert_eq!(v(&doc, "a", "creditAchieved"), 0.0);
    assert_eq!(text(&doc, "sub"), "hello th");
    assert_eq!(reference::check(&doc), None);
}

/// Under `autoSubmit`, each keystroke submits once: the submitted copy and
/// the input's text compare equal afterwards, so nothing submits again.
#[test]
fn auto_submit_submits_each_keystroke_once() {
    let json = dast_json(
        r#"<answer name="a" type="text"><textInput name="ti"/><award>hi</award></answer>"#,
    );
    let (mut doc, _) = Document::load(
        json.as_bytes(),
        LoadOptions {
            auto_submit: true,
            prune: false,
            ..Default::default()
        },
    )
    .unwrap();
    for (k, typed) in ["h", "hi", "hip"].into_iter().enumerate() {
        type_text(&mut doc, "ti", typed);
        assert_eq!(v(&doc, "a", "numSubmissions"), (k + 1) as f64, "{typed}");
    }
    assert_eq!(v(&doc, "a", "creditAchieved"), 0.0);
    type_text(&mut doc, "ti", "hi");
    assert_eq!(v(&doc, "a", "numSubmissions"), 4.0);
    assert_eq!(v(&doc, "a", "creditAchieved"), 1.0);
}

/// What was typed is saved as text and comes back after a reload, and is
/// typed into again from there.
#[test]
fn typed_text_comes_back_after_a_reload() {
    let src = r#"<textInput name="ti"/><text name="t">$ti</text>"#;
    let mut doc = load(src).unwrap();
    type_text(&mut doc, "ti", "saved");
    let saved = doc.save_state();
    let mut fresh = load(src).unwrap();
    fresh.restore_state(&saved).unwrap();
    assert_eq!(text(&fresh, "t"), "saved");
    type_text(&mut fresh, "ti", "saved more");
    assert_eq!(text(&fresh, "t"), "saved more");
}

/// A typed text no tick writes (a request the core refuses: on a text no
/// input owns) is dropped after the tick, and the input keeps its text.
#[test]
fn a_typed_text_no_tick_writes_is_dropped() {
    let mut doc = load(r#"<text name="t">fixed</text><textInput name="ok"/>"#).unwrap();
    type_text(&mut doc, "ok", "kept");
    let id = doc.typed_text("refused");
    let cell = doc.cell("t", "value").unwrap();
    let t = doc.request(&[Request { cell, value: id }]);
    assert!(!t.dropped.is_empty());
    assert_eq!(doc.text_of(id), None);
    assert_eq!(text(&doc, "ok"), "kept");
}
