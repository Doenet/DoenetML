//! A curve's function at more places than its samples, as the curve is
//! described: where it breaks (`jumps`) and where it turns (`refine`).

use crate::document::{CellIdx, Document};
use crate::program::{
    DOMAIN_CELLS, Op, PIECE_CELLS, SAMPLES, SymKind, TapeIdx, eval_function, sample_at,
};
use crate::sym::Engine;

/// What a curve's samples are computed of.
enum Of {
    Tape(TapeIdx),
    Expr,
    Function,
}

/// The function whose samples, over a range, begin at a cell.
pub(crate) struct Sampler<'a> {
    doc: &'a Document,
    of: Of,
    /// The cells it is computed from, the range's two first but for an
    /// expression's, which come after it.
    pub(crate) inputs: &'a [CellIdx],
    vals: Vec<f64>,
    /// Which of `vals` are math cells.
    maths: Vec<usize>,
    /// Whether one is a solution of differential equations.
    pub(crate) ode: bool,
    /// The function again in an engine of its own: evaluating makes
    /// expressions, and a view changes nothing of the document. Made only
    /// where it is evaluated.
    own: Option<Engine>,
    scratch: math_expressions::eval_numeric::formula::Scratch,
}

impl<'a> Sampler<'a> {
    /// The function whose samples begin at `samples`; none where what
    /// computes them is not a function of x (a parabola's, a spline's).
    pub(crate) fn of(doc: &'a Document, samples: CellIdx) -> Option<Self> {
        let program = &doc.program;
        let ins = program
            .producer_of(samples)
            .and_then(|i| program.instrs.get(i.index()))
            .filter(|ins| ins.out == samples)?;
        let Op::Sym(_, _, sym, _) = ins.op else {
            return None;
        };
        let inputs = &program.operands[ins.op.operand_range()];
        let (of, maths) = match program.syms[sym.index()].kind {
            SymKind::SampleTape { tape } => (Of::Tape(tape), Vec::new()),
            SymKind::Sample => (Of::Expr, vec![0]),
            SymKind::SampleFunction => (
                Of::Function,
                (2 + DOMAIN_CELLS..inputs.len())
                    .step_by(PIECE_CELLS)
                    .flat_map(|k| [k, k + 1])
                    .collect(),
            ),
            _ => return None,
        };
        let vals: Vec<f64> = inputs.iter().map(|c| doc.cells[c.index()]).collect();
        let ode = maths.iter().any(|&k: &usize| {
            crate::program::handle(vals[k])
                .is_some_and(|h| crate::sym::ode::of(doc.math.engine.expr(h)).is_some())
        });
        Some(Sampler {
            doc,
            of,
            inputs,
            vals,
            maths,
            ode,
            own: None,
            scratch: Default::default(),
        })
    }

    /// Where its samples are.
    pub(crate) fn places(&self) -> Vec<f64> {
        let at = usize::from(matches!(self.of, Of::Expr));
        let (lo, hi) = (self.vals[at], self.vals[at + 1]);
        (0..SAMPLES).map(|i| sample_at(lo, hi, i)).collect()
    }

    /// Its values at `places`.
    pub(crate) fn at(&mut self, places: &[f64]) -> Vec<f64> {
        let mut out = vec![f64::NAN; places.len()];
        if let Of::Tape(tape) = self.of {
            self.doc.program.tapes[tape.index()].eval_many(
                &self.vals[1..],
                places,
                &mut out,
                &mut self.scratch,
            );
            return out;
        }
        if self.own.is_none() {
            let mut own = Engine::new();
            for &k in &self.maths {
                if let Some(h) = crate::program::handle(self.vals[k]) {
                    self.vals[k] = own.store(self.doc.math.engine.expr(h).clone()).to_value();
                }
            }
            self.own = Some(own);
        }
        let Some(engine) = &mut self.own else {
            return out;
        };
        match self.of {
            Of::Function => eval_function(engine, &self.vals[2..], places, &mut out),
            _ => {
                if let Some(h) = crate::program::handle(self.vals[0]) {
                    engine.evaluate_many(h, "x", places, &mut out);
                }
            }
        }
        out
    }
}
