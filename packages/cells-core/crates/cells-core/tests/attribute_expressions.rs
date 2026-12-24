//! An attribute that takes a number or a boolean takes a math (ADR 0113,
//! ATTRIBUTES-1.1 to ATTRIBUTES-1.3 of the principles): an expression over references is
//! recomputed from them; a number's takes a write as a `<math>` does, a
//! boolean's none. Text that is no number stays an error.

mod common;
use common::*;

use cells_core::testing::reference;
use cells_core::testing::test_utils::load;

/// A number attribute: an expression over references is recomputed, and
/// plain text is a number as math reads it.
#[test]
fn a_number_attribute_takes_an_expression() {
    let mut doc = load(
        r#"<mathInput name="a" prefill="3"><label>a</label></mathInput>
           <graph name="g" xMin="$a+1" xMax="2$a+10" description="g"/>
           <graph name="w" xMin="-1e308" xMax="1e308" description="w"/>
           <number name="n" displayDigits="$a-1">3.14159265</number>"#,
    )
    .unwrap();
    assert_eq!(doc.value("g", "xMin"), Some(4.0));
    assert_eq!(doc.value("g", "xMax"), Some(16.0));
    assert_eq!(doc.value("w", "xMin"), Some(-1e308));
    assert_eq!(doc.rendered_text(doc.resolve_path("n").unwrap()), "3.1");
    type_into(&mut doc, "a", "5");
    assert_eq!(doc.value("g", "xMin"), Some(6.0));
    assert_eq!(doc.rendered_text(doc.resolve_path("n").unwrap()), "3.142");
    assert_eq!(reference::check(&doc), None);
}

/// A write to it lands on the one changeable reference it is linear in
/// (ATTRIBUTES-1.3, INTERACTION-1.3).
#[test]
fn a_number_attributes_expression_takes_a_write() {
    let mut doc = load(
        r#"<number name="a">3</number>
           <graph name="g" xMin="$a+1" description="g"/>"#,
    )
    .unwrap();
    set(&mut doc, "g", "xMin", -10.0);
    assert_eq!(v(&doc, "a", "value"), -11.0);
    assert_eq!(doc.value("g", "xMin"), Some(-10.0));
}

/// A credit written as an expression is recomputed from it.
#[test]
fn a_credit_may_be_an_expression() {
    let mut doc = load(
        r#"<number name="a">0.2</number>
           <answer name="ans"><award credit="2$a"><when>true</when></award></answer>"#,
    )
    .unwrap();
    let ans = doc.resolve_path("ans").unwrap();
    doc.submit(ans);
    assert_eq!(doc.value("ans", "creditAchieved"), Some(0.4));
}

/// A boolean attribute written as an expression is a condition, as a
/// `<boolean>`'s content is, and follows its references.
#[test]
fn a_boolean_attribute_takes_a_condition() {
    let mut doc = load(
        r#"<booleanInput name="h"><label>h</label></booleanInput>
           <mathInput name="a" prefill="3"><label>a</label></mathInput>
           <p name="p" hide="!$h">x</p>
           <p name="q" hide="$a > 2">y</p>
           <conditionalContent name="c" condition="true" hide="not $h">z</conditionalContent>
           <cumulativeSum name="cum" hide="$a = 3 and $h">1 2</cumulativeSum>"#,
    )
    .unwrap();
    assert_eq!(doc.value("p", "hide"), Some(1.0));
    assert_eq!(doc.value("q", "hide"), Some(1.0));
    assert_eq!(doc.value("c", "hide"), Some(1.0));
    assert_eq!(doc.value("cum", "hide"), Some(0.0));
    set(&mut doc, "h", "value", 1.0);
    type_into(&mut doc, "a", "1");
    assert_eq!(doc.value("p", "hide"), Some(0.0));
    assert_eq!(doc.value("q", "hide"), Some(0.0));
    assert_eq!(doc.value("c", "hide"), Some(0.0));
    assert_eq!(doc.value("cum", "hide"), Some(0.0));
    type_into(&mut doc, "a", "3");
    assert_eq!(doc.value("cum", "hide"), Some(1.0));
    assert_eq!(reference::check(&doc), None);
}

