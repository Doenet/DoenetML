//! A compiled numeric program for sampling one expression at many values of
//! its variable. Built once, when the document is built, from an expression
//! whose cell leaves are all numbers: those leaves become parameters, read
//! from the cells on each run. The tape is a stack program evaluated a
//! column at a time: each op works on whole columns of `n` samples.

use super::Tree;
use crate::fmath;
use crate::index::CellIdx;

/// A function a tape applies to the top column.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Func {
    Sin,
    Cos,
    Tan,
    Exp,
    Ln,
    Sqrt,
    Abs,
}

/// One step of a tape, a stack machine over columns of values.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TapeOp {
    Const(f64),
    /// Parameter `i`: the value of cell `params[i]`.
    Param(u32),
    /// The variable.
    X,
    /// Pop `n` columns, push their sum (or product).
    Add(u32),
    Mul(u32),
    Sub,
    Div,
    Neg,
    Pow,
    Apply(Func),
}

/// An expression compiled to a stack program over one variable and the cells it
/// reads, to evaluate it at many points.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tape {
    pub ops: Vec<TapeOp>,
    /// Cells read as parameters, in [`Param`](TapeOp::Param) order.
    pub params: Vec<CellIdx>,
    /// Columns the stack needs at its deepest.
    pub depth: usize,
}

impl Tape {
    /// Compile `t` with `var` as the variable. `None` when the expression
    /// cannot be sampled numerically on its own: a math leaf (its shape
    /// changes at tick time) or a function the tape does not know.
    pub fn compile(t: &Tree<CellIdx>, var: &str) -> Option<Tape> {
        let mut tape = Tape::default();
        let mut depth = 0usize;
        tape.emit(t, var, &mut depth)?;
        Some(tape)
    }

    fn push(&mut self, op: TapeOp, depth: &mut usize, pops: usize) {
        self.ops.push(op);
        *depth = *depth - pops + 1;
        self.depth = self.depth.max(*depth);
    }

    fn emit(&mut self, t: &Tree<CellIdx>, var: &str, depth: &mut usize) -> Option<()> {
        match t {
            Tree::Num(v) => self.push(TapeOp::Const(*v), depth, 0),
            Tree::Sym(s) if s == var => self.push(TapeOp::X, depth, 0),
            Tree::Sym(s) => {
                // Any other free symbol makes the value undefined, as in the engine.
                let v = match s.as_str() {
                    "pi" => std::f64::consts::PI,
                    "e" => std::f64::consts::E,
                    _ => f64::NAN,
                };
                self.push(TapeOp::Const(v), depth, 0)
            }
            Tree::Cell { math: true, .. } => return None,
            Tree::Cell { cell, math: false } => {
                let i = match self.params.iter().position(|c| c == cell) {
                    Some(i) => i,
                    None => {
                        self.params.push(*cell);
                        self.params.len() - 1
                    }
                };
                self.push(TapeOp::Param(i as u32), depth, 0)
            }
            Tree::Add(ts) | Tree::Mul(ts) => {
                for k in ts {
                    self.emit(k, var, depth)?;
                }
                let n = ts.len();
                let op = if matches!(t, Tree::Add(_)) {
                    TapeOp::Add(n as u32)
                } else {
                    TapeOp::Mul(n as u32)
                };
                self.push(op, depth, n)
            }
            Tree::Sub(a, b) | Tree::Div(a, b) | Tree::Pow(a, b) => {
                self.emit(a, var, depth)?;
                self.emit(b, var, depth)?;
                let op = match t {
                    Tree::Sub(..) => TapeOp::Sub,
                    Tree::Div(..) => TapeOp::Div,
                    _ => TapeOp::Pow,
                };
                self.push(op, depth, 2)
            }
            Tree::Neg(a) => {
                self.emit(a, var, depth)?;
                self.push(TapeOp::Neg, depth, 1)
            }
            // A value with entries is no number to sample.
            Tree::Shape(..) | Tree::Written(_) => return None,
            Tree::Apply(f, a) => {
                let func = match f.as_str() {
                    "sin" => Func::Sin,
                    "cos" => Func::Cos,
                    "tan" => Func::Tan,
                    "exp" => Func::Exp,
                    "ln" | "log" => Func::Ln,
                    "sqrt" => Func::Sqrt,
                    "abs" => Func::Abs,
                    _ => return None,
                };
                self.emit(a, var, depth)?;
                self.push(TapeOp::Apply(func), depth, 1)
            }
            // A function of several arguments has no tape step.
            Tree::Call(..) | Tree::ApplyCell { .. } => return None,
        }
        Some(())
    }

