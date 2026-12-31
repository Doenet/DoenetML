//! Functions of one variable read at any `x` (ADR 0049): a `<function>`
//! on its domain and a `<piecewiseFunction>` of its pieces, as a reader
//! that samples a function itself asks for them (`Document::function_value`);
//! and a spline's samples, read from its sample cells. What the components
//! show as props is their specs': `src/components/values/curve.spec.rs`,
//! `src/components/values/piecewise_function.spec.rs`.

mod common;

use cells_core::Document;
use cells_core::testing::test_utils::load;

fn at(doc: &mut Document, name: &str, x: f64) -> Option<f64> {
    let c = doc.resolve_path(name).unwrap();
    doc.function_value(c, x)
}

#[test]
fn a_function_is_missing_outside_its_domain() {
    let mut doc =
        load(r#"<graph><function name="f" domain="(-4, 7]" variables="t">t^2</function></graph>"#)
            .unwrap();
    assert_eq!(at(&mut doc, "f", 2.0), Some(4.0));
    assert_eq!(at(&mut doc, "f", 7.0), Some(49.0));
    assert!(at(&mut doc, "f", -4.0).unwrap().is_nan());
    assert!(at(&mut doc, "f", 8.0).unwrap().is_nan());
}

#[test]
fn a_piecewise_function_is_its_first_piece_there() {
    let mut doc = load(
        r#"<graph><piecewiseFunction name="h">
             <function domain="[0,0]">1/2</function>
             <function domain="(0,Infinity)">1</function>
             <function domain="(s,t)">7</function>
             <function>0</function>
           </piecewiseFunction></graph>"#,
    )
    .unwrap();
    for (x, y) in [(-1.0, 0.0), (0.0, 0.5), (1e-6, 1.0), (3.0, 1.0)] {
        assert_eq!(at(&mut doc, "h", x), Some(y), "h({x})");
    }
}

#[test]
fn a_piecewise_functions_own_domain_cuts_it() {
    let mut doc = load(
        r#"<graph><piecewiseFunction name="f" domain="[1, 3)">
             <function>x</function>
           </piecewiseFunction></graph>"#,
    )
    .unwrap();
    assert_eq!(at(&mut doc, "f", 1.0), Some(1.0));
    assert!(at(&mut doc, "f", 3.0).unwrap().is_nan());
}

#[test]
fn what_is_no_function_of_one_variable_has_no_value() {
    let mut doc =
        load(r#"<function name="g" variables="x y">x+y</function><math name="m">x</math>"#)
            .unwrap();
    assert_eq!(at(&mut doc, "g", 1.0), None);
    assert_eq!(at(&mut doc, "m", 1.0), None);
}

/// A spline's segment is the cubic Bezier from each point to the next
/// whose control points are each point plus its control vector toward the
/// other (`<bezierControls>`, symmetric: the one toward the next point is
/// the opposite of the one written).
#[test]
fn a_spline_segment_is_the_bezier_cubic_of_its_control_points() {
    let doc = load(
        r#"<graph><curve name="c" through="(1, 2) (3, 4)">
             <bezierControls>(3,1) (-1,5)</bezierControls>
           </curve></graph>"#,
    )
    .unwrap();
    let [p1, c1, c2, p2] = [[1.0, 2.0], [-2.0, 1.0], [2.0, 9.0], [3.0, 4.0]];
    let n = cells_core::program::SAMPLES;
    let xs = doc.cell("c", "samplesX").unwrap().index();
    let ys = doc.cell("c", "samples").unwrap().index();
    for k in [0, 37, 120, n - 1] {
        let s = k as f64 / (n - 1) as f64;
        let b = |d: usize| {
            let r = 1.0 - s;
            r * r * r * p1[d]
                + 3.0 * r * r * s * c1[d]
                + 3.0 * r * s * s * c2[d]
                + s * s * s * p2[d]
        };
        assert!((doc.cells[xs + k] - b(0)).abs() < 1e-12, "x at {k}");
        assert!((doc.cells[ys + k] - b(1)).abs() < 1e-12, "y at {k}");
    }
}

/// A function by its extrema or through points has no formula, a blank,
/// and is `symbolic` as written, as the current core has it, though it
/// evaluates through its pieces; a periodic set is named as DoenetML names
/// it.
#[test]
fn a_function_with_no_formula_has_a_blank_one() {
    let doc = cells_core::testing::test_utils::load(
        r#"<setup><function name="g" minima="(1,2)"/><function name="h" symbolic="false" through="(1,2) (3,4)"/><periodicSet name="s" offsets="1" period="3"/></setup><p name="p">$g.formula|$g.symbolic|$$g(1)|<math>$g</math>|$h.formula|$h.symbolic</p><p name="q">$s.latex|<math>$s</math></p>"#,
    )
    .unwrap();
    let shown = |name: &str| doc.rendered_text(doc.resolve_path(name).unwrap());
    assert_eq!(shown("p"), "＿|true|2|＿|＿|false");
    assert_eq!(
        shown("q"),
        r"\operatorname{periodic_set}\left(\left( 1, 3, -\infty, \infty \right)\right)|periodic_set((1, 3, -∞, ∞))"
    );
}

/// A function, a derivative or a clamp of a function that has no formula,
/// an interpolated or a piecewise one, is evaluated piece by piece, and
/// has a blank formula, as the current core has them.
#[test]
fn a_function_of_one_with_no_formula_is_evaluated_through_its_pieces() {
    let shown = |h: &str, of: &str| {
        let doc = load(&format!(
            r#"<setup>{h}<function name="e">$h</function><function name="ee">$e</function><derivative name="d">$h</derivative><derivative name="dd">$d</derivative><clampFunction name="c" upperValue="3">$h</clampFunction><wrapFunctionPeriodic name="w" upperValue="3">$h</wrapFunctionPeriodic></setup><p name="p">{of}</p>"#
        ))
        .unwrap();
        doc.rendered_text(doc.resolve_path("p").unwrap())
    };
    let spline = r#"<function name="h" through="(1,2) (3,4) (5,0)"/>"#;
    let pieces = r#"<piecewiseFunction name="h"><function domain="(-10,3]">x+1</function><function>10-2x</function></piecewiseFunction>"#;
    let values = "$$e(3) $$ee(3) $$c(2) $$c(4) $$w(4)";
    assert_eq!(shown(spline, values), "4 4 3 3 0");
    assert_eq!(shown(pieces, values), "4 4 3 2 2");
    assert_eq!(shown(spline, "$$d(2) $$d(4) $$dd(2)"), "1 -2 -1");
    // A piecewise function, which is not symbolic, has no derivative.
    assert_eq!(shown(pieces, "$$d(2)"), "NaN");
    let formulas = "$e.formula $d.formula $c.formula";
    assert_eq!(shown(spline, formulas), "＿ ＿ ＿");
    // A function of a piecewise function is that function, what it
    // shows included (piecewiseFunction.nested, #5209): its formula reads
    // as the piecewise function's (ADR 0104).
    assert_eq!(shown(pieces, "$e.formula"), shown(pieces, "$h.formula"));
    assert_eq!(shown(pieces, "$d.formula $c.formula"), "＿ ＿");
    let told = "$h.symbolic $e.symbolic $e.maxima";
    assert_eq!(shown(spline, told), "true true (3, 4)");
    assert_eq!(shown(pieces, told), "false false (3, 4)");
}

/// A function whose formula evaluates one with no formula (interpolated,
/// piecewise, numerical, their derivative) has its value wherever it is
/// evaluated, and shows the blank for a formula.
#[test]
fn a_function_of_an_evaluation_of_one_with_no_formula() {
    const GIVEN: &str = r#"<setup><number name="n">2</number>
        <function name="h" through="(0,0) (1,1) (2,4) (3,9)"/>
        <piecewiseFunction name="q"><function domain="(0,2)">x</function><function domain="[2,5)">x^2</function></piecewiseFunction>
        <derivative name="d">$h</derivative>
        <function name="v">$h</function>
        <function name="numeric" symbolic="false">x^2</function>
        <function name="cube">x^3</function></setup>"#;
    for (formula, shows) in [
        ("$$h(x)+1", "5|2|＿|＿|5"),
        ("$$q(x)+$n", "6|3|＿|＿|6"),
        ("2$$h(x)$$q(x)", "32|2|＿|＿|32"),
        ("$$h(x-1)", "1|0|＿|＿|1"),
        ("$$h(x^2)", "15|1|＿|＿|15"),
        ("$$d(x)+1", "5|3|＿|＿|5"),
        ("$$v(x)+1", "5|2|＿|＿|5"),
        ("$$numeric(x)+1", "5|2|＿|＿|5"),
        ("sin($$h(x))", "sin(4)|sin(1)|＿|＿|-0.757"),
        // At a number, or of a function with a formula, a formula.
        ("$$h($n)+x", "6|5|4 + x|y + 4|6"),
        ("$$cube(x)+1", "9|2|x³ + 1|y³ + 1|9"),
        (
            "<derivative>$cube</derivative>+1",
            "13|4|3 x² + 1|3 y² + 1|13",
        ),
        ("<sign>x</sign>", "1|1|sign(x)|sign(y)|1"),
    ] {
        for unpruned in [false, true] {
            let src = format!(
                r#"{GIVEN}<graph><function name="f">{formula}</function>
                <point name="P" x="2" y="0"><constrainTo>$f</constrainTo></point></graph>
                <p name="p">$$f(2)|$$f(1)|<math>$f.formula</math>|<math>$$f(y)</math>|<number>$P.y</number></p>"#
            );
            let doc = match unpruned {
                true => cells_core::testing::test_utils::load_unpruned(&src).unwrap(),
                false => load(&src).unwrap(),
            };
            assert_eq!(common::text(&doc, "p"), shows, "{formula}");
            assert_eq!(cells_core::testing::reference::check(&doc), None);
        }
    }
}

/// An evaluation in math of a function whose formula reads more than
/// numbers is its value (CORE-REQUESTS row 227).
#[test]
fn an_evaluation_in_math_of_any_formula() {
    for (function, shows) in [
        (r#"<function name="f"><sign>x</sign></function>"#, "1|1 + 1"),
        (
            r#"<function name="g">x^2</function><function name="f">$g</function>"#,
            "9|9 + 1",
        ),
        (
            r#"<function name="g">x^2</function><function name="f">$$g(x)+1</function>"#,
            "10|10 + 1",
        ),
        (
            r#"<mathInput name="i" prefill="x^2"/><function name="f">$i</function>"#,
            "9|9 + 1",
        ),
        (
            r#"<math name="m">3</math><function name="f">$m x</function>"#,
            "9|9 + 1",
        ),
    ] {
        let doc = load(&format!(
            r#"{function}<p name="p"><math>$$f(3)</math>|<math>$$f(3)+1</math></p>"#
        ))
        .unwrap();
        assert_eq!(common::text(&doc, "p"), shows, "{function}");
    }
}

/// A function of one with a domain is the blank outside it, shows its
/// formula, and has its extrema; so is a curve or a piece written with it.
#[test]
fn a_function_of_one_on_a_domain_or_with_no_formula() {
    const F: &str = r#"<function name="f" maxima="(2,5)" minima="(-2,-3)"/>"#;
    const D: &str = r#"<function name="f" domain="(-1,3]">x^2-2</function>"#;
    for (given, shown, shows) in [
        (
            format!("{D}<function name=\"g\">$$f(x)+1</function>"),
            "$$g(5)|$$g(2)|$$g(-1)|<math>$g.formula</math>|<number>$$g(5)</number>|$g.minima",
            "＿ + 1|3|＿ + 1|x² - 2 + 1|＿|(0, -1)",
        ),
        (
            format!("{D}<function name=\"g\">$$f(x-2)+1</function>"),
            "$$g(5)|$$g(6)|$g.minima",
            "8|＿ + 1|(2, -1)",
        ),
        (
            format!(
                "{D}<function name=\"g\">$$f(x)+1</function><function name=\"h\">$$g(x)+1</function>"
            ),
            "$$h(2)|$$h(5)|<boolean>$g.formula = x^2-1</boolean>",
            "4|＿ + 1 + 1|true",
        ),
        (
            format!(
                "{F}<function name=\"g\">$$f(2x)+1</function><derivative name=\"d\">$g</derivative>"
            ),
            "$$g(1.5)|$g.maxima|$g.minima|<math>$g.formula</math>|<math>$d.formula</math>|<number>$$d(1.5)</number>",
            "5|(1, 6)|(-1, -2)|＿|＿|＿",
        ),
        (
            format!(
                "{F}<graph><curve name=\"c\">$$f(x)+1</curve><point name=\"P\" x=\"1.5\" y=\"0\"><constrainTo>$c</constrainTo></point></graph>"
            ),
            "$P",
            "(1.5, 5.66)",
        ),
        (
            format!(
                "{F}<piecewiseFunction name=\"g\"><function domain=\"[0,2]\">$$f(x)+1</function></piecewiseFunction>"
            ),
            "$$g(1.5)",
            "5.66",
        ),
    ] {
        let doc = load(&format!(r#"{given}<p name="p">{shown}</p>"#)).unwrap();
        assert_eq!(common::text(&doc, "p"), shows, "{given}");
        assert_eq!(cells_core::testing::reference::check(&doc), None);
    }
}

/// A point constrained to a function goes to its graph's point over it, and
/// with none there to the nearest, by where a drag asked it to be.
#[test]
fn a_point_over_no_point_of_a_graph_goes_to_the_nearest() {
    let mut doc = load(
        r#"<function name="f">sqrt(x)</function><graph><point name="P" x="-1" y="3"><constrainTo>$f</constrainTo></point></graph><p name="p">$P</p>"#,
    )
    .unwrap();
    let c = doc.resolve_path("P").unwrap();
    let cells = ["x", "y"].map(|prop| doc.prop_cells(c, prop).unwrap()[0]);
    assert_eq!(common::text(&doc, "p"), "(0.54, 0.735)");
    for (values, shown) in [([4.0, 7.0], "(4, 2)"), ([-1.0, 3.0], "(0.54, 0.735)")] {
        doc.request_points(&[cells_core::PointRequest { cells, values }]);
        assert_eq!(common::text(&doc, "p"), shown);
        assert_eq!(cells_core::testing::reference::check(&doc), None);
    }
}

/// An ODE system's solution has no formula: a function that extends one
/// shows 0, as the current core's does, never what the engine holds for it, is evaluated
/// numerically, and has its value in another function's formula.
#[test]
fn a_function_of_an_ode_solution_has_values_and_no_formula() {
    let doc = load(
        r#"<setup><odeSystem name="ode" initialConditions="2"><rightHandSide>x</rightHandSide></odeSystem><function name="s" extend="$ode.numericalSolutions[1]"/><function name="u">$$s(x)+1</function></setup>
           <p name="p">$s.formula|<math>$s</math>|<text>$s.formula</text>|$$s(0)|<math>$$s(0)+1</math>|$$s(y)|$u.formula|$$u(0)|<boolean>$$s(0)=2</boolean></p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "0|0|0|2|2 + 1|NaN|＿|3|true");
}

/// An evaluation written in an attribute (`radius="$$f(1)"`) is a value
/// there as in content, of a function no formula is put in for too: one
/// given by points, of pieces, or with a domain.
#[test]
fn an_evaluation_in_an_attribute_is_its_value() {
    let doc = load(
        r#"<function name="f" through="(0,1) (1,3.75)"/>
           <function name="h" domain="[0,2]">x+1</function>
           <piecewiseFunction name="g"><function domain="[0,1]">x</function><function domain="(1,4]">9</function></piecewiseFunction>
           <circle name="a" radius="$$f(1)"/><circle name="b" radius="2$$g(3)"/>
           <circle name="c" radius="$$h($$h(0))"/><circle name="d" radius="$$h(5)"/>
           <point name="P" xs="$$f(1) 2"/>
           <line name="l" equation="y=$$f(1)x+$$f(0)"/>
           <line name="k" through="(2,5) (0,$$f(0))"/>
           <p name="s">$l.slope, $k.slope</p>
           <function name="u">x+1</function><line name="o" equation="y=$$u(1)x+$$u(0)"/>
           <repeat for="$$u(1) 5" valueName="n" name="w"><number>$n</number></repeat>
           <p name="q">$o.equation, $w</p>
           <repeat for="0 1" valueName="n" name="r"><circle name="e" radius="$$f($n)"/></repeat>"#,
    )
    .unwrap();
    let shown = |path: &str, prop: &str| common::v(&doc, path, prop);
    assert_eq!(shown("a", "radius"), 3.75);
    assert_eq!(shown("b", "radius"), 18.0);
    assert_eq!(shown("c", "radius"), 2.0);
    assert!(shown("d", "radius").is_nan());
    assert_eq!(shown("P", "x"), 3.75);
    assert_eq!(shown("P", "y"), 2.0);
    assert_eq!(common::text(&doc, "s"), "3.75, 2");
    // Computed, not the formula put in.
    assert_eq!(common::text(&doc, "q"), "y = 2 x + 1, 2, 5");
    assert_eq!(shown("r[1].e", "radius"), 1.0);
    assert_eq!(shown("r[2].e", "radius"), 3.75);
}

/// A function outside a repeat is evaluated in it as outside: on its
/// domain, and by its pieces, not as a plain formula.
#[test]
fn a_function_is_evaluated_in_a_repeat_as_outside_it() {
    for (f, shows) in [
        (
            r#"<function name="f" through="(0,1) (1,3.75)"/>"#,
            "3.75 9.25",
        ),
        (
            r#"<function name="f" domain="[0,2]">x+1</function>"#,
            "2 ＿",
        ),
        (
            r#"<piecewiseFunction name="f"><function domain="[0,1]">x</function><function domain="(1,4]">9</function></piecewiseFunction>"#,
            "1 9",
        ),
    ] {
        let doc = load(&format!(
            r#"{f}<p name="p">$$f(1) $$f(3)</p>
               <repeat for="0" valueName="n" name="r"><p name="p">$$f(1) $$f(3)</p></repeat>
               <conditionalContent name="c"><case condition="true"><p name="q">$$f(1) $$f(3)</p></case></conditionalContent>"#
        ))
        .unwrap();
        let texts: Vec<String> = (0..doc.n_components() as u32)
            .map(cells_core::CompIdx::new)
            .filter(|&c| format!("{:?}", doc.component_type(c)) == "P")
            .map(|c| doc.rendered_text(c))
            .collect();
        assert_eq!(texts, [shows; 3], "{f}");
    }
}

/// An evaluation of a function a select, a conditional or a group of one
/// stands for (CHOICES-1.8): that one, by its own variables and domain, as
/// the choice changes; a blank while no case is shown.
#[test]
fn an_evaluation_of_a_function_a_choice_makes() {
    let mut doc = load(
        r#"<booleanInput name="b"/><select name="s"><option><function name="f" variables="t" domain="(0,2)">t^2</function></option></select>
<conditionalContent name="c"><case condition="$b"><function name="f" variables="t">t^2</function></case><else><function name="f">x^3</function></else></conditionalContent>
<conditionalContent name="one" condition="$b"><function name="h">x^2</function></conditionalContent>
<group name="g"><function>x^2</function></group>
<p name="ps">$$s(1), $$s(y), $$s.f(1)</p><p name="pc">$$c(3), $$c.f(3), $$c(y)</p>
<p name="po"><math>$$one(3)</math> $$one.h(3)</p><p name="pg">$$g(3)</p>"#,
    )
    .unwrap();
    assert_eq!(
        doc.rendered_text(doc.resolve_path("ps").unwrap()),
        "1, y², 1"
    );
    let shown = |doc: &Document, name: &str| doc.rendered_text(doc.resolve_path(name).unwrap());
    assert_eq!(shown(&doc, "pg"), "9");
    assert_eq!(shown(&doc, "pc"), "27, 27, y³");
    assert_eq!(shown(&doc, "po"), "\u{ff3f} \u{ff3f}");
    common::set(&mut doc, "b", "value", 1.0);
    assert_eq!(shown(&doc, "pc"), "9, 9, y²");
    assert_eq!(shown(&doc, "po"), "9 9");
}

/// The `samples` of `name`, all `SAMPLES` of them.
fn samples(doc: &Document, name: &str) -> Vec<f64> {
    let s = doc.cell(name, "samples").unwrap();
    (0..cells_core::program::SAMPLES)
        .map(|k| doc.cells[s.offset(k).index()])
        .collect()
}

/// A function extended into a graph from outside any is sampled over the
/// graph it sits in, as a function written there is, not over the
/// [-10, 10] of one in no graph.
#[test]
fn an_extend_into_a_graph_is_sampled_over_the_graph() {
    let doc = load(
        r#"<function name="lin">x</function>
           <graph xMin="-2" xMax="20"><function name="g" extend="$lin"/></graph>
           <graph xMin="1" xMax="3"><function name="h" extend="$g"/></graph>"#,
    )
    .unwrap();
    // Each graph's range and a tenth of it past each side (CORE-REQUESTS
    // row 29).
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    let g = samples(&doc, "g");
    assert!(near(g[0], -4.2) && near(g[g.len() - 1], 22.2), "{g:?}");
    let h = samples(&doc, "h");
    assert!(near(h[0], 0.8) && near(h[h.len() - 1], 3.2), "{h:?}");
}

/// An `<odeSystem>`'s solution drawn in a graph over [-2, 20] has a value
/// from its initial time on, through the graph's right edge, and none
/// before it (the odeSystem Cypress test: 100 samples of 200 were NaN when
/// the curve was sampled over [-10, 10]).
#[test]
fn an_ode_solution_in_a_graph_is_sampled_over_the_graph() {
    let doc = load(
        r#"<odeSystem name="ode" initialConditions="512" tolerance="0.01">
             <rightHandSide>0.0000006*x*(x-2000)(500-x)</rightHandSide>
           </odeSystem>
           <function name="f" extend="$ode.numericalSolution"/>
           <graph xMin="-2" xMax="20"><function extend="$f" name="curve"/></graph>"#,
    )
    .unwrap();
    // Over the graph's range and a tenth of it past each side
    // (CORE-REQUESTS row 29).
    let ys = samples(&doc, "curve");
    let (lo, hi) = (-2.0 - 2.2, 20.0 + 2.2);
    let dx = (hi - lo) / (ys.len() - 1) as f64;
    for (k, y) in ys.iter().enumerate() {
        let t = lo + k as f64 * dx;
        assert_eq!(y.is_nan(), t < 0.0, "at t = {t}: {y}");
    }
    assert!(
        (ys[ys.len() - 1] - 2000.0).abs() < 1.0,
        "{}",
        ys[ys.len() - 1]
    );
}

/// A parabola extended into a graph from outside any is sampled over that
/// graph too, as a function is.
#[test]
fn a_parabola_extended_into_a_graph_is_sampled_over_the_graph() {
    let doc = load(
        r#"<parabola name="p"/>
           <graph xMin="-2" xMax="20"><parabola name="q" extend="$p"/></graph>"#,
    )
    .unwrap();
    let q = samples(&doc, "q");
    let near = |a: f64, b: f64| (a - b).abs() < 1e-9;
    assert!(
        near(q[0], 4.2 * 4.2) && near(q[q.len() - 1], 22.2 * 22.2),
        "{q:?}"
    );
}

/// A derivative of a function of several variables that writes none takes
/// that function's, in their order, through a function and a derivative
/// of it too, and is its formula's derivative in the first (#2998).
#[test]
fn a_derivative_takes_its_function_s_variables_in_their_order() {
    let doc = load(
        r#"<setup>
      <function name="f" variables="x y z">sin(x+y^2)z</function>
      <function name="f2" variables="z y x">$f</function>
      <derivative name="d1">$f</derivative>
      <derivative name="d2">$f2</derivative>
      <derivative name="d3" derivVariables="x x y">$f</derivative>
      <derivative name="d4">$d2</derivative>
      <function name="g" variables="x_1 x_2 x_3">sin(x_1+x_2^2)x_3</function>
      <function name="g2" variables="x_3 x_2 x_1">$g</function>
      <derivative name="d5">$g2</derivative>
    </setup>
    <p name="q">$d1.variables|$d1.numInputs|$d2.variables|$d2.formula|$d3.derivVariables|$d4.formula|$d5.formula</p>
    <p name="p">$$d1(0,0,2) $$d2(1,0,0) $$d2(1,0,3)|$$d5(0,0,1)</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "2 0 sin(3)|sin(1)");
    assert_eq!(
        common::text(&doc, "q"),
        "x, y, z|3|z, y, x|sin(y² + x)|x, x, y|0|sin(x₂² + x₁)"
    );
}

/// A function's `variables`, read whole, are a list of its variables, one
/// math each, as the current core's (#5184): a reference to them holds
/// one component per variable, a derivative's that it takes from its
/// function too.
#[test]
fn a_function_s_variables_are_one_math_each() {
    let doc = cells_core::testing::test_utils::load(
        r#"<function name="f" variables="x y z">sin(x+y^2)z</function>
        <derivative name="d">$f</derivative>
        <function name="g" variable="t">t^2</function>
        <setup><span name="a">$f.variables</span><span name="b">$d.variables</span><span name="c">$g.variables</span></setup>
        <p name="p">$f.variables|$d.variables|$g.variables|$f.variables[2]</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&doc, "p"), "x, y, z|x, y, z|t|y");
    let entries = |name: &str| {
        let span = doc.resolve_path(name).unwrap();
        let held: Vec<_> = doc
            .children(span)
            .filter_map(|c| match c {
                cells_core::Child::Component(k) => Some(k),
                _ => None,
            })
            .collect();
        assert_eq!(held.len(), 1, "{name}");
        doc.children(held[0])
            .filter(|c| matches!(c, cells_core::Child::Component(_)))
            .count()
    };
    assert_eq!([entries("a"), entries("b"), entries("c")], [3, 3, 1]);
}

/// A text joins a sequence named whole with `, ` (LISTS-1.1, #5184),
/// whether its count is known from what is written or only from its
/// referent's plan: alone or among other text, a function's `variables`, a
/// math's `entries`, an ODE system's `variables`. A math's entries that
/// only the run counts (from an input) are refused, not a blank.
#[test]
fn a_text_joins_a_sequence_named_whole() {
    let doc = load(
        r#"<function name="f" variables="x y">x+y</function><math name="m">(1,2)</math>
        <odeSystem name="o" variables="u v"><rightHandSide>v</rightHandSide><rightHandSide>u</rightHandSide></odeSystem>
        <text name="a">$f.variables</text><text name="b">vars $f.variables</text>
        <text name="c">$m.entries</text><text name="d">$o.variables</text>"#,
    )
    .unwrap();
    let shown: Vec<_> = ["a", "b", "c", "d"].map(|n| common::text(&doc, n)).into();
    assert_eq!(shown, ["x, y", "vars x, y", "1, 2", "u, v"]);
    assert!(
        doc.diagnostics()
            .iter()
            .all(|d| format!("{:?}", d.kind) != "Error")
    );
    let doc = load(
        r#"<mathInput name="mi" prefill="(1,2,3)"/><math name="m">$mi</math><text name="t">$m.entries</text>"#,
    )
    .unwrap();
    assert!(
        doc.diagnostics()
            .iter()
            .any(|d| d.message.contains("known only as the document runs"))
    );
}
