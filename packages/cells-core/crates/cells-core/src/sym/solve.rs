//! `<solveEquations>`: the numerical solutions of one equation in one
//! variable, as the current core's `SolveEquations.js` searches them: the
//! equation `lhs = rhs` read as `lhs - rhs`, sampled on a grid of
//! `numDiscretizationPoints` steps from `minVar` to `maxVar` (−10 to 10
//! when not given) and one step beyond each end, a point added where the
//! value turns from finite to not, then a root wherever the value changes
//! sign (Brent's `fzero`), is 0, or dips toward 0 at a local extremum
//! (`fminbr` to `1e-10`). The solutions outside the range are dropped.

use crate::order::InOrder as _;
use std::collections::HashMap;

use math_expressions as me;
use me::Expr;
use me::expr::SeqKind;
use num_complex::Complex64;

use super::brent::{fminbr_to, fzero};
use super::engine::{has_blank, number};
use super::extrema::real_at;

/// The solutions of `equation` in `var`, in order, as a list of numbers:
/// none when it is no equation of two sides, holds a blank, or the range
/// is empty.
pub(crate) fn solutions(equation: &Expr, var: &str, range: [f64; 2], steps: f64) -> Expr {
    let found = match equation {
        Expr::Relation { operands, ops } if ops.as_slice() == [me::RelOp::Eq] => {
            let difference = Expr::Add(vec![
                operands[0].clone(),
                Expr::Neg(Box::new(operands[1].clone())),
            ]);
            let f = me::subscripts_to_strings(&difference);
            if has_blank(&f) {
                Vec::new()
            } else {
                match letters(&f, var) {
                    letters if letters.is_empty() => search(&f, var, range, steps),
                    letters => whatever_the_letters_are(&f, var, &letters, range, steps),
                }
            }
        }
        _ => Vec::new(),
    };
    Expr::Seq(SeqKind::List, found.into_iter().map(number).collect())
}

/// The letters of `e` that have no value: its symbols, but for `var`, the
/// numbers `pi`, `e` and `i`, and the names of functions applied.
fn letters(e: &Expr, var: &str) -> Vec<String> {
    fn walk(e: &Expr, var: &str, found: &mut Vec<String>) {
        match e {
            Expr::Sym(s) => {
                let name = s.name();
                if name != var && !matches!(&*name, "pi" | "e" | "i") {
                    found.push(name.to_string());
                }
            }
            Expr::Apply(head, args) => {
                // `f^2(x)` and `log_2(x)` hold more than a name there.
                if !matches!(&**head, Expr::Sym(_)) {
                    head.children()
                        .into_iter()
                        .skip(1)
                        .for_each(|x| walk(x, var, found));
                }
                args.iter().for_each(|x| walk(x, var, found));
            }
            _ => e.children().into_iter().for_each(|x| walk(x, var, found)),
        }
    }
    let mut found = Vec::new();
    walk(e, var, &mut found);
    found.order();
    found.dedup();
    found
}

/// The solutions of `e = 0` in `var` that don't depend on its `letters`,
/// which have no value (solveEquations.solutions, #5509): those found
/// alike with each of two choices of numbers for them. `ab = 0` has the
/// solution 0 in `b`, and `x^2 - a = 0` none in `x`.
fn whatever_the_letters_are(
    e: &Expr,
    var: &str,
    letters: &[String],
    range: [f64; 2],
    steps: f64,
) -> Vec<f64> {
    // Positive, so that a root or a logarithm of one has a value, and in no
    // simple relation to one another or to the grid.
    let mut found = [0.734_518_923_1, 1.618_293_754_7].map(|scale: f64| {
        let values = letters
            .iter()
            .enumerate()
            .map(|(k, name)| {
                (
                    name.clone(),
                    number(scale * crate::fmath::powf(k as f64 + 1.0, scale)),
                )
            })
            .collect();
        search(&me::substitute(e, &values), var, range, steps)
    });
    let [first, second] = &mut found;
    first.retain(|x| {
        second
            .iter()
            .any(|y| (x - y).abs() <= 1e-9 * (1.0 + x.abs()))
    });
    std::mem::take(first)
}

/// Whether `equation` holds something with no numeric value, whatever its
/// letters are: a subscript that is no name (`x_(2t)`,
/// solveEquations.not-solvable, #5510).
pub(crate) fn cannot_be_evaluated(equation: &Expr) -> bool {
    fn subscripted(e: &Expr) -> bool {
        match e {
            // A logarithm of a base, `log_2(x)`, has one.
            Expr::Apply(head, args) => {
                let head = match &**head {
                    Expr::Index(f, base) if matches!(&**f, Expr::Sym(_)) => base,
                    head => head,
                };
                subscripted(head) || args.iter().any(subscripted)
            }
            Expr::Index(..) => true,
            _ => e.children().into_iter().any(subscripted),
        }
    }
    matches!(equation, Expr::Relation { operands, ops }
        if ops.as_slice() == [me::RelOp::Eq]
            && operands.iter().any(|e| subscripted(&me::subscripts_to_strings(e))))
}

