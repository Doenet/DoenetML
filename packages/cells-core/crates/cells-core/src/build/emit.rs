//! Emit: number the cells (constants, the pooled ones first, then
//! essential, then derived), bind operators to instructions, seed values
//! and make the build, from the definitions (`define.rs`). Emit reads no
//! structure (ADR 0035): what it makes follows from the definitions.

use super::*;

/// Emit's view: what expand made, which it numbers into cells and takes apart
/// into the build. What define made of it is handed to [`Emit::emit`].
pub(in crate::build) struct Emit<'c> {
    /// What expand made.
    pub(in crate::build) x: Expanded<'c>,
}

/// Emit: cells numbered, operators bound to instructions, values seeded, from
/// the definitions alone (ADR 0035). Reads [`Defined`]; reads no structure.
impl Emit<'_> {
    /// Emit: number the cells, bind the operators, seed the values, and
    /// make the build, from the definitions.
    pub(in crate::build) fn emit(
        mut self,
        defined: Defined,
    ) -> std::result::Result<BuildOutput, Failure> {
        let n = self.x.sources.len();
        let Defined {
            slot_cells,
            essential,
            live: live_slot,
        } = defined;
        // What this build's own walks find, whatever the record says: what
        // the record is checked against (`tests/live.rs`, `load_check_is_sound.rs`).
        #[cfg(feature = "slot-records")]
        let walked_slot = slot_cells.live_slots(&self.x);
        #[cfg(feature = "slot-records")]
        let walked_writable = slot_cells.writable_slots(&self.x);
        // A dead class gets no cell (ADR 0019): its slots name the one dead
        // cell, unless the load asked for every cell (`LoadOptions::prune`).
        // An essential slot is always live; were one not, it would be kept.
        // A vector output goes with its head, whose instruction writes it.
        let prune = self.x.compiled.plans.prune;
        // A constant a live cell reads keeps its cell though the record
        // leaves it dead: its value is known, so a build that reads one the
        // template graph's walk missed is right, not a document that does
        // not load. It is not marked live, so `tests/live.rs` finds the gap.
        let mut read_constant = vec![false; if prune { n } else { 0 }];
        if prune {
            for s in SlotId::below(n) {
                if !slot_cells.defines(s) || !live_slot[s.index()] {
                    continue;
                }
                for needed in slot_cells
                    .def_of(&self.x, s, &self.x.sources[s.index()])
                    .needs()
                {
                    let root = slot_cells.cell_of(needed).index();
                    if !live_slot[root] && matches!(self.x.sources[root], BuiltSource::Const(_)) {
                        read_constant[root] = true;
                    }
                }
            }
        }
        let pruned = |s: usize| {
            let s = match self.x.sources[s] {
                BuiltSource::VecOut(head, _) => head.index(),
                _ => s,
            };
            prune
                && !live_slot[s]
                && !read_constant[s]
                && !(matches!(self.x.sources[s], BuiltSource::Given(_)) && essential[s])
        };
        let fold = self.folded_slots(&slot_cells, &essential, &pruned);
        let mut slot_cell: Vec<CellIdx> = vec![CellIdx::NONE; n];
        // Count each kind of defining slot first: the essential tables are
        // kept, and none of these should reserve more than it fills. The
        // cells are counted once the pool is known.
        let mut counts = [0usize; 4];
        for slot in SlotId::below(n) {
            let s = slot.index();
            if slot_cells.defines(slot) && !pruned(s) {
                let kind = match &self.x.sources[s] {
                    BuiltSource::Given(_) if essential[s] => 0,
                    BuiltSource::Given(_) | BuiltSource::Const(_) => 1,
                    BuiltSource::Op(..) if fold[s] => 1,
                    BuiltSource::Op(..) => 2,
                    _ => 3,
                };
                counts[kind] += 1;
            }
        }
        // The document constants go to the pool (ADR 0028): a template
        // slot whose port is one, an operator's constant, the
        // missing-referent cell. An operator's constants are marked once,
        // so the test is constant time per slot, not a scan of them all.
        let mut op_const = vec![false; self.x.sources.len()];
        #[allow(clippy::iter_over_hash_type, reason = "each sets its own flag")]
        for k in self.x.consts.values() {
            op_const[k.index()] = true;
        }
        // A number written as an exact one (`1/2`, ADR 0141) has a cell of
        // its own, since a decimal of the same value has no exact form.
        let written_exact: crate::fx::HashSet<usize> =
            (self.x.exact_texts.iter().map(|(s, _)| s.index())).collect();
        let pooled = |s: usize| {
            (match self.x.sources[s] {
                BuiltSource::Const(_) => true,
                BuiltSource::Given(_) => !essential[s] && !written_exact.contains(&s),
                _ => false,
            }) && (Some(SlotId::from_index(s)) == self.x.missing
                || op_const[s]
                || self
                    .x
                    .slots()
                    .port_attrs(SlotId::from_index(s))
                    .has(PortAttrs::DOCUMENT_CONSTANT))
        };
        let mut pool = self.x.session.pool.clone();
        let mut essential_slots: Vec<(ScopeId, TemplateSlot)> = Vec::with_capacity(counts[0]);
        let mut essential_keys: Vec<(ElemKey, u32)> = Vec::with_capacity(counts[0]);
        let mut parked = self.x.session.parked.clone();
        // Restored values the build takes from `parked`: (cell, what was
        // parked, its key).
        let mut unparked: Vec<(CellIdx, crate::session::Parked, (ScopeId, TemplateSlot))> =
            Vec::new();
        let mut essential_defaults: Vec<f64> = Vec::with_capacity(counts[0]);
        // Each essential slot, with the value it starts at and what it took
        // from `parked`.
        let mut essential_defs = Vec::with_capacity(counts[0]);
        let mut pool_defs = Vec::new();
        let mut const_defs = Vec::with_capacity(counts[1]);
        let mut derived_defs = Vec::with_capacity(counts[2]);
        let mut fold_defs = Vec::new();
        let mut outputs = Vec::with_capacity(counts[3]);
        let mut dead_defs = Vec::new();
        #[cfg(feature = "slot-records")]
        let mut walked_essential_slots = Vec::new();
        for slot in SlotId::below(n) {
            let s = slot.index();
            if !slot_cells.defines(slot) {
                continue; // not the defining slot of its cell
            }
            if pruned(s) {
                dead_defs.push(s);
                continue;
            }
            #[cfg(feature = "slot-records")]
            if walked_writable[s] && matches!(self.x.sources[s], BuiltSource::Given(_)) {
                let (scope, tslot, _) = self.x.slots().essential_key(SlotId::from_index(s));
                walked_essential_slots.push((scope, tslot));
            }
            match &self.x.sources[s] {
                _ if pooled(s) => pool_defs.push(s),
                BuiltSource::Given(_) if !essential[s] => const_defs.push(s),
                BuiltSource::Given(v) => {
                    let (scope, tslot, key) = self.x.slots().essential_key(SlotId::from_index(s));
                    let mut value = self.x.session.carried(scope, tslot).unwrap_or(*v);
                    let mut restored = None;
                    if !parked.is_empty()
                        && let Some(p) = parked.remove(&(scope, key.0, key.1))
                    {
                        value = p.value;
                        restored = Some(p);
                    }
                    essential_defs.push((s, value, restored));
                    essential_slots.push((scope, tslot));
                    essential_keys.push(key);
                    essential_defaults.push(*v);
                }
                BuiltSource::Const(_) => const_defs.push(s),
                BuiltSource::Op(..) if fold[s] => fold_defs.push(s),
                BuiltSource::Op(..) => derived_defs.push(s),
                BuiltSource::VecOut(..) => outputs.push(s),
                _ => unreachable!(),
            }
        }
        // Each pooled slot's position in the pool, appending the document
        // constants no build of this session has made yet.
        let mut pooled_at = Vec::with_capacity(pool_defs.len());
        if !pool_defs.is_empty() {
            let types: HashMap<SlotId, ValueType> = self.x.typed_slots.iter().copied().collect();
            for &s in &pool_defs {
                let (BuiltSource::Const(v) | BuiltSource::Given(v)) = self.x.sources[s] else {
                    unreachable!()
                };
                let slot = SlotId::from_index(s);
                let ty = types.get(&slot).copied().unwrap_or(ValueType::Number);
                let at = match pool.find(v, ty) {
                    Some(at) => at,
                    None => std::sync::Arc::make_mut(&mut pool).insert(v, ty),
                };
                pooled_at.push((slot, at));
            }
        }
        let n_out = |s: usize| match &self.x.sources[s] {
            BuiltSource::Op(spec, ..) => spec.n_out(),
            _ => 1,
        };
        let n_cells = pool.len()
            + !dead_defs.is_empty() as usize
            + const_defs.len()
            + fold_defs.iter().map(|&s| n_out(s)).sum::<usize>()
            + essential_defs.len()
            + derived_defs.iter().map(|&s| n_out(s)).sum::<usize>();
        let mut cells = Vec::with_capacity(n_cells);
        let mut cell_def_slot: Vec<SlotId> = Vec::with_capacity(n_cells);
        // The pool first: every document constant a build of this session
        // has made, at the cell it has had since (ADR 0028). A pooled cell
        // this build does not use has no defining slot here.
        for &(v, _) in pool.values() {
            cells.push(v);
            cell_def_slot.push(SlotId::NONE);
        }
        // A pooled cell's defining slot is one of the slots that share it,
        // a live one if any is (its liveness is all of theirs, below).
        for &(slot, at) in &pooled_at {
            slot_cell[slot_cells.cell_of(slot).index()] = CellIdx::from_index(at);
            let rep = cell_def_slot[at];
            if rep == SlotId::NONE || (!live_slot[rep.index()] && live_slot[slot.index()]) {
                cell_def_slot[at] = slot;
            }
        }
        // An elided port's slot is dead (ADR 0123): a live cell that reached
        // it would read NaN where the port's value was meant.
        if let Some(e) = self.x.elided
            && !pruned(e.index())
        {
            return Err(Failure {
                error: Error::Unchecked(
                    "a live cell reads an elided port: the template graph's live walk missed it"
                        .to_string(),
                ),
                node: None,
            });
        }
        // The dead cell: NaN, never computed, and what every dead slot
        // names. Not pooled, since it is not live and a pooled NaN is.
        let dead_cell = (!dead_defs.is_empty()).then(|| {
            let dead = CellIdx::from_index(cells.len());
            cells.push(f64::NAN);
            cell_def_slot.push(SlotId::from_index(dead_defs[0]));
            for &s in &dead_defs {
                slot_cell[slot_cells.cell_of(SlotId::from_index(s)).index()] = dead;
            }
            dead
        });
        for &s in &const_defs {
            // A scope constant, or a constant the record cannot name.
            let (BuiltSource::Const(v) | BuiltSource::Given(v)) = self.x.sources[s] else {
                unreachable!()
            };
            let root = slot_cells.cell_of(SlotId::from_index(s)).index();
            slot_cell[root] = CellIdx::from_index(cells.len());
            cells.push(v);
            cell_def_slot.push(SlotId::from_index(s));
        }
        // A folded instruction's outputs are constants, computed once the
        // instructions are bound; a vector instruction's outputs are
        // consecutive cells after its head.
        for &s in &fold_defs {
            let root = slot_cells.cell_of(SlotId::from_index(s)).index();
            slot_cell[root] = CellIdx::from_index(cells.len());
            for _ in 0..n_out(s) {
                cells.push(f64::NAN);
                cell_def_slot.push(SlotId::from_index(s));
            }
        }
        let n_const = cells.len();
        // The essential cells follow the constants.
        for (s, value, restored) in essential_defs {
            let cell = CellIdx::from_index(cells.len());
            if let Some(p) = restored {
                let (scope, tslot, _) = self.x.slots().essential_key(SlotId::from_index(s));
                unparked.push((cell, p, (scope, tslot)));
            }
            slot_cell[slot_cells.cell_of(SlotId::from_index(s)).index()] = cell;
            cells.push(value);
            cell_def_slot.push(SlotId::from_index(s));
        }
        let n_essential = cells.len() - n_const;
        for &s in &derived_defs {
            let root = slot_cells.cell_of(SlotId::from_index(s)).index();
            slot_cell[root] = CellIdx::from_index(cells.len());
            for _ in 0..n_out(s) {
                cells.push(f64::NAN);
                cell_def_slot.push(SlotId::from_index(s));
            }
        }
        for &s in &outputs {
            let BuiltSource::VecOut(head, k) = self.x.sources[s] else {
                unreachable!()
            };
            let head_cell = slot_cell[slot_cells.cell_of(head).index()];
            debug_assert!(head_cell != CellIdx::NONE, "vector output before its head");
            slot_cell[slot_cells.cell_of(SlotId::from_index(s)).index()] =
                head_cell.offset(k as usize);
            cell_def_slot[(head_cell.offset(k as usize)).index()] = SlotId::from_index(s);
        }
        let live_bits = |live: &[bool]| {
            let mut bits = vec![0u64; cells.len().div_ceil(64)];
            for (cell, &s) in cell_def_slot.iter().enumerate() {
                // A pooled cell this build does not use is not live.
                if s != SlotId::NONE && live[s.index()] {
                    bits[cell / 64] |= 1 << (cell % 64);
                }
            }
            // A pooled cell is live when any slot that shares it is.
            for &(s, cell) in &pooled_at {
                if live[s.index()] {
                    bits[cell / 64] |= 1 << (cell % 64);
                }
            }
            bits
        };
        let live = crate::build::Live {
            cells: live_bits(&live_slot),
            #[cfg(feature = "slot-records")]
            walked: live_bits(&walked_slot),
        };
        // Each table of the build this large is freed once read: the build is
        // where a load's memory peaks (#3022).
        drop((pooled_at, op_const));
        // Every slot names its cell, in the same table: a slot that names its
        // cell already has the value.
        for s in SlotId::below(n) {
            slot_cell[s.index()] = slot_cell[slot_cells.cell_of(s).index()];
        }
        let slot_to_cell = slot_cell;
        // The live walk follows what a cell needs, so a live cell needs no
        // dead one; the record, made from the template graph's walk, keeps
        // that in every build (`tests/live.rs`). A build that breaks it
        // would compute from NaN, or hold a cell by a flag never computed,
        // so it fails instead.
        if let Some(dead) = dead_cell {
            for s in SlotId::below(n) {
                if !slot_cells.defines(s) || pruned(s.index()) {
                    continue;
                }
                let def = slot_cells.def_of(&self.x, s, &self.x.sources[s.index()]);
                if let Some(needed) = def.needs().find(|n| slot_to_cell[n.index()] == dead) {
                    return Err(Failure {
                        error: Error::Unchecked(format!(
                            "{} needs {}, which has no cell: the live slots are not closed under what they need",
                            self.x.slots().slot_label(s),
                            self.x.slots().slot_label(needed)
                        )),
                        node: None,
                    });
                }
            }
        }
        // The cells a `fixed` holds, by their flags' cells; a dead cell
        // takes no request.
        let mut holds = crate::program::Holds::default();
        for &(s, f) in &self.x.holds {
            let cell = slot_to_cell[s.index()];
            if Some(cell) != dead_cell {
                holds.insert(cell, slot_to_cell[f.index()]);
            }
        }
        let mut late_seeds = self.seed_cells(
            &mut cells,
            &mut essential_defaults,
            n_const,
            &slot_to_cell,
            &slot_cells,
            dead_cell,
        );

        // What a copy made for a reference is of.
        let through_copy = |from: SlotId| match &self.x.sources[from.index()] {
            BuiltSource::Op(op, start, 1) if matches!(**op, PlannedOp::Spec(OpSpec::Copy)) => {
                self.x.op_inputs[start.index()]
            }
            _ => from,
        };
        let captured: HashSet<CellIdx> = (self.x.copied_seeds.iter())
            .filter(|&(_, &of)| of == CopiedSeed::WithState)
            .map(|(s, _)| slot_to_cell[s.index()])
            .collect();
        let copy_seeds = self
            .x
            .copy_makes
            .iter()
            .filter(|&&(_, s, _)| Some(slot_to_cell[s.index()]) != dead_cell)
            .map(|&(c, s, from)| (c, s, slot_cells.seed_source(&self.x, from)))
            // A copy of a copy with state holds what that captured, whatever
            // is entered in it (COPIES-1.2): its seed from the load.
            .filter(|&(_, s, from)| {
                self.x.copied_seeds.get(&s) != Some(&CopiedSeed::Value)
                    || !captured.contains(&slot_to_cell[through_copy(from).index()])
            })
            .map(|(c, s, from)| (c, slot_to_cell[s.index()], slot_to_cell[from.index()]))
            .collect();
        drop((slot_cells, live_slot, read_constant));

        let mut instrs = Vec::with_capacity(derived_defs.len());
        // The folded instructions have operands of their own, which go once
        // they have run.
        let mut operands = self.room_for(&derived_defs);
        let mut fold_operands = self.room_for(&fold_defs);
        let mut bound: Vec<CellIdx> = Vec::with_capacity(8);
        let mut value_types = vec![ValueType::Number; cells.len()];
        for &(s, ty) in &self.x.typed_slots {
            if Some(slot_to_cell[s.index()]) != dead_cell {
                value_types[slot_to_cell[s.index()].index()] = ty;
            }
        }
        // A restored value stays only in a cell of the type it was saved
        // as, and view state only while its default is the one it had
        // (ADR 0017); it wins over a seed, as a carried value does, and
        // counts as touched.
        let mut touched = self.x.session.touched.clone();
        for &(cell, p, at) in &unparked {
            let c = cell.index();
            let default = essential_defaults[c - n_const];
            cells[c] = if p.fits(value_types[c], default) {
                std::sync::Arc::make_mut(&mut touched).insert(at);
                // Nor does a copy with state take its source's value over it
                // once the build has computed (#3800).
                late_seeds.retain(|&(late, _)| late != cell);
                p.value
            } else {
                default
            };
        }
        let mut tapes = Vec::new();
        // Compile curves whose expression has a constant shape into tapes,
        // and take a constant shape's derivative once, unless the load asked
        // for engine sampling.
        #[cfg(feature = "testing")]
        let compile = !self.x.session.sample_with_engine;
        #[cfg(not(feature = "testing"))]
        let compile = true;
        let mut constant_shape: HashMap<SlotId, Option<Handle>> = HashMap::default();
        // The folded instructions, bound as any other and run once below.
        let mut folded = Vec::with_capacity(fold_defs.len());
        for &s in derived_defs.iter().chain(&fold_defs) {
            let (planned, start, count) = match &self.x.sources[s] {
                BuiltSource::Op(op, start, count) => (**op, *start, *count),
                _ => unreachable!(),
            };
            bound.clear();
            bound.extend(
                self.x.op_inputs[start.index()..start.index() + count as usize]
                    .iter()
                    .map(|&i| slot_to_cell[i.index()]),
            );
            // A planned template's leaves were slots; they are cells now.
            let mut spec = match planned {
                PlannedOp::Spec(spec) => spec,
                PlannedOp::Template {
                    template,
                    post,
                    blank,
                    ..
                } => {
                    let tree = rebind(&self.x.sym_templates[template.index()], &slot_to_cell);
                    let template = self.x.engine.import(&tree);
                    if blank {
                        OpSpec::Sym(SymKind::InstantiateBlank { template, post })
                    } else {
                        OpSpec::Sym(SymKind::Instantiate { template, post })
                    }
                }
            };
            // A math the build was asked to show as written though its value
            // is math, no number (`e`, a group's `x y`): it is its text
            // already, and copied as it is, a write to it with it.
            if matches!(spec, OpSpec::Sym(SymKind::NumberAsWritten { .. }))
                && value_types[bound[0].index()] == ValueType::Math
            {
                spec = OpSpec::Copy;
                bound.truncate(1);
                value_types[slot_to_cell[s].index()] = ValueType::Math;
            }
            if let OpSpec::Sym(kind) = spec {
                if kind.makes_math() {
                    value_types[slot_to_cell[s].index()] = ValueType::Math;
                }
                if kind.makes_text() {
                    value_types[slot_to_cell[s].index()] = ValueType::Text;
                }
                // A text-reading operator, and a tuple, is told what each
                // input holds (ADR 0053, ADR 0064 §1), which its cell's
                // value does not say.
                if kind.reads_kinds() {
                    let types = bound.iter().map(|c| value_types[c.index()]);
                    spec = OpSpec::Sym(if bound.len() > crate::program::texts::KINDS_IN_MASK {
                        kind.with_kinds(self.x.engine.keep_kinds(types))
                    } else {
                        kind.typed(types)
                    });
                }
                // An operation may read nothing (a list emptied as a whole,
                // `newValue=""`): the first input is only a curve's.
                let input = self.x.op_inputs.get(start.index()).copied();
                // A derivative of a constant shape is taken once, here; the tick
                // only fills in the parameters.
                // A derivative in a function's own variable (ADR 0049) too,
                // when the variable is a constant.
                if compile
                    && matches!(kind, SymKind::Derivative | SymKind::DerivativeBy)
                    && let Some(d) = self.constant_shape(
                        SlotId::from_index(s),
                        &slot_to_cell,
                        &mut constant_shape,
                    )
                    && let Some(tree) = self.x.engine.export(d)
                {
                    bound.clear();
                    cell_leaves(&tree, &mut bound);
                    spec = OpSpec::Sym(SymKind::Instantiate {
                        template: d,
                        post: Post::Simplify,
                    });
                }
                // A function's curve (ADR 0049) of one piece on the whole
                // line, in a constant variable, is a curve as any other.
                if compile
                    && kind == SymKind::SampleFunction
                    && count as usize
                        == 2 + crate::program::DOMAIN_CELLS + crate::program::PIECE_CELLS
                    && let Some(piece) = self.whole_line_piece(start)
                    && let Some(h) = self.constant_shape(piece, &slot_to_cell, &mut constant_shape)
                    && let Some(var) = self.const_symbol(self.x.op_inputs[start.index() + 7])
                    && let Some(tape) = self.x.engine.curve(h, &var)
                {
                    let (lo, hi) = (bound[0], bound[1]);
                    bound.clear();
                    bound.extend([lo, hi]);
                    bound.extend_from_slice(&tape.params);
                    spec = OpSpec::Sym(SymKind::SampleTape {
                        tape: crate::program::TapeIdx::from_index(tapes.len()),
                    });
                    tapes.push(tape);
                }
                // A curve of a constant shape samples a compiled tape.
                if compile
                    && kind == SymKind::Sample
                    && let Some(input) = input
                    && let Some(h) = self.constant_shape(input, &slot_to_cell, &mut constant_shape)
                    && let Some(tape) = self.x.engine.curve(h, "x")
                {
                    let (lo, hi) = (bound[1], bound[2]);
                    bound.clear();
                    bound.extend([lo, hi]);
                    bound.extend_from_slice(&tape.params);
                    spec = OpSpec::Sym(SymKind::SampleTape {
                        tape: crate::program::TapeIdx::from_index(tapes.len()),
                    });
                    tapes.push(tape);
                }
            }
            let instr = Instr {
                out: slot_to_cell[s],
                op: spec.bind(
                    &bound,
                    if fold[s] {
                        &mut fold_operands
                    } else {
                        &mut operands
                    },
                ),
            };
            if fold[s] {
                folded.push(instr);
            } else {
                instrs.push(instr);
            }
        }
        // The exact numbers coordinates are written as (ADR 0141), of those
        // no reader has changed.
        let mut exact = crate::fx::FxMap::default();
        // A cell a copy with state starts from one so written has its text
        // too, while it holds that number.
        let seeded: crate::fx::FxMap<CellIdx, CellIdx> = (self.x.seeds.iter())
            .filter(|_| !self.x.exact_texts.is_empty())
            .map(|&(s, from)| (slot_to_cell[s.index()], slot_to_cell[from.index()]))
            .collect();
        let mut starts: crate::fx::FxMap<CellIdx, Vec<CellIdx>> = Default::default();
        for &(s, _) in &self.x.seeds {
            let cell = slot_to_cell[s.index()];
            let mut from = cell;
            for _ in 0..32 {
                match seeded.get(&from) {
                    Some(&further) => from = further,
                    None => break,
                }
            }
            if from != cell {
                starts.entry(from).or_default().push(cell);
            }
        }
        for &(slot, text) in &self.x.exact_texts {
            let cell = slot_to_cell[slot.index()];
            let BuiltSource::Given(v) = self.x.sources[slot.index()] else {
                continue;
            };
            let changed = (cell.index().checked_sub(n_const))
                .and_then(|k| essential_slots.get(k))
                .is_some_and(|at| touched.contains(at));
            let holds = |c: CellIdx| cells[c.index()].to_bits() == v.to_bits();
            let own = Some(cell) != dead_cell && !changed && holds(cell);
            let at: Vec<_> = (starts.remove(&cell).into_iter().flatten())
                .filter(|&c| holds(c))
                .chain(own.then_some(cell))
                .collect();
            if at.is_empty() {
                continue;
            }
            let dast = &self.x.compiled.dast.strings;
            let text = match text.index().checked_sub(dast.len()) {
                None => dast.get(text),
                Some(k) => &self.x.compiled.plans.extra_strings[k],
            };
            if let Some(h) = self.x.engine.exact_of_text(text) {
                exact.extend(at.into_iter().map(|c| (c, crate::program::Exact::new(h))));
            }
        }
        let decimal: crate::fx::HashSet<CellIdx> = (self.x.decimal_slots.iter())
            .map(|s| slot_to_cell[s.index()])
            .collect();
        let simplified: crate::fx::HashSet<CellIdx> = (self.x.simplified_slots.iter())
            .map(|s| slot_to_cell[s.index()])
            .collect();
        // The strings every later build appends to its own table, which a
        // folded join adds to (ADR 0053), so a string it makes keeps its id.
        let mut runtime_strings = self.x.session.runtime_strings.clone();
        // Run the folded instructions once, in an order of their own: each
        // reads only constants and the folds before it, so their outputs
        // are constants from here on (ADR 0028).
        if !folded.is_empty() {
            let (mut once, stuck) = Program::schedule(folded, cells.len(), fold_operands);
            blank(&stuck, &mut cells);
            if let (Some(ins), None) = (stuck.first(), &self.x.cycle) {
                let s = SlotId::below(n).find(|s| slot_to_cell[s.index()] == ins.out);
                self.x.cycle = s.map(|s| self.x.slots().slot_label(s));
            }
            once.tapes = tapes.clone();
            once.style_texts = self.x.style_texts.clone();
            let mut state = crate::program::SymState::new(&once);
            state.exact = std::mem::take(&mut exact);
            state.decimal = decimal.clone();
            state.simplified = simplified.clone();
            // The table the document will have: the build's own strings,
            // then those added since load.
            let mut strings = self.x.compiled.dast.strings.clone();
            for s in self
                .x
                .compiled
                .plans
                .extra_strings
                .iter()
                .chain(&runtime_strings)
            {
                strings.push(s);
            }
            let mut interned = None;
            once.run_all(
                &mut crate::program::SymRun {
                    state: &mut state,
                    engine: self.x.engine,
                    texts: Some(crate::program::Texts {
                        strings: &mut strings,
                        interned: &mut interned,
                        added: &mut runtime_strings,
                        typed: &self.x.session.typed,
                    }),
                },
                &mut cells,
            );
            exact = state.exact;
        }
        #[cfg(feature = "slot-records")]
        // What each template slot's cell is (`Structure::slot_classes`).
        let slot_classes: Vec<_> = {
            use crate::build::structure::SlotClass;
            SlotId::below(n)
                .filter(|&s| Some(slot_to_cell[s.index()]) != dead_cell)
                .filter(|&s| self.x.slots().template_slot(s).is_some())
                .map(|s| {
                    let (scope, tslot, _) = self.x.slots().essential_key(s);
                    let (template, _) = self.x.slots().template_slot(s).expect("a template slot");
                    let class = match self.x.sources[s.index()] {
                        BuiltSource::Alias(_) => SlotClass::Alias,
                        BuiltSource::Given(_) if essential[s.index()] => SlotClass::Essential,
                        BuiltSource::Op(..) if !fold[s.index()] => SlotClass::Derived,
                        BuiltSource::VecOut(head, _) if !fold[head.index()] => SlotClass::Derived,
                        BuiltSource::Given(_)
                        | BuiltSource::Const(_)
                        | BuiltSource::Op(..)
                        | BuiltSource::VecOut(..) => SlotClass::Constant {
                            value: cells[slot_to_cell[s.index()].index()],
                            document: self
                                .x
                                .compiled
                                .plans
                                .port_attrs(template, tslot)
                                .has(PortAttrs::DOCUMENT_CONSTANT),
                            marked: self
                                .x
                                .compiled
                                .plans
                                .port_attrs(template, tslot)
                                .has(PortAttrs::CONSTANT),
                        },
                        _ => SlotClass::Derived,
                    };
                    ((scope, template.get(), tslot), class)
                })
                .collect()
        };
        #[cfg(feature = "slot-records")]
        // What each template slot's cell holds (`Structure::slot_types`).
        let slot_types: Vec<_> = SlotId::below(n)
            .filter(|&s| Some(slot_to_cell[s.index()]) != dead_cell)
            .filter(|&s| self.x.slots().template_slot(s).is_some())
            .map(|s| {
                let (scope, tslot, _) = self.x.slots().essential_key(s);
                let (template, _) = self.x.slots().template_slot(s).expect("a template slot");
                let ty = value_types[slot_to_cell[s.index()].index()];
                ((scope, template.get(), tslot), ty)
            })
            .collect();

        // What a cycle's error names its cell by.
        let owners = {
            let slots = self.x.slots();
            super::CellOwners {
                cell_port: cell_def_slot
                    .iter()
                    .map(|&s| match s {
                        SlotId::NONE => (CompIdx::NONE, 0),
                        s => match self.x.slot_comp[s.index()] {
                            CompIdx::NONE => (CompIdx::NONE, 1),
                            comp => (comp, slots.port_of(comp, s) as u32),
                        },
                    })
                    .collect(),
            }
        };
        // Each component's prop cell indices, one component after another,
        // in port order; the cells themselves are not contiguous. An elided
        // port names the dead cell, as its slot did when it had one (ADR
        // 0123).
        let n_comps = self.x.components.len();
        let mut prop_base = Vec::with_capacity(n_comps);
        let mut prop_cells;
        {
            let slots = self.x.slots();
            prop_cells =
                Vec::with_capacity(CompIdx::below(n_comps).map(|c| slots.n_public(c)).sum());
            for c in CompIdx::below(n_comps) {
                prop_base.push(prop_cells.len() as u32);
                prop_cells.extend(
                    (0..slots.n_public(c)).map(|pi| slot_to_cell[slots.slot(c, pi).index()]),
                );
            }
        }
        self.x.components.prop_base = prop_base;
        self.x.components.prop_cells = prop_cells;
        // The echoes planned in ports of no table, which the view reads
        // by component (ADR 0124).
        let plans = self.x.compiled.plans;
        if !plans.echoes.is_empty() || !plans.clone_echoes.is_empty() {
            let slots = self.x.slots();
            let mut echo_cells = crate::fx::HashMap::default();
            for c in CompIdx::below(n_comps) {
                let ty = self.x.components.component_type[c.index()];
                // One boxed after it was planned has none of its ports.
                if ty.plays(crate::components::Role::Refused) {
                    continue;
                }
                for (op, _) in crate::components::derived::echoes_of(ty) {
                    if let Some(port) = slots.echo_port(c, op) {
                        let cell = slot_to_cell[slots.slot(c, port).index()];
                        echo_cells.insert((c, op), cell);
                    }
                }
            }
            self.x.components.echo_cells = echo_cells;
        }
        self.x.components.entry_by_cell = std::mem::take(&mut self.x.entry_slots)
            .into_iter()
            .map(|(c, list, base, s)| (c, (list, base, slot_to_cell[s.index()])))
            .collect();
        self.x.components.chosen_links = std::mem::take(&mut self.x.link_chosen_slots)
            .into_iter()
            .map(|(c, attr, base, cells, of)| {
                let index = cells
                    .into_iter()
                    .map(|(s, neg)| (slot_to_cell[s.index()], neg))
                    .collect();
                (c, attr, crate::document::ChosenSettings { base, index, of })
            })
            .collect();
        let settings = std::mem::take(&mut self.x.settings_slots);
        let chosen = std::mem::take(&mut self.x.chosen_slots);
        [self.x.components.settings_by_cell, self.x.components.chosen] =
            [settings, chosen].map(|slots| {
                slots
                    .into_iter()
                    .map(|(c, base, cells, of)| {
                        let index = cells
                            .into_iter()
                            .map(|(s, neg)| (slot_to_cell[s.index()], neg))
                            .collect();
                        (c, crate::document::ChosenSettings { base, index, of })
                    })
                    .collect()
            });
        // The style overrides written as a reference, which the document
        // reads by component (#3010).
        let plans = self.x.compiled.plans;
        if !plans.style_overrides.is_empty() || !plans.clone_overrides.is_empty() {
            let slots = self.x.slots();
            let mut style_cells = crate::fx::HashMap::default();
            let mut scope_cells = std::collections::BTreeMap::new();
            for c in CompIdx::below(n_comps) {
                let node = self.x.components.dast_node[c.index()];
                for (k, s) in slots.overrides(c) {
                    let cell = slot_to_cell[s.index()];
                    if crate::style::is_scope_setting(k) {
                        // One of several copies: they share the values.
                        scope_cells.entry((node, k)).or_insert(cell);
                    } else {
                        style_cells.insert((c, k), cell);
                    }
                }
            }
            self.x.components.style_cells = style_cells;
            self.x.components.scope_style_cells = scope_cells;
        }
        // The definitions and palettes a repeat, a case or an option puts
        // in their scope, by the cases around each (#4195).
        let placed = &self.x.compiled.plans.styles.placed;
        if !placed.is_empty() {
            let table = &self.x.components;
            let mut styles = Vec::new();
            for c in CompIdx::below(n_comps) {
                let node = table.dast_node[c.index()];
                if !placed.contains(&node) {
                    continue;
                }
                let mut gates = Vec::new();
                let mut at = table.parent[c.index()];
                while at != CompIdx::NONE {
                    if let Some(active) = table.component_type[at.index()].gate_prop() {
                        let base = table.prop_base[at.index()] as usize;
                        gates.push(table.prop_cells[base + active]);
                    }
                    at = table.parent[at.index()];
                }
                styles.push((node, gates));
            }
            self.x.components.placed_styles = styles;
        }
        // What each element that reads the first items of a collection
        // counts them by.
        let mut capped = Vec::new();
        for inst in &self.x.instances {
            let plan = self.x.compiled.plans.templates[inst.template.index()].plan(inst.elem);
            for c in plan.capped() {
                let slot = self.x.slots().slot(inst.comp, c.count.index());
                let cell = slot_to_cell[slot.index()];
                if Some(cell) != dead_cell {
                    capped.push((cell, inst.comp, c.read));
                }
            }
        }
        // The next session: this build's scopes and what is still parked;
        // the value store is shared, since the build only read it.
        let session = Session {
            seed: self.x.session.seed,
            variant: self.x.session.variant.clone(),
            #[cfg(feature = "testing")]
            sample_with_engine: self.x.session.sample_with_engine,
            scopes: self.x.scopes,
            values: self.x.session.values.clone(),
            counts: self.x.session.counts.clone(),
            parked,
            withheld: self.x.session.withheld.clone(),
            touched,
            made: self.x.session.made.clone(),
            submitted: self.x.session.submitted.clone(),
            runtime_strings,
            typed: self.x.session.typed.clone(),
            pool,
            last_build: (self.x.components.component_type.len(), self.x.sources.len()),
        };
        let structure = Structure {
            essential_slots,
            essential_keys,
            essential_defaults,
            repeats: self.x.repeats,
            gates: self.x.gates,
            lengths: self.x.lengths,
            weights: (self.x.weights.iter())
                .map(|&(s, key, drawn)| crate::build::Weight {
                    cell: slot_to_cell[s.index()],
                    key,
                    drawn,
                })
                .collect(),
            indexed: (self.x.present.iter())
                .map(|&(s, key, open)| crate::build::Indexed {
                    present: slot_to_cell[s.index()],
                    key,
                    open,
                })
                .collect(),
            sites: self.x.sites,
            copy_seeds,
            late_seeds,
            capped,
            #[cfg(feature = "slot-records")]
            walked_essential_slots,
            #[cfg(feature = "slot-records")]
            slot_classes,
            #[cfg(feature = "slot-records")]
            slot_types,
        };

        let mut strings = self.x.compiled.dast.strings.clone();
        for s in &self.x.compiled.plans.extra_strings {
            strings.push(s);
        }
        let mut components = self.x.components;
        components.component_type.shrink_to_fit();
        components.name.shrink_to_fit();
        components.parent.shrink_to_fit();
        components.child_start.shrink_to_fit();
        components.child_count.shrink_to_fit();
        components.child_list.shrink_to_fit();
        components.prop_cells.shrink_to_fit();
        components.dast_node.shrink_to_fit();
        components.scope.shrink_to_fit();
        components.referent.shrink_to_fit();
        Ok(BuildOutput {
            cells,
            n_essential,
            n_const,
            instrs,
            components,
            strings,
            root: self.x.root,
            structure,
            session,
            operands,
            value_types,
            tapes,
            style_texts: std::mem::take(&mut self.x.style_texts),
            holds,
            owners,
            cycle: self.x.cycle.take(),
            live,
            exact,
            decimal,
            simplified,
        })
    }

    /// Operands with room for what binding the instructions of `slots` adds:
    /// the tables are long, and grown one by one would each be held twice
    /// while they are copied.
    fn room_for(&self, slots: &[usize]) -> Operands {
        let (mut cells, mut syms) = (0, 0);
        for &s in slots {
            let BuiltSource::Op(op, _, count) = &self.x.sources[s] else {
                continue;
            };
            let sym = matches!(
                **op,
                PlannedOp::Template { .. } | PlannedOp::Spec(OpSpec::Sym(_))
            );
            syms += sym as usize;
            if sym || matches!(**op, PlannedOp::Spec(OpSpec::Vec(_))) {
                cells += *count as usize;
            }
        }
        let mut room = Operands::default();
        room.cells.reserve_exact(cells);
        room.syms.reserve_exact(syms);
        room
    }

    /// The value a slot holds when it is a constant, through aliases.
    fn const_value(&self, slot: SlotId) -> Option<f64> {
        let mut root = slot;
        while let BuiltSource::Alias(t) = self.x.sources[root.index()] {
            root = t;
        }
        match self.x.sources[root.index()] {
            BuiltSource::Const(v) => Some(v),
            _ => None,
        }
    }

    /// The name of the symbol a constant math slot holds (a function's
    /// variable, ADR 0049).
    fn const_symbol(&self, slot: SlotId) -> Option<String> {
        let v = self.const_value(slot)?;
        (!v.is_nan())
            .then(|| self.x.engine.symbol(Handle::from_value(v)))
            .flatten()
    }

    /// The expression slot of a [`SymKind::SampleFunction`] whose inputs
    /// from `start` are one piece with every domain, its own and the
    /// function's, a constant holding the whole line: a curve no domain
    /// cuts.
    fn whole_line_piece(&self, start: OpInputIdx) -> Option<SlotId> {
        let at = |k: usize| self.x.op_inputs[start.index() + k];
        let whole = |k: usize| {
            self.const_value(at(k)) == Some(f64::NEG_INFINITY)
                && self.const_value(at(k + 1)) == Some(f64::INFINITY)
        };
        (whole(2) && whole(8)).then(|| at(6))
    }

    /// The expression a slot will hold as a template over numeric cell
    /// leaves, when its shape is constant at build time: a constant handle, an
    /// instantiated template, or the derivative of one (taken here, once).
    /// `None` when it depends on a math cell whose shape can change, and for
    /// the derivative of what may be nothing, which is nothing.
    fn constant_shape(
        &mut self,
        slot: SlotId,
        slot_to_cell: &[CellIdx],
        memo: &mut HashMap<SlotId, Option<Handle>>,
    ) -> Option<Handle> {
        let mut root = slot;
        while let BuiltSource::Alias(t) = self.x.sources[root.index()] {
            root = t;
        }
        if let Some(&h) = memo.get(&root) {
            return h;
        }
        let source = match &self.x.sources[root.index()] {
            BuiltSource::Const(h) => Shaped::Const(*h),
            BuiltSource::Op(op, start, _) => Shaped::Op(**op, *start),
            _ => Shaped::Other,
        };
        let h = match source {
            Shaped::Const(h) if !h.is_nan() => Some(Handle::from_value(h)),
            Shaped::Op(
                PlannedOp::Template {
                    template,
                    blank: false,
                    ..
                },
                _,
            ) => {
                let tree = rebind(&self.x.sym_templates[template.index()], slot_to_cell);
                if has_math_leaf(&tree) {
                    None
                } else {
                    Some(self.x.engine.import(&tree))
                }
            }
            Shaped::Op(PlannedOp::Spec(OpSpec::Sym(SymKind::Derivative)), start) => {
                let input = self.x.op_inputs[start.index()];
                self.constant_shape(input, slot_to_cell, memo)
                    .filter(|&h| !self.x.engine.may_be_nothing(h))
                    .map(|h| self.x.engine.derivative(h, "x"))
            }
            Shaped::Op(PlannedOp::Spec(OpSpec::Sym(SymKind::DerivativeBy)), start) => {
                let input = self.x.op_inputs[start.index()];
                match self.const_symbol(self.x.op_inputs[start.index() + 1]) {
                    Some(var) => self
                        .constant_shape(input, slot_to_cell, memo)
                        .filter(|&h| !self.x.engine.may_be_nothing(h))
                        .map(|h| self.x.engine.derivative(h, &var)),
                    None => None,
                }
            }
            _ => None,
        };
        memo.insert(root, h);
        h
    }

    /// Give each seeded essential math cell its first expression: the
    /// source cell's value, unless the cell carried a value over from an
    /// earlier build. That the source is not computed, define checked
    /// (`prefill_rule`).
    fn seed_cells(
        &mut self,
        cells: &mut [f64],
        defaults: &mut [f64],
        n_const: usize,
        slot_to_cell: &[CellIdx],
        slot_cells: &SlotCells,
        dead_cell: Option<CellIdx>,
    ) -> Vec<(CellIdx, CellIdx)> {
        let mut late = Vec::new();
        if self.x.seeds.is_empty() {
            return late;
        }
        // Which seed sources hold math, from the few cells that are sources.
        let sources: HashSet<CellIdx> = self
            .x
            .seeds
            .iter()
            .map(|&(_, from)| slot_to_cell[from.index()])
            .collect();
        let math_cells: HashSet<CellIdx> = self
            .x
            .typed_slots
            .iter()
            .filter(|&&(_, ty)| ty == ValueType::Math)
            .map(|&(s, _)| slot_to_cell[s.index()])
            .filter(|c| sources.contains(c))
            .collect();
        for (k, &(s, from)) in self.x.seeds.iter().enumerate() {
            let (scope, tslot, _) = self.x.slots().essential_key(s);
            let carried = !self.x.reseed && self.x.session.carried(scope, tslot).is_some();
            let src = slot_to_cell[slot_cells.seed_source(&self.x, from).index()];
            if dead_cell == Some(slot_to_cell[s.index()]) {
                continue;
            }
            let as_math = |engine: &mut crate::sym::Engine, src: CellIdx| {
                let v = cells[src.index()];
                if math_cells.contains(&src) || v.is_nan() {
                    v
                } else {
                    engine.import(&Tree::<CellIdx>::Num(v)).to_value()
                }
            };
            // A matrix input's box (ADR 0045): its entry of the first
            // seed's matrix, else the second seed, which follows it.
            let seed = match self.x.seed_entries.get(&s) {
                // A copy with state's (ADR 0056): its source's value as it is.
                _ if self.x.copied_seeds.contains_key(&s) => cells[src.index()],
                Some(_) if k > 0 && self.x.seeds[k - 1].0 == s => continue,
                Some(&(row, col)) => {
                    let other = self.x.seeds[k + 1].1;
                    let other = slot_to_cell[slot_cells.seed_source(&self.x, other).index()];
                    let m = cells[src.index()];
                    let entry = (!m.is_nan() && math_cells.contains(&src))
                        .then(|| {
                            self.x
                                .engine
                                .matrix_entry(crate::sym::Handle::from_value(m), row, col)
                        })
                        .flatten();
                    match entry {
                        Some(h) => h.to_value(),
                        None => as_math(self.x.engine, other),
                    }
                }
                None => as_math(self.x.engine, src),
            };
            // The seed is an essential cell's default whether or not a
            // carried value replaces it (`Structure::essential_defaults`);
            // a seeded cell no student can write (ADR 0018) is a constant, at it.
            // `defaults` holds the essential cells', which follow the
            // `n_const` constants.
            let cell = slot_to_cell[s.index()].index();
            let essential = (n_const..n_const + defaults.len()).contains(&cell);
            if essential {
                defaults[cell - n_const] = seed;
            }
            if !carried || !essential {
                cells[cell] = seed;
            }
            // A copy's seed takes its source's value again once the build
            // has computed it, which a computed source has only then (ADR
            // 0056, decision 4).
            if self.x.copied_seeds.contains_key(&s) && (!carried || !essential) {
                late.push((CellIdx::from_index(cell), src));
            }
        }
        late
    }

    /// The instructions this build folds, by defining slot: an operator
    /// whose every input, and every flag that holds it, is a constant made
    /// in the slot's own scope or one around it, so it is evaluated once as
    /// the build ends and its outputs are constants. A counted value is never
    /// folded. Nothing folds where the load asked for every instruction.
    fn folded_slots(
        &self,
        slot_cells: &SlotCells,
        essential: &[bool],
        pruned: &dyn Fn(usize) -> bool,
    ) -> Vec<bool> {
        let n = self.x.sources.len();
        let mut fold = vec![false; n];
        if !self.x.compiled.plans.fold {
            return fold;
        }
        let counted = |s: SlotId| self.x.slots().port_attrs(s).has(PortAttrs::COUNTED);
        let candidates: Vec<SlotId> = SlotId::below(n)
            .filter(|&s| {
                slot_cells.defines(s)
                    && matches!(self.x.sources[s.index()], BuiltSource::Op(..))
                    // A style's words follow a reader's styles, given after
                    // the build (ADR 0126): never a constant.
                    && !matches!(
                        &self.x.sources[s.index()],
                        BuiltSource::Op(op, ..)
                            if matches!(**op, PlannedOp::Spec(OpSpec::Sym(SymKind::StyleText { .. })))
                    )
                    // A curve is drawn with more points than its samples
                    // where it bends, by what computes them (`view::refine`).
                    && !matches!(
                        &self.x.sources[s.index()],
                        BuiltSource::Op(op, ..)
                            if matches!(
                                **op,
                                PlannedOp::Spec(OpSpec::Sym(
                                    SymKind::Sample | SymKind::SampleFunction
                                ))
                            )
                    )
                    && !pruned(s.index())
                    && !counted(s)
            })
            .collect();
        loop {
            let mut changed = false;
            for &s in &candidates {
                if fold[s.index()] {
                    continue;
                }
                let scope = self.x.slot_scope[s.index()];
                let def = slot_cells.def_of(&self.x, s, &self.x.sources[s.index()]);
                let constant = def.needs().all(|input| {
                    let d = slot_cells.def(slot_cells.cell_of(input));
                    let made = match self.x.sources[d.index()] {
                        BuiltSource::Const(_) => Some(d) != self.x.missing,
                        BuiltSource::Given(_) => !essential[d.index()],
                        BuiltSource::Op(..) => fold[d.index()],
                        BuiltSource::VecOut(head, _) => fold[head.index()],
                        _ => false,
                    };
                    made && self.encloses(self.x.slot_scope[d.index()], scope)
                });
                if constant {
                    fold[s.index()] = true;
                    changed = true;
                }
            }
            if !changed {
                return fold;
            }
        }
    }

    /// Whether scope `outer` is `inner` or one around it.
    fn encloses(&self, outer: ScopeId, mut inner: ScopeId) -> bool {
        loop {
            if inner == outer {
                return true;
            }
            if inner == ScopeId::DOCUMENT {
                return false;
            }
            inner = self.x.scopes[inner].0;
        }
    }
}

