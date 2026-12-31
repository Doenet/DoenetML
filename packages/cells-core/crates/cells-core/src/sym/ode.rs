//! A system of first-order ODEs' numerical solution (`<odeSystem>`, ADR
//! 0118): one component of it is a math value, a marker the engine
//! recognizes wherever it evaluates an expression numerically, so a
//! `<function>`, an `<evaluate>` and a curve's samples read it as the
//! current core's `numericalSolutions` (`ODESystem.js`).
//!
//! The marker is `odeSolution(k, (t0, chunkSize, tolerance,
//! maxIterations, t, (x, ..), (f, ..), (x0, ..)))`: the component `k`
//! (from 0) of the system in its second argument. The engine integrates
//! the system lazily, as the current core does: Dormand-Prince chunks of
//! `chunkSize` from `t0`, each started where the last ended, as far as a
//! value is asked; a chunk that stops early (it hit `maxIterations`, or
//! the state blew up) ends the solution there, and every later time is
//! NaN. The integrator is math-expressions' `solve_ode_exprs`, the one
//! the current core calls through wasm.

use std::collections::HashMap;

use math_expressions as me;
use me::Expr;
use me::expr::SeqKind;

use super::engine::number;
use super::{Display, Engine, Handle};
use crate::program::ODE_FIXED;
use crate::program::texts::{KIND_MATH, kind_at};

/// The head of the marker: a function symbol no parse makes (it is never
/// split into letters, being built, not read).
pub(crate) const HEAD: &str = "odeSolution";

/// A system, as its marker's second argument names it.
#[derive(Debug, Clone)]
pub(crate) struct System {
    t0: f64,
    chunk: f64,
    tol: f64,
    max_iter: f64,
    ind: Option<String>,
    vars: Vec<Option<String>>,
    rhs: Vec<Expr>,
    x0: Vec<f64>,
}

/// What of a system has been integrated: its chunks, in order, and the
/// time it stopped at when one stopped early.
#[derive(Default)]
pub(crate) struct Integration {
    chunks: Vec<me::OdeSolution>,
    ends: Vec<Vec<f64>>,
    max_time: Option<f64>,
}

/// Every system the engine has integrated, by its marker's second
/// argument.
#[derive(Default)]
pub(crate) struct Cache(HashMap<Expr, Integration>);

impl Clone for Cache {
    /// A copy integrates again what it is asked: a chunk is no value.
    fn clone(&self) -> Self {
        Cache::default()
    }
}

/// The marker of component `k` of `system` (`t0`, `chunkSize`,
/// `tolerance`, `maxIterations`, the independent variable, the
/// variables, the right-hand sides and the initial conditions).
#[allow(clippy::too_many_arguments)]
pub(crate) fn marker(
    k: usize,
    t0: f64,
    chunk: f64,
    tol: f64,
    max_iter: f64,
    ind: Option<String>,
    vars: &[Option<String>],
    rhs: Vec<Expr>,
    x0: &[f64],
) -> Expr {
    let sym = |s: &Option<String>| match s {
        Some(s) => Expr::Sym(me::Sym::new(s)),
        None => Expr::Blank,
    };
    let tuple = |xs: Vec<Expr>| Expr::Seq(SeqKind::Tuple, xs);
    let system = tuple(vec![
        number(t0),
        number(chunk),
        number(tol),
        number(max_iter),
        sym(&ind),
        tuple(vars.iter().map(sym).collect()),
        tuple(rhs),
        tuple(x0.iter().map(|&v| number(v)).collect()),
    ]);
    Expr::Apply(
        Box::new(Expr::Sym(me::Sym::new(HEAD))),
        vec![number(k as f64), system],
    )
}

/// The component and the system a marker names; none for any other
/// expression.
pub(crate) fn of(e: &Expr) -> Option<(usize, &Expr)> {
    let Expr::Apply(head, args) = e else {
        return None;
    };
    let Expr::Sym(s) = head.as_ref() else {
        return None;
    };
    if s.name() != HEAD {
        return None;
    }
    let [Expr::Num(k), system @ Expr::Seq(SeqKind::Tuple, _)] = &args[..] else {
        return None;
    };
    Some((k.to_f64() as usize, system))
}

/// Whether `v` is the missing value.
fn is_missing(v: f64) -> bool {
    v.to_bits() == crate::program::MISSING.to_bits()
}

