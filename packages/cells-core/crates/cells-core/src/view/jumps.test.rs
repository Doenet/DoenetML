//! Where a curve breaks (function.jumps, #5921).

use super::*;
use crate::fmath;
use crate::program::{SAMPLES, sample_at};

/// The breaks of `f` over `[lo, hi]` in a graph `height` tall, with how
/// often it was evaluated past its samples.
fn of(f: impl Fn(f64) -> f64, [lo, hi]: [f64; 2], height: f64) -> (Vec<Break>, usize) {
    let xs: Vec<f64> = (0..SAMPLES).map(|i| sample_at(lo, hi, i)).collect();
    let ys: Vec<f64> = xs.iter().map(|&x| f(x)).collect();
    let mut more = 0;
    let found = breaks(&xs, &ys, height, |at| {
        more += at.len();
        at.iter().map(|&x| f(x)).collect()
    });
    (found, more)
}

fn near(p: Option<[f64; 2]>, at: [f64; 2]) -> bool {
    p.is_some_and(|p| (p[0] - at[0]).abs() < 1e-9 && (p[1] - at[1]).abs() < 1e-6)
}

#[test]
fn a_jump_is_found_with_the_value_on_each_side() {
    let (found, _) = of(|x| (x / 2.0).floor(), [0.0, 9.0], 8.0);
    assert_eq!(found.len(), 4, "{found:?}");
    for (k, b) in found.iter().enumerate() {
        let (x, y) = (2.0 * (k + 1) as f64, k as f64);
        assert!(near(b.ends[0], [x, y]), "{b:?}");
        assert!(near(b.ends[1], [x, y + 1.0]), "{b:?}");
    }
    // In a curve that slopes, up to one side only.
    let (found, _) = of(|x| if x < 1.01 { x * x } else { 5.0 - x }, [0.0, 3.0], 8.0);
    assert_eq!(found.len(), 1);
    assert!(near(found[0].ends[0], [1.01, 1.0201]));
    assert!(near(found[0].ends[1], [1.01, 3.99]));
}

#[test]
fn a_smooth_curve_has_no_break_however_steep() {
    for f in [
        |x: f64| x * x,
        |x: f64| fmath::sin(3.0 * x),
        |x: f64| fmath::atan(1e5 * (x - 0.333)),
        |x: f64| fmath::cbrt(x - 0.333),
        |x: f64| (x - 0.333).abs(),
        |x: f64| fmath::exp(x),
    ] {
        let (found, _) = of(f, [-10.0, 10.0], 20.0);
        assert_eq!(found, []);
    }
    // A plain one is not evaluated again at all.
    assert_eq!(of(|x| x * x, [-10.0, 10.0], 20.0).1, 0);
}

#[test]
fn the_end_of_a_domain_is_found() {
    let piece = |x: f64| match x {
        _ if (0.0..=3.0).contains(&x) => 2.0,
        _ if (4.0..=8.0).contains(&x) => 5.0,
        _ => f64::NAN,
    };
    let (found, _) = of(piece, [-1.0, 10.0], 8.0);
    assert_eq!(found.len(), 4, "{found:?}");
    assert!(near(found[0].ends[1], [0.0, 2.0]));
    assert!(near(found[1].ends[0], [3.0, 2.0]));
    assert!(near(found[2].ends[1], [4.0, 5.0]));
    assert!(near(found[3].ends[0], [8.0, 5.0]));
    let (found, _) = of(f64::sqrt, [-1.0, 10.0], 8.0);
    assert!(near(found[0].ends[1], [0.0, 0.0]), "{found:?}");
    // Two pieces that end and begin between the same two samples.
    let close = |x: f64| match x {
        _ if x <= 3.01 => 2.0,
        _ if x >= 3.02 => 5.0,
        _ => f64::NAN,
    };
    let (found, _) = of(close, [-1.0, 10.0], 8.0);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(near(found[0].ends[0], [3.01, 2.0]));
    assert!(near(found[0].ends[1], [3.02, 5.0]));
}

/// The curve runs off the graph there: it has no end to draw a line to.
#[test]
fn a_pole_has_no_ends() {
    for f in [|x: f64| 1.0 / (x - 0.333), |x: f64| fmath::ln(x - 0.333)] {
        let (found, _) = of(f, [-10.0, 10.0], 20.0);
        assert!(found.iter().all(|b| b.ends == [None, None]), "{found:?}");
    }
}
