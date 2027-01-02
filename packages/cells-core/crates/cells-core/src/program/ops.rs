//! `scalar_ops!`: every scalar operator from one entry. An entry names the
//! operator and its inputs (`Mul(a, b)`, at most two), its evaluation, its
//! inverse, and its range rule (`range: ..`, over the inputs' `Range`s;
//! left out, ⊤: see `program/range.rs` for the contract). The inverse is
//! one of
//!
//! - `exact |d| ..`: the input to write and its value, or None to drop the
//!   request; where it writes, evaluating again gives `d`;
//! - `projection |d| ..`: likewise, and evaluating again gives the operator
//!   applied with `d` in the written input;
//! - `drops`: no request passes.
//!
//! An entry may say `missing: reads` before its evaluation: a missing input
//! is then read as the NaN it is, where otherwise a missing input makes the
//! output missing (ADR 0046). Comparisons, tests and selections read.
//!
//! In both expressions the inputs are their cells' values; an inverse names
//! the input it writes by position, `A` for the first. A literal an
//! operator reads is a constant input. From the entries the macro makes `Op`
//! and `OpSpec` (with the vector and symbolic variants), `Op::eval`,
//! `Op::invert`, `Op::scalar_inputs`, `OpSpec::scalar_arity`,
//! `OpSpec::bind_scalar`, `OpSpec::inverse`, `OpSpec::scalars`,
//! `OpSpec::writes` and `OpSpec::range`.
//!
//! ```ignore
//! scalar_ops! {
//!     /// `a * b`.
//!     Mul(a, b) {
//!         eval: a * b,
//!         exact |d| (b != 0.0).then_some((A, d / b)),
//!         range: a.corners(b, |x, y| x * y),
//!     }
//! }
//! ```

