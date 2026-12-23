//! A coordinate computed from one that is no number is new math each time
//! its value changes (ADR 0139, decision 5). The engine never reclaims a
//! handle but keeps one per distinct expression, so a long drag over the
//! same values grows it by one expression per distinct value, not per step.

use cells_core::program::symbolic_handle;
use cells_core::sym::Handle;
use cells_core::testing::prop_value as value;
use cells_core::testing::request_prop as request;
use cells_core::testing::test_utils::load;

const DOC: &str = r#"<number name="n">1</number>
<graph><vector name="v" tail="(a,1)">($n, 2)</vector></graph>"#;

fn head_x(doc: &cells_core::Document) -> String {
    let x = value(doc, "v.headX");
    let h = symbolic_handle(x).expect("the head is math");
    doc.math.engine.text(Handle::new(h))
}

#[test]
fn a_long_drag_over_the_same_values_does_not_grow_the_engine() {
    let mut doc = load(DOC).unwrap();
    assert_eq!(head_x(&doc), "a + 1");
    let positions = [2.0, 3.0, 4.0, 5.0, 6.0];
    // One pass makes the math of each position once.
    for &n in &positions {
        request(&mut doc, "n.value", n);
    }
    let after_one = doc.math.engine.len();
    for _ in 0..500 {
        for &n in &positions {
            request(&mut doc, "n.value", n);
        }
    }
    assert_eq!(head_x(&doc), "a + 6");
    assert_eq!(
        doc.math.engine.len(),
        after_one,
        "2,500 steps over 5 values"
    );
}

#[test]
fn each_new_value_is_one_expression() {
    let mut doc = load(DOC).unwrap();
    let before = doc.math.engine.len();
    for k in 0..100 {
        request(&mut doc, "n.value", 10.0 + f64::from(k));
    }
    assert_eq!(head_x(&doc), "a + 109");
    let grown = doc.math.engine.len() - before;
    assert!(grown <= 100, "100 new values made {grown} expressions");
}
