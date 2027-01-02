//! A best-fit line's `variables` are symbols, each written or a reference
//! to a math holding one; any other is an error at `variables`, read as not
//! written (bestFitLine.variables, #5465).

use cells_core::testing::test_utils::load;

/// What `variables` gives, `v` being `source`: the equation and the
/// variables, and how many errors name a variable.
fn fit(source: &str, variables: &str) -> (String, usize) {
    let doc = load(&format!(
        r#"{source}<graph><bestFitLine name="l" data="(1,2) (3,6)" variables="{variables}"/></graph><p name="p">$l.equation | $l.variables</p>"#
    ))
    .unwrap();
    let errors = doc.diagnostics();
    let errors = errors.iter().filter(|d| d.code == "doenet-w0017");
    (
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        errors.count(),
    )
}

#[test]
fn a_reference_to_a_math_a_text_an_input_or_a_list_names_them() {
    for source in [
        r#"<math name="v">t</math>"#,
        r#"<text name="v">t</text>"#,
        r#"<mathInput name="v" prefill="t"/>"#,
    ] {
        assert_eq!(fit(source, "$v z"), ("z = 2 t | t, z".into(), 0));
    }
    let list = r#"<list type="math" name="v">t z</list>"#;
    assert_eq!(fit(list, "$v"), ("z = 2 t | t, z".into(), 0));
    let other = r#"<graph><bestFitLine name="k" data="(1,2)" variables="a b"/></graph>"#;
    assert_eq!(fit(other, "$k.variables"), ("b = 2 a | a, b".into(), 0));
}

#[test]
fn a_missing_one_has_the_usual_name_and_a_third_is_unused() {
    assert_eq!(fit("", "t"), ("y = 2 t | t, y".into(), 0));
    assert_eq!(fit("", "s, t, u"), ("t = 2 s | s, t".into(), 0));
}

/// Each name as it is written, one with a subscript too, in the equation as
/// in the list of them.
#[test]
fn a_subscripted_one_is_in_the_equation() {
    assert_eq!(fit("", "y"), ("x₂ = 2 y | y, x₂".into(), 0));
    assert_eq!(fit("", "x_1 y_1"), ("y₁ = 2 x₁ | x₁, y₁".into(), 0));
    let v = r#"<math name="v">t_1</math>"#;
    assert_eq!(fit(v, "$v z"), ("z = 2 t₁ | t₁, z".into(), 0));
}

/// A reader may enter what is no symbol: an info at load, at `variables`.
#[test]
fn one_from_an_input_is_an_info() {
    let infos = |source: &str| {
        let doc = load(&format!(
            r#"{source}<graph><bestFitLine name="l" data="(1,2) (3,6)" variables="$v z"/></graph>"#
        ))
        .unwrap();
        let said = doc.diagnostics();
        said.iter()
            .filter(|d| d.code == "cells-fit-variables-from-input")
            .count()
    };
    assert_eq!(infos(r#"<mathInput name="v" prefill="t"/>"#), 1);
    assert_eq!(infos(r#"<math name="v">t</math>"#), 0);
}

#[test]
fn what_is_no_symbol_is_one_error_and_none_is_read() {
    for variables in ["3 4", "3 z", "(t,z)", ""] {
        assert_eq!(
            fit("", variables),
            ("y = 2 x | x, y".into(), 1),
            "{variables}"
        );
    }
}
