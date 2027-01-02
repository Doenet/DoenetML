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

/// A parameter the pattern lacks matches a blank, warned of at
/// `parameters` (#4904): one that heads a call, has a Greek letter's other
/// spelling or stands beside a blank is one the pattern has.
#[test]
fn a_parameter_the_pattern_lacks_is_warned_of() {
    for (pattern, parameters, lacks) in [
        ("ax", "a b", vec!["b"]),
        ("ax", "a b c b", vec!["b", "c"]),
        ("sin(x)", "s x", vec!["s"]),
        ("f(x)", "f", vec![]),
        ("alpha+x_1", "α x_1", vec![]),
        ("a+()", "a", vec![]),
        ("int_a^b f dx", "a b", vec![]),
    ] {
        let doc = load(&format!(
            r#"<matchesPattern pattern="{pattern}" parameters="{parameters}">3x</matchesPattern>"#
        ))
        .unwrap();
        let found: Vec<_> = (doc.diagnostics().iter())
            .map(|d| (d.code, d.attribute.as_deref(), format!("{:?}", d.args)))
            .collect();
        let expected = match lacks.is_empty() {
            true => vec![],
            false => vec![(
                "doenet-w0117",
                Some("parameters"),
                format!(r#"{{"parameters": List({lacks:?})}}"#),
            )],
        };
        assert_eq!(found, expected, "{pattern} | {parameters}");
    }
}
