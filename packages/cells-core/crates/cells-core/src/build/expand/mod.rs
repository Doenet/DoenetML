//! Expand: stamp templates into components per scope, give `$ref` children
//! their type, expand collects and point lists, and turn every prop's
//! [`Source`] into a [`BuiltSource`] (an essential value, an alias, or an
//! operator over slots).

use super::chunk_vec::ChunkVec;
use super::*;
use crate::build::structure::SiteComp;
use crate::compile::variants::Desired;
use crate::components::types::Wanted;
use crate::components::{Collection, PropAt, PropSel};
use crate::order::InOrder as _;

mod aggregate;
mod choice;
mod math;
mod resolve;
mod rows;
mod variants;

// ---------------------------------------------------------------------------
// Expansion state
// ---------------------------------------------------------------------------

/// What holds a seeded slot that takes its source's value as it is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(in crate::build) enum CopiedSeed {
    /// A copy with state: what it captured is what it is written as.
    WithState,
    /// A copy of a value.
    Value,
    Other,
}

crate::index::index_type! {
    /// A position in the build's `op_inputs`, where an operator slot's
    /// input slots are listed: never a slot itself.
    pub(in crate::build) struct OpInputIdx;
}

crate::index::index_type! {
    /// A position in the build's `instances`: a component stamped from a
    /// template element.
    pub(in crate::build) struct InstanceId;
}

crate::index::index_type! {
    /// A position in the build's `repeats`.
    pub(in crate::build) struct RepeatIdx;
}

crate::index::index_type! {
    /// A symbolic template a build has planned: a position in the
    /// builder's `sym_templates`, whose leaves are slots.
    pub(in crate::build) struct SymTemplateId;
}

/// An operator as a build plans it: one the program runs, or a symbolic
/// template still over slots.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::build) enum PlannedOp {
    Spec(OpSpec),
    /// A symbolic template over its leaves; with `blank`, a lowered math's
    /// expression, made only while its value (the first input, before the
    /// leaves) is missing (ADR 0046).
    Template {
        template: SymTemplateId,
        post: Post,
        blank: bool,
        /// The template is one leaf alone, no [`SymText::Piece`]: it writes
        /// nothing through.
        lone: bool,
    },
}

impl PlannedOp {
    pub(in crate::build) fn n_out(&self) -> usize {
        match self {
            PlannedOp::Spec(spec) => spec.n_out(),
            PlannedOp::Template { .. } => 1,
        }
    }

    /// The inputs a request's inverse may write.
    pub(in crate::build) fn writes(&self) -> u64 {
        match self {
            PlannedOp::Spec(spec) => spec.writes(),
            // A `<matrix>`'s template writes its entries (ADR 0060), a
            // `<math>`'s its leaves (CORE-REQUESTS row 77).
            PlannedOp::Template {
                post, blank, lone, ..
            } if post.writes_through(*blank, *lone) => u64::MAX,
            PlannedOp::Template { .. } => 0,
        }
    }
}

/// What a slot is, once expand has stamped it: a given value, a constant, an
/// alias of another slot, or an operator over slots.
#[derive(Debug, Clone)]
pub(in crate::build) enum BuiltSource {
    Unset,
    /// A given value: essential when a student's action can write it, a
    /// constant otherwise.
    Given(f64),
    /// A constant, never essential: an iteration index, a math handle, the
    /// shared missing-referent cell.
    Const(f64),
    Alias(SlotId),
    /// Operator over `op_inputs[start..start + n]`; for a vector operator,
    /// the head (output 0).
    Op(Box<PlannedOp>, OpInputIdx, u16),
    /// Output `k` of the vector instruction headed at `head`.
    VecOut(SlotId, u8),
}

/// Where a reference path has arrived after walking its steps.
#[derive(Debug, Clone)]
pub(in crate::build) enum Resolved {
    Comp(CompIdx),
    /// An iteration of a repeat, named by `$r[k]`.
    Iter(CompIdx, ScopeId),
    /// An index with no referent (`$r[32]` with ten iterations).
    Missing,
    /// `$r[$n]`: any of `items`, the one the cell `index` names when the
    /// document runs; it names no one component.
    Chosen {
        index: SlotId,
        items: Vec<Resolved>,
    },
}

/// Whether what an indexed reference names exists, as a collect that
/// gathers the reference asks (#5039).
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::build) enum Present {
    /// It doesn't: an index past the end.
    Never,
    /// It does, whatever changes.
    Always,
    /// While this slot holds 1.
    When(SlotId),
}

/// One expanded choice.
#[derive(Debug, Clone)]
pub(in crate::build) struct ChoiceInst {
    pub(in crate::build) comp: CompIdx,
    /// The choice it instantiates.
    pub(in crate::build) cid: ChoiceId,
    /// The scope of each built branch (a select's picks in order; every
    /// case of a reactive choice).
    pub(in crate::build) scopes: Vec<ScopeId>,
    /// The branch each of `scopes` instantiates.
    pub(in crate::build) branch_of: Vec<usize>,
    /// Reactive choice: one component per [`ChoiceDef::used`] standing for
    /// that name in every branch.
    pub(in crate::build) iface_comps: Vec<CompIdx>,
}

/// One instantiated template element.
#[derive(Debug, Clone, Copy)]
pub(in crate::build) struct Instance {
    pub(in crate::build) scope: ScopeId,
    pub(in crate::build) template: TemplateId,
    pub(in crate::build) elem: ElemId,
    pub(in crate::build) comp: CompIdx,
}

/// Expand's working state: the compile and session it reads, the components and
/// slots it stamps, and what it lends to the stages after it (define, emit).
/// One per build.
pub(in crate::build) struct Builder<'c> {
    pub(in crate::build) compiled: CompiledRef<'c>,
    /// The session the build reads: carried values, scopes.
    pub(in crate::build) session: &'c Session,
    /// Seed seeded cells again whatever the session carries: a later pass
    /// of a load, before any student has changed a value.
    pub(in crate::build) reseed: bool,
    /// The document's engine, lent for the build, which may add to it.
    pub(in crate::build) engine: &'c mut Engine,
    /// The handle of each constant expression of the source, lent with
    /// the engine it is a handle into.
    pub(in crate::build) math_constants:
        &'c mut HashMap<(ExprId, crate::program::Post), crate::sym::Handle>,
    /// Templates of `Instantiate` instructions, cell leaves holding slots
    /// until emit rebinds them to cells and imports them.
    pub(in crate::build) sym_templates: Vec<Tree<SlotId>>,
    /// Slots defining a cell that is not a number, with its type. A cell's
    /// type is its defining slot's, so an alias never changes it.
    pub(in crate::build) typed_slots: Vec<(SlotId, ValueType)>,
    /// Each component showing one entry of a list, by an index a cell
    /// gives: the list, what is added to the index, and the cell's slot
    /// (`ComponentTable::entry_by_cell`).
    pub(in crate::build) entry_slots: Vec<(CompIdx, CompIdx, i64, SlotId)>,
    /// Each component showing whichever of several an index names: what is
    /// added to the index, its slots (with `true`, subtracted), and what it
    /// names (`ComponentTable::settings_by_cell`).
    #[allow(clippy::type_complexity)]
    pub(in crate::build) settings_slots:
        Vec<(CompIdx, i64, Vec<(SlotId, bool)>, Vec<Option<CompIdx>>)>,
    /// The same of each stand-in an `extend` is made from
    /// (`ComponentTable::chosen`).
    #[allow(clippy::type_complexity)]
    pub(in crate::build) chosen_slots:
        Vec<(CompIdx, i64, Vec<(SlotId, bool)>, Vec<Option<CompIdx>>)>,
    /// Each link a component waits on through a list entry an index from
    /// cells names (`triggerWhenObjectsClicked="$l[$i]"`, #5801): the
    /// component, its attribute, what is added to the index, its slots
    /// (with `true`, subtracted), and the entries it names
    /// (`ComponentTable::chosen_links`).
    #[allow(clippy::type_complexity)]
    pub(in crate::build) link_chosen_slots:
        Vec<(CompIdx, u16, i64, Vec<(SlotId, bool)>, Vec<Option<CompIdx>>)>,
    /// The slots of given numbers written as exact ones, `1/2`, each with
    /// the text its math is read from (ADR 0141).
    pub(in crate::build) exact_texts: Vec<(SlotId, StrId)>,
    /// The value slots of written `<number>`s, where a coordinate is
    /// written as an exact number (`SymState::decimal`).
    pub(in crate::build) decimal_slots: Vec<SlotId>,
    /// The slots a math as written stops at, simplified (ADR 0141).
    pub(in crate::build) simplified_slots: Vec<SlotId>,
    pub(in crate::build) components: ComponentTable,
    pub(in crate::build) slot_base: Vec<SlotId>,
    /// Per component, its elided ports, a bit each (ADR 0123): port `pi`
    /// is its slot at `pi` less the elided ports before it.
    pub(in crate::build) elided_ports: Vec<u64>,
    /// The one slot every elided port reads (ADR 0123); its cell is the
    /// dead cell. None until a component elides a port.
    pub(in crate::build) elided: Option<SlotId>,
    /// Per component, how many of its slots are public props when that is
    /// not its type table's count (an element whose list holds points).
    /// NONE: the table's.
    pub(in crate::build) n_public: Vec<u32>,
    pub(in crate::build) sources: ChunkVec<BuiltSource>,
    /// Owning component of each slot (its port: [`Slots::port_of`]).
    pub(in crate::build) slot_comp: ChunkVec<CompIdx>,
    pub(in crate::build) op_inputs: Vec<SlotId>,
    /// Carried over from the previous build and extended.
    pub(in crate::build) scopes: ScopeTable,
    /// Per scope: element -> component, for the scope's template.
    pub(in crate::build) scope_comps: Vec<Vec<CompIdx>>,
    /// Per component: index into `instances`, or NONE for synthesized ones.
    pub(in crate::build) comp_instance: Vec<InstanceId>,
    pub(in crate::build) instances: Vec<Instance>,
    /// Per component: index into `repeats` for a repeat component, or
    /// NONE.
    pub(in crate::build) comp_repeat: Vec<RepeatIdx>,
    pub(in crate::build) repeats: Vec<Repeat>,
    /// The cases a collect gathers through (#3848).
    pub(in crate::build) gates: Vec<Gate>,
    /// The lists of a live length a collect gathers from.
    pub(in crate::build) lengths: Vec<Length>,
    /// The reference sites built: one per site and instance of where it
    /// stands (a core API `showReference`, ADR 0120).
    pub(in crate::build) sites: Vec<SiteComp>,
    /// The reference sites to build once the document is placed: each
    /// with its template, the scope of its instance and the component it
    /// stands in (`NONE` for an iteration).
    pub(in crate::build) deferred_sites: Vec<(SiteEntry, TemplateId, ScopeId, CompIdx)>,
    /// `$ref` children awaiting a type: (component, plan, scope, has index).
    pub(in crate::build) pending: Vec<(CompIdx, RefId, ScopeId, bool)>,
    /// Collect components awaiting expansion.
    pub(in crate::build) collects: Vec<CompIdx>,
    /// Point lists awaiting their synthesized children.
    pub(in crate::build) pointlists: Vec<CompIdx>,
    pub(in crate::build) collected: HashMap<CompIdx, Vec<CompIdx>>,
    /// Each flag a collect holds an entry it gathered by, with the entry's
    /// ports it spares (`Plans::collect_flags`).
    pub(in crate::build) entry_flags: Vec<(CompIdx, SlotId, Vec<u16>)>,
    /// Whether every collect has gathered.
    pub(in crate::build) collects_done: bool,
    /// Per case component, the scope of what it holds.
    pub(in crate::build) case_scopes: HashMap<CompIdx, ScopeId>,
    /// The copies of a type with a list that wait for the collects: of an
    /// item a collect gathers, or of such a copy (`copies_gathered`).
    pub(in crate::build) waiting: Vec<Instance>,
    /// The inputs of the operator being made, kept for the next
    /// (`plan_source`).
    op_scratch: Vec<SlotId>,
    /// The lists with an entry that names an item a collect gathers
    /// (`gathered_row_givers`).
    pub(in crate::build) rows_waiting: Vec<Instance>,
    /// Whether the document has a graph, so a list's rows are drawn
    /// somewhere.
    pub(in crate::build) graphs: bool,
    /// Bare copies of a collect, given copies of what it gathers once it
    /// is expanded: (copy, collect, scope) (CORE-REQUESTS row 97).
    pub(in crate::build) collect_copies: Vec<(CompIdx, CompIdx, ScopeId)>,
    /// The indexed references a collect gathers while a slot holds 1.
    pub(in crate::build) present: Vec<(SlotId, (ScopeId, NodeId), bool)>,
    /// Each option's weight its scope decides, by what names it in every
    /// build, and the weight drawn by (`Structure::weights`).
    pub(in crate::build) weights: Vec<(SlotId, (ScopeId, NodeId), u32)>,
    /// The `$ref` children that name a math held as a number, and their
    /// copies (`RefPlan::names_a_math`).
    pub(in crate::build) math_refs: HashSet<CompIdx>,
    /// While [`Builder::present`] walks a reference: whether each entry it
    /// takes exists, and the live length of the list it takes the first of.
    pub(in crate::build) entry_watch: Option<Vec<Present>>,
    pub(in crate::build) watched_live: Option<SlotId>,
    /// The indexed `$ref` children still to be placed: after the collects,
    /// or as a collect that gathers one reaches it (`place_indexed`).
    pub(in crate::build) indexed: HashMap<CompIdx, (RefId, ScopeId)>,
    /// Those a collect placed.
    pub(in crate::build) indexed_placed: HashMap<CompIdx, (RefId, ScopeId)>,
    /// The collects whose expansion has begun, and the point lists expanded.
    pub(in crate::build) collects_begun: HashSet<CompIdx>,
    pub(in crate::build) points_expanded: HashSet<CompIdx>,
    /// Whether the collects are being expanded: an index into one, or into
    /// a point list, still to be expanded expands it.
    pub(in crate::build) gathering: bool,
    /// Each curve a collect gathers into a graph, with its original and
    /// the collect: sampled again over that graph once every prop has its
    /// source (`sampled_in_graph`, #4910).
    pub(in crate::build) sampled_copies: Vec<(CompIdx, CompIdx, CompIdx)>,
    /// Each shown copy of a point list whose points are another's
    /// (`$v` of `<list name="v" extend="$g.vertices"/>`), and that list:
    /// its children are copies of the list's once those exist.
    point_copies: Vec<(CompIdx, CompIdx, ScopeId)>,
    /// Expanded choices, and the instance each choice component owns.
    pub(in crate::build) choice_insts: Vec<ChoiceInst>,
    pub(in crate::build) comp_choice: HashMap<CompIdx, usize>,
    /// The math a point's coordinates are entries of, by the reference
    /// and scope that name it (#3444): resolved once, so a drag writes
    /// both coordinates through one value.
    pub(in crate::build) coord_maths: HashMap<(RefId, ScopeId), SlotId>,
    /// By the choose of what a cell indexes, a value of several symbolic
    /// maths (`$r[$k].m`), the choose of their expressions.
    pub(in crate::build) chosen_exprs: HashMap<SlotId, SlotId>,
    /// A component standing for whichever branch a conditional content
    /// takes, an interface name -> the branches' components it stands for.
    pub(in crate::build) stand_ins: HashMap<CompIdx, Vec<CompIdx>>,
    /// The stand-ins whose slots wait for a member that copies a list, and
    /// their members (`size_stand_in`).
    pub(in crate::build) unsized_stand_ins: HashMap<CompIdx, Vec<CompIdx>>,
    /// Each stand-in for whichever item an index from a value names, and
    /// that index.
    pub(in crate::build) index_stand_ins: Vec<(CompIdx, SlotId)>,
    /// By an `extend` that names a component by an index from a value, the
    /// stand-in for whichever it is, None where it names none.
    pub(in crate::build) extend_stand_ins: HashMap<(RefId, ScopeId), Option<CompIdx>>,
    /// The index each of these goes by.
    pub(in crate::build) stand_in_index: HashMap<CompIdx, SlotId>,
    /// Whether the stand-ins have their sources: one made since takes its
    /// own at once.
    pub(in crate::build) stand_ins_done: bool,
    /// By a reactive choice standing for the one component each case
    /// shows (CHOICES-1.5), the stand-in made for it.
    pub(in crate::build) shown_stand_ins: HashMap<CompIdx, CompIdx>,
    /// Per scope of a body shown again (a pick, a case, an iteration of an
    /// extend, ADR 0140): the element it is of and the reference to the one
    /// shown. What is drawn in it is drawn there ([`Builder::draw_site`]).
    pub(in crate::build) shown: HashMap<ScopeId, (TemplateId, ElemId, RefId)>,
    /// Which pick, from 1, each pick scope of a select is.
    pub(in crate::build) pick_ordinal: HashMap<ScopeId, u32>,
    pub(in crate::build) missing: Option<SlotId>,
    /// The slots of the operators derived props are, made where a
    /// reference is resolved, by what they hold (ADR 0127).
    pub(in crate::build) derived: HashMap<SlotId, ValueType>,
    /// The words the `StyleText` operators made where a reference to a
    /// style's text prop is resolved pick among (ADR 0126), by `list`.
    pub(in crate::build) style_texts: Vec<crate::style::describe::StyleTexts>,
    /// One slot per constant an operator or a hold reads, by the value's
    /// bits.
    pub(in crate::build) consts: HashMap<u64, SlotId>,
    /// The slots a `fixed` holds, each with a flag slot; a slot held by
    /// several flags is listed once per flag.
    pub(in crate::build) holds: Vec<(SlotId, SlotId)>,
    /// Essential math slots seeded from another slot's value when first
    /// built: (slot, source slot).
    pub(in crate::build) seeds: Vec<(SlotId, SlotId)>,
    /// A seeded box of a matrix input (ADR 0045), by slot: the entry
    /// (row, column), from 1, of the matrix its first seed holds that it
    /// takes, its second seed when the matrix has none there.
    pub(in crate::build) seed_entries: HashMap<SlotId, (u32, u32)>,
    /// The seeded slots that are a copy with state's (ADR 0056): each takes
    /// its source's value as it is, of its own type.
    pub(in crate::build) copied_seeds: HashMap<SlotId, CopiedSeed>,
    /// Each seeded slot of a copy with state (ADR 0056): its component,
    /// the slot and its source slot.
    pub(in crate::build) copy_makes: Vec<(CompIdx, SlotId, SlotId)>,
    pub(in crate::build) arena: Arena<SlotId>,
    pub(in crate::build) root: CompIdx,
    /// How many iterations each repeat is stamped with.
    pub(in crate::build) counts: &'c Counts,
    /// The scope each slot was made in.
    pub(in crate::build) slot_scope: ChunkVec<ScopeId>,
    /// Per scope, the repeat component whose iteration it is, or NONE.
    pub(in crate::build) scope_repeat: Vec<CompIdx>,
    /// Collects whose count reads the counts of the
    /// repeats they gather from.
    pub(in crate::build) follows_counts: HashSet<CompIdx>,
    /// The sections a collect gathered, each numbered at its own place,
    /// in the order numbered (#5890).
    pub(in crate::build) numbered_copies: Vec<CompIdx>,
    /// The slots of the counted values (ADR 0028), as the ports'
    /// attributes say.
    pub(in crate::build) counted_slots: Vec<SlotId>,
    /// The operators lowered from the author's math, in the order
    /// lowered.
    pub(in crate::build) author_ops: Vec<SlotId>,
    /// Whether the element whose ports are being made shares its math.
    pub(in crate::build) share_math: bool,
    /// Each expression class instantiated, by scope.
    pub(in crate::build) instantiated: HashMap<(ExprId, ScopeId), ExprId>,
    /// The cell leaves of the build's arena that read a value that is
    /// math, or a text, where a coordinate may read one
    /// (`Plans::coord_maths`).
    pub(in crate::build) math_leaves: crate::compile::ir::expr::ExprSet,
    /// Whether each slot asked holds a symbolic number, or may
    /// (`Builder::holds_symbol`).
    pub(in crate::build) known_symbols: HashMap<SlotId, bool>,
    /// Each node of the build's arena lowered, to its slot.
    pub(in crate::build) lowered: HashMap<ExprId, SlotId>,
    /// The node of the element whose expansion or resolution failed; none
    /// when the failure has no element.
    pub(in crate::build) failed_node: Option<NodeId>,
    /// The repeat iterations stamped, which count toward the size budget
    /// as components do: an iteration of an empty body makes none.
    pub(in crate::build) iterations: usize,
    /// What the document's variant picks, by the choice's scope and
    /// element (ADR 0085).
    pub(in crate::build) desired: HashMap<(ScopeId, TemplateId, ElemId), Desired>,
    /// The variant index the document's variant gives a section with a
    /// control, by its scope and element.
    pub(in crate::build) section_index: HashMap<(ScopeId, TemplateId, ElemId), u64>,
}

/// What expand made, which the stages after it (define, emit) read: the
/// components and their slots, each slot's source, the scopes, and what
/// the build reads of the compile and the session. Expand's working state
/// stays in the [`Builder`], which ends with expand.
pub(in crate::build) struct Expanded<'c> {
    pub(in crate::build) compiled: CompiledRef<'c>,
    /// The session the build reads: carried values, scopes.
    pub(in crate::build) session: &'c Session,
    /// Seed seeded cells again whatever the session carries.
    pub(in crate::build) reseed: bool,
    /// The document's engine, lent for the build, which may add to it.
    pub(in crate::build) engine: &'c mut Engine,
    /// Templates of `Instantiate` instructions, cell leaves holding slots
    /// until emit rebinds them to cells and imports them.
    pub(in crate::build) sym_templates: Vec<Tree<SlotId>>,
    /// Slots defining a cell that is not a number, with its type.
    pub(in crate::build) typed_slots: Vec<(SlotId, ValueType)>,
    /// Each component showing one entry of a list, by an index a cell
    /// gives: the list, what is added to the index, and the cell's slot
    /// (`ComponentTable::entry_by_cell`).
    pub(in crate::build) entry_slots: Vec<(CompIdx, CompIdx, i64, SlotId)>,
    /// Each component showing whichever of several an index names: what is
    /// added to the index, its slots (with `true`, subtracted), and what it
    /// names (`ComponentTable::settings_by_cell`).
    #[allow(clippy::type_complexity)]
    pub(in crate::build) settings_slots:
        Vec<(CompIdx, i64, Vec<(SlotId, bool)>, Vec<Option<CompIdx>>)>,
    /// The same of each stand-in an `extend` is made from
    /// (`ComponentTable::chosen`).
    #[allow(clippy::type_complexity)]
    pub(in crate::build) chosen_slots:
        Vec<(CompIdx, i64, Vec<(SlotId, bool)>, Vec<Option<CompIdx>>)>,
    /// Each link a component waits on through a list entry an index from
    /// cells names (`triggerWhenObjectsClicked="$l[$i]"`, #5801): the
    /// component, its attribute, what is added to the index, its slots
    /// (with `true`, subtracted), and the entries it names
    /// (`ComponentTable::chosen_links`).
    #[allow(clippy::type_complexity)]
    pub(in crate::build) link_chosen_slots:
        Vec<(CompIdx, u16, i64, Vec<(SlotId, bool)>, Vec<Option<CompIdx>>)>,
    /// The slots of given numbers written as exact ones, `1/2`, each with
    /// the text its math is read from (ADR 0141).
    pub(in crate::build) exact_texts: Vec<(SlotId, StrId)>,
    /// The value slots of written `<number>`s, where a coordinate is
    /// written as an exact number (`SymState::decimal`).
    pub(in crate::build) decimal_slots: Vec<SlotId>,
    /// The slots a math as written stops at, simplified (ADR 0141).
    pub(in crate::build) simplified_slots: Vec<SlotId>,
    pub(in crate::build) components: ComponentTable,
    pub(in crate::build) slot_base: Vec<SlotId>,
    /// Per component, its elided ports, a bit each (ADR 0123): port `pi`
    /// is its slot at `pi` less the elided ports before it.
    pub(in crate::build) elided_ports: Vec<u64>,
    /// The one slot every elided port reads; its cell is the dead cell.
    pub(in crate::build) elided: Option<SlotId>,
    /// Per component, how many of its slots are public props when that is
    /// not its type table's count. NONE: the table's.
    pub(in crate::build) n_public: Vec<u32>,
    pub(in crate::build) sources: ChunkVec<BuiltSource>,
    /// Owning component of each slot (its port: [`Slots::port_of`]).
    pub(in crate::build) slot_comp: ChunkVec<CompIdx>,
    pub(in crate::build) op_inputs: Vec<SlotId>,
    /// Carried over from the previous build and extended.
    pub(in crate::build) scopes: ScopeTable,
    /// Per component: index into `instances`, or NONE for synthesized ones.
    pub(in crate::build) comp_instance: Vec<InstanceId>,
    pub(in crate::build) instances: Vec<Instance>,
    pub(in crate::build) repeats: Vec<Repeat>,
    /// The cases a collect gathers through (#3848).
    pub(in crate::build) gates: Vec<Gate>,
    /// The stand-ins, each with the components it chooses among.
    pub(in crate::build) stand_ins: HashMap<CompIdx, Vec<CompIdx>>,
    /// The lists of a live length a collect gathers from.
    pub(in crate::build) lengths: Vec<Length>,
    /// The indexed references a collect gathers while a slot holds 1:
    /// that slot, what names each in every build, and whether it was.
    pub(in crate::build) present: Vec<(SlotId, (ScopeId, NodeId), bool)>,
    /// Each option's weight its scope decides, by what names it in every
    /// build, and the weight drawn by (`Structure::weights`).
    pub(in crate::build) weights: Vec<(SlotId, (ScopeId, NodeId), u32)>,
    pub(in crate::build) sites: Vec<SiteComp>,
    pub(in crate::build) missing: Option<SlotId>,
    /// A slot on a loop of slots that are each the next, or of constants
    /// computed from each other, by its label: each is missing.
    pub(in crate::build) cycle: Option<String>,
    /// One slot per constant an operator or a hold reads, by the value's
    /// bits.
    pub(in crate::build) consts: HashMap<u64, SlotId>,
    /// The slots a `fixed` holds, each with a flag slot.
    pub(in crate::build) holds: Vec<(SlotId, SlotId)>,
    /// The words `StyleText` operators pick among (ADR 0126).
    pub(in crate::build) style_texts: Vec<crate::style::describe::StyleTexts>,
    /// Essential math slots seeded from another slot's value when first
    /// built: (slot, source slot).
    pub(in crate::build) seeds: Vec<(SlotId, SlotId)>,
    /// A seeded box of a matrix input (ADR 0045), by slot: the entry
    /// (row, column), from 1, of the matrix its first seed holds that it
    /// takes, its second seed when the matrix has none there.
    pub(in crate::build) seed_entries: HashMap<SlotId, (u32, u32)>,
    /// The seeded slots that are a copy with state's (ADR 0056): each takes
    /// its source's value as it is, of its own type.
    pub(in crate::build) copied_seeds: HashMap<SlotId, CopiedSeed>,
    /// Each seeded slot of a copy with state (ADR 0056): its component,
    /// the slot and its source slot.
    pub(in crate::build) copy_makes: Vec<(CompIdx, SlotId, SlotId)>,
    pub(in crate::build) root: CompIdx,
    /// The scope each slot was made in.
    pub(in crate::build) slot_scope: ChunkVec<ScopeId>,
    /// The slots of the counted values (ADR 0028).
    pub(in crate::build) counted_slots: Vec<SlotId>,
    /// The operators lowered from the author's math, in the order
    /// lowered.
    pub(in crate::build) author_ops: Vec<SlotId>,
}

