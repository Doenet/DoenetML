//! A point's constraints as one operator, [`VecOp::Constrain`](crate::program::VecOp::Constrain) (ADR 0080):
//! the constraints apply in document order, each to the previous one's
//! result, as the current core applies a point's constraints; the
//! operator also says whether any of them applied (`constraintUsed`).
//!
//! The operator reads the point's coordinates as asked (its first two
//! inputs) and then a *program*: each constraint is a code followed by its
//! operands, all of them inputs, the codes constant ones. A request on the
//! point writes the constraints applied to what was asked, so a point
//! dragged comes to rest where its constraints put it, and is constrained
//! again when read, as in the current core (`constraints.js`, whose
//! inverse applies them too).
//!
//! | code           | operands                                              | applies                                                        |
//! |----------------|-------------------------------------------------------|----------------------------------------------------------------|
//! | `GRID`         | dx, dy, xoffset, yoffset                              | each coordinate to its grid line, where that is a number       |
//! | `ATTRACT_GRID` | dx, dy, xoffset, yoffset, xthreshold, ythreshold,     | each coordinate within its threshold of a grid line to it; both|
//! |                | gridlines                                             | must be, unless `gridlines` (0/1)                              |
//! | `BOUNDS`       | xmin, xmax, ymin, ymax, buffer                        | each coordinate held in the graph's bounds, `buffer` of the    |
//! |                |                                                       | width in from each                                             |
//! | `NEAREST`      | sx, sy, n, then n targets                             | the nearest point of the nearest target (`<constrainTo>`)      |
//! | `ATTRACT`      | sx, sy, threshold, n, then n targets                  | that, when within `threshold` in the scales (`<attractTo>`)    |
//! | `INTERIOR`     | sx, sy, n, then n targets                             | unchanged inside a target, else onto the nearest one's edge    |
//! | `ATTRACT_CONSTRAINT` | threshold, len, then a program of len values    | that program's result, when it applied within `threshold`      |
//! | `UNION`        | n, then n times: len, then a program of len values    | the result nearest the point among those that applied          |
//! | `ANGLES`       | cx, cy, threshold, n, then n angles                   | onto the nearest angle about the center, its distance kept,    |
//! |                |                                                       | when that moves it less than `threshold`                       |
//! | `CASES`        | shown, n, then n + 1 times: len, then a program of    | the program of the case shown (1-based), the first while none  |
//! |                | len values                                            | is (a `<conditionalContent>` of them, ADR 0135)                |
//!
//! A target is a code and its points: `LINE`, `SEGMENT` and `RAY` (two
//! points, a ray from the first through the second), `POINT` (one),
//! `CIRCLE` (its center and radius), `PARABOLA` (its coefficients `a`,
//! `b`, `c`, ADR 0100), `HALF_PLANE` (whether its boundary is vertical,
//! the boundary's value, whether it is the greater side; no nearest point
//! from inside it), `POLYGON` and `POLYLINE` (`n`, then `n`
//! points), and `POINTS` (`n`, then `n` points, each a target of its own:
//! a repeat of points, `<constrainTo>$points</constrainTo>`). `sx`, `sy` are the graph's scales when the constraint
//! is `relativeToGraphScales`, else 1: a line, a segment and a ray are
//! projected in them, and an attraction's distance is measured in them,
//! as in the current core.

use super::scalar::js_round;
use crate::fmath;
use crate::order::InOrder as _;

/// The codes of a constraint program: a constraint's, then a target's.
pub mod code {
    /// `<constrainToGrid>`.
    pub const GRID: f64 = 1.0;
    /// `<attractToGrid>`.
    pub const ATTRACT_GRID: f64 = 2.0;
    /// `<constrainToGraph>`.
    pub const BOUNDS: f64 = 3.0;
    /// `<constrainTo>`.
    pub const NEAREST: f64 = 4.0;
    /// `<attractTo>`.
    pub const ATTRACT: f64 = 5.0;
    /// `<constrainToInterior>`.
    pub const INTERIOR: f64 = 6.0;
    /// `<attractToConstraint>`: a threshold, then one constraint's program,
    /// its length first.
    pub const ATTRACT_CONSTRAINT: f64 = 7.0;
    /// `<constraintUnion>`: how many constraints, then each one's program,
    /// its length first.
    pub const UNION: f64 = 8.0;
    /// `<constrainToAngles>` and `<attractToAngles>`: a center, a
    /// threshold (infinite for a constraint), how many angles, then each.
    pub const ANGLES: f64 = 9.0;
    /// A `<conditionalContent>` of constraints, or of a constraint's
    /// objects: the case shown (1-based, 0 for none), how many cases `n`,
    /// then `n + 1` programs, each its length first: the one applied while
    /// no case is shown, then each case's.
    pub const CASES: f64 = 10.0;

