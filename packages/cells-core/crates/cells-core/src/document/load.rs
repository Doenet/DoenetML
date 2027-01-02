//! Loading a document and rebuilding it: build, schedule and compute until
//! every repeat's iteration count matches its `count` cell.

use super::*;
use crate::compile::Compiled;
use crate::trace::Span;

/// The host's source of the elements, by their nodes in the DAST
/// ([`LoadOptions::written`]).
#[derive(Clone)]
pub struct HostSource(pub Arc<crate::dast::WrittenAs>);

impl std::fmt::Debug for HostSource {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("HostSource")
    }
}

/// How to load a document. The default: seed 0, curves compiled, cycles
/// checked at every count.
#[derive(Debug, Clone)]
pub struct LoadOptions {
    /// The document seed load-time choices draw from: one seed gives one
    /// variant of the document.
    pub seed: u64,
    /// The variant to load (ADR 0085), any number as the current core's
    /// `requestedVariantIndex` takes it: rounded and wrapped into the
    /// document's variants. Given, the variant's seed replaces `seed`, and
    /// with unique variants it decides every load-time choice; None loads
    /// the document at `seed`, as it always did.
    pub variant: Option<f64>,
    /// A seed of this load's own, apart from the variant's: what a sampler
    /// the variant does not determine (no `variantDeterminesSeed`) draws
    /// from, so a new load in the same variant draws again (#3011). The
    /// host gives a fresh one per new load; a reload restores the draws
    /// from the saved state. None draws from the seed and the variant, as
    /// before.
    pub load_seed: Option<u64>,
    /// Sample curves through the engine instead of tapes compiled at build
    /// time; for checking the tapes and for measuring. Only with the
    /// `testing` feature.
    #[cfg(feature = "testing")]
    pub sample_with_engine: bool,
    /// Run the compile's check; off, a document that should be rejected loads.
    /// Only with the `testing` feature.
    #[cfg(feature = "testing")]
    pub check_cycles: bool,
    /// Class every value slot by whether a student's action can write it,
    /// essential or constant; off, every one is essential. Only with the
    /// `testing` feature.
    #[cfg(feature = "testing")]
    pub classify: bool,
    /// Give a slot no output reads no cell: on by default. Off, every prop of
    /// every component is computed.
    pub prune: bool,
    /// Evaluate once, as it builds, every instruction whose inputs are all
    /// constants, which become constants: on by default. Only with the
    /// `testing` feature.
    #[cfg(feature = "testing")]
    pub fold: bool,
    /// Merge two instructions that apply the same operator to the same cells
    /// into one: on by default. Only with the `testing` feature.
    #[cfg(feature = "testing")]
    pub share: bool,
    /// The host's `maxNumAttempts` flag (#2498): each answer, and each
    /// container with section-wide check work, allows the smaller of this
    /// and the author's `maxNumAttempts`, so the flag only lowers a limit.
    /// A fraction rounds down and a negative number counts as 0; None, NaN
    /// and infinity cap nothing.
    pub max_num_attempts: Option<f64>,
    /// The host's `autoSubmit` flag: a tick that changes what an answer
    /// would be submitted with submits it, in the same tick
    /// (`Document::set_auto_submit`).
    pub auto_submit: bool,
    /// The words the document shows in its language, by `@doenet/i18n`'s
    /// message ids (`crate::words`, #2945): a host renders them for the
    /// document's locale. Empty, the English the core has. A change of
    /// locale is a new load: the words are planned into the compile.
    pub words: crate::Words,
    /// The host's `showCorrectness` flag: false, no answer shows whether
    /// a response is correct, whatever its author writes, and a reference
    /// to an answer's or a container's `showCorrectness` reads false. A
    /// change of it is a new load: it is planned into the compile.
    pub show_correctness: bool,
    /// The host's `showFeedback` flag: false, no award, choice, choice
    /// input or answer gives feedback (`$ans.feedbacks` is empty and
    /// `numFeedbacks` 0), as the current core hides each feedback. A
    /// change of it is a new load: it is planned into the compile.
    pub show_feedback: bool,
    /// The host's `solutionDisplayMode`: `Displayed`, every solution's
    /// `open` is true, and `None`, false, whatever the reader opened, as
    /// neither can be changed. A change of it is a new load: it is planned
    /// into the compile.
    pub solution_display_mode: crate::api::SolutionDisplayMode,
    /// The host's `initializeCounters` (#3996): the number the document's
    /// first division on a counter takes, by the tag of a division it
    /// counts (`section`, `problem`), the first given for a counter. The
    /// sections share one, and the titled blocks another (PROPERTIES-2.2).
    /// A change of it is a new load: it is planned into the compile.
    pub initialize_counters: Vec<(String, f64)>,
    /// References to show apart from the document (a core API
    /// `showReference`, ADR 0120): each its reference and the path to
    /// where it stands as if its last child (none: the root), each a DAST
    /// macro node in JSON. They are compiled with the document and change
    /// nothing it shows, saves or reports ([`Dast::append_sites`]).
    pub sites: Vec<(String, Option<String>)>,
    /// The source of an element by its node, which a `doenetML` shows
    /// (PROPERTIES-2.3); without it, or for a node it has none for, the
    /// element is written back from the DAST.
    pub written: Option<HostSource>,
}

