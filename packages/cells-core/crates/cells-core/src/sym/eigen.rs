//! `<eigenDecomposition>`: the eigenvalues and eigenvectors of a square
//! matrix of numbers, found numerically, as the current core's
//! `EigenDecomposition.js` finds them with `mathjs`' `eigs`: every
//! eigenvalue, each as many times as it is a root of the characteristic
//! polynomial, in order of magnitude (a complex pair the one of positive
//! imaginary part first), and as many unit eigenvectors as each eigenvalue
//! has independent ones (a defective matrix has fewer eigenvectors than
//! eigenvalues).
//!
//! The eigenvalues are the shifted QR algorithm's on the matrix's
//! Hessenberg form, in complex arithmetic; the eigenvectors are a basis of
//! the null space of `A − λI` for each distinct eigenvalue, found by row
//! reduction. The engine's own `eigenvalues` and `eigenvectors` are exact
//! (roots of the characteristic polynomial over the rationals), where the
//! current core's are numeric, so they are not used.

// Dense numeric linear algebra reads clearest indexed.
#![allow(clippy::needless_range_loop)]

use math_expressions as me;
use me::Expr;
use me::expr::SeqKind;
use num_complex::Complex64 as C;

use super::engine::number;

/// The most QR sweeps per eigenvalue before the search gives up.
const MAX_SWEEPS: usize = 300;

/// The decomposition of `e` as one value: the tuple of the list of its
/// eigenvalues and the list of its eigenvectors (each a vector). Both
/// empty when `e` is no square matrix of numbers.
pub(crate) fn decomposition(e: &Expr) -> Expr {
    let (values, vectors) = match numbers(e).and_then(|(n, a)| decompose(n, &a)) {
        Some((values, vectors)) => (
            values.into_iter().map(complex).collect(),
            vectors
                .into_iter()
                .map(|v| Expr::Seq(SeqKind::Vector, v.into_iter().map(complex).collect()))
                .collect(),
        ),
        None => (Vec::new(), Vec::new()),
    };
    Expr::Seq(
        SeqKind::Tuple,
        vec![
            Expr::Seq(SeqKind::List, values),
            Expr::Seq(SeqKind::List, vectors),
        ],
    )
}

/// A complex number as math: `a`, `b i` or `a + b i`.
fn complex(z: C) -> Expr {
    let i = Expr::Const(me::MathConst::I);
    let im = |b: f64| {
        if b == 1.0 {
            i.clone()
        } else {
            Expr::Mul(vec![number(b), i.clone()])
        }
    };
    match (z.re, z.im) {
        (a, 0.0) => number(a),
        (a, b) if a == 0.0 && b > 0.0 => im(b),
        (0.0, b) => Expr::Neg(Box::new(im(-b))),
        (a, b) if b > 0.0 => Expr::Add(vec![number(a), im(b)]),
        (a, b) => Expr::Add(vec![number(a), Expr::Neg(Box::new(im(-b)))]),
    }
}

/// The size and entries, by row, of `e` when it is a square matrix of
/// numbers (complex ones too).
fn numbers(e: &Expr) -> Option<(usize, Vec<C>)> {
    let Expr::Matrix(m) = e else {
        return None;
    };
    if !m.is_square() || m.rows() == 0 {
        return None;
    }
    let entries = m
        .entries()
        .iter()
        .map(|x| {
            super::engine::evaluate_to_constant(x).filter(|z| z.re.is_finite() && z.im.is_finite())
        })
        .collect::<Option<Vec<C>>>()?;
    Some((m.rows() as usize, entries))
}

