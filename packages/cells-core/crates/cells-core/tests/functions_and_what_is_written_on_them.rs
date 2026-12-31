//! What a `<function>` makes of the counts, points, domains and variables
//! written on it, and of the function it is made from.

use cells_core::testing::test_utils::load;
use cells_core::{Document, Request};

fn shows(doc: &Document, name: &str) -> String {
    doc.rendered_text(doc.resolve_path(name).expect("an element"))
}

/// The attributes `doc` has an error at, in order.
fn errors(doc: &Document) -> Vec<String> {
    let mut at: Vec<String> = (doc.diagnostics().iter())
        .filter(|d| format!("{:?}", d.kind) == "Error")
        .map(|d| d.attribute.clone().unwrap_or_default().to_string())
        .collect();
    at.sort();
    at
}

/// A count the function can't have is an error at it, read as not written
/// (function.outputs, #5422, #5207).
#[test]
fn a_count_the_function_cannot_have_is_an_error() {
    let doc = load(
        r#"<setup><function name="f" numInputs="1.5">x</function><function name="g" numOutputs="3">(x,x^2)</function>
        <function name="h" numOutputs="2">x</function><function name="v">⟨x,x^2,x^3⟩</function></setup>
        <p name="p">$f.numInputs|$g.numOutputs|$h.numOutputs|$v.numOutputs</p>"#,
    )
    .unwrap();
    assert_eq!(shows(&doc, "p"), "1|2|1|3");
    assert_eq!(errors(&doc), ["numInputs", "numOutputs", "numOutputs"]);
}

/// `numOutputs` beside a formula a reader enters is the formula's count.
#[test]
fn the_outputs_follow_a_formula_entered() {
    let mut doc = load(
        r#"<mathInput name="mi" prefill="(x,2x)"/><setup><function name="f" numOutputs="2">$mi</function></setup><p name="p">$$f(3)|$f.numOutputs</p>"#,
    )
    .unwrap();
    assert_eq!(shows(&doc, "p"), "(3, 6)|2");
    for (typed, then) in [("x", "3|1"), ("(x,1,2)", "(3, 1, 2)|3")] {
        let i = doc.resolve_path("mi").unwrap();
        let value = doc.parse_math_for(i, typed).unwrap();
        let cell = doc.cell("mi", "expr").unwrap();
        doc.request(&[Request { cell, value }]);
        assert_eq!(shows(&doc, "p"), then);
    }
}

/// One made from another keeps its variables and their intervals, those it
/// adds coming after them (function.from-function, #5206).
#[test]
fn a_function_made_from_another_keeps_its_variables_and_domain() {
    let doc = load(
        r#"<setup><function name="f" variables="x y z" domain="(0,1) (0,2) (0,3)">x+y+z</function>
        <function name="more" numInputs="4">$f</function><function name="fewer" numInputs="2">$f</function>
        <function name="fy" variable="y">y^2</function><function name="gy" numInputs="2">$fy</function></setup>
        <p name="p">$$more(0.5,1.5,2.5,9) $$more(0.5,1.5,3.5,9)|$$fewer(0.5,1.5) $$fewer(0.5,2.5)|$$gy(3,5)</p>
        <p name="q">$more.variables|$gy.variables</p>"#,
    )
    .unwrap();
    assert_eq!(shows(&doc, "p"), "4.5 ＿|z + 2 ＿|9");
    assert_eq!(shows(&doc, "q"), "x, y, z, x₄|y, x₂");
}

/// An interpolated function, which has no formula, is the same function of
/// the variable written, or with an input more, and so are its derivatives
/// (#5204).
#[test]
fn an_interpolated_function_is_the_same_in_another_variable() {
    let doc = load(
        r#"<setup><function name="f" minima="(2)"/><function name="g" variable="s">$f</function><function name="h" numInputs="2">$f</function>
        <function name="k" variable="x_2">$g</function><derivative name="d">$g</derivative><derivative name="old" derivVariable="x">$g</derivative></setup>
        <p name="p">$$f(2)|$$g(2)|$$h(2,7)|$$k(2)|$$d(1)|$$old(1)</p>"#,
    )
    .unwrap();
    assert_eq!(shows(&doc, "p"), "6|6|6|6|2|0");
}

