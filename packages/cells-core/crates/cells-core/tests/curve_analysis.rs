//! A `<curve>`'s analysis (ADR 0127): a Bézier spline's x- and y-critical
//! points and its curvature change points, as the current core finds them
//! (its values, from its `curve.bezier` cases' curve), and none for a
//! function's graph.

mod common;
use cells_core::Document;
use cells_core::testing::test_utils::load;

/// The points `name.prop` holds, as the engine prints them, rounded.
fn points(doc: &Document, name: &str, prop: &str) -> Vec<(f64, f64)> {
    let s = doc.math_text(doc.cell(name, prop).unwrap());
    let nums: Vec<f64> = s
        .split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-' || c == 'e'))
        .filter(|t| !t.is_empty())
        .map(|t| t.parse().unwrap_or_else(|_| panic!("{t} in {s}")))
        .collect();
    nums.chunks(2).map(|p| (p[0], p[1])).collect()
}

fn close(got: &[(f64, f64)], want: &[(f64, f64)]) {
    assert_eq!(got.len(), want.len(), "{got:?} is not {want:?}");
    for (g, w) in got.iter().zip(want) {
        assert!(
            (g.0 - w.0).abs() < 1e-9 && (g.1 - w.1).abs() < 1e-9,
            "{got:?} is not {want:?}"
        );
    }
}

fn doc(controls: &str, extra: &str) -> Document {
    let controls = if controls.is_empty() {
        String::new()
    } else {
        format!("<bezierControls>{controls}</bezierControls>")
    };
    load(&format!(
        r#"<graph><curve name="c" {extra} through="(-2,6) (0,0) (1,1) (-6,3)">{controls}</curve></graph>
           <p name="p">$c.numXCriticalPoints $c.numYCriticalPoints $c.numCurvatureChangePoints</p>
           <p name="q">$c.xCriticalPoints $c.yCriticalPoints $c.curvatureChangePoints</p>"#
    ))
    .unwrap()
}

#[test]
fn a_splines_critical_and_curvature_change_points_are_the_current_cores() {
    type Case<'a> = (&'a str, &'a str, [&'a [(f64, f64)]; 3]);
    let cases: [Case; 3] = [
        (
            "(3,1) (0,2) (7,3) (3,3)",
            "",
            [
                &[
                    (-2.9585798816568047, 5.025034137460173),
                    (0.0, 0.0),
                    (3.871455576559546, 1.7174323991123537),
                ],
                &[
                    (0.453365608035119, -0.41741707440518916),
                    (3.623980209184502, 1.8568634411871954),
                    (-1.6939730586112818, 0.31450034384189485),
                    (-4.942390577752355, 3.6854996561581035),
                ],
                &[
                    (-1.5491138380913096, 2.665180116482612),
                    (-4.223520250469115, 2.630159655604967),
                ],
            ],
        ),
        (
            "",
            "",
            [
                &[(1.0094921661847929, 0.9219607485767429)],
                &[(0.0709613646666073, -0.007869851160302107)],
                &[
                    (-1.3835729856621315, 3.9418453278411376),
                    (-3.5979010711543706, 2.3847782704344764),
                ],
            ],
        ),
        (
            "",
            r#"splineForm="uniform""#,
            [
                &[(1.6414929560653018, 0.20805699644824116)],
                &[(0.8190165741971964, -0.5248295871742034)],
                &[
                    (-1.082054399518701, 2.948721066185368),
                    (-2.4525679993983767, 2.082054399518701),
                ],
            ],
        ),
    ];
    for (controls, extra, [x, y, c]) in cases {
        let d = doc(controls, extra);
        close(&points(&d, "c", "xCriticalPoints"), x);
        close(&points(&d, "c", "yCriticalPoints"), y);
        close(&points(&d, "c", "curvatureChangePoints"), c);
        assert_eq!(
            common::text(&d, "p"),
            format!("{} {} {}", x.len(), y.len(), c.len())
        );
    }
}

