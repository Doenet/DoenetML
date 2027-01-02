//! The loaded document: the cell array, the program that derives cells, and
//! the columnar component layer that names cells for references and the
//! renderer.

use crate::fx::HashMap;
use std::sync::Arc;
use std::time::Duration;

use crate::sym::Handle;

use crate::build::{Gate, Repeat, ScopeId, Structure};
use crate::session::{Counts, MathStore, Session};

use crate::components::{ComponentType, Role, StructureKind, TextKind};
use crate::dast::{Dast, NodeId, StrId, StringTable};
use crate::program::{Program, SymRun, SymState, ValueType};
use crate::tick::eval::{DirtyClosure, Recompute};
use crate::tick::{Request, TickOutcome};

mod act;
mod anchors;
pub(crate) use anchors::LAST_ANCHOR;
mod cascade;
mod clock;
mod copies;
mod counters;
mod display;
pub(crate) use display::{Around, ContainerSettings, SETTINGS as DISPLAY_SETTINGS, Settings};
mod error_boxes;
mod functions;
mod interactive;
mod just_submitted;
mod list_items;
mod load;
mod older_log;
mod outputs;
mod paths;
mod recompile;
pub use paths::RootPath;
mod request;
mod sections;
pub use sections::Submitted;
mod state;
mod sticky;
mod styles;
pub(crate) mod table;
mod variants;
mod visibility;

pub use act::ActionView;
pub(crate) use act::NO_EDIT;
pub use cascade::Revealed;
pub use error_boxes::{BoxPlace, ErrorBox};
pub use list_items::LeadChild;
pub use load::{HostSource, LoadOptions, LoadTimings};
pub(crate) use table::ChildEntry;
pub(crate) use table::ChosenSettings;
pub use table::{Child, ComponentTable};

pub use crate::index::{CellIdx, CompIdx};

/// Build passes allowed before the structure must have settled, at least: a
/// document is allowed its structural depth plus one too.
const MAX_PASSES: usize = 8;

/// No id: the raw `u32` behind every index type's `NONE`, for a caller that reads
/// the table's columns as `u32`s.
pub const NONE: u32 = u32::MAX;
/// Set on a `child_list` entry whose low bits are a string id, not a component.
pub const TEXT_BIT: u32 = 1 << 31;

/// A loaded document: what one build made (`built`), which a rebuild
/// replaces, and what outlives every build. It reads as its build
/// (`Deref<Target = Built>`); what changes a build goes through `built`.
#[derive(Debug, Clone)]
pub struct Document {
    /// What one build made, which a rebuild replaces.
    pub built: Built,
    /// What the session has accumulated: carried values, scopes, strings
    /// interned at runtime.
    pub session: Session,
    /// The math every math value is a handle into, which each build of
    /// the document borrows.
    pub math: MathStore,
    /// What the load settled.
    pub loaded: Loaded,
    /// What the style tables are made of besides the source, and the
    /// tables made so.
    restyled: styles::Restyled,
    /// How a tick recomputes.
    recompute: Recompute,
    /// The host's `readOnly` flag: every tick is refused.
    read_only: bool,
    /// The host's `autoSubmit` flag (`set_auto_submit`).
    auto_submit: bool,
    /// While a tick's answers are submitted automatically, how many
    /// submissions are nested in the current one of them: a submission's
    /// follow-ups may change a response, whose submission is nested in it,
    /// at most `MAX_FOLLOW_UPS` in all. None otherwise.
    auto_submitted: Option<u32>,
    /// While a reader's entry in an input is carried out, the sliders bound
    /// to something else, with what that is before it
    /// (`sliders_bound_beside`).
    entered_in: Vec<(act::Key, f64)>,
    /// The input a reader last typed in without entering it, by key: while
    /// it is in sight its edit may go on (SAVING-2.4).
    editing: Option<act::Key>,
    /// The reader's latest gesture, and what it pressed (#3346).
    gesture: act::Gesture,
    /// What submitted since a host last asked
    /// ([`Self::take_submitters`]), in turn, each with its
    /// [`Submitted::number`] and `left`.
    submitters: std::cell::RefCell<Vec<(act::Key, f64, f64)>>,
    /// How long each component has been on the reader's screen
    /// (CORE-REQUESTS row 136), which no cell follows.
    visibility: visibility::Visibility,
    /// How deep in `tick_and_follow` the document is: its engine reclaims
    /// handles only once the outermost ends (ADR 0142).
    tick_depth: u32,
    /// How many presses in turn are open, one within another
    /// (`press_in_turn`), and how many were made since the outermost began.
    presses_open: u32,
    presses_made: u32,
}