/// The slots as expand laid them out, read: each slot's component, each
/// component's slots and public props, each instance's template element.
/// What labels a slot and finds its template slot, for expand (from the
/// [`Builder`]) and the stages after it (from the [`Expanded`]).
#[derive(Clone, Copy)]
pub(in crate::build) struct Slots<'s> {
    compiled: CompiledRef<'s>,
    components: &'s ComponentTable,
    slot_base: &'s [SlotId],
    elided_ports: &'s [u64],
    elided: Option<SlotId>,
    n_public: &'s [u32],
    slot_comp: &'s ChunkVec<CompIdx>,
    comp_instance: &'s [InstanceId],
    instances: &'s [Instance],
}

/// Expand, the stage: expand and resolve run as one, a failure naming the
/// element to box, and what they made handed on.
impl<'c> Builder<'c> {
    /// Expand and resolve, and hand on what they made. The failure names
    /// the element to box.
    pub(in crate::build) fn stage(mut self) -> std::result::Result<Expanded<'c>, Failure> {
        let staged = (|| {
            crate::trace::span("expand").run(|| self.expand_all())?;
            crate::trace::span("resolve").run(|| self.resolve_all())?;
            self.keep_coordinates_simplified();
            self.keep_numbers_decimal();
            Ok(())
        })();
        staged.map_err(|error| Failure {
            error,
            node: self.failed_node,
        })?;
        Ok(self.finish())
    }

    /// A point's coordinate that is an entry of a math (`<point>$m</point>`)
    /// is that math simplified, where the entry is as written
    /// ([`SymKind::EntryNumber`]): a copy of it, where the math as written
    /// stops.
    fn keep_coordinates_simplified(&mut self) {
        let entry = |s: &BuiltSource| match s {
            BuiltSource::Op(op, ..) => {
                matches!(**op, PlannedOp::Spec(OpSpec::Sym(SymKind::EntryNumber)))
            }
            _ => false,
        };
        if !self.sources.iter().any(entry) {
            return;
        }
        for c in CompIdx::below(self.components.component_type.len()) {
            if !self.components.component_type[c.index()].is_graphical() {
                continue;
            }
            for pi in 0..self.slots().n_public(c) {
                let s = self.slot(c, pi);
                let BuiltSource::Alias(of) = self.sources[s.index()] else {
                    continue;
                };
                let mut root = of;
                while let BuiltSource::Alias(next) = self.sources[root.index()] {
                    root = next;
                }
                if entry(&self.sources[root.index()]) {
                    self.sources[s.index()] = self.op_source(OpSpec::Copy, &[of]);
                    self.simplified_slots.push(s);
                }
            }
        }
    }

    /// Where a coordinate is written as an exact number (`1/2`, ADR 0141),
    /// give each written `<number>` a value cell of its own, a copy of what
    /// it aliases, for the exact number to stop at: `<number>$P.x</number>`
    /// is 0.5, and so is a math that reads it, as on the current core.
    /// So where a coordinate is read from a math, which may hold one.
    fn keep_numbers_decimal(&mut self) {
        let of_math = |s: &BuiltSource| match s {
            BuiltSource::Op(op, ..) => matches!(
                **op,
                PlannedOp::Spec(
                    OpSpec::Sym(SymKind::Coordinate | SymKind::EntryNumber) | OpSpec::NumberOrMath
                )
            ),
            _ => false,
        };
        // One may be entered where a math input is bound to a number.
        let entered = |s: &BuiltSource| match s {
            BuiltSource::Op(op, ..) => matches!(
                **op,
                PlannedOp::Spec(OpSpec::Sym(
                    SymKind::NumberAsMath {
                        writes: true,
                        symbolic: true
                    } | SymKind::NumberAsWritten { symbolic: true }
                ))
            ),
            _ => false,
        };
        // The same in every build, whatever this one gathers.
        let written = !self.exact_texts.is_empty()
            || self.compiled.plans.makes_maths_of_numbers()
            || self.sources.iter().any(entered);
        if !written && !self.sources.iter().any(of_math) {
            return;
        }
        for c in CompIdx::below(self.components.component_type.len()) {
            let ty = self.components.component_type[c.index()];
            if ty.def().flags.center_in_numbers {
                for name in ["centerX", "centerY"] {
                    let pi = ty.prop_index(name).expect("a center");
                    self.keep_decimal(self.slot(c, pi), written, of_math);
                }
                continue;
            }
            let Some(crate::components::TextKind::Number(pi)) = ty.text_kind() else {
                continue;
            };
            if self.components.dast_node[c.index()] == NodeId::NONE {
                continue;
            }
            let s = self.slot(c, pi);
            let whole = self.components.referent(c).is_some();
            if whole && matches!(self.sources[s.index()], BuiltSource::Alias(_)) {
                continue;
            }
            self.keep_decimal(s, written, of_math);
        }
    }

    /// Have an exact number stop at slot `s`: a copy of what it aliases,
    /// where that may be exact (one is `written` somewhere, or `of_math`).
    fn keep_decimal(&mut self, s: SlotId, written: bool, of_math: impl Fn(&BuiltSource) -> bool) {
        if let BuiltSource::Alias(of) = self.sources[s.index()] {
            let mut root = of;
            while let BuiltSource::Alias(next) = self.sources[root.index()] {
                root = next;
            }
            if !written && !of_math(&self.sources[root.index()]) {
                return;
            }
            self.sources[s.index()] = self.op_source(OpSpec::Copy, &[of]);
        }
        self.decimal_slots.push(s);
    }

    /// What expand made, for the stages after it; its working state is
    /// dropped.
    fn finish(self) -> Expanded<'c> {
        let Builder {
            compiled,
            session,
            reseed,
            engine,
            sym_templates,
            typed_slots,
            entry_slots,
            settings_slots,
            chosen_slots,
            link_chosen_slots,
            exact_texts,
            decimal_slots,
            simplified_slots,
            components,
            slot_base,
            elided_ports,
            elided,
            n_public,
            sources,
            slot_comp,
            op_inputs,
            scopes,
            comp_instance,
            instances,
            repeats,
            gates,
            stand_ins,
            lengths,
            present,
            weights,
            sites,
            missing,
            consts,
            holds,
            seeds,
            seed_entries,
            copied_seeds,
            copy_makes,
            root,
            slot_scope,
            counted_slots,
            author_ops,
            style_texts,
            ..
        } = self;
        Expanded {
            compiled,
            session,
            reseed,
            engine,
            sym_templates,
            typed_slots,
            entry_slots,
            settings_slots,
            chosen_slots,
            link_chosen_slots,
            exact_texts,
            decimal_slots,
            simplified_slots,
            components,
            slot_base,
            elided_ports,
            elided,
            n_public,
            sources,
            slot_comp,
            op_inputs,
            scopes,
            comp_instance,
            instances,
            repeats,
            gates,
            stand_ins,
            lengths,
            present,
            weights,
            sites,
            missing,
            cycle: None,
            consts,
            holds,
            style_texts,
            seeds,
            seed_entries,
            copied_seeds,
            copy_makes,
            root,
            slot_scope,
            counted_slots,
            author_ops,
        }
    }

    /// The slots as laid out so far, read.
    pub(in crate::build) fn slots(&self) -> Slots<'_> {
        Slots {
            compiled: self.compiled,
            components: &self.components,
            slot_base: &self.slot_base,
            elided_ports: &self.elided_ports,
            elided: self.elided,
            n_public: &self.n_public,
            slot_comp: &self.slot_comp,
            comp_instance: &self.comp_instance,
            instances: &self.instances,
        }
    }
}

/// What expand made, read by the stages after it.
impl Expanded<'_> {
    /// The slots as expand laid them out, read.
    pub(in crate::build) fn slots(&self) -> Slots<'_> {
        Slots {
            compiled: self.compiled,
            components: &self.components,
            slot_base: &self.slot_base,
            elided_ports: &self.elided_ports,
            elided: self.elided,
            n_public: &self.n_public,
            slot_comp: &self.slot_comp,
            comp_instance: &self.comp_instance,
            instances: &self.instances,
        }
    }
}

/// The slots as expand laid them out: what a slot is called, and the template
/// slot of an element's, which a port's attributes and saved state are keyed by.
impl Slots<'_> {
    /// The port of echo row `op` that `comp` holds
    /// ([`Plans::echo_port`](crate::compile::ir::compiled::Plans::echo_port)).
    pub(in crate::build) fn echo_port(&self, comp: CompIdx, op: u8) -> Option<usize> {
        let plans = self.compiled.plans;
        match self.components.dast_node[comp.index()] {
            NodeId::NONE => {
                let i = *self.comp_instance.get(comp.index())?;
                if i.is_none() {
                    return None;
                }
                let inst = self.instances[i.index()];
                plans.echo_port(inst.template, inst.elem, op)
            }
            node => plans.echoes.get(&(node, op)).map(|p| p.index()),
        }
    }

    /// The style values `comp` gives by a reference, each with its slot; of
    /// one that has the ports its plan gives it.
    pub(in crate::build) fn overrides(&self, comp: CompIdx) -> impl Iterator<Item = (u8, SlotId)> {
        let plans = self.compiled.plans;
        let of = match self.components.dast_node[comp.index()] {
            NodeId::NONE => (self.comp_instance.get(comp.index()))
                .filter(|i| !i.is_none())
                .map_or(&[][..], |i| {
                    let inst = self.instances[i.index()];
                    plans.overrides_of(inst.template, inst.elem)
                }),
            node => (plans.style_overrides.get(&node)).map_or(&[][..], Vec::as_slice),
        };
        of.iter()
            .filter_map(move |&(k, port)| Some((k, self.hidden_slot(comp, port.index())?)))
    }

    /// The slot of port `pi` of `comp`: the build's elided slot for an
    /// elided port, else its slot at `pi` less the elided ports before it
    /// (ADR 0123).
    #[inline]
    pub(in crate::build) fn slot(&self, comp: CompIdx, pi: usize) -> SlotId {
        let base = self.slot_base[comp.index()];
        let mask = self.elided_ports[comp.index()];
        if mask == 0 {
            return base.offset(pi);
        }
        if pi < 64 && mask >> pi & 1 == 1 {
            return self.elided.expect("an elided port has the elided slot");
        }
        let before = if pi >= 64 {
            mask.count_ones()
        } else {
            (mask & ((1 << pi) - 1)).count_ones()
        };
        base.offset(pi - before as usize)
    }

    /// The slot of port `pi` of `comp`, a hidden one planned for what its
    /// DoenetML writes: none of a clone that has its original's ports alone,
    /// and no other component's.
    pub(in crate::build) fn hidden_slot(&self, comp: CompIdx, pi: usize) -> Option<SlotId> {
        let s = self.slot(comp, pi);
        let own = s.index() < self.slot_comp.len() && self.slot_comp[s.index()] == comp;
        (own || Some(s) == self.elided).then_some(s)
    }

    /// The port of `comp` that slot `slot`, one of `comp`'s own, holds:
    /// the inverse of [`slot`](Self::slot).
    #[inline]
    pub(in crate::build) fn port_of(&self, comp: CompIdx, slot: SlotId) -> usize {
        let r = slot.index() - self.slot_base[comp.index()].index();
        let mask = self.elided_ports[comp.index()];
        if mask == 0 {
            return r;
        }
        // The `r`th port with a slot: the `r`th zero bit of the mask, else
        // past the 64 the mask covers.
        let mut kept = !mask;
        let n_kept = kept.count_ones() as usize;
        if r >= n_kept {
            return 64 + (r - n_kept);
        }
        for _ in 0..r {
            kept &= kept - 1;
        }
        kept.trailing_zeros() as usize
    }

    /// How many public props component `comp` has: its type table's, then
    /// two per point of its list.
    #[inline]
    pub(in crate::build) fn n_public(&self, comp: CompIdx) -> usize {
        match self.n_public[comp.index()] {
            NONE => self.components.component_type[comp.index()]
                .prop_defs()
                .len(),
            n => n as usize,
        }
    }

    /// How component `comp` is named in a diagnostic: its name, else its tag
    /// and index.
    pub(in crate::build) fn comp_label(&self, comp: CompIdx) -> String {
        let name = self.components.name[comp.index()];
        if name != StrId::NONE {
            self.compiled.dast.strings.get(name).trim().to_string()
        } else {
            format!(
                "<{}>#{}",
                self.components.component_type[comp.index()].tag(),
                comp
            )
        }
    }

    /// How slot `slot` is named in a diagnostic: its component's label and
    /// its prop.
    pub(in crate::build) fn slot_label(&self, slot: SlotId) -> String {
        let comp = self.slot_comp[slot.index()];
        if comp == CompIdx::NONE {
            return format!("(anonymous slot {slot})");
        }
        let pi = self.port_of(comp, slot);
        match self
            .components
            .shape(comp)
            .prop_name(self.n_public(comp), pi)
        {
            Some(name) => format!("{}.{name}", self.comp_label(comp)),
            None => format!("{}.(hidden slot {pi})", self.comp_label(comp)),
        }
    }

    /// A component slot's template and template slot (the element's slot
    /// offset plus the prop's position), what a port's attributes are
    /// indexed by; None
    /// for a slot of no element, or past the slots its element reserves.
    pub(in crate::build) fn template_slot(
        &self,
        slot: SlotId,
    ) -> Option<(TemplateId, TemplateSlot)> {
        let comp = self.slot_comp[slot.index()];
        if comp == CompIdx::NONE {
            return None;
        }
        let i = self.comp_instance[comp.index()];
        if i.is_none() {
            return None;
        }
        let inst = self.instances[i.index()];
        let tpl = &self.compiled.plans.templates[inst.template.index()];
        let (el, plan) = (tpl.row(inst.elem), tpl.plan(inst.elem));
        let pi = self.port_of(comp, slot) as u32;
        if pi as usize >= plan.props.len().max(el.component_type.prop_defs().len()) {
            return None;
        }
        let sealed = self.compiled.plans.templates[inst.template.index()]
            .sealed
            .elems[inst.elem.index()];
        Some((inst.template, sealed.slot_off.offset(pi as usize)))
    }

    /// What the check found of slot `slot`'s port: nothing for a slot with
    /// no template slot.
    pub(in crate::build) fn port_attrs(&self, slot: SlotId) -> PortAttrs {
        self.template_slot(slot)
            .map(|(t, ts)| self.compiled.plans.port_attrs(t, ts))
            .unwrap_or_default()
    }

    /// An essential slot's key: its scope, its template slot (the element's
    /// slot offset plus the port's position), and its element's key and
    /// port.
    #[inline]
    pub(in crate::build) fn essential_key(
        &self,
        slot: SlotId,
    ) -> (ScopeId, TemplateSlot, (ElemKey, u32)) {
        let comp = self.slot_comp[slot.index()];
        let inst = self.instances[self.comp_instance[comp.index()].index()];
        let pi = self.port_of(comp, slot) as u32;
        let sealed = self.compiled.plans.templates[inst.template.index()]
            .sealed
            .elems[inst.elem.index()];
        (
            inst.scope,
            sealed.slot_off.offset(pi as usize),
            (sealed.key, pi),
        )
    }
}

/// Expand: templates stamped into components per scope, slots allocated, `$ref`
/// children placed, and every prop's [`Source`] turned into a [`BuiltSource`].
impl<'c> Builder<'c> {
    pub(in crate::build) fn new(
        c: CompiledRef<'c>,
        session: &'c Session,
        reseed: bool,
        math: &'c mut MathStore,
        counts: &'c Counts,
    ) -> Self {
        let MathStore { engine, constants } = math;
        // Size the columns by what every template stamped once makes (all
        // of a document without repeats), or by the previous build with an
        // eighth to spare when there was one. In wasm, capacity reserved and
        // never used still raises the high-water mark.
        let (last_comps, last_slots) = session.last_build;
        let elems: usize = c.plans.templates.iter().map(|t| t.elems.len()).sum();
        let n_slots: usize = c
            .plans
            .templates
            .iter()
            .map(|t| t.sealed.n_slots as usize)
            .sum();
        let guess = elems.max(last_comps);
        let guess = guess + guess / 8;
        let slots = n_slots.max(last_slots);
        let slots = slots + slots / 8;
        Builder {
            compiled: c,
            session,
            reseed,
            engine,
            math_constants: constants,
            sym_templates: Vec::new(),
            typed_slots: Vec::new(),
            entry_slots: Vec::new(),
            settings_slots: Vec::new(),
            chosen_slots: Vec::new(),
            link_chosen_slots: Vec::new(),
            exact_texts: Vec::new(),
            decimal_slots: Vec::new(),
            simplified_slots: Vec::new(),
            components: ComponentTable {
                component_type: Vec::with_capacity(guess),
                name: Vec::with_capacity(guess),
                parent: Vec::with_capacity(guess),
                prop_base: Vec::new(),
                prop_cells: Vec::new(),
                child_start: Vec::with_capacity(guess),
                child_count: Vec::with_capacity(guess),
                child_list: Vec::with_capacity(guess),
                dast_node: Vec::with_capacity(guess),
                scope: Vec::with_capacity(guess),
                referent: Vec::with_capacity(guess),
                links: Vec::new(),
                own_entries: Default::default(),
                settings_from: Default::default(),
                made_as_another: Default::default(),
                of_property: Default::default(),
                shared_places: Default::default(),
                holds_input: Default::default(),
                unscored: Default::default(),
                hidden_with: Default::default(),
                hidden_around: Default::default(),
                pieces: Default::default(),
                operands: Default::default(),
                operand_around: Default::default(),
                entry_of: Default::default(),
                prop_of: Default::default(),
                row_of_entry: Default::default(),
                entry_by_cell: Default::default(),
                settings_by_cell: Default::default(),
                chosen: Default::default(),
                chosen_links: Vec::new(),
                shown_as_value: Default::default(),
                ref_node: Default::default(),
                echo_cells: Default::default(),
                style_cells: Default::default(),
                scope_style_cells: Default::default(),
                placed_styles: Vec::new(),
                response_digits: Default::default(),
            },
            slot_base: Vec::with_capacity(guess),
            elided_ports: Vec::with_capacity(guess),
            elided: None,
            n_public: Vec::with_capacity(guess),
            sources: ChunkVec::with_chunks_for(slots),
            slot_comp: ChunkVec::with_chunks_for(slots),
            op_inputs: Vec::new(),
            scopes: session.scopes.clone(),
            scope_comps: Vec::new(),
            comp_instance: Vec::with_capacity(guess),
            instances: Vec::with_capacity(guess),
            comp_repeat: Vec::with_capacity(guess),
            repeats: Vec::new(),
            gates: Vec::new(),
            lengths: Vec::new(),
            present: Vec::new(),
            weights: Vec::new(),
            math_refs: Default::default(),
            entry_watch: None,
            watched_live: None,
            indexed: HashMap::default(),
            indexed_placed: HashMap::default(),
            collects_begun: Default::default(),
            points_expanded: Default::default(),
            gathering: false,
            case_scopes: HashMap::default(),
            sites: Vec::new(),
            deferred_sites: Vec::new(),
            pending: Vec::new(),
            collects: Vec::new(),
            pointlists: Vec::new(),
            collected: HashMap::default(),
            entry_flags: Vec::new(),
            collects_done: false,
            waiting: Vec::new(),
            rows_waiting: Vec::new(),
            graphs: c.plans.hold_a_graph(),
            op_scratch: Vec::new(),
            collect_copies: Vec::new(),
            sampled_copies: Vec::new(),
            point_copies: Vec::new(),
            choice_insts: Vec::new(),
            comp_choice: HashMap::default(),
            coord_maths: HashMap::default(),
            chosen_exprs: HashMap::default(),
            stand_ins: HashMap::default(),
            unsized_stand_ins: HashMap::default(),
            index_stand_ins: Vec::new(),
            extend_stand_ins: HashMap::default(),
            stand_in_index: HashMap::default(),
            stand_ins_done: false,
            shown_stand_ins: HashMap::default(),
            shown: HashMap::default(),
            pick_ordinal: HashMap::default(),
            missing: None,
            derived: HashMap::default(),
            style_texts: Vec::new(),
            consts: HashMap::default(),
            holds: Vec::new(),
            seeds: Vec::new(),
            seed_entries: HashMap::default(),
            copied_seeds: HashMap::default(),
            copy_makes: Vec::new(),
            arena: Arena::default(),
            root: CompIdx::new(0),
            counts,
            slot_scope: ChunkVec::with_chunks_for(slots),
            scope_repeat: Vec::new(),
            follows_counts: HashSet::default(),
            numbered_copies: Vec::new(),
            counted_slots: Vec::new(),
            author_ops: Vec::new(),
            share_math: false,
            instantiated: HashMap::default(),
            math_leaves: Default::default(),
            known_symbols: HashMap::default(),
            lowered: HashMap::default(),
            failed_node: None,
            iterations: 0,
            desired: HashMap::default(),
            section_index: HashMap::default(),
        }
    }

    // ---- components and slots ------------------------------------------------

    /// `n_slots` is the public prop count plus any hidden slots the
    /// element's plan added.
    pub(in crate::build) fn new_component(
        &mut self,
        component_type: ComponentType,
        name: StrId,
        parent: CompIdx,
        node: NodeId,
        scope: ScopeId,
        n_slots: usize,
    ) -> CompIdx {
        let idx = CompIdx::from_index(self.components.len());
        self.components.component_type.push(component_type);
        self.components.name.push(name);
        self.components.parent.push(parent);
        self.components.child_start.push(0);
        self.components.child_count.push(0);
        self.components.dast_node.push(node);
        self.components.scope.push(scope);
        self.components.referent.push(CompIdx::NONE);
        self.comp_instance.push(InstanceId::NONE);
        self.comp_repeat.push(RepeatIdx::NONE);
        self.slot_base.push(SlotId::NONE);
        self.elided_ports.push(0);
        self.n_public.push(NONE);
        self.allocate_slots(idx, n_slots);
        idx
    }

