//! A drag of a `rigid` or similarity shape ends only in a move its
//! attributes allow (INTERACTION-1.4, #4142), ported from the current
//! core's `_keepSimilar` and `allowedSimilarMove`: where constraints would
//! deform it, it takes the nearest allowed move one of its vertices landed
//! on, if every vertex accepts it, else it stays.

use crate::order::InOrder;
use crate::program::RigidOpts;
use crate::tick::snap::Pt;

const TOL: f64 = 1e-6;

/// A turn and scale `z` (a complex number), then a translation `t`.
fn moved(z: Pt, t: Pt, p: Pt) -> Pt {
    [
        z[0] * p[0] - z[1] * p[1] + t[0],
        z[1] * p[0] + z[0] * p[1] + t[1],
    ]
}

fn minus(a: Pt, b: Pt) -> Pt {
    [a[0] - b[0], a[1] - b[1]]
}

fn size(p: Pt) -> f64 {
    crate::fmath::hypot(p[0], p[1])
}

/// The mean of `pts`.
fn mean(pts: &[Pt]) -> Pt {
    let n = pts.len() as f64;
    let sum = |k: usize| {
        pts.iter()
            .map(|p| p.get(k).copied().unwrap_or(f64::NAN))
            .sum::<f64>()
    };
    [sum(0) / n, sum(1) / n]
}

/// Whether two lists of points are the same, up to rounding.
pub(crate) fn same(a: &[Pt], b: &[Pt]) -> bool {
    a.len() == b.len()
        && (a.iter().zip(b)).all(|(p, q)| p.iter().zip(q).all(|(x, y)| (x - y).abs() <= TOL))
}

/// A drag of a shape: how it may move, its vertices before, the point it
/// turns about, the vertex that turns it (none for a drag that translates
/// it), and how near its center that vertex may come.
pub(crate) struct Drag {
    pub opts: RigidOpts,
    pub from: Vec<Pt>,
    pub pivot: Pt,
    pub turned_by: Option<Pt>,
    pub min_shrink: f64,
}

impl Drag {
    /// Whether going from where it was to `to` is a move the shape may
    /// make: a translation, a turn or a scale its attributes allow, about
    /// its center unless it may also translate, and never a flip.
    pub(crate) fn allows(&self, to: &[Pt]) -> bool {
        if to.len() != self.from.len() || !to.iter().flatten().all(|x| x.is_finite()) {
            return false;
        }
        let (before, after) = (mean(&self.from), mean(to));
        let a: Vec<Pt> = self.from.iter().map(|&p| minus(p, before)).collect();
        let b: Vec<Pt> = to.iter().map(|&p| minus(p, after)).collect();
        let tol = TOL * a.iter().chain(&b).map(|&p| size(p)).fold(1.0, f64::max);
        // The turn and scale that best take `a` to `b`, keeping orientation.
        let square: f64 = a.iter().map(|p| p[0] * p[0] + p[1] * p[1]).sum();
        let z = if square <= 1e-24 {
            [1.0, 0.0]
        } else {
            let over = |f: fn(&Pt, &Pt) -> f64| {
                a.iter().zip(&b).map(|(p, q)| f(p, q)).sum::<f64>() / square
            };
            [
                over(|p, q| p[0] * q[0] + p[1] * q[1]),
                over(|p, q| p[0] * q[1] - p[1] * q[0]),
            ]
        };
        // A flip, or a change of shape, leaves some vertex off.
        if (a.iter().zip(&b)).any(|(&p, &q)| size(minus(moved(z, [0.0; 2], p), q)) > tol) {
            return false;
        }
        let scale = size(z);
        let turned = z[1].abs() > TOL * scale || z[0] < 0.0;
        let scaled = (scale - 1.0).abs() > TOL;
        if turned && !self.opts.rotate || scaled && !self.opts.dilate {
            return false;
        }
        if scale < 1.0 - TOL {
            let far = |p: Pt| size(minus(p, self.pivot));
            let was = match self.turned_by {
                Some(p) => far(p),
                None => self.from.iter().map(|&p| far(p)).fold(0.0, f64::max),
            };
            if scale * was < self.min_shrink * (1.0 - TOL) {
                return false;
            }
        }
        self.opts.translate || {
            let keeps = |c: Pt| {
                let image = moved(z, c, minus(before, c));
                size(minus(image, after)) <= tol
            };
            keeps(before) || (turned || scaled) && keeps(self.pivot)
        }
    }

    /// The moves one of its vertices landed on, in `seen` (each where the
    /// vertices landed), as where they put every vertex, nearest `asked`
    /// first: for a translation each vertex's own, for a turn the one about
    /// the center that takes the vertex where it landed, kept to what the
    /// shape allows.
    pub(crate) fn candidates(&self, seen: &[Vec<Pt>], asked: &[Pt]) -> Vec<Vec<Pt>> {
        let mut out: Vec<Vec<Pt>> = Vec::new();
        for landed in seen {
            for (&was, &now) in self.from.iter().zip(landed) {
                let made = match self.turned_by {
                    None => Some(([1.0, 0.0], minus(now, was))),
                    Some(by) => self.turn(by, was, now),
                };
                let Some((z, t)) = made else { continue };
                let to: Vec<Pt> = self.from.iter().map(|&p| moved(z, t, p)).collect();
                if self.allows(&to) && !same(&to, asked) && !out.iter().any(|o| same(o, &to)) {
                    out.push(to);
                }
            }
        }
        let far = |to: &[Pt]| {
            (to.iter().zip(asked))
                .map(|(&p, &q)| size(minus(p, q)).powi(2))
                .sum::<f64>()
        };
        out.order_by(|a, b| far(a).total_cmp(&far(b)));
        out
    }

    /// The turn and scale about the center that takes a vertex from `was`
    /// toward `now`, for a drag of the vertex `by`.
    fn turn(&self, by: Pt, was: Pt, now: Pt) -> Option<(Pt, Pt)> {
        let c = self.pivot;
        let (a, b) = (minus(was, c), minus(now, c));
        let square = a[0] * a[0] + a[1] * a[1];
        let mut z = [
            (b[0] * a[0] + b[1] * a[1]) / square,
            (b[1] * a[0] - b[0] * a[1]) / square,
        ];
        let resize = |z: Pt, by: f64| [z[0] * by, z[1] * by];
        if !self.opts.dilate {
            z = resize(z, 1.0 / size(z));
        }
        if !self.opts.rotate {
            if z[0].is_nan() || z[0] <= 0.0 {
                return None;
            }
            z = [z[0], 0.0];
        }
        let (scale, was) = (size(z), size(minus(by, c)));
        if self.opts.dilate && scale < 1.0 && scale * was < self.min_shrink {
            z = resize(z, (self.min_shrink / was).min(1.0) / scale);
        }
        // `c + z (p - c)`; not finite where the vertex is the center.
        z.iter()
            .all(|x| x.is_finite())
            .then(|| (z, minus(c, moved(z, [0.0; 2], c))))
    }
}