/// What one build of a document made: its cells, program and components.
#[derive(Debug, Clone)]
pub struct Built {
    /// All cells: the constants, then the essential cells, then the
    /// derived ones.
    pub cells: Vec<f64>,
    /// Number of essential cells, which follow the constants.
    pub n_essential: usize,
    /// Number of constants, `cells[..n_const]`: values no tick changes.
    /// The first `n_pool` of them are the session's constant pool.
    pub n_const: usize,
    /// Number of pooled constants, `cells[..n_pool]`, the same in every
    /// build.
    pub n_pool: usize,
    /// What each cell's value means.
    pub value_types: Vec<ValueType>,
    /// The scheduled instructions, which a tick only reads.
    pub program: Program,
    /// What the program's symbolic instructions keep between runs.
    pub sym: SymState,
    /// The dirty closure's tables for `program`, built on first use.
    dirty: Option<DirtyClosure>,
    /// The components: types, names, children and prop cells.
    pub components: ComponentTable,
    /// Names and text: the DAST's table, then the strings the build added,
    /// then those interned since load.
    pub strings: StringTable,
    /// Each string's canonical id, built on first `intern`.
    interned: Option<HashMap<String, StrId>>,
    /// Index of the root `<document>` component.
    pub root: CompIdx,
    /// What the build made of the document's shape, which a rebuild reads.
    pub structure: Structure,
    /// Sticky groups as cells.
    sticky: Vec<sticky::StickyTable>,
    /// One bit per cell a renderer may request.
    interactive: Vec<u64>,
    /// One bit per interactive cell whose requests are refused.
    refused: Vec<u64>,
    /// Each interactive cell of a component that may be disabled, with
    /// that component's `disabled` cell, by cell (ADR 0122).
    disabled_by: Vec<(CellIdx, CellIdx)>,
    /// Which cells the document computes.
    live: crate::build::Live,
    /// The components something other than a student presses (ADR 0042),
    /// in document order: a type with `triggers` not inside another.
    pub(crate) pressed: Vec<CompIdx>,
    /// What waits on an event in an extend of a container, as a table's
    /// `links` ([`Document::links_now`]), made when first asked for.
    chained: std::sync::OnceLock<Vec<(CompIdx, u16, CompIdx)>>,
    /// What each answer's credit depends on, which clears its
    /// `justSubmitted` (ADR 0097), made on first use.
    watches: std::sync::OnceLock<Vec<just_submitted::Watch>>,
    /// Each coordinate kept of the last point an anchor was at, with the
    /// one shown (`Document::keep_anchors`), made on first use.
    kept_anchors: std::sync::OnceLock<Vec<(CellIdx, CellIdx)>>,
    /// The answer whose credit each input shows (`Document::input_answer`),
    /// by input, made on first use.
    input_answers: std::sync::OnceLock<Vec<Option<CompIdx>>>,
    /// The inputs that keep an edit apart from their value (an
    /// `immediateBase`, SAVING-2.4), made on first use.
    pub(crate) edit_inputs: std::sync::OnceLock<Vec<CompIdx>>,
}

impl std::ops::Deref for Document {
    type Target = Built;

    fn deref(&self) -> &Built {
        &self.built
    }
}

