//! A best fit through a repeat of several points an iteration (#5464).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn every_point_of_each_iteration_is_data() {
    let mut doc = load(
        r#"<mathInput name="n" prefill="2"/><graph><repeatForSequence name="r" length="$n" valueName="v"><point>($v, $v)</point><point>($v, $v+2)</point></repeatForSequence><bestFitLine name="l" data="$r"/></graph><p name="p">$l.equation | $l.data</p>"#,
    )
    .unwrap();
    assert_eq!(
        common::text(&doc, "p"),
        "y = x + 1 | (1, 1), (1, 3), (2, 2), (2, 4)"
    );
    common::type_into(&mut doc, "n", "3");
    assert_eq!(
        common::text(&doc, "p"),
        "y = x + 1 | (1, 1), (1, 3), (2, 2), (2, 4), (3, 3), (3, 5)"
    );
}
