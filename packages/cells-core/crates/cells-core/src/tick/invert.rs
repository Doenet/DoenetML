//! The inversion engine: requests are gathered per producing instruction,
//! highest schedule position first, and inverted once; point groups are
//! kept together through lookahead.

use std::collections::BinaryHeap;
use std::hash::{BuildHasherDefault, Hasher};

/// A multiply-shift hash for cell and instruction indices.
#[derive(Default)]
struct IndexHasher(u64);

impl Hasher for IndexHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0.rotate_left(5) ^ b as u64).wrapping_mul(0x517c_c1b7_2722_0a95);
        }
    }
    fn write_u32(&mut self, n: u32) {
        self.0 = (self.0.rotate_left(5) ^ n as u64).wrapping_mul(0x517c_c1b7_2722_0a95);
    }
}

type HashMap<K, V> = std::collections::HashMap<K, V, BuildHasherDefault<IndexHasher>>;
type HashSet<K> = std::collections::HashSet<K, BuildHasherDefault<IndexHasher>>;

use crate::index::CellIdx;
use crate::order::InOrder;
use crate::program::Produced;
use crate::program::{InstrIdx, Program, SymRun};
use crate::program::{Op, PairBy, RigidOpts, SymKind, TextRead, VecOp, shape_pivot};
use crate::sym::{Handle, math_ops};
use crate::tick::Request;
use crate::tick::rigid::{Drag, same};
use crate::tick::snap::Pt;

/// A request on both cells of a point, issued together with others as a
/// point group: the renderer's whole-shape drag, or the points one inverse
/// moves at once.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PointRequest {
    /// The point's x and y cells.
    pub cells: [CellIdx; 2],
    /// The x and y asked for.
    pub values: [f64; 2],
}

/// Whether `kind` reads the whole of a math another way: as a list, a
/// vector or a matrix of its entries, or its rows or columns.
fn reads_whole(kind: SymKind) -> bool {
    matches!(
        kind,
        SymKind::EntriesList
            | SymKind::EntriesVector
            | SymKind::AsMatrix
            | SymKind::MatrixLines { .. }
    )
}

/// Whether point request `p` asks for the point where it is.
fn at_rest(cells: &[f64], p: &PointRequest) -> bool {
    p.cells
        .iter()
        .zip(p.values)
        .all(|(c, v)| cells.get(c.index()).is_some_and(|&now| now == v))
}

/// Tolerance for "this point landed where it was asked to".
const REALIZED_TOL: f64 = 1e-6;

/// The essential writes a set of requests resolves to.
#[derive(Debug, Clone, Default)]
pub struct Inversion {
    /// (essential cell, value), in resolution order, one entry per cell
    /// (the first write to a cell wins; a later one is not kept).
    pub writes: Vec<(CellIdx, f64)>,
    /// Requests that could not be inverted or landed on a constant.
    pub dropped: Vec<Request>,
    /// Whether two requests wrote one essential cell two different
    /// values (the first one is in `writes`). A point group whose
    /// lookahead does is dropped whole (ADR 0006).
    pub conflicting: bool,
    /// The exact number each written cell's value is, where a reader typed
    /// an exact one and it ran back through exact arithmetic (ADR 0141):
    /// the handle of the math, beside the number in `writes`.
    pub exact: Vec<(CellIdx, u32)>,
    /// Essential cells a number leaf of a template wrote a symbolic number
    /// to, an entry that is no number (ADR 0139, amended). The document
    /// keeps such a write only where the cell is a lowered math's value;
    /// a `<number>` takes no math.
    pub symbolic_leaves: Vec<CellIdx>,
    /// A matrix input's grid asked for a matrix of another size, as (the
    /// grid's cell, the matrix): the inversion writes the size alone, and
    /// the document asks the grid for the matrix again after the rebuild
    /// the size makes, when its boxes are there (#5249).
    pub regrids: Vec<(CellIdx, f64)>,
}

/// Whether two values written to one essential cell are the same: equal
/// bits (a handle, NaN), or numbers within rounding of each other.
fn same_write(a: f64, b: f64) -> bool {
    a.to_bits() == b.to_bits() || (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1.0)
}

/// Resolve requests to essential writes. Requests are gathered per
/// producing instruction, highest schedule position first, so every
/// request on an instruction's outputs is known before it is inverted
/// once; the input requests an inverse produces join the queue. Cells
/// in `essentials` are essential; a request landing on another
/// producer-less cell (a constant), or on a cell a `fixed` holds, is
/// dropped.
///
/// `groups` are points requested together: before such a
/// group is queued the engine asks what each point would actually
/// become, and if a strict subset is held back, all by the same shift,
/// the shift is applied to the rest, so a shape dragged against a
/// constrained point keeps its shape. The same happens to the point
/// groups an inverse produces.
pub fn invert_requests(
    program: &Program,
    sym: &mut SymRun,
    cells: &[f64],
    essentials: std::ops::Range<usize>,
    requests: &[Request],
    groups: &[Vec<PointRequest>],
) -> Inversion {
    // A request on a cell the document has not is dropped here, so the
    // engine below indexes only cells that exist (ADR 0114).
    let exists = |c: CellIdx| c.index() < cells.len();
    let (requests, unknown): (Vec<Request>, Vec<Request>) =
        requests.iter().partition(|r| exists(r.cell));
    let (groups, unknown_groups): (Vec<&Vec<PointRequest>>, Vec<&Vec<PointRequest>>) = groups
        .iter()
        .partition(|g| g.iter().all(|p| p.cells.iter().all(|&c| exists(c))));
    let requests = requests.as_slice();
    let mut engine = RequestEngine {
        exact: HashMap::default(),
        program,
        sym: sym.reborrow(),
        cells,
        essentials,
        pending: HashMap::default(),
        heap: BinaryHeap::new(),
        queued: HashSet::default(),
        write_index: HashMap::default(),
        inversion: Inversion::default(),
        origin: HashMap::default(),
        rank: 0,
        next_rank: 0,
        pending_rank: HashMap::default(),
        write_rank: Vec::new(),
        asked_cells: HashSet::default(),
        asking: false,
        extends: false,
        builds_on: false,
        holding: false,
        beside: false,
        entries_written: std::collections::BTreeSet::new(),
    };
    // Point groups rank before scalar requests: a drag's points are what
    // was asked, and scalar requests beside them are what a snap added
    // (members a sticky group moves along), so the drag's writes win.
    engine.next_rank = groups.iter().map(|g| 2 * g.len() as u32).sum();
    if let ([r], []) = (requests, groups.as_slice()) {
        engine.asked();
        engine.walk(r.cell, r.value, *r);
    } else {
        for &r in requests {
            engine.asked();
            engine.push_asked(r.cell, r.value, r);
        }
    }
    engine.next_rank = 0;
    engine.inversion.dropped.extend(unknown);
    engine
        .inversion
        .dropped
        .extend(unknown_groups.iter().flat_map(|g| {
            g.iter().map(|p| Request {
                cell: p.cells[0],
                value: p.values[0],
            })
        }));
    for g in groups {
        let origin = g
            .first()
            .map(|p| Request {
                cell: p.cells[0],
                value: p.values[0],
            })
            .unwrap_or(Request {
                cell: CellIdx::new(0),
                value: f64::NAN,
            });
        engine.push_group(g.clone(), origin, true, true);
    }
    engine.run();
    engine.inversion
}

/// What `cells` would hold for each requested cell if the requests were
/// applied: invert, overlay the essential writes on a copy, and evaluate
/// forward the instructions that read a changed value, up to the last
/// requested cell. The cells are not written; a symbolic instruction's
/// memo and the document's engine may be. Returns the inversion the
/// values come from.
#[allow(
    clippy::indexing_slicing,
    reason = "what `invert_requests` writes is an essential cell of `cells`, and a producer's position is the program's own"
)]
pub fn realize(
    program: &Program,
    sym: &mut SymRun,
    cells: &[f64],
    essentials: std::ops::Range<usize>,
    requests: &[(CellIdx, f64)],
    out: &mut Vec<f64>,
) -> Inversion {
    realize_with(program, sym, cells, essentials, requests, None, out)
}

/// [`realize`], and last in `out` what cell `also`, asked for nothing,
/// would hold.
#[allow(
    clippy::indexing_slicing,
    reason = "as `realize`: a write is of an essential cell of `cells`, and a producer's position is the program's own"
)]
fn realize_with(
    program: &Program,
    sym: &mut SymRun,
    cells: &[f64],
    essentials: std::ops::Range<usize>,
    requests: &[(CellIdx, f64)],
    also: Option<CellIdx>,
    out: &mut Vec<f64>,
) -> Inversion {
    let reqs: Vec<Request> = requests
        .iter()
        .map(|&(cell, value)| Request { cell, value })
        .collect();
    let inv = invert_requests(program, sym, cells, essentials, &reqs, &[]);
    let mut scratch = cells.to_vec();
    for &(c, v) in &inv.writes {
        scratch[c.index()] = v;
    }
    let read = || requests.iter().map(|&(c, _)| c).chain(also);
    let hi = read()
        .filter(|&c| c.index() < cells.len())
        .filter_map(|c| program.producer_of(c))
        .max();
    if let Some(hi) = hi {
        for ins in &program.instrs[..=hi.index()] {
            if program.any_input_differs(ins, &scratch, cells) {
                program.step(ins, sym, &mut scratch, None);
            }
        }
    }
    // A cell the document has not (dropped by the inversion) reads as NaN.
    out.extend(read().map(|c| scratch.get(c.index()).copied().unwrap_or(f64::NAN)));
    inv
}

/// Where every point goes when those `landed` holds back from where they
/// were `asked` to be, some but not all, are held back by one shift: with
/// the others shifted as much.
fn shifted(asked: &[Pt], landed: &[Pt]) -> Option<Vec<Pt>> {
    let off = |(p, q): (&Pt, &Pt)| [q[0] - p[0], q[1] - p[1]];
    let near = |a: Pt, b: Pt| a.iter().zip(b).all(|(x, y)| (x - y).abs() <= REALIZED_TOL);
    let offs: Vec<Pt> = asked.iter().zip(landed).map(off).collect();
    let mut held = offs.iter().filter(|&&s| !near(s, [0.0; 2]));
    let &by = held.next()?;
    let rest = held.all(|&s| near(s, by));
    (rest && offs.iter().any(|&s| near(s, [0.0; 2])))
        .then(|| asked.iter().map(|p| [p[0] + by[0], p[1] + by[1]]).collect())
}

/// One run of the inversion engine.
struct RequestEngine<'a> {
    /// The exact number asked of each pending cell, beside its number,
    /// where the request carries one (ADR 0141).
    exact: HashMap<CellIdx, Handle>,
    program: &'a Program,
    sym: SymRun<'a>,
    cells: &'a [f64],
    essentials: std::ops::Range<usize>,
    /// Requested value per derived cell awaiting its producer's inverse.
    pending: HashMap<CellIdx, f64>,
    /// Producers with pending requests, highest schedule position first.
    heap: BinaryHeap<InstrIdx>,
    queued: HashSet<InstrIdx>,
    /// Position in `inversion.writes` of each essential cell written.
    write_index: HashMap<CellIdx, usize>,
    inversion: Inversion,
    /// The renderer's request each pending cell descends from, for the
    /// dropped list.
    origin: HashMap<CellIdx, Request>,
    /// The rank of what is being pushed: the place, among the requests
    /// asked (a point's x before its y), of the one it descends from.
    rank: u32,
    /// The next rank a request asked takes.
    next_rank: u32,
    /// The rank of each pending cell.
    pending_rank: HashMap<CellIdx, u32>,
    /// The rank of each write in `inversion.writes`, by position.
    write_rank: Vec<u32>,
    /// The produced cells a request names itself (a dragged point's
    /// coordinates), not through an inverse.
    asked_cells: HashSet<CellIdx>,
    /// Whether what is being pushed is a request's own cell.
    asking: bool,
    /// Whether what is pushed holds the write already made to its cell: an
    /// entry replaced in the value that write left (`value_after`).
    extends: bool,
    /// Whether what is pushed was worked out from the values the writes
    /// before it leave (`value_after`): it holds those, so it replaces one
    /// still pending whatever their ranks.
    builds_on: bool,
    /// Whether an entry that stays as it is has been written, to hold what
    /// it reads against a later write: the writes below it that change
    /// nothing are kept too.
    holding: bool,
    /// Whether, extending it, the write already made was to another entry
    /// of the value, rather than the value whole.
    beside: bool,
    /// The entries written so far, each the cell of the value it is in and
    /// its place there: a second write to one does not extend the first.
    entries_written: std::collections::BTreeSet<(CellIdx, u64)>,
}

/// Whether a reader typed `h` as a decimal (`2.5`), which a number keeps as
/// a decimal: a fraction an action simplified (`5/6`) is none (ADR 0141).
fn is_decimal(engine: &crate::sym::Engine, h: Handle) -> bool {
    engine.is_decimal_literal(h) && !engine.is_exact_number(h)
}