/// What a document's load settled, which every rebuild carries.
#[derive(Debug, Clone)]
pub struct Loaded {
    /// The source's literal attributes, for a renderer.
    pub literal_attrs: Arc<crate::dast::LiteralAttrs>,
    /// The settings the source writes with a reference, for a renderer
    /// ([`Document::attr_through`]).
    pub(crate) given_settings: Arc<[(crate::dast::NodeId, &'static str)]>,
    /// The display settings containers write (INHERITANCE-1.5, #3214).
    pub(crate) container_settings: Arc<ContainerSettings>,
    /// The answers whose implicit input takes a list (ANSWERS-1.8), by
    /// node.
    pub(crate) list_answers: Arc<[crate::dast::NodeId]>,
    /// The answers left with nothing to check by an error of the author's
    /// ([`Plans::unscored`](crate::compile::ir::Plans)), sorted.
    pub(crate) unscored: Arc<[crate::dast::NodeId]>,
    /// Each input written elsewhere with `forAnswer` and the answer it
    /// names (answer.for-answer), by node.
    pub(crate) for_answers: Arc<[(crate::dast::NodeId, crate::dast::NodeId)]>,
    /// The document as compiled at load, which every rebuild stamps. Kept
    /// only by a document with a repeat, since one without never rebuilds.
    pub compiled: Option<Arc<crate::compile::Compiled>>,
    /// How it was loaded, kept where an element reads the first items of a
    /// collection: a state restored may have it compiled again to read more.
    pub(crate) options: Option<Arc<LoadOptions>>,
    /// The elements that are errors for a collection too long for them
    /// (`Plans::overfull`), which a shorter one may bring back.
    pub(crate) overfull: Arc<[NodeId]>,
    /// The elements' stable keys, by which saved state names cells.
    pub(crate) keys: Arc<crate::compile::keys::Keys>,
    /// The document's structural depth: zero without repeats.
    pub structural_depth: u32,
    /// The source's version hash, the version saved state was made in.
    pub(crate) version: u64,
    /// The compile's diagnostics.
    pub(crate) diagnostics: crate::diagnostics::Diagnostics,
    /// What the reference sites cause where they stand, in node order
    /// (a core API `showReference`, ADR 0120).
    pub(crate) site_diagnostics: Arc<[crate::diagnostics::Diagnostics]>,
    /// The document's variant components and variants (ADR 0085).
    pub(crate) variants: Arc<crate::compile::variants::Variants>,
    /// The compile, where a style definition or a palette has a value
    /// written as a reference: its source, which the scopes' tables are
    /// made of again as the value changes (#4203).
    pub(crate) style_source: Option<Arc<crate::compile::Compiled>>,
    /// The style table of each scope (ADR 0084).
    pub(crate) styles: Arc<crate::style::StyleTables>,
    /// For each error diagnostic, by index, the nodes from its cause up to
    /// the root, and whether the cause is a reference: where its box goes
    /// (DIAGNOSTICS-1.2, [`Document::error_boxes`]).
    pub(crate) error_chains: Arc<Vec<(usize, Vec<NodeId>, error_boxes::Cause)>>,
    /// The elements that are copies cut from their referents (`copy`,
    /// `copyWithState`), in node order.
    pub(crate) unlinked: Arc<[NodeId]>,
    /// Every element made from a referent, an extend or a copy, with each
    /// reference written right inside it (`$t` in `<graph extend="$g">$t
    /// </graph>`), in node order; the element alone is there too, with
    /// [`NodeId::NONE`].
    pub(crate) made_from: Arc<[(NodeId, NodeId)]>,
    /// The sliders with a `bindValueTo` that names a component, and that
    /// component ([`Dast::bound_sliders`](crate::dast::Dast)).
    pub(crate) bound_sliders: Arc<[(NodeId, NodeId)]>,
    /// The elements made from a reference in error (`extend` or `copy`),
    /// in node order: one boxed for it shows the blank, not a box, and the
    /// reference's error box follows it (DIAGNOSTICS-2.7, #4900).
    pub(crate) made_from_error: Arc<[NodeId]>,
    /// Each DAST node's tag (or text), by node: the tag an element was
    /// written with, which a type with several tags does not keep.
    pub(crate) written: Arc<Vec<StrId>>,
    /// The DAST's elements another document gave, with its index, in node
    /// order: empty for a document of one source (NAMES-1.6).
    source_docs: Vec<(NodeId, u32)>,
    /// The choices written for repeats in a choice input, and the nodes
    /// the author wrote them as.
    choice_copies: Option<crate::dast::choice_repeats::ChoiceCopies>,
}

/// The built document: its cells and program, which are essential or constant,
/// and a recompute.
impl Built {
    /// What a build made, as the document holds it: its strings after
    /// those interned since load, and its tables of sticky groups and of
    /// interactive and refused cells.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn new(
        cells: Vec<f64>,
        n_essential: usize,
        n_const: usize,
        value_types: Vec<ValueType>,
        program: Program,
        components: ComponentTable,
        strings: StringTable,
        root: CompIdx,
        structure: Structure,
        session: &Session,
        live: crate::build::Live,
        engine: &crate::sym::Engine,
    ) -> Self {
        let mut strings = strings;
        // Strings interned before this build keep their ids.
        for s in &session.runtime_strings {
            strings.push(s);
        }
        let mut built = Built {
            cells,
            n_essential,
            n_const,
            // The pool the build returned is the front of its cells.
            n_pool: session.pool.len(),
            value_types,
            sym: SymState::new(&program),
            program,
            dirty: None,
            components,
            strings,
            interned: None,
            root,
            structure,
            sticky: Vec::new(),
            interactive: Vec::new(),
            refused: Vec::new(),
            disabled_by: Vec::new(),
            live,
            pressed: Vec::new(),
            chained: std::sync::OnceLock::new(),
            watches: std::sync::OnceLock::new(),
            kept_anchors: std::sync::OnceLock::new(),
            input_answers: std::sync::OnceLock::new(),
            edit_inputs: std::sync::OnceLock::new(),
        };
        built.sticky = built.sticky_tables();
        built.interactive = built.interactive_bits();
        built.refused = built.refused_bits(engine);
        built.disabled_by = built.disabled_inputs();
        built.pressed = built.pressed_components();
        built
    }

    /// The essential cells' indices: after the constants.
    pub fn essentials(&self) -> std::ops::Range<usize> {
        self.n_const..self.n_const + self.n_essential
    }

    /// Whether `cell` is essential: a stored value a request may write, which
    /// no instruction computes.
    pub fn is_essential(&self, cell: CellIdx) -> bool {
        self.essentials().contains(&cell.index())
    }

    /// A constant: a value no tick changes, such as an
    /// iteration index, a math handle or a `fixed` value. The constants
    /// come first, the pooled ones before the rest.
    pub fn is_const(&self, cell: CellIdx) -> bool {
        cell.index() < self.n_const
    }

    /// Recompute all derived cells from the essential cells, in `engine`;
    /// a string a join makes is added to `added`, the session's (ADR 0053),
    /// and what was typed is read from `typed`.
    pub(crate) fn recompute(
        &mut self,
        engine: &mut crate::sym::Engine,
        added: &mut Vec<String>,
        typed: &crate::program::Typed,
    ) {
        let mut sym = SymRun {
            state: &mut self.sym,
            engine,
            texts: Some(crate::program::Texts {
                strings: &mut self.strings,
                interned: &mut self.interned,
                added,
                typed,
            }),
        };
        self.program.run_all(&mut sym, &mut self.cells);
    }

    /// `v`, or, when it is a typed text, the interned id of its text: the
    /// value a copy of it into any essential cell but its owner's holds,
    /// since the owner's next keystroke drops the typed one
    /// (`program::Typed`). A typed text no longer held is the missing value.
    pub(crate) fn interned_copy(
        &mut self,
        v: f64,
        added: &mut Vec<String>,
        typed: &crate::program::Typed,
    ) -> f64 {
        if !crate::program::Typed::is_typed(v) {
            return v;
        }
        let Some(text) = typed.get(v).map(str::to_string) else {
            return crate::program::MISSING;
        };
        crate::program::Texts {
            strings: &mut self.strings,
            interned: &mut self.interned,
            added,
            typed,
        }
        .intern(&text)
    }
}

impl Loaded {
    /// What a load settles from `compiled`, which a document with a
    /// repeat keeps to rebuild from.
    pub(crate) fn of(compiled: Arc<crate::compile::Compiled>) -> Self {
        let overfull = compiled.plans.overfull();
        Loaded {
            literal_attrs: Arc::default(),
            given_settings: compiled.plans.given_settings.clone(),
            container_settings: compiled.plans.container_settings.clone(),
            list_answers: compiled.plans.list_answers.clone(),
            unscored: {
                let mut unscored: Vec<_> = compiled.plans.unscored.iter().copied().collect();
                crate::order::InOrder::order(&mut unscored[..]);
                unscored.into()
            },
            for_answers: compiled.plans.for_answers.clone(),
            keys: compiled.plans.keys.clone(),
            structural_depth: compiled.plans.structural_depth,
            version: compiled.plans.version,
            diagnostics: compiled.diagnostics.clone(),
            site_diagnostics: compiled.site_diagnostics.clone(),
            variants: compiled.plans.variants.clone(),
            style_source: (!compiled.styles.placed.is_empty()
                || (compiled.plans.style_overrides.values().flatten())
                    .any(|&(k, _)| crate::style::is_scope_setting(k)))
            .then(|| compiled.clone()),
            styles: compiled.styles.clone(),
            error_chains: Arc::new(error_boxes::error_chains(
                &compiled.dast,
                &compiled.diagnostics,
            )),
            made_from_error: error_boxes::made_from_error(&compiled.dast, &compiled.diagnostics),
            unlinked: NodeId::below(compiled.dast.len())
                .filter(|&n| {
                    compiled.dast.kind(n) == crate::dast::NodeKind::Element
                        && (compiled.dast.copy_kind(n)).is_some_and(|kind| kind.unlinked())
                })
                .collect(),
            made_from: (NodeId::below(compiled.dast.len()))
                .filter(|&n| {
                    compiled.dast.kind(n) == crate::dast::NodeKind::Element
                        && compiled.dast.copy_kind(n).is_some()
                })
                .flat_map(|n| {
                    (compiled.dast.children(n).iter().copied())
                        .filter(|&k| compiled.dast.kind(k) == crate::dast::NodeKind::Macro)
                        .chain([NodeId::NONE])
                        .map(move |k| (n, k))
                })
                .collect::<std::collections::BTreeSet<_>>()
                .into_iter()
                .collect(),
            bound_sliders: compiled.dast.bound_sliders(),
            written: Arc::new(
                NodeId::below(compiled.dast.len())
                    .map(|n| compiled.dast.str_id(n))
                    .collect(),
            ),
            source_docs: compiled.dast.source_docs().to_vec(),
            choice_copies: compiled.dast.choice_copies().cloned(),
            options: None,
            // Kept to build again: a count may change, or a reload may
            // bring back the seed its free samplers drew from (#3908).
            // Or a state restored may give a collection more items than
            // what reads it was compiled for (#3847).
            compiled: (compiled.plans.has_repeats()
                || !compiled.plans.variants.free_draws.is_empty()
                || compiled.plans.reads_first_items()
                || !overfull.is_empty())
            .then_some(compiled),
            overfull: overfull.into(),
        }
    }
}

impl Document {
    /// The node the author wrote that `n` stands for: `n`, or the one a
    /// choice a repeat gives was written from.
    pub(crate) fn original_node(&self, n: NodeId) -> NodeId {
        let copies = self.loaded.choice_copies.as_ref();
        copies.and_then(|c| c.original(n)).unwrap_or(n)
    }

