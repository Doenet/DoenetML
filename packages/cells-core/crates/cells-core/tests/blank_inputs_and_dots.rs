//! A function evaluated at a blank input is a blank, whatever kind it is
//! (VALUES-2.3), and `...` is an entry among others.

use cells_core::testing::test_utils::load;

fn shown(doenetml: &str) -> String {
    let doc = load(doenetml).unwrap();
    doc.rendered_text(doc.resolve_path("p").unwrap())
}

/// Function `name` of `setup` at an empty input: alone, as a number, and
/// in a number.
fn at_blank(setup: &str, name: &str) -> String {
    shown(&format!(
        r#"<setup>{setup}</setup><mathInput name="t"/>
           <p name="p">$${name}($t) <number>$${name}($t)</number> <number>$${name}($t) + 1</number></p>"#
    ))
}

#[test]
fn a_function_at_a_blank_is_a_blank() {
    let interpolated = r#"<function name="f" through="(1,2) (3,4) (5,1)"/>"#;
    assert_eq!(at_blank(interpolated, "f"), "＿ ＿ ＿");
    let piecewise = r#"<piecewiseFunction name="f"><function domain="(-infinity,0)">x</function><function domain="[0,infinity)">x^2</function></piecewiseFunction>"#;
    assert_eq!(at_blank(piecewise, "f"), "＿ ＿ ＿");
    let ode = r#"<odeSystem name="o" variables="x" initialConditions="1"><rightHandSide>x</rightHandSide></odeSystem>"#;
    assert_eq!(at_blank(ode, "o.numericalSolution"), "＿ ＿ ＿");
}

#[test]
fn a_function_of_an_empty_input_is_a_blank_anywhere() {
    let text = shown(
        r#"<mathInput name="a"/><function name="g">$a</function><p name="p">$$g(3) $$g(x)</p>"#,
    );
    assert_eq!(text, "＿ ＿");
}

/// A computation on present values that has no value stays `NaN`.
#[test]
fn a_solution_at_a_symbol_is_nan() {
    let text = shown(
        r#"<odeSystem name="o" variables="x" initialConditions="1"><rightHandSide>x</rightHandSide></odeSystem>
           <p name="p"><math>$$o.numericalSolution(x)</math></p>"#,
    );
    assert_eq!(text, "NaN");
}

#[test]
fn dots_are_an_entry() {
    let text = shown(
        r#"<mathInput name="a" prefill="x"/><p name="p"><list name="l">$a ... 5</list>; $l[2]; $l.numItems; <list>(1,...,3) 4</list>; <math>(1,$a,...)</math>; <math>{1,...,$a}</math></p>"#,
    );
    assert_eq!(
        text,
        "x, ..., 5; ...; 3; (1, ..., 3), 4; (1, x, ...); {1, ..., x}"
    );
    let equal = shown(
        r#"<mathInput name="a" prefill="3"/><p name="p"><boolean>(1,...,$a) = (1,...,3)</boolean> <boolean>(1,...,$a) = (1,...,4)</boolean></p>"#,
    );
    assert_eq!(equal, "true false");
}
