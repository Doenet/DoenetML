//! A child that is no piece of a `<piecewiseFunction>` is warned of at the
//! child (#5211), and two variables of an `<odeSystem>` with one name at
//! `variables` (#5538). A boolean in `displaySmallAsZero` stands for the
//! threshold its word is (ATTRIBUTES-1.4, #5715).

mod common;

use cells_core::testing::test_utils::load;

#[test]
fn a_child_that_is_no_piece_is_one_warning_at_it() {
    let doc = load(
        r#"<setup><math name="m">3</math><function name="k">x</function><piecewiseFunction name="f">$m<math>x^2</math><label>L</label>$k</piecewiseFunction><piecewiseFunction extend="$f"/></setup><p name="p">$$f(0.5) $$f(3)</p>"#,
    )
    .unwrap();
    let codes: Vec<_> = doc.diagnostics().iter().map(|d| d.code).collect();
    assert_eq!(codes, ["doenet-w0107", "doenet-w0107"]);
    assert_eq!(common::text(&doc, "p"), "0.5 3");
}

#[test]
fn an_ode_systems_variables_are_warned_of_at_the_attribute() {
    for (attrs, code) in [
        (r#"variables="x x""#, "doenet-w0046"),
        (r#"variables="y" independentVariable="y""#, "doenet-w0045"),
    ] {
        let doc = load(&format!(
            "<odeSystem {attrs}><rightHandSide>5</rightHandSide><rightHandSide>3</rightHandSide></odeSystem>"
        ))
        .unwrap();
        let d = doc
            .diagnostics()
            .iter()
            .find(|d| d.code == code)
            .unwrap_or_else(|| panic!("{attrs}: {:?}", doc.diagnostics()));
        assert_eq!(d.attribute.as_deref(), Some("variables"), "{attrs}");
    }
}

#[test]
fn a_boolean_is_the_threshold_its_word_is() {
    for (on, shown) in [("true", "0"), ("false", "1 * 10^(-16)")] {
        let doc = load(&format!(
            r#"<setup><boolean name="b">{on}</boolean></setup><p name="p"><number displaySmallAsZero="$b">0.0000000000000001</number></p>"#
        ))
        .unwrap();
        assert!(doc.diagnostics().is_empty(), "{:?}", doc.diagnostics());
        assert_eq!(common::text(&doc, "p"), shown);
    }
}
