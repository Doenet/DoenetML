//! An element written where a value is read (ADR 0113, PLACEMENT-1.1 and VALUES-1.1
//! of the principles): it is its value written there, as a reference to
//! it would be. It follows the element's value, takes a write as a
//! reference does, and is not drawn on its own.

mod common;
use common::*;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_error};

fn text(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

fn warned(doc: &Document, code: &str) -> bool {
    doc.diagnostics().iter().any(|d| d.code == code)
}

/// Inside math, a `<number>`, an operator: its value there; `hide` does
/// not pass into a value position (VALUES-2.2).
#[test]
fn an_element_inside_math_is_its_value() {
    let doc = load(
        r#"<p name="p"><math name="m">x<math>y</math> + <math>z</math></math></p>
           <math name="h"><number hide>5</number>+x</math>
           <number name="n">2<number>3</number></number>
           <sum name="s"><number>2</number> <math>3</math></sum>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "m"), "x y + z");
    assert_eq!(text(&doc, "h"), "5 + x");
    assert_eq!(v(&doc, "n", "value"), 6.0);
    assert_eq!(v(&doc, "s", "value"), 5.0);
    // Drawn as its value, not as its own children.
    assert_eq!(text(&doc, "p"), "x y + z");
    assert_eq!(reference::check(&doc), None);
}

/// A boolean in math is a type mix, as `$b` is (VALUES-1.4).
#[test]
fn a_boolean_inside_math_is_a_type_mix_as_a_reference_is() {
    let doc = load(r#"<math name="m"><boolean>true</boolean>+1</math>"#).unwrap();
    assert_eq!(text(&doc, "m"), "＿ + 1");
    assert!(warned(&doc, "doenet-w0203"));
}

/// It follows the element's value as it changes.
#[test]
fn it_follows_the_element() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="2"/>
           <math name="m"><math>$mi</math> + 1</math>
           <boolean name="b"><math>$mi</math> = 2</boolean>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "b", "value"), 1.0);
    type_into(&mut doc, "mi", "y");
    assert_eq!(text(&doc, "m"), "y + 1");
    assert_eq!(v(&doc, "b", "value"), 0.0);
}

/// Inside a `<boolean>` and a condition: compared as its value; a text is
/// compared as a text.
#[test]
fn an_element_inside_a_boolean_is_its_value() {
    let doc = load(
        r#"<boolean name="a"><math>x+1</math> = <math>1+x</math></boolean>
           <boolean name="b"><number>2</number> > 1</boolean>
           <boolean name="c"><text>a</text> = a</boolean>
           <boolean name="d"><boolean>true</boolean></boolean>"#,
    )
    .unwrap();
    for name in ["a", "b", "c", "d"] {
        assert_eq!(v(&doc, name, "value"), 1.0, "{name}");
    }
}