    /// A line through two points.
    pub const LINE: f64 = 16.0;
    /// A segment between two points.
    pub const SEGMENT: f64 = 17.0;
    /// A ray from a point through another.
    pub const RAY: f64 = 18.0;
    /// A point.
    pub const POINT: f64 = 19.0;
    /// A circle: its center and radius.
    pub const CIRCLE: f64 = 20.0;
    /// A closed polygon: how many vertices, then each.
    pub const POLYGON: f64 = 21.0;
    /// An open polyline: how many vertices, then each.
    pub const POLYLINE: f64 = 22.0;
    /// A parabola `y = a x² + b x + c`: its coefficients (ADR 0100).
    pub const PARABOLA: f64 = 23.0;
    /// A half-plane (`<regionHalfPlane>`): whether its boundary is the
    /// vertical line `x = value` (1) or the horizontal one `y = value`
    /// (0), the value, and whether it is the side greater than it (1).
    pub const HALF_PLANE: f64 = 24.0;
    /// Points, each a target of its own: how many, then each. One code
    /// for them all, so many points fit a program (a repeat of points).
    pub const POINTS: f64 = 25.0;

    /// How many operands a target of `code` reads after its code, given
    /// the count that follows a polygon's; None for no target's code.
    pub fn target_operands(code: f64, count: f64) -> Option<usize> {
        Some(match code {
            LINE | SEGMENT | RAY => 4,
            POINT => 2,
            CIRCLE | PARABOLA | HALF_PLANE => 3,
            POLYGON | POLYLINE | POINTS => 1 + 2 * count as usize,
            _ => return None,
        })
    }
}

/// What a component a point may be constrained to is, as its type
/// declares it (`constrain_target { ports: [x1, y1, x2, y2], shape: Line
/// }`): which target of a constraint program its props make, in order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    /// A line through its two points.
    Line,
    /// A segment between its two points.
    Segment,
    /// A ray from its first point through its second.
    Ray,
    /// A point.
    Point,
    /// A circle: its center and radius.
    Circle,
    /// A parabola: its coefficients `a`, `b`, `c` (ADR 0100).
    Parabola,
    /// A half-plane: whether it is bounded by a vertical line, the line's
    /// value, and whether it is the greater side.
    HalfPlane,
}

impl Target {
    /// Its code in a constraint program.
    pub fn code(self) -> f64 {
        match self {
            Target::Line => code::LINE,
            Target::Segment => code::SEGMENT,
            Target::Ray => code::RAY,
            Target::Point => code::POINT,
            Target::Circle => code::CIRCLE,
            Target::Parabola => code::PARABOLA,
            Target::HalfPlane => code::HALF_PLANE,
        }
    }
}

/// The inputs of a constraint program, read in order.
struct Reader<'a> {
    inp: &'a [f64],
    at: usize,
}

impl<'a> Reader<'a> {
    fn next(&mut self) -> Option<f64> {
        let v = *self.inp.get(self.at)?;
        self.at += 1;
        Some(v)
    }
    fn take(&mut self, n: usize) -> Option<&'a [f64]> {
        let s = self.inp.get(self.at..self.at + n)?;
        self.at += n;
        Some(s)
    }
}

/// `p` moved to the nearest of `angles` (radians, a NaN skipped) about
/// `center`, its distance from the center kept, as the current core's
/// `constrainToNearestAngle`: none when the center or the point is no
/// number, or no angle is one. The first of equally near angles.
fn nearest_angle(p: [f64; 2], center: [f64; 2], angles: &[f64]) -> Option<[f64; 2]> {
    if !(p.iter().chain(&center).all(|v| v.is_finite())) {
        return None;
    }
    let (dx, dy) = (p[0] - center[0], p[1] - center[1]);
    let found = fmath::atan2(dy, dx);
    let tau = 2.0 * std::f64::consts::PI;
    let mut best: Option<(f64, f64)> = None;
    for &a in angles.iter().filter(|a| a.is_finite()) {
        let difference = (a - found).abs() % tau;
        let d = difference.min(tau - difference);
        if best.is_none_or(|(_, b)| d < b) {
            best = Some((a, d));
        }
    }
    let (a, _) = best?;
    let r = (dx * dx + dy * dy).sqrt();
    let (sin, cos) = fmath::sin_cos(a);
    Some([center[0] + r * cos, center[1] + r * sin])
}

/// The point `(x, y)` with the constraints of `program` applied in order,
/// and whether any applied. A program that ends early applies what it
/// holds.
pub fn apply(x: f64, y: f64, program: &[f64]) -> (f64, f64, bool) {
    let mut p = [x, y];
    let mut used = false;
    let mut r = Reader {
        inp: program,
        at: 0,
    };
    while let Some(c) = r.next() {
        let Some((q, applied)) = apply_one(c, &mut r, p) else {
            break;
        };
        p = q;
        used |= applied;
    }
    (p[0], p[1], used)
}

