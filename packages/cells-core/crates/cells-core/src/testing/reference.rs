//! A naive recursive evaluator used as a correctness oracle for the scheduled
//! program. It reads only essential cells and recomputes everything else by
//! recursion, independent of the schedule.

use std::collections::HashMap;

use crate::document::Document;
use crate::index::CellIdx;
use crate::program::{SymRun, SymState};

/// The reference oracle: every derived cell of a document computed again from
/// its definition, recursively and memoized, to check the program's values
/// against.
pub struct ReferenceEvaluator<'a> {
    doc: &'a Document,
    producer: HashMap<CellIdx, usize>,
    /// Each derived cell's value once computed.
    memo: std::cell::RefCell<HashMap<CellIdx, f64>>,
    /// A copy of the document's symbolic state, for stepping on scratch cells.
    sym: std::cell::RefCell<SymState>,
    /// A copy of the document's engine, so the oracle changes nothing of
    /// the document it checks. It holds every expression at the handle the
    /// document's does, and an equal expression made again finds it, so
    /// its handles compare with the document's cells.
    engine: std::cell::RefCell<crate::sym::Engine>,
    /// A copy of the document's strings, which a join interns into: an
    /// equal string finds the id the document gave it (ADR 0053).
    strings: std::cell::RefCell<crate::dast::StringTable>,
}

impl<'a> ReferenceEvaluator<'a> {
    /// The oracle for `doc`, with nothing computed yet.
    pub fn new(doc: &'a Document) -> Self {
        let producer = doc
            .program
            .instrs
            .iter()
            .enumerate()
            .flat_map(|(i, ins)| (0..ins.op.n_out()).map(move |k| (ins.out.offset(k), i)))
            .collect();
        ReferenceEvaluator {
            doc,
            producer,
            memo: Default::default(),
            sym: std::cell::RefCell::new(doc.sym.clone()),
            engine: std::cell::RefCell::new(doc.math.engine.clone()),
            strings: std::cell::RefCell::new(doc.strings.clone()),
        }
    }

    /// `cell`'s value: an essential cell or constant as the document holds
    /// it, a derived cell recomputed from its inputs' values.
    pub fn value(&self, cell: CellIdx) -> f64 {
        // Essential cells and constants have no producer.
        let Some(&p) = self.producer.get(&cell) else {
            return self.doc.cells[cell.index()];
        };
        if let Some(&v) = self.memo.borrow().get(&cell) {
            return v;
        }
        let ins = &self.doc.program.instrs[p];
        // Build a scratch view where only this instruction's inputs are filled.
        let mut scratch = vec![f64::NAN; self.doc.cells.len()];
        for input in ins.op.inputs(&self.doc.program.operands) {
            scratch[input.index()] = self.value(input);
        }
        let mut out = vec![0.0; ins.op.n_out()];
        let mut engine = self.engine.borrow_mut();
        let mut state = self.sym.borrow_mut();
        let mut strings = self.strings.borrow_mut();
        let (mut interned, mut added) = (None, Vec::new());
        let mut sym = SymRun {
            state: &mut state,
            engine: &mut engine,
            texts: Some(crate::program::Texts {
                strings: &mut strings,
                interned: &mut interned,
                added: &mut added,
                typed: &self.doc.session.typed,
            }),
        };
        self.doc
            .program
            .eval_into(ins, &mut sym, &scratch, &mut out);
        let v = out[cell.index() - ins.out.index()];
        self.memo.borrow_mut().insert(cell, v);
        v
    }
}

/// Compare the document's current cells with the reference evaluator.
/// Returns the first mismatching cell index, if any. NaN equals NaN here.
pub fn check(doc: &Document) -> Option<(CellIdx, f64, f64)> {
    let r = ReferenceEvaluator::new(doc);
    for (i, &actual) in doc.cells.iter().enumerate() {
        let expected = r.value(CellIdx::from_index(i));
        if !(actual == expected || (actual.is_nan() && expected.is_nan())) {
            return Some((CellIdx::from_index(i), actual, expected));
        }
    }
    None
}
