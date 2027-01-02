//! What a formula is worth, as the math crate says it
//! ([`math_expressions::eval_numeric::formula`]): the one evaluator, with the
//! rules a DoenetML document means a formula by.

use super::engine::{cell_leaves, leaf_of};
use crate::index::CellIdx;
use math_expressions::Expr;
use math_expressions::eval_numeric::formula::{Formula, Missing, NotAFormula, Rules, Scratch};

/// A formula as written, a missing value in it making it missing.
pub(crate) const RULES: Rules = Rules {
    missing: Some(Missing {
        is: crate::program::is_missing,
        value: crate::program::MISSING,
    }),
    ..Rules::AS_WRITTEN
};

/// `e`, a formula of the variables `names`.
pub(crate) fn compile(e: &Expr, names: &[&str]) -> Result<Formula, NotAFormula> {
    Formula::compile(e, names, RULES)
}

/// What `e` is worth, its variable at a value: the missing value of a formula
/// with a blank in it, which a number cannot hold (VALUES-2.3, ADR 0046), and
/// `NaN` where it has no value.
pub(crate) fn value(e: &Expr, var: Option<(&str, f64)>) -> f64 {
    let (name, at) = var.unzip();
    match compile(e, name.as_slice()) {
        Ok(f) => f.eval(at.as_slice(), &mut Scratch::default()).val,
        Err(NotAFormula::Blank) => crate::program::MISSING,
        Err(_) => f64::NAN,
    }
}

/// A formula of one variable, for a search that asks for its value at many
/// places, one after the other.
pub(crate) struct OfOne {
    /// None where it is no formula, and so has no value anywhere.
    formula: Option<Formula>,
    scratch: Scratch,
}

impl OfOne {
    pub(crate) fn new(e: &Expr, var: &str) -> OfOne {
        OfOne {
            formula: compile(e, &[var]).ok(),
            scratch: Scratch::default(),
        }
    }

    /// Its value at `x`, `NaN` where it has none.
    pub(crate) fn at(&mut self, x: f64) -> f64 {
        match &self.formula {
            Some(f) if !x.is_nan() => f.eval(&[x], &mut self.scratch).val,
            _ => f64::NAN,
        }
    }

    /// Its value at each of `xs`.
    pub(crate) fn at_each(&mut self, xs: &[f64]) -> Vec<f64> {
        let mut out = vec![f64::NAN; xs.len()];
        if let Some(f) = &self.formula {
            f.eval_many(&[f64::NAN], 0, xs, &mut out, &mut self.scratch);
        }
        out
    }
}

/// A curve: a formula of one variable and of cells that hold numbers,
/// compiled when the document is built and evaluated at many points.
#[derive(Debug, Clone)]
pub struct Curve {
    formula: Formula,
    /// The cells it reads.
    pub params: Vec<CellIdx>,
}

impl Curve {
    /// `e` with `var` as the variable. None where it has no value on its own:
    /// it reads a math cell, whose shape changes at tick time, or the math
    /// crate has no value for it.
    pub(super) fn compile(e: &Expr, var: &str) -> Option<Curve> {
        let mut params = Vec::new();
        for (cell, math) in cell_leaves(e) {
            if math {
                return None;
            }
            params.push(CellIdx::new(cell));
        }
        let leaves: Vec<String> = params.iter().map(|c| format!("cellN{}", c.get())).collect();
        let names: Vec<&str> = std::iter::once(var)
            .chain(leaves.iter().map(String::as_str))
            .collect();
        debug_assert!(leaves.iter().all(|l| leaf_of(l).is_some()));
        let formula = compile(e, &names).ok()?;
        Some(Curve { formula, params })
    }

    /// Its value at each of `xs`, into `out`. `inputs` holds a place for the
    /// variable, then the values of [`Self::params`].
    pub fn eval_many(&self, inputs: &[f64], xs: &[f64], out: &mut [f64], scratch: &mut Scratch) {
        self.formula.eval_many(inputs, 0, xs, out, scratch);
    }
}

#[cfg(test)]
mod tests {
    use crate::sym::{Engine, Tree};

    fn sample(text: &str, params: &[f64], xs: &[f64]) -> Vec<f64> {
        let mut engine = Engine::new();
        let tree: Tree<u32> = engine.parse_tree(text).unwrap();
        let h = engine.import(&tree);
        let curve = engine.curve(h, "x").unwrap();
        let mut out = vec![0.0; xs.len()];
        let inputs: Vec<f64> = [f64::NAN].iter().chain(params).copied().collect();
        curve.eval_many(&inputs, xs, &mut out, &mut Default::default());
        out
    }

    #[test]
    fn evaluates_columns() {
        assert_eq!(
            sample("3x^2 - 2x + 1", &[], &[0.0, 1.0, 2.0]),
            vec![1.0, 2.0, 9.0]
        );
        assert_eq!(
            sample("cellN7 x + cellN9", &[2.0, 5.0], &[0.0, 1.0, 3.0]),
            vec![5.0, 7.0, 11.0]
        );
        let s = sample("sin(x)^2 + cos(x)^2", &[], &[0.3, 1.7]);
        assert!(s.iter().all(|v| (v - 1.0).abs() < 1e-12));
        assert!(sample("x + y", &[], &[1.0])[0].is_nan());
        // A power is a value's: a negative number's real odd root, and no
        // value to the power 0 (#5840).
        let s = sample("x^(2/3)", &[], &[-8.0, 8.0]);
        assert!(s.iter().all(|v| (v - 4.0).abs() < 1e-12), "{s:?}");
        assert!((sample("x^(1/3)", &[], &[-8.0])[0] + 2.0).abs() < 1e-12);
        let s = sample("sqrt(x)^0", &[], &[-1.0, 4.0]);
        assert!(s[0].is_nan() && s[1] == 1.0, "{s:?}");
        // A missing parameter's curve is missing, not one with no value.
        let s = sample("x + cellN7", &[crate::program::MISSING], &[1.0]);
        assert!(crate::program::is_missing(s[0]));
    }

    #[test]
    fn a_math_leaf_does_not_compile() {
        let mut engine = Engine::new();
        let h = engine.import(&Tree::Cell {
            cell: 3u32,
            math: true,
        });
        assert!(engine.curve(h, "x").is_none());
    }
}
