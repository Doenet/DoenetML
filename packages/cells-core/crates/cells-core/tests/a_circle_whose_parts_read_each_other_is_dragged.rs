//! A whole circle whose through point reads its center or radius, or the
//! other way round, moves by its center, the center's write first where the
//! two disagree (INTERACTION-2.4, NAMES-1.7, #5774). Each stayed where it was.

use cells_core::testing::test_utils::load;
mod common;
use common::{move_points, v};

#[test]
fn it_takes_the_centers_write_first() {
    for (circle, at, radius) in [
        (r#"radius="2" through="(1,2$c.radius)""#, [3.0, 3.5], 3.5),
        (r#"through="(1,2$c.radius)""#, [3.0, 3.0], 3.0),
        (
            r#"radius="$c.throughPoints[1].y/2" through="(1,4)""#,
            [3.0, 3.5],
            3.5,
        ),
        (
            r#"center="($c.throughPoints[1].x,$c.throughPoints[1].y/2)" through="(1,4)""#,
            [3.0, 5.0],
            5.0,
        ),
        (
            r#"center="(1,2)" through="($c.center.x,2$c.center.y)""#,
            [3.0, 5.0],
            5.0,
        ),
    ] {
        let source = format!(r#"<graph><circle name="c" {circle}/></graph>"#);
        let mut doc = load(&source).unwrap();
        move_points(&mut doc, "c", &[("cx", "cy")], &[(3.0, 5.0)]);
        let now = ["cx", "cy", "radius"].map(|p| v(&doc, "c", p));
        assert_eq!(now, [at[0], at[1], radius], "{circle}");
    }
}

/// One whose points' coordinates all read one value takes the first
/// (INTERACTION-2.4).
#[test]
fn a_through_point_whose_coordinates_read_one_value_takes_the_first() {
    for (circle, x) in [
        (r#"through="($x,$x+1)""#, 3.0),
        (r#"radius="2" through="($x,$x+1)""#, 3.0),
        (r#"radius="2" through="($x,$x+1) ($x+1,$x)""#, 1.1771),
    ] {
        let source =
            format!(r#"<math name="x">1</math><graph><circle name="c" {circle}/></graph>"#);
        let mut doc = load(&source).unwrap();
        move_points(&mut doc, "c", &[("cx", "cy")], &[(3.0, 10.0)]);
        let now = v(&doc, "x", "value");
        assert!((now - x).abs() < 1e-4, "{circle}: {now}");
    }
}

/// On one point with a coordinate or a radius that is a symbol, its center
/// is math (ADR 0139).
#[test]
fn one_on_a_point_with_a_symbol_keeps_its_center() {
    for (circle, center) in [
        (r#"radius="b" through="(c,1)""#, "(c, -b + 1)"),
        (r#"through="(c,1)""#, "(c, 0)"),
        (r#"radius="2" through="(c,sqrt(2))""#, "(c, -0.586)"),
    ] {
        let doc = load(&format!(
            r#"<graph><circle name="c" {circle}/></graph><p name="p">$c.center</p>"#
        ))
        .unwrap();
        assert_eq!(common::text(&doc, "p"), center, "{circle}");
    }
}
