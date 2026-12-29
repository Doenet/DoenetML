//! An attribute written on a copy or an extend in one spelling replaces
//! the source's in the other (`variable` for `variables`, `derivVariable`
//! for `derivVariables`; REFERENCES-2.5, #5031), and a derivative's one
//! variable of differentiation is its `derivVariables`.

use cells_core::testing::test_utils::load;

fn shows(src: &str, name: &str) -> String {
    let doc = load(src).unwrap();
    doc.rendered_text(doc.resolve_path(name).unwrap())
}

#[test]
fn a_function_s_variable_written_on_a_copy_replaces_its_variables() {
    assert_eq!(
        shows(
            r#"<setup><function name="f" variables="x y">x+y</function><function name="fe" extend="$f" variable="t"/><function name="fc" copy="$f" variable="t"/><function name="h" copy="$fe"/><function name="g" variable="t">t^2</function><function name="gc" copy="$g" variables="u v"/></setup><p name="p">$f.variables|$fe.variables|$fc.variables|$h.variables|$g.variables|$gc.variables</p>"#,
            "p"
        ),
        "x, y|t|t|t|t|u, v"
    );
}

#[test]
fn a_derivative_s_deriv_variable_written_on_a_copy_replaces_its_deriv_variables() {
    let src = r#"<setup><function name="f" variables="x y">x^2y^3</function></setup><p><derivative name="d" derivVariables="x y">$f</derivative><derivative name="de" extend="$d" derivVariable="y"/><derivative name="dc" copy="$d" derivVariable="y"/></p><p name="q">$d.derivVariables|$de.derivVariables|$dc.derivVariables</p><p name="r">$de.formula|$dc.formula</p>"#;
    assert_eq!(shows(src, "q"), "x, y|y|y");
    assert_eq!(shows(src, "r"), "3 x² y²|3 x² y²");
}

#[test]
fn one_deriv_variable_is_the_derivative_s_deriv_variables() {
    assert_eq!(
        shows(
            r#"<p><derivative name="d" derivVariable="y">x^2y</derivative></p><p name="q">$d.derivVariables</p>"#,
            "q"
        ),
        "y"
    );
}