    /// The source document component `c` came from, for content another
    /// document gave (NAMES-1.6); None for the document's own content and
    /// for a component the build made.
    pub fn source_doc(&self, c: CompIdx) -> Option<u32> {
        let n = self.components.dast_node[c.index()];
        let docs = &self.loaded.source_docs;
        docs.binary_search_by_key(&n, |&(m, _)| m)
            .ok()
            .map(|i| docs[i].1)
    }
}

/// The document's engine and cells: math parsed and interned, a value written
/// to an essential cell, a recompute.
impl Document {
    /// A document of `built`, the session its build returned, the math it
    /// is handles into, and what the load settled.
    pub(crate) fn new(built: Built, session: Session, mut math: MathStore, loaded: Loaded) -> Self {
        math.engine.mark_permanent();
        Document {
            built,
            session,
            math,
            loaded,
            restyled: Default::default(),
            recompute: Recompute::default(),
            read_only: false,
            auto_submit: false,
            auto_submitted: None,
            entered_in: Vec::new(),
            editing: None,
            gesture: act::Gesture::default(),
            submitters: Default::default(),
            visibility: Default::default(),
            tick_depth: 0,
            presses_open: 0,
            presses_made: 0,
        }
    }

    /// Free the engine's handles that nothing holds, when enough may be
    /// garbage (ADR 0142). Its roots are every value the document keeps:
    /// the cells, the symbolic instructions' memo, the essential defaults,
    /// the exact forms beside lowered maths (ADR 0141), and what the
    /// session carries over a rebuild (written values, parked ones, the
    /// pool). A value a root misses would read as another
    /// expression once its slot is reused, so a new place that keeps a
    /// value is added here.
    pub(crate) fn reclaim_math(&mut self) {
        if !self.math.engine.wants_reclaim() {
            return;
        }
        let built = &self.built;
        let session = &self.session;
        self.math.engine.reclaim(|root| {
            built.cells.iter().for_each(|&v| root(v));
            built.sym.values().for_each(&mut *root);
            built
                .structure
                .essential_defaults
                .iter()
                .for_each(|&v| root(v));
            for vs in session.values.iter() {
                vs.iter().flatten().for_each(|&v| root(v));
            }
            // Marking is the same in any order: it only sets what is live.
            #[allow(clippy::iter_over_hash_type)]
            for p in session.parked.values() {
                root(p.value);
                p.view_default.into_iter().for_each(&mut *root);
            }
            session.pool.values().iter().for_each(|&(v, _)| root(v));
            // A lowered math's exact form (ADR 0141). Marking is the same
            // in any order.
            #[allow(clippy::iter_over_hash_type)]
            for &h in built.sym.exact.values() {
                root(h.typed().to_value());
                root(h.number().to_value());
            }
        });
        // Every handle a value holds by its type is live: a math cell's,
        // and a symbolic number's (ADR 0142).
        #[cfg(debug_assertions)]
        for (i, (&v, ty)) in self
            .built
            .cells
            .iter()
            .zip(&self.built.value_types)
            .enumerate()
        {
            let held = match crate::program::symbolic_handle(v) {
                Some(h) => Some(h),
                None if *ty == ValueType::Math && !v.is_nan() => Some(v as u32),
                None => None,
            };
            if let Some(h) = held {
                assert!(
                    !self.math.engine.is_freed(Handle::new(h)),
                    "cell {i} holds handle {h}, which a reclaim freed"
                );
            }
        }
    }

    /// The number `text` is, read as math reads text, as the current core
    /// evaluates a typed math to a number (VALUES-2.8: `3/4` is 0.75, `pi`
    /// is π): what a host writes to a math input bound to a number (CORE-REQUESTS
    /// row 173). The missing value (NaN) for text that is no real number.
    pub fn number_of_text(&mut self, text: &str) -> f64 {
        self.math.engine.number_of_text(text)
    }