/// The search of `SolveEquations.js` over `e` in `var`.
fn search(e: &Expr, var: &str, [min, max]: [f64; 2], steps: f64) -> Vec<f64> {
    let mut env: HashMap<String, Complex64> = HashMap::with_capacity(1);
    let mut f = |x: f64| real_at(e, &mut env, var, x);
    let min = if min.is_finite() { min } else { -10.0 };
    let max = if max.is_finite() { max } else { 10.0 };
    if min > max {
        return Vec::new();
    }
    // The grid: `steps` steps from `min` to `max` (the current core's loop
    // makes none past the first and last points when `steps` is under 2),
    // then one step beyond each end.
    let mut xs = vec![min];
    let delta = (max - min) / steps;
    let mut step = 1.0;
    while step < steps {
        xs.push(min + step * delta);
        step += 1.0;
    }
    xs.push(max);
    let first = 2.0 * xs[0] - xs[1];
    let last = 2.0 * xs[xs.len() - 1] - xs[xs.len() - 2];
    xs.insert(0, first);
    xs.push(last);
    let mut ys: Vec<f64> = xs.iter().map(|&x| f(x)).collect();

    // Where the value turns from finite to not, the last finite point
    // before it, found by bisection to machine precision.
    let (mut last_x, mut last_f) = (xs[0], ys[0]);
    let mut ind = 0;
    while ind < xs.len() {
        let (this_x, this_f) = (xs[ind], ys[ind]);
        if !this_f.is_finite() || !last_f.is_finite() {
            let bracket = if this_f.is_finite() {
                Some((this_x, last_x))
            } else if last_f.is_finite() {
                Some((last_x, this_x))
            } else {
                None
            };
            if let Some((mut finite_x, mut non_finite_x)) = bracket {
                loop {
                    let mid = (finite_x + non_finite_x) / 2.0;
                    if mid == finite_x || mid == non_finite_x {
                        break;
                    }
                    if f(mid).is_finite() {
                        finite_x = mid;
                    } else {
                        non_finite_x = mid;
                    }
                }
                if finite_x != this_x && finite_x != last_x {
                    xs.insert(ind, finite_x);
                    ys.insert(ind, f(finite_x));
                }
            }
        }
        last_x = this_x;
        last_f = this_f;
        ind += 1;
    }

    let mut found: Vec<f64> = Vec::new();
    let (mut last_x, mut last_f) = (xs[0], ys[0]);
    if last_f == 0.0 {
        found.push(last_x);
    }
    for ind in 1..xs.len() {
        let (mut this_x, mut this_f) = (xs[ind], ys[ind]);
        if this_f == 0.0 {
            let mut added = false;
            // Whether it changes sign through the zero.
            if ind < xs.len() - 1 {
                let (mut next_x, mut next_f) = (xs[ind + 1], ys[ind + 1]);
                let (original_last_x, original_last_f) = (last_x, last_f);
                if last_f * next_f > 0.0 {
                    // It does not across the cells: look closer to the
                    // zero for an interval where it does.
                    for _ in 0..10 {
                        last_x = 0.1 * last_x + 0.9 * this_x;
                        next_x = 0.1 * next_x + 0.9 * this_x;
                        last_f = f(last_x);
                        next_f = f(next_x);
                        if last_f * next_f < 0.0 {
                            if last_f * original_last_f < 0.0 {
                                // It changes sign again before the zero.
                                found.push(fzero(&mut f, [original_last_x, last_x]));
                                found.push(this_x);
                            } else {
                                if !found.contains(&this_x) {
                                    found.push(this_x);
                                }
                                this_x = next_x;
                                this_f = next_f;
                            }
                            added = true;
                            break;
                        }
                    }
                }
            }
            if !added && !found.contains(&this_x) {
                found.push(this_x);
            }
        } else if this_f * last_f < 0.0 {
            found.push(fzero(&mut f, [last_x, this_x]));
        } else if last_f != 0.0 && ind < xs.len() - 1 {
            // A local extremum that may reach 0.
            let (next_x, next_f) = (xs[ind + 1], ys[ind + 1]);
            if (last_f - this_f) * (next_f - this_f) > 0.0
                && ((this_f > 0.0 && last_f > this_f) || (this_f < 0.0 && last_f < this_f))
            {
                let sign = if last_f > this_f { 1.0 } else { -1.0 };
                let mut flip = |x: f64| sign * f(x);
                if let Some(m) = fminbr_to(&mut flip, [last_x, next_x], 1e-10) {
                    let extremum_x = m.x;
                    let extremum_f = f(extremum_x);
                    if extremum_f * last_f < 0.0 {
                        found.push(fzero(&mut f, [last_x, extremum_x]));
                        this_x = extremum_x;
                        this_f = extremum_f;
                    } else if extremum_f == 0.0 {
                        found.push(extremum_x);
                    }
                }
            }
        }
        last_x = this_x;
        last_f = this_f;
    }
    // The points beyond the range found nothing to keep.
    found.retain(|&x| x >= min && x <= max);
    found
}
