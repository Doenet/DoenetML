//! A line's equation read in the tick (ADR 0083): the coefficients of
//! `a x + b y + c = 0` an equation holds, as a `<line>` whose equation is
//! a math value (`<line>$mathInput</line>`) reads them.

use std::collections::HashMap;

use math_expressions as me;
use me::Expr;

use super::Handle;
use super::engine::{Engine, has_blank};

impl Engine {
    /// The coefficients `[a, b, c]` of `a vx + b vy + c = 0` that the
    /// equation `h` holds: one `=` between two sides whose difference is
    /// linear in `vx` and `vy`. With another free symbol (`y = m x + b`)
    /// each is math, a symbolic number, as the current core's are (#4066).
    /// `None` for anything else, which a line reads as no equation.
    pub fn line_coeffs(&mut self, h: Handle, vx: &str, vy: &str) -> Option<[f64; 3]> {
        let Expr::Relation { operands, ops } = self.expr(h) else {
            return None;
        };
        let ([lhs, rhs], [me::expr::RelOp::Eq]) = (&operands[..], &ops[..]) else {
            return None;
        };
        // `0 = a x + b y + c`, the form a line's equation is written in,
        // keeps its coefficients, as one written in the tag does.
        let zero = |e: &Expr| {
            me::evaluate_fast_f64(e, &HashMap::new()).is_some_and(|z| z.re == 0.0 && z.im == 0.0)
        };
        let diff = if zero(lhs) && !zero(rhs) {
            rhs.clone()
        } else {
            Expr::Add(vec![lhs.clone(), Expr::Neg(Box::new(rhs.clone()))])
        };
        if has_symbol_besides(&diff, vx, vy) {
            let of = symbolic_coeffs(&diff, vx, vy)?.map(|e| me::simplify(&me::expand(&e)));
            if of[..2].iter().all(zero) || of.iter().any(has_blank) {
                return None;
            }
            return Some(of.map(|e| self.number_or_symbolic(e)));
        }
        let at = |x: f64, y: f64| -> Option<f64> {
            let bindings = HashMap::from([(vx.to_string(), x), (vy.to_string(), y)]);
            let z = me::evaluate_fast_f64(&diff, &bindings)?;
            (z.im.abs() <= 1e-12 * z.re.abs().max(1.0) && z.re.is_finite()).then_some(z.re)
        };
        let c = at(0.0, 0.0)?;
        let a = at(1.0, 0.0)? - c;
        let b = at(0.0, 1.0)? - c;
        // Linear: the plane through those three values holds elsewhere too.
        for (x, y) in [(2.5, -1.25), (-3.0, 7.0), (0.375, 4.5)] {
            let want = a * x + b * y + c;
            let got = at(x, y)?;
            let scale = want.abs().max(got.abs()).max(1.0);
            if (got - want).abs() > 1e-9 * scale {
                return None;
            }
        }
        Some([a, b, c])
    }
}

/// Whether `e` has a symbol other than `vx` and `vy` that is no named
/// constant.
fn has_symbol_besides(e: &Expr, vx: &str, vy: &str) -> bool {
    match e {
        Expr::Sym(_) => {
            *e != Expr::sym(vx)
                && *e != Expr::sym(vy)
                && me::evaluate_fast_f64(e, &HashMap::new()).is_none_or(|z| z.re.is_nan())
        }
        _ => (e.children().into_iter()).any(|x| has_symbol_besides(x, vx, vy)),
    }
}

/// The coefficients `[a, b, c]` of `e` as `a vx + b vy + c`, or None where it
/// is not linear in them.
fn symbolic_coeffs(e: &Expr, vx: &str, vy: &str) -> Option<[Expr; 3]> {
    let [x, y] = [vx, vy].map(Expr::sym);
    fn holds(e: &Expr, v: &Expr) -> bool {
        e == v || e.children().into_iter().any(|c| holds(c, v))
    }
    let free = |e: &Expr| !holds(e, &x) && !holds(e, &y);
    let int = |n: i64| Expr::int(n);
    Some(match e {
        _ if *e == x => [int(1), int(0), int(0)],
        _ if *e == y => [int(0), int(1), int(0)],
        _ if free(e) => [int(0), int(0), e.clone()],
        Expr::Neg(a) => symbolic_coeffs(a, vx, vy)?.map(|k| Expr::Neg(Box::new(k))),
        Expr::Add(terms) => {
            let each = (terms.iter())
                .map(|t| symbolic_coeffs(t, vx, vy))
                .collect::<Option<Vec<_>>>()?;
            std::array::from_fn(|k| Expr::Add(each.iter().map(|t| t[k].clone()).collect()))
        }
        // One factor holds them; the rest multiply its coefficients.
        Expr::Mul(factors) => {
            let mut holding = (0..factors.len()).filter(|&i| !free(&factors[i]));
            let at = holding.next().filter(|_| holding.next().is_none())?;
            symbolic_coeffs(&factors[at], vx, vy)?.map(|k| {
                let mut product = factors.clone();
                product[at] = k;
                Expr::Mul(product)
            })
        }
        Expr::Div(a, b) if free(b) => {
            symbolic_coeffs(a, vx, vy)?.map(|k| Expr::Div(Box::new(k), b.clone()))
        }
        _ => return None,
    })
}