impl LoadOptions {
    /// The host's cap on submissions as the planners take it
    /// (`max_num_attempts`, normalized), and how many items of a collection
    /// what reads one must read.
    fn host(&self, live_needs: crate::compile::LiveNeeds) -> crate::compile::HostSettings {
        let max_num_attempts = self
            .max_num_attempts
            .filter(|m| !m.is_nan() && *m != f64::INFINITY)
            .map(|m| m.floor().max(0.0));
        crate::compile::HostSettings {
            max_num_attempts,
            words: std::sync::Arc::new(self.words.clone()),
            show_correctness: self.show_correctness,
            show_feedback: self.show_feedback,
            solution_display_mode: self.solution_display_mode,
            counters_start: crate::components::containers::counters_start(
                &self.initialize_counters,
            ),
            live_needs,
        }
    }

    /// Whether the compile's check runs: always, outside tests.
    fn checks(&self) -> bool {
        #[cfg(feature = "testing")]
        return self.check_cycles;
        #[cfg(not(feature = "testing"))]
        return true;
    }

    /// Whether builds fold instructions over constants: always, outside
    /// tests.
    fn folds(&self) -> bool {
        #[cfg(feature = "testing")]
        return self.fold;
        #[cfg(not(feature = "testing"))]
        return true;
    }

    /// Whether builds merge equal computations: always, outside tests.
    fn shares(&self) -> bool {
        #[cfg(feature = "testing")]
        return self.share;
        #[cfg(not(feature = "testing"))]
        return true;
    }

    /// Whether builds class value slots by the walk: always, outside tests.
    fn classifies(&self) -> bool {
        #[cfg(feature = "testing")]
        return self.classify;
        #[cfg(not(feature = "testing"))]
        return true;
    }
}

// Derivable without the `testing` feature, but `check_cycles` defaults on.
#[cfg_attr(not(feature = "testing"), allow(clippy::derivable_impls))]
impl Default for LoadOptions {
    fn default() -> Self {
        LoadOptions {
            seed: 0,
            variant: None,
            load_seed: None,
            #[cfg(feature = "testing")]
            sample_with_engine: false,
            #[cfg(feature = "testing")]
            check_cycles: true,
            #[cfg(feature = "testing")]
            classify: true,
            prune: true,
            #[cfg(feature = "testing")]
            fold: true,
            #[cfg(feature = "testing")]
            share: true,
            max_num_attempts: None,
            auto_submit: false,
            words: crate::Words::default(),
            show_correctness: true,
            show_feedback: true,
            solution_display_mode: crate::api::SolutionDisplayMode::Button,
            initialize_counters: Vec::new(),
            sites: Vec::new(),
            written: None,
        }
    }
}

/// What a load took: its spans, and the stage timings read off them.
#[derive(Debug, Clone, Default)]
pub struct LoadTimings {
    /// Every span the load recorded, in opening order: `load`, then
    /// `deserialize`, `compile` (with the plan, the check over the template
    /// graph, and the lint), and per pass `build`, `schedule` and
    /// `compute`.
    pub spans: Vec<Span>,
    /// Reading the source bytes into a [`Dast`].
    pub deserialize: Duration,
    /// The compile, its check included, and every build pass after it.
    pub build: Duration,
    /// Scheduling each pass's program, summed over the passes.
    pub schedule: Duration,
    /// Computing each pass's cells, summed over the passes.
    pub initial_compute: Duration,
    /// The load check, part of `build`: the check over the template graph,
    /// which stands for every count and pick and finds the document's
    /// cycles and errors.
    pub cycle_check: Duration,
    /// Build passes until repeat counts settled (1 without repeats).
    pub passes: u32,
    /// The document's structural depth, as the compile's check bounded it (0
    /// when a test load skipped the check).
    pub structural_depth: u32,
}

