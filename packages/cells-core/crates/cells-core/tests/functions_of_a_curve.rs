//! `$c.f` and `$c.fs[k]`, the functions a curve is made from
//! (curve.functions, #2999), and a function in an iteration read from
//! outside by its index, in its own variable.

mod common;

use cells_core::testing::test_utils::load;
use common::text;

/// What a text with `read` in it shows beside `graph`.
fn shows(graph: &str, read: &str) -> String {
    let doc = load(&format!(
        r#"<setup><function name="f" variables="u">u+1</function><number name="a">5</number></setup><graph>{graph}</graph><text name="t">{read}</text>"#
    ))
    .unwrap();
    text(&doc, "t")
}

#[test]
fn a_curve_of_one_function_has_it() {
    for curve in [
        r#"<curve name="c"><function>x^2</function></curve>"#,
        r#"<curve name="c"><function name="q">x^2</function></curve>"#,
        r#"<curve name="c">x^2<label>c</label></curve>"#,
        r#"<curve name="c" variable="t">t^2</curve>"#,
        r#"<curve name="d">x^2</curve><curve name="c" extend="$d"/>"#,
    ] {
        assert_eq!(shows(curve, "$$c.f(3) $$c.fs[1](4)"), "9 16", "{curve}");
    }
    assert_eq!(
        shows(r#"<curve name="c">$f</curve>"#, "$$c.f(3) $c.f.variable"),
        "4 u"
    );
}

#[test]
fn a_parametrized_curve_has_two() {
    let curve = r#"<curve name="c" variable="t">(t+$a, $a (t+1)^2)</curve>"#;
    assert_eq!(
        shows(curve, "$$c.fs[1](3) $$c.fs[2](3) $c.curveType"),
        "8 80 parameterization"
    );
    // A product of brackets is one formula.
    let curve = r#"<curve name="c">(x-1)(x+2)</curve>"#;
    assert_eq!(shows(curve, "$$c.f(3) $c.curveType"), "10 function");
}

#[test]
fn one_made_otherwise_has_none() {
    for read in ["$c.f", "$c.fs[1]"] {
        let doc = load(&format!(
            r#"<graph><curve name="c" through="(1,2) (3,4)"/></graph><text name="t">{read}</text>"#
        ))
        .unwrap();
        assert!(
            (doc.diagnostics().iter()).any(|d| d.code == "doenet-e0106"),
            "{read}"
        );
    }
}

#[test]
fn a_function_in_an_iteration_is_in_its_own_variable() {
    let repeat = |f: &str| format!(r#"<repeat name="r" for="2 3" valueName="v">{f}</repeat>"#);
    let f = repeat(r#"<function name="g" variables="t" domain="[0,5]">$v t^2</function>"#);
    assert_eq!(shows(&f, "$$r[2].g(3) $$r[1].g(3)"), "27 18");
    let f = repeat(r#"<function name="g" variables="s t">$v s+t</function>"#);
    assert_eq!(shows(&f, "$$r[2].g(3,4)"), "13");
    let c = repeat(r#"<curve name="c" variable="t">($v t, t)</curve>"#);
    assert_eq!(shows(&c, "$$r[2].c.fs[1](3)"), "9");
}

/// A function with no domain of its own has the range the curve writes, and
/// the curve is drawn as it is where no function of it is read.
#[test]
fn a_curves_range_is_its_functions_domain() {
    for (curve, path, domain) in [
        (
            r#"<curve name="c"><function>x^2</function></curve>"#,
            "f",
            "(-∞, ∞)",
        ),
        (
            r#"<curve name="c" parMin="-1" parMax="1"><function>x^2</function></curve>"#,
            "f",
            "[-1, 1]",
        ),
        (
            r#"<curve name="c" parMax="2.5">x^2</curve>"#,
            "f",
            "(-∞, 2.5]",
        ),
        (
            r#"<curve name="c" parMin="-1" parMax="1"><function domain="[0,3]">x^2</function></curve>"#,
            "f",
            "[0, 3]",
        ),
        (
            r#"<curve name="c" parMin="0" parMax="2" variable="t">(t,t^2)</curve>"#,
            "fs[2]",
            "[0, 2]",
        ),
    ] {
        let doc = load(&format!(r#"{curve}<p name="p">$c.{path}.domain</p>"#)).unwrap();
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), domain, "{curve}");
        // The curve's own range is the same where the function is read.
        let ends = |read: &str| {
            let doc = load(&format!(
                r#"{curve}<p name="p">$c.parMin $c.parMax</p><setup>{read}</setup>"#
            ));
            text(&doc.unwrap(), "p")
        };
        assert_eq!(ends(&format!("$c.{path}")), ends(""), "{curve}");
    }
}
