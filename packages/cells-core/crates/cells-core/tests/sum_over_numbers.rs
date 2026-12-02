//! A summing or multiplying operator over operands that are numbers as it
//! runs gives the number (ADR 0095), even where ADR 0043's static rule
//! typed it symbolic for a reference that could hold an expression; an
//! operand that is no number keeps the expression, and `forceSymbolic`
//! keeps it always.

mod common;

use cells_core::Document;
use cells_core::testing::reference;
use cells_core::testing::test_utils::load;
use common::type_into;

/// The expression `name` holds, or `None` when it is numeric.
fn expr(doc: &Document, name: &str) -> Option<String> {
    let cell = doc.cell(name, "expr").unwrap();
    (!doc.cells[cell.index()].is_nan()).then(|| doc.math_text(cell))
}

fn value(doc: &Document, name: &str) -> f64 {
    doc.value(name, "value").unwrap()
}

#[test]
fn a_sum_over_numbers_is_the_number() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="5"><label>m</label></mathInput>
           <sum name="s">1 $mi 2</sum>
           <product name="p">2 $mi</product>
           <mean name="me">1 $mi</mean>
           <sum name="fs" forceSymbolic>1 $mi 2</sum>
           <sum name="w"><math>6/2</math> $mi</sum>"#,
    )
    .unwrap();
    assert_eq!(expr(&doc, "s").as_deref(), Some("8"));
    assert_eq!(value(&doc, "s"), 8.0);
    assert_eq!(expr(&doc, "p").as_deref(), Some("10"));
    assert_eq!(expr(&doc, "me").as_deref(), Some("3"));
    // Forced symbolic, and an operand that is no number as written, keep
    // the expression.
    assert_eq!(expr(&doc, "fs").as_deref(), Some("1 + 5 + 2"));
    assert_eq!(expr(&doc, "w").as_deref(), Some("6/2 + 5"));
    assert_eq!(value(&doc, "w"), 8.0);
    // An operand that becomes an expression makes the sum one.
    type_into(&mut doc, "mi", "x");
    assert_eq!(expr(&doc, "s").as_deref(), Some("1 + x + 2"));
    assert!(value(&doc, "s").is_nan());
    assert_eq!(expr(&doc, "p").as_deref(), Some("2 x"));
    type_into(&mut doc, "mi", "-3");
    assert_eq!(expr(&doc, "s").as_deref(), Some("0"));
    assert_eq!(expr(&doc, "p").as_deref(), Some("-6"));
    assert_eq!(reference::check(&doc), None);
}

#[test]
fn a_running_sum_over_numbers_is_numbers() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="5"><label>m</label></mathInput>
           <cumulativeSum name="c">1 $mi 2</cumulativeSum>
           <p name="pc">$c</p>"#,
    )
    .unwrap();
    let text = |doc: &Document| doc.rendered_text(doc.resolve_path("pc").unwrap());
    assert_eq!(text(&doc), "1, 6, 8");
    type_into(&mut doc, "mi", "y");
    assert_eq!(text(&doc), "1, 1 + y, 1 + y + 2");
    assert_eq!(reference::check(&doc), None);
}