impl RequestEngine<'_> {
    /// Whether `a` and `b`, two writes to `cell`, are one math whose
    /// numbers differ by rounding alone (`(0.33, 1)` and
    /// `(0.33000000000000007, 1)`, #4844): `cell` is a math an operator
    /// reads, and each holds a handle. Asked only of writes that differ.
    fn same_math(&mut self, cell: CellIdx, a: f64, b: f64) -> bool {
        if a.is_nan() || b.is_nan() || a < 0.0 || b < 0.0 {
            return false;
        }
        // Read as a math by an operator whose first input is one: a
        // number read from it, or an entry of it.
        let program = self.program;
        let math = program.instrs.iter().any(|ins| match ins.op {
            Op::Sym(_, _, s, start) => {
                matches!(
                    program.syms.get(s.index()).map(|sym| sym.kind),
                    Some(
                        SymKind::Evaluate
                            | SymKind::Coordinate
                            | SymKind::EntryNumber
                            | SymKind::Entry
                            | SymKind::CoordEntry { .. }
                    )
                ) && program.operands_at(start, 1).first() == Some(&cell)
            }
            _ => false,
        });
        let engine = &mut self.sym.engine;
        // A value no stored expression's (one it holds is `len()` at most).
        let held = |v: f64| v.fract() == 0.0 && (v as usize) <= engine.len();
        if !math || !held(a) || !held(b) {
            return false;
        }
        let (a, b) = (Handle::from_value(a), Handle::from_value(b));
        match (engine.entries(a), engine.entries(b)) {
            (Some(xs), Some(ys)) => {
                xs.len() == ys.len()
                    && xs.into_iter().zip(ys).all(|(x, y)| {
                        let (x, y) = (engine.evaluate(x, None), engine.evaluate(y, None));
                        x.is_finite() && same_write(x, y)
                    })
            }
            (None, None) => {
                let (x, y) = (engine.evaluate(a, None), engine.evaluate(b, None));
                x.is_finite() && same_write(x, y)
            }
            _ => false,
        }
    }

    fn push(&mut self, cell: CellIdx, value: f64, origin: Request) {
        if self.program.holds.holds(cell, self.cells) {
            self.inversion.dropped.push(origin);
            return;
        }
        let Some(p) = self.program.producer_of(cell) else {
            if self.essentials.contains(&cell.index()) {
                match self.write_index.get(&cell) {
                    Some(&i) => {
                        let Some(&(_, before)) = self.inversion.writes.get(i) else {
                            return;
                        };
                        let rank = self.write_rank.get(i).copied().unwrap_or(u32::MAX);
                        // An entry written into the value the earlier write
                        // left holds that write too: both land (#2989),
                        // whichever ranks first where that was another
                        // entry (a vector's x, then its y).
                        let both = self.extends && (self.beside || self.rank == rank);
                        if !both
                            && !same_write(before, value)
                            && !self.same_math(cell, before, value)
                        {
                            self.inversion.conflicting = true;
                        }
                        let Some((_, earlier)) = self.inversion.writes.get_mut(i) else {
                            return;
                        };
                        // One drag or entry writing one value twice: the
                        // first write wins (INTERACTION-2.4), first by the
                        // request it descends from, for a point its first
                        // coordinate's, whatever order they resolve in.
                        if self.rank < rank || both {
                            *earlier = value;
                            // Its exact number goes with it.
                            self.inversion.exact.retain(|&(c, _)| c != cell);
                            if let Some(h) = self.exact.remove(&cell) {
                                self.inversion.exact.push((cell, h.get()));
                            }
                            if let Some(r) = self.write_rank.get_mut(i) {
                                *r = self.rank.min(rank);
                            }
                        }
                    }
                    None => {
                        self.write_index.insert(cell, self.inversion.writes.len());
                        self.inversion.writes.push((cell, value));
                        self.write_rank.push(self.rank);
                        if let Some(h) = self.exact.remove(&cell) {
                            self.inversion.exact.push((cell, h.get()));
                        }
                    }
                }
            } else {
                self.inversion.dropped.push(origin);
            }
            return;
        };
        // A cell the request names itself keeps what it asks against a
        // write an inverse derives for it from another cell asked (a
        // point's y reading its own x under a constraint, #3444): the
        // drag's x wins, as the current core's. Writes derived for one
        // cell otherwise follow one another, the last kept. One derived from
        // what comes first in the change (a control vector's x, which is its
        // own y's) is the first write, and wins (INTERACTION-2.4, #5260).
        if self.asking {
            self.asked_cells.insert(cell);
        } else if self.asked_cells.contains(&cell)
            && self.pending.contains_key(&cell)
            && !(self.pending_rank.get(&cell)).is_some_and(|&r| r > self.rank)
        {
            let rank = self.pending_rank.entry(cell).or_insert(self.rank);
            *rank = (*rank).min(self.rank);
            return;
        }
        // Of two writes of one change, the first is kept (INTERACTION-2.4).
        if !self.builds_on {
            // They disagree here as they would at a value of its own.
            if let Some(&other) = self.pending.get(&cell)
                && self
                    .pending_rank
                    .get(&cell)
                    .is_some_and(|&r| r != self.rank)
                && !same_write(other, value)
                && !self.same_math(cell, other, value)
            {
                self.inversion.conflicting = true;
            }
            if self.outranked(cell) {
                return;
            }
        }
        self.pending.insert(cell, value);
        self.origin.insert(cell, origin);
        let rank = self.pending_rank.entry(cell).or_insert(self.rank);
        *rank = (*rank).min(self.rank);
        if self.queued.insert(p) {
            self.heap.push(p);
        }
    }

    /// Whether a write asked of the produced `cell`, still pending, comes
    /// before what is being pushed.
    fn outranked(&self, cell: CellIdx) -> bool {
        self.pending.contains_key(&cell)
            && self.pending_rank.get(&cell).is_some_and(|&r| r < self.rank)
    }

    /// Make room for `n` ranks after `self.rank`, one for each entry of a
    /// tuple written entry by entry, before those that come after it.
    fn make_ranks(&mut self, n: u32) {
        let after = self.rank;
        let later = self.pending_rank.values_mut().chain(&mut self.write_rank);
        for r in later.filter(|r| **r > after) {
            *r = r.saturating_add(n);
        }
        self.next_rank = self.next_rank.saturating_add(n);
    }

    /// A request's own cell pushed: see [`Self::push`].
    fn push_asked(&mut self, cell: CellIdx, value: f64, origin: Request) {
        self.asking = true;
        self.push(cell, value, origin);
        self.asking = false;
    }

    /// A lone request, with nothing else pending: invert straight down
    /// through scalar operators, and hand back to the queue at a vector or
    /// symbolic operator.
    fn walk(&mut self, mut cell: CellIdx, mut value: f64, origin: Request) {
        loop {
            let p = self.program.producer_of(cell);
            let Some(p) = p.filter(|_| !self.program.holds.holds(cell, self.cells)) else {
                self.push(cell, value, origin);
                return;
            };
            let Some(op) = self.program.instrs.get(p.index()).map(|ins| ins.op) else {
                self.inversion.dropped.push(origin);
                return;
            };
            if matches!(op, Op::Vec(..) | Op::Sym(..)) {
                self.push(cell, value, origin);
                return;
            }
            match op.invert(self.cells, value) {
                Some((c, v)) => {
                    self.exact_step(op, cell, c);
                    (cell, value) = (c, v)
                }
                None => {
                    self.inversion.dropped.push(origin);
                    return;
                }
            }
        }
    }

    /// Whether `cell` is a coordinate of a vertex a drag places, which an
    /// attraction draws where it belongs: until it is placed it is where its
    /// author starts it, a symbol too (`defaultPoint="(a,b)"`), and a drag
    /// gives it its place (#5535).
    fn is_placed(&self, mut cell: CellIdx) -> bool {
        loop {
            let op = (self.program.producer_of(cell))
                .and_then(|p| self.program.instrs.get(p.index()))
                .map(|ins| ins.op);
            let Some(Op::Vec(n_in, _, v, start)) = op else {
                return false;
            };
            let Some(vec) = self.program.vecs.get(v.index()) else {
                return false;
            };
            match vec {
                VecOp::Attract => return true,
                // One a live count shows, or a lock leaves where it is.
                VecOp::Choose { .. } => {
                    let inputs = self.program.operands_at(start, n_in as usize);
                    let picked = (inputs.first())
                        .and_then(|c| self.cells.get(c.index()))
                        .and_then(|&choice| vec.picked(choice))
                        .and_then(|k| inputs.get(k));
                    let Some(&c) = picked else {
                        return false;
                    };
                    cell = c;
                }
                _ => return false,
            }
        }
    }

    /// Queue a point group after the equal-shift rule. A group of several
    /// points whose inversion writes one essential cell two different
    /// values (the vertices `$P` and `3$P` of a shape dragged whole, which
    /// one shift cannot move together) is dropped whole: whichever write
    /// came later would land it elsewhere than asked (ADR 0006).
    fn push_group(
        &mut self,
        mut pts: Vec<PointRequest>,
        origin: Request,
        top: bool,
        first_wins: bool,
    ) {
        // A point dragged alone whose coordinate is no number now, a
        // symbol (`(a, 2)`) or a blank, stays where it is, its other
        // coordinate too: a drag never leaves a value that isn't a number
        // (INTERACTION-1.4, #4775). A dimension it lacks (a vector of one
        // coordinate's y) is no such coordinate. Several points: below.
        if let [p] = pts[..]
            && top
            && !at_rest(self.cells, &p)
            && p.cells.iter().any(|c| {
                (self.cells.get(c.index()))
                    .is_some_and(|&x| crate::program::symbolic_handle(x).is_some())
            })
            && !p.cells.iter().all(|&c| self.is_placed(c))
        {
            // A coordinate that is a math whose value is a list (a
            // `<convertSetToList>`, `((1, 2), 3)`) is no number a drag
            // could leave there, and none it could write: it keeps its
            // value, and the others move (#4534, #4315).
            let held = p.cells.map(|c| {
                (self.cells.get(c.index()))
                    .and_then(|&x| crate::program::symbolic_handle(x))
                    .map(|h| self.sym.engine.is_list(f64::from(h)))
            });
            if held.contains(&Some(true)) && !held.contains(&Some(false)) {
                for ((cell, value), held) in p.cells.into_iter().zip(p.values).zip(held) {
                    if held == Some(true) {
                        self.inversion.dropped.push(Request { cell, value });
                    } else {
                        self.asked();
                        self.push_asked(cell, value, origin);
                    }
                }
                return;
            }
            self.inversion.dropped.push(origin);
            return;
        }
        if let Some(whole) = self.regular_whole(&pts) {
            pts = whole;
        }
        if pts.len() >= 2 {
            let reqs: Vec<(CellIdx, f64)> = pts
                .iter()
                .flat_map(|p| p.cells.into_iter().zip(p.values))
                .collect();
            let mut realized = Vec::with_capacity(reqs.len());
            let inv = realize(
                self.program,
                &mut self.sym,
                self.cells,
                self.essentials.clone(),
                &reqs,
                &mut realized,
            );
            // A point asked to a number that lands on none, a coordinate
            // that isn't a number (`(a, 0)`) or a blank one, can't move: the
            // whole object stays where it was (INTERACTION-1.4, #4062). So
            // does one dragged whose coordinate, the author's or the
            // reader's own, takes a number but isn't one now.
            let stuck = pts.iter().zip(realized.as_chunks::<2>().0).any(|(p, r)| {
                !at_rest(self.cells, p)
                    && p.cells.iter().zip(p.values).zip(r).any(|((c, v), r)| {
                        v.is_finite()
                            && (!r.is_finite()
                                || top && self.cells.get(c.index()).is_some_and(|x| !x.is_finite()))
                    })
            });
            if stuck {
                self.inversion.dropped.push(origin);
                return;
            }
            if inv.conflicting {
                // A point held where it is is kept only where it can be:
                // the points moved without it (a vector whose tail reads
                // its own displacement, #3369).
                let moved: Vec<PointRequest> = pts
                    .iter()
                    .copied()
                    .filter(|p| !at_rest(self.cells, p))
                    .collect();
                if !moved.is_empty() && moved.len() < pts.len() {
                    return self.push_group(moved, origin, top, first_wins);
                }
                // A drag whose writes disagree takes what they give, the
                // first write to a cell kept, with no shift
                // (INTERACTION-1.4): points read through plain arithmetic
                // (a segment's ends `($x,1) (2$x,3)`). A shape whose
                // points one vector instruction makes (a rigid polygon's)
                // stays put, and a group an inverse makes (a centroid's,
                // which must round-trip) is dropped (ADR 0006).
                let by_vector = !(top || first_wins)
                    || pts.iter().flat_map(|p| p.cells).any(|c| {
                        self.program
                            .producer_of(c)
                            .and_then(|i| self.program.instrs.get(i.index()))
                            .is_some_and(|ins| {
                                matches!(ins.op, Op::Vec(_, _, v, _)
                                    if matches!(self.program.vecs.get(v.index()), Some(VecOp::Shape { .. })))
                            })
                    });
                if by_vector {
                    self.inversion.dropped.push(origin);
                    return;
                }
                self.push_coordinates(pts, origin, top, first_wins);
                return;
            }
            let mut shift: Option<(f64, f64)> = None;
            let mut n_held = 0;
            let mut consistent = true;
            // `realize` gives one value per requested cell: two per point.
            for (p, &[rx, ry]) in pts.iter().zip(realized.as_chunks::<2>().0) {
                let (sx, sy) = (rx - p.values[0], ry - p.values[1]);
                if sx.abs() > REALIZED_TOL || sy.abs() > REALIZED_TOL {
                    n_held += 1;
                    // One asked where it is, that what the others write moves
                    // (the opposite corner of a rectangle whose corners read
                    // one value, the head of a vector given by its
                    // displacement), is held back by nothing: no shift.
                    consistent &= !at_rest(self.cells, p);
                    match shift {
                        None => shift = Some((sx, sy)),
                        Some((px, py))
                            if (px - sx).abs() <= REALIZED_TOL
                                && (py - sy).abs() <= REALIZED_TOL => {}
                        Some(_) => consistent = false,
                    }
                }
            }
            if let Some((sx, sy)) = shift
                && consistent
                && n_held < pts.len()
                && sx.is_finite()
                && sy.is_finite()
            {
                // A point asked where it is (the end a drag of the other
                // holds, #3369) stays: the shift carries the points moved.
                let mut shifted = pts.clone();
                for p in shifted.iter_mut().filter(|p| !at_rest(self.cells, p)) {
                    p.values[0] += sx;
                    p.values[1] += sy;
                }
                // What a constraint holds back lands where the shift puts
                // it. A point that reads another's value (a vector whose
                // tail and displacement are one input) is off again by as
                // much: the points take what their writes give, with no
                // shift (INTERACTION-1.4).
                if self.lands_as_asked(&shifted) {
                    pts = shifted;
                }
            }
        }
        // A point's coordinates asked at the top rank as requests of their
        // own, its x before its y; from an inverse, at the inverse's rank.
        self.push_coordinates(pts, origin, top, first_wins);
    }

    /// The coordinates of `pts` pushed, in their order; where `first_wins`,
    /// each a write of its own, those that stay as they are after those
    /// that change: a corner that moves writes the value both corners read,
    /// not the one that stays (INTERACTION-2.4).
    fn push_coordinates(
        &mut self,
        pts: Vec<PointRequest>,
        origin: Request,
        top: bool,
        first_wins: bool,
    ) {
        let mut coords: Vec<(CellIdx, f64)> = pts
            .into_iter()
            .flat_map(|p| p.cells.into_iter().zip(p.values))
            .collect();
        if top {
            for (cell, value) in coords {
                self.asked();
                self.push_asked(cell, value, origin);
            }
            return;
        }
        if first_wins {
            coords
                .as_mut_slice()
                .order_by_key(|&(cell, value)| self.cells.get(cell.index()) == Some(&value));
            self.make_ranks(coords.len() as u32);
        }
        for (cell, value) in coords {
            self.push(cell, value, origin);
            self.rank += u32::from(first_wins);
        }
    }

    /// Whether every point of `pts` asked to move would land where it is
    /// asked.
    fn lands_as_asked(&mut self, pts: &[PointRequest]) -> bool {
        let asked: Vec<(CellIdx, f64)> = pts
            .iter()
            .flat_map(|p| p.cells.into_iter().zip(p.values))
            .collect();
        let mut landed = Vec::with_capacity(asked.len());
        realize(
            self.program,
            &mut self.sym,
            self.cells,
            self.essentials.clone(),
            &asked,
            &mut landed,
        );
        pts.iter()
            .zip(landed.as_chunks::<2>().0)
            .filter(|(p, _)| !at_rest(self.cells, p))
            .all(|(p, r)| {
                p.values
                    .iter()
                    .zip(r)
                    .all(|(v, r)| (v - r).abs() <= REALIZED_TOL)
            })
    }

    /// Several vertices of one regular polygon asked together, a whole
    /// drag: its center is asked to their mean and its first vertex to
    /// the first one asked turned back about it, as the current core's
    /// regular polygon inverts its vertices (the mean of all of them, a
    /// vertex not asked where it is). None for any other group.
    fn regular_whole(&self, pts: &[PointRequest]) -> Option<Vec<PointRequest>> {
        let (head, _) = pts.split_first_chunk::<2>()?;
        let vertex = |p: &PointRequest| -> Option<[CellIdx; 6]> {
            let i = self.program.producer_of(p.cells[0])?;
            let ins = self.program.instrs.get(i.index())?;
            let Op::Vec(n_in, _, v, start) = ins.op else {
                return None;
            };
            let op = self.program.vecs.get(v.index())?;
            if !matches!(op, VecOp::RegularVertex) || ins.out != p.cells[0] {
                return None;
            }
            self.program
                .operands_at(start, n_in as usize)
                .first_chunk::<6>()
                .copied()
        };
        let at = |c: CellIdx| self.cells.get(c.index()).copied().unwrap_or(f64::NAN);
        let first = vertex(&head[0])?;
        let mut moved = (0.0, 0.0);
        for p in pts {
            if vertex(p)?[..5] != first[..5] {
                return None;
            }
            moved.0 += p.values[0] - at(p.cells[0]);
            moved.1 += p.values[1] - at(p.cells[1]);
        }
        let [cx, cy, vx, vy, n, k] = first;
        let n = at(n);
        let center = [at(cx) + moved.0 / n, at(cy) + moved.1 / n];
        let [px, py] = head[0].values;
        let (dx, dy) = (px - center[0], py - center[1]);
        let (s, c) = crate::fmath::sin_cos(-at(k) * std::f64::consts::TAU / n);
        let v = [center[0] + dx * c - dy * s, center[1] + dx * s + dy * c];
        if !center.iter().chain(&v).all(|x| x.is_finite()) {
            return None;
        }
        Some(vec![
            PointRequest {
                cells: [cx, cy],
                values: center,
            },
            PointRequest {
                cells: [vx, vy],
                values: v,
            },
        ])
    }

    /// Keeps the drag of a rigid or similarity shape of `n` points, asked
    /// as `produced` writes its points, to a move it may make
    /// (INTERACTION-1.4, [`Drag`]): where a constraint on some of them would
    /// deform it, the others take the shift the constraint gave, if that is
    /// a move it may make, else the nearest such move one of them landed on
    /// that they all accept. False, the drag refused, for none, and for one
    /// that would change `count`, how many points it has.
    fn keep_shape(
        &mut self,
        n: usize,
        opts: RigidOpts,
        inp: &[f64],
        desired: &[Option<f64>],
        produced: &mut Produced,
        count: Option<CellIdx>,
    ) -> bool {
        // Points of its own go where they are put.
        if (produced.writes.iter()).all(|(c, _)| self.essentials.contains(&c.index())) {
            return true;
        }
        let points = |x: &[f64]| x.as_chunks::<2>().0.to_vec();
        let from = points(inp.get(..2 * n).unwrap_or_default());
        // One with a vertex that isn't a number keeps what the drag gives.
        if !from.iter().flatten().all(|x| x.is_finite()) {
            return true;
        }
        let cells: Vec<CellIdx> = produced.writes.iter().map(|&(c, _)| c).collect();
        let asked = points(&produced.writes.iter().map(|&(_, v)| v).collect::<Vec<_>>());
        let moved: Vec<usize> = (desired.as_chunks::<2>().0.iter().enumerate())
            .filter(|(_, d)| d.iter().any(|d| d.is_some()))
            .map(|(k, _)| k)
            .collect();
        let turned_by = match moved[..] {
            [k] if opts.rotate || opts.dilate => from.get(k).copied(),
            _ => None,
        };
        let (px, py) = shape_pivot(n, opts.pivot, inp);
        let drag = Drag {
            opts,
            from,
            pivot: [px, py],
            turned_by,
            min_shrink: inp.get(2 * n + 2).copied().unwrap_or(0.0),
        };
        // One that would change how many points the shape has has no move of
        // those it has now.
        if let Some(count) = count {
            let asks: Vec<(CellIdx, f64)> =
                (cells.iter().copied().zip(asked.iter().flatten().copied())).collect();
            let mut out = Vec::with_capacity(asks.len() + 1);
            realize_with(
                self.program,
                &mut self.sym,
                self.cells,
                self.essentials.clone(),
                &asks,
                Some(count),
                &mut out,
            );
            let now = self.cells.get(count.index());
            if out.last() != now {
                return false;
            }
        }
        let mut lands = |to: &[Pt]| {
            let asks: Vec<(CellIdx, f64)> =
                (cells.iter().copied().zip(to.iter().flatten().copied())).collect();
            let mut out = Vec::with_capacity(asks.len());
            realize(
                self.program,
                &mut self.sym,
                self.cells,
                self.essentials.clone(),
                &asks,
                &mut out,
            );
            points(&out)
        };
        let landed = lands(&asked);
        if drag.allows(&landed) {
            return true;
        }
        let shift = shifted(&asked, &landed).filter(|_| opts.translate);
        let mut seen = vec![landed];
        let mut kept = None;
        if let Some(to) = shift {
            let landed = lands(&to);
            if drag.allows(&landed) {
                kept = Some(to);
            }
            seen.push(landed);
        }
        let kept = kept.or_else(|| {
            (drag.candidates(&seen, &asked).into_iter()).find(|to| same(&lands(to), to))
        });
        // Where it was is no move.
        let Some(to) = kept.filter(|to| !same(to, &drag.from)) else {
            return false;
        };
        for ((_, v), to) in produced.writes.iter_mut().zip(to.into_iter().flatten()) {
            *v = to;
        }
        true
    }

    /// Start the next request asked: what it pushes takes the next rank.
    fn asked(&mut self) {
        self.rank = self.next_rank;
        self.next_rank += 1;
    }

    /// How many entries operator `s` makes a tuple of, a point's coordinates.
    fn tuple_of(&self, s: crate::program::SymIdx) -> Option<usize> {
        match self.program.syms.get(s.index())?.kind {
            SymKind::Tuple { n, .. } => Some(n as usize),
            _ => None,
        }
    }

    /// Whether a write to entry `cell` of a list written whole lands: as
    /// [`lands`](Self::lands), through a number read as math that writes
    /// its number (`NumberAsMath { writes }`) to the number it reads.
    fn entry_lands(&self, mut cell: CellIdx) -> bool {
        for _ in 0..64 {
            let Some(p) = self.program.producer_of(cell) else {
                return self.lands(cell);
            };
            let op = self.program.instrs.get(p.index()).map(|ins| ins.op);
            let writes_number = |s: crate::program::SymIdx| {
                matches!(
                    self.program.syms.get(s.index()).map(|sym| sym.kind),
                    Some(
                        SymKind::NumberAsMath { writes: true, .. }
                            | SymKind::NumberAsWritten { .. }
                    )
                )
            };
            match op {
                Some(Op::Sym(_, _, s, start)) if writes_number(s) => {
                    if self.program.holds.holds(cell, self.cells) {
                        return false;
                    }
                    match self.program.operands_at(start, 1).first() {
                        Some(&input) => cell = input,
                        None => return false,
                    }
                }
                // A point: the tuple of its coordinates, each of which must.
                Some(Op::Sym(_, _, s, start)) if let Some(n) = self.tuple_of(s) => {
                    return !self.program.holds.holds(cell, self.cells)
                        && (self.program.operands_at(start, n).iter()).all(|&c| {
                            self.program.producer_of(c) != Some(p) && self.entry_lands(c)
                        });
                }
                // A symbolic operator with no way back (a collect's or a
                // repeat's values) takes no write.
                Some(Op::Sym(_, _, s, _))
                    if self
                        .program
                        .syms
                        .get(s.index())
                        .is_some_and(|sym| sym.kind.writes() == 0) =>
                {
                    return false;
                }
                _ => return self.lands(cell),
            }
        }
        false
    }

    /// Whether a write to `cell` lands: down through what computes it, it
    /// reaches a value a request writes that nothing holds. Past a vector
    /// or symbolic operator, or one of a scalar's that has no way back,
    /// it is taken to land.
    fn lands(&self, cell: CellIdx) -> bool {
        self.lands_through(cell, 6)
    }

    /// [`Self::lands`], through at most `formulas` maths each made of others:
    /// one deeper is taken to land.
    fn lands_through(&self, mut cell: CellIdx, formulas: u32) -> bool {
        for _ in 0..64 {
            if self.program.holds.holds(cell, self.cells) {
                return false;
            }
            let Some(p) = self.program.producer_of(cell) else {
                return self.essentials.contains(&cell.index());
            };
            let Some(op) = self.program.instrs.get(p.index()).map(|ins| ins.op) else {
                return false;
            };
            // A formula lands through the leaf it is solved for.
            if let Op::Sym(_, _, s, _) = op
                && let Some(SymKind::Instantiate { template, post }) =
                    self.program.syms.get(s.index()).map(|sym| sym.kind)
                && post.solves()
                && formulas > 0
            {
                let engine = &*self.sym.engine;
                let lands: HashSet<u32> = engine
                    .template_leaves(template)
                    .into_iter()
                    .map(|(cell, _)| cell)
                    .collect::<HashSet<u32>>()
                    .into_iter()
                    .filter(|&c| self.lands_through(CellIdx::new(c), formulas - 1))
                    .collect();
                return !engine
                    .template_reach(template, &|c| lands.contains(&c))
                    .is_empty();
            }
            // A choice lands through the branch it picks now: an entry of a
            // fixed list an index reads is a constant (INTERACTION-2.2).
            if let Op::Vec(n, _, v, start) = op
                && let Some(v) = self.program.vecs.get(v.index())
                && v.picks()
            {
                let ops = self.program.operands_at(start, n as usize);
                let choice = ops.first().and_then(|c| self.cells.get(c.index()));
                match choice.and_then(|&c| v.picked(c)).and_then(|i| ops.get(i)) {
                    Some(&branch) => {
                        cell = branch;
                        continue;
                    }
                    None => return false,
                }
            }
            if matches!(op, Op::Vec(..) | Op::Sym(..)) {
                return true;
            }
            let Some(&value) = self.cells.get(cell.index()) else {
                return false;
            };
            // The missing index of none chosen names no choice to ask for
            // back, but a place written there lands.
            if let Op::ChoiceIndex(a, _) = op {
                cell = a;
                continue;
            }
            match op.invert(self.cells, value) {
                Some((c, _)) => cell = c,
                None => return false,
            }
        }
        true
    }

    /// Whether the value `h` asked of `cell` has the entries its tuple has,
    /// in each tuple in it too, where the cell is a `<math>` written as one:
    /// an entry of another count is applied whole or not at all
    /// (INTERACTION-1.1).
    fn entries_fit(&mut self, cell: CellIdx, h: Handle) -> bool {
        let Some(Op::Sym(_, _, s, start)) = self
            .program
            .producer_of(cell)
            .and_then(|p| self.program.instrs.get(p.index()))
            .map(|ins| ins.op)
        else {
            return true;
        };
        let Some(kind) = self.program.syms.get(s.index()).map(|sym| sym.kind) else {
            return true;
        };
        match kind {
            SymKind::Instantiate { template, post } if post.solves() => {
                self.sym.engine.template_fits(template, h)
            }
            SymKind::Tuple { n, kinds } => {
                let inputs = self.program.operands_at(start, n as usize);
                let engine = &mut *self.sym.engine;
                let want: Option<Vec<Handle>> = (1..=n as usize)
                    .map(|k| engine.entry(h, k as f64))
                    .collect();
                match want {
                    Some(want) if engine.entry(h, n as f64 + 1.0).is_none() => {
                        want.iter().zip(inputs).enumerate().all(|(i, (&w, &c))| {
                            crate::program::texts::kind_at(kinds, i)
                                != crate::program::texts::KIND_MATH
                                || self.entries_fit(c, w)
                        })
                    }
                    _ => false,
                }
            }
            _ => true,
        }
    }

    /// Whether entry `cell` of a list written whole can hold `h`: a number
    /// read as math (`NumberAsMath`) takes no math that is no number.
    fn entry_takes(&mut self, cell: CellIdx, h: Handle) -> bool {
        // A point takes a tuple of as many coordinates.
        if let Some(p) = self.program.producer_of(cell)
            && let Some(&Op::Sym(_, _, s, start)) =
                (self.program.instrs.get(p.index())).map(|ins| &ins.op)
            && let Some(n) = self.tuple_of(s)
        {
            let coords = self.program.operands_at(start, n);
            // Arithmetic on tuples as the tuple it gives (#4857).
            let h = self.sym.engine.tuple_arithmetic(h, n).unwrap_or(h);
            return self.sym.engine.entry(h, n as f64 + 1.0).is_none()
                && coords.iter().enumerate().all(|(k, &c)| {
                    (self.sym.engine.entry(h, k as f64 + 1.0))
                        .is_some_and(|w| self.entry_takes(c, w))
                });
        }
        let number = (self.program.producer_of(cell))
            .and_then(|p| self.program.instrs.get(p.index()))
            .is_some_and(|ins| match ins.op {
                Op::Sym(_, _, s, _) => matches!(
                    self.program.syms.get(s.index()).map(|sym| sym.kind),
                    Some(SymKind::NumberAsMath {
                        writes: true,
                        symbolic: false
                    })
                ),
                _ => false,
            });
        !number || self.sym.engine.evaluate(h, None).is_finite()
    }

    /// What a write of `item`, its part of a text that is one list, asks of
    /// `cell`, an item of `kind` (`program::texts`): the text, or the
    /// number or the math it writes. None where the write would not land,
    /// or the item can't hold it.
    fn item_of_text(&mut self, cell: CellIdx, kind: u128, item: &str) -> Option<f64> {
        use crate::program::texts::{KIND_MATH, KIND_TEXT};
        // What the item is read from, through each operator that writes one
        // input: a number's text to its number.
        let (mut at, mut read) = (cell, kind);
        for _ in 0..64 {
            if self.program.holds.holds(at, self.cells) {
                return None;
            }
            let Some(&Op::Sym(_, _, s, start)) = (self.program.producer_of(at))
                .and_then(|p| self.program.instrs.get(p.index()))
                .map(|ins| &ins.op)
            else {
                break;
            };
            let sym = self.program.syms.get(s.index())?.kind;
            if sym.writes().count_ones() != 1 {
                break;
            }
            if let (KIND_TEXT, SymKind::MathText { number, latex, .. }) = (read, sym) {
                if latex {
                    return None;
                }
                read = if number {
                    crate::program::texts::KIND_NUMBER
                } else {
                    KIND_MATH
                };
            }
            let k = sym.writes().trailing_zeros() as usize;
            at = *self.program.operands_at(start, k + 1).get(k)?;
        }
        if !self.entry_lands(at) {
            return None;
        }
        if read != KIND_TEXT {
            let engine = &mut *self.sym.engine;
            let h = engine.math_of_text(&crate::sym::display::unicode_to_super_subscripts(item));
            // As one math or number takes a text: none that is no math, and
            // a number only one with a value.
            if read == KIND_MATH && engine.is_blank(h) && !item.is_empty() {
                return None;
            }
            if read != KIND_MATH {
                let v = engine.evaluate(h, None);
                if engine.is_blank(h) || !v.is_finite() {
                    return None;
                }
                if kind != KIND_TEXT {
                    return Some(v);
                }
            } else if kind == KIND_MATH {
                return Some(h.to_value());
            }
        }
        self.sym.texts.as_mut().map(|t| t.intern(item))
    }

    /// Whether `cell` is state no instruction computes: a write ends there.
    fn is_state(&self, cell: CellIdx) -> bool {
        self.program.producer_of(cell).is_none() && self.essentials.contains(&cell.index())
    }

    /// The cell a choice shows as `cell`, through each choice it is one of
    /// (`$cc` of a conditional), or `cell` itself: what a write to it lands on.
    fn chosen(&self, mut cell: CellIdx) -> CellIdx {
        while let Some(ins) =
            (self.program.producer_of(cell)).and_then(|p| self.program.instrs.get(p.index()))
            && let Op::Vec(n, _, v, start) = ins.op
            && let Some(vec) = self.program.vecs.get(v.index())
            && let inputs = self.program.operands_at(start, n as usize)
            && let Some(&choice) = inputs.first()
            && let Some(&one) = self
                .cells
                .get(choice.index())
                .and_then(|&c| inputs.get(vec.picked(c)?))
        {
            cell = one;
        }
        cell
    }

    /// Whether `cell` is the value of a math that is state, or an entry of
    /// one ([`SymKind::EntryNumber`]): a write there is written to the math.
    fn is_value_of_state(&self, cell: CellIdx) -> bool {
        (self.program.producer_of(cell))
            .and_then(|p| self.program.instrs.get(p.index()))
            .is_some_and(|ins| match ins.op {
                Op::Sym(_, _, s, start) => {
                    match self.program.syms.get(s.index()).map(|sym| sym.kind) {
                        Some(SymKind::EntryNumber) => true,
                        Some(SymKind::Evaluate) => (self.program.operands_at(start, 1).first())
                            .is_some_and(|&expr| self.is_state(expr)),
                        _ => false,
                    }
                }
                _ => false,
            })
    }

    /// How many choices the place in `cell` is one of, where it is a place
    /// chosen (`VecOp::ChosenPlaces`): a list input's entries written there
    /// must each name one, or none is written (INTERACTION-1.7).
    fn places(&self, cell: CellIdx) -> Option<f64> {
        let p = self.program.producer_of(cell)?;
        match self.program.instrs.get(p.index())?.op {
            Op::Vec(_, _, v, _) => match self.program.vecs.get(v.index())? {
                VecOp::ChosenPlaces { n } => Some(f64::from(*n)),
                _ => None,
            },
            _ => None,
        }
    }

    /// The exact number asked of `from`, run back through the scalar
    /// operator `op` to `to`, the input it writes, in the engine, where it
    /// stays exact (ADR 0141). Any other operator drops it.
    fn exact_step(&mut self, op: Op, from: CellIdx, to: CellIdx) {
        if self.exact.is_empty() {
            return;
        }
        let Some(d) = self.exact.remove(&from) else {
            return;
        };
        // A write kept over this one keeps its own.
        if self.outranked(to) {
            return;
        }
        // A `<number>` asked for 1/3 asks its source for the number.
        if self.sym.state.decimal.contains(&from) {
            return;
        }
        let num = |c: CellIdx| (None, self.cells.get(c.index()).copied().unwrap_or(f64::NAN));
        let d = (Some(d), f64::NAN);
        let engine = &mut *self.sym.engine;
        let h = match op {
            Op::Copy(..) | Op::Shown(..) | Op::NumberOrMath(..) => d.0,
            Op::Add(_, b) => engine.exact_arith('-', d, num(b)),
            Op::Sub(_, b) => engine.exact_arith('+', d, num(b)),
            Op::Mul(_, b) | Op::MulCoord(_, b) => engine.exact_arith('/', d, num(b)),
            Op::Div(_, b) | Op::Slope(_, b) => engine.exact_arith('*', d, num(b)),
            Op::RSub(_, b) => engine.exact_arith('-', num(b), d),
            Op::RDiv(_, b) => engine.exact_arith('/', num(b), d),
            Op::Negate(_) | Op::NegSlope(_) => engine.exact_arith('n', d, (None, f64::NAN)),
            _ => None,
        };
        if let Some(h) = h {
            self.exact.insert(to, h);
        }
    }

    /// What cell `c` holds once this inversion lands, as far as it is
    /// known: the value an essential write gives it, or the value asked
    /// of its producer, else its current value.
    fn value_after(&self, c: CellIdx) -> f64 {
        if let Some(&i) = self.write_index.get(&c)
            && let Some(&(_, v)) = self.inversion.writes.get(i)
        {
            return v;
        }
        if let Some(&v) = self.pending.get(&c) {
            return v;
        }
        self.cells.get(c.index()).copied().unwrap_or(f64::NAN)
    }

    /// The entries `cell` is reached by, itself first, each its operator,
    /// the cell of the value it is an entry of and its index: an entry of
    /// an entry (`$t[1][2]`) reaches on to the value holding both, and an
    /// entry of a math read another way (`$m.vector[2]`, #3444) to the math,
    /// its index 0, unless the one between is itself asked or holds a value
    /// of its own.
    fn entry_links(&self, mut cell: CellIdx) -> Vec<(SymKind, CellIdx, f64)> {
        let mut links = Vec::new();
        while let Some(ins) =
            (self.program.producer_of(cell)).and_then(|p| self.program.instrs.get(p.index()))
            && let Some(kind) = self.sym_kind(ins.op)
            && let whole = (reads_whole(kind) && !links.is_empty())
            && (whole
                || matches!(
                    kind,
                    SymKind::Entry
                        | SymKind::EntryInside { .. }
                        | SymKind::CoordEntry { .. }
                        | SymKind::ListItem
                ))
            && (links.is_empty()
                || !self.pending.contains_key(&cell) && !self.program.holds.holds(cell, self.cells))
        {
            let mut inputs = ins.op.inputs(&self.program.operands);
            if whole {
                let Some(of) = inputs.next() else { break };
                links.push((kind, of, 0.0));
                cell = of;
                continue;
            }
            let (Some(of), Some(k)) = (inputs.next(), inputs.next()) else {
                break;
            };
            let k = self.cells.get(k.index()).copied().unwrap_or(f64::NAN);
            links.push((kind, of, k));
            cell = of;
        }
        links
    }

    /// The value the last of `links` ([`Self::entry_links`]) reads, with
    /// the entry they reach replaced by `d`, and its cell: the value as the
    /// writes before this one left it, so a point's two coordinates, each
    /// an entry of one math, both land (#3444), however deep they are
    /// (#4548). None where there is no such entry.
    fn with_entry_at(
        &mut self,
        links: &[(SymKind, CellIdx, f64)],
        d: f64,
    ) -> Option<(CellIdx, f64)> {
        let of = links.last()?.1;
        let math = |x: f64| (!x.is_nan()).then(|| Handle::from_value(x));
        let mut d = math(d)?;
        let mut h = math(self.value_after(of))?;
        let engine = &mut *self.sym.engine;
        let mut held = Vec::with_capacity(links.len());
        for (at, &(kind, _, k)) in links.iter().enumerate().rev() {
            // A coordinate of arithmetic on tuples is one of the tuple it
            // gives, which the write replaces it with (#5745).
            if let SymKind::CoordEntry { point } = kind {
                h = engine.as_tuple(h);
                // A shape's point that is none yet, a number or a blank,
                // takes the coordinates written as one (#5965).
                if point && !engine.has_entries(h) && engine.is_coordinates(h) {
                    let blank = engine.blank();
                    h = engine.tuple(&[blank, blank]);
                }
            }
            held.push((kind, k, h));
            if at > 0 {
                h = match kind {
                    SymKind::EntriesList => math_ops::entries_list(engine, h),
                    SymKind::EntriesVector => math_ops::entries_vector(engine, h),
                    SymKind::AsMatrix => engine.as_matrix(h),
                    SymKind::MatrixLines { cols, matrices } => {
                        engine.matrix_lines(h, cols, matrices)
                    }
                    SymKind::ListItem => engine.list_item(h, k)?,
                    SymKind::EntryInside { coordinate: true } => engine.coordinate(h, k)?,
                    _ => engine.entry(h, k)?,
                };
            }
        }
        let mut first = true;
        for (kind, k, h) in held.into_iter().rev() {
            if reads_whole(kind) {
                d = match kind {
                    SymKind::EntriesList => math_ops::with_entries_list(engine, h, d)?,
                    SymKind::EntriesVector => math_ops::with_entries_vector(engine, h, d)?,
                    SymKind::MatrixLines { cols, .. } => engine.with_matrix_lines(h, d, cols)?,
                    _ => engine.with_matrix(h, d)?,
                };
                continue;
            }
            let none = match kind {
                // A coordinate of what has none is refused as it is written.
                SymKind::EntryInside { coordinate } => !coordinate && engine.is_scalar_value(h),
                SymKind::CoordEntry { .. } => !engine.is_coordinates(h),
                _ => false,
            };
            // Arithmetic on tuples written to an entry that is a tuple
            // is the tuple it gives (#4857).
            let coordinate = kind == SymKind::EntryInside { coordinate: true };
            let was = match coordinate {
                true => engine.coordinate(h, k),
                false => engine.entry(h, k),
            };
            if first && let Some(was) = was {
                d = engine.tuple_arithmetic_like(d, was);
            }
            first = false;
            d = match kind {
                _ if none => return None,
                SymKind::ListItem => engine.with_list_item(h, k, d)?,
                _ if coordinate => engine.with_coordinate(h, k, d)?,
                _ => engine.with_entry(h, k, d)?,
            };
        }
        Some((of, d.to_value()))
    }

    /// The symbolic operator of `op`, if it is one.
    fn sym_kind(&self, op: Op) -> Option<SymKind> {
        match op {
            Op::Sym(_, _, s, _) => self.program.syms.get(s.index()).map(|sym| sym.kind),
            _ => None,
        }
    }

    /// Drop the entries that stay as they are, but for one that a later
    /// write would move: it comes first, and keeps its value
    /// (INTERACTION-2.4).
    fn drop_idle(&mut self, produced: &mut Produced) {
        let kept = std::mem::take(&mut produced.kept);
        let reach: Vec<HashSet<(CellIdx, u64)>> = if kept.len() == produced.writes.len() {
            Vec::new()
        } else {
            let of = |&(cell, _): &(CellIdx, f64)| self.values_under(cell);
            produced.writes.iter().map(of).collect()
        };
        let mut at = 0;
        let mut holding = false;
        produced.writes.retain(|_| {
            let i = at;
            at += 1;
            if !kept.contains(&i) {
                return true;
            }
            let holds = reach.iter().enumerate().skip(i + 1).any(|(j, later)| {
                !kept.contains(&j) && reach.get(i).is_some_and(|own| !own.is_disjoint(later))
            });
            holding |= holds;
            holds
        });
        self.holding = holding;
    }

    /// What `cell` is computed from that a request may write: values, and
    /// entries of values, each the cell of the value and its place there
    /// (`u64::MAX` for the value itself). Two entries of one value are
    /// apart.
    fn values_under(&self, cell: CellIdx) -> HashSet<(CellIdx, u64)> {
        let mut found = HashSet::default();
        let mut seen = HashSet::default();
        let mut todo = vec![cell];
        while let Some(c) = todo.pop() {
            if !seen.insert(c) {
                continue;
            }
            let Some(p) = self.program.producer_of(c) else {
                if self.essentials.contains(&c.index()) {
                    found.insert((c, u64::MAX));
                }
                continue;
            };
            let Some(ins) = self.program.instrs.get(p.index()) else {
                continue;
            };
            let mut inputs = ins.op.inputs(&self.program.operands);
            let entry = matches!(
                self.sym_kind(ins.op),
                Some(
                    SymKind::Entry
                        | SymKind::EntryInside { .. }
                        | SymKind::CoordEntry { .. }
                        | SymKind::ListItem
                )
            );
            if entry && let (Some(of), Some(k)) = (inputs.next(), inputs.next()) {
                let k = self.cells.get(k.index()).copied().unwrap_or(f64::NAN);
                found.insert((of, k.to_bits()));
            } else {
                todo.extend(inputs);
            }
        }
        found
    }

    /// Whether the inverse of `op` writes a value's entries, each on its
    /// own, in their order.
    fn writes_by_entry(&self, op: Op) -> bool {
        // A place, then a size or another place (a rectangle's): the first
        // wins where both write one value (INTERACTION-2.4). A vector's
        // displacement is what its tail's write leaves of its head's.
        if let Op::Vec(_, _, v, _) = op {
            return matches!(self.program.vecs.get(v.index()), Some(VecOp::Pair { by, .. }) if !matches!(by, PairBy::Offset | PairBy::Back));
        }
        match self.sym_kind(op) {
            Some(
                SymKind::Tuple { .. }
                | SymKind::ListOf { .. }
                | SymKind::ListJoin { .. }
                | SymKind::Bracketed { .. }
                | SymKind::LiveList { .. },
            ) => true,
            Some(SymKind::Instantiate { template, post }) => {
                post.solves() && self.sym.engine.template_has_entries(template)
            }
            _ => false,
        }
    }

    /// Whether the inverse of `op` is worked out from what the writes made
    /// so far leave in its inputs ([`Self::value_after`]).
    fn builds_on(&self, op: Op) -> bool {
        match op {
            // A place and a size are writes of their own: the first wins.
            Op::Vec(..) => !self.writes_by_entry(op),
            Op::Sym(..) => matches!(
                self.sym_kind(op),
                Some(
                    SymKind::Entry
                        | SymKind::EntryInside { .. }
                        | SymKind::CoordEntry { .. }
                        | SymKind::ListItem
                        | SymKind::PointInSpace
                        | SymKind::EntriesList
                        | SymKind::EntriesVector
                        | SymKind::AsMatrix
                        | SymKind::MatrixLines { .. }
                        | SymKind::MatrixFit { .. }
                )
            ),
            _ => false,
        }
    }

    #[allow(
        clippy::indexing_slicing,
        clippy::expect_used,
        clippy::unreachable,
        reason = "cells are checked at the entry (`invert_requests`); instruction positions, operand ranges and outputs are the program's own; `desired` holds one entry per output"
    )]
    fn run(&mut self) {
        let mut desired: Vec<Option<f64>> = Vec::with_capacity(16);
        let mut produced = Produced::default();
        while let Some(p) = self.heap.pop() {
            self.queued.remove(&p);
            let ins = &self.program.instrs[p.index()];
            let n_out = ins.op.n_out();
            desired.clear();
            let mut origin = None;
            let mut rank = u32::MAX;
            for k in 0..n_out {
                let c = ins.out.offset(k);
                let d = self.pending.remove(&c);
                if d.is_some() {
                    origin = origin.or_else(|| self.origin.remove(&c));
                }
                if let Some(r) = self.pending_rank.remove(&c) {
                    rank = rank.min(r);
                }
                desired.push(d);
            }
            // What this inverse writes descends from its earliest asker.
            if rank != u32::MAX {
                self.rank = rank;
            }
            let origin = origin.unwrap_or(Request {
                cell: ins.out,
                value: f64::NAN,
            });
            produced.clear();
            self.extends = false;
            let ok = match ins.op {
                Op::Vec(n_in, _, v, start) => {
                    let v = self.program.vecs[v.index()];
                    let inputs = self.program.operands_at(start, n_in as usize);
                    // Each input as this inversion leaves it: a value it
                    // writes, or asks of an earlier producer, in the place
                    // of the current one, so a point group's points invert
                    // together (a line's second point from its first,
                    // moved in the same group, #3389).
                    let inp: Vec<f64> = inputs.iter().map(|&c| self.value_after(c)).collect();
                    let cur: Vec<f64> = (0..n_out)
                        .map(|k| self.cells[ins.out.index() + k])
                        .collect();
                    let as_math = matches!(v, VecOp::Centroid { .. })
                        && cur
                            .iter()
                            .any(|&x| crate::program::symbolic_handle(x).is_some());
                    let ok = if as_math {
                        crate::program::translate_as_math(
                            self.sym.engine,
                            [&inp, &cur],
                            &desired,
                            inputs,
                            &mut produced,
                        )
                    } else {
                        v.invert(inputs, &inp, &cur, &desired, &mut produced)
                    };
                    // What it computes is no symbolic number, even where its
                    // arithmetic left one's bits, a vertex `a` moved by `dx`
                    // (ADR 0139).
                    let writes = produced.writes.iter_mut().map(|(_, x)| x);
                    let points = produced.groups.iter_mut().flatten();
                    for x in writes.chain(points.flat_map(|p| &mut p.values)) {
                        if !as_math && !v.picks() && !v.constrains() {
                            *x = crate::program::unsymbolic(*x);
                        }
                    }
                    // The one chosen takes an exact number as it is (ADR 0141).
                    if v.picks()
                        && let [(to, _)] = produced.writes[..]
                        && let Some(h) = self.exact.remove(&ins.out)
                        && !self.outranked(to)
                    {
                        self.exact.insert(to, h);
                    }
                    ok && match v {
                        VecOp::Shape { n, opts } => {
                            let count = inputs.last().copied().filter(|_| opts.counted);
                            let n = usize::from(n);
                            self.keep_shape(n, opts, &inp, &desired, &mut produced, count)
                        }
                        _ => true,
                    }
                }
                // A point on a function's graph, whichever coordinate is
                // asked: the point asked, its parameter held in the domain.
                Op::Sym(_, _, s, start)
                    if let SymKind::OnFunction { flipped } = self.program.syms[s.index()].kind =>
                {
                    let ops = self.program.operands_at(start, 10);
                    let domain: Vec<f64> = ops[6..].iter().map(|c| self.cells[c.index()]).collect();
                    let mut any = false;
                    for (k, d) in desired.iter().enumerate() {
                        let Some(d) = d.filter(|d| !d.is_nan()) else {
                            continue;
                        };
                        let along = k == usize::from(flipped);
                        let d = if along {
                            crate::program::into_domain(d, &domain)
                        } else {
                            d
                        };
                        produced.write(ops[k], d);
                        any = true;
                    }
                    any
                }
                // A line's coefficients, read from an equation: the equation
                // with those asked, the others as they are, `0 = a x + b y +
                // c` as the current core writes it (#4102).
                Op::Sym(_, _, s, start)
                    if self.program.syms[s.index()].kind == SymKind::LineCoeffs =>
                {
                    let ops = self.program.operands_at(start, 3);
                    let [vx, vy] = [ops[1], ops[2]].map(|c| {
                        let h = self.cells[c.index()];
                        (!h.is_nan())
                            .then(|| self.sym.engine.symbol(Handle::from_value(h)))
                            .flatten()
                    });
                    let coeffs: [f64; 3] = std::array::from_fn(|k| {
                        desired[k].unwrap_or(self.cells[ins.out.index() + k])
                    });
                    match (vx, vy) {
                        (Some(vx), Some(vy))
                            if coeffs.iter().all(|v| v.is_finite())
                                && (coeffs[0] != 0.0 || coeffs[1] != 0.0) =>
                        {
                            let h = self.sym.engine.line_equation_of(coeffs, &vx, &vy);
                            produced.write(ops[0], h.to_value());
                            true
                        }
                        _ => false,
                    }
                }
                // A made row's anchor (#4378): the sort's list of anchors
                // with that row's set, each coordinate not asked kept, so one
                // asked through its second alone (a drag along one axis).
                Op::Sym(_, _, s, start)
                    if self.program.syms[s.index()].kind == SymKind::RowAnchor =>
                {
                    let inputs = self.program.operands_at(start, 2);
                    let (list, k) = (self.value_after(inputs[0]), self.cells[inputs[1].index()]);
                    let now = [ins.out.index(), ins.out.index() + 1].map(|c| self.cells[c]);
                    let want = |j: usize| desired.get(j).copied().flatten().unwrap_or(now[j]);
                    let (x, y) = (want(0), want(1));
                    if k.is_finite() && k >= 1.0 && x.is_finite() && y.is_finite() {
                        let list = (!list.is_nan()).then(|| Handle::from_value(list));
                        let written = self.sym.engine.with_row_anchor(list, k as usize, x, y);
                        produced.write(inputs[0], written.to_value());
                        true
                    } else {
                        false
                    }
                }
                // A symbolic operator of several outputs asked through
                // others than its first: none has an inverse. Every arm
                // below reads the first.
                _ if desired.first().copied().flatten().is_none() => false,
                // A math input's value: write the constant expression.
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::Evaluate | SymKind::Coordinate | SymKind::EntryNumber
                    ) =>
                {
                    let expr = self.program.operands_at(start, 1)[0];
                    let d = desired[0].expect("the first output is asked: checked above");
                    let h = if let Some(h) = crate::program::symbolic_handle(d) {
                        // A coordinate that is no number: its math.
                        f64::from(h)
                    } else if let Some(h) = self.exact.remove(&ins.out) {
                        // The exact number a reader typed (ADR 0141),
                        // which goes on as exact.
                        self.exact.insert(expr, h);
                        h.to_value()
                    } else if d.is_nan() {
                        f64::NAN
                    } else {
                        self.sym.engine.num(d).to_value()
                    };
                    produced.write(expr, h);
                    true
                }
                // The place of a text among texts, or of an expression
                // among expressions (a choice input bound to a value,
                // choiceInput.bind): the one at the place asked, written to
                // the value; a place naming none refused.
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::TextPlace { .. }
                            | SymKind::MathPlace { .. }
                            | SymKind::NumberPlace { .. }
                    ) =>
                {
                    let kind = self.program.syms[s.index()].kind;
                    let (SymKind::TextPlace { n }
                    | SymKind::MathPlace { n }
                    | SymKind::NumberPlace { n }) = kind
                    else {
                        unreachable!("matched above")
                    };
                    let inputs = self.program.operands_at(start, 1 + n as usize);
                    let d = desired[0].expect("the first output is asked: checked above");
                    // A missing or blank one (a choice with no text)
                    // writes nothing.
                    let math = matches!(kind, SymKind::MathPlace { .. });
                    let at = (d.fract() == 0.0 && d >= 1.0 && d <= f64::from(n))
                        .then(|| self.value_after(inputs[d as usize]))
                        .filter(|w| {
                            !w.is_nan()
                                && !(math && self.sym.engine.is_blank(Handle::from_value(*w)))
                        });
                    match at {
                        Some(w) => {
                            produced.write(inputs[0], w);
                            true
                        }
                        None => false,
                    }
                }
                // The text at a place (a choice input's selected value,
                // #3695): the place of the first text that is the text
                // asked, letter case and the spaces around it ignored,
                // written to the place; a text naming none refused.
                Op::Sym(_, _, s, start)
                    if matches!(self.program.syms[s.index()].kind, SymKind::PlaceText { .. }) =>
                {
                    let SymKind::PlaceText { n } = self.program.syms[s.index()].kind else {
                        unreachable!("matched above")
                    };
                    let inputs = self.program.operands_at(start, 2 + n as usize);
                    let d = desired[0].expect("the first output is asked: checked above");
                    let place = self.sym.texts.as_ref().and_then(|texts| {
                        let text_of = |x: f64| {
                            if crate::program::is_missing(x) {
                                String::new()
                            } else {
                                texts.get(x).unwrap_or("").trim().to_lowercase()
                            }
                        };
                        let asked = text_of(d);
                        (!asked.is_empty())
                            .then(|| {
                                (1..=n as usize)
                                    .find(|&i| text_of(self.value_after(inputs[1 + i])) == asked)
                            })
                            .flatten()
                    });
                    match place {
                        Some(i) => {
                            produced.write(inputs[0], i as f64);
                            true
                        }
                        None => false,
                    }
                }
                // The math at a place (a choice input of math choices'
                // selected value, #3731): the place of the first math
                // equal to the one asked written to the place; a math
                // equal to none, or a blank, refused.
                Op::Sym(_, _, s, start)
                    if matches!(self.program.syms[s.index()].kind, SymKind::PlaceMath { .. }) =>
                {
                    let SymKind::PlaceMath { n } = self.program.syms[s.index()].kind else {
                        unreachable!("matched above")
                    };
                    let inputs = self.program.operands_at(start, 2 + n as usize);
                    let d = desired[0].expect("the first output is asked: checked above");
                    let math = |x: f64| {
                        (!x.is_nan() && !crate::program::is_missing(x))
                            .then(|| Handle::from_value(x))
                    };
                    let place = math(d)
                        .filter(|&h| !self.sym.engine.is_blank(h))
                        .and_then(|h| {
                            (1..=n as usize).find(|&i| {
                                math(self.value_after(inputs[1 + i]))
                                    .is_some_and(|c| self.sym.engine.equals(h, c))
                            })
                        });
                    match place {
                        Some(i) => {
                            produced.write(inputs[0], i as f64);
                            true
                        }
                        None => false,
                    }
                }
                // The texts an item of a text names (a `selectMultiple`
                // choice input bound to a text, choiceInput.bind): the
                // texts whose bits are set, in order, joined by `, `,
                // written to the text; a number that is no set of the
                // places refused.
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::TextItemsNamed { .. }
                    ) =>
                {
                    let SymKind::TextItemsNamed { n, ordered, chosen } =
                        self.program.syms[s.index()].kind
                    else {
                        unreachable!("matched above")
                    };
                    let shown = n as usize;
                    let inputs =
                        (self.program).operands_at(start, 1 + (1 + usize::from(ordered)) * shown);
                    let d = desired[0].expect("the first output is asked: checked above");
                    // The text shown `k`-th, by its place among them.
                    let at = |k: usize| match ordered {
                        true => (self.value_after(inputs[1 + shown + k]) as usize).wrapping_sub(1),
                        false => k,
                    };
                    let whole = d.fract() == 0.0 && d >= 0.0 && d < 2f64.powi(i32::from(n));
                    let named: Option<Vec<String>> = whole
                        .then(|| {
                            let texts = self.sym.texts.as_ref()?;
                            Some(
                                (0..shown)
                                    .map(at)
                                    .filter(|&i| i < shown)
                                    .filter(|&i| (d / 2f64.powi(i as i32)).floor() % 2.0 == 1.0)
                                    .map(|i| {
                                        let x = self.value_after(inputs[1 + i]);
                                        texts.get(x).unwrap_or("").to_string()
                                    })
                                    .collect(),
                            )
                        })
                        .flatten();
                    match (named, self.sym.texts.as_mut()) {
                        (Some(named), _) if named.is_empty() && chosen => {
                            produced.write(inputs[0], crate::program::MISSING);
                            true
                        }
                        (Some(named), Some(texts)) => {
                            let joined = texts.intern(&named.join(", "));
                            produced.write(inputs[0], joined);
                            true
                        }
                        _ => false,
                    }
                }
                // The texts chosen (a text input bound to a `selectMultiple`
                // choice input, choiceInput.write, #3695): the texts an item
                // of the text asked names, ranked in order, and the rest not;
                // a text naming none refused.
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::TextsRanked { .. }
                    ) =>
                {
                    let SymKind::TextsRanked { n, ordered } = self.program.syms[s.index()].kind
                    else {
                        unreachable!("matched above")
                    };
                    let n = n as usize;
                    let inputs = (self.program).operands_at(start, (2 + usize::from(ordered)) * n);
                    let d = desired[0].expect("the first output is asked: checked above");
                    let mut named = self.sym.texts.as_ref().map_or_else(Vec::new, |texts| {
                        let text_of = |x: f64| match crate::program::is_missing(x) {
                            true => "",
                            false => texts.get(x).unwrap_or(""),
                        };
                        let shown: Vec<&str> = (inputs[n..2 * n].iter())
                            .map(|&c| text_of(self.value_after(c)))
                            .collect();
                        crate::program::text_ops::items_named(text_of(d), &shown)
                    });
                    if ordered {
                        let place = |i: usize| {
                            (inputs[2 * n..].iter())
                                .position(|&c| self.value_after(c) == (i + 1) as f64)
                        };
                        named.as_mut_slice().order_by_key(|&i| place(i));
                    }
                    let lands = !named.is_empty() || crate::program::is_missing(d);
                    for (i, &rank) in inputs[..n].iter().enumerate() {
                        let at = named.iter().position(|&k| k == i);
                        if lands {
                            produced.write(rank, at.map_or(0.0, |k| (k + 1) as f64));
                        }
                    }
                    lands
                }
                // A list of texts joined from others: each the items where
                // it stands, for as many as it holds (ACTIONS-1.4).
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::TextListJoin { .. }
                    ) =>
                {
                    use crate::program::text_ops::{SplitBy, joined_items, split};
                    let SymKind::TextListJoin { n, lists } = self.program.syms[s.index()].kind
                    else {
                        unreachable!("matched above")
                    };
                    let inputs = self.program.operands_at(start, n as usize);
                    // All of it or none (#4106).
                    let refused = !inputs.iter().all(|&c| self.entry_lands(c));
                    let d = desired[0].expect("the first output is asked: checked above");
                    match self.sym.texts.as_mut() {
                        Some(texts) if !refused => {
                            let want = split(texts.get(d).unwrap_or(""), SplitBy::ListEntry);
                            let have: Vec<Vec<String>> = inputs
                                .iter()
                                .enumerate()
                                .map(|(k, c)| {
                                    let text = texts.get(self.cells[c.index()]).unwrap_or("");
                                    joined_items(text, k < 64 && lists >> k & 1 == 1)
                                })
                                .collect();
                            let fits = want.len() == have.iter().map(Vec::len).sum::<usize>();
                            let mut at = 0;
                            for (&input, have) in inputs.iter().zip(&have).filter(|_| fits) {
                                let items: Vec<&str> =
                                    want[at..at + have.len()].iter().map(|x| x.trim()).collect();
                                at += have.len();
                                if items != *have {
                                    produced.write(input, texts.intern(&items.join(", ")));
                                }
                            }
                            fits
                        }
                        _ => false,
                    }
                }
                // A text that is one list: each item its part, split at the
                // commas outside brackets, all of them or none
                // (text.change, INTERACTION-1.3).
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::Join { writes: true, .. }
                    ) =>
                {
                    let SymKind::Join { n, kinds, .. } = self.program.syms[s.index()].kind else {
                        unreachable!("matched above")
                    };
                    let inputs = self.program.operands_at(start, n as usize);
                    let kinds = self.sym.engine.kinds(kinds, inputs.len());
                    let d = desired[0].expect("the first output is asked: checked above");
                    let want = (self.sym.texts.as_ref().and_then(|t| t.get(d)))
                        .map(crate::program::text_ops::list_items)
                        .filter(|want| want.len() == inputs.len());
                    let values: Option<Vec<f64>> = want.and_then(|want| {
                        (inputs.iter().zip(&want).enumerate())
                            .map(|(k, (&c, item))| self.item_of_text(c, kinds.at(k), item))
                            .collect()
                    });
                    match values {
                        None => false,
                        Some(values) => {
                            for (&input, v) in inputs.iter().zip(values) {
                                let have = self.cells[input.index()];
                                if v != have {
                                    produced.write(input, v);
                                } else {
                                    produced.keep(input, have);
                                }
                            }
                            true
                        }
                    }
                }
                // A subset of the reals: the desired subset, as the
                // subset writes it, to what it reads (`<subsetOfReals>`).
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::Subset {
                            part: crate::sym::SubsetPart::Value,
                            ..
                        }
                    ) =>
                {
                    let SymKind::Subset { inequalities, .. } = self.program.syms[s.index()].kind
                    else {
                        unreachable!("matched above")
                    };
                    let inputs = self.program.operands_at(start, 2);
                    let d = desired[0].expect("the first output is asked: checked above");
                    let var = self.cells[inputs[1].index()];
                    let h = if d.is_nan() || self.sym.engine.is_blank(Handle::from_value(d)) {
                        Some(f64::NAN)
                    } else {
                        let var = (!var.is_nan()).then(|| Handle::from_value(var));
                        let engine = &mut *self.sym.engine;
                        let h = engine.subset(
                            Handle::from_value(d),
                            var,
                            crate::sym::SubsetPart::Value,
                            inequalities,
                        );
                        // What is no subset (`x`) is refused, the subset
                        // kept (INTERACTION-1.1, #5493); a blank clears it.
                        (!engine.is_blank(h)).then(|| engine.subset_as_written(h).to_value())
                    };
                    match h {
                        Some(h) => {
                            produced.write(inputs[0], h);
                            true
                        }
                        None => false,
                    }
                }
                // A `<matrix>` of its entries (ADR 0060): a desired matrix
                // of its size writes each entry that is one cell alone
                // and changes, an expression to a math cell, its value to
                // a number; the rest stay.
                Op::Sym(_, _, s, _)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::Instantiate {
                            post: crate::program::Post::Matrix { .. },
                            ..
                        }
                    ) =>
                {
                    let SymKind::Instantiate {
                        template,
                        post: crate::program::Post::Matrix { rows, cols, .. },
                    } = self.program.syms[s.index()].kind
                    else {
                        unreachable!("matched above")
                    };
                    let d = desired[0].expect("the first output is asked: checked above");
                    let cur = self.cells[ins.out.index()];
                    let engine = &mut *self.sym.engine;
                    let leaves = engine.template_entry_cells(template);
                    let want = (!d.is_nan())
                        .then(|| engine.matrix_entries(Handle::from_value(d), rows, cols))
                        .flatten();
                    let have = (!cur.is_nan())
                        .then(|| engine.matrix_entries(Handle::from_value(cur), rows, cols))
                        .flatten();
                    match want {
                        Some(want) if want.len() == leaves.len() => {
                            for (k, (&w, leaf)) in want.iter().zip(&leaves).enumerate() {
                                if have.as_ref().is_some_and(|h| engine.equals_syntax(h[k], w)) {
                                    continue;
                                }
                                match leaf {
                                    Some((cell, true)) => {
                                        produced.write(CellIdx::new(*cell), w.to_value())
                                    }
                                    Some((cell, false)) => {
                                        let v = engine.evaluate(w, None);
                                        if v.is_finite() {
                                            produced.write(CellIdx::new(*cell), v);
                                        }
                                    }
                                    None => {}
                                }
                            }
                            true
                        }
                        _ => false,
                    }
                }
                // A matrix input's grid (#4549): a desired matrix of its
                // size writes each box whose entry changes. One of another
                // size (a tuple a column) writes the size alone, and the
                // document writes the matrix again once the rebuild has made
                // the boxes (#5249, `Inversion::regrids`).
                Op::Sym(n_in, _, s, start)
                    if self.program.syms[s.index()].kind == SymKind::Grid =>
                {
                    let inputs = self.program.operands_at(start, n_in as usize);
                    let [rows_cell, cols_cell, boxes @ ..] = inputs else {
                        unreachable!("a grid reads its size first")
                    };
                    let [rows, cols] = [rows_cell, cols_cell].map(|c| self.cells[c.index()] as u32);
                    let d = desired[0].expect("the first output is asked: checked above");
                    let want = (!d.is_nan())
                        .then(|| {
                            let h = Handle::from_value(d);
                            self.sym.engine.grid_entries(h, rows, cols)
                        })
                        .flatten();
                    // A value that is no matrix, as a number or a blank,
                    // writes no box, so no size either (ACTIONS-1.3).
                    let resized = (want.is_none() && !d.is_nan())
                        .then(|| {
                            let (engine, h) = (&mut self.sym.engine, Handle::from_value(d));
                            let (r, c) = engine.matrix_size(h);
                            engine.grid_entries(h, r, c).map(|_| (r, c))
                        })
                        .flatten()
                        .filter(|&size| size != (rows, cols));
                    if let Some((r, c)) = resized {
                        produced.write(*rows_cell, f64::from(r));
                        produced.write(*cols_cell, f64::from(c));
                        self.inversion.regrids.push((ins.out, d));
                        true
                    } else {
                        match want {
                            Some(want) if want.len() == boxes.len() => {
                                for (&w, &c) in want.iter().zip(boxes) {
                                    let now = self.cells[c.index()];
                                    let same = if now.is_nan() {
                                        self.sym.engine.is_blank(w)
                                    } else {
                                        self.sym.engine.equals_syntax(Handle::from_value(now), w)
                                    };
                                    if !same {
                                        produced.write(c, w.to_value());
                                    }
                                }
                                true
                            }
                            _ => false,
                        }
                    }
                }
                // A number read as math (a sort's number operand among
                // maths): the expression written,
                // evaluated, to the number, when it is a finite number;
                // dropped otherwise (#3859).
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::NumberAsMath { writes: true, .. }
                            | SymKind::NumberAsWritten { .. }
                    ) =>
                {
                    let (SymKind::NumberAsMath { symbolic, .. }
                    | SymKind::NumberAsWritten { symbolic }) = self.program.syms[s.index()].kind
                    else {
                        unreachable!("matched above")
                    };
                    let input = self.program.operands_at(start, 1)[0];
                    // A lowered math's formula as written, whose template
                    // solves for the value it reads.
                    let formula = match self.program.syms[s.index()].kind {
                        SymKind::NumberAsWritten { .. } => {
                            Some(self.program.operands_at(start, 2)[1])
                        }
                        _ => None,
                    };
                    let d = desired[0].expect("the first output is asked: checked above");
                    let v = if d.is_nan() {
                        f64::NAN
                    } else {
                        self.sym.engine.evaluate(Handle::from_value(d), None)
                    };
                    if v.is_finite() {
                        let at = self.chosen(input);
                        // An exact number typed goes on beside the number
                        // (ADR 0141).
                        if !is_decimal(self.sym.engine, Handle::from_value(d)) {
                            let typed = Handle::from_value(d);
                            let h = self.sym.engine.simplify(typed);
                            // Where it lands, a math's own number is shown
                            // as typed (`1+1`, math.content).
                            if self.is_state(at) || self.is_value_of_state(at) {
                                self.exact.insert(input, typed);
                            } else if self.sym.engine.is_exact_number(h) {
                                self.exact.insert(input, h);
                            }
                        }
                        // The same number written another way (`0.5` over
                        // `2/4`) is a change too.
                        if v != self.cells[input.index()]
                            || self.exact.contains_key(&input)
                            || self.sym.state.exact.contains_key(&at)
                        {
                            produced.write(input, v);
                        }
                        true
                    } else if symbolic
                        && !d.is_nan()
                        && !self.sym.engine.is_the_blank(Handle::from_value(d))
                        // A tuple, or arithmetic that gives one, is no
                        // coordinate: refused (INTERACTION-1.6, #4857). A
                        // `<math>5</math>` takes it, as any math.
                        && (matches!(
                            self.program.syms[s.index()].kind,
                            SymKind::NumberAsWritten { .. }
                        ) || !self.sym.engine.gives_entries(Handle::from_value(d)))
                    {
                        // A coordinate takes a math that is no number as a
                        // symbolic number (ADR 0139, #3441).
                        let math = self.sym.engine.symbolic_number(Handle::from_value(d));
                        produced.write(input, math);
                        true
                    } else if symbolic
                        && (d.is_nan() || self.sym.engine.is_the_blank(Handle::from_value(d)))
                    {
                        // A `<math>3</math>` or a coordinate takes a blank,
                        // as any math does: the missing value, not a
                        // symbolic number.
                        produced.write(input, crate::program::MISSING);
                        true
                    } else if let Some(formula) = formula
                        && !d.is_nan()
                        && !self.sym.engine.is_blank(Handle::from_value(d))
                    {
                        // Math that is no number runs back through the
                        // formula (`$a+1` set to `y` asks `a` for `y - 1`),
                        // kept only where a math holds it (ADR 0139).
                        produced.write(formula, d);
                        true
                    } else {
                        false
                    }
                }
                // A `<math>` written as a tuple, of its entries' cells (ADR
                // 0064 §1): a desired tuple of as many entries writes each
                // that changes, an expression to a math cell, its value to
                // a number; the rest stay. Any other value is dropped.
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::Tuple { .. } | SymKind::ListOf { .. }
                    ) =>
                {
                    let (SymKind::Tuple { n, kinds } | SymKind::ListOf { n, kinds }) =
                        self.program.syms[s.index()].kind
                    else {
                        unreachable!("matched above")
                    };
                    let list = matches!(self.program.syms[s.index()].kind, SymKind::ListOf { .. });
                    let inputs = self.program.operands_at(start, n as usize);
                    // A list written whole takes the value or none of it: an
                    // entry no write reaches (a fixed component, a sequence's
                    // value) refuses it all, so its input snaps back
                    // (ACTIONS-1.4, #4106).
                    let d = desired[0].expect("the first output is asked: checked above");
                    // Arithmetic on tuples asks for the tuple it gives
                    // (`2(3,4)` for a point, INTERACTION-1.6, #4857).
                    let d = match list || d.is_nan() {
                        true => d,
                        false => (self.sym.engine)
                            .tuple_arithmetic(Handle::from_value(d), n as usize)
                            .map_or(d, |h| h.to_value()),
                    };
                    let refused = match list {
                        true => !inputs.iter().all(|&c| self.entry_lands(c)),
                        false => !d.is_nan() && !self.entries_fit(ins.out, Handle::from_value(d)),
                    };
                    let engine = &mut *self.sym.engine;
                    let want: Option<Vec<Handle>> = (!d.is_nan() && !refused)
                        .then(|| {
                            let d = Handle::from_value(d);
                            (1..=n as usize)
                                .map(|k| engine.entry(d, k as f64))
                                .collect::<Option<Vec<_>>>()
                                .filter(|_| engine.entry(d, n as f64 + 1.0).is_none())
                        })
                        .flatten();
                    // All of a list's entries take theirs, or none does.
                    let want = want.filter(|want| {
                        !list || (want.iter().zip(inputs)).all(|(&w, &c)| self.entry_takes(c, w))
                    });
                    let engine = &mut *self.sym.engine;
                    let kinds = engine.kinds(kinds, inputs.len());
                    match want {
                        Some(want) => {
                            let mut all = true;
                            for (i, (&w, &input)) in want.iter().zip(inputs).enumerate() {
                                let have = self.cells[input.index()];
                                if kinds.at(i) == crate::program::texts::KIND_MATH {
                                    let same = !have.is_nan()
                                        && engine.equals_syntax(Handle::from_value(have), w);
                                    if !same {
                                        produced.write(input, w.to_value());
                                    } else {
                                        produced.keep(input, have);
                                    }
                                } else {
                                    let v = engine.evaluate(w, None);
                                    // A tuple's own number is shown as typed,
                                    // as a math's is (ADR 0141).
                                    let typed = !list
                                        && v.is_finite()
                                        && self.program.producer_of(input).is_none()
                                        && self.essentials.contains(&input.index())
                                        && !is_decimal(engine, w);
                                    if typed {
                                        self.exact.insert(input, w);
                                    }
                                    if v.is_finite()
                                        && (v != have
                                            || typed
                                            || self.sym.state.exact.contains_key(&input))
                                    {
                                        produced.write(input, v);
                                    } else if !list
                                        && !v.is_finite()
                                        && self.program.producer_of(input).is_none()
                                        && self.essentials.contains(&input.index())
                                        && !engine.is_the_blank(w)
                                    {
                                        // A tuple's own number takes a math
                                        // that is no number as a symbolic one
                                        // (ADR 0139); a `<number>` whose
                                        // value it shows takes none, which
                                        // the document sees to.
                                        produced.write(input, engine.symbolic_number(w));
                                    } else {
                                        produced.keep(input, have);
                                        all &= v.is_finite() || have.is_nan();
                                    }
                                }
                            }
                            // A number takes no math, and then none is taken.
                            all
                        }
                        None => false,
                    }
                }
                // A list joining lists (`<list>1 $mi</list>`, #4106): a value
                // of as many entries as it holds writes each entry, and each
                // list the items where it stands, so each list keeps its
                // count; another count writes nothing.
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::ListJoin { writes: true, .. }
                    ) =>
                {
                    let SymKind::ListJoin {
                        n, lists, kinds, ..
                    } = self.program.syms[s.index()].kind
                    else {
                        unreachable!("matched above")
                    };
                    let inputs = self.program.operands_at(start, n as usize);
                    // As a list of entries: all of it or none (#4106).
                    let refused = !inputs.iter().all(|&c| self.entry_lands(c));
                    let d = desired[0].expect("the first output is asked: checked above");
                    let engine = &mut *self.sym.engine;
                    let kinds = engine.kinds(kinds, inputs.len());
                    // Only one that holds math can be a list: a number is no
                    // handle.
                    let lists = (0..inputs.len().min(64))
                        .filter(|&k| kinds.at(k) == crate::program::texts::KIND_MATH)
                        .fold(0, |m, k| m | lists & 1 << k);
                    // Where each input's items stand, and how many it holds.
                    let widths: Vec<usize> = inputs
                        .iter()
                        .enumerate()
                        .map(|(k, input)| {
                            let have = self.cells[input.index()];
                            // A blank, or anything that is no list, is one
                            // entry, as the join reads it.
                            if k < 64 && lists >> k & 1 == 1 && engine.is_list(have) {
                                engine.list_count(Handle::from_value(have))
                            } else {
                                1
                            }
                        })
                        .collect();
                    let total: usize = widths.iter().sum();
                    let want: Option<Vec<Handle>> = (!d.is_nan() && !refused)
                        .then(|| {
                            let d = Handle::from_value(d);
                            (1..=total)
                                .map(|k| engine.entry(d, k as f64))
                                .collect::<Option<Vec<_>>>()
                                .filter(|_| engine.entry(d, total as f64 + 1.0).is_none())
                        })
                        .flatten();
                    // All of the entries take theirs, or none does.
                    let want = want.filter(|want| {
                        let mut at = 0;
                        inputs.iter().zip(&widths).all(|(&c, &w)| {
                            at += w;
                            w != 1 || self.entry_takes(c, want[at - 1])
                        })
                    });
                    let engine = &mut *self.sym.engine;
                    match want {
                        None => false,
                        Some(want) => {
                            let mut all = true;
                            let mut at = 0;
                            for (k, (&input, &w)) in inputs.iter().zip(&widths).enumerate() {
                                let items = &want[at..at + w];
                                at += w;
                                let have = self.cells[input.index()];
                                if k < 64 && lists >> k & 1 == 1 && engine.is_list(have) {
                                    let h = engine.list(items);
                                    let same = !have.is_nan()
                                        && engine.equals_syntax(Handle::from_value(have), h);
                                    if !same {
                                        produced.write(input, h.to_value());
                                    } else {
                                        produced.keep(input, have);
                                    }
                                } else if kinds.at(k) == crate::program::texts::KIND_MATH {
                                    let w = items[0];
                                    let same = !have.is_nan()
                                        && engine.equals_syntax(Handle::from_value(have), w);
                                    if !same {
                                        produced.write(input, w.to_value());
                                    } else {
                                        produced.keep(input, have);
                                    }
                                } else {
                                    let v = engine.evaluate(items[0], None);
                                    if v.is_finite() && v != have {
                                        produced.write(input, v);
                                    } else {
                                        produced.keep(input, have);
                                        all &= v.is_finite() || have.is_nan();
                                    }
                                }
                            }
                            // A number takes no math, and then none is taken.
                            all
                        }
                    }
                }
                // A math in brackets of lists and values (LISTS-2.9): each
                // item that changes is written where it stands, all of
                // them or none (INTERACTION-1.1, INTERACTION-1.3).
                Op::Sym(_, _, s, start)
                    if matches!(self.program.syms[s.index()].kind, SymKind::Bracketed { .. }) =>
                {
                    let SymKind::Bracketed {
                        n,
                        lists,
                        kinds,
                        brackets,
                    } = self.program.syms[s.index()].kind
                    else {
                        unreachable!("matched above")
                    };
                    let inputs = self.program.operands_at(start, n as usize);
                    let d = desired[0].expect("the first output is asked: checked above");
                    let kinds = self.sym.engine.kinds(kinds, inputs.len());
                    let is_math = |k| kinds.at(k) == crate::program::texts::KIND_MATH;
                    let engine = &mut *self.sym.engine;
                    let held: Vec<Handle> = inputs
                        .iter()
                        .enumerate()
                        .map(|(k, c)| {
                            let x = self.cells[c.index()];
                            if x.is_nan() {
                                engine.blank()
                            } else if is_math(k) {
                                Handle::from_value(x)
                            } else {
                                engine.num(x)
                            }
                        })
                        .collect();
                    let want = (!d.is_nan())
                        .then(|| {
                            engine.unbracketed(
                                &held,
                                lists,
                                brackets.shape(),
                                Handle::from_value(d),
                            )
                        })
                        .flatten();
                    let writes: Option<Vec<(CellIdx, f64)>> = want.and_then(|want| {
                        want.into_iter()
                            .enumerate()
                            .filter_map(|(k, w)| Some((k, w?)))
                            .map(|(k, w)| {
                                let v = if is_math(k) {
                                    w.to_value()
                                } else {
                                    self.sym.engine.evaluate(w, None)
                                };
                                (is_math(k) || v.is_finite()).then_some((inputs[k], v))
                            })
                            .collect()
                    });
                    match writes {
                        Some(writes) if writes.iter().all(|&(c, _)| self.entry_lands(c)) => {
                            for (cell, v) in writes {
                                produced.write(cell, v);
                            }
                            true
                        }
                        _ => false,
                    }
                }
                // A capped list read whole, of one-cell entries (a select's
                // values, #3892): a desired value of as many entries as are
                // live writes each that changes, one live entry the whole
                // value; an expression to a math cell, its value to a
                // number. Any other value is dropped. Of places chosen with
                // none chosen, one entry is the first (#3695); an entry
                // that names no place drops them all.
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::LiveList { width: 1, .. }
                    ) =>
                {
                    let SymKind::LiveList {
                        n, kinds, bracket, ..
                    } = self.program.syms[s.index()].kind
                    else {
                        unreachable!("matched above")
                    };
                    let inputs = self.program.operands_at(start, 1 + n as usize);
                    let live = self.cells[inputs[0].index()];
                    let m = if live.fract() == 0.0 && live >= 1.0 {
                        (live as usize).min(n as usize)
                    } else {
                        0
                    };
                    let d = desired[0].expect("the first output is asked: checked above");
                    let places = self.places(inputs[1]);
                    let m = if places.is_some() { m.max(1) } else { m };
                    let engine = &mut *self.sym.engine;
                    let kinds = engine.kinds(kinds, inputs.len());
                    // An entry that is a list shows its items, each no
                    // cell of its own to write. A number is no handle.
                    let nested = bracket == crate::sym::Bracketed::LIST
                        && (1..=m).any(|k| {
                            kinds.at(k) == crate::program::texts::KIND_MATH
                                && engine.is_list(self.cells[inputs[k].index()])
                        });
                    let want: Option<Vec<Handle>> = match m {
                        _ if d.is_nan() || nested => None,
                        0 => None,
                        1 if bracket != crate::sym::Bracketed::LIST => {
                            Some(vec![Handle::from_value(d)])
                        }
                        _ => {
                            let d = Handle::from_value(d);
                            // Arithmetic on tuples asks for the tuple it
                            // gives, for a point (#4857).
                            let d = match bracket == crate::sym::Bracketed::LIST {
                                true => d,
                                false => engine.tuple_arithmetic(d, m).unwrap_or(d),
                            };
                            (1..=m)
                                .map(|k| engine.entry(d, k as f64))
                                .collect::<Option<Vec<_>>>()
                                .filter(|_| engine.entry(d, m as f64 + 1.0).is_none())
                        }
                    };
                    let want = want.filter(|want| {
                        places.is_none_or(|n| {
                            want.iter().all(|&w| {
                                let v = engine.evaluate(w, None);
                                v.fract() == 0.0 && v >= 1.0 && v <= n
                            })
                        })
                    });
                    match want {
                        Some(want) => {
                            for (i, (&w, &input)) in want.iter().zip(&inputs[1..]).enumerate() {
                                let have = self.cells[input.index()];
                                if kinds.at(i + 1) == crate::program::texts::KIND_MATH {
                                    let same = !have.is_nan()
                                        && engine.equals_syntax(Handle::from_value(have), w);
                                    if !same {
                                        produced.write(input, w.to_value());
                                    } else {
                                        produced.keep(input, have);
                                    }
                                } else {
                                    let v = engine.evaluate(w, None);
                                    if v.is_finite() && v != have {
                                        produced.write(input, v);
                                    } else {
                                        produced.keep(input, have);
                                    }
                                }
                            }
                            true
                        }
                        None => false,
                    }
                }
                // A `<math>` of maths and references: the desired
                // expression solved for its one changeable leaf, an
                // expression to a math cell, its value to a number, each
                // entry of a tuple on its own (INTERACTION-1.3); those that
                // change. One that is not so solved is dropped
                // (INTERACTION-2.2).
                Op::Sym(_, _, s, _)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::Instantiate { post, .. } if post.solves()
                    ) =>
                {
                    let SymKind::Instantiate { template, post } = self.program.syms[s.index()].kind
                    else {
                        unreachable!("matched above")
                    };
                    // A math of one other alone (`<math simplify>$m</math>`)
                    // gives it what is asked: its own form is shown from
                    // that, and isn't what was entered.
                    let as_written =
                        post.keeps_form() || self.sym.engine.template_is_one_math(template);
                    let d = desired[0].expect("the first output is asked: checked above");
                    if d.is_nan() {
                        false
                    } else {
                        let engine = &mut *self.sym.engine;
                        let desired = Handle::from_value(d);
                        // A decimal typed is that decimal. Asked as an
                        // exact number from below (a lowered
                        // math's, ADR 0141), or as the reader typed it.
                        let exact = self.exact.remove(&ins.out).is_some();
                        let desired = if as_written {
                            desired
                        } else {
                            // As the template's post would show it (`1/3`).
                            let d = if exact {
                                desired
                            } else {
                                engine.decimals(desired)
                            };
                            match post {
                                crate::program::Post::Level { .. } => post.apply(engine, d),
                                _ => engine.simplify(d),
                            }
                        };
                        // Its one leaf whose write lands takes what makes
                        // it the value, the others kept, each entry of a
                        // tuple on its own; one of several such leaves, or
                        // in a power or a function, takes none
                        // (INTERACTION-1.3, INTERACTION-2.2,
                        // INTERACTION-2.4).
                        let lands: HashSet<u32> = engine
                            .template_leaves(template)
                            .into_iter()
                            .map(|(cell, _)| cell)
                            .filter(|&cell| self.lands(CellIdx::new(cell)))
                            .collect();
                        let cells = self.cells;
                        let solved = self.sym.engine.solve_template(
                            template,
                            desired,
                            exact || !as_written,
                            &|c| lands.contains(&c),
                            &|c| cells.get(c as usize).copied().filter(|v| !v.is_nan()),
                        );
                        let binds = (!solved.is_empty()).then_some(solved);
                        let engine = &mut *self.sym.engine;
                        match binds {
                            Some(binds) => {
                                for (cell, math, w) in binds {
                                    let cell = CellIdx::new(cell);
                                    let have = self.cells[cell.index()];
                                    let Some(w) = w else {
                                        produced.keep(cell, have);
                                        continue;
                                    };
                                    if math {
                                        let same = !have.is_nan()
                                            && engine.equals_syntax(Handle::from_value(have), w);
                                        if !same {
                                            produced.write(cell, w.to_value());
                                        } else {
                                            produced.keep(cell, have);
                                        }
                                    } else {
                                        let v = engine.evaluate(w, None);
                                        // An exact number goes on beside
                                        // the number (ADR 0141).
                                        let exact = engine.is_exact_number(w);
                                        if exact {
                                            self.exact.insert(cell, w);
                                        }
                                        if v.is_finite() && (v != have || exact) {
                                            produced.write(cell, v);
                                        } else if !v.is_finite()
                                            && self.program.producer_of(cell).is_none()
                                            && self.essentials.contains(&cell.index())
                                            && !engine.is_the_blank(w)
                                        {
                                            // An entry that is no number,
                                            // to a cell of its own: a
                                            // symbolic number, which the
                                            // document keeps only on a
                                            // math's value (ADR 0139).
                                            produced.write(cell, engine.symbolic_number(w));
                                            self.inversion.symbolic_leaves.push(cell);
                                        } else {
                                            produced.keep(cell, have);
                                        }
                                    }
                                }
                                true
                            }
                            None => false,
                        }
                    }
                }
                // A simplified math's expression (`SymKind::Normalize`), or a
                // value showing its `valueOnBlank` where it is blank (#4492),
                // or a `<text>`'s content of one text: the value written, to
                // the state it reads.
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::Normalize { .. }
                            | SymKind::NormalizeBy { .. }
                            | SymKind::SimplifyAssuming { .. }
                            | SymKind::MathOnBlank
                            | SymKind::TextOnBlank
                            | SymKind::EmptyIfMissing { text: false }
                            | SymKind::JoinWith { n: 1, .. }
                    ) =>
                {
                    let inputs = self.program.operands_at(start, 1);
                    let mut d = desired[0].expect("the first output is asked: checked above");
                    if let SymKind::Normalize { post } = self.program.syms[s.index()].kind
                        && math_ops::is_abs(post)
                        && !d.is_nan()
                    {
                        let asked = Handle::from_value(d);
                        d = math_ops::held_by_abs(self.sym.engine, asked).to_value();
                    }
                    produced.write(inputs[0], d);
                    true
                }
                // math-operators group
                // A `<substitute>`'s value: the replacement made the match
                // again, written to its math, as the current core's
                // inverse; the value itself when nothing is substituted.
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::Substitute { .. }
                    ) =>
                {
                    let inputs = self.program.operands_at(start, 3);
                    let [h, m, r] = [0, 1, 2].map(|k| self.cells[inputs[k].index()]);
                    let d = desired[0].expect("the first output is asked: checked above");
                    let written = if m.is_nan() || r.is_nan() {
                        Some(d)
                    } else if h.is_nan() || d.is_nan() {
                        None
                    } else {
                        let [h, m, r, d] = [h, m, r, d].map(Handle::from_value);
                        crate::sym::math_ops::unsubstitute(self.sym.engine, h, m, r, d)
                            .map(Handle::to_value)
                    };
                    match written {
                        Some(w) => {
                            produced.write(inputs[0], w);
                            true
                        }
                        None => false,
                    }
                }
                // A text `<substitute>`'s value: each replacement made the
                // match again, written to its text, as the current core's
                // inverse (substitute.change, #5360); the value itself when
                // nothing is substituted; refused where a replacement in
                // the text or a match in the value can't be told apart.
                Op::Sym(_, _, s, start)
                    if matches!(self.program.syms[s.index()].kind, SymKind::SubstituteText) =>
                {
                    let inputs = self.program.operands_at(start, 6);
                    let v = |k: usize| self.cells[inputs[k].index()];
                    let missing = |x: f64| crate::program::is_missing(x) || x.is_nan();
                    let d = desired[0].expect("the first output is asked: checked above");
                    let written = if missing(v(1)) || missing(v(2)) {
                        Some(d)
                    } else if missing(v(0)) || missing(d) {
                        None
                    } else {
                        let opts = crate::program::text_ops::ReplaceOpts {
                            match_case: v(3) == 1.0,
                            whole_word: v(4) == 1.0,
                            preserve_case: v(5) == 1.0,
                        };
                        let texts = self.sym.texts.as_mut();
                        texts.and_then(|t| {
                            let text = |x: f64| t.get(x).unwrap_or("").to_string();
                            let (o, m, r, want) = (text(v(0)), text(v(1)), text(v(2)), text(d));
                            let back =
                                crate::program::text_ops::unreplace(&o, &want, &m, &r, opts)?;
                            Some(t.intern(&back))
                        })
                    };
                    match written {
                        Some(w) => {
                            produced.write(inputs[0], w);
                            true
                        }
                        None => false,
                    }
                }
                // A text read as math (a spreadsheet's cell, #3444), or a
                // list of texts as one of maths: the math asked, as text, to
                // the text it reads.
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::TextAsMath
                            | SymKind::TextAsMathIn(_)
                            | SymKind::TextListAsMath
                            | SymKind::LatexAsMath
                    ) =>
                {
                    let input = self.program.operands_at(start, 1)[0];
                    let d = desired[0].expect("the first output is asked: checked above");
                    let text = match self.program.syms[s.index()].kind {
                        SymKind::LatexAsMath
                        | SymKind::TextAsMathIn(TextRead { latex: true, .. }) => {
                            self.sym.engine.latex(Handle::from_value(d))
                        }
                        _ => self.sym.engine.text(Handle::from_value(d)),
                    };
                    match self.sym.texts.as_mut() {
                        Some(texts) => {
                            let id = texts.intern(&text);
                            produced.write(input, id);
                            true
                        }
                        None => false,
                    }
                }
                // A number of a text (#4452): the number asked, as text, to
                // the text it reads; no number is refused.
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::TextAsNumber { .. }
                    ) =>
                {
                    let input = self.program.operands_at(start, 1)[0];
                    let d = desired[0].expect("the first output is asked: checked above");
                    match self.sym.texts.as_mut().filter(|_| d.is_finite()) {
                        Some(texts) => {
                            let number = self.sym.engine.num(d);
                            let kind = self.program.syms[s.index()].kind;
                            let text = match kind {
                                SymKind::TextAsNumber { latex: true, .. } => {
                                    self.sym.engine.latex(number)
                                }
                                _ => self.sym.engine.text(number),
                            };
                            let id = texts.intern(&text);
                            produced.write(input, id);
                            true
                        }
                        None => false,
                    }
                }
                // LaTeX in delimiters (a label's of one math, #4375): the
                // text asked, its delimiters taken off where it has them,
                // to the LaTeX.
                Op::Sym(_, _, s, start)
                    if matches!(self.program.syms[s.index()].kind, SymKind::DelimitedLatex) =>
                {
                    let input = self.program.operands_at(start, 1)[0];
                    let d = desired[0].expect("the first output is asked: checked above");
                    match self.sym.texts.as_mut() {
                        Some(texts) => match texts.get(d).map(str::to_string) {
                            Some(text) => {
                                let t = text.trim();
                                let inner = t
                                    .strip_prefix("\\(")
                                    .and_then(|t| t.strip_suffix("\\)"))
                                    .unwrap_or(t);
                                let id = texts.intern(inner);
                                produced.write(input, id);
                                true
                            }
                            None => false,
                        },
                        None => false,
                    }
                }
                // Text between quotes (a label's of a `<q>`, #5791): the
                // text asked, its quotes, curly or straight, taken off where
                // it has them, to the text.
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::QuotedText { .. }
                    ) =>
                {
                    let SymKind::QuotedText { single } = self.program.syms[s.index()].kind else {
                        unreachable!("matched above")
                    };
                    let input = self.program.operands_at(start, 1)[0];
                    let d = desired[0].expect("the first output is asked: checked above");
                    let (open, close): (&[char], &[char]) = match single {
                        true => (&['\'', '\u{2018}'], &['\'', '\u{2019}']),
                        false => (&['"', '\u{201c}'], &['"', '\u{201d}']),
                    };
                    match self.sym.texts.as_mut() {
                        Some(texts) => match texts.get(d).map(str::to_string) {
                            Some(text) => {
                                let t = text.trim();
                                let inner = t
                                    .strip_prefix(open)
                                    .and_then(|t| t.strip_suffix(close))
                                    .unwrap_or(t);
                                let id = texts.intern(inner);
                                produced.write(input, id);
                                true
                            }
                            None => false,
                        },
                        None => false,
                    }
                }
                // A math's text or LaTeX (#2987): the text written, read as
                // math as a `<math>`'s text or LaTeX is, to its expression.
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::MathText { number: false, .. }
                    ) =>
                {
                    let SymKind::MathText { latex, .. } = self.program.syms[s.index()].kind else {
                        unreachable!("matched above")
                    };
                    let input = self.program.operands_at(start, 1)[0];
                    let d = desired[0].expect("the first output is asked: checked above");
                    let text = self
                        .sym
                        .texts
                        .as_ref()
                        .and_then(|t| t.get(d))
                        .map(str::to_string);
                    match text {
                        // Text that reads as no math is refused, and the
                        // math stays (#3613); the empty text is the blank.
                        Some(text) => {
                            let engine = &mut *self.sym.engine;
                            let h = if latex {
                                engine.math_of_latex(&text)
                            } else {
                                engine.math_of_text(
                                    &crate::sym::display::unicode_to_super_subscripts(&text),
                                )
                            };
                            if !latex && !text.trim().is_empty() && engine.is_blank(h) {
                                false
                            } else {
                                produced.write(input, h.to_value());
                                true
                            }
                        }
                        None => false,
                    }
                }
                // A control direction's word to its code, and its code to
                // its word (`$c.vectorControlDirections[2]`, `direction`).
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::DirectionWord | SymKind::DirectionCode
                    ) =>
                {
                    use crate::program::bezier_controls;
                    let input = self.program.operands_at(start, 1)[0];
                    let d = desired[0].expect("the first output is asked: checked above");
                    let texts = self.sym.texts.as_mut();
                    let value = match self.program.syms[s.index()].kind {
                        SymKind::DirectionWord => {
                            texts.and_then(|t| t.get(d)).and_then(bezier_controls::code)
                        }
                        _ => texts.map(|t| t.intern(bezier_controls::word(d))),
                    };
                    if let Some(v) = value {
                        produced.write(input, v);
                    }
                    value.is_some()
                }
                // A boolean's word (a text input bound to a `<boolean>`,
                // #3552): the word written, in any case, to its value; any
                // other text is refused (#3543).
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::BooleanWord { .. }
                    ) =>
                {
                    let input = self.program.operands_at(start, 1)[0];
                    let d = desired[0].expect("the first output is asked: checked above");
                    let text = self.sym.texts.as_ref().and_then(|t| t.get(d));
                    let value = text
                        .and_then(|t| self.sym.engine.boolean_of_word(t))
                        .map(f64::from);
                    if let Some(v) = value {
                        produced.write(input, v);
                    }
                    value.is_some()
                }
                // A number's text (a text input bound to a `<number>`,
                // #3613): the text written, read as a number's content is
                // (`2/4` is 0.5), to its value; refused where it is no
                // number (`x`, the empty text, LaTeX).
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::MathText {
                            number: true,
                            latex: false,
                            ..
                        }
                    ) =>
                {
                    let input = self.program.operands_at(start, 2)[1];
                    let d = desired[0].expect("the first output is asked: checked above");
                    let text = self
                        .sym
                        .texts
                        .as_ref()
                        .and_then(|t| t.get(d))
                        .map(str::to_string);
                    let v = text.map_or(f64::NAN, |text| {
                        let engine = &mut *self.sym.engine;
                        let h = engine
                            .math_of_text(&crate::sym::display::unicode_to_super_subscripts(&text));
                        if engine.is_blank(h) {
                            f64::NAN
                        } else {
                            engine.evaluate(h, None)
                        }
                    });
                    if v.is_finite() && v != self.cells[input.index()] {
                        produced.write(input, v);
                    }
                    v.is_finite()
                }
                // A bound fraction input's box: the value it is bound to
                // with that part replaced (the blank's parts are blank),
                // to what it reads; a blank box written blank.
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::FractionPart { .. }
                    ) =>
                {
                    let SymKind::FractionPart { den } = self.program.syms[s.index()].kind else {
                        unreachable!("matched above")
                    };
                    let input = self.program.operands_at(start, 1)[0];
                    let (cur, d) = (
                        self.cells[input.index()],
                        desired[0].expect("the first output is asked: checked above"),
                    );
                    let engine = &mut *self.sym.engine;
                    let blank = |engine: &mut crate::sym::Engine, v: f64| {
                        if v.is_nan() {
                            engine.blank()
                        } else {
                            Handle::from_value(v)
                        }
                    };
                    let (h, d) = (blank(engine, cur), blank(engine, d));
                    produced.write(input, engine.with_fraction_part(h, den, d).to_value());
                    true
                }
                // A fraction input's value (#4905): what is asked split
                // as its boxes split it, its numerator to the one, its
                // denominator to the other, each that changes; the
                // blank's parts are blank.
                Op::Sym(_, _, s, start)
                    if self.program.syms[s.index()].kind == SymKind::FractionOf =>
                {
                    let inputs = self.program.operands_at(start, 2);
                    let d = desired[0].expect("the first output is asked: checked above");
                    // Bound boxes, each a part of one value (`FractionPart`):
                    // that value takes the fraction whole, once.
                    let part_of = |c: CellIdx| {
                        let p = self.program.producer_of(c)?;
                        match self.program.instrs.get(p.index())?.op {
                            Op::Sym(_, _, s, start)
                                if matches!(
                                    self.program.syms[s.index()].kind,
                                    SymKind::FractionPart { .. }
                                ) =>
                            {
                                Some(self.program.operands_at(start, 1)[0])
                            }
                            _ => None,
                        }
                    };
                    let shared = match (part_of(inputs[0]), part_of(inputs[1])) {
                        (Some(a), Some(b)) if a == b => Some(a),
                        _ => None,
                    };
                    let engine = &mut *self.sym.engine;
                    let d = if d.is_nan() {
                        engine.blank()
                    } else {
                        Handle::from_value(d)
                    };
                    if let Some(bound) = shared {
                        let (n, m) = (
                            engine.fraction_part(d, false),
                            engine.fraction_part(d, true),
                        );
                        let whole = engine.fraction_of_parts(Some(n), Some(m));
                        produced.write(bound, whole.to_value());
                    } else {
                        for (k, &input) in inputs.iter().enumerate() {
                            let part = engine.fraction_part(d, k == 1);
                            let have = self.cells[input.index()];
                            let same = !have.is_nan()
                                && engine.equals_syntax(Handle::from_value(have), part);
                            if same {
                                produced.keep(input, have);
                            } else {
                                produced.write(input, part.to_value());
                            }
                        }
                    }
                    true
                }
                // A matrix input's size, read from a value it is bound to
                // (ADR 0045, ADR 0060): the value resized, written to what
                // it reads; dropped for a size that is no whole number.
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::MatrixSize { .. }
                    ) =>
                {
                    let SymKind::MatrixSize { cols, remembers } = self.program.syms[s.index()].kind
                    else {
                        unreachable!("matched above")
                    };
                    let d = desired[0].expect("the first output is asked: checked above");
                    let inputs = self
                        .program
                        .operands_at(start, 1 + 2 * usize::from(remembers));
                    let cur = self.cells[inputs[0].index()];
                    // The largest grid it has had (ADR 0094), when it keeps one.
                    let memory = remembers
                        .then(|| self.cells[inputs[1].index()])
                        .filter(|m| !m.is_nan())
                        .map(Handle::from_value);
                    // What an entry the resize adds holds, when it keeps a grid (#5249).
                    let default = remembers
                        .then(|| self.cells[inputs[2].index()])
                        .filter(|d| !d.is_nan())
                        .map(Handle::from_value);
                    let engine = &mut *self.sym.engine;
                    let h = if cur.is_nan() {
                        engine.parse("").expect("the blank expression")
                    } else {
                        Handle::from_value(cur)
                    };
                    if d.is_finite() && d >= 0.0 && d.fract() == 0.0 {
                        let (r, c) = engine.matrix_size(h);
                        let (r, c) = if cols { (r, d as u32) } else { (d as u32, c) };
                        if remembers {
                            let merged = engine.remember_grid(memory, h);
                            let resized = engine.resize_matrix_from(h, r, c, Some(merged), default);
                            produced.write(inputs[0], resized.to_value());
                            produced.write(inputs[1], merged.to_value());
                        } else {
                            produced.write(inputs[0], engine.resize_matrix(h, r, c).to_value());
                        }
                        true
                    } else {
                        false
                    }
                }
                // A list with `maxNumber` over a value (ACTIONS-1.4): a
                // value of at most that many entries written through, one
                // of more dropped, so the edit snaps back.
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::ListAtMost { .. }
                    ) =>
                {
                    let SymKind::ListAtMost { max, numbers } = self.program.syms[s.index()].kind
                    else {
                        unreachable!("matched above")
                    };
                    let input = self.program.operands_at(start, 1)[0];
                    let d = desired[0].expect("the first output is asked: checked above");
                    let fits = d.is_nan()
                        || self.sym.engine.list_count(Handle::from_value(d)) <= max as usize
                            && (!numbers || self.sym.engine.holds_numbers(Handle::from_value(d)));
                    if fits {
                        produced.write(input, d);
                    }
                    fits
                }
                // A vertex of a shape in space given by a math (ADR 0137):
                // the math with the coordinates that change.
                Op::Sym(_, _, s, start)
                    if self.program.syms[s.index()].kind == SymKind::PointInSpace =>
                {
                    let inputs = self.program.operands_at(start, 2);
                    let (h, dims) = (self.value_after(inputs[0]), self.cells[inputs[1].index()]);
                    let d = desired[0].expect("the first output is asked: checked above");
                    let written = (!h.is_nan() && !d.is_nan())
                        .then(|| {
                            let (h, d) = (Handle::from_value(h), Handle::from_value(d));
                            crate::sym::math_ops::with_point_in_space(self.sym.engine, h, dims, d)
                        })
                        .flatten();
                    if let Some(w) = written {
                        produced.write(inputs[0], w.to_value());
                    }
                    written.is_some()
                }
                // A math's entries as a list (#2987), or as a vector (`$m.x`,
                // `$m.vector[k]`): the math with those entries, its shape
                // kept, to its expression; dropped for another count of
                // entries, or a math lowered to a number.
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::EntriesList | SymKind::EntriesVector
                    ) =>
                {
                    let as_vector = self.program.syms[s.index()].kind == SymKind::EntriesVector;
                    let input = self.program.operands_at(start, 1)[0];
                    let (h, d) = (
                        self.value_after(input),
                        desired[0].expect("the first output is asked: checked above"),
                    );
                    let written = (!h.is_nan() && !d.is_nan())
                        .then(|| {
                            let (h, d) = (Handle::from_value(h), Handle::from_value(d));
                            if as_vector {
                                crate::sym::math_ops::with_entries_vector(self.sym.engine, h, d)
                            } else {
                                crate::sym::math_ops::with_entries_list(self.sym.engine, h, d)
                            }
                        })
                        .flatten();
                    match written {
                        Some(w) => {
                            produced.write(input, w.to_value());
                            true
                        }
                        None => false,
                    }
                }
                // A math read as a matrix (`$m.matrix`), or its rows or
                // columns (#2987): the math with those entries, its shape
                // kept, to its expression; dropped for another size, or a
                // math lowered to a number.
                Op::Sym(_, _, s, start)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::AsMatrix | SymKind::MatrixLines { .. }
                    ) =>
                {
                    let kind = self.program.syms[s.index()].kind;
                    let input = self.program.operands_at(start, 1)[0];
                    let (h, d) = (
                        self.value_after(input),
                        desired[0].expect("the first output is asked: checked above"),
                    );
                    let written = (!h.is_nan() && !d.is_nan())
                        .then(|| {
                            let (h, d) = (Handle::from_value(h), Handle::from_value(d));
                            let engine = &mut *self.sym.engine;
                            match kind {
                                SymKind::MatrixLines { cols, .. } => {
                                    engine.with_matrix_lines(h, d, cols)
                                }
                                _ => engine.with_matrix(h, d),
                            }
                        })
                        .flatten();
                    match written {
                        Some(w) => {
                            produced.write(input, w.to_value());
                            true
                        }
                        None => false,
                    }
                }
                // A matrix of the rows or columns there, or of one math, cut
                // or filled out (#5381, #5373): each entry that changes, all
                // of them or none; dropped for another size.
                Op::Sym(_, _, s, start)
                    if let kind @ SymKind::MatrixFit {
                        by,
                        rows,
                        cols,
                        lines,
                        width,
                        sized,
                    } = self.program.syms[s.index()].kind =>
                {
                    let n = crate::program::OpSpec::Sym(kind).arity();
                    let inputs = self.program.operands_at(start, n);
                    let d = desired[0].expect("the first output is asked: checked above");
                    let values: Vec<f64> = inputs.iter().map(|&c| self.value_after(c)).collect();
                    let value = |k: usize| values[k];
                    let engine = &mut *self.sym.engine;
                    let fit = crate::sym::engine::MatrixFit::of(
                        engine,
                        by,
                        (rows, cols),
                        sized.then(|| (value(n - 2), value(n - 1))),
                        (lines, width),
                        &value,
                    );
                    let written = (!d.is_nan())
                        .then(|| engine.unfitted(&fit, &value, Handle::from_value(d)))
                        .flatten()
                        .filter(|w| w.iter().all(|&(k, h)| self.entry_takes(inputs[k], h)));
                    match written {
                        Some(w) => {
                            for (k, h) in w {
                                produced.write(inputs[k], h.to_value());
                            }
                            true
                        }
                        None => false,
                    }
                }
                // An entry inside a math handle (ADR 0041): the value
                // with that entry replaced, its head kept, to what it
                // reads; dropped for an index that names no entry.
                // An entry of a value read as a list's (ADR 0063) likewise.
                Op::Sym(_, _, s, _)
                    if matches!(
                        self.program.syms[s.index()].kind,
                        SymKind::Entry
                            | SymKind::EntryInside { .. }
                            | SymKind::CoordEntry { .. }
                            | SymKind::ListItem
                    ) =>
                {
                    let d = desired[0].expect("the first output is asked: checked above");
                    let links = self.entry_links(ins.out);
                    match self.with_entry_at(&links, d) {
                        Some((of, w)) => {
                            // Its place in the value, by its indices.
                            let at = (links.iter())
                                .fold(0u64, |at, &(_, _, k)| at.rotate_left(7) ^ k.to_bits());
                            self.beside = self
                                .entries_written
                                .range((of, 0)..=(of, u64::MAX))
                                .next()
                                .is_some();
                            self.extends = self.entries_written.insert((of, at))
                                && self.write_index.contains_key(&of);
                            produced.write(of, w);
                            true
                        }
                        None => false,
                    }
                }
                _ => match ins.op.invert(
                    self.cells,
                    desired[0].expect("the first output is asked: checked above"),
                ) {
                    Some((c, v)) => {
                        self.exact_step(ins.op, ins.out, c);
                        produced.write(c, v);
                        true
                    }
                    None => false,
                },
            };
            if !ok {
                self.inversion.dropped.push(origin);
                continue;
            }
            if !produced.kept.is_empty() && !self.holding {
                self.drop_idle(&mut produced);
            }
            if produced.writes.len() == 1 && produced.groups.is_empty() && self.heap.is_empty() {
                let (c, v) = produced.writes[0];
                self.walk(c, v, origin);
                continue;
            }
            // Each entry is a write of its own, the first one first.
            let by_entry = produced.writes.len() > 1 && self.writes_by_entry(ins.op);
            if by_entry {
                self.make_ranks(produced.writes.len() as u32);
            }
            self.builds_on = self.builds_on(ins.op);
            for &(c, v) in &produced.writes {
                self.push(c, v, origin);
                self.rank += u32::from(by_entry);
            }
            self.builds_on = false;
            // A rectangle's corners, or a corner and its center, a circle's
            // center and point, and the points it goes through take the first
            // write where theirs disagree, as the points a reader drags do
            // (INTERACTION-2.4, #4845): no inverse need land them where
            // asked.
            let first_wins = matches!(ins.op, Op::Vec(_, _, v, _)
            if matches!(
                self.program.vecs.get(v.index()),
                Some(
                    VecOp::Pair { .. }
                        | VecOp::CirclePoints { .. }
                        | VecOp::CircleCenterPoint
                        | VecOp::CircleTwoPointsRadius
                )
            ));
            let mut groups = std::mem::take(&mut produced.groups);
            if first_wins && groups.len() > 1 {
                groups
                    .as_mut_slice()
                    .order_by_key(|g| g.iter().all(|p| at_rest(self.cells, p)));
            }
            for g in groups {
                self.push_group(g, origin, false, first_wins);
            }
        }
    }
}
