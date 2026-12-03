//! `<boolean>`: literal content as an essential 0/1 cell, a lone reference
//! as an alias, conditions over numeric math, and `=` between
//! expressions compared in the engine under the compare attributes.

mod common;

use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_error};
use common::{req, set, v};

fn b(doc: &cells_core::Document, name: &str) -> f64 {
    v(doc, name, "value")
}

/// What a student can write is state: a prefilled input, a literal an
/// input is bound to; a condition is not. What each holds is in the
/// boolean's and the boolean input's specs.
#[test]
fn a_written_value_is_state_and_a_condition_is_not() {
    let doc = load(
        r#"<booleanInput name="on" prefill="true"/>
        <boolean name="f">false</boolean><booleanInput name="fi" bindValueTo="$f"/>
        <numberInput name="n" value="2"/><boolean name="gt">$n > 3</boolean>"#,
    )
    .unwrap();
    assert!(doc.is_essential(doc.cell("on", "value").unwrap()));
    assert!(doc.is_essential(doc.cell("f", "value").unwrap()));
    assert!(!doc.is_essential(doc.cell("gt", "value").unwrap()));
}

/// A `$ref` child binds an input as `bindValueTo` does, and wins over it
/// and over `prefill`, as the current core reads them.
#[test]
fn a_reference_child_binds_an_input() {
    let mut doc = load(
        r#"<boolean name="b1">true</boolean><boolean name="ignored">false</boolean>
        <booleanInput name="bi" prefill="false">$b1</booleanInput>
        <booleanInput name="bj" bindValueTo="$ignored">$b1<label>j</label></booleanInput>"#,
    )
    .unwrap();
    assert_eq!((b(&doc, "bi"), b(&doc, "bj")), (1.0, 1.0));
    set(&mut doc, "bj", "value", 0.0);
    assert_eq!(
        (b(&doc, "b1"), b(&doc, "bi"), b(&doc, "ignored")),
        (0.0, 0.0, 0.0)
    );
    set(&mut doc, "bi", "value", 1.0);
    assert_eq!((b(&doc, "b1"), b(&doc, "bj")), (1.0, 1.0));
    assert_eq!(reference::check(&doc), None);
    // An element child binds nothing.
    let doc = load(
        r#"<booleanInput name="bd" prefill="true"><description>about</description></booleanInput>"#,
    )
    .unwrap();
    assert_eq!(b(&doc, "bd"), 1.0);
}

/// An input's `valueChanged` (ADR 0094) is its own state, 0 until the
/// bridge writes 1 with a student's write; a bound input has its own.
#[test]
fn value_changed_is_an_inputs_own_state() {
    let mut doc = load(
        r#"<booleanInput name="a"/><booleanInput name="b" bindValueTo="$a"/>
        <boolean extend="$a.valueChanged" name="ac"/>
        <boolean extend="$b.immediateValueChanged" name="bc"/>"#,
    )
    .unwrap();
    assert_eq!((b(&doc, "ac"), b(&doc, "bc")), (0.0, 0.0));
    assert!(doc.is_essential(doc.cell("a", "valueChanged").unwrap()));
    doc.request(&[
        req(&doc, "a", "value", 1.0),
        req(&doc, "a", "valueChanged", 1.0),
    ]);
    assert_eq!((b(&doc, "ac"), b(&doc, "bc")), (1.0, 0.0));
}

/// An empty boolean is false; an input bound to it makes it state.
#[test]
fn empty_boolean_is_false_and_state_an_input_writes() {
    let mut doc = load(r#"<boolean name="b"/><booleanInput name="bi" bindValueTo="$b"/>"#).unwrap();
    assert_eq!(b(&doc, "b"), 0.0);
    assert!(doc.is_essential(doc.cell("b", "value").unwrap()));
    assert_eq!(doc.rendered_text(doc.resolve_path("b").unwrap()), "false");
    let t = set(&mut doc, "bi", "value", 1.0);
    assert!(t.dropped.is_empty());
    assert_eq!(b(&doc, "b"), 1.0);
    assert_eq!(doc.rendered_text(doc.resolve_path("b").unwrap()), "true");
}

#[test]
fn update_value_writes_an_empty_boolean() {
    let mut doc = load(
        r#"<boolean name="b"/>
        <updateValue name="uv" target="$b" newValue="true"/>"#,
    )
    .unwrap();
    assert_eq!(b(&doc, "b"), 0.0);
    doc.trigger(doc.resolve_path("uv").unwrap());
    assert_eq!(b(&doc, "b"), 1.0);
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_lone_reference_aliases_the_referent() {
    let mut doc = load(
        r#"<booleanInput name="bi"/>
        <boolean name="b1">$bi</boolean>
        <boolean name="b2" extend="$bi"/>
        <boolean name="b3" extend="$b2"/>
        <boolean name="lit">true</boolean>
        <booleanInput name="bound" bindValueTo="$lit"/>"#,
    )
    .unwrap();
    let bi = doc.cell("bi", "value").unwrap();
    assert_eq!(doc.cell("b1", "value"), Some(bi));
    assert_eq!(doc.cell("b2", "value"), Some(bi));
    assert_eq!(doc.cell("b3", "value"), Some(bi));
    assert_eq!(doc.cell("bound", "value"), doc.cell("lit", "value"));
    // Writing through a copy writes the input.
    set(&mut doc, "b3", "value", 1.0);
    assert_eq!(b(&doc, "bi"), 1.0);
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_boolean_drives_a_choice_and_an_answer_does_not_change() {
    let mut doc = load(
        r#"<numberInput name="n" value="1"/>
        <boolean name="big">$n > 2</boolean>
        <conditionalContent name="cc" condition="$big"><number name="x">7</number></conditionalContent>"#,
    )
    .unwrap();
    assert_eq!(doc.rendered_text(doc.resolve_path("cc").unwrap()), "");
    doc.request(&[req(&doc, "n", "value", 3.0)]);
    assert_eq!(doc.rendered_text(doc.resolve_path("cc").unwrap()), "7");
}

#[test]
fn child_elements_are_unsupported_by_name() {
    let unsupported = |src: &str| {
        let (code, msg) = load_error(src);
        assert_eq!(code, "cells-unsupported", "{msg}");
        msg
    };
    let msg = unsupported(r#"<boolean><list>1 2</list> = <list>1 2</list></boolean>"#);
    assert!(msg.contains("<list>"), "{msg}");
    let msg = unsupported(r#"<boolean><text>a</text> = a</boolean>"#);
    assert!(msg.contains("<text>"), "{msg}");
}
