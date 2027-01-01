//! A control of a curve by two indices a reader sets (#5265).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn both_indices_are_followed() {
    let mut doc = load(
        r#"<p><mathInput name="m" prefill="2"/><mathInput name="n" prefill="1"/></p><graph><curve name="c" through="(1,2) (3,4) (-5,6)"><bezierControls>(3,1) (-1,5) (5,3)</bezierControls></curve></graph><p name="p">$c.controlVectors[$m][$n]; $c.controlPoints[$m][$n]; $c.controlVectors[2][$n][2]</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "(-1, 5); (2, 9); 5");
    common::type_into(&mut doc, "n", "2");
    assert_eq!(common::text(&doc, "p"), "(1, -5); (4, -1); -5");
    common::type_into(&mut doc, "m", "3");
    assert_eq!(common::text(&doc, "p"), "(-5, -3); (-10, 3); -5");
    common::type_into(&mut doc, "n", "3");
    assert_eq!(common::text(&doc, "p"), "＿; ＿; ＿");
}
