//! What a derivative is with respect to, `derivVariables`, read whole is a
//! list of its symbols (derivative.variables, #5184).

use cells_core::testing::test_utils::load;

#[test]
fn a_derivatives_variables_are_a_list() {
    let src = r#"<function name="f" variables="x y z">sin(x+y^2)z</function><derivative name="d" derivVariables="x x y">$f</derivative><p name="p">$d.derivVariables|<count><list>$d.derivVariables</list></count>|<repeat for="$d.derivVariables" valueName="v">[$v]</repeat>|$d.derivVariables[3]</p>"#;
    let doc = load(src).unwrap();
    assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
    assert_eq!(
        doc.rendered_text(doc.resolve_path("p").unwrap()),
        "x, x, y|3|[x], [x], [y]|y"
    );
}
