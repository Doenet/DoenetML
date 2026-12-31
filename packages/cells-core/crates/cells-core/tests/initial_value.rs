//! A value tag's `initialValue` (COPIES-1.7, #3244): its value starts where
//! the expression is when the tag is made, and then is its own, never
//! written back; kept through a reload. With content, `copy` or `extend`,
//! which give the value too, it is an error.

mod common;

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;
use common::{move_point, set, text, v};

fn errors(doc: &cells_core::Document) -> Vec<&'static str> {
    (doc.diagnostics().iter())
        .filter(|d| d.kind == DiagnosticKind::Error)
        .map(|d| d.code)
        .collect()
}

#[test]
fn a_number_starts_at_its_initial_value_and_then_is_its_own() {
    let src = r#"<number name="x0">3</number><number name="x" initialValue="$x0"/><number name="y" initialValue="2$x0+1"/><graph><point name="P">($x, $y)</point></graph>"#;
    let mut doc = load(src).unwrap();
    assert!(errors(&doc).is_empty(), "{:?}", doc.diagnostics());
    assert_eq!((v(&doc, "x", "value"), v(&doc, "y", "value")), (3.0, 7.0));
    move_point(&mut doc, "P", 9.0, -2.0);
    assert_eq!((v(&doc, "x", "value"), v(&doc, "y", "value")), (9.0, -2.0));
    assert_eq!(v(&doc, "x0", "value"), 3.0);
    // A later change to what it started from is not read.
    let state = doc.save_state();
    let mut again = load(src).unwrap();
    again.restore_state(&state).unwrap();
    assert_eq!(
        (v(&again, "x", "value"), v(&again, "y", "value")),
        (9.0, -2.0)
    );
}

#[test]
fn a_change_to_what_it_started_from_is_not_read() {
    let src = r#"<mathInput name="mi" prefill="5"/><number name="x" initialValue="$mi"/><integer name="i" initialValue="$mi"/><math name="m" initialValue="$mi+x"/><text name="t" initialValue="$mi"/><number name="n">2</number><math name="k" initialValue="$n+1"/><graph><point name="K">($k, 0)</point></graph>"#;
    let mut doc = load(src).unwrap();
    assert!(errors(&doc).is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(text(&doc, "x"), "5");
    assert_eq!(text(&doc, "i"), "5");
    assert_eq!(text(&doc, "m"), "5 + x");
    assert_eq!(text(&doc, "t"), "5");
    common::type_into(&mut doc, "mi", "7");
    assert_eq!(text(&doc, "x"), "5");
    assert_eq!(text(&doc, "i"), "5");
    assert_eq!(text(&doc, "m"), "5 + x");
    assert_eq!(text(&doc, "t"), "5");
    assert_eq!(text(&doc, "k"), "2 + 1");
    move_point(&mut doc, "K", 6.0, 0.0);
    assert_eq!((text(&doc, "k"), text(&doc, "n")), ("6".into(), "2".into()));
}

#[test]
fn a_boolean_starts_at_its_initial_value() {
    let src = r#"<booleanInput name="bi" prefill="true"/><boolean name="b" initialValue="$bi"/><boolean name="c" initialValue="not $bi"/>"#;
    let mut doc = load(src).unwrap();
    assert!(errors(&doc).is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        (text(&doc, "b"), text(&doc, "c")),
        ("true".into(), "false".into())
    );
    set(&mut doc, "bi", "value", 0.0);
    assert_eq!(text(&doc, "bi"), "false");
    assert_eq!(
        (text(&doc, "b"), text(&doc, "c")),
        ("true".into(), "false".into())
    );
}

#[test]
fn content_copy_or_extend_with_initial_value_is_an_error() {
    for src in [
        r#"<number name="x0">3</number><p name="p"><number initialValue="$x0">5</number></p>"#,
        r#"<number name="x0">3</number><p name="p"><number copy="$x0" initialValue="$x0"/></p>"#,
        r#"<number name="x0">3</number><p name="p"><number extend="$x0" initialValue="4"/></p>"#,
    ] {
        let doc = load(src).unwrap();
        assert_eq!(errors(&doc), ["cells-banned"], "{src}");
        assert_eq!(text(&doc, "x0"), "3", "{src}");
    }
}

#[test]
fn a_module_starts_a_value_from_its_attribute_and_it_changes_on_its_own() {
    let src = r#"<number name="initial">3</number><module name="m"><moduleAttributes><number name="x0">5</number></moduleAttributes><number name="x" initialValue="$x0"/><graph><point name="P">($x, 0)</point></graph></module><module name="m2" copy="$m" x0="$initial"/>"#;
    let mut doc = load(src).unwrap();
    assert!(errors(&doc).is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        (text(&doc, "m.x"), text(&doc, "m2.x")),
        ("5".into(), "3".into())
    );
    move_point(&mut doc, "m2.P", 9.0, 0.0);
    assert_eq!(
        (text(&doc, "m.x"), text(&doc, "m2.x")),
        ("5".into(), "9".into())
    );
    assert_eq!(text(&doc, "initial"), "3");
    let state = doc.save_state();
    let mut again = load(src).unwrap();
    again.restore_state(&state).unwrap();
    assert_eq!(text(&again, "m2.x"), "9");
}