/// See the module documentation.
macro_rules! scalar_ops {
    (@cell $x:ident) => { CellIdx };
    // The inverse's body, and its kind.
    (@inverse drops $desired:ident) => { None };
    (@inverse $kind:ident $desired:ident |$d:ident| $inv:expr) => {{
        let $d = $desired;
        $inv
    }};
    (@kind exact) => { Inverse::Exact };
    (@kind projection) => { Inverse::Projection };
    (@kind drops) => { Inverse::Drops };
    // The inputs an inverse may write: an inverse that passes a request
    // writes its first input.
    (@writes exact) => { 1 };
    (@writes projection) => { 1 };
    (@writes drops) => { 0 };
    // `scalar_inputs` and `bind` by the number of inputs.
    (@inputs $a:ident) => { ([$a, $a], 1) };
    (@inputs $a:ident, $b:ident) => { ([$a, $b], 2) };
    (@arity $a:ident) => { 1 };
    (@arity $a:ident, $b:ident) => { 2 };
    (@bind $inputs:ident $name:ident [$a:ident]) => { Op::$name($inputs[0]) };
    (@bind $inputs:ident $name:ident [$a:ident, $b:ident]) => {
        Op::$name($inputs[0], $inputs[1])
    };
    // The range rule over the inputs' ranges; ⊤ where an entry declares
    // none.
    (@range $inputs:ident [$($in:ident),+]) => { Range::Top };
    (@range $inputs:ident [$($in:ident),+] $range:expr) => {{
        let mut it = $inputs.iter().copied();
        $(#[allow(unused_variables)] let $in: Range = it.next().unwrap_or(Range::Top);)+
        $range
    }};
    // Whether a missing input makes the output missing: yes unless the
    // entry says `missing: reads` (ADR 0046).
    (@strict) => { true };
    (@strict reads) => { false };
    ($(
        $(#[$m:meta])* $name:ident ($($in:ident),+)
        { $(missing: $miss:ident,)? eval: $eval:expr, $kind:ident $(|$d:ident| $inv:expr)? $(, range: $range:expr)? $(,)? }
    )*) => {
        /// An operator bound to its input cells: a scalar one names them,
        /// a vector or symbolic one parks them in the program's operands.
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub enum Op {
            $($(#[$m])* $name($(scalar_ops!(@cell $in)),+),)*
            /// A symbolic instruction `Sym(n, n_out, sym, start)`: inputs are
            /// `operands[start..start + n]`; its kind and memo are
            /// `Program::syms[sym]`.
            Sym(u16, u8, SymIdx, OperandIdx),
            /// A vector operator `Vec(n_in, n_out, op, start)`: the operator is
            /// `Program::vecs[op]`, inputs are `operands[start..start + n_in]`,
            /// outputs the `n_out` cells from the instruction's `out`.
            Vec(u16, u8, VecIdx, OperandIdx),
        }

        /// Description of an operator before its inputs are bound to cells.
        #[derive(Debug, Clone, Copy, PartialEq)]
        pub enum OpSpec {
            $($(#[$m])* $name,)*
            /// A vector operator: its inputs and outputs are fixed by the [`VecOp`].
            Vec(VecOp),
            /// Any number of inputs (a template's leaves); see [`SymKind`].
            Sym(SymKind),
        }

        impl Op {
            /// A scalar operator's value over its input cells in `cells`:
            /// missing when an input is, unless the operator reads a
            /// missing input as it reads a NaN (ADR 0046).
            #[inline(always)]
            pub fn eval(&self, cells: &[f64]) -> f64 {
                let v = self.eval_raw(cells);
                // A symbolic number passes only through what gives an
                // input back as it is (#3441). It is a NaN, so a number,
                // nearly every value, is tested once (a tick runs this
                // for every scalar instruction it recomputes).
                if v.is_nan() && !self.keeps_symbolic() {
                    crate::program::unsymbolic(v)
                } else {
                    v
                }
            }

            #[inline(always)]
            fn eval_raw(&self, cells: &[f64]) -> f64 {
                match *self {
                    $(Op::$name($($in),+) => {
                        $(let $in = cells[$in.index()];)+
                        if scalar_ops!(@strict $($miss)?)
                            && ($(crate::program::is_blank_number($in))||+)
                        {
                            return crate::program::MISSING;
                        }
                        $eval
                    })*
                    Op::Vec(..) => unreachable!("vector operators are evaluated with eval_vec"),
                    Op::Sym(..) => unreachable!("symbolic instructions are evaluated by the program"),
                }
            }

            /// Given a desired output value, which input to write and what
            /// value. Returns `None` when the request must be dropped: the
            /// inverse is undefined for the current values (division by
            /// zero) or the desired value is outside the operator's domain.
            #[inline]
            #[allow(unused_variables)]
            pub fn invert(&self, cells: &[f64], desired: f64) -> Option<(CellIdx, f64)> {
                // Arithmetic runs back no math that is no number: `y+1`
                // asked of `2$a` is refused, not `$a` made NaN (#4147).
                if desired.is_nan()
                    && crate::program::symbolic_handle(desired).is_some()
                    && !self.keeps_symbolic()
                {
                    return None;
                }
                match *self {
                    $(Op::$name($($in),+) => {
                        let written = [$($in),+];
                        $(let $in = cells[$in.index()];)+
                        let r: Option<(usize, f64)> =
                            scalar_ops!(@inverse $kind desired $(|$d| $inv)?);
                        // What an inverse computes is no symbolic number
                        // either, but what it gives back as it is (#3441).
                        let keeps = self.keeps_symbolic();
                        r.map(|(i, x)| (written[i], if keeps { x } else { crate::program::unsymbolic(x) }))
                    })*
                    // Symbolic operators have no inverse rule (ADR 0008);
                    // `Evaluate`'s constant-expression inverse needs the
                    // engine, so the request engine handles it
                    // (`tick/invert.rs`).
                    Op::Sym(..) => None,
                    Op::Vec(..) => unreachable!("vector operators are inverted jointly by the program"),
                }
            }

            /// The input positions its inverse may write, as a mask over
            /// [`Op::inputs`]: bit `k` for input `k`. `vecs` and `syms` are the
            /// program's tables.
            pub fn writes(&self, vecs: &[VecOp], syms: &[crate::program::SymEntry]) -> u64 {
                match *self {
                    $(Op::$name(..) => scalar_ops!(@writes $kind),)*
                    Op::Vec(_, _, v, _) => vecs[v.index()].writes(),
                    Op::Sym(_, _, s, _) => syms[s.index()].kind.writes(),
                }
            }

            /// A scalar operator's input cells without allocating: the first
            /// `n` of the array.
            #[inline(always)]
            pub fn scalar_inputs(&self) -> ([CellIdx; 2], usize) {
                match *self {
                    $(Op::$name($($in),+) => scalar_ops!(@inputs $($in),+),)*
                    Op::Vec(..) | Op::Sym(..) => {
                        unreachable!("vector and symbolic operators keep every input in operands")
                    }
                }
            }
        }

        /// How a scalar operator's inverse is checked.
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum Inverse {
            /// Where it writes, evaluating again gives the desired value.
            Exact,
            /// Where it writes, evaluating again gives the operator applied
            /// with the desired value in the written input.
            Projection,
            /// No request passes.
            Drops,
        }

        impl OpSpec {
            /// A scalar operator's inputs; None for a vector or symbolic one.
            pub const fn scalar_arity(&self) -> Option<usize> {
                match self {
                    $(OpSpec::$name => Some(scalar_ops!(@arity $($in),+)),)*
                    OpSpec::Vec(_) | OpSpec::Sym(_) => None,
                }
            }

            /// Bind a scalar operator to its input cells.
            pub(crate) fn bind_scalar(&self, inputs: &[CellIdx]) -> Op {
                match *self {
                    $(OpSpec::$name => scalar_ops!(@bind inputs $name [$($in),+]),)*
                    OpSpec::Vec(_) | OpSpec::Sym(_) => unreachable!("not a scalar operator"),
                }
            }

            /// How a scalar operator's inverse is checked; None for a
            /// vector or symbolic one.
            pub fn inverse(&self) -> Option<Inverse> {
                match self {
                    $(OpSpec::$name => Some(scalar_ops!(@kind $kind)),)*
                    OpSpec::Vec(_) | OpSpec::Sym(_) => None,
                }
            }

            /// The input positions its inverse may write, as a mask: bit
            /// `k` for input `k`. It may name an input the inverse writes
            /// only for some values, and never leaves one out.
            pub fn writes(&self) -> u64 {
                match self {
                    $(OpSpec::$name => scalar_ops!(@writes $kind),)*
                    OpSpec::Vec(op) => op.writes(),
                    OpSpec::Sym(kind) => kind.writes(),
                }
            }

            /// Every scalar operator.
            pub fn scalars() -> Vec<OpSpec> {
                vec![$(OpSpec::$name),*]
            }

            /// A range holding every value the operator can give from
            /// inputs in `inputs` (ADR 0037): its entry's range rule, a
            /// vector operator's ([`VecOp::range`]), ⊤ for a symbolic one.
            pub fn range(&self, inputs: &[Range]) -> Range {
                match self {
                    $(OpSpec::$name => scalar_ops!(@range inputs [$($in),+] $($range)?),)*
                    OpSpec::Vec(op) => op.range(inputs),
                    OpSpec::Sym(_) => Range::Top,
                }
            }
        }
    };
}
pub(super) use scalar_ops;

use super::OpSpec;

impl OpSpec {
    /// Whether it joins two conditions and runs backward to the one that
    /// changes, so that it is oriented as the author's math is (#3208).
    pub(crate) fn joins_truths(self) -> bool {
        matches!(self, OpSpec::SameTruth | OpSpec::And | OpSpec::Or)
    }

    /// The operator computing the same value with its two inputs swapped,
    /// for the binary operators whose inverse writes their first input
    /// (the orientation of `build/orient.rs` and the template graph's).
    pub(crate) fn swapped(self) -> Option<OpSpec> {
        Some(match self {
            OpSpec::Add
            | OpSpec::Mul
            | OpSpec::Min
            | OpSpec::Max
            | OpSpec::SameTruth
            | OpSpec::And
            | OpSpec::Or => self,
            OpSpec::Sub => OpSpec::RSub,
            OpSpec::RSub => OpSpec::Sub,
            OpSpec::Div => OpSpec::RDiv,
            OpSpec::RDiv => OpSpec::Div,
            _ => return None,
        })
    }
}
