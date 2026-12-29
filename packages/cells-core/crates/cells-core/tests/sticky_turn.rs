//! A rigid or similar shape of a `<stickyGroup>` turned by one vertex: it
//! snaps onto the direction of an edge near one of its own, else onto an
//! axis's, when less than `angleThreshold` off (#2866). Every expected shape
//! is the current core's for the same drag.

mod common;

use cells_core::Request;
use cells_core::fmath;
use cells_core::testing::test_utils::load;
use common::cells;

const FAR: &str = r#"<polygon vertices="(50,50) (60,50) (50,60)"/>"#;
const NEAR: &str = r#"<lineSegment endpoints="(-4,-6) (4,-2)"/>"#;

/// The square's vertices after its vertex `k` is dragged to `to`.
fn dragged(group: &str, square: &str, other: &str, k: usize, to: [f64; 2]) -> Vec<f64> {
    let mut doc = load(&format!(
        r#"<graph><stickyGroup name="s" {group}><polygon name="pg" vertices="(-2,-2) (2,-2) (2,2) (-2,2)" {square}/>{other}</stickyGroup></graph>"#
    ))
    .unwrap();
    let at = cells(&doc, "pg", "vertices");
    let ask = |i: usize| Request {
        cell: at[2 * (k - 1) + i],
        value: to[i],
    };
    doc.request(&[ask(0), ask(1)]);
    at.iter().map(|&c| doc.cells[c.index()]).collect()
}

/// `(x, y)` turned by `a` about `c`, `by` times as far from it.
fn turned([x, y]: [f64; 2], a: f64, by: f64, c: [f64; 2]) -> [f64; 2] {
    let (dx, dy) = (x - c[0], y - c[1]);
    [
        c[0] + by * (dx * fmath::cos(a) - dy * fmath::sin(a)),
        c[1] + by * (dx * fmath::sin(a) + dy * fmath::cos(a)),
    ]
}

#[test]
fn a_shape_turned_near_a_direction_takes_it() {
    let square = [-2.0, -2.0, 2.0, -2.0, 2.0, 2.0, -2.0, 2.0];
    let o = [0.0, 0.0];
    let v = [-2.0, -2.0];
    for (group, shape, other, k, to, expect) in [
        // Onto an axis, within the default 0.03π and not past it.
        ("", "rigid", FAR, 1, turned(v, 0.05, 1.0, o), square),
        (
            "",
            "rigid",
            FAR,
            1,
            turned(v, 0.2, 1.0, o),
            [
                -1.56279, -2.35747, 2.35747, -1.56279, 1.56279, 2.35747, -2.35747, 1.56279,
            ],
        ),
        (
            r#"angleThreshold="0.3""#,
            "rigid",
            FAR,
            1,
            turned(v, 0.2, 1.0, o),
            square,
        ),
        (
            r#"angleThreshold="0.02""#,
            "rigid",
            FAR,
            1,
            turned(v, 0.05, 1.0, o),
            [
                -1.89754, -2.09746, 2.09746, -1.89754, 1.89754, 2.09746, -2.09746, 1.89754,
            ],
        ),
        // Onto the direction of the edge near it.
        (
            "",
            "rigid",
            NEAR,
            1,
            turned(v, 0.5, 1.0, o),
            [
                -0.89443, -2.68328, 2.68328, -0.89443, 0.89443, 2.68328, -2.68328, 0.89443,
            ],
        ),
        (
            "",
            "rigid",
            NEAR,
            1,
            turned(v, 0.3, 1.0, o),
            [
                -1.31963, -2.50171, 2.50171, -1.31963, 1.31963, 2.50171, -2.50171, 1.31963,
            ],
        ),
        // Scaled as well as turned.
        (
            "",
            "preserveSimilarity",
            FAR,
            3,
            turned([2.0, 2.0], 1.53, 1.5, o),
            [3.0, -3.0, 3.0, 3.0, -3.0, 3.0, -3.0, -3.0],
        ),
        // About a point, and about a vertex.
        (
            "",
            r#"rigid rotateAround="point" rotationCenter="(1,0)""#,
            FAR,
            1,
            turned(v, 0.05, 1.0, [1.0, 0.0]),
            square,
        ),
        (
            "",
            r#"rigid rotateAround="vertex" rotationVertex="3""#,
            FAR,
            1,
            turned(v, 0.05, 1.0, [2.0, 2.0]),
            square,
        ),
    ] {
        let got = dragged(group, shape, other, k, to);
        assert!(
            got.len() == 8 && got.iter().zip(expect).all(|(a, b)| (a - b).abs() < 2e-5),
            "{group} {shape} to {to:?}: {got:?}"
        );
    }
}

/// Its threshold is a value like any other: a reference may give it.
#[test]
fn an_angle_threshold_follows_a_reference() {
    let to = turned([-2.0, -2.0], 0.2, 1.0, [0.0, 0.0]);
    let got = dragged(r#"angleThreshold="$n""#, "rigid", FAR, 1, to);
    // `$n` names nothing: no threshold, no snap.
    assert!((got[0] + 1.56279).abs() < 2e-5, "{got:?}");
    let mut doc = load(&format!(
        r#"<number name="n">0.3</number><graph><stickyGroup name="s" angleThreshold="$n"><polygon name="pg" vertices="(-2,-2) (2,-2) (2,2) (-2,2)" rigid/>{FAR}</stickyGroup></graph>"#
    ))
    .unwrap();
    let at = cells(&doc, "pg", "vertices");
    doc.request(&[
        Request {
            cell: at[0],
            value: to[0],
        },
        Request {
            cell: at[1],
            value: to[1],
        },
    ]);
    assert!((doc.cells[at[0].index()] + 2.0).abs() < 1e-9);
}