    /// The slots of prop `sel` of `comp` (resolved on its type), or None
    /// when they are not slots (a derived prop). A point of the
    /// list past the element's length is the missing value, as an index
    /// past a repeat's count is.
    /// The plan of point or vector `comp` that counts its coordinates: its
    /// own, or for a copy of one (a collect's item, #4850) the plan of the
    /// one it copies. As the template graph finds it
    /// (`Stamp::coords_plan_props`).
    pub(in crate::build) fn coords_plan_props(
        &self,
        comp: CompIdx,
    ) -> Option<&[crate::compile::api::Source]> {
        let ty = self.components.component_type[comp.index()];
        let mut c = comp;
        for _ in 0..crate::limits::MAX_POINT_DIMS * 8 {
            if let Some(props) = crate::aggregate::AggregateTree::plan_props(self, c) {
                return Some(props);
            }
            match self.components.referent[c.index()] {
                r if r != CompIdx::NONE && self.components.component_type[r.index()] == ty => c = r,
                _ => return None,
            }
        }
        None
    }

    pub(in crate::build) fn sel_slots(
        &mut self,
        comp: CompIdx,
        sel: PropSel,
    ) -> Option<Vec<SlotId>> {
        let at = match sel {
            PropSel::Parts { .. } => {
                let ty = self.components.component_type[comp.index()];
                let used = ty.parts_used(sel, self.coords_plan_props(comp));
                return Some(
                    sel.parts()[..used]
                        .iter()
                        .map(|&i| self.slot(comp, i as usize))
                        .collect(),
                );
            }
            // A table's points whole (a segment's `endpoints`), each one's
            // coordinates in turn.
            PropSel::TableList => {
                let ty = self.components.component_type[comp.index()];
                return Some(
                    (ty.table_point_positions().iter().flatten())
                        .map(|&i| self.slot(comp, i as usize))
                        .collect(),
                );
            }
            // Made where the reference is resolved (ADR 0127).
            PropSel::Derived { .. } => return None,
            PropSel::At(at) => at,
        };
        let n = self.slots().n_public(comp);
        let shape = self.components.shape(comp);
        let coord = |b: &mut Self, k: usize, j: usize| match shape.list_slot(n, k, j) {
            Some(i) => b.slot(comp, i),
            None => b.missing_slot(),
        };
        let w = shape.width();
        Some(match at {
            PropAt::Position(i) => vec![self.slot(comp, i)],
            PropAt::Item(k) => (0..w).map(|j| coord(self, k, j)).collect(),
            PropAt::Coord(k, j) => vec![coord(self, k, j)],
            PropAt::List => (1..=shape.list_len(n))
                .flat_map(|k| (0..w).map(move |j| (k, j)))
                .map(|(k, j)| coord(self, k, j))
                .collect(),
            PropAt::Sequence(s) => shape
                .sequence_slots(n, s)
                .map(|i| self.slot(comp, i))
                .collect(),
        })
    }

    pub(in crate::build) fn allocate_slots(&mut self, comp: CompIdx, n: usize) {
        self.slot_base[comp.index()] = SlotId::from_index(self.sources.len());
        self.sources.extend_repeat(BuiltSource::Unset, n);
        self.slot_comp.extend_repeat(comp, n);
        self.slot_scope
            .extend_repeat(self.components.scope[comp.index()], n);
    }

    /// Slots for a `$ref` child shown as a value of `ty`: every prop of
    /// its table, each the missing value until its value prop is set (an
    /// anchor, which nothing gives it).
    fn allocate_value_slots(&mut self, comp: CompIdx, ty: ComponentType) {
        let n = ty.prop_defs().len();
        self.allocate_slots(comp, n);
        let missing = self.missing_slot();
        for pi in 0..n {
            let s = self.slot(comp, pi);
            self.set_source(s, BuiltSource::Alias(missing));
        }
    }

    /// Define every slot of made point `comp` (a point list's, a reference
    /// child's of two cells): its coordinates, its default prop, alias
    /// `coords`; the props no element gives are
    /// [`MADE_POINT`](crate::components::MADE_POINT)'s constants; its
    /// presentation settings written as a text none (ADR 0089); and every
    /// other prop of its table the missing value, so a prop a point gains
    /// is defined here too.
    fn made_point(&mut self, comp: CompIdx, coords: &[SlotId]) {
        let ty = Role::ListPoint.ty();
        let missing = self.missing_slot();
        for pi in 0..ty.prop_defs().len() {
            let s = self.slot(comp, pi);
            self.set_source(s, BuiltSource::Alias(missing));
        }
        let parts = ty.default_sel().expect("a point's coordinates");
        for (&pi, &coord) in parts.parts().iter().zip(coords) {
            let s = self.slot(comp, usize::from(pi));
            self.set_source(s, BuiltSource::Alias(coord));
        }
        for (name, v) in crate::components::MADE_POINT {
            if let Some(i) = ty.prop_index(name) {
                let s = self.slot(comp, i);
                // As many coordinates as it is given (#2989).
                let v = match name {
                    "numDimensions" => coords.len() as f64,
                    _ => v,
                };
                self.set_source(s, BuiltSource::Const(v));
            }
        }
        for i in ty.setting_props() {
            let s = self.slot(comp, i);
            self.set_source(s, BuiltSource::Const(crate::program::MISSING));
        }
    }

    /// Gives made point `pt`, of coordinates `x` and `y` that a component
    /// of type `of` gives, no coordinates while both are missing, so it is
    /// the blank (VALUES-1.3), as a point made of it is
    /// (`Reader::may_have_no_coords`). A shape's point always has two, and
    /// so has one of a coordinate written; but not one of a shape an index
    /// a value decides picks (`$r[$n].l.points[1]`, `chosen`), which names
    /// nothing while the index names none (LISTS-1.2, #4592).
    fn count_coords(
        &mut self,
        pt: CompIdx,
        [x, y]: [SlotId; 2],
        of: ComponentType,
        chosen: bool,
        scope: ScopeId,
    ) {
        let written = |s: SlotId| match self.sources[s.index()] {
            BuiltSource::Const(v) | BuiltSource::Given(v) => !crate::program::is_missing(v),
            _ => false,
        };
        if (of.gives_its_own_points() && !chosen) || written(x) || written(y) {
            return;
        }
        let Some(n) = Role::ListPoint.ty().prop_index("numDimensions") else {
            return;
        };
        let either = self.op_slot(OpSpec::BlankTo, &[x, y], scope);
        let two = self.const_slot(2.0);
        let count = self.op_slot(OpSpec::BlankWith, &[either, two], scope);
        let s = self.slot(pt, n);
        self.set_source(s, BuiltSource::Alias(count));
    }

    /// The slot of port `prop_index` of `comp`: the one place a port
    /// becomes a slot ([`Slots::slot`]).
    #[inline]
    pub(in crate::build) fn slot(&self, comp: CompIdx, prop_index: usize) -> SlotId {
        self.slots().slot(comp, prop_index)
    }

    /// Set slot `s`'s source. The elided slot keeps its own: what a port
    /// no build gives a slot would be wired to is never computed.
    #[inline]
    pub(in crate::build) fn set_source(&mut self, s: SlotId, source: BuiltSource) {
        if Some(s) != self.elided {
            self.sources[s.index()] = source;
        }
    }

    pub(in crate::build) fn set_children(&mut self, comp: CompIdx, kids: &[ChildEntry]) {
        self.components.child_start[comp.index()] = self.components.child_list.len() as u32;
        self.components.child_count[comp.index()] = kids.len() as u32;
        self.components.child_list.extend_from_slice(kids);
    }

    /// A slot that belongs to no component, made for an element in `scope`:
    /// a lowered math subexpression, a shared constant, the missing-referent
    /// cell.
    pub(in crate::build) fn anon_slot(&mut self, source: BuiltSource, scope: ScopeId) -> SlotId {
        let s = SlotId::from_index(self.sources.len());
        self.sources.push(source);
        self.slot_comp.push(CompIdx::NONE);
        self.slot_scope.push(scope);
        s
    }

    /// The one slot holding the constant `v` that operators and holds
    /// read. Never alias a prop to it: every slot aliased to it would be
    /// one cell.
    pub(in crate::build) fn const_slot(&mut self, v: f64) -> SlotId {
        if let Some(&s) = self.consts.get(&v.to_bits()) {
            return s;
        }
        let s = self.anon_slot(BuiltSource::Const(v), ScopeId::DOCUMENT);
        self.consts.insert(v.to_bits(), s);
        s
    }

    /// Whether slot `s` holds a counted value: one the build counts from the
    /// structure it stamped, so it follows the counts, as its port's
    /// attributes say (the template graph found it). A counted slot is kept
    /// in `counted_slots`, which the prefill rule and a seed read.
    pub(in crate::build) fn is_counted(&mut self, s: SlotId) -> bool {
        let counted = self.slots().port_attrs(s).has(PortAttrs::COUNTED);
        if counted {
            self.counted_slots.push(s);
        }
        counted
    }

    /// Slot `s`'s source when this build counted `v` for it: a constant,
    /// or for a counted value a derived cell holding `v`.
    pub(in crate::build) fn counted(&mut self, s: SlotId, v: f64) -> BuiltSource {
        if self.is_counted(s) {
            let k = self.const_slot(v);
            self.op_source(OpSpec::Copy, &[k])
        } else {
            BuiltSource::Const(v)
        }
    }

    pub(in crate::build) fn missing_slot(&mut self) -> SlotId {
        if let Some(s) = self.missing {
            return s;
        }
        let s = self.anon_slot(
            BuiltSource::Const(crate::program::MISSING),
            ScopeId::DOCUMENT,
        );
        self.missing = Some(s);
        s
    }

    // ---- scopes --------------------------------------------------------------

    /// The stable id of iteration `k` of repeat element `node` under
    /// `parent`, created on first use.
    pub(in crate::build) fn scope_for(&mut self, parent: ScopeId, node: NodeId, k: u32) -> ScopeId {
        self.scopes.get_or_insert(parent, node, k)
    }

    /// Counts one more iteration of repeat `repeat`, of `n`: an error
    /// when the build has grown past the size budget
    /// ([`MAX_COMPONENTS`](crate::limits::MAX_COMPONENTS) components and
    /// iterations, [`MAX_CELLS`](crate::limits::MAX_CELLS) slots), before
    /// it allocates more. A count the compile could not bound (one a
    /// student changes) is checked here, at the count asked for.
    fn within_budget(&mut self, repeat: CompIdx, n: u32) -> Result<()> {
        use crate::limits::{MAX_CELLS, MAX_COMPONENTS};
        self.iterations += 1;
        if self.components.len() + self.iterations <= MAX_COMPONENTS
            && self.sources.len() <= MAX_CELLS
        {
            return Ok(());
        }
        let tag = self.components.component_type[repeat.index()].tag();
        let name = match self.components.name[repeat.index()] {
            StrId::NONE => String::new(),
            s => format!(" name=\"{}\"", self.compiled.dast.strings.get(s).trim()),
        };
        self.fail_at_written(repeat);
        Err(Error::TooLarge(format!(
            "<{tag}{name}> with {n} iterations makes the document larger than the core builds: \
             more than {MAX_COMPONENTS} components or {MAX_CELLS} cells"
        )))
    }

    /// Record `node` as the element to box if the build fails; the first
    /// recorded wins, which is the innermost since a failure unwinds.
    pub(in crate::build) fn fail_at(&mut self, node: NodeId) {
        if node != NodeId::NONE {
            self.failed_node.get_or_insert(node);
        }
    }

    /// `fail_at` the nearest element written in the source that component
    /// `comp` came from or is in: a clone's, the copy it is made by.
    pub(in crate::build) fn fail_at_written(&mut self, comp: CompIdx) {
        let mut c = comp;
        while c != CompIdx::NONE && self.components.dast_node[c.index()] == NodeId::NONE {
            c = self.components.parent[c.index()];
        }
        if c != CompIdx::NONE && c != self.root {
            self.fail_at_comp(c);
        }
    }

    /// `fail_at` the element component `comp` came from.
    fn fail_at_comp(&mut self, comp: CompIdx) {
        let node = self.components.dast_node[comp.index()];
        self.fail_at(node);
    }

    pub(in crate::build) fn enter_scope(&mut self, scope: ScopeId, template: TemplateId) {
        let s = scope.index();
        if self.scope_comps.len() <= s {
            self.scope_comps.resize(s + 1, Vec::new());
        }
        self.scope_comps[s] =
            vec![CompIdx::NONE; self.compiled.plans.templates[template.index()].elems.len()];
    }

    // ---- expansion -----------------------------------------------------------

    pub(in crate::build) fn expand_all(&mut self) -> Result<()> {
        self.assign_document_variant();
        self.enter_scope(ScopeId::DOCUMENT, TemplateId::new(0));
        let kids = self.expand(TemplateId::new(0), ScopeId::DOCUMENT, CompIdx::NONE)?;
        self.root = kids
            .iter()
            .find_map(|k| k.as_comp())
            .expect("document root");
        Ok(())
    }

    /// The element clone `e` of template `t` was written as, where that is an
    /// extend or a copy too.
    fn extend_copied(&self, t: TemplateId, mut e: ElemId) -> Option<NodeId> {
        let tpl = &self.compiled.plans.templates[t.index()];
        loop {
            let el = tpl.row(e);
            let p = el.extend?;
            if !el.cloned {
                return Some(el.node).filter(|&n| n != NodeId::NONE);
            }
            let plan = &self.compiled.plans.refs[p.index()];
            e = match plan.steps[..] {
                [Step::Elem(of)] if plan.hops == 0 && of < e => of,
                _ => return None,
            };
        }
    }

    /// Instantiate template `t` in `scope`; returns the child entries of the
    /// template's own children (the repeat body, or the document).
    pub(in crate::build) fn expand(
        &mut self,
        t: TemplateId,
        scope: ScopeId,
        parent: CompIdx,
    ) -> Result<Vec<ChildEntry>> {
        let n_elems = self.compiled.plans.templates[t.index()].elems.len();
        // Create every element's component first so children can refer to them.
        for e in 0..n_elems {
            // What is under a box is not built (ADR 0027), and a reference
            // site's box is built after the document (`place_sites`).
            if self.compiled.plans.templates[t.index()].is_dead(ElemId::from_index(e))
                || self.compiled.plans.templates[t.index()]
                    .sites
                    .iter()
                    .any(|s| matches!(s.child, Child::Elem(k) if k.index() == e))
            {
                continue;
            }
            let tpl = &self.compiled.plans.templates[t.index()];
            let (el, plan) = (
                tpl.row(ElemId::from_index(e)),
                tpl.plan(ElemId::from_index(e)),
            );
            // A copy of a type with a list takes its slots, as many as its
            // referent has, when its referent is known (`place_list_copies`).
            let n_slots = match plan.list {
                ListLen::AsReferent => 0,
                _ => plan.props.len().max(el.component_type.prop_defs().len()),
            };
            // One slot per port, in the wiring's order (ADR 0032); the
            // public ones end with the list's points.
            let n_public = match plan.list {
                ListLen::Points(_) | ListLen::Entries(..) => plan.n_public(el.component_type),
                ListLen::None | ListLen::AsReferent => None,
            };
            // A pruned build gives a port of a value of its own that is
            // neither live nor writable no slot (ADR 0123): the element
            // takes only its kept ports'. A copy whose slots come with its
            // referent's keeps them all.
            let mask = match plan.list {
                ListLen::AsReferent => 0,
                _ => self.compiled.plans.templates[t.index()]
                    .checked
                    .kept
                    .mask(e),
            };
            let n_alloc = n_slots - mask.count_ones() as usize;
            // A copy outlining made of a `$g` written alone has no node of
            // its own: the `$g` is the source a reader goes to
            // (CORE-REQUESTS row 85).
            let ref_node = match plan.extend {
                // One copied with what it extends is an extend of the copy
                // of that: what it writes over it is its original's.
                Some(_) if el.node == NodeId::NONE && el.cloned && el.copy.unlinked() => {
                    self.extend_copied(t, ElemId::from_index(e))
                }
                Some(p) if el.node == NodeId::NONE => {
                    Some(self.compiled.plans.refs[p.index()].node).filter(|&n| n != NodeId::NONE)
                }
                // A conditional in a copied container: the one it is made
                // again from, a `<feedback>` or not.
                None if el.node == NodeId::NONE && matches!(el.body, Body::Choice(_)) => {
                    Some(el.source()).filter(|&n| n != NodeId::NONE)
                }
                _ => None,
            };
            let comp =
                self.new_component(el.component_type, el.name, parent, el.node, scope, n_alloc);
            if let Some(n) = ref_node {
                self.components.ref_node.insert(comp, n);
            }
            if mask != 0 {
                self.elided_ports[comp.index()] = mask;
                if self.elided.is_none() {
                    // Its cell is the dead cell: nothing live reads it.
                    self.elided = Some(self.anon_slot(BuiltSource::Const(f64::NAN), scope));
                }
            }
            if let Some(n) = n_public {
                self.n_public[comp.index()] = n as u32;
            }
            if let Some(own) = plan.list.own_entry() {
                self.components.own_entries.insert(comp, own);
            }
            self.scope_comps[scope.index()][e] = comp;
            self.comp_instance[comp.index()] = InstanceId::from_index(self.instances.len());
            self.instances.push(Instance {
                scope,
                template: t,
                elem: ElemId::from_index(e),
                comp,
            });
        }
        // Then child lists, expanding repeats as they come.
        for e in 0..n_elems {
            let comp = self.scope_comps[scope.index()][e];
            if comp == CompIdx::NONE {
                continue;
            }
            let kids = match self.compiled.plans.templates[t.index()]
                .row(ElemId::from_index(e))
                .body
            {
                Body::Repeat { template } => {
                    let node = self.repeat_node(t, ElemId::from_index(e));
                    let n = self.counts.get(scope, node);
                    // Its own presentational children first (a matrix
                    // input's `<label>`, CORE-REQUESTS row 20), then its
                    // iterations.
                    let row = self.compiled.plans.templates[t.index()].row(ElemId::from_index(e));
                    let own = row.component_type.def().item.is_some()
                        && !row.component_type.def().children.built();
                    let mut kids = Vec::new();
                    if own {
                        // Only those: a list's literal text is a child
                        // of its row too, read as its items.
                        let tpl = &self.compiled.plans.templates[t.index()];
                        let shown: Vec<Child> = tpl
                            .row(ElemId::from_index(e))
                            .children
                            .iter()
                            .filter(|ch| {
                                matches!(ch, Child::Elem(x) if matches!(
                                    tpl.row(*x).component_type.tag(),
                                    "label" | "shortDescription" | "description"
                                ))
                            })
                            .cloned()
                            .collect();
                        for ch in &shown {
                            kids.push(self.child_entry(t, ch, scope, comp));
                        }
                    }
                    // Not `with_capacity(n)`: a count may be any `u32`,
                    // and the budget stops it long before.
                    let mut iter_scopes = Vec::new();
                    for k in 1..=n {
                        self.within_budget(comp, n)?;
                        let s = self.scope_for(scope, node, k);
                        iter_scopes.push(s);
                        if self.scope_repeat.len() <= s.index() {
                            self.scope_repeat.resize(s.index() + 1, CompIdx::NONE);
                        }
                        self.scope_repeat[s.index()] = comp;
                        self.shown_again((t, ElemId::from_index(e)), s);
                        self.enter_scope(s, template);
                        let mut these = self.expand(template, s, comp)?;
                        kids.append(&mut these);
                    }
                    self.comp_repeat[comp.index()] = RepeatIdx::from_index(self.repeats.len());
                    self.repeats.push(Repeat {
                        comp,
                        node,
                        scope,
                        iter_scopes,
                        iterations: n,
                    });
                    kids
                }
                Body::Collect { .. } => {
                    self.collects.push(comp);
                    Vec::new()
                }
                Body::Choice(cid) => {
                    let node = self.compiled.plans.templates[t.index()]
                        .row(ElemId::from_index(e))
                        .node;
                    let owner = self.repeat_node(t, ElemId::from_index(e));
                    match self.expand_choice(cid, owner, scope, comp) {
                        Ok(kids) => kids,
                        Err(err) => {
                            self.fail_at(node);
                            return Err(err);
                        }
                    }
                }
                _ if self.compiled.plans.templates[t.index()]
                    .row(ElemId::from_index(e))
                    .component_type
                    .holds_list_points()
                    && self.compiled.plans.templates[t.index()]
                        .plan(ElemId::from_index(e))
                        .points_from_elsewhere(
                            self.compiled.plans.templates[t.index()]
                                .row(ElemId::from_index(e))
                                .copy,
                        ) =>
                {
                    // A point list that extends a list prop, whose points
                    // are synthesized, or a copy of a point list, whose
                    // children are copied once the original's exist
                    // (`expand_pointlist`); one of its own has rows
                    // (`expand_rows`).
                    self.pointlists.push(comp);
                    Vec::new()
                }
                _ => self.child_entries(t, ElemId::from_index(e), scope, comp),
            };
            self.set_children(comp, &kids);
            for k in kids.iter().filter_map(|k| k.as_comp()) {
                self.components.parent[k.index()] = comp;
            }
        }
        // The template's own children (the repeat body); their parent is the repeat.
        let mut out = Vec::with_capacity(self.compiled.plans.templates[t.index()].children.len());
        for i in 0..self.compiled.plans.templates[t.index()].children.len() {
            let ch = &self.compiled.plans.templates[t.index()].children[i];
            out.push(self.child_entry(t, ch, scope, parent));
        }
        self.expand_sites(t, scope, parent);
        Ok(out)
    }

    /// The node a repeat's iterations and count are keyed by: its own; for
    /// an inner element outlining made (a spreadsheet's grid, ADR 0131) its
    /// owner's; else, for one no DoenetML node is written for (a clone or
    /// a rebuild in a copied container), a node of its element key
    /// ([`crate::compile::ir::owner_node`]), which saved state names, so
    /// two in one copy, and the same one in two copies, are keyed apart.
    fn repeat_node(&self, t: TemplateId, e: ElemId) -> NodeId {
        self.compiled.plans.repeat_node(t, e)
    }

    /// The reference sites that stand in template `t`, built for its
    /// instance in `scope`, whose components are made (a core API
    /// `showReference`, ADR 0120): each as a `$ref` child written last in
    /// the element it stands in would be, in no component's children, so
    /// what the document shows, saves and reports is as it would be
    /// without it. `parent` stands for the instance itself, a repeat's
    /// iteration.
    fn expand_sites(&mut self, t: TemplateId, scope: ScopeId, parent: CompIdx) {
        let n = self.compiled.plans.templates[t.index()].sites.len();
        for i in 0..n {
            let site = self.compiled.plans.templates[t.index()].sites[i].clone();
            let at = match site.owner {
                Some(e) => self.scope_comps[scope.index()][e.index()],
                None => parent,
            };
            if at == CompIdx::NONE {
                continue;
            }
            self.deferred_sites.push((site, t, scope, at));
        }
    }

    /// Build the reference sites, once every component of the document is
    /// made and every `$ref` of it placed: what a site makes comes after
    /// the document's components, so no component of the document is
    /// numbered otherwise than without it (an element's html id is its
    /// component's index where it has no name).
    fn place_sites(&mut self) -> Result<()> {
        let deferred = std::mem::take(&mut self.deferred_sites);
        for (site, t, scope, at) in deferred {
            let comp = match site.child {
                Child::Macro(id) => {
                    let tpl = &self.compiled.plans.templates[t.index()];
                    let node = tpl.ref_children[id.index()].node;
                    match tpl.tables.ref_child_plans[id.index()] {
                        RefChildPlan::Ref(plan) => {
                            let shown = if self.compiled.plans.refs[plan.index()].names_nothing() {
                                node
                            } else {
                                NodeId::NONE
                            };
                            let idx = self.new_component(
                                Role::Root.ty(),
                                StrId::NONE,
                                at,
                                shown,
                                scope,
                                0,
                            );
                            if shown == NodeId::NONE {
                                self.components.ref_node.insert(idx, node);
                            }
                            if let Err(e) = self.place(idx, plan, scope) {
                                self.fail_at(node);
                                return Err(e);
                            }
                            idx
                        }
                        RefChildPlan::Boxed | RefChildPlan::Unplanned => {
                            self.new_component(Role::Refused.ty(), StrId::NONE, at, node, scope, 0)
                        }
                    }
                }
                // A site boxed in place: its box.
                Child::Elem(e) => {
                    let node = self.compiled.plans.templates[t.index()].row(e).node;
                    self.new_component(Role::Refused.ty(), StrId::NONE, at, node, scope, 0)
                }
                Child::Text(_) => continue,
            };
            self.sites.push(SiteComp {
                site: site.site,
                at: if site.owner.is_some() {
                    at
                } else {
                    CompIdx::NONE
                },
                scope,
                comp,
            });
        }
        Ok(())
    }