impl LoadTimings {
    fn of(spans: Vec<Span>, structural_depth: u32) -> Self {
        let total = |name: &str| {
            spans
                .iter()
                .filter(|s| s.name == name)
                .map(|s| s.duration)
                .sum()
        };
        LoadTimings {
            deserialize: total("deserialize"),
            build: total("compile") + total("build"),
            schedule: total("schedule"),
            initial_compute: total("compute"),
            cycle_check: total("check"),
            passes: spans.iter().filter(|s| s.name == "schedule").count() as u32,
            structural_depth,
            spans,
        }
    }
}

/// The bytes of either wire format (JSON or binary), detected by content,
/// read into a DAST.
fn deserialize(bytes: &[u8]) -> crate::Result<Dast> {
    let _s = crate::trace::span("deserialize");
    crate::trace::count("bytes", bytes.len());
    let dast = crate::dast::load(bytes)?;
    crate::trace::count("dast_nodes", dast.len());
    Ok(dast)
}

/// Loading: whether the structure is settled, every repeat's count matching its
/// `count` cell.
impl Built {
    /// Whether every repeat was expanded with the iteration count its
    /// `count` cell now holds, and every collect gathered from the cases
    /// now shown, the entries lists now have and what its indexed
    /// references now name.
    pub fn structure_settled(&self) -> bool {
        self.structure
            .repeats
            .iter()
            .all(|r| self.repeat_count(r) == r.iterations)
            && self
                .structure
                .gates
                .iter()
                .all(|g| self.case_shown(g) == g.open)
            && self
                .structure
                .lengths
                .iter()
                .all(|l| self.live_length(l) == l.gathered)
            && self
                .structure
                .weights
                .iter()
                .all(|w| self.weight(w) == w.drawn)
            && self
                .structure
                .indexed
                .iter()
                .all(|i| self.indexed_present(i) == i.open)
    }

    /// Whether what an indexed reference a collect gathers names exists.
    pub fn indexed_present(&self, i: &crate::build::Indexed) -> bool {
        self.cells[i.present.index()] == 1.0
    }

    /// The option's weight `w` now is, as a count.
    pub fn weight(&self, w: &crate::build::Weight) -> u32 {
        crate::build::Weight::bits(self.cells[w.cell.index()])
    }

    /// How many entries list `l`, which a collect gathers from, now has.
    pub fn live_length(&self, l: &crate::build::Length) -> u32 {
        let v = self.cells[self.comp_cells(l.list)[l.prop].index()];
        // A collect's `maxNumber` that is blank is no maximum (#3832).
        if v.is_nan() && self.component_type(l.list).gathers_components() {
            return u32::MAX;
        }
        if v >= 0.0 {
            v.ceil().min(f64::from(u32::MAX)) as u32
        } else {
            0
        }
    }

    /// Whether the case of `g`, which a collect gathers through, is shown.
    pub fn case_shown(&self, g: &Gate) -> bool {
        let active = self
            .component_type(g.case)
            .gate_prop()
            .expect("a case is a gate");
        self.cells[self.comp_cells(g.case)[active].index()] == 1.0
    }

    /// The iteration count a repeat's `count` cell currently asks for.
    pub fn repeat_count(&self, r: &Repeat) -> u32 {
        let pi = self
            .component_type(r.comp)
            .count_prop()
            .expect("a repeat has a count");
        let v = self.cells[self.comp_cells(r.comp)[pi].index()];
        if v.is_nan() || v < 0.0 {
            0
        } else {
            v.min(u32::MAX as f64) as u32
        }
    }
}

/// Loading and rebuilding: build, schedule and compute until the structure is
/// settled; the diagnostics the load made.
impl Document {
    /// Load from either wire format (JSON or binary), detected by content,
    /// with the default options.
    pub fn from_bytes(bytes: &[u8]) -> crate::Result<Document> {
        Ok(Self::load(bytes, LoadOptions::default())?.0)
    }