    /// Parse math text (what a student typed) into the engine: the value to
    /// request on a mathInput's `expr` cell. A comma outside brackets is
    /// refused as invalid input, as text that does not parse is: a math is
    /// one value (LISTS-1.7; a `<mathInput list>` takes a list).
    pub fn parse_math(&mut self, text: &str) -> std::result::Result<f64, String> {
        if crate::components::one_value::comma_outside_brackets(text) {
            return Err(format!(
                "`{}` is several values separated by commas, and a math input holds one",
                text.trim()
            ));
        }
        self.parse_saved_math(text)
    }

    /// Parse math text typed into math input `input`: a list where the
    /// input is a `<mathInput list>`, whose value is a list of maths (LISTS-1.7), else one value, as [`parse_math`](Self::parse_math).
    pub fn parse_math_for(
        &mut self,
        input: CompIdx,
        text: &str,
    ) -> std::result::Result<f64, String> {
        let list = self.takes_list(input);
        let keep = !self.splits_symbols(input);
        if keep && !list {
            if crate::components::one_value::comma_outside_brackets(text) {
                return self.parse_math(text);
            }
            let opts = crate::sym::ParseOpts {
                no_split: true,
                ..Default::default()
            };
            return Ok(self.math.engine.parse_as(text, Some(&opts))?.to_value());
        }
        if list && text.trim().is_empty() {
            Ok(self.math.engine.empty_list().to_value())
        } else if list {
            self.parse_saved_math(text)
        } else {
            self.parse_math(text)
        }
    }

    /// Parse LaTeX typed into math input `input` (what MathQuill writes,
    /// #3359), as the current core reads it: the input's `removeStrings`
    /// taken out, the LaTeX normalized (`unionFromU`), its words kept whole
    /// as `splitSymbols` says ([`latex_input`](crate::sym::latex_input)),
    /// then parsed with its `functionSymbols` and
    /// `parseScientificNotation`. Empty LaTeX is the blank expression. A
    /// list is refused where the input takes one value (LISTS-1.7), as
    /// [`parse_math_for`](Self::parse_math_for) refuses one.
    pub fn parse_math_latex_for(
        &mut self,
        input: CompIdx,
        latex: &str,
    ) -> std::result::Result<f64, String> {
        let (wrapped, opts, list) = self.math_latex_reading(input, latex);
        // Nothing entered in a list input: the empty list, no entry
        // (ACTIONS-1.4), where a blank math would be one blank entry.
        if list && latex.trim().is_empty() {
            return Ok(self.math.engine.empty_list().to_value());
        }
        let h = self.math.engine.parse_as(&wrapped, Some(&opts))?;
        if !list && crate::sym::extract::operator(self.math.engine.expr(h)) == "list" {
            return Err(several_values(latex));
        }
        Ok(h.to_value())
    }

    /// Why `latex` read into math input `input` gives no expression, as
    /// [`parse_math_latex_for`](Self::parse_math_latex_for) says, read
    /// without storing anything: none when it parses (a math input's
    /// preview, `errorMessageRawRenderer`, CORE-REQUESTS row 37).
    pub fn math_latex_error_for(&self, input: CompIdx, latex: &str) -> Option<String> {
        let (wrapped, opts, list) = self.math_latex_reading(input, latex);
        let mut engine = crate::sym::Engine::new();
        match engine.parse_as(&wrapped, Some(&opts)) {
            Err(why) => Some(why),
            Ok(h) => (!list && crate::sym::extract::operator(engine.expr(h)) == "list")
                .then(|| several_values(latex)),
        }
    }

    /// The LaTeX the box of math input `input` shows for its literal
    /// prefill, where it holds a string `removeStrings` takes out: the
    /// prefill as written, which its value, that LaTeX read as an entry,
    /// is not (mathInput.remove-strings, #2996). None for any other.
    pub fn prefill_shown_latex(&self, input: CompIdx) -> Option<String> {
        let text = self.input_attr(input, "prefill")?;
        let remove: Vec<String> = self
            .box_attr(input, "removeStrings")?
            .split_whitespace()
            .map(str::to_string)
            .collect();
        let (_, opts, _) = self.math_latex_reading(input, "");
        let opts = crate::sym::ParseOpts {
            latex: false,
            no_split: !self.splits_symbols(input),
            ..opts
        };
        let mut engine = crate::sym::Engine::new();
        let h = engine.parse_as(text.trim(), Some(&opts)).ok()?;
        let shown = engine.latex(h);
        (crate::sym::latex_input::remove_strings(&shown, &remove) != shown).then_some(shown)
    }

    /// The LaTeX the box of math input `input` shows of the prefill it
    /// follows, the math `prefill`: where it holds a string `removeStrings`
    /// takes out, while the input holds, in `held`, that LaTeX read as an
    /// entry (mathInput.remove-strings, #3602). None for any other.
    pub(crate) fn followed_prefill_latex(
        &self,
        input: CompIdx,
        prefill: f64,
        held: f64,
    ) -> Option<String> {
        let at = |h: f64| {
            (h >= 0.0 && h.fract() == 0.0 && h < self.math.engine.end() as f64)
                .then(|| Handle::from_value(h))
        };
        let (prefill, held) = (at(prefill)?, at(held)?);
        let shown = self.math.engine.latex(prefill);
        let remove = self.box_attr(input, "removeStrings")?;
        let remove: Vec<String> = remove.split_whitespace().map(str::to_string).collect();
        if crate::sym::latex_input::remove_strings(&shown, &remove) == shown {
            return None;
        }
        let (wrapped, opts, _) = self.math_latex_reading(input, &shown);
        let mut engine = crate::sym::Engine::new();
        let read = engine.parse_as(&wrapped, Some(&opts)).ok()?;
        (engine.expr(read) == self.math.engine.expr(held)).then_some(shown)
    }

