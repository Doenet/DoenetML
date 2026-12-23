//! The SIR simulation (`fixtures/sir.doenet`): `<clampNumber>` and
//! `<triggerSet>` together with `<functionIterates>`, `<repeat for>` over
//! its iterates and `<polyline>`; and a tuple as a component of type
//! math. What a tuple holds is the math's spec,
//! `src/components/values/math.spec.rs`.

use cells_core::components::ComponentType;
use cells_core::testing::reference;
use cells_core::testing::test_utils::{load, load_unpruned, repo_root};
use cells_core::{CellIdx, CompIdx};
use cells_core::{Document, Request};

fn cell(doc: &Document, path: &str, prop: &str) -> CellIdx {
    let c = doc
        .resolve_path(path)
        .unwrap_or_else(|| panic!("no component at {path}"));
    doc.prop_cells(c, prop)
        .unwrap_or_else(|| panic!("no {path}.{prop}"))[0]
}

fn val(doc: &Document, path: &str, prop: &str) -> f64 {
    doc.cells[cell(doc, path, prop).index()]
}

fn set(doc: &mut Document, path: &str, prop: &str, value: f64) -> cells_core::TickOutcome {
    let cell = cell(doc, path, prop);
    doc.request(&[Request { cell, value }])
}

fn type_into(doc: &mut Document, path: &str, text: &str) -> cells_core::TickOutcome {
    let h = doc.parse_math(text).unwrap();
    set(doc, path, "expr", h)
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-9 * b.abs().max(1.0)
}

/// The SIR recursion the document describes, for checking its iterates.
fn sir(s0: f64, i0: f64, r0: f64, a: f64, b: f64, n: usize) -> Vec<[f64; 3]> {
    let mut out = vec![[s0, i0, r0]];
    for _ in 0..n {
        let [s, i, r] = *out.last().unwrap();
        out.push([s - b * s * i, i + b * s * i - a * i, r + a * i]);
    }
    out
}

#[test]
fn a_tuple_is_a_math() {
    let doc = load(
        r#"
<clampNumber name="c" lowerValue="0" upperValue="Infinity">5</clampNumber>
<math name="t">($c, 2, $c + 1)</math>
<number name="second">$t[2]</number>
<number name="n">$t.numDimensions</number>
<number name="first">$t[1]</number>
<number name="third">$t.x3</number>
<mathInput name="ci" bindValueTo="$c"/>
"#,
    )
    .unwrap();
    // A tuple is a math holding its entries (ADR 0064 §1).
    let t = doc.resolve_path("t").unwrap();
    assert_eq!(doc.component_type(t), ComponentType::Math);
}

fn sir_doc() -> Document {
    let src = std::fs::read_to_string(repo_root().join("fixtures/sir.doenet")).unwrap();
    // The tests read props no renderer reads, a polyline's `numVertices`
    // among them (ADR 0019).
    load_unpruned(&src).unwrap()
}

fn check_sir(doc: &Document, s0: f64, i0: f64, r0: f64, a: f64, b: f64, n: usize) {
    let want = sir(s0, i0, r0, a, b, n);
    // Iteration k is the k-th iterate; the initial value is none.
    assert_eq!(val(doc, "iteration", "count"), n as f64);
    for (k, w) in want.iter().enumerate() {
        if k > 0 {
            for (j, &want) in w.iter().enumerate() {
                let got = val(doc, &format!("iteration[{k}]"), &format!("x{}", j + 1));
                assert!(close(got, want), "iterate {k} entry {j}: {got} vs {want}");
            }
        }
        let k = k + 1;
        for (r, j) in [("SPoints", 0), ("IPoints", 1), ("RPoints", 2)] {
            let p = format!("plot.{r}[{k}]");
            assert_eq!(val(doc, &p, "x"), (k - 1) as f64);
            assert!(close(val(doc, &p, "y"), w[j]));
        }
    }
    assert!(
        doc.resolve_path(&format!("plot.SPoints[{}]", n + 2))
            .is_none()
    );
}

