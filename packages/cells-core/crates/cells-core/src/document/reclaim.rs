//! Reclaiming what a session no longer reads (#3023). A tick that makes a
//! new value of a symbolic `<math>` stores a new expression in the engine,
//! and a keystroke into a `<textInput>` interns a new string; neither was
//! ever freed, so a long session only grew (#3022).
//!
//! Between ticks, once enough has been made since the last time
//! ([`Document::maybe_reclaim`]), the expressions and runtime strings a
//! tick made that nothing holds are freed:
//!
//! - **What holds a value** is every place a tick's value can be kept: the
//!   cells, the symbolic instructions' memo, the values the session
//!   carries across builds, the constant pool, restored values waiting for
//!   their scope, and the strings [`Document::intern`] handed out again.
//!   Any of them read as an index holds it, whatever its kind: a number
//!   that happens to equal a handle keeps that expression, which only
//!   frees less.
//! - **What a load or a build made is pinned**, never freed: the program,
//!   the compile and the build's tables name such expressions where this
//!   does not look.
//! - **What the caller was handed stays through the next tick.** A
//!   renderer parses a typed math or interns typed text between two
//!   ticks, then requests it: a value is freed only once it is older than
//!   the previous tick's start.
//!
//! A freed expression's slot holds the blank expression and is stored
//! into again, so the engine's size follows what the session holds, not
//! how long it ran; no reader keeps a handle past its cell. A freed
//! string keeps its id, empty, and its bytes leave the table: a string id
//! is never reused, because a reader decodes each id once and keeps the
//! text (the worker's `table.ts`).

use super::Document;
use crate::dast::{StrId, StringTable};

/// The fewest expressions stored, or string bytes added, between two
/// reclaims, however small the document: past the scan's own cost
/// ([`Document::maybe_reclaim`]), a floor so a tiny document does not
/// reclaim on every tick.
const MIN_EXPRESSIONS: usize = 4;
const MIN_STRING_BYTES: usize = 64 * 1024;

/// Whether to reclaim after every tick, however little was made: with
/// `CELLS_RECLAIM_EVERY_TICK` set in a testing build, so the whole suite
/// can run with a reclaim after each of its ticks.
fn every_tick() -> bool {
    #[cfg(feature = "testing")]
    {
        static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        *ON.get_or_init(|| std::env::var_os("CELLS_RECLAIM_EVERY_TICK").is_some())
    }
    #[cfg(not(feature = "testing"))]
    {
        false
    }
}

/// What reclaiming keeps between ticks.
#[derive(Debug, Clone, Default)]
pub(crate) struct Reclaim {
    /// Runtime strings below this position are a load's or a build's,
    /// never freed.
    strings_pinned: usize,
    /// How many runtime strings there were when the previous tick began,
    /// and when the current one did.
    marks: [usize; 2],
    /// String ids [`Document::intern`] handed out again (text the table
    /// had), before the current tick began and since.
    held: [Vec<f64>; 2],
    /// The string table's bytes after the last reclaim or pin.
    bytes_at: usize,
}

impl Document {
    /// Pin what the load or the build made: never freed.
    pub(super) fn pin_made(&mut self) {
        self.math.engine.pin();
        let n = self.session.runtime_strings.len();
        self.reclaim = Reclaim {
            strings_pinned: n,
            marks: [n, n],
            held: Default::default(),
            bytes_at: self.built.strings.bytes.len(),
        };
    }

    /// After a rebuild: the new string table's bytes are where the next
    /// reclaim counts from. A runtime string keeps its position, and what
    /// the build stored in the engine is pinned already.
    pub(super) fn rebuilt(&mut self) {
        self.reclaim.bytes_at = self.built.strings.bytes.len();
    }

    /// Start a tick: what is made from now is the new tick's.
    pub(super) fn begin_tick(&mut self) {
        self.math.engine.begin_tick();
        let r = &mut self.reclaim;
        r.marks = [r.marks[1], self.session.runtime_strings.len()];
        r.held = [std::mem::take(&mut r.held[1]), Vec::new()];
    }