#[test]
fn a_functions_graph_has_no_critical_points() {
    let d = load(
        r#"<graph><curve name="c"><function>x^2</function></curve></graph>
           <p name="p">$c.numXCriticalPoints $c.numCurvatureChangePoints</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&d, "p"), "0 0");
    assert!(points(&d, "c", "xCriticalPoints").is_empty());
}

#[test]
fn a_curve_is_not_extrapolated_and_hides_no_controls() {
    let d = load(
        r#"<graph><curve name="c" through="(1,2) (3,4) (5,1)"/></graph>
           <p name="p">[$c.extrapolateBackwardMode][$c.extrapolateForwardMode]</p>
           <p name="h">$c.hiddenControls</p>
           <p name="h2">$c.hiddenControls[2]</p>"#,
    )
    .unwrap();
    assert_eq!(common::text(&d, "p"), "[][]");
    assert_eq!(common::text(&d, "h"), "false, false, false");
    assert_eq!(common::text(&d, "h2"), "false");
}

#[test]
fn hide_on_control_vectors_hides_their_points_controls() {
    let mut d = load(
        r#"<booleanInput name="b" prefill="true"/>
           <graph>
             <curve name="c" through="(1,2) (3,4) (5,1)"><bezierControls>
               <controlVectors hide>(3,-3)</controlVectors>
               <controlVectors>(3,3)</controlVectors>
               <controlVectors hide="$b" direction="both">(1,1) (2,1)</controlVectors>
             </bezierControls></curve>
             <curve name="again" through="(1,2) (3,4)"><bezierControls>
               <controlVectors pointNumber="2" hide>(3,-3)</controlVectors>
               <controlVectors pointNumber="2">(3,3)</controlVectors>
             </bezierControls></curve>
             <curve name="whole" through="(1,2) (3,4)"><bezierControls hide>
               <controlVectors>(3,-3)</controlVectors>
             </bezierControls></curve>
           </graph>
           <p name="p">$c.hiddenControls; $again.hiddenControls; $whole.hiddenControls</p>"#,
    )
    .unwrap();
    assert_eq!(
        common::text(&d, "p"),
        "true, false, true; false, false; false, false"
    );
    common::set(&mut d, "b", "value", 0.0);
    assert_eq!(
        common::text(&d, "p"),
        "true, false, false; false, false; false, false"
    );
}

#[test]
fn a_curves_kind_is_the_current_cores_word() {
    let d = load(
        r#"<graph><curve name="c" through="(1,2) (3,4) (5,1)"/>
           <curve name="f"><function>x^2</function></curve><curve name="g">(t, t^2)</curve></graph>
           <p name="p">$c.curveType $f.curveType $g.curveType</p>
           <text name="t">$c.curveType</text>"#,
    )
    .unwrap();
    assert_eq!(common::text(&d, "p"), "bezier function parameterization");
    assert_eq!(common::text(&d, "t"), "bezier");
}

