//! A point constrained to a curve given by a function returning a pair
//! (#5258): `$$g(t)` and `$g` alone are the parametric curve, so the
//! point is held on it; a pair written with a reference in it is refused
//! loudly rather than leaving the point free.

use cells_core::testing::test_utils::load;

fn shows(src: &str) -> (String, Vec<String>) {
    let doc = load(src).unwrap();
    let errs = doc
        .diagnostics()
        .iter()
        .filter(|d| d.code == "cells-unsupported")
        .map(|d| d.message.clone())
        .collect();
    (doc.rendered_text(doc.resolve_path("p").unwrap()), errs)
}

#[test]
fn an_evaluation_of_a_pair_valued_function_holds_the_point() {
    let (p, errs) = shows(
        r#"<function name="g" variables="t">(t^2, t)</function><graph><curve name="c" variable="t">$$g(t)</curve><point name="P" x="5" y="2"><constrainTo>$c</constrainTo></point></graph><p name="p">($P.x,$P.y) $c.curveType</p>"#,
    );
    assert!(errs.is_empty(), "{errs:?}");
    assert_eq!(p, "(4.95,2.22) parameterization");
}

#[test]
fn a_pair_valued_function_named_alone_is_its_pair() {
    let (p, errs) = shows(
        r#"<function name="g" variables="t">(t^2, t)</function><graph><curve name="c">$g</curve><point name="P" x="5" y="2"><constrainTo>$c</constrainTo></point></graph><p name="p">($P.x,$P.y) $c.curveType</p>"#,
    );
    assert!(errs.is_empty(), "{errs:?}");
    assert_eq!(p, "(4.95,2.22) parameterization");
}

#[test]
fn a_pair_written_with_a_reference_is_refused() {
    let (_, errs) = shows(
        r#"<math name="m">1</math><function name="g" variables="t">(t^2, $m t)</function><graph><curve name="c">$g</curve><point name="P" x="5" y="2"><constrainTo>$c</constrainTo></point></graph><p name="p">($P.x,$P.y)</p>"#,
    );
    assert!(
        errs.iter().any(|m| m.contains("returning a pair")),
        "{errs:?}"
    );
}

#[test]
fn a_function_of_one_value_and_parentheses_stay_a_graph() {
    for (src, want) in [
        (
            r#"<function name="g">x^2</function><graph><curve name="c">$g</curve><point name="P" x="2" y="1"><constrainTo>$c</constrainTo></point></graph><p name="p">($P.x,$P.y)</p>"#,
            "(2,4)",
        ),
        (
            r#"<function name="g">x^2</function><graph><curve name="c">$$g(x)</curve><point name="P" x="2" y="1"><constrainTo>$c</constrainTo></point></graph><p name="p">($P.x,$P.y)</p>"#,
            "(2,4)",
        ),
        (
            r#"<graph><curve name="c">(x+1)(x-1)</curve><point name="P" x="2" y="1"><constrainTo>$c</constrainTo></point></graph><p name="p">($P.x,$P.y)</p>"#,
            "(2,3)",
        ),
    ] {
        let (p, errs) = shows(src);
        assert!(errs.is_empty(), "{errs:?}");
        assert_eq!(p, want, "{src}");
    }
}