/// The number `e` is, NaN when none.
fn num(e: &Expr) -> f64 {
    match e {
        Expr::Num(n) => n.to_f64(),
        Expr::Const(me::MathConst::Inf) => f64::INFINITY,
        Expr::Const(me::MathConst::NegInf) => f64::NEG_INFINITY,
        _ => f64::NAN,
    }
}

impl System {
    /// The system a marker's second argument names.
    fn read(e: &Expr) -> Option<System> {
        let Expr::Seq(SeqKind::Tuple, parts) = e else {
            return None;
        };
        let [t0, chunk, tol, max_iter, ind, vars, rhs, x0] = &parts[..] else {
            return None;
        };
        let items = |e: &Expr| match e {
            Expr::Seq(SeqKind::Tuple, xs) => Some(xs.clone()),
            _ => None,
        };
        let name = |e: &Expr| match e {
            Expr::Sym(s) => Some(s.name()),
            _ => None,
        };
        Some(System {
            t0: num(t0),
            chunk: num(chunk),
            tol: num(tol),
            max_iter: num(max_iter),
            ind: name(ind),
            vars: items(vars)?.iter().map(name).collect(),
            rhs: items(rhs)?,
            x0: items(x0)?.iter().map(num).collect(),
        })
    }

    /// Whether its right-hand sides make a function, as the current
    /// core's `numericalRHSf` decides: its variables are symbols, none
    /// the independent variable, no two the same.
    fn valid(&self) -> bool {
        let Some(ind) = &self.ind else {
            return false;
        };
        let Some(vars) = self.vars.iter().cloned().collect::<Option<Vec<String>>>() else {
            return false;
        };
        let mut seen = std::collections::HashSet::new();
        !vars.contains(ind)
            && vars.iter().all(|v| seen.insert(v.clone()))
            && self.rhs.len() == vars.len()
            && !self.rhs.is_empty()
    }

    /// One chunk from `t` to `t + chunk`, started at `y0`; none when the
    /// right-hand sides read a symbol that is no variable (the current
    /// core's function then has no value anywhere past `t0`).
    fn integrate(&self, t: f64, y0: &[f64]) -> Option<me::OdeSolution> {
        let ind = self.ind.clone()?;
        let vars: Vec<String> = self.vars.iter().flatten().cloned().collect();
        let max = if self.max_iter.is_finite() && self.max_iter >= 1.0 {
            self.max_iter as usize
        } else {
            1
        };
        me::solve_ode_exprs(&self.rhs, &ind, &vars, t, t + self.chunk, y0, self.tol, max)
    }
}

impl Cache {
    /// Component `k` of `system` (a marker's second argument) at `t`, as
    /// the current core's `numericalSolutions[k]` computes it.
    pub(crate) fn value(&mut self, k: usize, system: &Expr, t: f64) -> f64 {
        let Some(s) = System::read(system) else {
            return f64::NAN;
        };
        if k >= s.x0.len() || !t.is_finite() {
            return f64::NAN;
        }
        // At `t0`, its initial condition, whatever the equations.
        if t == s.t0 {
            return s.x0[k];
        }
        // A blank right-hand side, or one standing for a blank variable:
        // blank away from the start (VALUES-2.3, #5590).
        if s.rhs.iter().any(super::engine::has_blank) {
            return crate::program::MISSING;
        }
        if !s.valid() || !s.t0.is_finite() || s.x0.iter().any(|x| !x.is_finite()) {
            return f64::NAN;
        }
        let chunk = ((t - s.t0) / s.chunk).ceil() - 1.0;
        if chunk.is_nan() || chunk < 0.0 {
            // Not integrated backward, as the current core.
            return f64::NAN;
        }
        let chunk = chunk as usize;
        let state = self.0.entry(system.clone()).or_default();
        if state.max_time.is_none() && chunk >= state.chunks.len() {
            for i in state.chunks.len()..=chunk {
                let y0 = match i {
                    0 => s.x0.clone(),
                    _ => state.ends[i - 1].clone(),
                };
                let start = s.t0 + i as f64 * s.chunk;
                let Some(sol) = s.integrate(start, &y0) else {
                    state.max_time = Some(s.t0);
                    break;
                };
                let end = sol.last_t();
                state.ends.push(sol.last_y());
                state.chunks.push(sol);
                if end < (start + s.chunk) * (1.0 - 1e-6) {
                    state.max_time = Some(end);
                    break;
                }
            }
        }
        if state.max_time.is_some_and(|m| t > m) {
            return f64::NAN;
        }
        match state.chunks.get(chunk) {
            Some(sol) => sol.at(t).get(k).copied().unwrap_or(f64::NAN),
            None => f64::NAN,
        }
    }
}

