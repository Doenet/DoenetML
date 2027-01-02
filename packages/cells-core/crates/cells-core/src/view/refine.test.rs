//! More points of a curve where it turns.

use super::*;
use crate::program::{SAMPLES, sample_at};

const SEEN: Seen = [[-10.0, 10.0], [-10.0, 10.0]];

fn of(f: impl Fn(f64) -> [f64; 2], [lo, hi]: [f64; 2], seen: Seen) -> Option<Vec<Node>> {
    let nodes = (0..SAMPLES)
        .map(|i| sample_at(lo, hi, i))
        .map(|t| Node {
            t,
            at: f(t),
            done: false,
        })
        .collect();
    refined(nodes, seen, |at| at.iter().map(|&t| f(t)).collect())
}

#[test]
fn a_curve_that_is_smooth_already_keeps_its_samples() {
    for f in [
        |x: f64| x * x,
        |x: f64| fmath::sin(x),
        |x: f64| 3.0 * x - 1.0,
        // All of it past the graph's top or bottom but for a steep line.
        |x: f64| x * x * x,
        |_: f64| f64::NAN,
    ] {
        assert_eq!(of(|x| [x, f(x)], [-10.0, 10.0], SEEN), None);
    }
}

#[test]
fn a_wave_is_drawn_to_its_peaks() {
    let seen = [[-100.0, 100.0], [-10.0, 10.0]];
    let wave = |x: f64| [x, 5.0 * fmath::sin(x)];
    let nodes = of(wave, [-100.0, 100.0], seen).unwrap();
    assert!(nodes.len() <= MOST);
    assert!(nodes.windows(2).all(|n| n[0].t < n[1].t));
    for k in -31..31 {
        let peak = (f64::from(k) + 0.5) * std::f64::consts::PI;
        let near = nodes
            .iter()
            .filter(|n| (n.t - peak).abs() < 1.0)
            .map(|n| n.at[1].abs())
            .fold(0.0, f64::max);
        assert!(near > 4.98, "{near} at {peak}");
    }
}

#[test]
fn a_curve_that_goes_round_often_is_round() {
    let circle = |t: f64| [5.0 * fmath::cos(t), 5.0 * fmath::sin(t)];
    let nodes = of(circle, [0.0, 100.0], SEEN).unwrap();
    for n in nodes.windows(2) {
        let middle = [0, 1].map(|k| (n[0].at[k] + n[1].at[k]) / 2.0);
        assert!(fmath::hypot(middle[0], middle[1]) > 4.97, "{n:?}");
    }
}

#[test]
fn no_step_that_is_done_is_halved_and_a_gap_stays() {
    let f = |x: f64| {
        [
            x,
            if x.abs() < 1.0 {
                f64::NAN
            } else {
                9.0 * fmath::sin(9.0 * x)
            },
        ]
    };
    let nodes: Vec<Node> = (0..SAMPLES)
        .map(|i| sample_at(-10.0, 10.0, i))
        .map(|t| Node {
            t,
            at: f(t),
            done: t > 5.0,
        })
        .collect();
    let more = refined(nodes, SEEN, |at| at.iter().map(|&t| f(t)).collect()).unwrap();
    for n in more.windows(2).filter(|n| n[1].t < 0.0) {
        let [dx, dy] = [0, 1].map(|k| n[1].at[k] - n[0].at[k]);
        let t = (n[0].t + n[1].t) / 2.0;
        let up = (n[0].at[1] + n[1].at[1]) / 2.0 - f(t)[1];
        // How far across the line.
        let off = up.abs() * dx / fmath::hypot(dx, dy);
        assert!(off.is_nan() || off < 0.03, "{off} at {t}");
    }
    assert!(more.iter().filter(|n| n.t > 5.0).count() < SAMPLES / 2);
    assert!(more.iter().any(|n| n.at[1].is_nan()));
}
