//! A curve through points whose count a value gives (curve.through,
//! #5262): a repeat's, a list's, a collect's, another shape's, alone or
//! after points written before them.

mod common;

use cells_core::Document;
use cells_core::program::SAMPLES;
use cells_core::testing::test_utils::load;
use common::{close, move_points, set, text, v};

const REPEAT: &str = r#"<mathInput name="n" prefill="3"/><repeatForSequence name="r" from="0" length="$n" valueName="x"><point name="P">($x,2$x)</point></repeatForSequence>"#;

fn doc(rest: &str) -> Document {
    load(&format!("{REPEAT}{rest}")).unwrap()
}

fn count(doc: &mut Document, n: f64) {
    set(doc, "n", "value", n);
}

/// The curve as a renderer draws it: its x-coordinates and its y.
fn drawn(doc: &Document, name: &str) -> [Vec<f64>; 2] {
    ["samplesX", "samples"].map(|prop| {
        let at = doc.cell(name, prop).unwrap().index();
        doc.cells[at..at + SAMPLES].to_vec()
    })
}

/// Where the curve is drawn from and to.
fn ends(doc: &Document, name: &str) -> [[f64; 2]; 2] {
    let [xs, ys] = drawn(doc, name);
    [0, SAMPLES - 1].map(|k| [xs[k], ys[k]])
}

