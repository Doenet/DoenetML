//! line.drag / circle.drag (#4168): points a reader can drag to where a
//! `<line>` or a `<circle>` isn't made are an info at `through` at load:
//! a line's two points at one place, or both held to a grid; a circle's
//! three in one line. Points only free drags could bring there have none.

use cells_core::DiagnosticKind;
use cells_core::testing::test_utils::load;

const UNMAKES: &str = "cells-reader-unmakes-shape";

fn infos(src: &str) -> usize {
    load(src)
        .unwrap()
        .diagnostics()
        .iter()
        .filter(|d| d.kind == DiagnosticKind::Info && d.code == UNMAKES)
        .count()
}

#[test]
fn a_line_whose_points_a_reader_can_put_at_one_place_has_an_info() {
    let line = |a: &str, b: &str| {
        format!(
            r#"<graph><point name="A">{a}</point><point name="B">{b}</point><line through="$A $B"/></graph>"#
        )
    };
    assert_eq!(infos(&line("(1,2)", "(1,2)")), 1);
    assert_eq!(
        infos(&line("(1,2)<constrainToGrid/>", "(3,4)<constrainToGrid/>")),
        1
    );
    assert_eq!(infos(&line("(1,2)", "(3,4)")), 0);
    assert_eq!(infos(&line("(1,2)<constrainToGrid/>", "(3,4)")), 0);
    // Points no reader moves.
    assert_eq!(
        infos(
            r#"<graph><point name="A" fixed>(1,2)</point><point name="B" fixed>(1,2)</point><line through="$A $B"/></graph>"#
        ),
        0
    );
}

#[test]
fn a_circle_whose_points_are_in_a_line_at_load_has_an_info() {
    let circle = |c: &str| {
        format!(
            r#"<graph><point name="A">(0,0)</point><point name="B">(1,1)</point><point name="C">{c}</point><circle name="c" through="$A $B $C"/></graph><p name="p">$c.area</p>"#
        )
    };
    assert_eq!(infos(&circle("(2,2)")), 1);
    assert_eq!(infos(&circle("(0,2)")), 0);
}

fn count(src: &str, kind: DiagnosticKind, code: &str) -> usize {
    load(src)
        .unwrap()
        .diagnostics()
        .iter()
        .filter(|d| d.kind == kind && d.code == code)
        .count()
}