/// The constraint of code `c`, its operands read from `r`, applied to
/// `p`: where it puts the point and whether it applied; None when its
/// operands end early or are no program.
fn apply_one(c: f64, r: &mut Reader<'_>, mut p: [f64; 2]) -> Option<([f64; 2], bool)> {
    let applied = match c {
        code::GRID => {
            let &[dx, dy, xo, yo] = <&[f64; 4]>::try_from(r.take(4)?).ok()?;
            let mut any = false;
            for (v, (d, o)) in p.iter_mut().zip([(dx, xo), (dy, yo)]) {
                if let Some(g) = grid(*v, d, o) {
                    *v = g;
                    any = true;
                }
            }
            any
        }
        code::ATTRACT_GRID => {
            let &[dx, dy, xo, yo, xt, yt, lines] = <&[f64; 7]>::try_from(r.take(7)?).ok()?;
            let near = |v: f64, d: f64, o: f64, t: f64| {
                grid(v, d, o).filter(|g| (v - g).abs() <= reach(t, v))
            };
            let (gx, gy) = (near(p[0], dx, xo, xt), near(p[1], dy, yo, yt));
            if lines != 0.0 && !lines.is_nan() {
                // Each coordinate on its own, as the current core
                // applies a constraint that holds them apart.
                if let Some(g) = gx {
                    p[0] = g;
                }
                if let Some(g) = gy {
                    p[1] = g;
                }
                gx.is_some() || gy.is_some()
            } else if let (Some(gx), Some(gy)) = (gx, gy) {
                p = [gx, gy];
                true
            } else {
                false
            }
        }
        code::BOUNDS => {
            let &[xmin, xmax, ymin, ymax, buffer] = <&[f64; 5]>::try_from(r.take(5)?).ok()?;
            let mut any = false;
            for (v, (lo, hi)) in p.iter_mut().zip([(xmin, xmax), (ymin, ymax)]) {
                if !(v.is_finite() && lo.is_finite() && hi.is_finite()) {
                    continue;
                }
                let (mut lo, mut hi) = (lo, hi);
                if buffer > 0.0 {
                    let adjust = buffer * (hi - lo);
                    lo += adjust;
                    hi -= adjust;
                }
                *v = hi.min(*v).max(lo);
                any = true;
            }
            any
        }
        code::NEAREST | code::ATTRACT | code::INTERIOR => {
            let &[sx, sy] = <&[f64; 2]>::try_from(r.take(2)?).ok()?;
            let threshold = if c == code::ATTRACT {
                Some(r.next()?)
            } else {
                None
            };
            let n = r.next()?;
            let scales = [positive_or_one(sx), positive_or_one(sy)];
            let mut best: Option<([f64; 2], f64)> = None;
            let mut inside = false;
            for _ in 0..n.max(0.0) as usize {
                let t = r.next()?;
                let count = r.inp.get(r.at).copied().unwrap_or(0.0);
                let k = code::target_operands(t, count)?;
                let ops = r.take(k)?;
                if !(p[0].is_finite() && p[1].is_finite()) {
                    continue;
                }
                if c == code::INTERIOR && contains(t, ops, p) {
                    inside = true;
                }
                // The nearest is the nearest in the scales, which are 1
                // unless the constraint is `relativeToGraphScales` (#4251:
                // the current core compares a constraint's objects in the
                // graph's coordinates).
                let [wx, wy] = scales;
                let mut consider = |q: [f64; 2]| {
                    let d2 = ((p[0] - q[0]) / wx).powi(2) + ((p[1] - q[1]) / wy).powi(2);
                    if best.is_none_or(|(_, b)| d2 < b) {
                        best = Some((q, d2));
                    }
                };
                if t == code::POINTS {
                    for q in ops[1..].chunks_exact(2) {
                        if let Some(q) = nearest(code::POINT, q, p, scales) {
                            consider(q);
                        }
                    }
                } else if let Some(q) = nearest(t, ops, p, scales) {
                    consider(q);
                }
            }
            if inside {
                true
            } else {
                match (best, threshold) {
                    // None within a blank threshold.
                    (Some((_, d2)), Some(t))
                        if d2
                            .sqrt()
                            .partial_cmp(&reach(
                                t,
                                (p[0] / scales[0]).abs().max((p[1] / scales[1]).abs()),
                            ))
                            .is_none_or(|o| o.is_gt()) =>
                    {
                        false
                    }
                    (Some((q, _)), _) => {
                        p = q;
                        true
                    }
                    (None, _) => false,
                }
            }
        }
        code::ATTRACT_CONSTRAINT => {
            // `<attractToConstraint>`: its constraint's result, when that
            // applied within `threshold` of the point, as the current
            // core's `AttractToConstraint.js`.
            let threshold = r.next()?;
            let len = r.next()?;
            let inner = r.take(len.max(0.0) as usize)?;
            let (x, y, used) = apply(p[0], p[1], inner);
            let q = [x, y];
            match distance2(p, q) {
                Some(d2) if used && d2.sqrt() <= reach(threshold, p[0].abs().max(p[1].abs())) => {
                    p = q;
                    true
                }
                _ => false,
            }
        }
        code::ANGLES => {
            let &[cx, cy, threshold] = <&[f64; 3]>::try_from(r.take(3)?).ok()?;
            let n = r.next()?.max(0.0) as usize;
            let angles = r.take(n)?;
            match nearest_angle(p, [cx, cy], angles) {
                Some(q)
                    if distance2(p, q).is_some_and(|d2| {
                        d2.sqrt() <= reach(threshold, p[0].abs().max(p[1].abs()))
                    }) =>
                {
                    p = q;
                    true
                }
                _ => false,
            }
        }
        code::UNION => {
            // `<constraintUnion>`: the result nearest the point among its
            // constraints that applied, the first of equals; one
            // constraint alone is applied as it is, as the current core's
            // `ConstraintUnion.js`.
            let n = r.next()?.max(0.0) as usize;
            let mut members = Vec::with_capacity(n);
            for _ in 0..n {
                let len = r.next()?;
                members.push(r.take(len.max(0.0) as usize)?);
            }
            if let [only] = members[..] {
                let (x, y, used) = apply(p[0], p[1], only);
                p = [x, y];
                used
            } else {
                let mut best: Option<([f64; 2], f64)> = None;
                for m in members {
                    let (x, y, used) = apply(p[0], p[1], m);
                    let Some(d2) = distance2(p, [x, y]).filter(|_| used) else {
                        continue;
                    };
                    if best.is_none_or(|(_, b)| d2 < b) {
                        best = Some(([x, y], d2));
                    }
                }
                match best {
                    Some((q, _)) => {
                        p = q;
                        true
                    }
                    None => false,
                }
            }
        }
        code::CASES => {
            // A `<conditionalContent>`: the program of the case it shows,
            // the first program while it shows none.
            let shown = r.next()?;
            let n = r.next()?.max(0.0) as usize;
            let mut chosen = None;
            for k in 0..=n {
                let len = r.next()?;
                let program = r.take(len.max(0.0) as usize)?;
                if shown == k as f64 || (k == 0 && !(shown >= 1.0 && shown <= n as f64)) {
                    chosen = Some(program);
                }
            }
            let program = chosen?;
            let (x, y, used) = apply(p[0], p[1], program);
            p = [x, y];
            used
        }
        _ => return None,
    };
    Some((p, applied))
}