#[test]
fn it_goes_through_as_many_as_there_are() {
    let mut d =
        doc(r#"<graph><curve name="c" through="$r"/></graph><p name="t">$c.throughPoints</p>"#);
    assert_eq!(text(&d, "t"), "(0, 0), (1, 2), (2, 4)");
    assert_eq!(ends(&d, "c"), [[0.0, 0.0], [2.0, 4.0]]);
    // Past as many as it was compiled to read, and back.
    for n in [5.0, 2.0, 20.0, 1.0, 4.0] {
        count(&mut d, n);
        let points: Vec<_> = (0..n as u32).map(|k| format!("({k}, {})", 2 * k)).collect();
        assert_eq!(text(&d, "t"), points.join(", "));
        assert_eq!(v(&d, "c", "parMax"), n - 1.0);
        assert_eq!(ends(&d, "c"), [[0.0, 0.0], [n - 1.0, 2.0 * (n - 1.0)]]);
    }
    count(&mut d, 0.0);
    assert_eq!(text(&d, "t"), "");
    assert!(ends(&d, "c").concat().iter().all(|x| x.is_nan()));
}

#[test]
fn it_is_the_curve_through_as_many_written() {
    let read = "$c.throughPoints | $c.parMax | $c.xCriticalPoints | $c.controlVectors | $c.vectorControlDirections | $c.extrapolateForwardMode | $c.curveType";
    let mut live = load(&format!(
        r#"<mathInput name="n" prefill="2"/><repeatForSequence name="r" from="0" length="$n" valueName="x"><point>($x,$x^2)</point></repeatForSequence><graph><curve name="c" through="(5,5) $r" extrapolateForward/></graph><p name="t">{read}</p>"#
    ))
    .unwrap();
    for (n, points) in [
        (2.0, "(5,5) (0,0) (1,1)"),
        (4.0, "(5,5) (0,0) (1,1) (2,4) (3,9)"),
    ] {
        count(&mut live, n);
        let written = load(&format!(
            r#"<graph><curve name="c" through="{points}" extrapolateForward/></graph><p name="t">{read}</p>"#
        ))
        .unwrap();
        assert_eq!(text(&live, "t"), text(&written, "t"));
        let (a, b) = (drawn(&live, "c").concat(), drawn(&written, "c").concat());
        for (a, b) in a.into_iter().zip(b) {
            assert!(close(a, b), "{a} {b}");
        }
    }
}

#[test]
fn a_list_a_collect_and_a_shape_of_them_give_theirs() {
    for (made, through) in [
        (r#"<list type="point" name="l">$r</list>"#, "$l"),
        (
            r#"<collect name="l" componentType="point" from="$r"/>"#,
            "$l",
        ),
        (
            r#"<graph><polygon name="l" vertices="$r"/></graph>"#,
            "$l.vertices",
        ),
        (
            r#"<graph><curve name="l" through="$r"/></graph>"#,
            "$l.throughPoints",
        ),
    ] {
        let mut d = doc(&format!(
            r#"{made}<graph><curve name="c" through="{through}"/></graph><p name="t">$c.throughPoints</p>"#
        ));
        assert_eq!(text(&d, "t"), "(0, 0), (1, 2), (2, 4)", "{through}");
        count(&mut d, 2.0);
        assert_eq!(text(&d, "t"), "(0, 0), (1, 2)", "{through}");
    }
}

#[test]
fn what_extends_it_and_what_reads_it_follow() {
    let mut d = doc(
        r#"<graph name="g"><curve name="c" through="$r"/><point name="Q" x="1" y="1"><constrainTo>$c</constrainTo></point></graph><graph extend="$g" name="h"/><graph><curve name="d" extend="$c"/></graph><p name="t">$d.throughPoints; $h.c.throughPoints</p>"#,
    );
    assert_eq!(
        text(&d, "t"),
        "(0, 0), (1, 2), (2, 4); (0, 0), (1, 2), (2, 4)"
    );
    // The nearest point of the curve, not the nearest it goes through.
    assert!(close(v(&d, "Q", "x"), 0.6) && close(v(&d, "Q", "y"), 1.2));
    count(&mut d, 2.0);
    assert_eq!(text(&d, "t"), "(0, 0), (1, 2); (0, 0), (1, 2)");
}

#[test]
fn a_through_point_dragged_is_the_repeats() {
    let mut d = load(
        r#"<mathInput name="n" prefill="3"/><repeatForSequence name="r" from="1" length="$n"><point name="P">(4,5)</point></repeatForSequence><graph><curve name="c" through="$r"/></graph><p name="t">$c.throughPoints $r[2].P</p>"#,
    )
    .unwrap();
    move_points(&mut d, "c", &[("throughX2", "throughY2")], &[(7.0, 8.0)]);
    assert_eq!(text(&d, "t"), "(4, 5), (7, 8), (4, 5) (7, 8)");
}

#[test]
fn points_after_them_follow_the_last() {
    let mut d = doc(
        r#"<graph><curve name="c" through="(5,5) $r (6,6)"/></graph><p name="t">$c.throughPoints</p>"#,
    );
    assert_eq!(text(&d, "t"), "(5, 5), (0, 0), (1, 2), (2, 4), (6, 6)");
    count(&mut d, 2.0);
    assert_eq!(text(&d, "t"), "(5, 5), (0, 0), (1, 2), (6, 6)");
    move_points(&mut d, "c", &[("throughX4", "throughY4")], &[(7.0, 8.0)]);
    assert_eq!(text(&d, "t"), "(5, 5), (0, 0), (1, 2), (7, 8)");
}

/// Of several points an iteration, a step curve's, through each of them in
/// turn (#4852).
#[test]
fn a_repeat_of_two_points_an_iteration_gives_both() {
    let mut d = load(
        r#"<mathInput name="n" prefill="2"/><graph><repeatForSequence name="r" length="$n" valueName="x"><point>($x,0)</point><point>($x,$x)</point></repeatForSequence>
        <curve name="c" through="$r"/><curve name="e" through="(0,5) $r"/></graph><p name="t">$c.throughPoints | $e.throughPoints</p>"#,
    )
    .unwrap();
    let wanted = |n: u32| {
        let points: Vec<_> = (1..=n).map(|k| format!("({k}, 0), ({k}, {k})")).collect();
        let points = points.join(", ");
        format!("{points} | (0, 5), {points}")
    };
    assert_eq!(text(&d, "t"), wanted(2));
    assert_eq!(ends(&d, "c"), [[1.0, 0.0], [2.0, 2.0]]);
    for n in [1, 3, 9] {
        count(&mut d, f64::from(n));
        assert_eq!(text(&d, "t"), wanted(n));
        assert_eq!(ends(&d, "c"), [[1.0, 0.0], [f64::from(n); 2]]);
    }
}