    /// A string id [`Document::intern`] handed out that the table had.
    pub(super) fn hold_string(&mut self, id: f64) {
        self.reclaim.held[1].push(id);
    }

    /// Reclaim, once enough was made since the last time that the scan
    /// pays for itself: as many expressions as an eighth of the values it
    /// reads and the slots it visits, or as many string bytes as that.
    pub(super) fn maybe_reclaim(&mut self) {
        let scan = self.built.cells.len()
            + self.math.engine.len()
            + self.session.runtime_strings.len()
            + self.built.sym.memo().len()
            + self.session.values.iter().map(Vec::len).sum::<usize>()
            + self.session.pool.len();
        let expressions = self.math.engine.stored_since_reclaim();
        let bytes = self
            .built
            .strings
            .bytes
            .len()
            .saturating_sub(self.reclaim.bytes_at);
        if expressions >= MIN_EXPRESSIONS.max(scan / 8)
            || bytes >= MIN_STRING_BYTES.max(scan)
            || every_tick()
        {
            self.reclaim_now();
        }
    }

    /// Reclaim now, whatever was made since the last time: for a test of
    /// what a reclaim keeps.
    #[cfg(feature = "testing")]
    pub fn reclaim_for_test(&mut self) {
        self.reclaim_now();
    }

    /// Free the expressions and runtime strings a tick made that nothing
    /// holds and that are older than the previous tick.
    pub(crate) fn reclaim_now(&mut self) {
        let n_exprs = self.math.engine.len();
        let n_runtime = self.session.runtime_strings.len();
        let base = self.built.strings.len() - n_runtime;
        let mut exprs = vec![false; n_exprs];
        let mut strings = vec![false; n_runtime];
        let mut hold = |v: f64| {
            if v >= 0.0 && v.fract() == 0.0 && v < u32::MAX as f64 {
                let i = v as usize;
                if let Some(e) = exprs.get_mut(i) {
                    *e = true;
                }
                if let Some(s) = i.checked_sub(base).and_then(|i| strings.get_mut(i)) {
                    *s = true;
                }
            }
        };
        self.built.cells.iter().for_each(|&v| hold(v));
        self.built.sym.memo().iter().for_each(|&v| hold(v));
        for row in self.session.values.iter() {
            row.iter().flatten().for_each(|&v| hold(v));
        }
        self.session
            .pool
            .values()
            .iter()
            .for_each(|&(v, _)| hold(v));
        #[allow(clippy::iter_over_hash_type, reason = "each sets its own mark")]
        for p in self.session.parked.values() {
            hold(p.value);
            p.view_default.into_iter().for_each(&mut hold);
        }
        self.reclaim.held.iter().flatten().for_each(|&v| hold(v));

        self.math.engine.reclaim(&exprs);

        // A string made before the previous tick began, that nothing holds.
        let r = &self.reclaim;
        let freed: Vec<usize> = (r.strings_pinned..r.marks[0].min(n_runtime))
            .filter(|&i| !strings[i] && !self.session.runtime_strings[i].is_empty())
            .collect();
        if !freed.is_empty() {
            for &i in &freed {
                let text = std::mem::take(&mut self.session.runtime_strings[i]);
                let id = StrId::from_index(base + i);
                if let Some(index) = self.built.interned.as_mut()
                    && index.get(&text) == Some(&id)
                {
                    index.remove(&text);
                }
            }
            // The table again, the freed strings empty: every id stays.
            let old = std::mem::replace(&mut self.built.strings, StringTable::new());
            let mut freed = freed.into_iter().map(|i| base + i).peekable();
            for i in 0..old.len() {
                let id = StrId::from_index(i);
                let text = if freed.next_if_eq(&i).is_some() {
                    ""
                } else {
                    old.get(id)
                };
                self.built.strings.push(text);
            }
        }
        self.reclaim.bytes_at = self.built.strings.bytes.len();
    }
}