/// The eigenvalues, in order, and the eigenvectors of the `n` by `n`
/// matrix `a` (by row); none when the search does not settle.
fn decompose(n: usize, a: &[C]) -> Option<(Vec<C>, Vec<Vec<C>>)> {
    let real = a.iter().all(|z| z.im == 0.0);
    let scale = a.iter().map(|z| z.norm()).fold(0.0, f64::max).max(1.0);
    let mut values = eigenvalues(n, a)?;
    for z in &mut values {
        // A real matrix's real eigenvalue has no imaginary part.
        if real && z.im.abs() <= 1e-12 * scale {
            z.im = 0.0;
        }
    }
    // A real matrix's complex eigenvalues are pairs of conjugates: each
    // with a negative imaginary part made its partner's conjugate.
    if real {
        let mut paired = vec![false; n];
        for i in 0..n {
            if values[i].im <= 0.0 {
                continue;
            }
            let partner = (0..n)
                .filter(|&j| !paired[j] && values[j].im < 0.0)
                .min_by(|&x, &y| {
                    let d = |j: usize| (values[j] - values[i].conj()).norm();
                    d(x).total_cmp(&d(y))
                });
            if let Some(j) = partner {
                paired[j] = true;
                values[j] = values[i].conj();
            }
        }
    }
    sort_by_magnitude(&mut values, scale);
    // Each eigenvalue's eigenvectors, a cluster of nearly equal ones
    // sharing a basis of the null space.
    let close = |x: C, y: C| (x - y).norm() <= 1e-8 * scale;
    let mut vectors = Vec::new();
    let mut done = vec![false; n];
    for k in 0..n {
        if done[k] {
            continue;
        }
        let cluster: Vec<usize> = (k..n)
            .filter(|&j| !done[j] && close(values[j], values[k]))
            .collect();
        let mean = cluster.iter().map(|&j| values[j]).sum::<C>() / cluster.len() as f64;
        for &j in &cluster {
            done[j] = true;
        }
        let basis = null_space(n, a, mean, scale);
        for v in basis.into_iter().take(cluster.len()) {
            vectors.push(clean(v, real && mean.im == 0.0));
        }
    }
    Some((values, vectors))
}

/// The eigenvalues of `a`, in the order the QR algorithm deflates them.
fn eigenvalues(n: usize, a: &[C]) -> Option<Vec<C>> {
    let mut h: Vec<Vec<C>> = (0..n).map(|i| a[i * n..(i + 1) * n].to_vec()).collect();
    hessenberg(&mut h);
    let mut values = vec![C::new(0.0, 0.0); n];
    let mut hi = n - 1;
    let mut sweeps = 0;
    loop {
        if hi == 0 {
            values[0] = h[0][0];
            break;
        }
        // The lowest row of the active block: the subdiagonal entry above
        // it negligible.
        let mut lo = hi;
        while lo > 0 {
            let s = h[lo - 1][lo - 1].norm() + h[lo][lo].norm();
            let s = if s == 0.0 { 1.0 } else { s };
            if h[lo][lo - 1].norm() <= f64::EPSILON * s {
                h[lo][lo - 1] = C::new(0.0, 0.0);
                break;
            }
            lo -= 1;
        }
        if lo == hi {
            values[hi] = h[hi][hi];
            hi -= 1;
            sweeps = 0;
            continue;
        }
        sweeps += 1;
        if sweeps > MAX_SWEEPS {
            return None;
        }
        // Wilkinson's shift, the eigenvalue of the trailing 2 by 2 block
        // nearer its last entry; now and then an exceptional one.
        let (p, q, r, s) = (h[hi - 1][hi - 1], h[hi - 1][hi], h[hi][hi - 1], h[hi][hi]);
        let half = (p + s) / 2.0;
        let disc = (half * half - (p * s - q * r)).sqrt();
        let (m1, m2) = (half + disc, half - disc);
        let mut mu = if (m1 - s).norm() <= (m2 - s).norm() {
            m1
        } else {
            m2
        };
        if sweeps % 11 == 10 {
            mu += h[hi][hi - 1].norm();
        }
        qr_step(&mut h, lo, hi, mu);
    }
    Some(values)
}

