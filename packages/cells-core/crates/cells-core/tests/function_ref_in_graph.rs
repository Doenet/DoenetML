//! A function drawn in a graph by `$f`, where `f` is written outside the
//! graph or in another one, is sampled over the graph it is drawn in,
//! cut to its domain (function.graph, #4910).

use cells_core::CompIdx;
use cells_core::testing::test_utils::load;

/// The x-range of each curve of a function drawn in a graph, in order.
fn ranges_in_graphs(src: &str) -> Vec<(f64, f64)> {
    let doc = load(src).unwrap();
    (0..doc.n_components())
        .map(|i| CompIdx::new(i as u32))
        .filter(|&c| {
            doc.component_type(c).tag().ends_with("unction")
                && doc.parent(c).map(|p| doc.component_type(p).tag()) == Some("graph")
        })
        .map(|c| {
            let v = |p: &str| doc.cells[doc.prop_cells(c, p).unwrap()[0].index()];
            (v("xmin"), v("xmax"))
        })
        .collect()
}

#[test]
fn a_function_outside_the_graph_is_drawn_over_its_domain() {
    let src = r#"<function name="f" domain="[0,100]">x/10</function><graph xMin="-20" xMax="110">$f</graph>"#;
    assert_eq!(ranges_in_graphs(src), [(0.0, 100.0)]);
}

#[test]
fn a_function_with_no_domain_spans_the_graph() {
    let src = r#"<function name="f">x/10</function><graph xMin="-20" xMax="110">$f</graph>"#;
    // A tenth of the width past each side (CORE-REQUESTS row 29).
    assert_eq!(ranges_in_graphs(src), [(-33.0, 123.0)]);
}

#[test]
fn a_domain_past_the_default_bounds_is_drawn() {
    let src = r#"<function name="f" domain="[20,100]">x/10</function><graph xMin="-20" xMax="110">$f</graph>"#;
    assert_eq!(ranges_in_graphs(src), [(20.0, 100.0)]);
}

#[test]
fn a_function_in_a_setup_or_a_piecewise_one() {
    let setup = r#"<setup><function name="f" domain="[0,100]">x/10</function></setup><graph xMin="-20" xMax="110">$f</graph>"#;
    assert_eq!(ranges_in_graphs(setup), [(0.0, 100.0)]);
    let pieces = r#"<piecewiseFunction name="f"><function domain="[0,50]">x</function><function domain="(50,100]">50</function></piecewiseFunction><graph xMin="-20" xMax="110">$f</graph>"#;
    assert_eq!(ranges_in_graphs(pieces), [(0.0, 100.0)]);
}

#[test]
fn a_function_in_another_graph_is_drawn_over_each() {
    let src = r#"<graph><function name="f" domain="[0,100]">x/10</function></graph><graph xMin="-20" xMax="110">$f</graph>"#;
    assert_eq!(ranges_in_graphs(src), [(0.0, 12.0), (0.0, 100.0)]);
}

#[test]
fn a_function_drawn_again_in_its_own_graph() {
    let src = r#"<graph xMin="-20" xMax="110"><function name="f" domain="[0,100]">x/10</function>$f</graph>"#;
    assert_eq!(ranges_in_graphs(src), [(0.0, 100.0), (0.0, 100.0)]);
}