/// A flag that holds an element (`fixed`, `fixLocation`) written as an
/// expression holds it while the condition does, on the element and on
/// what sits inside one that wrote it.
#[test]
fn a_hold_flag_takes_a_condition() {
    let mut doc = load(
        r#"<mathInput name="a" prefill="3"><label>a</label></mathInput>
           <math name="m" fixed="$a > 2">5</math>
           <graph description="g" fixLocation="$a = 3"><point name="P">(1, 2)</point></graph>"#,
    )
    .unwrap();
    assert_eq!(doc.value("m", "fixed"), Some(1.0));
    assert_eq!(doc.value("P", "fixLocation"), Some(1.0));
    type_into(&mut doc, "a", "1");
    assert_eq!(doc.value("m", "fixed"), Some(0.0));
    assert_eq!(doc.value("P", "fixLocation"), Some(0.0));
    move_point(&mut doc, "P", 4.0, 5.0);
    assert_eq!(v(&doc, "P", "x"), 4.0);
}

/// A credit written as text that is no number is a warning at it, and
/// the award gives 0 (`doenet-w0271`, #3734). Written empty, the credit
/// is read as not written, with a warning at it (DIAGNOSTICS-2.8).
#[test]
fn a_credit_that_is_no_number_is_a_warning() {
    let doc = load(r#"<answer><award credit="abc"><when>true</when></award></answer>"#).unwrap();
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert!(codes.contains(&"doenet-w0271"), "{codes:?}");
    assert!(!codes.contains(&"cells-bad-attribute-value"), "{codes:?}");
    let doc = load(r#"<answer><award credit=""><when>true</when></award></answer>"#).unwrap();
    let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert!(codes.contains(&"doenet-e0072"), "{codes:?}");
    assert!(!codes.contains(&"cells-bad-attribute-value"), "{codes:?}");
    // A math input's binding written as an expression is that math
    // (CORE-REQUESTS row 168): no error.
    let doc = load(
        r#"<number name="a">1</number><mathInput bindValueTo="$a+1"><label>m</label></mathInput>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code != "cells-unsupported"),
        "{:?}",
        doc.diagnostics()
    );
}

/// A list attribute's items may be expressions (`xs="2$n+1 1"`); spaces
/// around an operator between operands, or inside brackets, do not end
/// an item, and a drag writes through each.
#[test]
fn a_list_attributes_items_may_be_expressions() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"><label>n</label></mathInput>
           <graph description="g">
             <point name="C" xs="2$n+1 1"/>
             <point name="E" xs="$n -$n"/>
             <point name="F" xs="$n - 1 ( $n + 1 )"/>
           </graph>"#,
    )
    .unwrap();
    assert_eq!((v(&doc, "C", "x"), v(&doc, "C", "y")), (5.0, 1.0));
    assert_eq!((v(&doc, "E", "x"), v(&doc, "E", "y")), (2.0, -2.0));
    assert_eq!((v(&doc, "F", "x"), v(&doc, "F", "y")), (1.0, 3.0));
    move_point(&mut doc, "C", 11.0, 4.0);
    assert_eq!(v(&doc, "n", "value"), 5.0);
    assert_eq!((v(&doc, "C", "x"), v(&doc, "C", "y")), (11.0, 4.0));
    // An item that is no number is its math, as in the content.
    let doc = load(r#"<p name="p"><point xs="x 1"/></p>"#).unwrap();
    assert_eq!(text(&doc, "p"), "(x, 1)");
}

/// A math input whose binding or content reads a math in error is a math
/// input bound to a blank, never an error itself (ADR 0141's check reads
/// what is written, not the referent's type).
#[test]
fn a_math_input_reading_a_math_in_error_stays_an_input() {
    use cells_core::components::ComponentType;
    let doc = load(
        r#"<math name="m">1, 2</math><mathInput name="bound" bindValueTo="$m"/><graph><m name="mm" fixLocation>x</m></graph><math name="hm">$mm</math><mathInput name="im">$hm</mathInput>"#,
    )
    .unwrap();
    for name in ["bound", "im"] {
        let c = doc.resolve_path(name).unwrap();
        assert_eq!(doc.component_type(c), ComponentType::MathInput, "{name}");
    }
}