/// A function's graph's parameter range, as the current core's
/// (CORE-REQUESTS row 189): written first, else the domain cut to the
/// graph's range widened by a tenth at each end.
#[test]
fn a_function_graphs_parameter_range_is_the_domain_cut_to_the_graphs() {
    let inf = f64::INFINITY;
    for (src, want) in [
        (
            r#"<graph><curve name="c" parMin="-1" parMax="1"><function>x^2</function></curve></graph>"#,
            (-1.0, 1.0),
        ),
        (
            r#"<graph><curve name="c"><function domain="(0,3)">x^2</function></curve></graph>"#,
            (0.0, 3.0),
        ),
        (
            r#"<graph><curve name="c"><function>x^2</function></curve></graph>"#,
            (-10.0, 10.0),
        ),
        (
            r#"<graph xmin="-2" xmax="8"><curve name="c"><function domain="(-5,30)">x^2</function></curve></graph>"#,
            (-2.0, 8.0),
        ),
        (
            r#"<graph ymin="-4" ymax="6"><curve name="c" flipFunction><function>x^2</function></curve></graph>"#,
            (-4.0, 6.0),
        ),
        (
            r#"<curve name="c"><function domain="(0,3)">x^2</function></curve>"#,
            (0.0, 3.0),
        ),
        (
            r#"<curve name="c"><function>x^2</function></curve>"#,
            (-inf, inf),
        ),
    ] {
        // Read, so computed where nothing draws it.
        let d = load(&format!(r#"{src}<p>$c.parMin $c.parMax</p>"#)).unwrap();
        let got = (common::v(&d, "c", "parMin"), common::v(&d, "c", "parMax"));
        assert_eq!(got, want, "{src}");
    }
}

/// An equilibrium curve is a curve (the current core's `EquilibriumCurve`
/// extends `Curve`): its analysis, extrapolate modes and hidden controls
/// are a curve's through the same points.
#[test]
fn an_equilibrium_curves_analysis_is_a_curves() {
    let props = [
        "xCriticalPoints",
        "numXCriticalPoints",
        "yCriticalPoints",
        "numYCriticalPoints",
        "curvatureChangePoints",
        "numCurvatureChangePoints",
        "extrapolateBackwardMode",
        "extrapolateForwardMode",
        "hiddenControls",
    ];
    let read = |name: &str| -> String {
        props
            .iter()
            .map(|p| format!("[${name}.{p}]"))
            .collect::<Vec<_>>()
            .join(" ")
    };
    let d = load(&format!(
        r#"<graph><curve name="c" through="(-2,6) (0,0) (1,1) (-6,3)"/>
           <equilibriumCurve name="e" through="(-2,6) (0,0) (1,1) (-6,3)"/></graph>
           <p name="pc">{}</p><p name="pe">{}</p>"#,
        read("c"),
        read("e")
    ))
    .unwrap();
    let curve = common::text(&d, "pc");
    // Not empty: the curve's own points.
    assert!(curve.contains("[(1.01, 0.922)] [1]"), "{curve}");
    assert_eq!(common::text(&d, "pe"), curve);
    close_points(&d);
}

fn close_points(d: &Document) {
    for prop in [
        "xCriticalPoints",
        "yCriticalPoints",
        "curvatureChangePoints",
    ] {
        close(&points(d, "e", prop), &points(d, "c", prop));
    }
}

/// A written `parMin` or `parMax` is where a function's graph is drawn from
/// or to, but never past the function's domain (curve.function-domain,
/// #4778).
#[test]
fn a_function_graph_is_drawn_over_its_written_parameter_range() {
    for (src, want) in [
        (
            r#"<curve name="c" parMin="-1" parMax="3"><function>x^2</function></curve>"#,
            (-1.0, 3.0),
        ),
        (
            // To the graph's edge and a tenth of its width past it
            // (CORE-REQUESTS row 29).
            r#"<curve name="c" parMin="2"><function>x^2</function></curve>"#,
            (2.0, 12.0),
        ),
        (
            r#"<curve name="c" parMin="-10" parMax="$b"><function domain="(-1,5)">x^2</function></curve>"#,
            (-1.0, 4.0),
        ),
        (
            r#"<curve name="c" parMax="7"><function domain="(-1,5)">x^2</function></curve>"#,
            (-1.0, 5.0),
        ),
        (
            r#"<curve name="c" flipFunction parMin="-8" parMax="8"><function domain="(-1,1)">x^2</function></curve>"#,
            (-1.0, 1.0),
        ),
        (
            r#"<curve name="c" flipFunction parMax="1"><function>x^2</function></curve>"#,
            (-12.0, 1.0),
        ),
    ] {
        let d = load(&format!(
            r#"<number name="b">4</number><graph>{src}</graph>"#
        ))
        .unwrap();
        let got = (common::v(&d, "c", "xmin"), common::v(&d, "c", "xmax"));
        assert_eq!(got, want, "{src}");
        // Each sample has its value, but for one at an open end of the
        // domain, which is where a range past it is cut.
        let i = d.cell("c", "samples").unwrap().index();
        let samples = &d.cells[i..i + cells_core::program::SAMPLES];
        let inner = &samples[1..samples.len() - 1];
        assert!(inner.iter().all(|v| v.is_finite()), "{src} {samples:?}");
    }
}
