//! A curve's coordinates given as `<piecewiseFunction>`s (CORE-REQUESTS
//! row 197): each written function is a coordinate, in the order written,
//! as the current core's, sampled as its cases give it.

mod common;
use cells_core::Document;
use cells_core::program::SAMPLES;
use cells_core::testing::test_utils::load;

fn samples(doc: &Document, name: &str, prop: &str) -> Vec<f64> {
    let c = doc.cell(name, prop).unwrap().index();
    doc.cells[c..c + SAMPLES].to_vec()
}

fn read(src: &str) -> (Document, String) {
    let d = load(&format!(
        r#"<graph>{src}</graph><p name="p">$c.curveType $c.parMin $c.parMax: [$c.functionExpr] [$c.functionExpr2]</p>"#
    ))
    .unwrap();
    let p = common::text(&d, "p");
    (d, p)
}

/// Two piecewise functions are a parametric curve `(f(t), g(t))`, not one
/// function's graph of their product.
#[test]
fn two_piecewise_functions_are_a_parametric_curve() {
    let (d, p) = read(
        r#"<curve name="c"><piecewiseFunction><function domain="(-inf,0]">-x</function><function domain="(0,inf)">x</function></piecewiseFunction><piecewiseFunction><function>x^2</function></piecewiseFunction></curve>"#,
    );
    assert_eq!(
        p,
        "parameterization -10 10: [piecewise((-x, x ≤ 0), (x, x > 0))] [x²]"
    );
    // At t = -10 and at t = 10: (|t|, t²).
    let (xs, ys) = (samples(&d, "c", "samplesX"), samples(&d, "c", "samples"));
    assert_eq!((xs[0], ys[0]), (10.0, 100.0));
    assert_eq!((xs[SAMPLES - 1], ys[SAMPLES - 1]), (10.0, 100.0));
}

/// A `<function>` and a `<piecewiseFunction>` are a parametric curve
/// too, in the order written.
#[test]
fn a_function_and_a_piecewise_function_are_in_the_order_written() {
    let (_, p) = read(
        r#"<curve name="c"><function>x^3</function><piecewiseFunction><function>x^2</function></piecewiseFunction></curve>"#,
    );
    assert_eq!(p, "parameterization -10 10: [x³] [x²]");
    let (_, p) = read(
        r#"<curve name="c"><piecewiseFunction><function>x^2</function></piecewiseFunction><function>x^3</function></curve>"#,
    );
    assert_eq!(p, "parameterization -10 10: [x²] [x³]");
}

/// One piecewise function is still that function's graph.
#[test]
fn one_piecewise_function_is_its_graph() {
    let (d, p) = read(
        r#"<curve name="c"><piecewiseFunction><function domain="(-inf,0]">-x</function><function domain="(0,inf)">x</function></piecewiseFunction></curve>"#,
    );
    assert!(p.starts_with("function "), "{p}");
    assert!(p.contains("[piecewise((-x, x ≤ 0), (x, x > 0))]"), "{p}");
    // |x| over the graph's x-range, -10 to 10, and a tenth of it past each
    // side (CORE-REQUESTS row 29): sampled, where its samples were NaN.
    let ys = samples(&d, "c", "samples");
    assert_eq!((ys[0], ys[SAMPLES - 1]), (12.0, 12.0));
    assert!(ys.iter().all(|y| y.is_finite()));
}