#[test]
fn sir_loads_and_iterates() {
    let doc = sir_doc();
    assert_eq!(reference::check(&doc), None);
    check_sir(&doc, 9990.0, 10.0, 0.0, 0.1, 0.0001, 200);
    assert_eq!(val(&doc, "Ntot", "value"), 10000.0);
    assert_eq!(val(&doc, "plot", "xmax"), 50.0);
    assert_eq!(val(&doc, "plot", "ymin"), -2000.0);
    // Each polyline's vertices are its repeat's points (ADR 0075).
    let polylines: Vec<_> = CompIdx::below(doc.n_components())
        .filter(|&c| doc.component_type(c) == ComponentType::PolylineOverIterations)
        .collect();
    assert_eq!(polylines.len(), 3);
    for &p in &polylines {
        let count = doc.prop_cells(p, "numVertices").unwrap()[0];
        assert_eq!(doc.cells[count.index()], 201.0);
    }
    // Presentation attributes are read from the element.
    assert_eq!(
        doc.attr_text(polylines[1], "styleNumber").as_deref(),
        Some("2")
    );
}

#[test]
fn sir_drag_type_and_reset() {
    let mut doc = sir_doc();
    // Drag the infectives' point: snapped to the grid, held at x = 0 (its x
    // is a constant), and the whole simulation follows.
    let p = doc
        .resolve_path("plot")
        .and_then(|g| {
            doc.children(g).find_map(|k| match k {
                cells_core::Child::Component(c)
                    if doc.component_type(c) == ComponentType::Point
                        && doc.attr_text(c, "styleNumber").as_deref() == Some("2") =>
                {
                    Some(c)
                }
                _ => None,
            })
        })
        .unwrap();
    let cells = doc.prop_cells(p, "coords").unwrap();
    let t = doc.request_points(&[cells_core::PointRequest {
        cells: [cells[0], cells[1]],
        values: [3.2, 99.6],
    }]);
    assert!(!t.rebuilt);
    assert_eq!(doc.cells[cells[0].index()], 0.0);
    assert_eq!(doc.cells[cells[1].index()], 100.0);
    assert_eq!(val(&doc, "I0", "value"), 100.0);
    check_sir(&doc, 9990.0, 100.0, 0.0, 0.1, 0.0001, 200);
    // A negative initial count is clamped to zero.
    set(&mut doc, "S0", "value", -5.0);
    assert_eq!(val(&doc, "S0", "value"), 0.0);
    set(&mut doc, "S0", "value", 9990.0);

    // Parameters typed into the inputs.
    type_into(&mut doc, "a", "0.2");
    type_into(&mut doc, "b", "0.00005");
    check_sir(&doc, 9990.0, 100.0, 0.0, 0.2, 0.00005, 200);
    let t = type_into(&mut doc, "nIterates", "30");
    assert!(t.rebuilt);
    check_sir(&doc, 9990.0, 100.0, 0.0, 0.2, 0.00005, 30);
    assert_eq!(reference::check(&doc), None);

    // Reset parameters: back to the defaults, and back to 200 iterates.
    let reset = CompIdx::below(doc.n_components())
        .find(|&c| doc.component_type(c) == ComponentType::TriggerSet)
        .unwrap();
    let t = doc.trigger(reset);
    assert!(t.rebuilt, "{:?}", t.rebuild_error);
    check_sir(&doc, 9990.0, 100.0, 0.0, 0.1, 0.0001, 200);
    assert_eq!(val(&doc, "plot", "xmax"), 50.0);
    assert_eq!(reference::check(&doc), None);
}

