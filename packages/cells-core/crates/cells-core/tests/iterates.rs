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
    assert_eq!(diags, [("doenet-i0051".into(), Some("numIterates".into()))]);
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
    for (pre, initial, code) in [
        (
            r#"<function name="f" variables="x y">x+y</function>"#,
            "(1,2)",
            "doenet-w0056",
        ),
        (
            r#"<function name="f" variables="u v">(v, u+v)</function>"#,
            "1",
            "cells-iterates-cannot",
        ),
        (
            r#"<function name="f">2x</function>"#,
            "(1,2)",
            "cells-iterates-cannot",
        ),
    ] {
        let (shown, diags) = iterates_of(
            pre,
            &format!(r#"function="$f" initialValue="{initial}" numIterates="2""#),
        );
        assert!(shown.starts_with("[＿, ＿]"), "{pre} {initial}: {shown}");
        assert_eq!(
            diags,
            [(code.into(), Some("function".into()))],
            "{pre} {initial}"
        );
    }
}

/// What `iterates` shows of a function written in `pre`, from `initial`.
fn shown_from(pre: &str, initial: &str, n: usize) -> String {
    let (shown, diags) = iterates_of(
        pre,
        &format!(r#"function="$f" initialValue="{initial}" numIterates="{n}""#),
    );
    assert!(diags.is_empty(), "{pre}: {diags:?}");
    shown.split(']').next().unwrap()[1..].to_string()
}

/// Each iterate is an evaluation of the function at the one before: a blank
/// outside its domain, which the next holds as a part, or, of a numerical
/// function, gives a blank (#4297).
#[test]
fn an_iterate_outside_the_functions_domain_is_a_blank() {
    let f = r#"<function name="f" domain="[0,10]">2x</function>"#;
    assert_eq!(shown_from(f, "3", 4), "6, 12, ＿, 2 ＿");
    let numeric = r#"<function name="f" domain="[0,10]" symbolic="false">2x</function>"#;
    assert_eq!(shown_from(numeric, "3", 4), "6, 12, ＿, ＿");
    let pair = r#"<function name="f" variables="u v" domain="[0,9] [0,9]">(v, u+v)</function>"#;
    assert_eq!(
        shown_from(pair, "(1,1)", 6),
        "(1, 2), (2, 3), (3, 5), (5, 8), (8, 13), (＿, ＿)"
    );
    // The domain of the function it is, or extends.
    for of in [
        r#"<function name="f">$g</function>"#,
        r#"<function name="f" extend="$g"/>"#,
    ] {
        let pre = format!(r#"<function name="g" domain="[0,10]">x+4</function>{of}"#);
        assert_eq!(shown_from(&pre, "1", 4), "5, 9, 13, ＿", "{of}");
    }
}

/// A function with no formula, a piecewise one and a derivative iterate as
/// they are evaluated.
#[test]
fn a_function_of_any_kind_iterates() {
    let interpolated = r#"<function name="g" maxima="(2,5)" minima="(-2,-3)"/>"#;
    assert_eq!(
        shown_from(&interpolated.replace("\"g\"", "\"f\""), "1", 3),
        "3.75, 1.94, 4.99"
    );
    // Its formula applies it: twice it, less 1.
    let applied = format!(r#"{interpolated}<function name="f">2$$g(x)-1</function>"#);
    assert_eq!(shown_from(&applied, "1", 1), "6.5");
    let slope = format!(r#"{interpolated}<derivative name="f">$g</derivative>"#);
    assert_eq!(shown_from(&slope, "1", 2), "2.25, -0.5");
    let piecewise = r#"<piecewiseFunction name="f"><function domain="(-infinity,1)">x</function><function domain="[1,infinity)">x^2-3</function></piecewiseFunction>"#;
    assert_eq!(shown_from(piecewise, "3", 3), "6, 33, 1086");
    let derivative = r#"<function name="g">x^3-3x</function><derivative name="f">$g</derivative>"#;
    assert_eq!(shown_from(derivative, "1", 3), "0, -3, 24");
}

/// A symbol in the initial value or the formula stays in the iterates,
/// written there or held by a math.
#[test]
fn iterates_hold_symbols() {
    let f = r#"<function name="f">x+4</function><math name="m">a</math>"#;
    assert_eq!(shown_from(f, "a", 2), "a + 4, a + 8");
    assert_eq!(shown_from(f, "$m", 2), "a + 4, a + 8");
    let written = r#"<function name="f">a x</function>"#;
    assert_eq!(shown_from(written, "2", 2), "2 a, 2 a²");
    let held = r#"<math name="m">b</math><function name="f">$m x</function>"#;
    assert_eq!(shown_from(held, "3", 2), "3 b, 3 b²");
}

/// An iterate is what its evaluation shows: a fraction, a root or a
/// constant stays one, as `$$f(1)` of it does; decimals stay decimals.
#[test]
fn iterates_are_exact() {
    for (f, from, shows) in [
        ("x/3", "1", "1/3, 1/9"),
        ("x+1", "1/2", "3/2, 5/2"),
        ("sqrt(x)", "2", "sqrt(2), sqrt(sqrt(2))"),
        ("x+pi", "0", "π, 2 π"),
        ("3.5x(1-x)", "0.4", "0.84, 0.47"),
    ] {
        let pre = format!(r#"<function name="f">{f}</function>"#);
        assert_eq!(shown_from(&pre, from, 2), shows, "{f} from {from}");
    }
}

/// `x(1-x)` doubles the digits of an exact number, and the size of an
/// expression, each time: a large number, or one too long to write, is its
/// decimal, so any number of iterates loads.
#[test]
fn iterates_that_grow_are_bounded() {
    for m in ["1/3", "0.3"] {
        let pre = format!(r#"<math name="m">{m}</math><function name="f">5/2 x(1-x)</function>"#);
        assert!(shown_from(&pre, "$m", 60).ends_with(", 0.6"), "{m}");
    }
    let pre = r#"<function name="f">cos(x)-x/3</function>"#;
    assert!(shown_from(pre, "1", 50).ends_with(", 0.616"));
}

/// One that holds a symbol has no decimal: too long, it is blank, said at
/// load at `numIterates`, for a formula that uses its variable twice, not
/// for a linear one, or one that uses it once.
#[test]
fn iterates_too_long_to_compute_are_said() {
    let codes = |f: &str, from: &str, n: usize| -> Vec<&'static str> {
        let doc = cells_core::testing::test_utils::load(&format!(
            r#"<math name="m">b</math><function name="f">{f}</function>
               <functionIterates name="i" function="$f" initialValue="{from}" numIterates="{n}"/>
               <p name="p">$i.iterates[{n}]</p>"#
        ))
        .unwrap();
        doc.diagnostics().iter().map(|d| d.code).collect()
    };
    for from in ["b", "$m"] {
        assert_eq!(codes("x(1-x)", from, 30), ["cells-limit-reached"]);
        assert!(codes("x(1-x)", from, 8).is_empty());
        assert!(codes("2x+x/3", from, 30).is_empty());
        assert!(codes("x^2+1", from, 30).is_empty());
    }
    assert_eq!(codes("x^2+c x", "1", 30), ["cells-limit-reached"]);
    assert!(codes("x(1-x)", "1/3", 30).is_empty());
}

/// One that nests what it is evaluated at grows a level each time, few
/// nodes though it adds: past `MAX_INPUT_DEPTH` levels it is blank too,
/// said at load, where simplifying it took longer each level than the last
/// (a relation of relations took minutes: the 12-29 nightly fuzz timeout).
#[test]
fn iterates_too_deep_to_compute_are_said() {
    let load = |f: &str, n: usize| {
        let started = std::time::Instant::now();
        let doc = cells_core::testing::test_utils::load(&format!(
            r#"<function name="f">{f}</function>
               <functionIterates name="i" function="$f" initialValue="b" numIterates="{n}"/>
               <p name="p">$i.finalIterate</p>"#
        ))
        .unwrap();
        assert!(started.elapsed().as_secs() < 10, "{f} {n}");
        let codes: Vec<&str> = doc.diagnostics().iter().map(|d| d.code).collect();
        (doc.rendered_text(doc.resolve_path("p").unwrap()), codes)
    };
    assert_eq!(load("(0 = x)", 3), ("0 = (0 = (0 = b))".into(), vec![]));
    for f in ["(0 = x)", "sin(x)+1"] {
        let (shown, codes) = load(f, 300);
        assert_eq!(
            (shown.as_str(), codes),
            ("\u{ff3f}", vec!["cells-limit-reached"]),
            "{f}"
        );
    }
}

/// The iterates after one too long are blank too, an entry of one among
/// them: a function of a blank is an expression of the blank, which grew
/// again, so a load took half a minute.
#[test]
fn an_iterate_after_one_too_long_is_blank() {
    for (f, from, read) in [
        (r#"<function name="f">x(1-x)</function>"#, "b", ""),
        (
            r#"<function name="f" variables="S I">(S-0.2 S I, I+0.2 S I)</function>"#,
            "(b, 10)",
            "[2]",
        ),
    ] {
        let doc = load(&format!(
            r#"<mathInput name="n" prefill="200"/>{f}
               <functionIterates name="i" function="$f" initialValue="{from}" numIterates="$n"/>
               <math name="a">$i.iterates[2]{read}</math><math name="b">$i.iterates[20]{read}</math>
               <math name="c">$i.iterates[21]{read}</math><math name="d">$i.iterates[200]{read}</math>"#
        ))
        .unwrap();
        let shown = |m: &str| doc.rendered_text(doc.resolve_path(m).unwrap());
        assert!(shown("a").contains('b'), "{f}: {}", shown("a"));
        assert_eq!(["b", "c", "d"].map(shown), ["\u{ff3f}"; 3], "{f}");
    }
}
