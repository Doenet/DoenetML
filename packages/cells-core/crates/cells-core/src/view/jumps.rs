//! Where a function's curve breaks (function.jumps, #5921): its samples
//! are a graph's width apart, so a jump, or the end of a domain, lies
//! between two of them, and is found by halving the step it is in. Found
//! as the curve is described, from what its samples are computed of, and
//! only for the steps that a smooth curve would not take.

use crate::document::{CellIdx, Document};
use crate::program::{DOMAIN_CELLS, Op, PIECE_CELLS, SAMPLES, SymKind, eval_function, sample_at};
use crate::sym::Engine;

/// How often a step is halved: to the last bits of an x.
const ROUNDS: usize = 50;

/// After how many a value is first noted: one that still moves from there
/// on runs off to infinity (a pole, a logarithm), and has no end to draw.
const NOTED: usize = 20;

/// A break after a sample: the last point of the curve before it and the
/// first after it, each none where the curve runs off there or where its
/// sample is that point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Break {
    /// The sample it comes after.
    pub(crate) after: usize,
    pub(crate) ends: [Option<[f64; 2]>; 2],
}

/// One end of the step being halved, `noted` its value after [`NOTED`]
/// halvings.
#[derive(Clone, Copy)]
struct End {
    x: f64,
    y: f64,
    noted: f64,
}

impl End {
    fn at(x: f64, y: f64) -> End {
        End { x, y, noted: y }
    }
}

/// A step being halved toward the break in it. Of its `ends`, one that is
/// no number is outside what is drawn.
#[derive(Clone, Copy)]
struct Step {
    after: usize,
    ends: [End; 2],
}

impl Step {
    fn both(&self) -> bool {
        self.ends.iter().all(|e| e.y.is_finite())
    }

    /// How far its two ends are apart.
    fn rise(&self) -> f64 {
        (self.ends[1].y - self.ends[0].y).abs()
    }
}

/// The steps between the values `ys` at `xs` where the curve may break: one
/// end no number, or a rise a graph `height` tall shows that the steps
/// beside it don't lead up to.
fn steps(xs: &[f64], ys: &[f64], shows: f64) -> Vec<Step> {
    let rise = |i: usize| ys[i + 1] - ys[i];
    let last = ys.len() - 1;
    (0..last)
        .filter(|&i| match [ys[i], ys[i + 1]].map(f64::is_finite) {
            [false, false] => false,
            [true, true] => {
                let beside: Vec<f64> = [i.checked_sub(1), Some(i + 1).filter(|&k| k < last)]
                    .into_iter()
                    .flatten()
                    .map(rise)
                    .filter(|d| d.is_finite())
                    .collect();
                let mean = beside.iter().sum::<f64>() / beside.len().max(1) as f64;
                rise(i).abs() > shows && (rise(i) - mean).abs() > shows
            }
            _ => true,
        })
        .map(|i| Step {
            after: i,
            ends: [End::at(xs[i], ys[i]), End::at(xs[i + 1], ys[i + 1])],
        })
        .collect()
}

/// The breaks of the curve through `ys` at `xs`, in a graph `height` tall,
/// in order; `sample` gives the function's values at more places.
pub(crate) fn breaks(
    xs: &[f64],
    ys: &[f64],
    height: f64,
    mut sample: impl FnMut(&[f64]) -> Vec<f64>,
) -> Vec<Break> {
    if !(height.is_finite() && height > 0.0) || ys.len() < 2 || xs.len() != ys.len() {
        return Vec::new();
    }
    // About a pixel.
    let shows = height / 500.0;
    let mut steps = steps(xs, ys, shows);
    for round in 0..ROUNDS {
        if steps.is_empty() {
            break;
        }
        let mids: Vec<f64> = steps
            .iter()
            .map(|s| s.ends[0].x + (s.ends[1].x - s.ends[0].x) / 2.0)
            .collect();
        let values = sample(&mids);
        let mut next = Vec::with_capacity(steps.len());
        for ((step, &x), &y) in steps.iter().zip(&mids).zip(&values) {
            let [a, b] = step.ends;
            // Halved as far as it goes.
            if x == a.x || x == b.x {
                next.push(*step);
                continue;
            }
            // Once noted, an end keeps what the one it replaces was.
            let mid = |replaced: End| End {
                x,
                y,
                noted: if round > NOTED { replaced.noted } else { y },
            };
            let before = Step {
                ends: [a, mid(b)],
                ..*step
            };
            let after = Step {
                ends: [mid(a), b],
                ..*step
            };
            if step.both() && !y.is_finite() {
                // No value between them: the curve ends, and begins again.
                next.extend([before, after]);
            } else if step.both() {
                let half = if before.rise() >= after.rise() {
                    before
                } else {
                    after
                };
                // One that closes up is no jump.
                if half.rise() > shows / 2.0 {
                    next.push(half);
                }
            } else if y.is_finite() == a.y.is_finite() {
                next.push(after);
            } else {
                next.push(before);
            }
        }
        steps = next;
    }
    let mut found: Vec<Break> = Vec::new();
    for step in steps {
        let i = step.after;
        let settled = |e: End| e.y.is_finite() && (e.y - e.noted).abs() <= shows / 2.0;
        // Both ends of a jump, or it is a pole.
        if step.both() && !step.ends.iter().all(|&e| settled(e)) {
            continue;
        }
        let mut ends = step.ends.map(|e| settled(e).then_some([e.x, e.y]));
        for (end, k) in ends.iter_mut().zip([i, i + 1]) {
            *end = end.filter(|p| p[0] != xs[k]);
        }
        match found.last_mut() {
            // The end and the beginning around a gap in one step.
            Some(b) if b.after == i => {
                for (into, end) in b.ends.iter_mut().zip(ends) {
                    *into = into.or(end);
                }
            }
            _ => found.push(Break { after: i, ends }),
        }
    }
    found
}