    /// Load from either wire format, timing each stage. Build, schedule and
    /// compute repeat until every repeat's iteration count matches its
    /// `count` cell; the timings sum over passes.
    pub fn load(bytes: &[u8], options: LoadOptions) -> crate::Result<(Document, LoadTimings)> {
        Self::load_with(options, || deserialize(bytes))
    }

    /// `load` taking the wire-format bytes, which it frees once the DAST is
    /// read, before the compile.
    pub fn load_owned(
        bytes: Vec<u8>,
        options: LoadOptions,
    ) -> crate::Result<(Document, LoadTimings)> {
        Self::load_with(options, move || {
            let dast = deserialize(&bytes)?;
            drop(bytes);
            Ok(dast)
        })
    }

    /// `load` from a deserialized DAST.
    pub fn load_dast(dast: Dast, options: LoadOptions) -> crate::Result<(Document, LoadTimings)> {
        Self::load_with(options, || Ok(dast))
    }

    /// A load, recording its spans: the DAST from `dast`, then compile, then
    /// build until the structure settles.
    fn load_with(
        options: LoadOptions,
        dast: impl FnOnce() -> crate::Result<Dast>,
    ) -> crate::Result<(Document, LoadTimings)> {
        let compile_options = options.clone();
        Self::load_compiled_with(options, move || {
            let mut dast = dast()?;
            dast.append_sites(&compile_options.sites)?;
            if let Some(HostSource(written)) = &compile_options.written {
                dast.read_written_from(written.clone());
            }
            Self::compile(dast, &compile_options, Default::default())
        })
    }

    /// A load from a compile, recording its spans: the compile from
    /// `compiled`, then build until the structure settles.
    fn load_compiled_with(
        options: LoadOptions,
        compiled: impl FnOnce() -> crate::Result<Arc<crate::compile::Compiled>>,
    ) -> crate::Result<(Document, LoadTimings)> {
        crate::trace::start();
        let loaded = (|| {
            let _s = crate::trace::span("load");
            Self::settle_load(compiled()?, options)
        })();
        let spans = crate::trace::finish();
        crate::profile::dump(&spans);
        let (doc, depth) = loaded?;
        Ok((doc, LoadTimings::of(spans, depth)))
    }

    /// Compile, then build until the structure settles; with the document,
    /// its structural depth as the check bounded it.
    /// Compile `dast` (ADR 0015); every pass is a build of that compile.
    pub(super) fn compile(
        dast: Dast,
        options: &LoadOptions,
        live_needs: crate::compile::LiveNeeds,
    ) -> crate::Result<Arc<crate::compile::Compiled>> {
        let _s = crate::trace::span("compile");
        let crate::compile::CompileOutput { compiled } = crate::compile::compile(
            dast,
            options.checks(),
            options.classifies(),
            options.prune,
            options.folds(),
            options.shares(),
            options.host(live_needs),
        )?;
        Ok(compiled)
    }

    /// Where the document as loaded has more items in a collection than
    /// what reads it was compiled for, it is compiled again to read them
    /// all, until none has more (#3847); and where an element is one the core
    /// can't build, for its count or for what the compile missed, again with
    /// that element an error: never the whole document.
    pub(crate) fn settle_load(
        mut compiled: Arc<crate::compile::Compiled>,
        options: LoadOptions,
    ) -> crate::Result<(Document, u32)> {
        loop {
            let needs = match Self::settle_once(&compiled, &options) {
                Ok(mut doc) => match doc.needs_more(&compiled) {
                    Some(needs) => needs,
                    None => {
                        doc.loaded.options = doc.reads_first_items().then(|| Arc::new(options));
                        return Ok((doc, compiled.plans.structural_depth));
                    }
                },
                Err(Unsettled {
                    error: error @ (crate::Error::TooLarge(_) | crate::Error::Unchecked(_)),
                    node: Some(node),
                }) if !compiled.plans.live_needs.is_unbuilt(node) => {
                    let mut needs = compiled.plans.live_needs.clone();
                    needs.unbuilt.push((node, error));
                    needs
                }
                Err(e) => return Err(e.error),
            };
            let dast = match Arc::try_unwrap(compiled) {
                Ok(c) => c.dast,
                Err(c) => c.dast.clone(),
            };
            compiled = Self::compile(dast, &options, needs)?;
        }
    }