/// The squared distance from `p` to `q`, a coordinate a constraint left
/// as it was counting nothing; None when a coordinate it moved is no
/// number, as the current core measures only numbers.
/// The largest distance, as worked out, that is within threshold `t` of what
/// a point attracts to (INTERACTION-2.5): `t`, and what floating-point
/// arithmetic on coordinates of about `size` can add to it (3.2 is within
/// 0.2 of 3, #5604). NaN for a blank threshold, which nothing is within.
pub(crate) fn reach(t: f64, size: f64) -> f64 {
    const ROUNDING: f64 = 1e-12;
    let size = if size.is_finite() { size.abs() } else { 0.0 };
    t + ROUNDING * size
}

fn distance2(p: [f64; 2], q: [f64; 2]) -> Option<f64> {
    let mut d2 = 0.0;
    for (a, b) in p.into_iter().zip(q) {
        if a.to_bits() == b.to_bits() {
            continue;
        }
        if !(a.is_finite() && b.is_finite()) {
            return None;
        }
        d2 += (a - b).powi(2);
    }
    Some(d2)
}

/// `v` on its grid line of spacing `d` offset by `o`, rounded as
/// `Math.round`; None when that is no number.
fn grid(v: f64, d: f64, o: f64) -> Option<f64> {
    if !v.is_finite() {
        return None;
    }
    let g = js_round((v - o) / d) * d + o;
    g.is_finite().then_some(g)
}

fn positive_or_one(s: f64) -> f64 {
    if s.is_finite() && s > 0.0 { s } else { 1.0 }
}