    pub(in crate::build) fn child_entries(
        &mut self,
        t: TemplateId,
        e: ElemId,
        scope: ScopeId,
        parent: CompIdx,
    ) -> Vec<ChildEntry> {
        let n = self.compiled.plans.templates[t.index()]
            .row(e)
            .children
            .len();
        let mut kids = Vec::with_capacity(n);
        for i in 0..n {
            let ch = &self.compiled.plans.templates[t.index()].row(e).children[i];
            // An element written where its parent reads a value (ADR 0113)
            // is a component of it, never among the children it draws.
            if let Child::Elem(x) = *ch
                && self.compiled.plans.templates[t.index()].row(x).is_value()
            {
                let k = self.scope_comps[scope.index()][x.index()];
                if k != CompIdx::NONE {
                    self.components.parent[k.index()] = parent;
                }
                continue;
            }
            kids.push(self.child_entry(t, ch, scope, parent));
        }
        kids
    }

    pub(in crate::build) fn child_entry(
        &mut self,
        t: TemplateId,
        ch: &Child,
        scope: ScopeId,
        parent: CompIdx,
    ) -> ChildEntry {
        match *ch {
            Child::Elem(e) => ChildEntry::comp(self.scope_comps[scope.index()][e.index()]),
            Child::Text(s) => ChildEntry::text(s),
            Child::Macro(id) => {
                let tpl = &self.compiled.plans.templates[t.index()];
                let rc = tpl.ref_children[id.index()];
                match tpl.tables.ref_child_plans[id.index()] {
                    RefChildPlan::Ref(plan) => {
                        // Type is unknown until the reference resolves;
                        // the root stands in. One that names nothing keeps
                        // its node, where its error's box goes (DIAGNOSTICS-2.7,
                        // DIAGNOSTICS-1.2).
                        let node = if self.compiled.plans.refs[plan.index()].names_nothing() {
                            rc.node
                        } else {
                            NodeId::NONE
                        };
                        let idx = self.new_component(
                            Role::Root.ty(),
                            StrId::NONE,
                            parent,
                            node,
                            scope,
                            0,
                        );
                        if node == NodeId::NONE {
                            self.components.ref_node.insert(idx, rc.node);
                        }
                        if self.compiled.plans.refs[plan.index()].names_a_math(self.compiled.dast) {
                            self.math_refs.insert(idx);
                        }
                        self.pending.push((idx, plan, scope, rc.has_index));
                        ChildEntry::comp(idx)
                    }
                    // A `$ref` child that could not be planned is its box
                    // (ADR 0027, ADR 0031); one under a box is never
                    // reached, since a box has no children.
                    RefChildPlan::Boxed | RefChildPlan::Unplanned => {
                        ChildEntry::comp(self.new_component(
                            Role::Refused.ty(),
                            StrId::NONE,
                            parent,
                            rc.node,
                            scope,
                            0,
                        ))
                    }
                }
            }
        }
    }

    // ---- resolution ----------------------------------------------------------

    /// Copies of a type with a list first, then placeholders without an
    /// index (a collect may gather copies), then collects in document order,
    /// the copies that wait for them (of an item a collect gathers) and the
    /// placeholders naming those, and point lists, then indexed placeholders (which may name a
    /// collect's items), then choices' and every prop's sources, then
    /// credit and section numbers.
    pub(in crate::build) fn resolve_all(&mut self) -> Result<()> {
        for i in 0..self.instances.len() {
            let inst = self.instances[i];
            if let Err(e) = self.place_list_copy(inst, &mut Vec::new()) {
                self.fail_at_comp(inst.comp);
                return Err(e);
            }
        }
        self.size_stand_ins()?;
        self.expand_rows();
        let pending = std::mem::take(&mut self.pending);
        let mut waiting_refs = Vec::new();
        for &(idx, plan, scope, _) in pending.iter().filter(|p| !p.3) {
            if self.waits_for_collects(plan, scope) {
                waiting_refs.push((idx, plan, scope));
                continue;
            }
            if let Err(e) = self.place(idx, plan, scope) {
                self.fail_at(self.compiled.plans.refs[plan.index()].node);
                return Err(e);
            }
        }
        self.indexed = pending
            .iter()
            .filter(|p| p.3)
            .map(|&(idx, plan, scope, _)| (idx, (plan, scope)))
            .collect();
        self.gathering = true;
        for i in 0..self.collects.len() {
            self.expand_collect_once(self.collects[i])?;
        }
        self.gathering = false;
        self.collects_done = true;
        let waiting = std::mem::take(&mut self.waiting);
        for &inst in &waiting {
            if let Err(e) = self.place_list_copy(inst, &mut Vec::new()) {
                self.fail_at_comp(inst.comp);
                return Err(e);
            }
        }
        self.size_stand_ins()?;
        for inst in waiting {
            self.own_constants(inst.comp);
        }
        for (idx, plan, scope) in waiting_refs {
            if let Err(e) = self.place(idx, plan, scope) {
                self.fail_at(self.compiled.plans.refs[plan.index()].node);
                return Err(e);
            }
        }
        for (copy, collect, scope) in std::mem::take(&mut self.collect_copies) {
            self.copy_gathered(copy, collect, scope);
        }
        self.gathered_row_givers();
        for i in 0..self.pointlists.len() {
            self.expand_pointlist_once(self.pointlists[i])?;
        }
        for (copy, list, scope) in std::mem::take(&mut self.point_copies) {
            let kids = self.children_copied(copy, list, scope);
            self.set_children(copy, &kids);
        }
        for &(idx, plan, scope, _) in pending.iter().filter(|p| p.3) {
            if self.indexed.remove(&idx).is_none() {
                continue;
            }
            if let Err(e) = self.place(idx, plan, scope) {
                self.fail_at(self.compiled.plans.refs[plan.index()].node);
                return Err(e);
            }
        }
        // A collect named in an iteration (`$r[2].c`), placed just now.
        for (copy, collect, scope) in std::mem::take(&mut self.collect_copies) {
            self.copy_gathered(copy, collect, scope);
        }
        self.place_sites()?;
        let without = self.resolve_links();
        self.choice_sources();
        for i in 0..self.instances.len() {
            let inst = self.instances[i];
            if let Err(e) = self.instance_sources(inst) {
                self.fail_at_comp(inst.comp);
                return Err(e);
            }
        }
        self.number_list_copies()?;
        for (copy, original, collect) in std::mem::take(&mut self.sampled_copies) {
            self.sampled_in_graph(copy, original, collect);
        }
        self.take_targets(&without);
        self.aggregate_sources()?;
        self.hold_all()
    }

    /// A copy of a numbered equation of a type with a list (an
    /// `<odeSystem>`), which `place_list_copy` made whole, numbered where
    /// it is shown (me.number): its flag and tag are its plan's, and what
    /// its referent computes from the referent's number (the LaTeX it tags)
    /// is computed again from its own.
    fn number_list_copies(&mut self) -> Result<()> {
        for i in 0..self.instances.len() {
            let inst = self.instances[i];
            let c = self.compiled.plans;
            let plan = c.templates[inst.template.index()].plan(inst.elem);
            let comp = inst.comp;
            let ty = self.components.component_type[comp.index()];
            let referent = self.components.referent[comp.index()];
            if plan.list != ListLen::AsReferent
                || plan.extend.is_none()
                || referent == CompIdx::NONE
                || ty
                    .aggregate_prop(
                        crate::components::AggOp::Count,
                        crate::components::Collection::Equations,
                    )
                    .is_none()
                || self.components.component_type[referent.index()] != ty
            {
                continue;
            }
            let n = self
                .slots()
                .n_public(comp)
                .min(self.slots().n_public(referent));
            let (Some(number), Some(tag)) = (
                ty.prop_index("equationNumber").filter(|&pi| pi < n),
                ty.prop_index("equationTag").filter(|&pi| pi < n),
            ) else {
                continue;
            };
            for pi in [ty.prop_index("numbered"), Some(tag)].into_iter().flatten() {
                if pi < n
                    && !matches!(
                        plan.props.get(pi),
                        None | Some(Source::Flow(Flow::Alias(_)))
                    )
                {
                    let source = self.plan_source(&plan.props[pi], inst, pi)?;
                    let s = self.slot(comp, pi);
                    self.set_source(s, source);
                }
            }
            let (theirs, ours) = (self.slot(referent, number), self.slot(comp, number));
            for pi in (0..n).filter(|&pi| pi != number && pi != tag) {
                let from = self.slot(referent, pi);
                let BuiltSource::Op(op, start, len) = &self.sources[from.index()] else {
                    continue;
                };
                let inputs = &self.op_inputs[start.index()..start.index() + usize::from(*len)];
                if !inputs.contains(&theirs) {
                    continue;
                }
                let inputs: Vec<SlotId> = inputs
                    .iter()
                    .map(|&x| if x == theirs { ours } else { x })
                    .collect();
                let source = self.planned_source(**op, &inputs);
                let s = self.slot(comp, pi);
                self.set_source(s, source);
            }
        }
        Ok(())
    }

    /// What each element's `Component` and `After` attributes name
    /// (ADR 0040, 0042), resolved in its instance's scope to the component
    /// table's links. An entry of a list with rows (`$l[2]`) names its row
    /// (ADR 0041, decision 4); a reference to anything else but one
    /// component (an iteration of several, an entry by a cell, an entry past
    /// the end) names none.
    /// The components that write none of what they act on, for
    /// [`Self::take_targets`].
    fn resolve_links(&mut self) -> Vec<(CompIdx, u16)> {
        let targets = |ty: ComponentType| {
            (ty.def().attributes.iter())
                .position(|a| a.kind == crate::components::AttrKind::Component)
                .map(|i| i as u16)
        };
        let mut without = Vec::new();
        for i in 0..self.instances.len() {
            let inst = self.instances[i];
            let tpl = &self.compiled.plans.templates[inst.template.index()];
            let links = &tpl.plan(inst.elem).links;
            if let Some(attr) = targets(self.components.component_type[inst.comp.index()])
                && !links.iter().any(|&(a, _)| a == attr)
            {
                without.push((inst.comp, attr));
            }
            for &(attr, p) in links {
                let target = match self.resolve(p, inst.scope) {
                    Ok((Resolved::Comp(c), prop)) => {
                        match &self.compiled.plans.refs[p.index()].entries[..] {
                            [] => Some(c),
                            // A row an index from cells chooses, as below.
                            [only] if only.index.is_dynamic() => {
                                if let Some(of) = self.entry_rows_of(c, prop)
                                    && let Some((base, cells)) =
                                        self.cells_of_index(&only.index, inst.scope)
                                {
                                    let link = (inst.comp, attr, base, cells, of);
                                    self.link_chosen_slots.push(link);
                                }
                                None
                            }
                            [only] => self.entry_row_of(c, prop, &only.index, inst.scope),
                            _ => None,
                        }
                    }
                    // One an index from cells chooses (`$l[$i]`): the one
                    // it names when the event comes (#5801).
                    Ok((Resolved::Chosen { items, .. }, None)) => {
                        if let Some((base, cells, of)) = self.chosen_among(p, &items, inst.scope) {
                            // One of them that every case declares waits on
                            // each case's: a link for each place of a case.
                            let each: Vec<Vec<CompIdx>> = (of.iter())
                                .map(|c| c.map_or_else(Vec::new, |c| self.in_cases(c)))
                                .collect();
                            for k in 0..each.iter().map(Vec::len).max().unwrap_or(0) {
                                let of = each.iter().map(|m| m.get(k).copied()).collect();
                                let link = (inst.comp, attr, base, cells.clone(), of);
                                self.link_chosen_slots.push(link);
                            }
                        }
                        None
                    }
                    // An iteration of one component names it.
                    Ok((Resolved::Iter(r, s), None)) => match self.iteration_components(r, s)[..] {
                        [one] => Some(one),
                        _ => None,
                    },
                    _ => None,
                };
                // A label for an object that isn't there is for none, not
                // as one that names none: it names itself.
                let ty = self.components.component_type[inst.comp.index()];
                let itself = || {
                    crate::components::containers::label::is_for_object(ty, attr)
                        .then_some(inst.comp)
                };
                let Some(target) = target.or_else(itself) else {
                    continue;
                };
                // What waits on a name every case declares waits on each
                // case's, of which the one shown is what acts (#5909), and a
                // link leads to the one shown (#5973). So does what acts on
                // an action each case declares, which nothing stands in for
                // (#3840).
                let decl = &ty.def().attributes[usize::from(attr)];
                let of = self.components.component_type[target.index()];
                let stood_in_for = decl.kind == crate::components::AttrKind::Component
                    && of.copyable()
                    && !of.def().flags.warns_when_dropped;
                if decl.links_each_case() && !stood_in_for {
                    let named = self.in_cases(target);
                    (self.components.links).extend(named.into_iter().map(|m| (inst.comp, attr, m)));
                } else {
                    self.components.links.push((inst.comp, attr, target));
                }
            }
        }
        // Stable: each attribute's components stay in the order written.
        self.components
            .links
            .order_by_key(|&(c, attr, _)| (c, attr));
        without
    }

    /// The components `c` stands for: where it stands for a name every case
    /// of a conditional declares, each case's, followed down through a
    /// conditional in a case; else itself.
    fn in_cases(&self, c: CompIdx) -> Vec<CompIdx> {
        let mut out = Vec::new();
        let mut stack = vec![c];
        while let Some(c) = stack.pop() {
            match self.stand_ins.get(&c) {
                Some(members) if !self.stand_in_index.contains_key(&c) => {
                    stack.extend(members.iter().rev());
                }
                _ => out.push(c),
            }
        }
        out
    }

    /// A copy or an extend that writes no target acts on its source's:
    /// `without` names them, and what has no source.
    fn take_targets(&mut self, without: &[(CompIdx, u16)]) {
        let mut given = Vec::new();
        for &(c, attr) in without {
            let mut source = self.components.referent(c);
            while let Some(r) = source
                && without.contains(&(r, attr))
            {
                source = self.components.referent(r);
            }
            if let Some(r) = source {
                given.extend(self.components.linked(r, attr).map(|m| (c, attr, m)));
            }
        }
        if !given.is_empty() {
            self.components.links.extend(given);
            self.components
                .links
                .order_by_key(|&(c, attr, _)| (c, attr));
        }
    }

    /// Hold every slot of every element the compile says is held, each by
    /// its flags but those that spare it (ADR 0087), once each has its
    /// source. A slot that aliases another element's gets a cell of its
    /// own first, so the hold is on this element, unless the other is held
    /// by the same flags. Elements held by the same flags that copy one
    /// cell share the copy.
    fn hold_all(&mut self) -> Result<()> {
        // Per held component: each flag's slot and the table ports it
        // spares.
        let mut held: HashMap<CompIdx, Vec<(SlotId, Vec<u16>)>> = HashMap::default();
        for (comp, flag, spares) in std::mem::take(&mut self.entry_flags) {
            held.entry(comp).or_default().push((flag, spares));
        }
        for i in 0..self.instances.len() {
            let inst = self.instances[i];
            let c = self.compiled.plans;
            let hold = &c.templates[inst.template.index()].plan(inst.elem).hold;
            if hold.is_off() {
                continue;
            }
            let mut flags = Vec::with_capacity(hold.0.len());
            for by in &hold.0 {
                let flag = match by.flag {
                    HoldFlag::Always => self.const_slot(1.0),
                    HoldFlag::Ref(p) => match self.resolve_one(p, inst.scope) {
                        Ok(s) => s,
                        Err(e) => {
                            self.fail_at_comp(inst.comp);
                            return Err(e);
                        }
                    },
                    HoldFlag::Own(port) => self.slot(inst.comp, port.index()),
                };
                flags.push((flag, by.spares.clone()));
            }
            if !flags.is_empty() {
                held.insert(inst.comp, flags);
            }
        }
        if held.is_empty() {
            return Ok(());
        }
        let flags_of: HashMap<CompIdx, Vec<SlotId>> = held
            .iter()
            .map(|(&c, fs)| (c, fs.iter().map(|f| f.0).collect()))
            .collect();
        // Whose a target is: that of the end of its aliases (#4557: a
        // `fixed` extend's alias through a slot no component owns to its
        // source's state kept the alias, so the hold held the source).
        let end = |b: &Self, mut t: SlotId| {
            for _ in 0..b.sources.len() {
                match b.sources[t.index()] {
                    BuiltSource::Alias(next) if next != t => t = next,
                    _ => break,
                }
            }
            t
        };
        // Whether the flags on `comp` hold port `port` of it.
        let held_at = |b: &Self, comp: CompIdx, port: usize| {
            let n_table = b.components.component_type[comp.index()].prop_defs().len();
            held.get(&comp).is_some_and(|by| {
                by.iter()
                    .any(|(_, spares)| !crate::compile::ir::spared(spares, n_table, port))
            })
        };
        // Held alike only where the flags hold the slot it names: a value
        // drawn at its anchor that `fixLocation` holds spares its value (a
        // point's `<label>`), as the template graph's holds have it.
        let own = |b: &Self, comp: CompIdx, t: SlotId| {
            let to = end(b, t);
            let owner = b.slot_comp[to.index()];
            owner == comp
                || owner == CompIdx::NONE
                || (flags_of.contains_key(&owner)
                    && flags_of.get(&owner) == flags_of.get(&comp)
                    && held_at(b, owner, b.slots().port_of(owner, to)))
        };
        // One copy per copied slot and set of flags.
        let mut copies: HashMap<(SlotId, Vec<SlotId>), SlotId> = HashMap::default();
        for s in SlotId::below(self.sources.len()) {
            let comp = self.slot_comp[s.index()];
            let Some(by) = held.get(&comp) else {
                continue;
            };
            let port = self.slots().port_of(comp, s);
            let n_table = self.components.component_type[comp.index()]
                .prop_defs()
                .len();
            let flags: Vec<SlotId> = by
                .iter()
                .filter(|(_, spares)| !crate::compile::ir::spared(spares, n_table, port))
                .map(|&(f, _)| f)
                .collect();
            if flags.is_empty() {
                continue;
            }
            if let BuiltSource::Alias(t) = self.sources[s.index()]
                && !own(self, comp, t)
            {
                let key = (t, flags.clone());
                let source = match copies.get(&key) {
                    // The slot another element held alike copies it to.
                    Some(&first) => BuiltSource::Alias(first),
                    None => {
                        copies.insert(key, s);
                        // The copy holds what it copies: a text or a math
                        // as such, not the number a cell starts as.
                        if let kind @ (ValueType::Math | ValueType::Text) = self.value_type(t) {
                            self.typed_slots.push((s, kind));
                        }
                        self.op_source(OpSpec::Copy, &[t])
                    }
                };
                self.set_source(s, source);
            }
            // An alias of a shared constant no component owns (the blank
            // past a capped list's count) shares its cell, which nothing
            // can write: holding it would make that constant need these
            // flags, which the template graph's walk doesn't follow (row
            // 182).
            if let BuiltSource::Alias(t) = self.sources[s.index()]
                && self.slot_comp[t.index()] == CompIdx::NONE
                && matches!(self.sources[t.index()], BuiltSource::Const(_))
            {
                continue;
            }
            for f in flags {
                self.holds.push((s, f));
            }
        }
        Ok(())
    }

    /// Note that component `c` shows the entry of list `list` that
    /// reference `plan`, ending on its port `sel`, names by a literal
    /// index alone (`ComponentTable::entry_of`).
    fn note_entry(&mut self, c: CompIdx, list: CompIdx, sel: PropSel, plan: RefId) {
        if let Some(k) = self.entry_named(sel, plan) {
            self.components.entry_of.insert(c, (list, k));
        }
    }

    /// Note that component `c` shows by the display settings of the entry
    /// that the first index of reference `p` names, on the list it ends on
    /// (`$l[$i]`, `$l[1][2]`; LISTS-1.4, #3810).
    fn note_shown_entry(&mut self, c: CompIdx, p: RefId, scope: ScopeId) {
        let Ok((Resolved::Comp(list), Some(rp))) = self.resolve(p, scope) else {
            return;
        };
        if rp.sel != PropSel::At(PropAt::List) {
            return;
        }
        let Some(index) = self.compiled.plans.refs[p.index()]
            .entries
            .first()
            .map(|entry| entry.index.clone())
        else {
            return;
        };
        if !index.is_dynamic() {
            if let Ok(k) = u32::try_from(self.index_value(&index, scope) - 1) {
                self.components.row_of_entry.insert(c, (list, k));
            }
            return;
        }
        // One cell, and what is added to it.
        let mut base = 0;
        let mut cell = None;
        for term in &index.terms {
            match term {
                IndexTerm::Const(k) => base += k,
                IndexTerm::Cell(q, false) if cell.is_none() => cell = Some(*q),
                _ => return,
            }
        }
        if let Some(q) = cell
            && let Ok(slot) = self.resolve_one(q, scope)
        {
            self.entry_slots.push((c, list, base, slot));
        }
    }

    /// Note that component `c`, showing whichever of `items` the index of
    /// reference `p` names, or its `prop`, shows by that one's display
    /// settings (`ComponentTable::settings_by_cell`); a count by none.
    fn note_chosen_settings(
        &mut self,
        c: CompIdx,
        p: RefId,
        items: &[Resolved],
        prop: Option<RefProp>,
        scope: ScopeId,
    ) {
        if prop.is_some_and(|rp| rp.of.prop_is_integer(&rp.name())) {
            return;
        }
        if let Some((base, cells, of)) = self.chosen_among(p, items, scope) {
            self.settings_slots.push((c, base, cells, of));
        }
    }

