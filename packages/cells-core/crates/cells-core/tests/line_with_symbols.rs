//! A line given a slope that is no number has no second point to show.

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn a_slope_that_is_a_symbol_gives_a_blank_second_point() {
    let doc =
        load(r#"<line name="l" through="(a,b)" slope="m"/><p name="p">$l.points</p>"#).unwrap();
    assert_eq!(common::text(&doc, "p"), "(a, b), ＿");
}