/// An angle's side and a regular polygon's, whose two points a reader can
/// put at one place, one of them written there (#5455).
#[test]
fn an_angle_or_a_regular_polygon_whose_points_can_meet_has_an_info() {
    for (point, other, says) in [
        ("(1,1)", "(1,1)", 1),
        ("(3,0)<constrainToGrid/>", "(1,1)", 1),
        // Only a free drag brings it there, or nothing does.
        ("(3,0)", "(1,1)", 0),
        ("(3,0)<constrainToGrid/>", "(1.5,1)", 0),
        (r#"(3,0)<constrainToGrid dx="0.5"/>"#, "(1.5,1)", 1),
        (r#"(3,0)<constrainToGrid xOffset="0.5"/>"#, "(1,1)", 0),
    ] {
        for shape in [
            format!(r#"<angle through="$A {other} (7,8)"/>"#),
            format!(r#"<angle through="(7,8) {other} $A"/>"#),
            format!(r#"<regularPolygon vertices="{other} $A"/>"#),
            format!(r#"<line through="{other} $A"/>"#),
        ] {
            let src = format!(r#"<graph><point name="A">{point}</point>{shape}</graph>"#);
            assert_eq!(infos(&src), says, "{src}");
        }
    }
    // A measure written, or a center, needs neither side.
    for shape in [
        r#"<angle degrees="30" through="$A (1,1) (7,8)"/>"#,
        r#"<regularPolygon center="(0,0)" vertices="(1,1) $A"/>"#,
    ] {
        let src = format!(r#"<graph><point name="A">(1,1)</point>{shape}</graph>"#);
        assert_eq!(infos(&src), 0, "{src}");
    }
}

/// Written at one place, they are a warning, and the measures blanks.
#[test]
fn points_written_at_one_place_give_a_blank_and_a_warning() {
    for (shape, props) in [
        (
            r#"<angle name="s" through="(1,1) (1,1) (2,2)"/>"#,
            &["radians", "degrees"][..],
        ),
        (
            r#"<angle name="s" through="(1,-1) (0,0) (0,0)"/>"#,
            &["radians", "degrees"],
        ),
        (
            r#"<regularPolygon name="s" vertices="(1,1) (1,1)"/>"#,
            &["area", "perimeter", "circumradius", "sideLength"],
        ),
    ] {
        let src = format!("<graph>{shape}</graph>");
        let warned = count(&src, DiagnosticKind::Warning, "cells-shape-points-coincide");
        assert_eq!(warned, 1, "{src}");
        let shown: Vec<String> = props.iter().map(|p| format!("$s.{p}")).collect();
        let doc = load(&format!(
            r#"{src}<text name="t">{}</text>"#,
            shown.join(" ")
        ))
        .unwrap();
        for p in props {
            let v = doc.value("s", p).unwrap();
            assert!(cells_core::program::is_missing(v), "{p} of {src}: {v}");
        }
    }
}

/// A coordinate a reader sets, through an input it names or one bound to the
/// value it names, is one info at the attribute (DIAGNOSTICS-2.9, #5180;
/// principles/interaction.md, "a drag of a rigid shape that is refused" and
/// "a point following a math changes dimension with it").
#[test]
fn a_shape_with_a_coordinate_a_reader_enters_has_one_info() {
    let codes = |src: &str| -> Vec<String> {
        load(src)
            .unwrap()
            .diagnostics()
            .iter()
            .filter(|d| d.kind == DiagnosticKind::Info)
            .map(|d| d.code.to_string())
            .collect()
    };
    let shapes = |x: &str| {
        [
            format!(r#"<angle through="({x},1) (0,0) (1,0)"/>"#),
            format!(r#"<polygon vertices="({x},1) (0,0) (1,0)"/>"#),
            format!(r#"<polyline vertices="({x},1) (0,0) (1,0)"/>"#),
            format!(r#"<circle center="({x},1)"/>"#),
            format!(r#"<point>({x},1)</point>"#),
            format!(r#"<point x="{x}"/>"#),
            format!(r#"<point>(<math>{x}</math>,1)</point>"#),
        ]
    };
    for shape in shapes("$x") {
        for by in [
            r#"<mathInput name="x"/>"#,
            r#"<math name="x">3</math><mathInput bindValueTo="$x"/>"#,
        ] {
            let src = format!("<p>{by}</p><graph>{shape}</graph>");
            assert_eq!(codes(&src), ["cells-position-from-input"], "{src}");
        }
        for by in [r#"<math name="x">3</math>"#, r#"<slider name="x"/>"#] {
            let src = format!("<p>{by}</p><graph>{shape}</graph>");
            assert_eq!(codes(&src), [""; 0], "{src}");
        }
    }
}

/// Two lines that never meet at one point leave an `<angle>` blank: a warning
/// at `betweenLines`, an info where a reader can turn one (angle.between-lines,
/// #5472).
#[test]
fn an_angle_between_lines_that_never_meet_says_so() {
    let codes = |lines: &str, attrs: &str| -> Vec<String> {
        let src = format!(r#"<graph>{lines}<angle betweenLines="$l $m"{attrs}/></graph>"#);
        load(&src)
            .unwrap()
            .diagnostics()
            .iter()
            .filter(|d| d.code.starts_with("cells-angle-lines"))
            .map(|d| format!("{:?} {}", d.kind, d.code))
            .collect()
    };
    let l = r#"<line name="l" through="(0,0) (1,1)"/>"#;
    let never = ["Warning cells-angle-lines-never-meet"];
    for m in ["(0,1) (1,2)", "(1,2) (0,1)", "(2,2) (5,5)"] {
        let lines = format!(r#"{l}<line name="m" through="{m}"/>"#);
        assert_eq!(codes(&lines, ""), never, "{m}");
        // The second side is the one `degrees` places.
        assert_eq!(codes(&lines, r#" degrees="30""#), [""; 0], "{m}");
    }
    let meet = format!(r#"{l}<line name="m" through="(0,1) (1,3)"/>"#);
    assert_eq!(codes(&meet, ""), [""; 0]);
    let turned = format!(r#"{l}<point name="A">(1,2)</point><line name="m" through="(0,1) $A"/>"#);
    assert_eq!(codes(&turned, ""), ["Info cells-angle-lines-may-not-meet"]);
}