/// No element-wise operation on lists: a list written in a condition
/// stays refused (decided), and so does a `<hasSameFactoring>` in a when.
#[test]
fn a_list_in_a_condition_stays_refused() {
    let (code, message) = load_error(r#"<boolean><list>1 2</list> = <list>1 2</list></boolean>"#);
    assert_eq!(code, "cells-unsupported");
    assert!(message.contains("<list>"), "{message}");
}

/// A point's coordinates: a named element there is a component of the
/// point, read as `$m1` is, and a drag writes through it.
#[test]
fn a_points_coordinate_writes_through_an_element() {
    let mut doc = load(
        r#"<graph><point name="P">(<math name="a">1</math>, <math name="b">2</math>+1)</point></graph>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "P", "x"), 1.0);
    assert_eq!(v(&doc, "P", "y"), 3.0);
    move_point(&mut doc, "P", 4.0, 5.0);
    assert_eq!(v(&doc, "a", "value"), 4.0);
    assert_eq!(v(&doc, "b", "value"), 4.0);
    assert_eq!(v(&doc, "P", "y"), 5.0);
}

/// Inside a `<when>`: its value, and a `$mi` inside it is the answer's
/// response as one written in the when is, so the credit is the
/// submitted value's.
#[test]
fn an_element_inside_a_when_reads_the_response() {
    let mut doc = load(
        r#"<mathInput name="mi"/>
           <answer name="a"><award><when><math>$mi</math> = <math>x</math></when></award></answer>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    type_into(&mut doc, "mi", "x");
    assert_eq!(doc.value("a", "creditAchieved"), Some(0.0));
    doc.submit(a);
    assert_eq!(doc.value("a", "creditAchieved"), Some(1.0));
    type_into(&mut doc, "mi", "y");
    assert_eq!(doc.value("a", "creditAchieved"), Some(1.0));
    doc.submit(a);
    assert_eq!(doc.value("a", "creditAchieved"), Some(0.0));
}

/// An answer's content: `<answer><math>x</math>+<math>y</math></answer>`
/// compares `x + y`, the elements not drawn; the elements decide its type
/// as the current core's do.
#[test]
fn an_answers_content_may_hold_elements() {
    let mut doc = load(r#"<answer name="a"><math>x</math>+<math>y</math></answer>"#).unwrap();
    let a = doc.resolve_path("a").unwrap();
    let mi = doc.answer_inputs(a)[0];
    let h = doc.parse_math("y+x").unwrap();
    doc.request(&[cells_core::Request {
        cell: doc.comp_cells(mi)[cells_core::components::prop::math_input::EXPR],
        value: h,
    }]);
    doc.submit(a);
    assert_eq!(doc.value("a", "creditAchieved"), Some(1.0));
    assert_eq!(text(&doc, "a"), "y + x");
}

/// An input's element child binds it, as a reference child does, and a
/// write to the input lands on it.
#[test]
fn an_inputs_element_child_binds_it() {
    let mut doc = load(
        r#"<p name="p"><mathInput name="a2"><number name="a">1</number><label>a</label></mathInput></p>
           <booleanInput name="b"><boolean>true</boolean><label>b</label></booleanInput>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "a2", "value"), 1.0);
    assert_eq!(v(&doc, "b", "value"), 1.0);
    set(&mut doc, "a2", "value", 4.0);
    assert_eq!(v(&doc, "a", "value"), 4.0);
    assert_eq!(reference::check(&doc), None);
}

/// A written input is never its value (REFERENCES-1.11): one inside
/// math or a `<number>` is `doenet-e0100` at the input, and the tag is
/// made without it, where its reference is its value.
#[test]
fn a_written_input_is_not_its_value() {
    for (src, expr) in [
        (r#"<math name="v"><mathInput prefill="3"/>+1</math>"#, None),
        (
            r#"<number name="v"><mathInput prefill="3"/></number>"#,
            Some(f64::NAN),
        ),
    ] {
        let doc = load(src).unwrap();
        let errors: Vec<_> = doc
            .diagnostics()
            .iter()
            .filter(|d| d.kind == cells_core::DiagnosticKind::Error)
            .collect();
        assert_eq!(errors.len(), 1, "{src}: {errors:?}");
        assert_eq!(errors[0].code, "doenet-e0100", "{src}");
        assert!(
            errors[0].message.contains("This `<mathInput>` is an input"),
            "{}",
            errors[0].message
        );
        // The tag is built, around the input's place.
        assert!(doc.resolve_path("v").is_some(), "{src}");
        if let Some(want) = expr {
            assert!(
                doc.value("v", "value")
                    .is_some_and(|v| v.is_nan() == want.is_nan()),
                "{src}"
            );
        }
    }
}

/// An award's content may hold elements, each read as a reference to it.
#[test]
fn an_awards_content_may_hold_elements() {
    let mut doc = load(
        r#"<answer name="a"><mathInput name="mi"><label>m</label></mathInput>
           <award><math>x</math>+<math>y</math></award></answer>"#,
    )
    .unwrap();
    let a = doc.resolve_path("a").unwrap();
    type_into(&mut doc, "mi", "y+x");
    doc.submit(a);
    assert_eq!(doc.value("a", "creditAchieved"), Some(1.0));
}

/// An element compared as a text in a condition (`<extractMathOperator>`
/// beside `$add`) is read by its type, as a `$ref` is by its referent's:
/// it loads, where reading it as a macro's path panicked.
#[test]
fn an_element_compared_as_a_text_in_a_condition() {
    let doc = load(
        r#"<text name="add">+</text><math name="m">x+1</math>
           <boolean name="b"><extractMathOperator>$m</extractMathOperator> = $add</boolean>
           <boolean name="c">(<extractMathOperator>$m</extractMathOperator> = $add) and true</boolean>"#,
    )
    .unwrap();
    assert_eq!(v(&doc, "b", "value"), 1.0);
    assert_eq!(v(&doc, "c", "value"), 1.0);
}
