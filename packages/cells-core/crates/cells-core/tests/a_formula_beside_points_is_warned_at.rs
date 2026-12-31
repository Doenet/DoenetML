//! function.interpolated (#5870): a formula a `<function>` writes beside the
//! points it is given by is ignored, with a warning, wherever the function
//! is planned.

use cells_core::testing::test_utils::load;

fn warnings(source: &str) -> usize {
    (load(source).unwrap().diagnostics().iter())
        .filter(|d| d.code == "cells-function-formula-ignored")
        .count()
}

#[test]
fn each_way_of_giving_points_warns_and_no_points_or_no_formula_does_not() {
    for attr in [
        r#"through="(0,0)""#,
        r#"minima="(1,2)""#,
        r#"maxima="(1,2)""#,
        r#"extrema="(1,2)""#,
    ] {
        assert_eq!(warnings(&format!("<function {attr}>x^2</function>")), 1);
        assert_eq!(warnings(&format!("<function {attr}> </function>")), 0);
        assert_eq!(
            warnings(&format!("<function {attr}><label>f</label></function>")),
            0
        );
    }
    assert_eq!(warnings("<function>x^2</function>"), 0);
}

#[test]
fn a_formula_from_a_reference_and_one_on_a_curves_function_are_warned_at() {
    assert_eq!(
        warnings(r#"<function name="f">x</function><function maxima="(1,2)">$f</function>"#),
        1
    );
    assert_eq!(
        warnings(
            r#"<graph><curve><function maxima="(1,2)">x</function><function>x</function></curve></graph>"#
        ),
        1
    );
    // What an extend or a copy shares is told of once, where it is written.
    assert_eq!(
        warnings(
            r#"<function name="f" maxima="(1,2)">x</function><function extend="$f"/><graph>$f</graph>"#
        ),
        1
    );
}