/// The point of target `t` (its operands `ops`) nearest `p`, lines
/// measured in `scales`; None when it has none (a coordinate that is no
/// number).
fn nearest(t: f64, ops: &[f64], p: [f64; 2], [sx, sy]: [f64; 2]) -> Option<[f64; 2]> {
    let q = match t {
        code::POINT => [ops[0], ops[1]],
        code::CIRCLE => {
            let [cx, cy, r] = [ops[0], ops[1], ops[2]];
            if !(cx.is_finite() && cy.is_finite() && r.is_finite()) {
                return None;
            }
            let theta = fmath::atan2(p[1] - cy, p[0] - cx);
            [cx + r * fmath::cos(theta), cy + r * fmath::sin(theta)]
        }
        code::PARABOLA => nearest_on_parabola([ops[0], ops[1], ops[2]], p, [sx, sy])?,
        code::HALF_PLANE => {
            // The boundary from outside; nothing from inside, as the
            // current core's `RegionHalfPlane.js`, so a point inside is
            // left alone and the constraint not used.
            let [vertical, value, greater] = [ops[0], ops[1], ops[2]];
            if !value.is_finite() {
                return None;
            }
            let k = if vertical != 0.0 { 0 } else { 1 };
            let outside = if greater != 0.0 {
                p[k] < value
            } else {
                p[k] > value
            };
            if !outside {
                return None;
            }
            let mut q = p;
            q[k] = value;
            q
        }
        code::LINE | code::SEGMENT | code::RAY => {
            let (a, b) = ([ops[0] / sx, ops[1] / sy], [ops[2] / sx, ops[3] / sy]);
            let lo = if t == code::LINE {
                f64::NEG_INFINITY
            } else {
                0.0
            };
            let hi = if t == code::SEGMENT {
                1.0
            } else {
                f64::INFINITY
            };
            let [x, y] = along(a, b, [p[0] / sx, p[1] / sy], lo, hi)?;
            [x * sx, y * sy]
        }
        code::POLYGON | code::POLYLINE => {
            let n = ops[0] as usize;
            let v = &ops[1..1 + 2 * n];
            let edges = if t == code::POLYGON {
                n
            } else {
                n.saturating_sub(1)
            };
            let mut best: Option<([f64; 2], f64)> = None;
            for i in 0..edges {
                let j = (i + 1) % n;
                let a = [v[2 * i] / sx, v[2 * i + 1] / sy];
                let b = [v[2 * j] / sx, v[2 * j + 1] / sy];
                let Some([x, y]) = along(a, b, [p[0] / sx, p[1] / sy], 0.0, 1.0) else {
                    continue;
                };
                let q = [x * sx, y * sy];
                // Measured as the point on the side is, in the scales (#5778).
                let d2 = ((p[0] - q[0]) / sx).powi(2) + ((p[1] - q[1]) / sy).powi(2);
                if best.is_none_or(|(_, b)| d2 < b) {
                    best = Some((q, d2));
                }
            }
            best?.0
        }
        _ => return None,
    };
    (q[0].is_finite() && q[1].is_finite()).then_some(q)
}

/// The point of the parabola `y = a x² + b x + c` nearest `p`, measured
/// in `scales`, as the current core's `Parabola.js` finds it: a line when
/// `a` is 0, else the real roots of the cubic whose roots are where the
/// distance is least, the nearest of them; None when a coefficient is no
/// number.
fn nearest_on_parabola([a, b, c]: [f64; 3], p: [f64; 2], [sx, sy]: [f64; 2]) -> Option<[f64; 2]> {
    if !(a.is_finite() && b.is_finite() && c.is_finite()) {
        return None;
    }
    let (x1, x2) = (p[0] / sx, p[1] / sy);
    let a0 = a * sx * sx / sy;
    let b0 = b * sx / sy;
    let c0 = c / sy;
    if a0 == 0.0 {
        // The line y = b0 x + c0.
        let denom = b0 * b0 + 1.0;
        return Some([
            (x1 + b0 * x2 - b0 * c0) / denom * sx,
            (b0 * (x1 + b0 * x2) + c0) / denom * sy,
        ]);
    }
    let f = |x: f64| a0 * x * x + b0 * x + c0;
    let d2 = c0 - x2;
    let lead = 2.0 * a0 * a0;
    let roots = cardano(
        3.0 * a0 * b0 / lead,
        (2.0 * a0 * d2 + b0 * b0 + 1.0) / lead,
        (b0 * d2 - x1) / lead,
        1e-14,
    );
    let mut best: Option<(f64, f64, f64)> = None;
    for x in roots {
        let fx = f(x);
        let d = (x1 - x).powi(2) + (x2 - fx).powi(2);
        if best.is_none_or(|(_, _, bd)| d < bd) {
            best = Some((x, fx, d));
        }
    }
    let (x, fx, _) = best?;
    Some([x * sx, fx * sy])
}

