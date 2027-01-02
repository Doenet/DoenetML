//! A numerical function is NaN where its formula is `0/0` (#5288), and an
//! interpolated one has an extremum at each point given as one, however far
//! they are (#5227).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn zero_over_zero_is_nan_and_a_pole_is_not() {
    let doc = load(
        r#"<setup><function name="z" symbolic="false">x/x</function><function name="k" symbolic="false">0/x</function><function name="u" symbolic="false">1/x</function></setup><p name="p">$$z(0) $$k(0) $$u(0) $$z(2) $$k(2)</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "NaN NaN ∞ 1 0");
}

#[test]
fn extrema_far_from_0_are_found() {
    let doc = load(
        r#"<setup><function name="f" minima="(-7,7)" maxima="(120,9)"/><function name="g" minima="(500,1)" maxima="(-300,7)"/></setup><p name="p">$f.minima $f.maxima $g.minima $g.maxima</p>"#,
    )
    .unwrap();
    assert_eq!(
        common::text(&doc, "p"),
        "(-7, 7) (120, 9) (500, 1) (-300, 7)"
    );
}

/// What has no value has none to the power 0 (VALUES-2.3, #5840).
#[test]
fn nan_to_the_power_0_is_nan() {
    let doc = load(
        r#"<mathInput name="i"/><p name="p"><number><number>0^0</number>^0</number> <number>1^<number>0/0</number></number> [<number>$i^0</number>]</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "NaN NaN [＿]");
}