    /// Whether an element reads the first items of a collection, or would
    /// were it shorter.
    fn reads_first_items(&self) -> bool {
        !self.built.structure.capped.is_empty() || !self.loaded.overfull.is_empty()
    }

    /// How many items elements must be compiled to read, where one was
    /// compiled for fewer than its collection now has.
    fn needs_more(&self, compiled: &Compiled) -> Option<crate::compile::LiveNeeds> {
        let mut needs = compiled.plans.live_needs.clone();
        let found = self
            .built
            .past_cap()
            .map(|(node, _, n)| (node, n.min(f64::from(u32::MAX)) as u32));
        crate::compile::add_needs(&mut needs, found).then_some(needs)
    }

    /// After a state is restored: where a collection now has more items
    /// than what reads it was compiled for, the document compiled again to
    /// read them all and loaded afresh, to restore the state to; None where
    /// none has.
    pub(super) fn recompiled_for_state(&self) -> crate::Result<Option<Document>> {
        let (Some(compiled), Some(options)) = (&self.loaded.compiled, &self.loaded.options) else {
            return Ok(None);
        };
        let Some(needs) = self.needs_more(compiled) else {
            return Ok(None);
        };
        let compiled = Self::compile(compiled.dast.clone(), options, needs)?;
        let (mut doc, _) = Self::settle_load(compiled, LoadOptions::clone(options))?;
        doc.restyled = self.restyled.clone();
        doc.restyle();
        doc.recompute = self.recompute;
        doc.read_only = self.read_only;
        doc.set_auto_submit(self.auto_submit);
        Ok(Some(doc))
    }

    /// One load of `compiled`, built until the structure settles.
    fn settle_once(
        compiled: &Arc<crate::compile::Compiled>,
        options: &LoadOptions,
    ) -> std::result::Result<Document, Unsettled> {
        let mut session = Session {
            #[cfg(feature = "testing")]
            sample_with_engine: options.sample_with_engine,
            ..Session::new(options.seed)
        };
        // The variant asked for: its seed is the document's (ADR 0085).
        if let Some(requested) = options.variant {
            let mut chosen = compiled.plans.variants.choose(requested, options.seed);
            session.seed = chosen.draw_seed();
            // A load's own seed, given, is what its free samplers draw from.
            if let Some(load_seed) = options.load_seed {
                chosen.sample_seed = load_seed ^ 0x5a3b_1e0d_4c6f_9e21;
            }
            session.variant = Some(Arc::new(chosen));
        }
        // After the first pass no student has changed a value yet, so a
        // seeded cell takes its seed again, from the counts the pass stamps.
        let mut math = MathStore::default();
        math.engine.set_words(&options.words);
        let (built, session, _) = settle(compiled, &session, &mut math, Counts::default(), true)?;
        let mut doc = Document::new(built, session, math, Loaded::of(compiled.clone()));
        doc.set_auto_submit(options.auto_submit);
        // Every copy with state shown when built is made (ADR 0056).
        doc.make_shown_copies(&mut crate::tick::TickOutcome::default());
        doc.follow_styles(&mut crate::tick::TickOutcome::default());
        let _s = crate::trace::span("attributes");
        doc.loaded.literal_attrs = Arc::new(crate::dast::LiteralAttrs::new(&compiled.dast));
        Ok(doc)
    }

    /// What the build reported about the elements it stamped: the errors of
    /// the elements that became `_error` components and the warnings of the
    /// rest, in node order. It depends on the source alone: the same at every
    /// count and every seed, and equal to [`crate::diagnose`]'s list; but for
    /// an element that reads a collection of more items, as the document
    /// loads, than it can be compiled to read, which is an error here.
    pub fn diagnostics(&self) -> &[crate::Diagnostic] {
        &self.loaded.diagnostics
    }