/// The real roots of `x³ + b x² + c x + d`, as `cardano` of linalg.js,
/// which the current core's `Parabola.js` copies: a triple root once, and
/// a double root once beside the simple one.
fn cardano(b: f64, c: f64, d: f64, eps: f64) -> Vec<f64> {
    // x -> x - b/3: x³ + p x + q.
    let p = -b * b / 3.0 + c;
    let q = 2.0 / 27.0 * b * b * b - b * c / 3.0 + d;
    if q.abs() <= eps {
        if p.abs() <= eps {
            return vec![-b / 3.0];
        }
        let s = p.abs().sqrt();
        if p < 0.0 {
            return vec![-s - b / 3.0, -b / 3.0, s - b / 3.0];
        }
        return vec![-b / 3.0];
    }
    let disc = -27.0 * q * q - 4.0 * p * p * p;
    if disc.abs() <= eps {
        let cr = fmath::cbrt(-q / 2.0);
        return vec![2.0 * cr - b / 3.0, -cr - b / 3.0];
    }
    if disc > 0.0 {
        let dd = (disc / 108.0).sqrt();
        let m = fmath::cbrt(q * q / 4.0 + disc / 108.0).sqrt() * 2.0;
        let arg = fmath::atan2(dd, -q / 2.0);
        let third = 2.0 * std::f64::consts::PI / 3.0;
        let mut r = [
            fmath::cos(arg / 3.0),
            fmath::cos(arg / 3.0 + third),
            fmath::cos(arg / 3.0 - third),
        ];
        r.order_by(f64::total_cmp);
        return r.iter().map(|x| m * x - b / 3.0).collect();
    }
    let dd = (-disc / 108.0).sqrt();
    let (alpha, beta) = (fmath::cbrt(-q / 2.0 + dd), fmath::cbrt(-q / 2.0 - dd));
    vec![alpha + beta - b / 3.0]
}

/// The point of the line from `a` to `b` nearest `p`, its parameter held
/// between `lo` and `hi` (0 at `a`, 1 at `b`); `a` when they coincide.
fn along(a: [f64; 2], b: [f64; 2], p: [f64; 2], lo: f64, hi: f64) -> Option<[f64; 2]> {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let len2 = dx * dx + dy * dy;
    if !len2.is_finite() || !a[0].is_finite() || !a[1].is_finite() {
        return None;
    }
    if len2 == 0.0 {
        return Some(a);
    }
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len2).clamp(lo, hi);
    Some([a[0] + t * dx, a[1] + t * dy])
}

