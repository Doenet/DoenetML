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