/// What `constant_shape` reads of a slot's source, copied out of the
/// build's sources so the engine can be used while matching on it.
enum Shaped {
    Const(f64),
    Op(PlannedOp, OpInputIdx),
    Other,
}

/// A template with its slot leaves replaced by cells.
fn rebind(t: &Tree<SlotId>, slot_to_cell: &[CellIdx]) -> Tree<CellIdx> {
    t.map_leaves(|s| slot_to_cell[s.index()])
}

fn has_math_leaf<L>(t: &Tree<L>) -> bool {
    match t {
        Tree::Cell { math, .. } => *math,
        Tree::ApplyCell { math, args, .. } => *math || args.iter().any(has_math_leaf),
        Tree::Num(_) | Tree::Sym(_) | Tree::Written(_) => false,
        Tree::Add(ts) | Tree::Mul(ts) | Tree::Call(_, ts) | Tree::Shape(_, ts) => {
            ts.iter().any(has_math_leaf)
        }
        Tree::Sub(a, b) | Tree::Div(a, b) | Tree::Pow(a, b) => has_math_leaf(a) || has_math_leaf(b),
        Tree::Neg(a) | Tree::Apply(_, a) => has_math_leaf(a),
    }
}

/// Distinct cell leaves of a tree, in first-seen order.
fn cell_leaves(t: &Tree<CellIdx>, out: &mut Vec<CellIdx>) {
    t.for_each_leaf(&mut |cell, _| {
        if !out.contains(&cell) {
            out.push(cell);
        }
    });
}

