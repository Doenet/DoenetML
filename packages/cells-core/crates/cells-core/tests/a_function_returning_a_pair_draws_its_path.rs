//! A `<function>` of one variable returning a pair is drawn in a graph as
//! the parametric curve of its entries, as a `<curve>` of it is
//! (function.graph, #5257).

use std::collections::HashMap;

use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};
use serde_json::Value;

fn vertices(src: &str, name: &str) -> (Vec<(f64, f64)>, Value) {
    let doc = load(src).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = view.tree(&doc);
    let c = doc.resolve_path(name).unwrap();
    let Element::Component { properties, .. } = &root.elements[&view.id_of(c).unwrap()] else {
        panic!("an error box");
    };
    let vs = properties["numericalVertices"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|v| Some((v[0].as_f64()?, v[1].as_f64()?)))
        .collect();
    (
        vs,
        properties.get("curveType").cloned().unwrap_or(Value::Null),
    )
}

fn near(vs: &[(f64, f64)], (x, y): (f64, f64)) -> bool {
    vs.iter()
        .any(|&(a, b)| (a - x).abs() < 0.2 && (b - y).abs() < 0.2)
}

#[test]
fn a_pair_valued_function_is_its_parametric_curve() {
    let src = r#"<graph><function name="f" variables="t">(t^2,t)</function><curve name="c">$f</curve></graph>"#;
    for name in ["f", "c"] {
        let (vs, ty) = vertices(src, name);
        assert_eq!(ty, Value::from("parameterization"), "{name}");
        assert!(near(&vs, (4.0, 2.0)) && near(&vs, (4.0, -2.0)), "{name}");
        assert!(vs.iter().all(|&(x, _)| x >= -1e-9), "{name}");
    }
}

#[test]
fn on_its_domain() {
    let src =
        r#"<graph><function name="f" variables="t" domain="[0,3]">(t^2,t)</function></graph>"#;
    let (vs, _) = vertices(src, "f");
    assert!(near(&vs, (4.0, 2.0)));
    assert!(!near(&vs, (4.0, -2.0)));
}

#[test]
fn one_of_several_variables_draws_nothing() {
    let src = r#"<graph><function name="f" variables="s t">(s,t)</function></graph>"#;
    assert!(vertices(src, "f").0.is_empty());
}