/// `h` reduced to upper Hessenberg form by Householder reflections, its
/// eigenvalues kept.
fn hessenberg(h: &mut [Vec<C>]) {
    let n = h.len();
    for k in 0..n.saturating_sub(2) {
        let alpha = (k + 1..n).map(|i| h[i][k].norm_sqr()).sum::<f64>().sqrt();
        if alpha == 0.0 {
            continue;
        }
        let x0 = h[k + 1][k];
        let phase = if x0.norm() == 0.0 {
            C::new(1.0, 0.0)
        } else {
            x0 / x0.norm()
        };
        let mut v: Vec<C> = (k + 1..n).map(|i| h[i][k]).collect();
        v[0] += phase * alpha;
        let norm = v.iter().map(|z| z.norm_sqr()).sum::<f64>().sqrt();
        if norm == 0.0 {
            continue;
        }
        for z in &mut v {
            *z /= norm;
        }
        // H ← (I − 2 v v*) H (I − 2 v v*).
        for j in 0..n {
            let dot: C = (0..v.len()).map(|i| v[i].conj() * h[k + 1 + i][j]).sum();
            for i in 0..v.len() {
                h[k + 1 + i][j] -= v[i] * dot * 2.0;
            }
        }
        for row in h.iter_mut() {
            let dot: C = (0..v.len()).map(|i| row[k + 1 + i] * v[i]).sum();
            for i in 0..v.len() {
                row[k + 1 + i] -= dot * v[i].conj() * 2.0;
            }
        }
    }
}

/// One shifted QR sweep over the block `lo..=hi` of the Hessenberg `h`:
/// `H − μI = QR`, then `RQ + μI`, by Givens rotations.
fn qr_step(h: &mut [Vec<C>], lo: usize, hi: usize, mu: C) {
    for k in lo..=hi {
        h[k][k] -= mu;
    }
    let mut rotations = Vec::with_capacity(hi - lo);
    for k in lo..hi {
        let (x, y) = (h[k][k], h[k + 1][k]);
        let r = (x.norm_sqr() + y.norm_sqr()).sqrt();
        let (c, s) = if r == 0.0 {
            (C::new(1.0, 0.0), C::new(0.0, 0.0))
        } else {
            (x / r, y / r)
        };
        for j in k..=hi {
            let (a, b) = (h[k][j], h[k + 1][j]);
            h[k][j] = c.conj() * a + s.conj() * b;
            h[k + 1][j] = -s * a + c * b;
        }
        rotations.push((c, s));
    }
    for (k, (c, s)) in (lo..hi).zip(rotations) {
        for row in h.iter_mut().take((k + 2).min(hi) + 1).skip(lo) {
            let (a, b) = (row[k], row[k + 1]);
            row[k] = a * c + b * s;
            row[k + 1] = -a * s.conj() + b * c.conj();
        }
    }
    for k in lo..=hi {
        h[k][k] += mu;
    }
}

/// `values` in order of magnitude, then of real part, then the one of
/// positive imaginary part first, numbers within roundoff taken as equal.
fn sort_by_magnitude(values: &mut [C], scale: f64) {
    let tol = 1e-10 * scale;
    let before = |x: &C, y: &C| {
        if (x.norm() - y.norm()).abs() > tol {
            return x.norm() < y.norm();
        }
        if (x.re - y.re).abs() > tol {
            return x.re < y.re;
        }
        x.im > y.im + tol
    };
    // Insertion sort: stable, and the order is no total one.
    for i in 1..values.len() {
        let mut j = i;
        while j > 0 && before(&values[j], &values[j - 1]) {
            values.swap(j, j - 1);
            j -= 1;
        }
    }
}