    /// `latex` made ready for the parser as math input `input` reads it,
    /// the options it is parsed with, and whether the input takes a list.
    fn math_latex_reading(
        &self,
        input: CompIdx,
        latex: &str,
    ) -> (String, crate::sym::ParseOpts, bool) {
        use crate::sym::latex_input;
        let flag = |doc: &Self, name: &str| {
            doc.box_attr(input, name)
                .is_some_and(|v| matches!(v.trim().to_ascii_lowercase().as_str(), "" | "true"))
        };
        let words = |doc: &Self, name: &str| {
            doc.box_attr(input, name)
                .map(|v| v.split_whitespace().map(str::to_string).collect::<Vec<_>>())
        };
        let list = self.takes_list(input);
        // Its own `parseScientificNotation`, else its answer's (#2986).
        let scientific = match self.box_attr(input, "parseScientificNotation") {
            Some(_) => flag(self, "parseScientificNotation"),
            None => std::iter::successors(self.parent(input), |&p| self.parent(p))
                .find(|&p| self.component_type(p).takes_submissions())
                .and_then(|a| self.attr_text(a, "parseScientificNotation"))
                .is_some_and(|v| !v.trim().eq_ignore_ascii_case("false")),
        };
        let removed =
            latex_input::remove_strings(latex, &words(self, "removeStrings").unwrap_or_default());
        let union_from_u = flag(self, "unionFromU");
        let normalized = latex_input::normalize(&removed, union_from_u);
        let wrapped = latex_input::wrap_words(&normalized, self.splits_symbols(input), scientific);
        let opts = crate::sym::ParseOpts {
            latex: true,
            scientific,
            function_symbols: words(self, "functionSymbols"),
            ..Default::default()
        };
        (wrapped, opts, list)
    }

    /// Attribute `name` of math input `input` as written, else, for a box
    /// of a fraction or a matrix input (a part the core makes, `_…`), as
    /// that input writes it, as the current core passes its reading
    /// attributes down (`unionFromU`, `splitSymbols`, `functionSymbols`,
    /// `parseScientificNotation`).
    fn box_attr(&self, input: CompIdx, name: &str) -> Option<String> {
        std::iter::successors(Some(input), |&c| {
            self.component_type(c)
                .tag()
                .starts_with('_')
                .then(|| self.parent(c))
                .flatten()
        })
        .find_map(|c| self.input_attr(c, name))
    }

    /// Attribute `name` of component `input` as written, else as the nearest
    /// of its type it extends or was copied with its container from writes
    /// it: an extend is the same input, and reads
    /// what is typed into it as its source does (REFERENCES-1.9, #4680).
    pub(crate) fn input_attr(&self, input: CompIdx, name: &str) -> Option<String> {
        let ty = self.component_type(input);
        std::iter::successors(Some(input), |&c| {
            self.referent(c).filter(|&r| self.component_type(r) == ty)
        })
        .find_map(|c| self.attr_text(c, name))
    }

    /// Whether input `input`, or else what it extends, is written to hold a
    /// list (`<mathInput list>`).
    pub(crate) fn says_list(&self, input: CompIdx) -> bool {
        (self.input_attr(input, "list")).is_some_and(|v| !v.trim().eq_ignore_ascii_case("false"))
    }

    /// Whether math input `input` takes a list (LISTS-1.7): a `<mathInput
    /// list>` or an extend of one, or the input an answer whose content is a list made
    /// (ANSWERS-1.8).
    pub fn takes_list(&self, input: CompIdx) -> bool {
        if self.says_list(input) {
            return true;
        }
        // A copy's input is its referent's again (ADR 0056): the answer
        // it copies decides.
        self.components.dast_node[input.index()] == crate::dast::NodeId::NONE
            && self.parent(input).is_some_and(|mut a| {
                for _ in 0..16 {
                    if self
                        .loaded
                        .list_answers
                        .contains(&self.components.dast_node[a.index()])
                    {
                        return true;
                    }
                    match self.components.referent[a.index()] {
                        r if r != CompIdx::NONE && r != a => a = r,
                        _ => return false,
                    }
                }
                false
            })
    }

    /// Whether what is typed into math input `input` has its multi-letter
    /// symbols split: as a literal `splitSymbols` on the input says, else
    /// one on the answer it is in, made by it or written there (ADR 0098,
    /// #3740).
    pub fn splits_symbols(&self, input: CompIdx) -> bool {
        self.box_attr(input, "splitSymbols")
            .or_else(|| {
                self.parent(input)
                    .filter(|&a| self.component_type(a).takes_submissions())
                    .and_then(|a| self.attr_text(a, "splitSymbols"))
            })
            .is_none_or(|v| !v.trim().eq_ignore_ascii_case("false"))
    }

    /// Parse math text a document saved, as it was saved: no value it held
    /// is refused on reading it back.
    pub(crate) fn parse_saved_math(&mut self, text: &str) -> std::result::Result<f64, String> {
        Ok(self.math.engine.parse(text)?.to_value())
    }

    /// The id of `text` in the string table, as a cell value: the value to
    /// request on a text cell (a `<textInput>`'s). Interns the text if the
    /// table does not have it yet; equal text gets equal ids.
    pub fn intern(&mut self, text: &str) -> f64 {
        crate::program::Texts {
            strings: &mut self.built.strings,
            interned: &mut self.built.interned,
            added: &mut self.session.runtime_strings,
            typed: &self.session.typed,
        }
        .intern(text)
    }

    /// The value to request on a text input's cell for what a student
    /// typed: `text` under an id of its own, not interned
    /// (`program::Typed`). The tick that writes it makes it the input's
    /// text, replacing the one before; a tick that does not drops it.
    pub fn typed_text(&mut self, text: &str) -> f64 {
        Arc::make_mut(&mut self.session.typed).pending(text)
    }

    /// The text text cell value `v` names (an interned string or a typed
    /// one), if any.
    pub fn text_of(&self, v: f64) -> Option<&str> {
        crate::program::texts::text_of(&self.built.strings, &self.session.typed, v)
    }