/// An initial value whose entries are no numbers as written (a blank
/// entry, a symbol, a text) is a tuple of the numbers they evaluate to,
/// the missing value for what is none. Before, such an entry was held as
/// an expression, and the item of iteration 1 of a `<repeat for>` over
/// `allIteratesWithInitial` read each later iteration's number in that
/// entry as an expression's handle: a release build indexed past the
/// engine's expressions (found by the fuzzer).
#[test]
fn an_initial_entry_that_is_no_number_is_read_as_a_number() {
    for init in ["(9990, 10, )", "(9990, 10, x)", "(9990, 10, 2+3)"] {
        let src = format!(
            r#"<function name="f" variables="S I R">(S - 0.0001 S I, I + 0.0001 S I - 0.1 I, R + 0.1 I)</function>
               <math name="initial">{init}</math>
               <functionIterates name="it" function="$f" initialValue="$initial" numIterates="50"/>
               <repeat name="r" for="$it.allIteratesWithInitial" valueName="x"><number>$x[3]</number></repeat>"#
        );
        load(&src).unwrap_or_else(|e| panic!("{init}: {e}"));
    }
}

/// What a `<functionIterates>` written as `attrs` shows as
/// `[iterates] [finalIterate] numItems`, and its diagnostics' codes with
/// the attributes they mark.
fn iterates_of(pre: &str, attrs: &str) -> (String, Vec<(String, Option<String>)>) {
    let src = format!(
        r#"<setup>{pre}<functionIterates name="fi" {attrs}/></setup><p name="p">[$fi.iterates] [$fi.finalIterate] $fi.numItems</p>"#
    );
    let doc = cells_core::testing::test_utils::load(&src).unwrap();
    let shown = doc.rendered_text(doc.resolve_path("p").unwrap());
    let diags = doc
        .diagnostics()
        .iter()
        .filter(|d| !d.code.contains("-a0"))
        .map(|d| (d.code.to_string(), d.attribute.clone()))
        .collect();
    (shown, diags)
}

/// A count that isn't whole is rounded; one written below 0 is an error at
/// `numIterates`, and none is an error at the tag: no iterates either way
/// (#4299).
#[test]
fn function_iterates_count_is_rounded_and_a_missing_or_negative_one_is_an_error() {
    let f = r#"<function name="f">2x</function>"#;
    let (shown, diags) = iterates_of(f, r#"function="$f" initialValue="1" numIterates="2.6""#);
    assert_eq!((shown.as_str(), diags.len()), ("[2, 4, 8] [8] 3", 0));
    let (shown, diags) = iterates_of(f, r#"function="$f" initialValue="1" numIterates="-2""#);
    assert_eq!(shown, "[] [1] 0");
    assert_eq!(
        diags,
        [("cells-bad-number".into(), Some("numIterates".into()))]
    );
    let (shown, diags) = iterates_of(f, r#"function="$f" initialValue="1""#);
    assert_eq!(shown, "[] [1] 0");
    assert_eq!(diags, [("cells-iterates-cannot".into(), None)]);
}

/// With no function, an error at the tag and no iterates; a function whose
/// inputs and outputs differ, or an initial value of another size, an
/// error at `function` and blank iterates (#4299).
#[test]
fn function_iterates_with_no_function_or_sizes_that_differ_is_an_error() {
    let (shown, diags) = iterates_of("", r#"initialValue="1" numIterates="2""#);
    assert_eq!(shown, "[] [＿] 0");
    assert_eq!(diags, [("cells-iterates-cannot".into(), None)]);
    for (pre, initial) in [
        (
            r#"<function name="f" variables="x y">x+y</function>"#,
            "(1,2)",
        ),
        (
            r#"<function name="f" variables="u v">(v, u+v)</function>"#,
            "1",
        ),
        (r#"<function name="f">2x</function>"#, "(1,2)"),
    ] {
        let (shown, diags) = iterates_of(
            pre,
            &format!(r#"function="$f" initialValue="{initial}" numIterates="2""#),
        );
        assert!(shown.starts_with("[＿, ＿]"), "{pre} {initial}: {shown}");
        assert_eq!(
            diags,
            [("cells-iterates-cannot".into(), Some("function".into()))],
            "{pre} {initial}"
        );
    }
}