/// The breaks of the curve whose samples, over the range `range`, begin at
/// `samples` and are `ys`, and the cells they are found from; none where
/// what computes them is not a function of x (a parabola's are smooth).
pub(crate) fn of_curve(
    doc: &Document,
    samples: CellIdx,
    range: [f64; 2],
    ys: &[f64],
    height: f64,
) -> (Vec<Break>, Vec<CellIdx>) {
    let none = (Vec::new(), Vec::new());
    let program = &doc.program;
    let Some(ins) = program
        .producer_of(samples)
        .and_then(|i| program.instrs.get(i.index()))
        .filter(|ins| ins.out == samples)
    else {
        return none;
    };
    let Op::Sym(_, _, sym, _) = ins.op else {
        return none;
    };
    let inputs = &program.operands[ins.op.operand_range()];
    let xs: Vec<f64> = (0..SAMPLES)
        .map(|i| sample_at(range[0], range[1], i))
        .collect();
    let mut vals: Vec<f64> = inputs.iter().map(|c| doc.cells[c.index()]).collect();
    // The function again in an engine of its own: evaluating makes
    // expressions, and a view changes nothing of the document. Made only
    // where a step is halved.
    let mut own: Option<Engine> = None;
    let copied = |own: &mut Option<Engine>, vals: &mut [f64], maths: &[usize]| {
        let own = own.insert(Engine::new());
        for &k in maths {
            if let Some(h) = crate::program::handle(vals[k]) {
                vals[k] = own.store(doc.math.engine.expr(h).clone()).to_value();
            }
        }
    };
    let is_ode = |v: f64| {
        crate::program::handle(v)
            .is_some_and(|h| crate::sym::ode::of(doc.math.engine.expr(h)).is_some())
    };
    let found = match program.syms[sym.index()].kind {
        SymKind::SampleTape { tape } => {
            let params = &vals[2..];
            let mut stack = Vec::new();
            breaks(&xs, ys, height, |at| {
                let mut out = vec![f64::NAN; at.len()];
                program.tapes[tape.index()].eval_many(params, at, &mut out, &mut stack);
                out
            })
        }
        // A solution of differential equations is continuous.
        SymKind::Sample if !is_ode(vals[0]) => breaks(&xs, ys, height, |at| {
            if own.is_none() {
                copied(&mut own, &mut vals, &[0]);
            }
            let mut out = vec![f64::NAN; at.len()];
            if let (Some(engine), Some(h)) = (&mut own, crate::program::handle(vals[0])) {
                engine.evaluate_many(h, "x", at, &mut out);
            }
            out
        }),
        SymKind::SampleFunction => {
            let pieces = 2 + DOMAIN_CELLS;
            let maths: Vec<usize> = (pieces..vals.len())
                .step_by(PIECE_CELLS)
                .flat_map(|k| [k, k + 1])
                .collect();
            if maths.iter().any(|&k| is_ode(vals[k])) {
                return none;
            }
            breaks(&xs, ys, height, |at| {
                if own.is_none() {
                    copied(&mut own, &mut vals, &maths);
                }
                let mut out = vec![f64::NAN; at.len()];
                if let Some(engine) = &mut own {
                    eval_function(engine, &vals[2..], at, &mut out);
                }
                out
            })
        }
        _ => return none,
    };
    let from = if found.is_empty() {
        Vec::new()
    } else {
        inputs.to_vec()
    };
    (found, from)
}

#[cfg(test)]
#[path = "jumps.test.rs"]
mod tests;
