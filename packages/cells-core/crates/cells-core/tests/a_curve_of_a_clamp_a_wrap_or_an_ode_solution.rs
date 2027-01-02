//! A `<clampFunction>`, a `<wrapFunctionPeriodic>` and an ODE system's
//! solution are functions: two in a curve are its two coordinates, as the
//! docs' phase plane of a pendulum has them (reference/odeSystem), and a
//! solution clamped or wrapped has a value wherever the solution has one.

mod common;
use cells_core::Document;
use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use common::v;

const FUNCTIONS: &str = r#"<setup>
    <function name="h">3x</function>
    <clampFunction name="k" lowerValue="-2" upperValue="2">$h</clampFunction>
    <odeSystem name="o" variables="u v" initialConditions="1 1">
      <rightHandSide>v</rightHandSide><rightHandSide>-20 sin(u)</rightHandSide>
    </odeSystem>
    <function name="s" extend="$o.numericalSolutions[1]" />
    <function name="w" extend="$o.numericalSolutions[2]" />
  </setup>"#;

fn with(body: &str) -> Document {
    load(&format!("{FUNCTIONS}{body}")).unwrap()
}

/// The `curveType` the viewer is sent for `c`, and the points it draws.
fn drawn(body: &str) -> (Option<String>, Vec<[f64; 2]>) {
    let doc = with(body);
    let mut view = View::new(&doc, DisplayFlags::default(), Default::default());
    let root = view.tree(&doc);
    let id = view.id_of(doc.resolve_path("c").unwrap()).unwrap();
    let Element::Component { properties, .. } = &root.elements[&id] else {
        panic!("c is no component");
    };
    let points = properties["numericalVertices"].as_array().unwrap();
    let at = |p: &serde_json::Value, k: usize| p[k].as_f64().unwrap_or(f64::NAN);
    (
        properties
            .get("curveType")
            .and_then(|t| t.as_str())
            .map(Into::into),
        points.iter().map(|p| [at(p, 0), at(p, 1)]).collect(),
    )
}

#[test]
fn a_clamp_and_a_function_are_two_coordinates() {
    for body in [
        r#"<graph><curve name="c"><clampFunction lowerValue="-2" upperValue="2">$h</clampFunction> $h</curve></graph>"#,
        r#"<graph><curve name="c">$k $h</curve></graph>"#,
    ] {
        let (kind, points) = drawn(body);
        assert_eq!(kind.as_deref(), Some("parameterization"), "{body}");
        assert!(points.iter().any(|p| p[1] > 20.0), "{body}");
        for [x, y] in points {
            assert!((x - y.clamp(-2.0, 2.0)).abs() < 1e-9, "{body}: ({x}, {y})");
        }
    }
}

#[test]
fn a_wrapped_solution_and_a_solution_are_an_orbit() {
    let expected = drawn(r#"<graph><curve name="c" parMin="0">$s $w</curve></graph>"#).1;
    assert!(expected.iter().all(|p| p[0].is_finite()));
    for first in [
        r#"<wrapFunctionPeriodic lowerValue="-pi" upperValue="pi">$s</wrapFunctionPeriodic>"#,
        r#"<wrapFunctionPeriodic lowerValue="-pi" upperValue="pi">$o.numericalSolutions[1]</wrapFunctionPeriodic>"#,
        "$o.numericalSolutions[1]",
    ] {
        for second in ["$w", "$o.numericalSolutions[2]"] {
            let body =
                format!(r#"<graph><curve name="c" parMin="0">{first} {second}</curve></graph>"#);
            let (kind, points) = drawn(&body);
            assert_eq!(kind.as_deref(), Some("parameterization"), "{body}");
            assert_eq!(points.len(), expected.len());
            // The pendulum never goes round, so wrapping changes nothing.
            for (p, q) in points.iter().zip(&expected) {
                assert!(
                    (p[0] - q[0]).abs() < 1e-9 && (p[1] - q[1]).abs() < 1e-9,
                    "{body}: {p:?} for {q:?}"
                );
            }
        }
    }
}

#[test]
fn a_wrapped_or_clamped_solution_has_its_values() {
    for of in ["$s", "$o.numericalSolutions[1]"] {
        let body = format!(
            r#"<graph>
                 <wrapFunctionPeriodic name="c" lowerValue="-0.5" upperValue="0.5">{of}</wrapFunctionPeriodic>
               </graph>
               <clampFunction name="held" lowerValue="-0.5" upperValue="0.5">{of}</clampFunction>
               <number name="plain">$$s(3)</number>
               <number name="wrapped">$$c(3)</number>
               <number name="clamped">$$held(3)</number>
               <evaluate name="by" function="$c" input="3" />"#
        );
        let doc = with(&body);
        let plain = v(&doc, "plain", "value");
        assert!(plain > 0.5 && plain < 1.5, "{of}: {plain}");
        for name in ["wrapped", "by"] {
            let at = v(&doc, name, "value");
            assert!((at - (plain - 1.0)).abs() < 1e-9, "{of}: {name} {at}");
        }
        assert_eq!(v(&doc, "clamped", "value"), 0.5, "{of}");
        let (_, points) = drawn(&body);
        let there: Vec<_> = points.iter().filter(|p| p[0] > 0.0).collect();
        assert!(there.iter().filter(|p| p[1].is_finite()).count() > 50);
        assert!(
            there
                .iter()
                .all(|p| p[1].is_nan() || p[1].abs() < 0.5 + 1e-9)
        );
    }
}