/// A basis of the null space of `a − λI`, each vector of unit length.
fn null_space(n: usize, a: &[C], lambda: C, scale: f64) -> Vec<Vec<C>> {
    let mut m: Vec<Vec<C>> = (0..n)
        .map(|i| {
            (0..n)
                .map(|j| a[i * n + j] - if i == j { lambda } else { C::new(0.0, 0.0) })
                .collect()
        })
        .collect();
    let tol = 1e-9 * scale;
    let mut pivots: Vec<usize> = Vec::new();
    let mut row = 0;
    for col in 0..n {
        if row == n {
            break;
        }
        let (best, size) = (row..n)
            .map(|i| (i, m[i][col].norm()))
            .fold((row, -1.0), |b, x| if x.1 > b.1 { x } else { b });
        if size <= tol {
            for r in m.iter_mut().skip(row) {
                r[col] = C::new(0.0, 0.0);
            }
            continue;
        }
        m.swap(row, best);
        let p = m[row][col];
        for x in m[row].iter_mut() {
            *x /= p;
        }
        for i in 0..n {
            if i != row {
                let factor = m[i][col];
                if factor.norm() != 0.0 {
                    for j in 0..n {
                        let sub = factor * m[row][j];
                        m[i][j] -= sub;
                    }
                }
            }
        }
        pivots.push(col);
        row += 1;
    }
    (0..n)
        .filter(|c| !pivots.contains(c))
        .map(|free| {
            let mut v = vec![C::new(0.0, 0.0); n];
            v[free] = C::new(1.0, 0.0);
            for (r, &p) in pivots.iter().enumerate() {
                v[p] = -m[r][free];
            }
            let norm = v.iter().map(|z| z.norm_sqr()).sum::<f64>().sqrt();
            let turn = to_positive(&v);
            v.into_iter().map(|z| z * turn / norm).collect()
        })
        .collect()
}

/// The factor of size 1 that makes the largest entry of `v`, the first of
/// those equal up to rounding, real and positive: which multiple of an
/// eigenvector is given (eigenDecomposition.sign, #4826).
fn to_positive(v: &[C]) -> C {
    let largest = v.iter().fold(C::new(0.0, 0.0), |best, &z| {
        if z.norm() > best.norm() * (1.0 + 1e-9) {
            z
        } else {
            best
        }
    });
    // A real one's exactly, with no roundoff.
    match (largest.norm(), largest.im) {
        (0.0, _) => C::new(1.0, 0.0),
        (_, 0.0) => C::new(largest.re.signum(), 0.0),
        (size, _) => largest.conj() / size,
    }
}

/// `v` with roundoff cleared: an imaginary part negligible beside the
/// vector's length dropped, and every one when the vector is real.
fn clean(v: Vec<C>, real: bool) -> Vec<C> {
    v.into_iter()
        .map(|z| {
            if real || z.im.abs() <= 1e-14 {
                C::new(z.re, 0.0)
            } else {
                z
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn real(n: usize, xs: &[f64]) -> (Vec<C>, Vec<Vec<C>>) {
        let a: Vec<C> = xs.iter().map(|&x| C::new(x, 0.0)).collect();
        decompose(n, &a).unwrap()
    }

    #[test]
    fn a_symmetric_and_a_rotation() {
        let (values, vectors) = real(2, &[1.0, 2.0, 2.0, 1.0]);
        assert!((values[0].re + 1.0).abs() < 1e-14 && (values[1].re - 3.0).abs() < 1e-14);
        assert!((vectors[0][1].re / vectors[0][0].re + 1.0).abs() < 1e-14);
        // Of equal entries the first is positive.
        assert!(vectors[0][0].re > 0.0 && vectors[1][0].re > 0.0);
        let (values, vectors) = real(2, &[1.0, 2.0, -2.0, 1.0]);
        assert!((values[0] - C::new(1.0, 2.0)).norm() < 1e-14);
        assert!((values[1] - C::new(1.0, -2.0)).norm() < 1e-14);
        let ratio = vectors[0][1] / vectors[0][0];
        assert!((ratio - C::new(0.0, 1.0)).norm() < 1e-14);
    }

    #[test]
    fn three_by_three_and_a_defective_one() {
        let (values, vectors) = real(3, &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0]);
        assert!(values[0].norm() < 1e-13);
        assert!((values[1].re - (-1.5 * (33f64.sqrt() - 5.0))).abs() < 1e-13);
        assert!((values[2].re - 1.5 * (5.0 + 33f64.sqrt())).abs() < 1e-13);
        assert!((vectors[0][0].re / vectors[0][1].re + 0.5).abs() < 1e-13);
        let (values, vectors) = real(2, &[0.9, 0.1, 0.0, 0.9]);
        assert_eq!(values, vec![C::new(0.9, 0.0), C::new(0.9, 0.0)]);
        assert_eq!(vectors, vec![vec![C::new(1.0, 0.0), C::new(0.0, 0.0)]]);
    }
}
