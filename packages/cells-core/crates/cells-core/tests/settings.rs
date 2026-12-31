//! Presentation settings written as a text (ADR 0089, ADR 0100): a label's
//! position, a graph's axis labels and its grid. A literal is read as the
//! current core reads an attribute with valid values, trimmed and
//! lower-cased, an invalid one its default with a warning; a reference to
//! a text (or a boolean) is read in the tick (`SymKind::TextChoice`).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load_unpruned;

/// Types `s` into text input `name`.
fn type_into(doc: &mut Document, name: &str, s: &str) {
    let cell = doc.cell(name, "value").unwrap();
    let value = doc.intern(s);
    doc.request(&[cells_core::Request { cell, value }]);
}

fn text(doc: &Document, path: &str, prop: &str) -> String {
    doc.text_value(doc.cell(path, prop).unwrap())
}

#[test]
fn a_label_position_is_a_setting() {
    let doc = load_unpruned(
        r#"<graph name="g" xLabelPosition=" Left " grid>
      <point name="p" labelPosition="LowerLeft"/>
      <point name="q"/>
      <line name="l" through="(1,2) (3,4)"/>
      <point name="bad" labelPosition="middle"/>
      <point name="copy" extend="$p"/>
    </graph>
    <textInput name="ti" labelPosition="end"/>
    <booleanInput name="bi"/>
    <mathInput name="mi" labelPosition="right"/>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p", "labelPosition"), "lowerleft");
    assert_eq!(text(&doc, "q", "labelPosition"), "upperright");
    // A copy keeps its referent's.
    assert_eq!(text(&doc, "copy", "labelPosition"), "lowerleft");
    assert_eq!(text(&doc, "l", "labelPosition"), "center");
    // Invalid: its default.
    assert_eq!(text(&doc, "bad", "labelPosition"), "upperright");
    assert_eq!(text(&doc, "g", "xLabelPosition"), "left");
    assert_eq!(text(&doc, "g", "yLabelPosition"), "top");
    assert_eq!(text(&doc, "g", "grid"), "medium");
    assert_eq!(text(&doc, "ti", "labelPosition"), "end");
    assert_eq!(text(&doc, "bi", "labelPosition"), "end");
    // A physical value reads as the logical one.
    assert_eq!(text(&doc, "mi", "labelPosition"), "end");
}

#[test]
fn a_setting_follows_a_text_or_a_boolean() {
    let mut doc = load_unpruned(
        r#"<textInput name="pos" prefill="upperLeft"/>
    <graph name="g" grid="$ti"><point name="p" labelPosition="$pos"/></graph>
    <textInput name="ti"/>
    <booleanInput name="b"/>
    <graph name="g2" grid="$b"/>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p", "labelPosition"), "upperleft");
    assert_eq!(text(&doc, "g", "grid"), "none");
    assert_eq!(text(&doc, "g2", "grid"), "none");
    // A text of `true` is none of the words (ATTRIBUTES-1.4, #5711).
    for (typed, want) in [("  Dense", "dense"), ("true", "none"), ("hello", "none")] {
        type_into(&mut doc, "ti", typed);
        assert_eq!(text(&doc, "g", "grid"), want, "{typed}");
    }
    type_into(&mut doc, "pos", "bottom");
    assert_eq!(text(&doc, "p", "labelPosition"), "bottom");
    type_into(&mut doc, "pos", "nowhere");
    assert_eq!(text(&doc, "p", "labelPosition"), "upperright");
    let b = doc.cell("b", "value").unwrap();
    doc.request(&[cells_core::Request {
        cell: b,
        value: 1.0,
    }]);
    assert_eq!(text(&doc, "g2", "grid"), "medium");
}

#[test]
fn a_grid_of_a_lone_math_reference_is_a_type_mix() {
    // A lone reference is read as a text; one to a math is none of the
    // grid's words: a type mix at the reference, and the grid read as not
    // written (ATTRIBUTES-1.4, VALUES-1.4, #5713; a warning, #3311).
    let doc = load_unpruned(r#"<mathInput name="m"/><graph name="g" grid="$m"/>"#).unwrap();
    let mixes: Vec<_> = (doc.diagnostics().iter())
        .filter(|d| d.code == "doenet-w0203")
        .collect();
    assert!(
        mixes.len() == 1 && mixes[0].message.contains("grid"),
        "{mixes:?}"
    );
    assert_eq!(text(&doc, "g", "grid"), "none");
}

/// A bare reference to a choice input is the text of its choice (ADR
/// 0077, amended), so a setting follows what a student chooses.
#[test]
fn a_setting_follows_a_choice_input() {
    let mut doc = load_unpruned(
        r#"<graph><line name="l" through="(1,2) (3,4)" labelPosition="$pos"/></graph>
    <choiceInput inline name="pos"><choice>upperRight</choice><choice>upperLeft</choice></choiceInput>"#,
    )
    .unwrap();
    // None chosen is the empty text, which is no position: the default.
    assert_eq!(text(&doc, "l", "labelPosition"), "center");
    let cell = doc.cell("pos", "selectedIndex").unwrap();
    doc.request(&[cells_core::Request { cell, value: 2.0 }]);
    assert_eq!(text(&doc, "l", "labelPosition"), "upperleft");
}
