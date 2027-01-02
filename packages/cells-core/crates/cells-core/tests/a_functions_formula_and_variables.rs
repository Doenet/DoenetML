//! A function whose formula can't be read is what a `<math>` of it is
//! (function.formula), and what is said of its variables past its inputs
//! and of extrema a reader can change (#6023).

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;
use common::text;

fn codes(doc: &Document) -> Vec<(&'static str, Option<String>)> {
    (doc.diagnostics().iter())
        .filter(|d| d.code.starts_with("cells-"))
        .map(|d| (d.code, d.attribute.clone()))
        .collect()
}

#[test]
fn a_formula_that_cannot_be_read_is_what_a_math_of_it_is() {
    for content in ["x^", "x+(", "2+", "$a^", "$a x+(", "@"] {
        for attrs in ["", r#"symbolic="false""#, r#"domain="[0,1]""#] {
            let of = |written: &str| {
                let doc = load(&format!(
                    r#"<setup><number name="a">3</number>{written}</setup><text name="t">$f.formula</text>"#
                ))
                .unwrap();
                (text(&doc, "t"), codes(&doc))
            };
            let function = of(&format!(
                r#"<function name="f" {attrs}>{content}</function>"#
            ));
            let math = of(&format!(
                r#"<function name="f" {attrs}><math>{content}</math></function>"#
            ));
            assert_eq!(function, math, "{content} {attrs}");
            assert_eq!(function.1.len(), 1, "{content} {attrs}");
        }
    }
}

#[test]
fn variables_past_the_inputs_are_constants_with_a_warning() {
    let warned =
        |attrs: &str| codes(&load(&format!("<function {attrs}>x+y+z</function>")).unwrap());
    let past = vec![(
        "cells-function-variables-past-inputs",
        Some("variables".to_string()),
    )];
    assert_eq!(warned(r#"numInputs="2" variables="x y z""#), past);
    assert_eq!(warned(r#"numInputs="1" variables="x, y""#), past);
    for fine in [
        r#"numInputs="3" variables="x y z""#,
        r#"numInputs="3" variables="x y""#,
        r#"variables="x y z""#,
        r#"numInputs="1" variable="x""#,
    ] {
        assert_eq!(warned(fine), [], "{fine}");
    }
}

#[test]
fn extrema_read_from_an_input_are_told_of_as_points_are() {
    for name in ["through", "maxima", "minima", "extrema"] {
        let told = |value: &str| {
            codes(
                &load(&format!(
                    r#"<mathInput name="m" prefill="1"/><number name="n">1</number><function {name}="{value}"/>"#
                ))
                .unwrap(),
            )
        };
        assert_eq!(
            told("(1,$m)"),
            [("cells-position-from-input", Some(name.to_string()))]
        );
        assert_eq!(told("(1,$n)"), [], "{name}");
    }
}
