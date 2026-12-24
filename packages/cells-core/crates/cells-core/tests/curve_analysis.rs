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
fn a_curves_kind_and_control_directions_are_the_current_cores_words() {
    let d = load(
        r#"<graph><curve name="c" through="(1,2) (3,4) (5,1)"><bezierControls><controlVectors>(1,1)</controlVectors><controlVectors direction="next">(1,0)</controlVectors></bezierControls></curve>
           <curve name="f"><function>x^2</function></curve><curve name="g">(t, t^2)</curve></graph>
           <p name="p">[$c.vectorControlDirections] [$c.vectorControlDirections[2]] $c.curveType $f.curveType $g.curveType</p>
           <text name="t">$c.vectorControlDirections[1]</text>"#,
    )
    .unwrap();
    assert_eq!(
        common::text(&d, "p"),
        "[symmetric, next, none] [next] bezier function parameterization"
    );
    assert_eq!(common::text(&d, "t"), "symmetric");
}