    /// The one index of reference `p`'s path that cells give
    /// ([`Self::index_cells`]), and what it names of `items`.
    #[allow(clippy::type_complexity)]
    pub(super) fn chosen_among(
        &mut self,
        p: RefId,
        items: &[Resolved],
        scope: ScopeId,
    ) -> Option<(i64, Vec<(SlotId, bool)>, Vec<Option<CompIdx>>)> {
        let of: Vec<Option<CompIdx>> = items
            .iter()
            .map(|item| match item {
                Resolved::Comp(c) => Some(*c),
                Resolved::Iter(c, scope) => match self.iteration_components(*c, *scope)[..] {
                    [one] => Some(one),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        let (base, cells) = self.index_cells(p, scope)?;
        Some((base, cells, of))
    }

    /// The one index of reference `p`'s path that cells give (`$r[$i+1]`):
    /// what is added to them, and the slot of each (with `true`,
    /// subtracted). None where there are several such indices.
    pub(super) fn index_cells(
        &mut self,
        p: RefId,
        scope: ScopeId,
    ) -> Option<(i64, Vec<(SlotId, bool)>)> {
        use crate::compile::ir::Step;
        let mut dynamic = self.compiled.plans.refs[p.index()]
            .steps
            .iter()
            .filter_map(|step| match step {
                Step::Iter(index) | Step::Item(_, index) => Some(index),
                _ => None,
            })
            .filter(|index| index.is_dynamic());
        let index = dynamic.next()?.clone();
        if dynamic.next().is_some() {
            return None;
        }
        self.cells_of_index(&index, scope)
    }

    /// What is added to the cells that give `index`, and the slot of each
    /// ([`Self::index_cells`]).
    pub(super) fn cells_of_index(
        &mut self,
        index: &IndexPlan,
        scope: ScopeId,
    ) -> Option<(i64, Vec<(SlotId, bool)>)> {
        let (mut base, mut cells) = (0, Vec::new());
        for term in &index.terms {
            match term {
                IndexTerm::Const(k) => base += k,
                IndexTerm::Cell(q, neg) => cells.push((self.resolve_one(*q, scope).ok()?, *neg)),
                IndexTerm::Iter(_) | IndexTerm::Holding(_) => return None,
            }
        }
        Some((base, cells))
    }

    /// The place (0-based) of the entry reference `plan`, ending on a
    /// list's port `sel`, names by a literal index alone.
    pub(in crate::build) fn entry_named(&self, sel: PropSel, plan: RefId) -> Option<u32> {
        let plan = &self.compiled.plans.refs[plan.index()];
        if let ([entry], None, PropSel::At(PropAt::List)) = (&plan.entries[..], plan.then, sel)
            && let Some(k) = entry.index.constant_value()
            && let Ok(k) = u32::try_from(k - 1)
        {
            return Some(k);
        }
        None
    }

    /// Whether `idx`, made by reference `plan`, is a graph's child in the
    /// place of the graphical component in error the reference names.
    fn is_missing_in_graph(&self, idx: CompIdx, plan: RefId) -> bool {
        let tag = |c: CompIdx| self.components.component_type[c.index()].tag();
        let mut of = self.components.parent[idx.index()];
        // In the graph itself, or a group in it.
        while of != CompIdx::NONE && tag(of) == "group" {
            of = self.components.parent[of.index()];
        }
        if of == CompIdx::NONE
            || tag(of) != "graph"
            || !self.compiled.plans.refs[plan.index()].entries.is_empty()
        {
            return false;
        }
        let d = &self.compiled.dast;
        let node = self.compiled.plans.refs[plan.index()].node;
        if node == NodeId::NONE || d.kind(node) != crate::dast::NodeKind::Macro {
            return false;
        }
        let [to] = *d.macro_path(node) else {
            return false;
        };
        (crate::compile::Names::default().only(d, d.strings.get(to)))
            .and_then(|n| crate::components::ComponentType::from_tag(d.str(n)))
            .is_some_and(crate::components::ComponentType::is_graphical)
    }

    /// Give a `$ref` child its type: a copy of a component, a number aliasing
    /// one prop, or a number holding the missing-referent cell.
    pub(in crate::build) fn place(
        &mut self,
        idx: CompIdx,
        plan: RefId,
        scope: ScopeId,
    ) -> Result<()> {
        let (target, prop) = self.resolve(plan, scope)?;
        let through_iteration = match &target {
            Resolved::Iter(..) => true,
            Resolved::Chosen { items, .. } => items.iter().any(|i| matches!(i, Resolved::Iter(..))),
            _ => false,
        };
        // A text or LaTeX after the prop (#4417) is one text, as an entry
        // is one value.
        let entries = !self.compiled.plans.refs[plan.index()].entries.is_empty()
            || self.compiled.plans.refs[plan.index()].then.is_some();
        // An entry two cells wide is a point (an entry of a sort of
        // points, #4313).
        let point_entry = self.compiled.plans.refs[plan.index()]
            .entries
            .last()
            .is_some_and(|x| x.width == 2)
            && self.compiled.plans.refs[plan.index()].then.is_none();
        if let Resolved::Chosen { items, .. } = &target {
            self.note_chosen_settings(idx, plan, items, prop, scope);
        }
        // What an index from a value names whole (`$r[$i]`), or a list of it
        // (`$r[$i].numbers`): a stand-in for whichever item it is.
        let target = match target {
            Resolved::Chosen { index, items }
                if !entries
                    && prop.is_none_or(|rp| {
                        rp.is_own_parts() || crate::components::types::reads_whole_list(rp.sel)
                    }) =>
            {
                self.chosen_component(index, items, plan, idx, scope, None)?
            }
            target => target,
        };
        // A prop that is the referent's own value, several cells (a
        // point's `coords`), shows as the referent (ADR 0024), but in a
        // graph, which would draw another point (graph.children).
        let in_graph = self.compiled.plans.value_places.contains_key(&plan)
            && self.compiled.plans.refs[plan.index()].names_coords(self.compiled.dast);
        let whole = |rp: &RefProp| !entries && !in_graph && rp.is_own_parts();
        if prop.as_ref().is_some_and(whole) {
            self.components.shown_as_value.insert(idx);
        }
        let prop = prop.filter(|rp| !whole(rp));
        // A choice input that selects several is the list of the values
        // chosen (#3691).
        let bare_list = match &target {
            Resolved::Comp(c) if prop.is_none() && !entries => {
                let ty = self.components.component_type[c.index()];
                self.plan_of(*c)
                    .and_then(|plan| {
                        crate::components::bare_sequence(ty, |pi| plan.props.get(pi).cloned())
                    })
                    .map(|sel| RefProp::of(ty, sel))
            }
            _ => None,
        };
        let prop = prop.or(bare_list);
        // A prop shows by its owner's display settings where it writes
        // none (ADR 0107).
        // A count (`numItems`), a whole number, shows as one, by none of
        // its owner's (#4562).
        if let (Resolved::Comp(owner), Some(rp)) = (&target, &prop) {
            if !rp.of.prop_is_integer(&rp.name()) {
                self.components.settings_from.insert(idx, *owner);
            }
            // One of the owner's own props, not one of a part of it
            // (`$g.vertices[1].x`).
            if rp.of == self.components.component_type[owner.index()] {
                self.components.prop_of.insert(idx, rp.name());
            }
            self.note_response_copy(idx, *owner, rp.sel);
            self.note_entry(idx, *owner, rp.sel, plan);
            if entries {
                self.note_shown_entry(idx, plan, scope);
            }
        } else if let Some(rp) = &prop
            && crate::components::derived::is_feedback_prop(&rp.name())
        {
            // A feedback of whichever one an index picks (`$aws[$i].feedback`)
            // is drawn as a feedback too.
            self.components.prop_of.insert(idx, rp.name());
        }
        match (target, prop) {
            // A missing point isn't drawn, nor a number in its place: a
            // group of nothing (DIAGNOSTICS-2.5, #5833).
            (Resolved::Missing, None) if self.is_missing_in_graph(idx, plan) => {
                let ty = Role::Group.ty();
                self.components.component_type[idx.index()] = ty;
                self.allocate_value_slots(idx, ty);
            }
            (Resolved::Missing, _) => {
                let ty = Role::Value.ty();
                self.components.component_type[idx.index()] = ty;
                self.allocate_value_slots(idx, ty);
                let s = self.slot(idx, ty.scalar_prop().expect("a value"));
                let source = BuiltSource::Alias(self.missing_slot());
                self.set_source(s, source);
            }
            // A list of points whole (`$pg.vertices`) shows as a list of
            // its points (#3447).
            (Resolved::Comp(c), Some(prop))
                if !entries
                    && prop.sel == PropSel::At(PropAt::List)
                    && self.components.shape(c).lists_points() =>
            {
                let targets =
                    self.port_targets(Resolved::Comp(c), Some(prop), plan, None, scope)?;
                let live = self.components.component_type[c.index()].live_len();
                let live = live.map(|pi| self.slot(c, pi));
                self.place_point_list(idx, &targets, live, scope);
            }
            // A table's points whole (a segment's `endpoints`) shows as a
            // list of them (#3447).
            (Resolved::Comp(c), Some(prop)) if !entries && prop.sel == PropSel::TableList => {
                let ty = self.components.component_type[c.index()];
                let points = ty.table_points().unwrap_or(&[]);
                let targets: Vec<SlotId> = points
                    .iter()
                    .flatten()
                    .map(|name| match ty.prop_index(name) {
                        Some(pi) => self.slot(c, pi),
                        None => self.missing_slot(),
                    })
                    .collect();
                self.place_point_list(idx, &targets, None, scope);
            }
            // One point of a list of points (`$pg.vertices[2]`) shows as
            // that point (#3447).
            (target, Some(prop))
                if !entries
                    && matches!(prop.sel, PropSel::At(PropAt::Item(_)))
                    && self.lists_points(&target, prop) =>
            {
                let chosen = matches!(target, Resolved::Chosen { .. });
                let targets = self.port_targets(target, Some(prop), plan, Some(2), scope)?;
                let ty = Role::ListPoint.ty();
                self.components.component_type[idx.index()] = ty;
                self.allocate_value_slots(idx, ty);
                self.made_point(idx, &targets);
                if let &[x, y] = &targets[..] {
                    self.count_coords(idx, [x, y], prop.of, chosen, scope);
                }
            }
            // An entry of a sort of points shows as that point (#4313).
            (target, Some(prop)) if point_entry => {
                let chosen = matches!(target, Resolved::Chosen { .. });
                let targets = self.port_targets(target, Some(prop), plan, Some(2), scope)?;
                let ty = Role::ListPoint.ty();
                self.components.component_type[idx.index()] = ty;
                self.allocate_value_slots(idx, ty);
                self.made_point(idx, &targets);
                if let &[x, y] = &targets[..] {
                    self.count_coords(idx, [x, y], prop.of, chosen, scope);
                }
            }
            // A point's coordinates in a graph are a math at the anchor the
            // graph keeps, not another point (graph.children, #5979).
            (target, Some(prop)) if in_graph && prop.is_coords() => {
                let owner = self.component_named(&target);
                let (kind, inputs) = match self.made_coords(&target, prop, plan, scope)? {
                    Some(made) => made,
                    None => {
                        let parts = self.port_targets(target, Some(prop), plan, None, scope)?;
                        let mut inputs = vec![self.const_slot(parts.len() as f64)];
                        inputs.extend(&parts);
                        (SymKind::live_coords(parts.len(), false), inputs)
                    }
                };
                let ty = Role::MathValue.ty();
                self.components.component_type[idx.index()] = ty;
                self.allocate_value_slots(idx, ty);
                let made = self.op_slot(OpSpec::Sym(kind), &inputs, scope);
                let s = self.slot(idx, ty.scalar_prop().expect("a value"));
                self.set_source(s, BuiltSource::Alias(made));
                for s in [made, s] {
                    self.derived.insert(s, ValueType::Math);
                    self.typed_slots.push((s, ValueType::Math));
                }
                if let Some(owner) = owner {
                    self.owner_settings(idx, owner);
                }
                self.place_in_graph(idx, plan, scope);
            }
            // Two cells that are a point (a circle's `center`) show as one.
            (target, Some(prop)) if !entries && prop.is_pair() => {
                // A point's or a vector's coordinates are as many as it has
                // (#2989); shown as a point of their first two.
                let expected = (!prop.is_coords()).then_some(2);
                // Or as many as a value gives: every one, and that count.
                let chosen = matches!(target, Resolved::Chosen { .. });
                let (targets, live) = match self.live_coords(&target, prop, plan, scope)? {
                    Some((parts, live)) => (parts, Some(live)),
                    None => (
                        self.port_targets(target, Some(prop), plan, expected, scope)?,
                        None,
                    ),
                };
                let ty = Role::ListPoint.ty();
                self.components.component_type[idx.index()] = ty;
                self.allocate_value_slots(idx, ty);
                self.made_point(idx, &targets);
                if live.is_none()
                    && let &[x, y] = &targets[..]
                {
                    self.count_coords(idx, [x, y], prop.of, chosen, scope);
                }
                if let (Some(live), Some(n)) = (live, ty.prop_index("numDimensions")) {
                    let s = self.slot(idx, n);
                    self.set_source(s, BuiltSource::Alias(live));
                }
            }
            // A list prop of one cell an entry (`$s.values`, `$l.numbers`)
            // shows as a list of its entries, not its first.
            // So does a point's `xs`, its coordinates as a list (#2989).
            (target, Some(prop))
                if !entries
                    && (prop.sel.is_list_parts()
                        || matches!(target, Resolved::Comp(c)
                            if self.value_list_width(c, prop.sel) == Some(1))) =>
            {
                let comp = match &target {
                    Resolved::Comp(c) => Some(*c),
                    _ => None,
                };
                // A point's coordinates whose count follows a value (#2989):
                // each it can have, live as many as it has.
                let coords = self.live_coords(&target, prop, plan, scope)?;
                let (mut targets, counted) = match coords {
                    Some((parts, live)) => (parts, Some(live)),
                    None => (
                        self.port_targets(target, Some(prop), plan, None, scope)?,
                        None,
                    ),
                };
                let shown_live = comp.and_then(|c| self.components.shape(c).live_of(prop.sel));
                // A counted list of none (an answer's response before it
                // records one) is one missing entry, live or not.
                if targets.is_empty()
                    && matches!(shown_live, Some(crate::components::Live::Counted { .. }))
                {
                    targets.push(self.missing_slot());
                }
                let live = match shown_live {
                    Some(crate::components::Live::Prop(i)) => comp.map(|c| self.slot(c, i)),
                    // How many of its entries hold a value: each 1 or 0.
                    Some(crate::components::Live::Counted { unsubmitted }) => {
                        let mut count = None;
                        for &t in &targets {
                            let held = self.op_slot(OpSpec::IsFinite, &[t], scope);
                            count = Some(match count {
                                None => held,
                                Some(n) => self.op_slot(OpSpec::Add, &[n, held], scope),
                            });
                        }
                        // A blank until the first submission.
                        match (count, unsubmitted) {
                            (Some(n), Some(pi)) if let Some(c) = comp => {
                                let one = self.const_slot(1.0);
                                let subs = self.slot(c, pi);
                                // None yet, the count missing before any.
                                let some = self.op_slot(OpSpec::Le, &[one, subs], scope);
                                let none = self.op_slot(OpSpec::Not, &[some], scope);
                                Some(self.op_slot(OpSpec::Add, &[n, none], scope))
                            }
                            (count, _) => count,
                        }
                    }
                    None => counted,
                };
                // Read bare, none chosen shows as one blank.
                let live = match live {
                    Some(n) if bare_list.is_some() => {
                        let one = self.const_slot(1.0);
                        Some(self.op_slot(OpSpec::Max, &[n, one], scope))
                    }
                    live => live,
                };
                let role = match self.compiled.plans.boolean_refs.contains(&plan) {
                    true => Some(Role::BooleanValue),
                    false => prop.of.shows_as(prop.sel),
                };
                self.place_value_list(idx, role, &targets, live, scope);
            }
            (target, Some(prop)) => {
                // A prop its element types, of an element planning decided
                // reads as a boolean (an answer's `submitted`, #3706).
                let credit_digits = match &target {
                    Resolved::Comp(c) => self.components.component_type[c.index()]
                        .credit_digits(prop.sel)
                        .map(|digits| (*c, digits)),
                    _ => None,
                };
                // The component whose property it is; an entry has its own
                // settings first (LISTS-1.5).
                let owner = match &target {
                    // Not a count, as planning's `owner_setting` has it.
                    Resolved::Comp(c) if !entries && !prop.of.prop_is_integer(&prop.name()) => {
                        Some(*c)
                    }
                    _ => None,
                };
                // Or an entry of a list that decides its entries are
                // booleans (a sort's).
                let boolean = match &target {
                    Resolved::Comp(c) => {
                        prop.of.prop_by_element(prop.sel)
                            && self.plan_of(*c).and_then(|p| p.reads_as)
                                == Some(Role::BooleanValue.ty())
                            || entries
                                && prop.sel == PropSel::At(PropAt::List)
                                && self.components.shape(*c).own
                                    == Some(crate::components::EntryKind::Boolean)
                    }
                    _ => false,
                } || self.compiled.plans.boolean_refs.contains(&plan);
                // A label's value, shown, is drawn as the label is: its math
                // typeset (#4375), as the current core makes a label of it.
                let label_value = match &target {
                    Resolved::Comp(c)
                        if crate::components::containers::label::value_drawn_as_label(
                            self.components.component_type[c.index()],
                            &prop.name(),
                        ) =>
                    {
                        Some(*c)
                    }
                    _ => None,
                };
                let mut targets = self.port_targets(target, Some(prop), plan, Some(1), scope)?;
                // A list prop of no entries (a multivariate sample's
                // `means` with no categories) names no cell (#3913).
                if targets.is_empty() {
                    targets.push(self.missing_slot());
                }
                // A prop that stands for an expression (a math's `value`)
                // shows the expression where it holds one, as math text
                // reads it (ADR 0038).
                // A math lowered to numbers shows its text as written.
                let shown = self.expr_target(targets[0]);
                if let Some(expr) = shown.or_else(|| self.lowered_form(targets[0], scope)) {
                    targets[0] = expr;
                }
                // A string id shows as a text, a math cell as a math; a
                // derived prop's operator says, made just now (ADR 0127).
                let held = match prop.sel.derived() {
                    Some((op, _)) => match crate::components::derived::holds(op) {
                        2 => ValueType::Text,
                        1 => ValueType::Math,
                        _ => ValueType::Number,
                    },
                    None => match self.value_type(targets[0]) {
                        // A text its type declares, held as a constant
                        // (the label of a point a list makes, which has
                        // none: LISTS-1.4, #2984), is a text.
                        ValueType::Number
                            if prop.sel.parts().is_empty()
                                && prop
                                    .of
                                    .prop_type(&prop.name())
                                    .and_then(|t| t.held_as_text())
                                    == Some(true) =>
                        {
                            ValueType::Text
                        }
                        held => held,
                    },
                };
                // A number its type declares a math (a circle's radius, a
                // list operator's entry) shows as a math of it, as the
                // current core makes one (CORE-REQUESTS row 117).
                let as_math = held == ValueType::Number && prop.of.declares_math(prop.sel);
                // A derived prop its operator makes a boolean of (a sum's
                // `isNumber`, #2987) shows as one.
                let derived_boolean = prop.sel.derived().is_some()
                    && crate::components::derived::derived_boolean(prop.of, &prop.name());
                // A text or LaTeX after the prop is a text, whatever the
                // prop shows as (a boolean entry's `text`, #4378).
                let then = self.compiled.plans.refs[plan.index()].then;
                let component_type = match prop.of.shows_as(prop.sel) {
                    _ if let Some(then) = then => then.role().ty(),
                    Some(role) => role.ty(),
                    None if boolean || derived_boolean => Role::BooleanValue.ty(),
                    None if held == ValueType::Text => Role::TextValue.ty(),
                    None if held == ValueType::Math || as_math => Role::MathValue.ty(),
                    None => Role::Value.ty(),
                };
                let value = component_type.scalar_prop().expect("a value");
                self.components.component_type[idx.index()] = component_type;
                self.allocate_value_slots(idx, component_type);
                let s = self.slot(idx, value);
                // A number that is no number, a segment's length over a
                // coordinate `a`, is its math (ADR 0139), as the compile
                // graph's stamp makes it.
                let source = if as_math && component_type == Role::MathValue.ty() {
                    self.op_source(
                        OpSpec::Sym(SymKind::NumberAsMath {
                            writes: false,
                            symbolic: true,
                        }),
                        &[targets[0]],
                    )
                } else {
                    BuiltSource::Alias(targets[0])
                };
                self.set_source(s, source);
                if let Some(label) = label_value
                    && then.is_none()
                {
                    self.components.referent[idx.index()] = label;
                    self.components.shown_as_value.insert(idx);
                }
                // An answer's credit shows the digits the answer asks
                // (`displayDigitsForCreditAchieved`, #3760).
                if let Some((answer, digits)) = credit_digits
                    && let Some(pi) = component_type.prop_index("displayDigits")
                {
                    let from = self.slot(answer, digits);
                    let s = self.slot(idx, pi);
                    self.set_source(s, BuiltSource::Alias(from));
                } else if let Some(owner) = owner {
                    // Its owner's display settings, as the view reads them
                    // through it, so a copy of it holds them
                    // (PROPERTIES-1.1, #4418), as the compile graph has it.
                    self.owner_settings(idx, owner);
                }
                self.place_in_graph(idx, plan, scope);
            }
            (target, None) => {
                // What a select picks, shown by a bare reference to the
                // select, is hidden with the select too (INHERITANCE-2.4,
                // #3897).
                // An entry of it (`$s[1]`) is a part of it, shown.
                let node = self.compiled.plans.refs[plan.index()].node;
                let picked_from = match &target {
                    Resolved::Iter(c, _)
                        if self.comp_choice.contains_key(c)
                            && (node == NodeId::NONE
                                || !self.compiled.dast.macro_ends_in_index(node)) =>
                    {
                        Some(*c)
                    }
                    _ => None,
                };
                let mut referent = self.single_component(target, plan)?;
                // A group of one left uncopied is the one it holds
                // (NAMES-1.3, #5517), as the template graph has it.
                while self.components.component_type[referent.index()].plays(Role::Group)
                    && let [one] = self.shown_child_comps(referent)[..]
                {
                    referent = one;
                }
                let component_type = self.components.component_type[referent.index()];
                // What a bare reference to it reads as: its type's, else
                // what planning decided of it (an answer's submitted
                // response, #4016).
                let (reads_as, several) = match self.plan_of(referent) {
                    Some(plan) => (
                        component_type.reads_as().or(plan.reads_as),
                        plan.several_responses,
                    ),
                    None => (component_type.reads_as(), false),
                };
                if several && !through_iteration {
                    let name = self.components.name[referent.index()];
                    return Err(Error::SeveralResponses(
                        self.compiled.dast.strings.get(name).trim().to_string(),
                    ));
                }
                // Its value is no copy of it (REFERENCES-1.3).
                if component_type.def().flags.not_extendable
                    && (through_iteration || reads_as.is_none())
                {
                    return Err(Error::BannedFor {
                        reason: "names",
                        message: format!(
                            "copying a whole <{}>: reference its interface names instead",
                            component_type.tag()
                        ),
                    });
                }
                // A type a bare reference reads as a value (an award's,
                // whether it was awarded) is no copy of it.
                // So is a list over a value in an iteration or a pick: its
                // items are made from its count, which a copy has none of
                // (#4531).
                // Only what a reader works is itself through an iteration:
                // a label there reads as its text still (INHERITANCE-1.9,
                // #5817).
                let through_iteration = through_iteration
                    && component_type.def().item.is_none()
                    && (reads_as.is_none() || component_type.reader_works());
                let read_as_value = !through_iteration && reads_as.is_some();
                // A bare `$c` of a collect shows copies of what it gathers,
                // made once the collect is expanded (CORE-REQUESTS row 97).
                if component_type.gathers() && !component_type.copyable() && !read_as_value {
                    self.copy_into(idx, referent);
                    self.collect_copies.push((idx, referent, scope));
                    return Ok(());
                }
                if !component_type.copyable() && !read_as_value {
                    return Err(Error::UncopyableType(component_type.tag().into()));
                }
                // A bare reference to an input is its value (ADR 0025):
                // `$mi` is a math, not a second input. Through an
                // iteration (`$r[1]`) it is the input, as the current
                // core has it (REFERENCES-1.3).
                if let (false, Some(as_type)) = (through_iteration, reads_as) {
                    self.value_copy_into(idx, referent, as_type);
                    return Ok(());
                }
                // A list of a repeat's or a collect's points shows as the
                // list of those points, as many as it has (ADR 0091,
                // #5629).
                if component_type.lists_iterations_points() {
                    let targets = self.iteration_point_targets(referent);
                    let live = component_type
                        .count_prop()
                        .map(|pi| self.slot(referent, pi));
                    self.place_point_list(idx, &targets, live, scope);
                    return Ok(());
                }
                self.copy_into(idx, referent);
                // A copy of an iteration's item, which no source writes, is
                // the value it holds.
                if self.is_an_item(referent) {
                    self.place_in_graph(idx, plan, scope);
                }
                self.held_where_placed(idx);
                if let Some(choice) = picked_from {
                    self.hidden_with_choice(idx, choice, scope);
                }
                // A copy of a list has rows of its own over its entries.
                self.rows_of(idx, &[], &[]);
                self.rows_placed_as(idx, referent);
                if component_type.holds_list_points()
                    && self.components.child_count[idx.index()] == 0
                {
                    self.point_copies.push((idx, referent, scope));
                }
            }
        }
        Ok(())
    }

    /// The coordinate slots of the points list `list`, a list of a
    /// repeat's or a collect's points, holds, in order: two each.
    fn iteration_point_targets(&self, list: CompIdx) -> Vec<SlotId> {
        let mut targets = Vec::new();
        let mut todo: Vec<CompIdx> = self.comp_children(list);
        todo.reverse();
        while let Some(k) = todo.pop() {
            let ty = self.components.component_type[k.index()];
            match (ty.prop_index("x"), ty.prop_index("y")) {
                (Some(x), Some(y)) => {
                    targets.push(self.slot(k, x));
                    targets.push(self.slot(k, y));
                }
                _ => {
                    let mut more = self.comp_children(k);
                    more.reverse();
                    todo.extend(more);
                }
            }
        }
        targets
    }

    /// The components among the children of `c`, in order.
    fn comp_children(&self, c: CompIdx) -> Vec<CompIdx> {
        let s = self.components.child_start[c.index()] as usize;
        let n = self.components.child_count[c.index()] as usize;
        self.components.child_list[s..s + n]
            .iter()
            .filter_map(|e| e.as_comp())
            .collect()
    }

    /// Copy `idx` that a bare reference makes, fixed where its source is
    /// and also where it sits is: held where its nearest container that has
    /// `fixed` or `fixLocation` holds it, always or while a value it is
    /// read from does (INHERITANCE-1.5, INHERITANCE-1.6, #5802).
    pub(super) fn held_where_placed(&mut self, idx: CompIdx) {
        let ty = self.components.component_type[idx.index()];
        for k in 0..crate::components::DISABLED {
            let Some(pi) = ty
                .hold_prop(k)
                .filter(|&pi| pi < self.slots().n_public(idx))
            else {
                continue;
            };
            // The nearest container that has the flag, as planned.
            let mut at = self.components.parent[idx.index()];
            let mut source = None;
            while at != CompIdx::NONE {
                let up = self.components.component_type[at.index()];
                // One a reference made has no plan: it is held where it sits
                // too.
                let planned = up
                    .hold_prop(k)
                    .and_then(|ci| self.plan_of(at)?.props.get(ci));
                if let Some(planned) = planned {
                    source = match planned {
                        Source::Leaf(Leaf::Const(v)) => {
                            (*v != 0.0 && !v.is_nan()).then_some(BuiltSource::Const(1.0))
                        }
                        _ => {
                            let ci = up.hold_prop(k).expect("the flag planned");
                            let (own, around) =
                                (self.components.referent[idx.index()], self.slot(at, ci));
                            let scope = self.components.scope[idx.index()];
                            let own = self.slot(own, pi);
                            let own = self.op_slot(OpSpec::Truthy, &[own], scope);
                            let around = self.op_slot(OpSpec::Truthy, &[around], scope);
                            Some(self.op_source(OpSpec::Max, &[own, around]))
                        }
                    };
                    break;
                }
                at = self.components.parent[at.index()];
            }
            if let Some(source) = source {
                let s = self.slot(idx, pi);
                self.set_source(s, source);
            }
        }
    }

    /// Copy `idx` of what choice `choice` picks hidden by the choice's
    /// `hide` too, beside its own.
    fn hidden_with_choice(&mut self, idx: CompIdx, choice: CompIdx, scope: ScopeId) {
        let ty = self.components.component_type[idx.index()];
        let of = self.components.component_type[choice.index()];
        let (Some(pi), Some(ci)) = (ty.prop_index("hide"), of.prop_index("hide")) else {
            return;
        };
        let by_choice = self.slot(choice, ci);
        let s = self.slot(idx, pi);
        // A `hide` that is a value from the start (written, or not: NaN)
        // is read here, not by its slot, which a choice in `<setup>` gives
        // no cell: hidden, or nothing added.
        if let BuiltSource::Const(v) | BuiltSource::Given(v) = self.sources[by_choice.index()] {
            if v != 0.0 && !v.is_nan() {
                self.set_source(s, BuiltSource::Const(1.0));
            }
            return;
        }
        let own = self.slot(self.components.referent[idx.index()], pi);
        let own = self.op_slot(OpSpec::Truthy, &[own], scope);
        let by_choice = self.op_slot(OpSpec::Truthy, &[by_choice], scope);
        let source = self.op_source(OpSpec::Max, &[own, by_choice]);
        self.set_source(s, source);
    }

    /// How many cells an entry of list prop `sel` of `c` is (a list's,
    /// a named sequence's); None for a prop that is no list.
    fn value_list_width(&self, c: CompIdx, sel: PropSel) -> Option<usize> {
        let shape = self.components.shape(c);
        // A capped list's live length is a cell: what is past it is no
        // entry, which a made list of its cells would show. So is a choice
        // input's places chosen (`numSelectedIndices`), its list among them,
        // and an answer's responses; a choice input's `choiceTexts` is one
        // per choice.
        let index_type = matches!(
            shape.ty.response(),
            Some(crate::components::ResponseKind::Index(_))
        );
        let full_sequence =
            matches!(sel, PropSel::At(PropAt::Sequence(i)) if shape.sequence_is_full(i));
        // A list with a live length of its own shows as a capped list of
        // its entries, live as long as it is (ADR 0041 decision 2).
        let live = shape.live_of(sel).is_some();
        if shape.ty.scored().is_some() && !live {
            return None;
        }
        if !live
            && (index_type && !full_sequence
                || !shape.hide_slots(self.slots().n_public(c)).is_empty())
        {
            return None;
        }
        match sel {
            PropSel::At(PropAt::List) => Some(shape.width()),
            PropSel::At(PropAt::Sequence(i)) => Some(shape.sequence_width(i)),
            _ => None,
        }
    }

    /// Make `idx`, a `$ref` child naming a list prop of one cell an entry,
    /// a typed list of the value its entries hold, each entry aliasing
    /// one of `targets`, with rows of its own; its table props the
    /// missing value.
    fn place_value_list(
        &mut self,
        idx: CompIdx,
        role: Option<Role>,
        targets: &[SlotId],
        live: Option<SlotId>,
        scope: ScopeId,
    ) {
        let ty = value_list_type(role, targets.first().map(|&t| self.value_type(t)));
        let ty = if live.is_some() {
            capped_list_type(ty)
        } else {
            ty
        };
        let shape = crate::components::ListShape::new(ty, None);
        let n_table = ty.prop_defs().len();
        let n = n_table + shape.list_props(targets.len());
        self.components.component_type[idx.index()] = ty;
        self.n_public[idx.index()] = n as u32;
        self.allocate_slots(idx, n);
        let missing = self.missing_slot();
        for pi in 0..n {
            let s = self.slot(idx, pi);
            self.set_source(s, BuiltSource::Alias(missing));
        }
        for (k, &t) in targets.iter().enumerate() {
            if let Some(pi) = shape.list_slot(n, k + 1, 0) {
                let s = self.slot(idx, pi);
                self.set_source(s, BuiltSource::Alias(t));
            }
        }
        match live {
            // Capped: as long as the referent's live length, each entry's
            // row hidden past it (ADR 0041 decision 2).
            Some(live) => {
                if let Some(pi) = ty.live_len() {
                    let s = self.slot(idx, pi);
                    self.set_source(s, BuiltSource::Alias(live));
                }
                for (k, pi) in shape.hide_slots(n).enumerate() {
                    let at = self.const_slot((k + 1) as f64);
                    let past = self.op_slot(OpSpec::Lt, &[live, at], scope);
                    let s = self.slot(idx, pi);
                    self.set_source(s, BuiltSource::Alias(past));
                }
            }
            None => {
                for pi in shape.hide_slots(n) {
                    let s = self.slot(idx, pi);
                    self.set_source(s, BuiltSource::Const(0.0));
                }
            }
        }
        self.rows_of(idx, &[], &[]);
    }

    /// Whether `prop` of `target` is in a list whose entries are points,
    /// two cells each: its type's, or the element's own (a `<sort>` of
    /// points).
    fn lists_points(&self, target: &Resolved, prop: RefProp) -> bool {
        prop.of.lists_points()
            || matches!(target, Resolved::Comp(c) if self.components.shape(*c).lists_points())
    }

    /// The `valueAnchors` of the graph that draws component `idx`, a value
    /// a reference makes: the one it is in, in groups and conditionals of
    /// it too; none where it keeps none. And which iteration (from 1) of a
    /// repeat of the graph it is made in, in `scope`; 1 in none, and one
    /// number for all in a repeat in a repeat.
    fn value_anchors_over(&self, idx: CompIdx, scope: ScopeId) -> Option<(SlotId, u32)> {
        let mut iteration = None;
        let mut at = self.components.parent[idx.index()];
        while at != CompIdx::NONE {
            let inst = self.comp_instance[at.index()];
            if !inst.is_none() {
                let inst = self.instances[inst.index()];
                let tpl = &self.compiled.plans.templates[inst.template.index()];
                if let Some(list) = tpl.value_anchors(inst.elem) {
                    return Some((self.slot(at, list), iteration.unwrap_or(1)));
                }
            }
            if self.components.component_type[at.index()].repeats_values() {
                // Of a repeat in a repeat, a number for each pair of their
                // iterations that no change in how many either has moves.
                let here = self.iteration_of(at, scope)?;
                iteration = Some(match iteration {
                    None => here,
                    Some(within) => paired(within, here)?,
                });
            } else if !self.components.component_type[at.index()].holds_values_once() {
                return None;
            }
            at = self.components.parent[at.index()];
        }
        None
    }

    /// Give value `idx` the display settings of `owner`, whose property it
    /// is, as the compile graph has it (PROPERTIES-1.1).
    fn owner_settings(&mut self, idx: CompIdx, owner: CompIdx) {
        let component_type = self.components.component_type[idx.index()];
        let owner_ty = self.components.component_type[owner.index()];
        for name in crate::document::DISPLAY_SETTINGS {
            let (Some(pi), Some(oi)) = (component_type.prop_index(name), owner_ty.prop_index(name))
            else {
                continue;
            };
            if pi >= self.slots().n_public(idx) || oi >= self.slots().n_public(owner) {
                continue;
            }
            let (s, from) = (self.slot(idx, pi), self.slot(owner, oi));
            self.set_source(s, BuiltSource::Alias(from));
        }
    }

    /// Where value `idx`, which reference `plan` makes in `scope`, is drawn
    /// when it is in a graph: the graph keeps it (graph.anchor), as the
    /// compile graph has it.
    fn place_in_graph(&mut self, idx: CompIdx, plan: RefId, scope: ScopeId) {
        let component_type = self.components.component_type[idx.index()];
        if let (Some(x), Some(y)) = (
            component_type.prop_index("anchorX"),
            component_type.prop_index("anchorY"),
        ) && let Some(&k) = self.compiled.plans.value_places.get(&plan)
            && let Some((list, iteration)) = self.value_anchors_over(idx, scope)
        {
            // Of a repeat of the graph, another in each iteration: after
            // every place of the iterations before.
            let places = self.compiled.plans.value_places.len() as u32;
            let k = f64::from(k) + f64::from(iteration - 1) * f64::from(places);
            let k = self.const_slot(k);
            let source = self.op_source(OpSpec::Sym(SymKind::RowAnchor), &[list, k]);
            let sx = self.slot(idx, x);
            self.set_source(sx, source);
            let sy = self.slot(idx, y);
            self.set_source(sy, BuiltSource::VecOut(sx, 1));
        }
    }

    /// Which iteration (from 1) of repeat `repeat` scope `s` is in.
    fn iteration_of(&self, repeat: CompIdx, mut s: ScopeId) -> Option<u32> {
        while s != ScopeId::NONE {
            if self.scope_repeat.get(s.index()) == Some(&repeat) {
                return Some(self.scopes[s].2);
            }
            s = self.scopes[s].0;
        }
        None
    }

    /// Make `idx`, a `$ref` child naming a list of points whole, a
    /// `<pointList>` of them: each entry's two cells aliasing two of
    /// `targets`, with rows of its own; its table props the missing value.
    /// With a `live` length, a capped one, each row past it hidden (a
    /// cobweb's `vertices`).
    fn place_point_list(
        &mut self,
        idx: CompIdx,
        targets: &[SlotId],
        live: Option<SlotId>,
        scope: ScopeId,
    ) {
        let ty = match live {
            Some(_) => Role::CappedPointValues.ty(),
            None => Role::PointValues.ty(),
        };
        let shape = crate::components::ListShape::new(ty, None);
        let n_table = ty.prop_defs().len();
        let n = n_table + shape.list_props(targets.len() / 2);
        self.components.component_type[idx.index()] = ty;
        self.n_public[idx.index()] = n as u32;
        self.allocate_slots(idx, n);
        let missing = self.missing_slot();
        for pi in 0..n {
            let s = self.slot(idx, pi);
            self.set_source(s, BuiltSource::Alias(missing));
        }
        for (k, pair) in targets.chunks(2).enumerate() {
            for (j, &t) in pair.iter().enumerate() {
                if let Some(pi) = shape.list_slot(n, k + 1, j) {
                    let s = self.slot(idx, pi);
                    self.set_source(s, BuiltSource::Alias(t));
                }
            }
        }
        if let Some(live) = live {
            if let Some(pi) = ty.live_len() {
                let s = self.slot(idx, pi);
                self.set_source(s, BuiltSource::Alias(live));
            }
            for (k, pi) in shape.hide_slots(n).enumerate() {
                let at = self.const_slot((k + 1) as f64);
                let past = self.op_slot(OpSpec::Lt, &[live, at], scope);
                let s = self.slot(idx, pi);
                self.set_source(s, BuiltSource::Alias(past));
            }
        }
        self.rows_of(idx, &[], &[]);
    }

    /// The plan of the template element component `c` was stamped from;
    /// None for a component the build made itself.
    fn plan_of(&self, c: CompIdx) -> Option<&crate::compile::ir::ElemPlan> {
        let i = *self.comp_instance.get(c.index())?;
        if i == InstanceId::NONE {
            return None;
        }
        let inst = self.instances.get(i.index())?;
        Some(self.compiled.plans.templates[inst.template.index()].plan(inst.elem))
    }

    /// Whether `c` is an element no source writes: an iteration's item or
    /// its index.
    fn is_an_item(&self, c: CompIdx) -> bool {
        let inst = (self.comp_instance.get(c.index())).filter(|&&i| i != InstanceId::NONE);
        inst.and_then(|i| self.instances.get(i.index()))
            .is_some_and(|inst| {
                let tpl = &self.compiled.plans.templates[inst.template.index()];
                tpl.row(inst.elem).node == NodeId::NONE
            })
    }

    /// Make `idx` an `as_type` holding `referent`'s value: each
    /// of its props aliases the referent's prop of the same name (a math's
    /// `value` and `expr` from a mathInput's), its default prop the
    /// referent's (a text's `value` a choice input's `selectedValue`), and
    /// one the referent lacks is its setting's default where the document
    /// reads it, else the missing value.
    fn value_copy_into(&mut self, idx: CompIdx, referent: CompIdx, as_type: ComponentType) {
        self.components.component_type[idx.index()] = as_type;
        self.components.referent[idx.index()] = referent;
        self.note_answer_value(idx, referent);
        let defs = as_type.prop_defs();
        let rt = self.components.component_type[referent.index()];
        self.n_public[idx.index()] = defs.len() as u32;
        self.allocate_slots(idx, defs.len());
        for (pi, def) in defs.iter().enumerate() {
            let s = self.slot(idx, pi);
            let source = match rt
                .value_alias(as_type, def.name)
                .and_then(|n| rt.prop_index(n))
            {
                Some(rp) if rp < self.slots().n_public(referent) => {
                    BuiltSource::Alias(self.slot(referent, rp))
                }
                // Only an input's: a hidden label's text is hidden with it.
                _ => match (self.compiled.plans.value_defaults)
                    .get(&(as_type, def.name))
                    .filter(|_| rt.is_input())
                {
                    Some(&v) => BuiltSource::Const(v),
                    None => BuiltSource::Alias(self.missing_slot()),
                },
            };
            self.set_source(s, source);
        }
    }

    /// Make `idx` a copy of `referent`: same type, every slot aliased.
    pub(in crate::build) fn copy_into(&mut self, idx: CompIdx, referent: CompIdx) {
        let component_type = self.components.component_type[referent.index()];
        self.components.component_type[idx.index()] = component_type;
        self.components.referent[idx.index()] = referent;
        if self.math_refs.contains(&referent) {
            self.math_refs.insert(idx);
        }
        let n = self.slots().n_public(referent);
        self.n_public[idx.index()] = self.n_public[referent.index()];
        if let Some(own) = self.components.shape(referent).own {
            self.components.own_entries.insert(idx, own);
        }
        self.allocate_slots(idx, n);
        for pi in 0..n {
            let s = self.slot(idx, pi);
            let from = self.slot(referent, pi);
            // A math or a text the referent holds, held as such past what
            // its template types (a list copy's entries, read through a
            // conditional's interface: "0, 1" for "1, 2").
            if pi >= component_type.prop_defs().len()
                && let kind @ (ValueType::Math | ValueType::Text) = self.value_type(from)
            {
                self.typed_slots.push((s, kind));
            }
            self.set_source(s, BuiltSource::Alias(from));
        }
    }

    /// The coordinate slots of each item of a list prop a plan names
    /// (`$l.points`, `$pg.vertices`), trimmed to the live item count.
    pub(in crate::build) fn resolve_items(
        &mut self,
        plan: RefId,
        scope: ScopeId,
    ) -> Result<Vec<[SlotId; 2]>> {
        let (target, prop) = self.resolve(plan, scope)?;
        // An index past the count names no items.
        if matches!(target, Resolved::Missing) {
            return Ok(Vec::new());
        }
        // An entry of a list is no list.
        if !self.compiled.plans.refs[plan.index()].entries.is_empty() {
            return Err(Error::PathTooDeep(self.compiled.ref_display(plan)));
        }
        let comp = self.single_component(target, plan)?;
        let component_type = self.components.component_type[comp.index()];
        let prop = prop.ok_or_else(|| Error::PathTooDeep(self.compiled.ref_display(plan)))?;
        // A list: the points the element holds.
        let sel = prop.sel_on(component_type);
        if sel == Some(PropSel::At(PropAt::List)) {
            let n = self.slots().n_public(comp);
            let shape = self.components.shape(comp);
            let items = (1..=shape.list_len(n))
                .map(|k| {
                    let at = |j| self.slot(comp, shape.list_slot(n, k, j).unwrap());
                    [at(0), at(1)]
                })
                .collect();
            return Ok(items);
        }
        // A sequence of points (a curve's control vectors): each entry's
        // two cells in turn.
        if let Some(PropSel::At(PropAt::Sequence(i))) = sel {
            let shape = self.components.shape(comp);
            if shape.sequence_width(i) == 2 {
                let n = self.slots().n_public(comp);
                let slots: Vec<usize> = shape.sequence_slots(n, i).collect();
                return Ok(slots
                    .chunks_exact(2)
                    .map(|xy| [self.slot(comp, xy[0]), self.slot(comp, xy[1])])
                    .collect());
            }
        }
        if sel != Some(PropSel::TableList) {
            return Err(Error::UnknownProp {
                name: self.slots().comp_label(comp),
                tag: component_type.tag().into(),
                prop: prop.name().into_owned(),
            });
        }
        let items = component_type
            .table_point_positions()
            .iter()
            .map(|&[x, y]| [self.slot(comp, x as usize), self.slot(comp, y as usize)])
            .collect();
        Ok(items)
    }

    /// Give a point list its children: one synthesized point per item of
    /// the list prop it extends, or copies of the children of the point
    /// list it is a copy of.
    pub(in crate::build) fn expand_pointlist(&mut self, comp: CompIdx) -> Result<()> {
        let inst = self.instances[self.comp_instance[comp.index()].index()];
        let tpl = &self.compiled.plans.templates[inst.template.index()];
        let plan = tpl.plan(inst.elem);
        let mut kids = Vec::new();
        match (plan.from, plan.extend) {
            (Some(from), _) => {
                let of = self.compiled.plans.refs[from.index()].prop.map(|rp| rp.of);
                let items = self.resolve_items(from, inst.scope)?;
                for [x, y] in items {
                    let pt = self.listed_point(comp, [x, y], inst.scope);
                    if let Some(of) = of {
                        self.count_coords(pt, [x, y], of, false, inst.scope);
                    }
                    kids.push(ChildEntry::comp(pt));
                }
            }
            (_, Some(p)) => {
                let (target, _) = self.resolve(p, inst.scope)?;
                // An index past the count copies nothing.
                let referent = match target {
                    Resolved::Missing => CompIdx::NONE,
                    // The points of whichever an index from a value names,
                    // by their coordinates.
                    target @ Resolved::Chosen { .. } => {
                        if let Some(w) = self.extended_component(target, p, inst.scope)? {
                            let (shape, n) = (self.components.shape(w), self.slots().n_public(w));
                            for k in 1..=shape.list_len(n) {
                                let at = |j| shape.list_slot(n, k, j).map(|pi| self.slot(w, pi));
                                if let (Some(x), Some(y)) = (at(0), at(1)) {
                                    let pt = self.listed_point(comp, [x, y], inst.scope);
                                    kids.push(ChildEntry::comp(pt));
                                }
                            }
                        }
                        self.set_children(comp, &kids);
                        return Ok(());
                    }
                    target => self.single_component(target, p)?,
                };
                kids = self.children_copied(comp, referent, inst.scope);
            }
            _ => {}
        }
        self.set_children(comp, &kids);
        Ok(())
    }

    /// A point list's child `(x, y)`, made for `comp`.
    fn listed_point(&mut self, comp: CompIdx, xy: [SlotId; 2], scope: ScopeId) -> CompIdx {
        let ty = Role::ListPoint.ty();
        let n = ty.prop_defs().len();
        let pt = self.new_component(ty, StrId::NONE, comp, NodeId::NONE, scope, n);
        self.made_point(pt, &xy);
        pt
    }

    /// Copies of the children of `referent`, as `comp`'s.
    fn children_copied(
        &mut self,
        comp: CompIdx,
        referent: CompIdx,
        scope: ScopeId,
    ) -> Vec<ChildEntry> {
        if referent == CompIdx::NONE {
            return Vec::new();
        }
        let s = self.components.child_start[referent.index()] as usize;
        let n = self.components.child_count[referent.index()] as usize;
        let originals: Vec<CompIdx> = self.components.child_list[s..s + n]
            .iter()
            .filter_map(|e| e.as_comp())
            .collect();
        let copy = |orig| {
            let root = Role::Root.ty();
            let copy = self.new_component(root, StrId::NONE, comp, NodeId::NONE, scope, 0);
            self.copy_into(copy, orig);
            ChildEntry::comp(copy)
        };
        originals.into_iter().map(copy).collect()
    }

    /// [`Self::expand_collect`], unless it has begun: in its turn, or
    /// before it, where another gathers through one of its items.
    pub(in crate::build) fn expand_collect_once(&mut self, comp: CompIdx) -> Result<()> {
        if !self.collects_begun.insert(comp) {
            return Ok(());
        }
        self.expand_collect(comp)
            .inspect_err(|_| self.fail_at_comp(comp))
    }

    /// [`Self::expand_pointlist`], unless it is expanded: in its turn, or
    /// before it, where a collect gathers one of its points.
    pub(in crate::build) fn expand_pointlist_once(&mut self, comp: CompIdx) -> Result<()> {
        if !self.points_expanded.insert(comp) {
            return Ok(());
        }
        self.expand_pointlist(comp)
            .inspect_err(|_| self.fail_at_comp(comp))
    }

    /// Place component `c`, which a collect reached, where it is an
    /// indexed `$ref` child still to be placed, after what it names holds;
    /// its reference and scope, for one that is indexed
    /// (`Stamp::place_indexed`).
    fn place_indexed(&mut self, c: CompIdx) -> Result<Option<(RefId, ScopeId)>> {
        if let Some((plan, scope)) = self.indexed.remove(&c) {
            if self.waits_for_collects(plan, scope) {
                self.indexed.insert(c, (plan, scope));
                return Ok(None);
            }
            let placed = match self.resolve(plan, scope) {
                Ok((target, _)) => self
                    .place_held(&target)
                    .and_then(|()| self.place(c, plan, scope)),
                Err(e) => Err(e),
            };
            if let Err(e) = placed {
                self.fail_at(self.compiled.plans.refs[plan.index()].node);
                return Err(e);
            }
            self.indexed_placed.insert(c, (plan, scope));
        }
        Ok(self.indexed_placed.get(&c).copied())
    }

    /// Place the indexed `$ref` children under what a walk arrived at.
    fn place_held(&mut self, target: &Resolved) -> Result<()> {
        let mut todo = match target {
            Resolved::Missing => return Ok(()),
            Resolved::Comp(c) => vec![*c],
            Resolved::Iter(repeat, s) => self.iteration_components(*repeat, *s),
            Resolved::Chosen { items, .. } => {
                return items.iter().try_for_each(|item| self.place_held(item));
            }
        };
        while let Some(c) = todo.pop() {
            if c == CompIdx::NONE {
                continue;
            }
            self.place_indexed(c)?;
            todo.extend(self.child_comps(c));
        }
        Ok(())
    }

    /// The type a collect takes `c` for: its own, but a math for a
    /// reference to one that is held as a number or as a point, and for an
    /// entry of a reference to a list of them.
    pub(in crate::build) fn collected_as(&self, c: CompIdx) -> ComponentType {
        let ty = self.components.component_type[c.index()];
        let list = self.components.parent[c.index()];
        if (ty == Role::Value.ty() || ty.coords_positions().is_some())
            && (self.math_refs.contains(&c) || self.math_refs.contains(&list))
        {
            return Role::MathValue.ty();
        }
        ty
    }

    /// Whether a collect of numbers gathers `c`, a value taken for a `ty`: a
    /// number, or a math while its value is one (VALUES-1.8), which is kept in
    /// `present` under what names `c` in every build.
    fn gathers_as_number(&mut self, c: CompIdx, ty: ComponentType) -> Result<bool> {
        if ty.is_always_number() {
            return Ok(true);
        }
        let own = self.components.component_type[c.index()];
        let scope = self.components.scope[c.index()];
        // Coordinates are no number.
        if own.coords_positions().is_some() {
            return Ok(false);
        }
        // A copy that waits for the collects (`<math extend="$c[1]"/>`) has
        // no slots to read yet: placed now, what it names gathered first.
        let i = self.comp_instance[c.index()];
        if !i.is_none() && self.n_public[c.index()] == NONE {
            let done = std::mem::replace(&mut self.collects_done, true);
            let placed = self.place_list_copy(self.instances[i.index()], &mut Vec::new());
            self.collects_done = done;
            placed?;
        }
        let (held, none) = (self.value_slot(c), self.missing_slot());
        let inputs = match self.value_type(held) {
            ValueType::Math => [held, none, none],
            _ => [none, held, none],
        };
        let key = (scope, self.gathered_node(c));
        let open = self.counts.get(key.0, key.1) != 0;
        if !self.present.iter().any(|p| p.1 == key) {
            let is = self.op_slot(
                OpSpec::Sym(SymKind::MathIs { numeric: true }),
                &inputs,
                scope,
            );
            self.present.push((is, key, open));
        }
        Ok(open)
    }

    /// A node, past every one a document has, that names `c` in every build,
    /// with its scope: from where it stands, and the node above it that is
    /// written.
    fn gathered_node(&self, mut c: CompIdx) -> NodeId {
        use std::hash::Hasher;
        let mut hash = crate::fx::Fx::default();
        while c != CompIdx::NONE {
            let parent = self.components.parent[c.index()];
            let node = self.components.dast_node[c.index()];
            if node != NodeId::NONE || parent == CompIdx::NONE {
                hash.write_u32(node.get());
                break;
            }
            let at = (self.child_comps(parent).iter()).position(|&x| x == c);
            hash.write_usize(at.unwrap_or(usize::MAX));
            c = parent;
        }
        let bits = hash.finish();
        NodeId::new(0x4000_0000 | ((bits ^ (bits >> 32)) as u32 & 0x3fff_ffff))
    }

    /// `e` where it is of `component_type`, else its descendants that are
    /// ([`Self::collect_descendants`]). An indexed reference (`$l[$i]`) is
    /// placed first, and gathered while what it names exists (#5039).
    pub(in crate::build) fn descend(
        &mut self,
        e: CompIdx,
        wanted: Wanted,
        out: &mut Vec<CompIdx>,
    ) -> Result<()> {
        let indexed = self.place_indexed(e)?;
        let before = out.len();
        let ty = self.collected_as(e);
        if ty.gathered_by(wanted.ty) {
            if !wanted.numbers || self.gathers_as_number(e, ty)? {
                out.push(e);
            }
        } else if ty.collected_through() {
            self.collect_descendants(e, wanted, out)?;
            if out.len() > before {
                self.gather_in_case(e, before, out);
            }
        }
        if out.len() > before
            && let Some((plan, scope)) = indexed
        {
            let open = match self.present(plan, scope)? {
                Present::Never => false,
                Present::Always => true,
                Present::When(slot) => {
                    let key = (scope, self.compiled.plans.refs[plan.index()].node);
                    let open = self.counts.get(key.0, key.1) != 0;
                    if !self.present.iter().any(|p| p.1 == key) {
                        self.present.push((slot, key, open));
                    }
                    open
                }
            };
            if !open {
                out.truncate(before);
            }
        }
        Ok(())
    }

    /// Descendants of `c` of `component_type`, in document order, not
    /// recursing into a match, nor into a case that is not shown (#3848),
    /// each case that holds one kept in `gates`; and of a list whose length
    /// a value gives only the entries it has, the list kept in `lengths`.
    pub(in crate::build) fn collect_descendants(
        &mut self,
        c: CompIdx,
        wanted: Wanted,
        out: &mut Vec<CompIdx>,
    ) -> Result<()> {
        let first = out.len();
        let live = self.live_length_key(c);
        let paragraphs = self.writes_paragraphs(c, wanted.ty);
        let mut in_place = false;
        for e in self.child_comps(c) {
            // The value written of a setup's `<_parts>` comes right after it.
            let ty = |c: CompIdx| self.components.component_type[c.index()];
            let parts = (ty(e).is_defined_not_shown())
                .then(|| self.child_comps(e).into_iter().next())
                .flatten()
                .filter(|&p| ty(p).gathered_as_parts());
            if std::mem::replace(&mut in_place, parts.is_some()) {
                continue;
            }
            let e = parts.unwrap_or(e);
            // What `$v` shows of a repeat's item is gathered, not the item,
            // which is never drawn (ADR 0144).
            if crate::aggregate::AggregateTree::is_iteration_item(self, e) {
                continue;
            }
            if paragraphs {
                out.push(e);
                continue;
            }
            self.descend(e, wanted, out)?;
        }
        // Its rows are its entries, a place for each it might have.
        if let Some(key) = live
            && out.len() > first
        {
            let gathered = self.counts.get(key.0, key.1);
            if !self.lengths.iter().any(|l| l.key == key) {
                self.lengths.push(Length {
                    list: c,
                    prop: self.components.component_type[c.index()]
                        .live_len()
                        .expect("a list of a live length"),
                    key,
                    gathered,
                });
            }
            out.truncate(first + gathered as usize);
        }
        Ok(())
    }

    /// Keeps what was gathered in `case` from `before` on only while the
    /// case is shown, and the case in `gates`; nothing for a component that
    /// is no case.
    pub(in crate::build) fn gather_in_case(
        &mut self,
        case: CompIdx,
        before: usize,
        out: &mut Vec<CompIdx>,
    ) {
        let Some(scope) = self.case_scope(case) else {
            return;
        };
        let open = self.counts.gathers_through(scope);
        if !self.gates.iter().any(|g| g.scope == scope) {
            self.gates.push(Gate { case, scope, open });
        }
        if !open {
            out.truncate(before);
        }
    }

    /// What names list `c` in every build when a value gives how many
    /// entries it has: the scope and the element whose length it is, its
    /// own or that of the list it copies. None for one whose length is a
    /// literal, as the template graph has it (`live_length`).
    fn live_length_key(&self, c: CompIdx) -> Option<(ScopeId, NodeId)> {
        let live = self.components.component_type[c.index()].live_len()?;
        let mut s = self.slot(c, live);
        while let BuiltSource::Alias(of) = self.sources[s.index()] {
            s = of;
        }
        let of = self.slot_comp[s.index()];
        if of == CompIdx::NONE || self.comp_instance[of.index()].is_none() {
            return None;
        }
        let inst = self.instances[self.comp_instance[of.index()].index()];
        let tpl = &self.compiled.plans.templates[inst.template.index()];
        let literal = matches!(
            tpl.plan(inst.elem).props.get(self.slots().port_of(of, s)),
            Some(Source::Leaf(Leaf::Const(_)))
        );
        (!literal).then(|| (inst.scope, tpl.row(inst.elem).node))
    }

    /// The scope of what case `c` holds, or what the case it copies does;
    /// none for any other component.
    fn case_scope(&self, mut c: CompIdx) -> Option<ScopeId> {
        self.components.component_type[c.index()].gate_prop()?;
        loop {
            if let Some(&s) = self.case_scopes.get(&c) {
                return Some(s);
            }
            match self.components.referent[c.index()] {
                r if r == CompIdx::NONE || r == c => return None,
                r => c = r,
            }
        }
    }

    /// The template components of one iteration: children of the repeat
    /// created in that scope.
    pub(in crate::build) fn iteration_components(
        &self,
        repeat: CompIdx,
        scope: ScopeId,
    ) -> Vec<CompIdx> {
        let (s, n) = (
            self.components.child_start[repeat.index()] as usize,
            self.components.child_count[repeat.index()] as usize,
        );
        self.components.child_list[s..s + n]
            .iter()
            .filter_map(|e| e.as_comp())
            .filter(|&e| self.components.scope[e.index()] == scope)
            .collect()
    }

    /// Give a bare or cloned copy of a type with a list its slots, as many
    /// as its referent has, each an alias of the referent's; a referent that
    /// is such a copy itself is placed first. A copy whose referent is
    /// missing holds the missing value. `visiting` holds the copies being
    /// placed, so a loop of them is a cycle. False, placing nothing, for a
    /// copy that waits for the collects (`copies_gathered`), or of one,
    /// before they gather: it is placed after them.
    fn place_list_copy(&mut self, inst: Instance, visiting: &mut Vec<CompIdx>) -> Result<bool> {
        let tpl = &self.compiled.plans.templates[inst.template.index()];
        let (el, plan) = (tpl.row(inst.elem), tpl.plan(inst.elem));
        let (component_type, extend_plan, n_props) =
            (el.component_type, plan.extend, plan.props.len());
        // Not such a copy, or placed already.
        if plan.list != ListLen::AsReferent || self.n_public[inst.comp.index()] != NONE {
            return Ok(true);
        }
        if !self.collects_done
            && self
                .compiled
                .plans
                .copies_gathered(inst.template, inst.elem)
        {
            self.wait_for_collects(inst);
            return Ok(false);
        }
        if visiting.contains(&inst.comp) {
            return Err(Error::Cycle(self.slots().comp_label(inst.comp)));
        }
        let referent = match extend_plan {
            Some(p) => self.extend_referent(p, inst.scope, component_type)?,
            None => None,
        };
        let Some(referent) = referent else {
            self.n_public[inst.comp.index()] = component_type.prop_defs().len() as u32;
            self.allocate_slots(inst.comp, n_props);
            return Ok(true);
        };
        let ri = self.comp_instance[referent.index()];
        if !ri.is_none() || self.unsized_stand_ins.contains_key(&referent) {
            visiting.push(inst.comp);
            let placed = if ri.is_none() {
                self.size_stand_in(referent, visiting)?
            } else {
                let r = self.instances[ri.index()];
                self.place_list_copy(r, visiting)?
            };
            visiting.pop();
            if !placed {
                self.wait_for_collects(inst);
                return Ok(false);
            }
        }
        self.copy_into(inst.comp, referent);
        self.n_public[inst.comp.index()] = self.slots().n_public(referent) as u32;
        // An aggregate its plan keeps is left to the tree to wire
        // (`fill_aggregate`), never the referent's alias: a copy of a
        // numbered `<odeSystem>` takes its own number
        // (`number_list_copies`).
        let n = self.slots().n_public(referent).min(n_props);
        for pi in 0..n {
            let plan = &self.compiled.plans.templates[inst.template.index()]
                .plan(inst.elem)
                .props[pi];
            if matches!(plan, Source::Flow(Flow::Aggregate(_))) {
                let s = self.slot(inst.comp, pi);
                self.set_source(s, BuiltSource::Unset);
            }
        }
        if let Some(pi) = component_type.prop_index("expr")
            && pi < self.slots().n_public(referent)
        {
            let from = self.slot(referent, pi);
            let read = self.as_expr(from, inst.comp, pi, inst.scope);
            let s = self.slot(inst.comp, pi);
            self.set_source(s, BuiltSource::Alias(read));
        }
        // A flag written on the copy that holds it always is its own, not
        // its referent's (#4557).
        let n = self.slots().n_public(referent);
        for k in 0..crate::components::HOLD_PROPS.len() {
            let Some(pi) = component_type.hold_prop(k).filter(|&pi| pi < n) else {
                continue;
            };
            let tpl = &self.compiled.plans.templates[inst.template.index()];
            if matches!(tpl.plan(inst.elem).props.get(pi), Some(Source::Leaf(Leaf::Const(v))) if *v == 1.0)
            {
                let s = self.slot(inst.comp, pi);
                self.set_source(s, BuiltSource::Const(1.0));
            }
        }
        // A choice input's `inline` written on the copy, as `false`, is its
        // own (#3692).
        if let Some(v) = crate::components::own_copy_inline(component_type, |pi| {
            self.compiled.plans.templates[inst.template.index()]
                .plan(inst.elem)
                .props
                .get(pi)
                .cloned()
        }) && v.0 < n
        {
            let s = self.slot(inst.comp, v.0);
            self.set_source(s, BuiltSource::Const(v.1));
        }
        Ok(true)
    }

    /// Give each port of `comp`, a copy that waited for the collects,
    /// that reaches an anonymous constant (a collect's style, which a
    /// pruned build gives no slot) through slots of no template, that
    /// constant as its own. Its template slot would otherwise name the
    /// pooled constant's cell, which the template graph's walk, reading
    /// the collect's port, did not find live: dead for every reader of
    /// that constant (CORE-REQUESTS row 193).
    fn own_constants(&mut self, comp: CompIdx) {
        for pi in 0..self.slots().n_public(comp) {
            let s = self.slot(comp, pi);
            let mut at = s;
            let mut hops = 0;
            while let BuiltSource::Alias(next) = self.sources[at.index()] {
                at = next;
                hops += 1;
                if self.slots().template_slot(at).is_some() || hops > 64 {
                    break;
                }
            }
            if at != s
                && self.slot_comp[at.index()] == CompIdx::NONE
                && let BuiltSource::Const(v) = self.sources[at.index()]
            {
                self.set_source(s, BuiltSource::Const(v));
            }
        }
    }

    /// Copy `inst` waits for the collects (`place_list_copy`).
    fn wait_for_collects(&mut self, inst: Instance) {
        if !self.waiting.iter().any(|w| w.comp == inst.comp) {
            self.waiting.push(inst);
        }
    }

    /// Whether placeholder `plan` read in `scope` names a copy that waits
    /// for the collects: it is placed after that copy is. An error is left
    /// for its placing.
    fn waits_for_collects(&mut self, plan: RefId, scope: ScopeId) -> bool {
        let echo = self.compiled.plans.names_echo(plan);
        if self.waiting.is_empty() && !echo {
            return false;
        }
        let mut at = self.resolve(plan, scope);
        for _ in 0..64 {
            let Ok((Resolved::Comp(c), _)) = at else {
                return false;
            };
            if self.waiting.iter().any(|w| w.comp == c) {
                return true;
            }
            let i = self.comp_instance[c.index()];
            if !echo || i.is_none() {
                return false;
            }
            // An echo read through an extend of what a collect gathers.
            let inst = self.instances[i.index()];
            match self.compiled.plans.templates[inst.template.index()]
                .row(inst.elem)
                .extend
            {
                Some(q) if self.compiled.plans.names_gathered(q) => return true,
                Some(q) => at = self.resolve(q, inst.scope),
                None => return false,
            }
        }
        false
    }

    /// Place `$ref` child `c` now, where its turn is still to come and
    /// may come before what it waits on is: one with no index, waiting
    /// for no collect (`Stamp::place_early`).
    fn place_early(&mut self, c: CompIdx) -> Result<()> {
        let Some(at) = self.pending.iter().position(|p| p.0 == c && !p.3) else {
            return Ok(());
        };
        let (_, plan, scope, _) = self.pending[at];
        if self.waits_for_collects(plan, scope) {
            return Ok(());
        }
        self.pending.remove(at);
        self.place(c, plan, scope)
    }

    /// The component an `extend` plan names from `scope`, of the copy's
    /// own type: None for an index past the count, when the copy holds the
    /// missing value wherever it would inherit.
    fn extend_referent(
        &mut self,
        p: RefId,
        scope: ScopeId,
        component_type: ComponentType,
    ) -> Result<Option<CompIdx>> {
        let (target, _) = self.resolve(p, scope)?;
        let Some(referent) = self.extended_component(target, p, scope)? else {
            return Ok(None);
        };
        // An iteration holding one `$ref` (`<repeat>$m</repeat>`): that
        // component, placed now if its turn is still to come, so it has
        // the type it names, not the root's that stands in (#3811).
        self.place_early(referent)?;
        let rk = self.components.component_type[referent.index()];
        // A list over a value made from its tag's list holds its entries
        // (a copy of a list of points with pieces of its own, #4971).
        if !rk.same_tag_as(component_type) && rk.over_value() != Some(component_type) {
            // What a pick shows, a number where another option holds a math:
            // of the type they join at (CHOICES-1.5).
            if matches!(
                self.compiled.plans.refs[p.index()].steps.last(),
                Some(Step::Iface(..))
            ) && crate::components::types::is_a(rk, component_type)
            {
                return Ok(Some(self.shown_as(referent, component_type, p, scope)));
            }
            return Err(Error::ExtendTypeMismatch {
                referent: self.compiled.ref_written(p),
                referent_type: rk.tag().into(),
                component_type: component_type.tag().into(),
            });
        }
        Ok(Some(referent))
    }

    /// The referent of the `extend` component `c` is written with, where
    /// it is no copy of it (a point's props alias the referent's, so its
    /// `referent` is none): what an echo the element does not write reads
    /// through (ADR 0124, 0127), as the template walk's `echo_node` does.
    pub(in crate::build) fn written_extend_referent(&mut self, c: CompIdx) -> Option<CompIdx> {
        let i = *self.comp_instance.get(c.index())?;
        if i == InstanceId::NONE {
            return None;
        }
        let inst = *self.instances.get(i.index())?;
        let row = self.compiled.plans.templates[inst.template.index()].row(inst.elem);
        let (p, component_type) = (row.extend?, row.component_type);
        // A referent of another type is refused where the element is
        // built; here it echoes nothing.
        self.extend_referent(p, inst.scope, component_type)
            .ok()
            .flatten()
    }

    /// Whether component `c` is written as an extend or a copy of a
    /// property (`extend="$n.value"`).
    pub(in crate::build) fn extends_a_property(&self, c: CompIdx) -> bool {
        let instance = (self.comp_instance.get(c.index()).copied())
            .filter(|&i| i != InstanceId::NONE)
            .and_then(|i| self.instances.get(i.index()));
        instance.is_some_and(|inst| {
            let row = self.compiled.plans.templates[inst.template.index()].row(inst.elem);
            (row.extend).is_some_and(|p| self.compiled.plans.refs[p.index()].prop.is_some())
        })
    }

    /// Whether an extend planned as `p` reads a value of component `of` it
    /// names whole (`<number extend="$m"/>`): not one naming a property,
    /// which has no style of its own (PROPERTIES-1.1), nor an input.
    fn extends_as_another(&self, p: RefId, of: CompIdx) -> bool {
        let (d, ty) = (
            self.compiled.dast,
            self.components.component_type[of.index()],
        );
        let plan = &self.compiled.plans.refs[p.index()];
        let path = d.macro_path(plan.node);
        let named = path.len() > 1
            && (path.last()).is_some_and(|&l| ty.resolve_prop(d.strings.get(l)).is_some());
        plan.prop.is_some() && plan.entries.is_empty() && !named && !ty.is_input()
    }

    /// Sources for every prop of one instantiated element.
    pub(in crate::build) fn instance_sources(&mut self, inst: Instance) -> Result<()> {
        let comp = inst.comp;
        let (component_type, extend_plan) = {
            let tpl = &self.compiled.plans.templates[inst.template.index()];
            (
                tpl.row(inst.elem).component_type,
                tpl.plan(inst.elem).extend,
            )
        };
        let extend = match extend_plan {
            Some(p) => self.extend_referent(p, inst.scope, component_type)?,
            None => None,
        };
        // What a renderer reads through the reference (ADR 0024).
        if let Some(referent) = extend {
            self.components.referent[comp.index()] = referent;
        }
        if self.extends_a_property(comp) {
            self.components.of_property.insert(comp);
        }
        // The owner of the prop it copies, whose display settings fill in
        // its own (ADR 0107).
        let settings = self.compiled.plans.templates[inst.template.index()]
            .plan(inst.elem)
            .settings();
        // The item of a repeat over a literal list: its piece's.
        let piece = self.compiled.plans.templates[inst.template.index()]
            .plan(inst.elem)
            .piece_of()
            .get((self.scopes[inst.scope].2 as usize).wrapping_sub(1))
            .copied()
            .flatten();
        if let Some(p) = piece
            && let Ok((Resolved::Comp(owner), prop)) = self.resolve(p, inst.scope)
        {
            let owner = prop
                .and_then(|rp| self.entry_named(rp.sel, p))
                .and_then(|j| {
                    let s = self.components.child_start[owner.index()] as usize;
                    let n = self.components.child_count[owner.index()] as usize;
                    self.components.child_list[s..s + n]
                        .get(j as usize)?
                        .as_comp()
                })
                .unwrap_or(owner);
            self.components.settings_from.insert(comp, owner);
        }
        // One named through a choice that has no such name, its reference
        // being an error, has none to show by.
        let named = |p: RefId| {
            let steps = &self.compiled.plans.refs[p.index()].steps;
            steps.iter().all(|s| match s {
                Step::Iface(cid, id) => self.compiled.plans.choices[cid.index()]
                    .used_at
                    .contains_key(id),
                _ => true,
            })
        };
        let from = settings
            .filter(|s| named(s.from))
            .and_then(|s| Some((s.from, self.resolve(s.from, inst.scope).ok()?)))
            .map(|(p, (to, prop))| match to {
                // The one item of an iteration (`$l[2]` of a list over a
                // value).
                Resolved::Iter(c, scope) => match self.iteration_components(c, scope)[..] {
                    [one] => (p, Resolved::Comp(one), prop),
                    _ => (p, to, prop),
                },
                to => (p, to, prop),
            });
        // Whichever of the items an index names (`$r[$i]`).
        if let Some((p, Resolved::Chosen { items, .. }, prop)) = &from {
            self.note_chosen_settings(comp, *p, items, *prop, inst.scope);
        }
        if let Some((p, Resolved::Comp(owner), prop)) = from {
            // An item of a repeat over a list: its entry's row, where the
            // list has made them.
            let row = match &self.compiled.plans.refs[p.index()].entries[..] {
                [entry]
                    if matches!(
                        entry.index.terms[..],
                        [crate::compile::ir::IndexTerm::Iter(_)]
                    ) =>
                {
                    let k = self.index_value(&entry.index, inst.scope);
                    let s = self.components.child_start[owner.index()] as usize;
                    let n = self.components.child_count[owner.index()] as usize;
                    (self.components.shape(owner).entry_row().is_some())
                        .then(|| {
                            let rows = &self.components.child_list[s..s + n];
                            rows.get(usize::try_from(k).ok()?.checked_sub(1)?)?
                                .as_comp()
                        })
                        .flatten()
                }
                _ => None,
            };
            let owner = row.unwrap_or(owner);
            self.components.settings_from.insert(comp, owner);
            let extends = self.compiled.plans.templates[inst.template.index()]
                .row(inst.elem)
                .extend;
            if extends.is_some_and(|p| self.extends_as_another(p, owner)) {
                self.components.made_as_another.insert(comp, owner);
            }
            if prop.is_none()
                && crate::components::has_own_display_defaults(
                    self.components.component_type[owner.index()],
                )
            {
                self.components.holds_input.insert(comp);
            }
            if prop.is_none() {
                self.note_answer_value(comp, owner);
            }
            if let Some(rp) = prop {
                self.note_response_copy(comp, owner, rp.sel);
                self.note_entry(comp, owner, rp.sel, p);
                self.note_shown_entry(comp, p, inst.scope);
            }
        }
        if let Some(p) = settings.and_then(|s| s.entry) {
            self.note_shown_entry(comp, p, inst.scope);
        }
        // A copy of a type with a list was made whole by `place_list_copy`:
        // only the settings of its own are left.
        if extend.is_some()
            && self.compiled.plans.templates[inst.template.index()]
                .plan(inst.elem)
                .list
                == ListLen::AsReferent
        {
            let c = self.compiled.plans;
            let plan = c.templates[inst.template.index()].plan(inst.elem);
            for pi in crate::compile::ir::own_settings(component_type, plan) {
                if pi < self.slots().n_public(comp) {
                    let source = self.plan_source(&plan.props[pi], inst, pi)?;
                    let s = self.slot(comp, pi);
                    self.set_source(s, source);
                }
            }
            return Ok(());
        }
        let n_props = self.compiled.plans.templates[inst.template.index()]
            .plan(inst.elem)
            .props
            .len();
        let slot_off = self.compiled.plans.templates[inst.template.index()]
            .sealed
            .elems[inst.elem.index()]
        .slot_off;
        self.share_math = !self.compiled.plans.expr_class.is_empty()
            && self.compiled.plans.templates[inst.template.index()]
                .plan(inst.elem)
                .hold
                .is_off();
        for pi in 0..n_props {
            let s = self.slot(comp, pi);
            // An elided port is never computed: nothing plans its source
            // (ADR 0123).
            if Some(s) == self.elided {
                continue;
            }
            // What the cell holds is the port's type (ADR 0032).
            let port_type = self
                .compiled
                .plans
                .port_type(inst.template.index(), slot_off.offset(pi));
            if port_type != PortType::Num {
                self.typed_slots.push((s, port_type.value_type()));
            }
            // `self.compiled` is a shared borrow independent of `self`'s own fields,
            // so plans are read in place while sources are written.
            let c = self.compiled.plans;
            let plan = &c.templates[inst.template.index()].plan(inst.elem).props[pi];
            if matches!(plan, Source::Flow(Flow::Aggregate(_))) {
                continue; // materialized from the tree (`fill_aggregate`)
            }
            // Nothing but an aggregate is given its source elsewhere: a
            // slot's source is what its plan says.
            assert!(
                matches!(self.sources[s.index()], BuiltSource::Unset),
                "{} was given a source before its plan",
                self.slots().slot_label(s)
            );
            let source = match plan {
                // The one predicate today: the enclosing repeat's first
                // iteration.
                Source::Specialize(ScopePred::FirstIteration, first, rest) => {
                    if self.scopes[inst.scope].2 == 1 {
                        self.plan_source(first, inst, pi)?
                    } else {
                        self.plan_source(rest, inst, pi)?
                    }
                }
                plan => self.plan_source(plan, inst, pi)?,
            };
            self.set_source(s, source);
        }
        Ok(())
    }

    /// Whether a case holds component `c`, at any depth.
    fn in_a_case(&self, c: CompIdx) -> bool {
        let mut at = self.components.parent[c.index()];
        while at != CompIdx::NONE {
            if self.components.component_type[at.index()]
                .gate_prop()
                .is_some()
            {
                return true;
            }
            at = self.components.parent[at.index()];
        }
        false
    }

    /// The source one plan gives prop `pi` of instance `inst`.
    fn plan_source(&mut self, plan: &'c Source, inst: Instance, pi: usize) -> Result<BuiltSource> {
        let comp = inst.comp;
        let s = self.slot(comp, pi);
        let component_type = self.components.component_type[comp.index()];
        Ok(match plan {
            Source::Specialize(..) => unreachable!("a nested specialization"),
            Source::Leaf(leaf) => match leaf {
                Leaf::Given(v, exact) => {
                    if *exact != StrId::NONE {
                        self.exact_texts.push((s, *exact));
                    }
                    BuiltSource::Given(*v)
                }
                Leaf::GivenText(id) => {
                    BuiltSource::Given(crate::compile::ir::given_text_value(*id))
                }
                Leaf::GivenMath(tree) => match tree {
                    Some(tree) => BuiltSource::Given(self.engine.import(tree).to_value()),
                    None => BuiltSource::Given(f64::NAN),
                },
                Leaf::Const(v) => BuiltSource::Const(*v),
                Leaf::ConstText(id) => BuiltSource::Const(id.to_value()),
                Leaf::Scope(ScopeConst::IterIndex) => {
                    BuiltSource::Const(self.scopes[inst.scope].2 as f64)
                }
                // A number in [0, 1) from the high bits of the select's
                // stream, which its pick indexes the sequence by.
                // What the document's variant picks, when it decides them
                // (ADR 0085).
                Leaf::Scope(ScopeConst::Draw) => {
                    let (scope, t, e) = self.draw_site(inst.scope, inst.template, inst.elem)?;
                    self.settle_sections(scope, t, e);
                    match self.forced_draw(scope, t, e) {
                        Some(v) => BuiltSource::Const(v),
                        None => {
                            let h = choice::splitmix(self.seeded_stream(scope, t, e));
                            BuiltSource::Const((h >> 11) as f64 / (1u64 << 53) as f64)
                        }
                    }
                }
                // A copy with state's seed (ADR 0056).
                Leaf::Scope(ScopeConst::SeedOf(arg) | ScopeConst::SeedOr(arg, _)) => {
                    let mut from = self.arg_slot(*arg, comp, inst.scope, component_type, pi)?;
                    if let Leaf::Scope(ScopeConst::SeedOr(_, own)) = leaf
                        && Some(from) == self.missing
                    {
                        from = self.slot(comp, own.index());
                    }
                    self.seeds.push((s, from));
                    // A copy with state is made again when it is first
                    // shown (ADR 0056, decision 5).
                    let row = self.compiled.plans.templates[inst.template.index()].row(inst.elem);
                    let of = match row.copy {
                        crate::dast::CopyKind::CopyWithState => CopiedSeed::WithState,
                        crate::dast::CopyKind::Copy if !matches!(row.body, Body::Choice(_)) => {
                            CopiedSeed::Value
                        }
                        _ => CopiedSeed::Other,
                    };
                    self.copied_seeds.insert(s, of);
                    // So is the case a copy of a conditional holds, where
                    // it is written in a case of another (COPIES-1.1), and
                    // the value a copy in a case holds (COPIES-1.5).
                    // So is a box of a fraction input, which is made with
                    // it (`Planning::seed_boxes`, #4905).
                    if row.copy == crate::dast::CopyKind::CopyWithState
                        || row.component_type.seeded_with_owner()
                        || (matches!(row.body, Body::Choice(_))
                            || row.copy == crate::dast::CopyKind::Copy)
                            && self.in_a_case(comp)
                    {
                        self.copy_makes.push((comp, s, from));
                    }
                    BuiltSource::Given(f64::NAN)
                }
                Leaf::Scope(ScopeConst::SeedEntry(m, fallback)) => {
                    let from = self
                        .resolve_one(*m, inst.scope)
                        .map_err(|e| resolve::arity_error_for(e, component_type, pi))?;
                    let other = self
                        .resolve_one(*fallback, inst.scope)
                        .map_err(|e| resolve::arity_error_for(e, component_type, pi))?;
                    // The positions of the two iterations around: the
                    // column's, then its row's.
                    let (outer, _, col) = self.scopes[inst.scope];
                    let row = self.scopes[outer].2;
                    self.seeds.push((s, from));
                    self.seeds.push((s, other));
                    self.seed_entries.insert(s, (row, col));
                    BuiltSource::Given(f64::NAN)
                }
            },
            Source::Flow(flow) => match flow {
                Flow::Alias(arg) => {
                    BuiltSource::Alias(self.arg_slot(*arg, comp, inst.scope, component_type, pi)?)
                }
                // An evaluate of one reference (a numeric attribute that is
                // a math list's entry, `plan_scalar`) reads the number the
                // cell is: its expression evaluated where it holds math,
                // the cell itself where it holds a number.
                // A coordinate read from a value (`plan_coord`): its
                // expression's number where it holds math, else the number
                // it is (a numeric math holds none).
                Flow::Op(spec, args)
                    if matches!(**spec, OpSpec::Sym(SymKind::Coordinate))
                        && let [Arg::Ref(read, _), Arg::Ref(..)] = **args =>
                {
                    let expr = self.arg_slot(args[0], comp, inst.scope, component_type, pi)?;
                    let number = self.arg_slot(args[1], comp, inst.scope, component_type, pi)?;
                    if self.value_type(expr) == ValueType::Math {
                        BuiltSource::Alias(self.op_slot(**spec, &[expr], inst.scope))
                    } else if self.value_type(expr) == ValueType::Text {
                        // The math the text writes, parsed in the tick.
                        let parse = self.compiled.plans.parse_of_text(read);
                        let math = self.op_slot(parse, &[expr], inst.scope);
                        BuiltSource::Alias(self.op_slot(**spec, &[math], inst.scope))
                    } else {
                        BuiltSource::Alias(number)
                    }
                }
                Flow::Op(spec, args)
                    if matches!(**spec, OpSpec::Sym(SymKind::Evaluate))
                        && matches!(**args, [Arg::Ref(..)]) =>
                {
                    let slot = self.arg_slot(args[0], comp, inst.scope, component_type, pi)?;
                    if self.value_type(slot) == ValueType::Math {
                        BuiltSource::Alias(self.op_slot(**spec, &[slot], inst.scope))
                    } else {
                        BuiltSource::Alias(slot)
                    }
                }
                Flow::Op(spec, args) => {
                    // Together once each is resolved: one that needs an
                    // operator of its own (a setting read with its default)
                    // adds that one's inputs meanwhile.
                    let mut inputs = std::mem::take(&mut self.op_scratch);
                    inputs.clear();
                    for &a in args {
                        let slot = self.arg_slot(a, comp, inst.scope, component_type, pi)?;
                        // A reference read by an operator is a number: text
                        // compares only through the planned `Eq` of own slots.
                        if let Arg::Ref(p, _) = a
                            && self.value_type(slot) == ValueType::Text
                            && !matches!(**spec, OpSpec::Sym(kind) if kind.reads_text())
                        {
                            return Err(Error::Unsupported(format!(
                                "a text value (${}) used as a number",
                                self.compiled.ref_display(p)
                            )));
                        }
                        inputs.push(slot);
                    }
                    if spec.joins_truths() {
                        let slot = self.slot(comp, pi);
                        self.author_ops.push(slot);
                    }
                    let source = self.op_source(**spec, &inputs);
                    self.op_scratch = inputs;
                    source
                }
                Flow::VecOut(head, k) => BuiltSource::VecOut(self.slot(comp, head.index()), *k),
                Flow::Math(expr) => {
                    let id = self.instantiate_expr(*expr, inst.scope)?;
                    if let Expr::Num(v) = *self.arena.get(id) {
                        // Its own cell: `lower` gives a shared constant.
                        BuiltSource::Const(v)
                    } else if self.arena.is_numeric(id) {
                        let number = self.lower(id, inst.scope);
                        if self.is_math_coord(*expr, id) {
                            // Its number, or its math where a math it reads
                            // gives none (#4070).
                            let math = self.coord_math(*expr, inst.scope)?;
                            self.op_source(OpSpec::NumberOrMath, &[number, math])
                        } else {
                            BuiltSource::Alias(number)
                        }
                    } else if self.compiled.plans.coord_maths.contains(expr) {
                        // Math with a symbol of its own, `2$m+c`.
                        BuiltSource::Alias(self.coord_math(*expr, inst.scope)?)
                    } else {
                        BuiltSource::Const(f64::NAN)
                    }
                }
                // Its expression's symbolic number, which shows it (#3441);
                // one written blank the missing value, as
                // `SymKind::Coordinate` gives it (ADR 0046, #4140). Reading
                // nothing, it is the author's value, state when a student
                // can write it, as a number written there is (ADR 0018).
                Flow::Symbol(expr) => match self.sym_source(*expr, Post::None, inst.scope) {
                    Ok(BuiltSource::Const(h)) if !h.is_nan() => {
                        let h = crate::sym::Handle::new(h as u32);
                        BuiltSource::Given(if self.engine.is_the_blank(h) {
                            crate::program::MISSING
                        } else {
                            let h = self.engine.simplify(h);
                            self.engine.symbolic_number(h)
                        })
                    }
                    _ => BuiltSource::Const(f64::NAN),
                },
                Flow::MathHandle(expr, post) => {
                    // Symbolic when the compile typed the port math (ADR 0032).
                    if self
                        .compiled
                        .plans
                        .port_type(inst.template.index(), slot_off_of(self, inst).offset(pi))
                        == PortType::Math
                    {
                        // Math text with nothing to read is the author's
                        // value, state when a student can write it (ADR
                        // 0018), as `<math>5</math>` is.
                        match self.sym_source(*expr, *post, inst.scope)? {
                            BuiltSource::Const(h) => BuiltSource::Given(h),
                            source => source,
                        }
                    } else if let Some(vp) = self.lowered_value(inst, component_type, pi, *expr) {
                        // A numeric math is not a math cell (ADR 0005),
                        // but shows its expression while its value is
                        // missing (ADR 0046).
                        let value = self.slot(comp, vp);
                        self.blank_source(*expr, *post, inst.scope, value)?
                    } else {
                        BuiltSource::Const(f64::NAN)
                    }
                }
                Flow::MathValue(expr) => {
                    if self.is_symbolic(comp) {
                        // Planned only as a `<math>`'s value (`math::props_of`),
                        // which stands for its `expr`.
                        let at = self.components.component_type[comp.index()]
                            .expr_of(pi)
                            .expect("a math's value stands for its expr")
                            .at;
                        let expr = self.slot(comp, usize::from(at));
                        self.op_source(OpSpec::Sym(SymKind::Evaluate), &[expr])
                    } else {
                        let id = self.instantiate_expr(*expr, inst.scope)?;
                        if let Expr::Num(v) = *self.arena.get(id) {
                            // `<math>5</math>` is state, as a number literal is: a
                            // drag that reaches it changes it, as in the current core.
                            BuiltSource::Given(v)
                        } else {
                            BuiltSource::Alias(self.lower(id, inst.scope))
                        }
                    }
                }
                Flow::SymExpr(expr, post) => self.sym_source(*expr, *post, inst.scope)?,
                // A lowered math's text as written, which it shows (#3471);
                // a symbolic one shows its `expr`.
                Flow::MathWritten(expr, post) => {
                    if !self.is_symbolic(comp)
                        && crate::components::values::math::shows_written(
                            component_type,
                            self.compiled.plans,
                            *expr,
                        )
                    {
                        self.written_source(*expr, *post, inst.scope)?
                    } else if !self.is_symbolic(comp)
                        && let Some(form) = self.referent_form(*expr, *post, inst.scope)
                    {
                        // By this math's own `simplify` and `expand`, as a
                        // formula is (math.simplify).
                        match *post {
                            Post::None => BuiltSource::Alias(form),
                            post => {
                                self.op_source(OpSpec::Sym(SymKind::Normalize { post }), &[form])
                            }
                        }
                    } else {
                        BuiltSource::Const(f64::NAN)
                    }
                }
                Flow::WrittenEntry(expr) => {
                    match self.sym_source(*expr, Post::None, inst.scope)? {
                        BuiltSource::Const(h) => BuiltSource::Given(h),
                        source => source,
                    }
                }
                // A tuple's entry: the handle where the compile typed it
                // math, else lowered (ADR 0064 §1).
                Flow::MathEntry(expr) => {
                    if self
                        .compiled
                        .plans
                        .port_type(inst.template.index(), slot_off_of(self, inst).offset(pi))
                        == PortType::Math
                    {
                        // An entry of math text alone is the author's
                        // value too, as a math's is (ADR 0018).
                        match self.sym_source(*expr, Post::None, inst.scope)? {
                            BuiltSource::Const(h) => BuiltSource::Given(h),
                            source => source,
                        }
                    } else {
                        let id = self.instantiate_expr(*expr, inst.scope)?;
                        if self.arena.is_numeric(id) {
                            BuiltSource::Alias(self.lower(id, inst.scope))
                        } else {
                            BuiltSource::Const(f64::NAN)
                        }
                    }
                }
                // Symbolic when the compile typed the operator's `expr` math
                // (ADR 0043).
                Flow::ValueOf(expr, numeric) => {
                    if self.compiled.plans.port_type(
                        inst.template.index(),
                        slot_off_of(self, inst).offset(expr.index()),
                    ) == PortType::Math
                    {
                        let expr = self.slot(comp, expr.index());
                        self.op_source(OpSpec::Sym(SymKind::Evaluate), &[expr])
                    } else if self.compiled.plans.port_type(
                        inst.template.index(),
                        slot_off_of(self, inst).offset(numeric.index()),
                    ) == PortType::Text
                    {
                        // A text is the number it writes (LISTS-2.5), not
                        // its place in the table.
                        let text = self.slot(comp, numeric.index());
                        self.op_source(
                            OpSpec::Sym(SymKind::TextAsNumber {
                                nan: false,
                                latex: false,
                            }),
                            &[text],
                        )
                    } else {
                        BuiltSource::Alias(self.slot(comp, numeric.index()))
                    }
                }
                // The expression when the compile typed it math, else the
                // number (ADR 0043).
                Flow::HeldOf(expr, numeric) => {
                    let held = if self.compiled.plans.port_type(
                        inst.template.index(),
                        slot_off_of(self, inst).offset(expr.index()),
                    ) == PortType::Math
                    {
                        expr
                    } else {
                        numeric
                    };
                    BuiltSource::Alias(self.slot(comp, held.index()))
                }
                // The math when the compile typed `by` math, else the
                // number (ADR 0081).
                Flow::HeldBy(by, math, numeric) => {
                    let held = if self.compiled.plans.port_type(
                        inst.template.index(),
                        slot_off_of(self, inst).offset(by.index()),
                    ) == PortType::Math
                    {
                        math
                    } else {
                        numeric
                    };
                    BuiltSource::Alias(self.slot(comp, held.index()))
                }
                // Left unset: materialized from the tree (`fill_aggregate`).
                Flow::Aggregate(_) => BuiltSource::Unset,
            },
        })
    }

    /// An operator source over `inputs`: as many as a list of a sampler's
    /// values reads.
    pub(in crate::build) fn op_source(&mut self, spec: OpSpec, inputs: &[SlotId]) -> BuiltSource {
        self.planned_source(PlannedOp::Spec(spec), inputs)
    }

    pub(in crate::build) fn planned_source(
        &mut self,
        op: PlannedOp,
        inputs: &[SlotId],
    ) -> BuiltSource {
        let start = OpInputIdx::from_index(self.op_inputs.len());
        self.op_inputs.extend_from_slice(inputs);
        BuiltSource::Op(Box::new(op), start, crate::limits::two_bytes(inputs.len()))
    }

    pub(in crate::build) fn op_slot(
        &mut self,
        spec: OpSpec,
        inputs: &[SlotId],
        scope: ScopeId,
    ) -> SlotId {
        let source = self.op_source(spec, inputs);
        self.anon_slot(source, scope)
    }
}

/// The slot offset of instance `inst`'s element in its template.
fn slot_off_of(b: &Builder<'_>, inst: Instance) -> TemplateSlot {
    b.compiled.plans.templates[inst.template.index()]
        .sealed
        .elems[inst.elem.index()]
    .slot_off
}

/// Inheritance as the build makes it, against
/// the test-only components: a bare copy's prop aliases its referent's port
/// in every instance, a copy of a list holds as many points as its
/// referent, and a held copy reads its referent through a cell of its own.
/// The typed list a list prop's entries show as: booleans where the prop
/// shows as them, else as the first entry holds (a text, a math), else
/// numbers.
/// The capped list a value list of type `ty` shows as where the list it
/// reads has a live length of its own (ADR 0041 decision 2).
pub(crate) fn capped_list_type(ty: ComponentType) -> ComponentType {
    if ty == Role::TextValues.ty() {
        Role::CappedTextValues.ty()
    } else if ty == Role::MathValues.ty() {
        Role::CappedMathValues.ty()
    } else if ty == Role::BooleanValues.ty() {
        Role::CappedBooleanValues.ty()
    } else {
        Role::CappedNumberValues.ty()
    }
}

fn value_list_type(role: Option<Role>, held: Option<ValueType>) -> ComponentType {
    match (role, held) {
        (Some(Role::BooleanValue), _) => Role::BooleanValues.ty(),
        (_, Some(ValueType::Text)) => Role::TextValues.ty(),
        (_, Some(ValueType::Math)) => Role::MathValues.ty(),
        _ => Role::NumberValues.ty(),
    }
}

impl Builder<'_> {
    /// Record `copy`, whose value is `owner`'s, as a copy of an answer's
    /// response where `owner` is an answer or a response (`$a`).
    fn note_answer_value(&mut self, copy: CompIdx, owner: CompIdx) {
        use crate::components::{Machinery, Role};
        let ty = self.components.component_type[owner.index()];
        if ty.def().machinery == Some(Machinery::Answer) || ty.plays(Role::Response) {
            self.components.response_digits.insert(copy, owner);
        }
    }

    /// Record `copy`, a copy of prop `sel` of `owner`, as a copy of an
    /// answer's response when it is one: an answer's own `response` or
    /// `submitted`, the whole record of its several, or any prop of a `response` it records (kept as the
    /// response, whose answer is its parent). It then shows the digits the answer's
    /// `displayDigitsForResponses` asks (#2991).
    fn note_response_copy(&mut self, copy: CompIdx, owner: CompIdx, sel: PropSel) {
        use crate::components::{Machinery, Role};
        let ty = self.components.component_type[owner.index()];
        let answer = if ty.def().machinery == Some(Machinery::Answer) {
            let response = [
                "response",
                "submitted",
                "currentResponses",
                "submittedResponses",
            ]
            .iter()
            .filter_map(|name| ty.prop_index(name))
            .any(|pi| sel == PropSel::At(PropAt::Position(pi)));
            response.then_some(owner)
        } else if ty.plays(Role::Response) {
            // Its answer, its parent, is found where it is shown: the
            // response may be placed after the copy.
            Some(owner)
        } else {
            None
        };
        if let Some(answer) = answer {
            self.components.response_digits.insert(copy, answer);
        }
    }
}

/// A number from 1 for each pair of numbers from 1, another for each, those
/// of small ones small (Cantor's); none past what a place can be.
fn paired(a: u32, b: u32) -> Option<u32> {
    let before = (a - 1).checked_add(b - 1)?;
    let triangle = before.checked_mul(before.checked_add(1)?)? / 2;
    triangle.checked_add(b)
}

#[cfg(test)]
mod tests {
    use crate::Document;
    use crate::testing::dast::{document, el, load, mac};
    use crate::testing::{prop_value as value, request_prop as request};

    /// The cells of `name.prop`, which may be several.
    fn cells(doc: &Document, path: &str) -> Vec<f64> {
        let (name, prop) = path.rsplit_once('.').unwrap();
        let comp = doc
            .resolve_path(name)
            .unwrap_or_else(|| panic!("no {name}"));
        doc.prop_cells(comp, prop)
            .unwrap_or_else(|| panic!("{name} has no {prop}"))
            .iter()
            .map(|&c| doc.cells[c.index()])
            .collect()
    }

    #[test]
    fn a_bare_copy_of_a_list_holds_its_referents_points() {
        let mut doc = load(document([
            el("testList").name("l").attr("points", "(1,2) (3,4) (5,6)"),
            el("testList").name("m").attr("extend", mac("l")),
        ]))
        .unwrap();
        assert_eq!(cells(&doc, "m.points"), [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
        assert_eq!(value(&doc, "m.numPoints"), 3.0);
        request(&mut doc, "m.px3", 7.0);
        assert_eq!(cells(&doc, "l.point3"), [7.0, 6.0]);
    }

    #[test]
    fn a_copy_giving_its_own_list_holds_its_own() {
        let doc = load(document([
            el("testList").name("l").attr("points", "(1,2) (3,4) (5,6)"),
            el("testList")
                .name("m")
                .attr("extend", mac("l"))
                .attr("points", "(7,8)"),
        ]))
        .unwrap();
        assert_eq!(cells(&doc, "m.points"), [7.0, 8.0]);
        assert_eq!(value(&doc, "m.numPoints"), 1.0);
        assert_eq!(cells(&doc, "l.points").len(), 6);
    }

    #[test]
    fn copies_in_a_repeat_alias_the_referent_outside() {
        let mut doc = load(document([
            el("testShape").name("s").attr("a", "1"),
            el("repeatForSequence")
                .name("r")
                .attr("length", "2")
                .child(el("testShape").name("d").attr("extend", mac("s"))),
        ]))
        .unwrap();
        assert_eq!(
            (value(&doc, "r[1].d.a"), value(&doc, "r[2].d.a")),
            (1.0, 1.0)
        );
        request(&mut doc, "r[2].d.a", 5.0);
        assert_eq!((value(&doc, "s.a"), value(&doc, "r[1].d.a")), (5.0, 5.0));
    }

    #[test]
    fn copies_in_a_repeat_alias_their_own_iterations_referent() {
        let mut doc = load(document([el("repeatForSequence")
            .name("r")
            .attr("length", "2")
            .child(el("testShape").name("s").attr("a", "1"))
            .child(el("testShape").name("d").attr("extend", mac("s")))]))
        .unwrap();
        request(&mut doc, "r[1].d.a", 5.0);
        assert_eq!(
            (value(&doc, "r[1].s.a"), value(&doc, "r[2].s.a")),
            (5.0, 1.0)
        );
        assert_eq!(value(&doc, "r[2].d.a"), 1.0);
    }

    #[test]
    fn a_gated_copy_reads_its_referent_through_the_hold() {
        // `fixed="$f"` holds the copy: its inherited `value` is a cell of its
        // own (`OpSpec::Copy`), held, and its referent's is not.
        let mut doc = load(document([
            el("testValue").name("f").attr("value", "1"),
            el("testValue").name("v").attr("value", "3"),
            el("testValue")
                .name("w")
                .attr("extend", mac("v"))
                .attr("fixed", mac("f")),
        ]))
        .unwrap();
        assert_eq!(value(&doc, "w.value"), 3.0);
        request(&mut doc, "v.value", 4.0);
        assert_eq!(value(&doc, "w.value"), 4.0);
        assert_eq!(request(&mut doc, "w.value", 9.0).dropped.len(), 1);
        assert_eq!(value(&doc, "v.value"), 4.0);
        request(&mut doc, "f.value", 0.0);
        assert!(request(&mut doc, "w.value", 9.0).dropped.is_empty());
        assert_eq!(value(&doc, "v.value"), 9.0);
    }
}