#[cfg(all(test, feature = "testing"))]
mod tests {
    use crate::build::PortAttrs;
    use crate::document::{Document, LoadOptions};
    use crate::testing::test_utils::dast_json;

    /// A constant a live cell reads that the record leaves dead, as a gap in
    /// the template graph's walk would, keeps its value in the build: the
    /// document loads and shows what it did (CORE-REQUESTS rows 182, 235).
    #[test]
    fn a_constant_the_record_leaves_dead_keeps_its_value() {
        let src = r#"<mathInput name="n" prefill="3"/><setup><repeatForSequence name="r" length="$n" valueName="v"><number>$v</number></repeatForSequence></setup><p name="p"><sort>$r</sort></p>"#;
        let dast = crate::dast::Dast::from_json(&dast_json(src)).unwrap();
        let mut compiled = crate::testing::compile(&dast).unwrap();
        let plans = &mut std::sync::Arc::get_mut(&mut compiled).unwrap().plans;
        let mut cleared = 0;
        for tpl in &mut plans.templates {
            for (e, el) in tpl.sealed.elems.iter().enumerate() {
                let plan = &tpl.tables.plans[e];
                let table = tpl.outlined.elems[e].component_type.prop_defs().len();
                for (pi, source) in plan.props.iter().enumerate().skip(table) {
                    if !matches!(
                        source,
                        crate::compile::ir::Source::Leaf(crate::compile::ir::Leaf::Const(_))
                    ) {
                        continue;
                    }
                    let at = el.slot_off.index() + pi;
                    let a = &mut tpl.checked.attrs[at];
                    if a.has(PortAttrs::LIVE) {
                        *a = a.without(PortAttrs::LIVE);
                        cleared += 1;
                    }
                }
            }
        }
        assert!(cleared > 0, "no hidden constant to leave dead");
        let (doc, _) = Document::settle_load(compiled, LoadOptions::default()).unwrap();
        let p = doc.resolve_path("p").unwrap();
        assert_eq!(doc.rendered_text(p), "1, 2, 3");
    }
}
