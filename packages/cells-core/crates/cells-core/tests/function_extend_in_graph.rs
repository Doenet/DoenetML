//! A function that extends another, drawn in a graph, is sampled over
//! that graph's x-range, not its referent's (else [-10, 10]); and an
//! extend of a function made from an ODE system's solution has that
//! solution as its formula, bare or with attributes of its own.

use cells_core::program::SAMPLES;
use cells_core::testing::test_utils::dast_json;
use cells_core::{Document, LoadOptions};

fn load(src: &str) -> Document {
    let json = dast_json(src);
    Document::load(
        json.as_bytes(),
        LoadOptions {
            prune: false,
            ..Default::default()
        },
    )
    .unwrap()
    .0
}

fn cell(doc: &Document, name: &str, prop: &str) -> f64 {
    doc.cells[doc.cell(name, prop).unwrap().index()]
}

fn samples<'a>(doc: &'a Document, name: &str) -> &'a [f64] {
    let c = doc.cell(name, "samples").unwrap().index();
    &doc.cells[c..c + SAMPLES]
}

#[test]
fn an_extend_in_a_graph_samples_over_that_graph() {
    let doc = load(
        r#"<function name="f">x</function>
<graph xMin="-2" xMax="20"><function name="g" extend="$f"/></graph>"#,
    );
    assert_eq!(cell(&doc, "f", "xmin"), -10.0);
    // The graph's range and a tenth of it past each side (CORE-REQUESTS
    // row 29).
    let past = (20.0 - -2.0) * 0.1;
    let (lo, hi) = (-2.0 - past, 20.0 + past);
    assert_eq!(cell(&doc, "g", "xmin"), lo);
    assert_eq!(cell(&doc, "g", "xmax"), hi);
    let s = samples(&doc, "g");
    assert_eq!(s[0], lo);
    assert!((s[SAMPLES - 1] - hi).abs() < 1e-9, "{}", s[SAMPLES - 1]);
}

#[test]
fn an_extend_of_an_ode_solution_function_is_that_solution() {
    let doc = load(
        r#"<odeSystem name="ode" initialConditions="512" tolerance="0.01">
  <rightHandSide>0.0000006*x*(x-2000)(500-x)</rightHandSide>
</odeSystem>
<function name="f" extend="$ode.numericalSolution" />
<graph xMin="-2" xMax="20">
  <function extend="$f" name="bare" />
  <function extend="$f" name="styled" styleNumber="2" />
  <function extend="$ode.numericalSolution" name="direct" />
</graph>"#,
    );
    let direct = samples(&doc, "direct").to_vec();
    // Before t = 0 the solution has no value; after, it rises toward 2000.
    let missing = direct.iter().filter(|v| v.is_nan()).count();
    // Over [-4.2, 22.2], the graph's range and a tenth past each side.
    assert!((25..40).contains(&missing), "{missing} samples missing");
    assert!(
        (direct[SAMPLES - 1] - 2000.0).abs() < 1.0,
        "{}",
        direct[SAMPLES - 1]
    );
    for name in ["bare", "styled"] {
        assert_eq!(cell(&doc, name, "xmin"), -2.0 - 22.0 * 0.1, "{name}");
        let s = samples(&doc, name);
        for (k, (a, b)) in s.iter().zip(&direct).enumerate() {
            assert!(
                a.is_nan() && b.is_nan() || a == b,
                "{name} sample {k}: {a} vs {b}"
            );
        }
    }
}
