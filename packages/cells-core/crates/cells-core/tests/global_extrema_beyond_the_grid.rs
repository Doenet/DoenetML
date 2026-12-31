//! function.global-extrema (#5269): a function's global extrema where the
//! domain has no end or a pole, and each one's location and value.

use cells_core::testing::test_utils::load;

mod common;

fn shows(src: &str) -> String {
    common::text(&load(src).unwrap(), "p")
}

#[test]
fn an_unbounded_end_gives_the_limit_there() {
    assert_eq!(
        shows(
            r#"<function name="a">x^3</function><p name="p">$a.globalMinimum[2] $a.globalMaximum[2]|$a.globalInfimum|$a.globalSupremum</p>"#
        ),
        "＿ ＿|(-∞, -∞)|(∞, ∞)"
    );
    assert_eq!(
        shows(
            r#"<function name="c">x^2/(1+x^2)</function><p name="p">$c.globalMinimum|$c.globalMaximum[2]|$c.globalSupremum[2]</p>"#
        ),
        "(0, 0)|＿|1"
    );
    assert_eq!(
        shows(
            r#"<function name="d" domain="(0,infinity)">1/x</function><p name="p">$d.globalInfimum|$d.globalSupremum</p>"#
        ),
        "(∞, 0)|(0, ∞)"
    );
}

#[test]
fn a_pole_has_no_greatest_or_least_value() {
    assert_eq!(
        shows(
            r#"<function name="a">1/x</function><function name="b">1/x^2</function><p name="p">$a.globalMinimum[2] $a.globalInfimum[2] $a.globalSupremum[2]|$b.globalMaximum[2] $b.globalInfimum[2] $b.globalSupremum[2]</p>"#
        ),
        "＿ -∞ ∞|＿ 0 ∞"
    );
}

#[test]
fn a_bounded_formula_keeps_its_values() {
    assert_eq!(
        shows(
            r#"<function name="s">sin(x)</function><function name="a">2-(x-1.0131)^100</function><p name="p">$s.globalMinimum[2]|$a.globalMaximum[2]</p>"#
        ),
        "-1|2"
    );
}

#[test]
fn each_location_and_value_is_a_number_or_a_blank() {
    assert_eq!(
        shows(
            r#"<function name="g" domain="[0,2)">x^2</function><p name="p">$g.globalMinimumLocation $g.globalMinimumValue|$g.globalMaximumLocation $g.globalMaximumValue|$g.globalSupremumLocation $g.globalSupremumValue <sum>$g.globalMaximumValue 5</sum></p>"#
        ),
        "0 0|＿ ＿|2 4 ＿"
    );
}
