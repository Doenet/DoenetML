//! A curve is drawn with more points than its samples where it bends, and
//! on to its graph's edge where it runs off at a pole.

mod common;

use cells_core::api::Element;
use cells_core::testing::test_utils::load;
use cells_core::view::{DisplayFlags, View};

fn drawn(body: &str) -> Vec<[f64; 2]> {
    let doc = load(body).unwrap();
    let mut view = View::new(&doc, DisplayFlags::default(), Default::default());
    let root = view.tree(&doc);
    let id = view.id_of(doc.resolve_path("c").unwrap()).unwrap();
    let Element::Component { properties, .. } = &root.elements[&id] else {
        panic!("c is no component");
    };
    let points = properties["numericalVertices"].as_array().unwrap();
    let at = |p: &serde_json::Value, k: usize| p[k].as_f64().unwrap_or(f64::NAN);
    points.iter().map(|p| [at(p, 0), at(p, 1)]).collect()
}

/// A curve whose range and functions are all constants, which a build would
/// else evaluate once and forget what computes.
#[test]
fn a_circle_gone_round_many_times_is_round() {
    for body in [
        r#"<graph><curve name="c" parMin="0" parMax="100"><function>5cos(x)</function><function>5sin(x)</function></curve></graph>"#,
        r#"<graph><curve name="c" parMin="0" parMax="$n"><function>5cos(x)</function><function>5sin(x)</function></curve></graph><mathInput name="n" prefill="100"/>"#,
    ] {
        let points = drawn(body);
        assert!(points.len() > 400);
        for p in points.windows(2) {
            let [x, y] = [0, 1].map(|k| (p[0][k] + p[1][k]) / 2.0);
            assert!((x * x + y * y).sqrt() > 4.97, "{body}: {p:?}");
        }
    }
}

#[test]
fn a_smooth_curve_keeps_its_samples() {
    assert_eq!(
        drawn(r#"<graph><function name="c">x^2</function></graph>"#).len(),
        200
    );
}

#[test]
fn a_branch_is_drawn_to_the_edge_at_its_pole() {
    for (f, ends) in [("tan(3x)", 40), ("1/x", 2), ("ln(x)", 1)] {
        let points = drawn(&format!(
            r#"<graph><function name="c">{f}</function></graph>"#
        ));
        let gap = |p: Option<&[f64; 2]>| p.is_none_or(|p| !p[1].is_finite());
        let mut reached = 0;
        for (i, p) in points.iter().enumerate() {
            // Each end of a branch within the graph's width.
            let end = gap(points.get(i + 1)) || i == 0 || gap(points.get(i - 1));
            if p[1].is_finite() && end && p[0].abs() < 9.99 {
                assert!(p[1].abs() > 10.0, "{f}: a branch ends at {p:?}");
                reached += 1;
            }
        }
        assert_eq!(reached, ends, "{f}");
    }
}