    /// Evaluate at every `xs[i]` into `out[i]`, with parameter `i` equal to
    /// `params[i]`. `stack` is scratch, resized as needed.
    pub fn eval_many(&self, params: &[f64], xs: &[f64], out: &mut [f64], stack: &mut Vec<f64>) {
        let n = xs.len();
        stack.resize(self.depth.max(1) * n, 0.0);
        let mut top = 0usize; // columns in use
        for op in &self.ops {
            match *op {
                TapeOp::Const(v) => {
                    stack[top * n..(top + 1) * n].fill(v);
                    top += 1;
                }
                TapeOp::Param(i) => {
                    stack[top * n..(top + 1) * n].fill(params[i as usize]);
                    top += 1;
                }
                TapeOp::X => {
                    stack[top * n..(top + 1) * n].copy_from_slice(xs);
                    top += 1;
                }
                TapeOp::Add(k) | TapeOp::Mul(k) => {
                    let k = k as usize;
                    let base = top - k;
                    let (dst, rest) = stack[base * n..top * n].split_at_mut(n);
                    for j in 1..k {
                        let src = &rest[(j - 1) * n..j * n];
                        if matches!(op, TapeOp::Add(_)) {
                            dst.iter_mut().zip(src).for_each(|(d, s)| *d += s);
                        } else {
                            dst.iter_mut().zip(src).for_each(|(d, s)| *d *= s);
                        }
                    }
                    top = base + 1;
                }
                TapeOp::Sub | TapeOp::Div | TapeOp::Pow => {
                    let (dst, src) = stack[(top - 2) * n..top * n].split_at_mut(n);
                    match op {
                        TapeOp::Sub => dst.iter_mut().zip(&*src).for_each(|(d, s)| *d -= s),
                        TapeOp::Div => dst.iter_mut().zip(&*src).for_each(|(d, s)| *d /= s),
                        _ => dst
                            .iter_mut()
                            .zip(&*src)
                            .for_each(|(d, s)| *d = pow(*d, *s)),
                    }
                    top -= 1;
                }
                TapeOp::Neg => stack[(top - 1) * n..top * n]
                    .iter_mut()
                    .for_each(|d| *d = -*d),
                TapeOp::Apply(f) => {
                    let col = &mut stack[(top - 1) * n..top * n];
                    let g: fn(f64) -> f64 = match f {
                        Func::Sin => fmath::sin,
                        Func::Cos => fmath::cos,
                        Func::Tan => fmath::tan,
                        Func::Exp => fmath::exp,
                        Func::Ln => fmath::ln,
                        Func::Sqrt => f64::sqrt,
                        Func::Abs => f64::abs,
                    };
                    col.iter_mut().for_each(|d| *d = g(*d));
                }
            }
        }
        out.copy_from_slice(&stack[..n]);
    }
}

/// `b^e`, with integer exponents by repeated multiplication, and the real
/// odd root of a negative base, as a value is computed
/// ([`math_pow`](crate::program::math_pow)): what has no value has none to
/// the power 0 either (#5840).
#[inline]
fn pow(b: f64, e: f64) -> f64 {
    if e == 2.0 {
        b * b
    } else if e.fract() == 0.0 && e.abs() <= 16.0 && !b.is_nan() {
        b.powi(e as i32)
    } else {
        crate::program::math_pow(b, e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sym::Engine;

    fn sample(text: &str, params: &[f64], xs: &[f64]) -> Vec<f64> {
        let tree = Engine::new().parse_tree(text).unwrap();
        let tape = Tape::compile(&tree, "x").unwrap();
        let mut out = vec![0.0; xs.len()];
        tape.eval_many(params, xs, &mut out, &mut Vec::new());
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
    }

    #[test]
    fn a_math_leaf_does_not_compile() {
        assert!(
            Tape::compile(
                &Tree::Cell {
                    cell: CellIdx::new(3),
                    math: true
                },
                "x"
            )
            .is_none()
        );
    }
}