    /// The component reference site `site` (by its place in
    /// [`LoadOptions::sites`]) makes where it stands in component `at`, as
    /// if `at`'s last child, in `at`'s iteration: the reference, apart from
    /// the document (a core API `showReference`, ADR 0120). `None` when it
    /// does not stand in `at`.
    pub fn site_component(&self, site: u32, at: crate::CompIdx) -> Option<crate::CompIdx> {
        let sites = &self.structure.sites;
        sites
            .iter()
            .find(|s| s.site == site && s.at == at)
            // One that stands in an iteration: in the iteration `at` is in
            // (a path to an iteration, `$r[2]`, names what it holds).
            .or_else(|| {
                let scope = *self.components.scope.get(at.index())?;
                sites
                    .iter()
                    .find(|s| s.site == site && s.at == crate::CompIdx::NONE && s.scope == scope)
            })
            .map(|s| s.comp)
    }

    /// What reference site `site` causes where it stands: the diagnostics
    /// at its reference's nodes, which are none of the document's.
    pub fn site_diagnostics(&self, site: u32) -> &[crate::Diagnostic] {
        self.loaded
            .site_diagnostics
            .get(site as usize)
            .map_or(&[], |d| d)
    }

    /// The warnings among `diagnostics`, as sentences.
    pub fn warnings(&self) -> Vec<String> {
        self.diagnostics()
            .iter()
            .filter(|d| d.kind == crate::DiagnosticKind::Warning)
            .map(|d| d.message.clone())
            .collect()
    }

    /// Build again from the compile at the counts the count cells hold,
    /// until the structure settles. Returns how many passes it took. On
    /// error the document is left as it was.
    pub fn rebuild(&mut self) -> crate::Result<u32> {
        // The rebuild's spans are recorded only for the profile: a tick
        // records nothing otherwise.
        let profile = crate::profile::enabled();
        if profile {
            crate::trace::start();
        }
        let result = {
            let _s = crate::trace::span("rebuild");
            self.rebuild_passes()
        };
        if profile {
            crate::profile::dump(&crate::trace::finish());
        }
        result
    }

    /// [`Self::rebuild`] for what a reader asks: refused, the document
    /// left as it was, when it would take a collection past what an
    /// element that reads its first items reads, which would then show
    /// nothing. An element past it already (at load, or by a state
    /// restored), one of `past`, refuses nothing.
    pub(super) fn rebuild_for_request(
        &mut self,
        past: crate::fx::HashSet<crate::dast::NodeId>,
    ) -> crate::Result<u32> {
        self.rebuild_allowing(Some(past))
    }

    /// The elements past what they read of a collection now.
    pub(super) fn past_cap(&self) -> crate::fx::HashSet<crate::dast::NodeId> {
        self.built.past_cap().map(|(node, ..)| node).collect()
    }

    fn rebuild_passes(&mut self) -> crate::Result<u32> {
        self.rebuild_allowing(None)
    }

    /// A rebuild; with `past`, one that takes no element past what it
    /// reads but those written at `past`.
    fn rebuild_allowing(
        &mut self,
        past: Option<crate::fx::HashSet<crate::dast::NodeId>>,
    ) -> crate::Result<u32> {
        // Without a repeat the structure never changes: nothing to rebuild.
        let Some(compiled) = self.loaded.compiled.clone() else {
            return Ok(0);
        };
        // The values as they are now are what the build carries.
        let essentials = self.essentials();
        self.session.record(
            &self.built.structure.essential_slots,
            &self.built.cells[essentials],
        );
        let counts = Counts::of(&self.built, &self.session);
        // What every repeat asks for now, kept for an iteration this
        // rebuild drops and a later one brings back.
        self.session.counts = Arc::new(counts.clone());
        // The build borrows the document's math, which a failed rebuild
        // may have added to and leaves valid: it only grows.
        let (built, mut session, passes) =
            settle(&compiled, &self.session, &mut self.math, counts, false).map_err(|e| e.error)?;
        if let Some(past) = past {
            let found: Vec<_> = built
                .past_cap()
                .filter(|(node, ..)| !past.contains(node))
                .collect();
            if let Some(&(node, read, n)) = found.first() {
                let refused = crate::Error::TooLarge(format!(
                    "a <{}> of a collection of {n} items: it reads at most {read} when their count is computed",
                    compiled.dast.str(node),
                ));
                let found = found
                    .iter()
                    .map(|&(node, _, n)| (node, n.min(f64::from(u32::MAX)) as u32))
                    .collect();
                return self.recompile_for_request(&past, found, &refused);
            }
        }
        self.withhold(&built, &mut session, None);
        self.forget_dropped(&built, &mut session);
        // Replace what one build made; the session is the one the build
        // returned.
        self.built = built;
        self.session = session;
        self.math.engine.mark_permanent();
        self.restyle_rebuilt();
        Ok(passes)
    }
}