    /// How many typed texts the session holds, and their bytes.
    pub fn typed_held(&self) -> (usize, usize) {
        self.session.typed.held()
    }

    /// What a reader of math cell `cell` finds. A cell past the table,
    /// NaN, or a value that names no expression in the engine (a cell of
    /// another kind read as math) holds none: every reader below goes
    /// through it, so a caller's index or a number cell read as math is
    /// an empty answer, never a panic.
    fn math_at(&self, cell: CellIdx) -> MathAt {
        let Some(&h) = self.cells.get(cell.index()) else {
            return MathAt::Nothing;
        };
        if crate::program::is_missing(h) {
            MathAt::Missing
        } else if h >= 0.0 && h.fract() == 0.0 && h < self.math.engine.end() as f64 {
            MathAt::Expr(Handle::from_value(h))
        } else {
            MathAt::Nothing
        }
    }

    /// Whether math cell `cell` holds an expression that is no number
    /// (`4 + 1`, not `5`).
    pub(crate) fn holds_formula(&self, cell: CellIdx) -> bool {
        matches!(self.math_at(cell), MathAt::Expr(h) if !self.math.engine.is_number(h))
    }

    /// Expression `h` (a parsed value, as [`parse_math_latex_for`](Self::parse_math_latex_for)
    /// returns), as text and as LaTeX: what a math input shows while it is
    /// typed into (#3359). Empty for no expression.
    pub fn handle_text_latex(&self, h: f64) -> (String, String) {
        if h >= 0.0 && h.fract() == 0.0 && h < self.math.engine.end() as f64 {
            let h = Handle::from_value(h);
            (self.math.engine.text(h), self.math.engine.latex(h))
        } else {
            (String::new(), String::new())
        }
    }

    /// The expression math cell `cell` holds as a saved state keeps it
    /// ([`crate::sym::Engine::saved_form`]): its text, or its tree where
    /// text can't say it; `scratch` reads the text back.
    pub(crate) fn saved_math(
        &self,
        cell: CellIdx,
        scratch: &mut crate::sym::Engine,
    ) -> serde_json::Value {
        match self.math_at(cell) {
            MathAt::Expr(h) => self.math.engine.saved_form(h, scratch),
            _ => serde_json::Value::String(self.math_text(cell)),
        }
    }

    /// The text of the math a number cell's symbolic number stands for, a
    /// point's coordinate `a` (#3441); none for any other value.
    pub fn symbolic_text(&self, cell: CellIdx) -> Option<String> {
        crate::program::symbolic_handle(self.cells[cell.index()])
            .map(|h| self.math.engine.text(crate::sym::Handle::new(h)))
    }

    /// The value of `cell` as what shows it as math reads it: a number
    /// with an exact form (`1/2`, ADR 0141) as the symbolic number of it,
    /// simplified.
    pub(crate) fn shown_value(&self, cell: CellIdx) -> f64 {
        match self.sym.exact.get(&cell) {
            Some(h) => crate::program::symbolic(h.number().get()),
            None => self.cells[cell.index()],
        }
    }

    /// Whether `cell` is an entry of the tuple a math holds, which
    /// component `c` was made to show (`$m.x`): a math, though its cell is a
    /// number.
    pub(crate) fn is_entry_of_math(&self, c: CompIdx, cell: CellIdx) -> bool {
        self.components.settings_from.get(&c).is_some_and(|&owner| {
            let ty = self.component_type(owner);
            ty.prop_index("written").is_some()
                && self
                    .prop_cells(owner, "entries")
                    .is_some_and(|cells| cells.contains(&cell))
        })
    }

    /// [`Self::shown_value`] of `cell`, the value of component `c`: as typed
    /// where `c` is an entry of a math, which isn't simplified as a point's
    /// coordinate is.
    pub(crate) fn shown_value_of(&self, c: CompIdx, cell: CellIdx) -> f64 {
        match self.sym.exact.get(&cell) {
            Some(h) if self.is_entry_of_math(c, cell) => crate::program::symbolic(h.typed().get()),
            _ => self.shown_value(cell),
        }
    }

    /// The handle of the math number component `c` shows for its value
    /// `v` ([`Self::shown_value`]): a symbolic number (a point's coordinate `a`, #3441) shown by
    /// what a reference made, `$P.x`, which the current core holds as
    /// math; none for a `<number>` written with it,
    /// `<number>$P.x</number>`, or a reference to one, which it evaluates
    /// to NaN.
    pub(crate) fn number_shown_math(&self, c: CompIdx, v: f64) -> Option<Handle> {
        let h = crate::program::symbolic_handle(v)?;
        let mut root = c;
        while let Some(r) = self.referent(root) {
            root = r;
        }
        let written = self.components.dast_node[root.index()] != NodeId::NONE;
        let a_number = matches!(
            self.component_type(root).text_kind(),
            Some(TextKind::Number(_))
        );
        (!(written && a_number)).then(|| Handle::new(h))
    }

    /// Whether a math cell holds one component of an `<odeSystem>`'s
    /// numerical solution (ADR 0118), which has no formula to show.
    pub(crate) fn is_ode_solution(&self, cell: CellIdx) -> bool {
        match self.math_at(cell) {
            MathAt::Expr(h) => crate::sym::ode::of(self.math.engine.expr(h)).is_some(),
            _ => false,
        }
    }

    /// The expression a math cell holds, as text; empty when blank, `＿` when
    /// missing.
    pub fn math_text(&self, cell: CellIdx) -> String {
        match self.math_at(cell) {
            MathAt::Missing => crate::document::table::BLANK.into(),
            MathAt::Nothing => String::new(),
            MathAt::Expr(h) => self.math.engine.text(h),
        }
    }

    /// The text of each item of the list a math cell holds; none for any
    /// other value.
    pub(crate) fn math_item_texts(&self, cell: CellIdx) -> Option<Vec<String>> {
        match self.math_at(cell) {
            MathAt::Expr(h) => self.math.engine.item_texts(h),
            _ => None,
        }
    }

