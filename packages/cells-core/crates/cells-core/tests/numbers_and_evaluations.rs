//! Numbers and evaluations as the current core computes them (ADR 0095):
//! a negative base to a power with an odd denominator is the real root,
//! a numeric function at a pole is an infinity, an evaluation shows its
//! value as its function says, and a point constrained to an
//! interpolated function rides it.

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load;
use common::set;

fn text(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn a_negative_base_to_an_odd_root_is_real() {
    let doc = load(
        r#"<number name="n1">(-8)^(1/3)</number>
           <number name="n2">(-27)^(-2/3)</number>
           <number name="n3">(-32)^(3/5)</number>
           <number name="n4">(-4)^(1/2)</number>"#,
    )
    .unwrap();
    assert_eq!(doc.value("n1", "value"), Some(-2.0));
    assert!((doc.value("n2", "value").unwrap() - 1.0 / 9.0).abs() < 1e-14);
    assert!((doc.value("n3", "value").unwrap() + 8.0).abs() < 1e-12);
    assert!(doc.value("n4", "value").unwrap().is_nan());
}

#[test]
fn a_numeric_function_at_a_pole_is_infinite() {
    let doc = load(
        r#"<function name="f1" symbolic="false">1/x</function>
           <function name="f2" symbolic="false">1/(-x)</function>
           <function name="f5" symbolic="false">1/(x(x-1))</function>
           <p name="a"><evaluate function="$f1" input="0" /></p>
           <p name="b"><evaluate function="$f2" input="0" /></p>
           <p name="c"><evaluate function="$f5" input="0" /></p>
           <p name="d"><evaluate function="$f5" input="1" /></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "a"), "∞");
    assert_eq!(text(&doc, "b"), "-∞");
    assert_eq!(text(&doc, "c"), "-∞");
    assert_eq!(text(&doc, "d"), "∞");
}

#[test]
fn an_evaluation_shows_its_value_as_its_function_says() {
    let doc = load(
        r#"<function displayDigits="5" name="f1" symbolic="false">100sin(x)</function>
           <function displayDecimals="4" name="f2" symbolic="false">100sin(x)</function>
           <function name="f4" symbolic="false">100sin(x)</function>
           <p name="p1"><evaluate function="$f1" input="1" /></p>
           <p name="p2"><evaluate function="$f2" input="1" /></p>
           <p name="p4"><evaluate function="$f4" input="1" /></p>
           <p name="p6"><evaluate function="$f1" input="1" displayDigits="6" /></p>"#,
    )
    .unwrap();
    assert_eq!(text(&doc, "p1"), "84.147");
    assert_eq!(text(&doc, "p2"), "84.1471");
    assert_eq!(text(&doc, "p4"), "84.15");
    assert_eq!(text(&doc, "p6"), "84.1471");
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_point_constrained_to_an_interpolated_function_rides_it() {
    let mut doc = load(
        r#"<function maxima="(5,6)" through="(0,5) (8,4)" name="f" />
           <graph><point x="1" y="2" name="P"><constrainTo>$f</constrainTo></point></graph>
           <p name="v">$$f(1)</p>"#,
    )
    .unwrap();
    let y = |doc: &Document| doc.value("P", "y").unwrap();
    assert_eq!(text(&doc, "v"), "5.36");
    assert!((y(&doc) - 5.36).abs() < 1e-9);
    set(&mut doc, "P", "x", 5.0);
    assert!((y(&doc) - 6.0).abs() < 1e-9);
    assert_eq!(reference::check(&doc), None);
}