impl Document {
    /// Keep in `session` what a student changed that `built` has no cell
    /// for, as it is saved, and let go of what it has a cell for again
    /// (#3795).
    /// `carry` takes this build's keys to those of `built`, of another
    /// compile.
    pub(super) fn withhold(
        &self,
        built: &Built,
        session: &mut Session,
        carry: Option<&super::recompile::Carry<'_>>,
    ) {
        let dropped = self.withheld_by(built, carry);
        if dropped.is_empty() && session.withheld.is_empty() {
            return;
        }
        let withheld = Arc::make_mut(&mut session.withheld);
        if !withheld.is_empty() {
            let st = &built.structure;
            for (&(scope, _), &(key, prop)) in st.essential_slots.iter().zip(&st.essential_keys) {
                withheld.remove(&(scope, key, prop));
            }
        }
        withheld.extend(dropped);
    }

    /// The iterations `built` drops of a type that forgets them
    /// ([`ComponentType::forgets_dropped_iterations`]): what was written
    /// to them is forgotten in `session`, so one brought back is made
    /// anew (#3799).
    pub(super) fn forget_dropped(&self, built: &Built, session: &mut Session) {
        let scopes = |b: &Built| -> crate::fx::HashSet<ScopeId> {
            b.structure
                .essential_slots
                .iter()
                .map(|&(s, _)| s)
                .collect()
        };
        let alive = scopes(built);
        let comps = &self.built.components;
        // The iterations of the repeats of a type that forgets them, whose
        // scope names no element of the source (`_addedChildren`, #5798).
        let forgetting: crate::fx::HashSet<ScopeId> = (self.built.structure.repeats.iter())
            .filter(|r| comps.component_type[r.comp.index()].forgets_dropped_iterations())
            .flat_map(|r| r.iter_scopes.iter().copied())
            .collect();
        let in_forgetting = |session: &Session, mut s: ScopeId| {
            for _ in 0..64 {
                if forgetting.contains(&s) {
                    return true;
                }
                if s == ScopeId::NONE || s == ScopeId::DOCUMENT {
                    return false;
                }
                s = session.scopes[s].0;
            }
            false
        };
        #[allow(clippy::iter_over_hash_type, reason = "each forgets its own scope")]
        for scope in scopes(&self.built) {
            if alive.contains(&scope) || scope == ScopeId::NONE {
                continue;
            }
            let node = session.scopes[scope].1;
            let forgets = comps
                .dast_node
                .iter()
                .zip(&comps.component_type)
                .any(|(&n, ty)| n == node && ty.forgets_dropped_iterations())
                || in_forgetting(session, scope);
            if forgets {
                session.forget(scope);
                Arc::make_mut(&mut session.withheld).retain(|&(s, ..), _| s != scope);
            }
        }
    }
}

impl Built {
    /// The elements that read the first items of a collection holding more
    /// than they read, each with how many it reads and the collection's
    /// count.
    pub(super) fn past_cap(&self) -> impl Iterator<Item = (crate::dast::NodeId, u32, f64)> + '_ {
        self.structure
            .capped
            .iter()
            .map(|&(cell, c, read)| {
                (
                    self.components.dast_node[c.index()],
                    read,
                    self.cells[cell.index()],
                )
            })
            .filter(|&(node, read, n)| n > f64::from(read) && !node.is_none())
    }
}