/// An ODE system's operators' inputs ([`crate::program::SymKind::OdeSolution`]),
/// read by what each holds (`kinds`).
pub(crate) struct Inputs<'a> {
    /// How many equations.
    pub(crate) n: usize,
    /// What each input holds.
    pub(crate) kinds: u128,
    /// The inputs' values, in order.
    pub(crate) vals: &'a [f64],
}

impl Inputs<'_> {
    /// Input `i` as a math cell's handle; none for a number or a NaN.
    fn handle(&self, i: usize) -> Option<Handle> {
        let math = kind_at(self.kinds, i) == KIND_MATH;
        (math && !self.vals[i].is_nan()).then(|| Handle::from_value(self.vals[i]))
    }

    /// Input `i` as a number: an expression evaluated.
    fn number(&self, engine: &mut Engine, i: usize) -> f64 {
        match self.handle(i) {
            Some(h) => engine.evaluate(h, None),
            None if kind_at(self.kinds, i) == KIND_MATH => f64::NAN,
            None => self.vals[i],
        }
    }

    /// The name of the one symbol input `i` holds, flat (`x_1`).
    fn symbol(&self, engine: &Engine, i: usize) -> Option<String> {
        match engine.symbols(self.handle(i)?)?.as_slice() {
            [s] => Some(s.clone()),
            _ => None,
        }
    }

    fn var(&self, d: usize) -> usize {
        ODE_FIXED + d
    }

    fn rhs(&self, d: usize) -> usize {
        ODE_FIXED + self.n + d
    }

    fn ic(&self, d: usize) -> usize {
        ODE_FIXED + 2 * self.n + d
    }

    /// The initial conditions, each a math cell's handle or a number: a
    /// tuple among them is its entries, as the current core reads a
    /// list of them (`initialConditions="$(ode.initialConditions)"`).
    fn ics(&self, engine: &mut Engine) -> Vec<Result<Handle, f64>> {
        let mut out = Vec::with_capacity(self.n);
        for d in 0..self.n {
            let i = self.ic(d);
            match self.handle(i) {
                Some(h) if self.n > 1 => match engine.entries(h) {
                    Some(xs) => out.extend(xs.into_iter().map(Ok)),
                    None => out.push(Ok(h)),
                },
                Some(h) => out.push(Ok(h)),
                None if kind_at(self.kinds, i) == KIND_MATH => out.push(Err(f64::NAN)),
                None => out.push(Err(self.vals[i])),
            }
        }
        out.truncate(self.n);
        out
    }

    /// The marker of component `k` of the system (a handle's value).
    pub(crate) fn solution(&self, engine: &mut Engine, k: usize) -> f64 {
        // While what it is computed from is blank, it is (VALUES-2.3,
        // #5590): a blank start or initial condition everywhere, a blank
        // variable or right-hand side away from the start. A blank
        // `chunkSize`, `tolerance` or `maxIterations` is read as not
        // written (DIAGNOSTICS-2.8).
        let ics = self.ics(engine);
        let blank_ic = ics.iter().any(|ic| match *ic {
            Ok(h) => engine.is_blank(h),
            Err(v) => is_missing(v),
        });
        if self.is_blank_input(engine, 1) || blank_ic {
            return crate::program::MISSING;
        }
        let mut fixed = [1, 2, 3, 4].map(|i| self.number(engine, i));
        for (i, default) in [(2, 10.0), (3, 1e-6), (4, 1000.0)] {
            if self.is_blank_input(engine, i) {
                fixed[i - 1] = default;
            }
        }
        let blank_away = self.is_blank_input(engine, 0)
            || (0..self.n).any(|d| {
                self.is_blank_input(engine, self.var(d)) || self.is_blank_input(engine, self.rhs(d))
            });
        let ind = self.symbol(engine, 0);
        let vars: Vec<Option<String>> = (0..self.n)
            .map(|d| self.symbol(engine, self.var(d)))
            .collect();
        let rhs: Vec<Result<Handle, f64>> = (0..self.n)
            .map(|d| match blank_away {
                true => Ok(engine.blank()),
                false => self.handle(self.rhs(d)).ok_or(f64::NAN),
            })
            .collect();
        let x0: Vec<f64> = ics
            .into_iter()
            .map(|ic| match ic {
                Ok(h) => engine.evaluate(h, None),
                Err(v) => v,
            })
            .collect();
        engine
            .ode_marker(k, fixed, ind, &vars, &rhs, &x0)
            .to_value()
    }

    /// Whether input `i` is blank: a math cell holding the blank, or one
    /// holding no value, or a number cell holding the missing value.
    fn is_blank_input(&self, engine: &Engine, i: usize) -> bool {
        match self.handle(i) {
            Some(h) => engine.is_blank(h),
            None => {
                kind_at(self.kinds, i) == KIND_MATH && self.vals[i].is_nan()
                    || is_missing(self.vals[i])
            }
        }
    }

    /// The system's LaTeX, as the current core's `latex` writes it.
    pub(crate) fn latex(&self, engine: &mut Engine) -> String {
        let display = Display {
            digits: self.vals[6],
            decimals: self.vals[7],
            small_as_zero: self.vals[8],
            pad_zeros: self.vals[9] == 1.0,
            // Written bare or true, numbers positionally (INHERITANCE-1.8,
            // #5537).
            avoid_scientific_notation: self.vals[10] == 1.0,
            ..Display::default()
        };
        let latex_of = |engine: &mut Engine, i: usize| match self.handle(i) {
            Some(h) => engine.latex(h),
            None => String::new(),
        };
        // A value rounded for display: an expression, or a number.
        let shown = |engine: &mut Engine, i: usize| match self.handle(i) {
            Some(h) => engine.display_latex(h, &display),
            None if kind_at(self.kinds, i) == KIND_MATH => String::new(),
            None => display.number_latex(self.vals[i]),
        };
        let ind = latex_of(engine, 0);
        let mut lines = Vec::new();
        for d in 0..self.n {
            let var = latex_of(engine, self.var(d));
            let rhs = shown(engine, self.rhs(d));
            lines.push(format!("\\frac{{d{var}}}{{d{ind}}} &=  {rhs}\\notag"));
        }
        if self.vals[5] != 1.0 {
            let ics = self.ics(engine);
            let t0 = match self.handle(1) {
                Some(h) => engine.text(h),
                None => crate::document::table::format_number(self.vals[1]),
            };
            for (d, ic) in ics.iter().enumerate().take(self.n) {
                let var = latex_of(engine, self.var(d));
                let ic = match *ic {
                    Ok(h) => engine.display_latex(h, &display),
                    // A missing value shows as a blank (VALUES-1.2, #5560).
                    Err(v) if v.is_nan() => "\u{ff3f}".to_string(),
                    Err(v) => display.number_latex(v),
                };
                lines.push(format!("{var}({t0}) &= {ic}\\notag"));
            }
        }
        lines.join("\\\\")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exp_marker(chunk: f64, tol: f64, max_iter: f64) -> Expr {
        marker(
            0,
            0.0,
            chunk,
            tol,
            max_iter,
            Some("t".into()),
            &[Some("x".into())],
            vec![Expr::Sym(me::Sym::new("x"))],
            &[1.0],
        )
    }

    #[test]
    fn integrates_lazily_and_stops_at_max_iterations() {
        let mut cache = Cache::default();
        let m = exp_marker(10.0, 1e-6, 1000.0);
        let (k, system) = of(&m).unwrap();
        for t in [0.0, 1.0, 5.0, 10.0] {
            let v = cache.value(k, system, t);
            assert!(
                (v - crate::fmath::exp(t)).abs() <= 1e-6 * crate::fmath::exp(t).max(1.0),
                "{t}: {v}"
            );
        }
        // Past the second chunk's budget, as the current core's test.
        assert!(cache.value(k, system, 20.0).is_nan());
        let m = exp_marker(10.0, 1e-6, 2000.0);
        let (k, system) = of(&m).unwrap();
        let v = cache.value(k, system, 20.0);
        assert!(
            (v - crate::fmath::exp(20.0)).abs() <= 1e-6 * crate::fmath::exp(20.0),
            "{v}"
        );
        assert!(cache.value(k, system, -1.0).is_nan());
    }
}
