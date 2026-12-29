//! The host's clock (ADR 0120, Decision 1): the core keeps none, so it
//! says when it next needs to hear the time, and which animation a time
//! steps: each component whose type has a `clock` (an
//! `<animateFromSequence>`'s).

use super::{CompIdx, Document};

impl Document {
    /// Each animation and when it next wants to hear the time, in ms: the
    /// missing value when off, `-inf` while it waits to learn it. None on a
    /// read-only document, which drops every tick, steps too.
    fn animation_steps(&self) -> impl Iterator<Item = (CompIdx, f64)> + '_ {
        let n = if self.read_only {
            0
        } else {
            self.n_components()
        };
        (0..n)
            .map(CompIdx::from_index)
            .filter_map(|c| {
                let clock = self.component_type(c).def().clock?;
                Some((c, clock(self, c)))
            })
            .filter(|(_, at)| !at.is_nan())
    }

    /// When the host next calls `setTime`, in ms, `-inf` for at once (an
    /// animation started and waits to learn the time); `None` when nothing
    /// waits for it.
    pub fn next_wake_at(&self) -> Option<f64> {
        self.animation_steps().map(|(_, at)| at).reduce(f64::min)
    }

    /// The first animation that time `now` steps (its `animateTo`), if
    /// any.
    pub fn animation_due(&self, now: f64) -> Option<CompIdx> {
        self.animation_steps()
            .find(|&(_, at)| at <= now)
            .map(|(c, _)| c)
    }
}