/// While a conditional in it shows nothing it is the function 0 (#5205).
#[test]
fn a_function_with_nothing_shown_in_it_is_zero() {
    let mut doc = load(
        r#"<booleanInput name="b"/><setup><function name="f">x^2</function><function name="g"><conditionalContent condition="$b">$f</conditionalContent></function></setup><p name="p">$$g(6)</p>"#,
    )
    .unwrap();
    assert_eq!(shows(&doc, "p"), "0");
    let cell = doc.cell("b", "value").unwrap();
    doc.request(&[Request { cell, value: 1.0 }]);
    assert_eq!(shows(&doc, "p"), "36");
}

/// A point or a slope that is no number is an error at its attribute, and
/// the function is made from the others (function.points-not-numbers,
/// #5201).
#[test]
fn a_point_that_is_no_numbers_is_an_error_and_the_others_make_the_function() {
    let doc = load(
        r#"<setup><function name="f" through="(1,2) (a,b)" throughSlopes="5a"/><function name="g" extrema="A"/><function name="h" minima="(,) (2,3)"/><function name="ok" through="(pi,sqrt(2)) (2^3,1/2)"/></setup><p name="p">$$f(1)|$$g(1)|$$h(3)|$$ok(8)</p>"#,
    )
    .unwrap();
    assert_eq!(shows(&doc, "p"), "2|0|4|0.5");
    assert_eq!(
        errors(&doc),
        ["extrema", "minima", "through", "throughSlopes"]
    );
}

/// `domain` limits a wrapped or a clamped function, within the domain of
/// the one it is made from (wrapFunctionPeriodic.domain, #5196).
#[test]
fn a_domain_limits_a_function_operator() {
    let doc = load(
        r#"<setup><function name="f">x^3</function><function name="g" domain="(-1,1]">x</function>
        <wrapFunctionPeriodic name="w" upperValue="10" domain="[-2,2]">$f</wrapFunctionPeriodic><clampFunction name="c" lowerValue="-9" domain="[-1,3]">$g</clampFunction></setup>
        <p name="p">$$w(2) $$w(3)|$$c(-1) $$c(1) $$c(2)|$c.domain</p>"#,
    )
    .unwrap();
    assert_eq!(shows(&doc, "p"), "8 ＿|＿ 1 ＿|(-1, 1]");
    assert!(errors(&doc).is_empty());
}

/// A math `<substitute>` replaces one symbol: any other `match` is an error
/// at it (substitute.math, #5420).
#[test]
fn a_match_that_is_no_one_symbol_is_an_error() {
    let doc = load(
        r#"<setup><math name="sq">x^2</math><math name="s">x_1</math></setup><p name="p"><substitute match="$s" replacement="y">x_1+x</substitute><substitute match="xy" replacement="z">xy</substitute><substitute match="$sq" replacement="y">x^2</substitute></p>"#,
    )
    .unwrap();
    assert_eq!(shows(&doc, "p"), "y + x");
    assert_eq!(errors(&doc), ["match", "match"]);
}

/// Variables a list a reader enters gives are as many inputs as it holds
/// (function.several-inputs, #5835), a count written staying itself.
#[test]
fn the_inputs_follow_a_list_of_variables_entered() {
    let mut doc = load(
        r#"<mathInput list name="v" prefill="x,y"/><mathInput name="e" prefill="(x+y, x-y)"/><setup><function name="f" variables="$v">$e</function>
        <function name="g" variables="$v">x+y</function><function name="k" variables="$v" numInputs="2">x+y</function></setup><p name="p">$f.numInputs|$g.numInputs|$k.numInputs</p><p name="q">$$f(1,2)|$$g(1,2)</p>"#,
    )
    .unwrap();
    assert_eq!(shows(&doc, "p"), "2|2|2");
    assert_eq!(shows(&doc, "q"), "(3, -1)|3");
    for (typed, then) in [("x,y,z", "3|3|2"), ("z", "1|1|2")] {
        let i = doc.resolve_path("v").unwrap();
        let value = doc.parse_math_for(i, typed).unwrap();
        let cell = doc.cell("v", "expr").unwrap();
        doc.request(&[Request { cell, value }]);
        assert_eq!(shows(&doc, "p"), then);
    }
}

