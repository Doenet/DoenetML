//! A function a `<collect>` gathers into a graph it isn't written in is
//! drawn over that graph, cut to its domain, as one written there is; not
//! over its own graph, or [-10, 10] outside one (function.graph, #4910).

use std::collections::HashMap;

use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

/// The x-range of each curve drawn, by its id in the page, where it has a
/// value.
fn extents(src: &str) -> HashMap<String, (f64, f64)> {
    let doc = load(src).unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| d.code.starts_with("doenet-a")),
        "{:?}",
        doc.diagnostics()
    );
    let mut view = View::new(&doc, DisplayFlags::default(), HashMap::new());
    let root = view.tree(&doc);
    let mut out = HashMap::new();
    for element in root.elements.values() {
        let Element::Component {
            properties,
            html_id: Some(id),
            ..
        } = element
        else {
            continue;
        };
        let Some(vs) = properties
            .get("numericalVertices")
            .and_then(|v| v.as_array())
        else {
            continue;
        };
        let xs: Vec<f64> = vs
            .iter()
            .filter(|p| p[1].as_f64().is_some())
            .filter_map(|p| p[0].as_f64())
            .collect();
        let lo = xs.iter().copied().fold(f64::INFINITY, f64::min);
        let hi = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        out.insert(id.clone(), (lo, hi));
    }
    out
}

fn near((a, b): (f64, f64), (c, d): (f64, f64)) -> bool {
    (a - c).abs() < 1e-6 && (b - d).abs() < 1e-6
}

#[test]
fn over_its_domain_within_the_graph() {
    let e = extents(
        r#"<section name="sec"><function name="f" domain="[0,100]">x/10</function><function name="h">x/10</function><function name="k" domain="[20,100]">x/10</function></section>
<graph xMin="-20" xMax="110"><collect name="c" componentType="function" from="$sec"/></graph>"#,
    );
    assert!(near(e["c:1"], (0.0, 100.0)), "{e:?}");
    // A tenth of the width past each side, as a function written there.
    assert!(near(e["c:2"], (-33.0, 123.0)), "{e:?}");
    assert!(near(e["c:3"], (20.0, 100.0)), "{e:?}");
}

#[test]
fn from_another_graph_and_a_piecewise_function() {
    let e = extents(
        r#"<graph name="g"><function name="f" domain="[0,100]">x/10</function></graph>
<section name="sec"><piecewiseFunction><function domain="[0,50)">x/10</function><function domain="[50,100]">5</function></piecewiseFunction></section>
<graph xMin="-20" xMax="110"><collect name="c" componentType="function" from="$g"/><collect name="d" componentType="piecewiseFunction" from="$sec"/></graph>"#,
    );
    assert!(near(e["c:1"], (0.0, 100.0)), "{e:?}");
    assert!(near(e["d:1"], (0.0, 100.0)), "{e:?}");
    // The original, in its own graph, stays over that one.
    assert!(near(e["f"], (0.0, 12.0)), "{e:?}");
}