/// Whether target `t` (its operands `ops`) holds `p` inside it: a circle
/// within its radius, a polygon where it is filled.
fn contains(t: f64, ops: &[f64], p: [f64; 2]) -> bool {
    match t {
        code::CIRCLE => fmath::hypot(p[0] - ops[0], p[1] - ops[1]) <= ops[2],
        code::POLYGON => {
            let n = ops[0] as usize;
            let v = &ops[1..1 + 2 * n];
            // How many times its sides go around the point: inside where
            // that isn't 0, as a renderer fills it, so the middle of a
            // five-pointed star is (point.constraints, #6002).
            let mut around = 0;
            for i in 0..n {
                let j = (i + n - 1) % n;
                let (xi, yi, xj, yj) = (v[2 * i], v[2 * i + 1], v[2 * j], v[2 * j + 1]);
                if (yi > p[1]) != (yj > p[1]) && p[0] < (xj - xi) * (p[1] - yi) / (yj - yi) + xi {
                    around += if yi > yj { 1 } else { -1 };
                }
            }
            around != 0
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::code::*;
    use super::*;

    #[test]
    fn a_grid_snaps_each_coordinate() {
        assert_eq!(
            apply(1.2, 3.6, &[GRID, 1.0, 1.0, 0.0, 0.0]),
            (1.0, 4.0, true)
        );
        // An offset grid, and a spacing that is no number snaps nothing.
        assert_eq!(
            apply(1.2, 3.6, &[GRID, 2.0, f64::NAN, 1.0, 0.0]),
            (1.0, 3.6, true)
        );
        assert!(!apply(f64::NAN, f64::NAN, &[GRID, 1.0, 1.0, 0.0, 0.0]).2);
    }

    #[test]
    fn constraints_apply_in_order_each_to_the_last_result() {
        // Two grids, the second offset: the second wins, but the first
        // moves the point it starts from.
        let program = [GRID, 2.0, 2.0, 0.0, 0.0, GRID, 2.0, 2.0, 1.0, 1.0];
        assert_eq!(apply(1.0, 3.1, &program), (3.0, 5.0, true));
        // A grid, then the line y = 0.
        let program = [
            GRID, 1.0, 1.0, 0.0, 0.0, NEAREST, 1.0, 1.0, 1.0, LINE, 0.0, 0.0, 1.0, 0.0,
        ];
        assert_eq!(apply(-1.5, 7.9, &program), (-1.0, 0.0, true));
    }

    #[test]
    fn an_attraction_applies_within_its_threshold() {
        let program = [ATTRACT, 1.0, 1.0, 0.5, 1.0, POINT, 2.0, 2.0];
        assert_eq!(apply(2.3, 2.3, &program), (2.0, 2.0, true));
        assert_eq!(apply(3.0, 3.0, &program), (3.0, 3.0, false));
        // The grid's: both coordinates near, unless grid lines count.
        let grid = |lines| [ATTRACT_GRID, 1.0, 1.0, 0.0, 0.0, 0.2, 0.2, lines];
        assert_eq!(apply(1.1, 2.5, &grid(0.0)), (1.1, 2.5, false));
        assert_eq!(apply(1.1, 2.5, &grid(1.0)), (1.0, 2.5, true));
        assert_eq!(apply(1.1, 1.9, &grid(0.0)), (1.0, 2.0, true));
    }

    #[test]
    fn a_point_goes_to_the_nearest_point_of_a_parabola() {
        // y = x²: (0, 5) is nearest (±√4.5, 4.5); the larger root is the
        // last of the three, but both are as near, and the first found
        // wins.
        let (x, y, used) = apply(0.0, 5.0, &[NEAREST, 1.0, 1.0, 1.0, PARABOLA, 1.0, 0.0, 0.0]);
        assert!(used);
        assert!((x.abs() - 4.5f64.sqrt()).abs() < 1e-9 && (y - 4.5).abs() < 1e-9);
        // (0, -1) is nearest the vertex.
        let (x, y, _) = apply(
            0.0,
            -1.0,
            &[NEAREST, 1.0, 1.0, 1.0, PARABOLA, 1.0, 0.0, 0.0],
        );
        assert!(x.abs() < 1e-9 && y.abs() < 1e-9);
        // With `a` 0, the line y = 2x + 1.
        let (x, y, _) = apply(0.0, 0.0, &[NEAREST, 1.0, 1.0, 1.0, PARABOLA, 0.0, 2.0, 1.0]);
        assert!((x + 0.4).abs() < 1e-9 && (y - 0.2).abs() < 1e-9);
    }

    #[test]
    fn the_nearest_target_wins() {
        let program = [
            NEAREST, 1.0, 1.0, 2.0, LINE, 0.0, 0.0, 1.0, 0.0, SEGMENT, 0.0, 5.0, 1.0, 5.0,
        ];
        assert_eq!(apply(3.0, 4.0, &program), (1.0, 5.0, true));
        assert_eq!(apply(3.0, 1.0, &program), (3.0, 0.0, true));
    }

    #[test]
    fn the_nearest_in_the_scales_wins() {
        // y = 30 and x = 5, in a graph 20 wide and 200 tall.
        let lines = [LINE, 0.0, 30.0, 1.0, 30.0, LINE, 5.0, 0.0, 5.0, 1.0];
        let mut program = vec![NEAREST, 20.0, 200.0, 2.0];
        program.extend(lines);
        assert_eq!(apply(0.0, 0.0, &program), (0.0, 30.0, true));
        let mut program = vec![NEAREST, 1.0, 1.0, 2.0];
        program.extend(lines);
        assert_eq!(apply(0.0, 0.0, &program), (5.0, 0.0, true));
    }

    #[test]
    fn the_nearest_of_points_wins() {
        let program = [
            NEAREST, 1.0, 1.0, 1.0, POINTS, 3.0, 1.0, 0.0, 2.0, 0.0, 3.0, 0.0,
        ];
        assert_eq!(apply(2.2, 0.4, &program), (2.0, 0.0, true));
        assert_eq!(apply(2.9, 0.3, &program), (3.0, 0.0, true));
    }

    #[test]
    fn an_interior_holds_inside_and_projects_outside() {
        let square = [
            INTERIOR, 1.0, 1.0, 1.0, POLYGON, 4.0, 0.0, 0.0, 2.0, 0.0, 2.0, 2.0, 0.0, 2.0,
        ];
        assert_eq!(apply(1.0, 1.0, &square), (1.0, 1.0, true));
        assert_eq!(apply(3.0, 1.0, &square), (2.0, 1.0, true));
        let circle = [INTERIOR, 1.0, 1.0, 1.0, CIRCLE, 0.0, 0.0, 1.0];
        assert_eq!(apply(0.5, 0.0, &circle), (0.5, 0.0, true));
        let star = [
            INTERIOR, 1.0, 1.0, 1.0, POLYGON, 5.0, 0.0, 3.0, 1.8, -2.4, -2.9, 0.9, 2.9, 0.9, -1.8,
            -2.4,
        ];
        assert_eq!(apply(0.0, 0.0, &star), (0.0, 0.0, true));
        assert_eq!(apply(0.0, 2.0, &star), (0.0, 2.0, true));
        let (x, y, _) = apply(2.0, 0.0, &circle);
        assert!((x - 1.0).abs() < 1e-12 && y.abs() < 1e-12);
    }

    #[test]
    fn cases_apply_the_program_of_the_case_shown() {
        // None shown: nothing; case 1: the grid of 2; case 2: y = 0.
        let program = |shown: f64| {
            vec![
                CASES, shown, 2.0, 0.0, 5.0, GRID, 2.0, 2.0, 0.0, 0.0, 9.0, NEAREST, 1.0, 1.0, 1.0,
                LINE, 0.0, 0.0, 1.0, 0.0,
            ]
        };
        assert_eq!(apply(1.9, 1.1, &program(0.0)), (1.9, 1.1, false));
        assert_eq!(apply(1.9, 1.1, &program(1.0)), (2.0, 2.0, true));
        assert_eq!(apply(1.9, 1.1, &program(2.0)), (1.9, 0.0, true));
        assert_eq!(apply(1.9, 1.1, &program(f64::NAN)), (1.9, 1.1, false));
    }

    #[test]
    fn a_union_takes_the_nearest_that_applied() {
        // The line y = 0, or the grid of 2: the grid is nearer (1.9, 1.9).
        let program = [
            UNION, 2.0, 9.0, NEAREST, 1.0, 1.0, 1.0, LINE, 0.0, 0.0, 1.0, 0.0, 5.0, GRID, 2.0, 2.0,
            0.0, 0.0,
        ];
        assert_eq!(apply(1.9, 1.9, &program), (2.0, 2.0, true));
        assert_eq!(apply(1.1, 0.5, &program), (1.1, 0.0, true));
        // Attracted to it within 0.5 only.
        let mut attract = vec![ATTRACT_CONSTRAINT, 0.5, program.len() as f64];
        attract.extend(program);
        assert_eq!(apply(1.1, 0.4, &attract), (1.1, 0.0, true));
        assert_eq!(apply(1.0, 0.9, &attract), (1.0, 0.9, false));
    }

    #[test]
    fn angles_take_the_nearest_keeping_the_distance() {
        use std::f64::consts::{FRAC_PI_2, PI};
        // Up or left about (1, 1): (1, 4) is straight up, 3 from it.
        let program = [ANGLES, 1.0, 1.0, f64::INFINITY, 2.0, FRAC_PI_2, PI];
        let (x, y, used) = apply(1.5, 4.0, &program);
        assert!(used && (x - 1.0).abs() < 1e-12, "{x} {y}");
        assert!((y - 1.0 - (0.25f64 + 9.0).sqrt()).abs() < 1e-12, "{x} {y}");
        // Across -pi = pi: just below the negative x-axis is nearest pi.
        let (x, y, _) = apply(
            -2.0,
            -0.01,
            &[ANGLES, 0.0, 0.0, f64::INFINITY, 2.0, PI, 0.5],
        );
        assert!(y.abs() < 1e-12 && x < 0.0, "{x} {y}");
        // A NaN angle is skipped; none left, or a NaN center, holds nothing.
        assert_eq!(
            apply(2.0, 3.0, &[ANGLES, 0.0, 0.0, f64::INFINITY, 1.0, f64::NAN]),
            (2.0, 3.0, false)
        );
        assert_eq!(
            apply(2.0, 3.0, &[ANGLES, f64::NAN, 0.0, f64::INFINITY, 1.0, 0.0]),
            (2.0, 3.0, false)
        );
        // An attraction: only a move shorter than its threshold.
        let attract = [ANGLES, 0.0, 0.0, 0.3, 1.0, 0.0];
        assert_eq!(apply(3.0, 2.0, &attract), (3.0, 2.0, false));
        let (x, y, used) = apply(3.0, 0.1, &attract);
        assert!(
            used && y == 0.0 && (x - (9.01f64).sqrt()).abs() < 1e-12,
            "{x} {y}"
        );
    }

    #[test]
    fn a_half_plane_moves_only_a_point_outside() {
        let x_at_least_2 = [NEAREST, 1.0, 1.0, 1.0, HALF_PLANE, 1.0, 2.0, 1.0];
        assert_eq!(apply(1.0, 5.0, &x_at_least_2), (2.0, 5.0, true));
        assert_eq!(apply(3.0, 5.0, &x_at_least_2), (3.0, 5.0, false));
        let y_at_most_0 = [NEAREST, 1.0, 1.0, 1.0, HALF_PLANE, 0.0, 0.0, 0.0];
        assert_eq!(apply(1.0, 5.0, &y_at_most_0), (1.0, 0.0, true));
    }

    #[test]
    fn the_graphs_bounds_hold_inside_a_buffer() {
        let program = [BOUNDS, -10.0, 10.0, -5.0, 5.0, 0.01];
        let (x, y, used) = apply(105.0, -3.0, &program);
        assert!((x - 9.8).abs() < 1e-12 && y == -3.0 && used);
    }
}
