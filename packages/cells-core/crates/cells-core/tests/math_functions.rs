//! Math text that calls a function or names a constant is a number where
//! math is numeric (ADR 0083): a `<number>`'s text, a point's coordinate,
//! a numeric attribute, over literals and over number cells, as the current
//! core evaluates it (`evaluate_to_constant`). A `<math>` keeps such a call
//! as written.

mod common;
use cells_core::fmath;
use common::{close, move_point, set, type_into, v};

use cells_core::testing::test_utils::load;

#[test]
fn a_function_of_a_number_cell_follows_it() {
    let mut doc = load(
        r#"<number name="t">1</number>
           <mathInput name="mi" bindValueTo="$t"/>
           <number name="s">5sin($t)</number>
           <graph><point name="P" x="cos($t)" y="sin($t)"/></graph>"#,
    )
    .unwrap();
    assert!(close(v(&doc, "s", "value"), 5.0 * fmath::sin(1f64)));
    assert!(close(v(&doc, "P", "x"), fmath::cos(1f64)));
    set(&mut doc, "t", "value", 2.0);
    assert!(close(v(&doc, "s", "value"), 5.0 * fmath::sin(2f64)));
    assert!(close(v(&doc, "P", "y"), fmath::sin(2f64)));
}

#[test]
fn a_point_with_a_function_in_a_coordinate_has_its_value_and_drags() {
    let mut doc = load(r#"<graph><point name="P">(1, 5sin(1))</point></graph>"#).unwrap();
    assert!(close(v(&doc, "P", "y"), 5.0 * fmath::sin(1f64)));
    move_point(&mut doc, "P", 3.0, 4.0);
    assert_eq!(v(&doc, "P", "x"), 3.0);
    assert_eq!(v(&doc, "P", "y"), 4.0);
}

#[test]
fn a_function_of_a_math_input_is_its_value() {
    let mut doc = load(
        r#"<mathInput name="theta" prefill="0"/>
           <graph><point name="P" x="8cos($theta)" y="8sin($theta)"/></graph>"#,
    )
    .unwrap();
    assert!(close(v(&doc, "P", "x"), 8.0));
    type_into(&mut doc, "theta", "pi/2");
    assert!(v(&doc, "P", "x").abs() < 1e-12, "{}", v(&doc, "P", "x"));
    assert!(close(v(&doc, "P", "y"), 8.0));
}

#[test]
fn a_request_through_a_function_is_dropped() {
    let mut doc = load(
        r#"<number name="t">1</number>
           <graph><point name="P" x="$t" y="sin($t)"/></graph>"#,
    )
    .unwrap();
    let out = set(&mut doc, "P", "y", 0.5);
    assert!(!out.dropped.is_empty());
    assert_eq!(v(&doc, "t", "value"), 1.0);
}