/// Build `compiled` at `counts`, reading `session`, schedule and compute,
/// and again at the counts the count cells then hold, until every repeat
/// was built with the count its cell asks for: what the last build made,
/// the session it returned, and how many passes it took. With `reseed`,
/// every pass after the first stamps seeded cells afresh (a load).
/// `session` is only read; `math` is lent to every pass, which may add to
/// it, so a caller that fails here is left as it was but for what its
/// math gained.
pub(super) fn settle(
    compiled: &Arc<Compiled>,
    session: &Session,
    math: &mut MathStore,
    mut counts: Counts,
    reseed: bool,
) -> std::result::Result<(Built, Session, u32), Unsettled> {
    let passes = compiled.plans.passes(MAX_PASSES);
    // The session a later pass reads: the last pass's.
    let mut next: Option<Session> = None;
    for pass in 0..passes {
        let built = {
            let _s = crate::trace::span("build");
            crate::trace::count("pass", pass + 1);
            let session = next.as_ref().unwrap_or(session);
            crate::build::build(compiled, session, math, &counts, reseed && pass > 0)?
        };
        let (mut built, mut returned, cycle) = {
            let _s = crate::trace::span("schedule");
            let (built, returned, cycle) = built.schedule_pass(math);
            crate::trace::count("instructions", built.program.len());
            (built, returned, cycle)
        };
        {
            let _s = crate::trace::span("compute");
            crate::trace::count("cells", built.cells.len());
            built.recompute(
                &mut math.engine,
                &mut returned.runtime_strings,
                &returned.typed,
            );
            // A copy seeded from a computed value takes it now, and what
            // reads the copy is computed again (ADR 0056, decision 4). A
            // typed text is copied as interned text: only its input holds
            // its id.
            // A copy of a copy takes its value a round later.
            let seeds = built.structure.late_seeds.clone();
            for _ in 0..seeds.len() {
                let mut late = false;
                for &(cell, source) in &seeds {
                    let a = built.cells[cell.index()];
                    let b = built.cells[source.index()];
                    let b = built.interned_copy(b, &mut returned.runtime_strings, &returned.typed);
                    if a != b && a.to_bits() != b.to_bits() {
                        built.cells[cell.index()] = b;
                        late = true;
                    }
                }
                if !late {
                    break;
                }
                built.recompute(
                    &mut math.engine,
                    &mut returned.runtime_strings,
                    &returned.typed,
                );
            }
        }
        if built.structure_settled() {
            if let Some(cycle) = cycle {
                return Err(cycle.into());
            }
            return Ok((built, returned, pass as u32 + 1));
        }
        counts = Counts::of(&built, &returned);
        // The next pass carries this one's values.
        returned.record(
            &built.structure.essential_slots,
            &built.cells[built.essentials()],
        );
        next = Some(returned);
    }
    Err(unsettled(passes).into())
}

/// Why a document did not settle, and the element at fault where the build
/// stopped at one.
pub(super) struct Unsettled {
    pub(super) error: crate::Error,
    pub(super) node: Option<crate::dast::NodeId>,
}

impl From<crate::build::BuildError> for Unsettled {
    fn from(e: crate::build::BuildError) -> Self {
        let node = match &e {
            crate::build::BuildError::TooLarge(_, node)
            | crate::build::BuildError::Unchecked(_, node) => *node,
        };
        let error = e.into();
        Unsettled { error, node }
    }
}

impl From<crate::Error> for Unsettled {
    fn from(error: crate::Error) -> Self {
        Unsettled { error, node: None }
    }
}

/// The structure did not settle in the passes allowed: a core bug, unless a
/// test load skipped the check.
fn unsettled(passes: usize) -> crate::Error {
    crate::Error::Unchecked(format!(
        "the structure did not settle in {passes} passes, more than its structural depth allows"
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An element the build stops at, for what the compile missed, is an
    /// error, and the rest of the document stands.
    #[test]
    fn an_element_the_build_stops_at_is_an_error_alone() {
        let source = r#"<p name="p">a</p><p name="q">b</p>"#;
        let json = crate::testing::test_utils::dast_json(source);
        let options = LoadOptions::default();
        let plain = Document::load(json.as_bytes(), LoadOptions::default())
            .unwrap()
            .0;
        let p = plain.built.components.dast_node[plain.resolve_path("p").unwrap().index()];
        let error = crate::Error::Unchecked("why".into());
        let needs = crate::compile::LiveNeeds {
            unbuilt: vec![(p, error.clone())],
            ..Default::default()
        };
        let compiled = Document::compile(deserialize(json.as_bytes()).unwrap(), &options, needs);
        let (doc, _) = Document::settle_load(compiled.unwrap(), options).unwrap();
        let told: Vec<_> = doc
            .diagnostics()
            .iter()
            .map(|d| d.message.clone())
            .collect();
        assert_eq!(told, [error.to_string()]);
        assert_eq!(doc.rendered_text(doc.resolve_path("q").unwrap()), "b");
    }
}