    /// The expression a math cell holds as the JavaScript math tree, in
    /// JSON (`["interval", ["tuple", 1, 2], ["tuple", false, true]]`):
    /// what text cannot tell apart (an open interval from a tuple); empty
    /// for a NaN handle.
    pub fn math_ast(&self, cell: CellIdx) -> String {
        match self.math_at(cell) {
            MathAt::Expr(h) => self.math.engine.ast_json(h),
            _ => String::new(),
        }
    }

    /// LaTeX of the expression a math cell holds, empty for a NaN handle.
    pub fn math_latex(&self, cell: CellIdx) -> String {
        match self.math_at(cell) {
            MathAt::Expr(h) => self.math.engine.latex(h),
            _ => String::new(),
        }
    }

    /// LaTeX of the expression a math cell holds, rounded and written as
    /// `display` asks (a math's `displayDigits`, `padZeros`, ...), as the
    /// current core writes a math's `latex`; empty for a NaN handle. A
    /// number is [`Display::number_latex`](crate::sym::Display::number_latex)'s.
    pub fn display_latex(&self, cell: CellIdx, display: &crate::sym::Display) -> String {
        match self.math_at(cell) {
            MathAt::Expr(h) => self.math.engine.display_latex(h, display),
            _ => String::new(),
        }
    }

    /// Text of the expression a math cell holds, rounded and written as
    /// `display` asks, as the current core writes a math's `text`; the
    /// blank for a missing value, empty for a NaN handle.
    pub fn display_text(&self, cell: CellIdx, display: &crate::sym::Display) -> String {
        match self.math_at(cell) {
            MathAt::Missing => crate::document::table::BLANK.into(),
            MathAt::Nothing => String::new(),
            MathAt::Expr(h) => self.math.engine.display_text(h, display),
        }
    }

    /// [`Self::display_text`], its scripts written with `_` and `^`: what
    /// a math input's box shows of a value (#3630).
    pub fn display_plain_text(&self, cell: CellIdx, display: &crate::sym::Display) -> String {
        match self.math_at(cell) {
            MathAt::Missing => crate::document::table::BLANK.into(),
            MathAt::Nothing => String::new(),
            MathAt::Expr(h) => self.math.engine.display_plain_text(h, display),
        }
    }

    /// The expression a math cell holds, rounded as `display` asks, as the
    /// JavaScript math tree in JSON: a math's `valueForDisplay`. Empty for
    /// a NaN handle.
    pub fn display_ast(&self, cell: CellIdx, display: &crate::sym::Display) -> String {
        match self.math_at(cell) {
            MathAt::Expr(h) => self.math.engine.display_ast_json(h, display),
            _ => String::new(),
        }
    }

    /// A `<mathInput>` holds any math value, infinity included (a prop
    /// marked `infinite`); every other request site rejects an infinite
    /// ask.
    fn accepts_infinity(&self, cell: CellIdx) -> bool {
        (CompIdx::below(self.components.len())).any(|c| {
            let cells = self.comp_cells(c);
            self.component_type(c)
                .prop_defs()
                .iter()
                .enumerate()
                .any(|(pi, d)| d.infinite && cells.get(pi) == Some(&cell))
        })
    }

    /// Whether `cell` can hold `value`: any number for a number cell, NaN,
    /// a string id in the table or a typed text held for a text cell, NaN
    /// or a handle in the engine for a math cell; nothing for a cell the
    /// document has not.
    pub(super) fn can_hold(&self, cell: CellIdx, value: f64) -> bool {
        let index_below = |n: usize| value >= 0.0 && value.fract() == 0.0 && value < n as f64;
        match self.value_types.get(cell.index()) {
            None => false,
            Some(ValueType::Number) => true,
            Some(ValueType::Text) => {
                value.is_nan()
                    || index_below(self.strings.len())
                    || self.session.typed.get(value).is_some()
            }
            // A handle of a value, not of a template whose leaves name
            // cells (a fuzz crash, #3281: saved, the leaf did not restore).
            Some(ValueType::Math) => {
                value.is_nan()
                    || (index_below(self.math.engine.end())
                        && self.math.engine.is_value(Handle::from_value(value)))
            }
        }
    }

    /// Recompute all derived cells from the essential cells.
    pub fn recompute(&mut self) {
        self.built.recompute(
            &mut self.math.engine,
            &mut self.session.runtime_strings,
            &self.session.typed,
        );
    }

    /// Write an essential cell and recompute. Panics if `cell` is derived.
    pub fn set_essential(&mut self, cell: CellIdx, value: f64) {
        assert!(self.is_essential(cell), "cell {cell} is derived");
        self.built.cells[cell.index()] = value;
        self.recompute();
    }
}

/// Heap footprint of a loaded document, by part.
#[derive(Debug, Clone, Copy, Default)]
pub struct MemoryEstimate {
    pub cells: usize,
    pub program: usize,
    pub components: usize,
    pub strings: usize,
    /// Scope table and essential keys kept for rebuilds.
    pub structure: usize,
    /// The literal attributes kept for a renderer.
    pub attrs: usize,
}

impl MemoryEstimate {
    pub fn total(&self) -> usize {
        self.cells + self.program + self.components + self.strings + self.structure + self.attrs
    }
}

/// What a math cell holds, as [`Document::math_at`] reads it.
enum MathAt {
    /// An expression in the engine.
    Expr(Handle),
    /// The missing value.
    Missing,
    /// No expression: NaN, a value of another kind, or no such cell.
    Nothing,
}

/// Why `latex` entered into a math input that holds one value is refused:
/// it is several, separated by commas (LISTS-1.7).
fn several_values(latex: &str) -> String {
    format!(
        "`{}` is several values separated by commas, and a math input holds one",
        latex.trim()
    )
}