/// A conditional of a function in each case, written in a math, is the
/// formula of the one shown, a blank for one with none (VALUES-1.2, #5205).
#[test]
fn a_function_in_each_case_is_its_formula_in_a_math() {
    let of = |one: &str, other: &str| {
        format!(
            r#"<math><conditionalContent><case condition="$b"><function {one}</function></case><else><function {other}</function></else></conditionalContent></math>"#
        )
    };
    let spline = of(r#"through="(0,1) (5,7)">"#, r#"maxima="(3,1)">"#);
    let mut doc = load(&format!(
        r#"<booleanInput name="b"/><setup><function name="g">{spline}</function></setup><p name="p">{}|{spline}|$$g(3)</p>"#,
        of(">x^2", ">x^3")
    ))
    .unwrap();
    assert!(errors(&doc).is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(shows(&doc, "p"), "x³|＿|＿");
    let cell = doc.cell("b", "value").unwrap();
    doc.request(&[Request { cell, value: 1.0 }]);
    assert_eq!(shows(&doc, "p"), "x²|＿|＿");
}

/// A function of a conditional whose cases hold functions is the one shown,
/// evaluated as it is, in its variables and on its domain; the function 0
/// while none is (function.from-function, CHOICES-1.5, #5205).
#[test]
fn a_function_of_a_conditional_is_the_function_its_case_holds() {
    let of = |name: &str, one: &str, other: Option<&str>| {
        let other = other.map_or(String::new(), |f| {
            format!("<else><function {f}</function></else>")
        });
        format!(
            r#"<function name="{name}"><conditionalContent><case condition="$b"><function {one}</function></case>{other}</conditionalContent></function>"#
        )
    };
    let through = r#"through="(0,1) (5,7)">"#;
    let mut doc = load(&format!(
        r#"<booleanInput name="b"/><setup>{}{}{}{}{}</setup>
        <p name="p">$$f(5)|$$g(5)|$$h(3)|$$k(3,1)|$$m(3)|$h.variable</p>"#,
        of("f", through, None),
        of("g", through, Some(r#"variables="t">t+1"#)),
        of("h", r#"domain="[0,2]">x^2"#, Some(r#"variables="t">t^3"#)),
        of(
            "k",
            r#"variables="x y">x+y"#,
            Some(r#"variables="x y">x-y"#)
        ),
        of("m", r#"variables="t">t^2"#, None),
    ))
    .unwrap();
    assert!(errors(&doc).is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(shows(&doc, "p"), "0|6|27|2|0|t");
    let cell = doc.cell("b", "value").unwrap();
    doc.request(&[Request { cell, value: 1.0 }]);
    assert_eq!(shows(&doc, "p"), "7|7|＿|4|9|x");
    // In other variables in each case, a place is no one variable.
    let doc = load(&format!(
        r#"<booleanInput name="b"/><setup>{}</setup><p name="p">$$f(3,1)</p>"#,
        of(
            "f",
            r#"variables="x y">x+y"#,
            Some(r#"variables="u v">u-v"#)
        ),
    ))
    .unwrap();
    assert_eq!(errors(&doc).len(), 1, "{:?}", doc.diagnostics());
}

/// With nothing written, or while the conditional written shows nothing, a
/// function is the function 0, of however many variables (function.formula,
/// CHOICES-1.5); a conditional that shows none is itself no function, and its
/// evaluation a blank (#5205).
#[test]
fn a_function_with_nothing_in_it_is_the_function_0() {
    let case = |held: &str| {
        format!(r#"<conditionalContent><case condition="$b">{held}</case></conditionalContent>"#)
    };
    let mut doc = load(&format!(
        r#"<booleanInput name="b"/><setup><function name="e" variables="x y"/>
        <function name="h">{}</function><function name="k" variables="x y">{}</function><function name="m">{}</function>
        <conditionalContent name="c"><case condition="$b"><function through="(0,1) (5,7)"/></case></conditionalContent></setup>
        <p name="p">$$e(3,1)|$$h(3,1)|$$k(3,1)|$$m(3)|$$c(5)|<math>$$c(5)</math></p>"#,
        case(r#"<function variables="x y">x+y</function>"#),
        case("<math>x+y</math>"),
        case("<math>x^2</math>"),
    ))
    .unwrap();
    assert!(errors(&doc).is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(shows(&doc, "p"), "0|0|0|0|＿|＿");
    let cell = doc.cell("b", "value").unwrap();
    doc.request(&[Request { cell, value: 1.0 }]);
    assert_eq!(shows(&doc, "p"), "0|4|4|9|7|7");
}
