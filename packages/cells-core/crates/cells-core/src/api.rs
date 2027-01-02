//! The data of the consumer API (ADR 0120): every value a consumer passes
//! to a document or gets back from one, as serde types.
//!
//! These are the API's contract. The TypeScript types of
//! `@doenet/doenetml-core` are generated from them with `tsify-next` (the
//! `tsify` feature, which the WebAssembly binding turns on), so the two
//! cannot drift. Everything here is plain data: no maps keyed by anything
//! but strings, no handles, no callbacks.
//!
//! Nothing in the core uses these types yet: migration step 1 declares
//! them, and step 3 implements the API over them.
//!
//! Names follow the API, not the core's internals: a component is the id of
//! its element in the flat DAST (a [`ComponentIdx`]), which stays the same
//! for the life of a document, rebuilds included.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

#[cfg(feature = "tsify")]
use tsify_next::Tsify;

/// A component, by the id of its element in the flat DAST. Stable for the
/// life of a document, across every call, rebuilds included.
#[cfg_attr(feature = "tsify", tsify_next::declare)]
pub type ComponentIdx = u32;

/// A node of the source's DAST, by its index, as analysis reports it.
#[cfg_attr(feature = "tsify", tsify_next::declare)]
pub type SourceNodeIdx = u32;

// --- Input --------------------------------------------------------------

/// What a document is loaded from. The source is DoenetML text: the binding
/// parses it, and only the core takes a DAST (Decision 2).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct LoadInput {
    /// The DoenetML text.
    pub source: String,
    /// The sources of external references, by URI (or cid), fetched by the
    /// consumer after a load listed them in
    /// [`Update::unresolved_externals`].
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    #[cfg_attr(feature = "tsify", tsify(optional, type = "Record<string, string>"))]
    pub externals: BTreeMap<String, String>,
    /// Its flags; a flag left out has its default.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub flags: Option<Flags>,
    /// The variant to load, from 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub variant_index: Option<u32>,
    /// Its language; English without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub locale: Option<LocaleData>,
    /// Who is taking it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub attempt: Option<Attempt>,
    /// A state to restore.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub snapshot: Option<Snapshot>,
    /// The references `showReference` will be asked about, each with its
    /// place: compiled with the document and apart from it, so they change
    /// nothing it shows, saves or reports (Decision 5).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub references: Vec<ReferenceSite>,
    /// The seed a sampler without `variantDeterminesSeed` draws from
    /// (#3011). Left out, the load draws one; its result reports the one it
    /// used (A11).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub seed: Option<f64>,
    /// What opaque anchors are made from. Left out, the load draws one; its
    /// result reports the one it used (A11).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub anchor_salt: Option<f64>,
}

/// A reference and its place, as `showReference` takes them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ReferenceSite {
    /// The reference, as an author writes it: `$P.x`, `$l[2]`.
    #[serde(rename = "ref")]
    pub reference: String,
    /// A path from the root to the component it is written in, as if its
    /// last child; the document's root when left out.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub at: Option<String>,
}

/// What a declared reference shows and is where it stands
/// (`showReference`): read live, apart from the document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ReferenceShown {
    /// What it draws, its own element ids, which the document's tree does
    /// not use.
    pub tree: Tree,
    /// What it makes, in order: each component with its `value`, or its
    /// `coords` where it has no `value`; one that holds others stands for
    /// what it holds.
    pub value: Vec<ReferenceValue>,
    /// What it causes where it stands, none of them the document's.
    pub diagnostics: Vec<ReferenceDiagnostic>,
}

/// One component a reference makes ([`ReferenceShown::value`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ReferenceValue {
    /// Its type, as an author knows it.
    pub component_type: String,
    /// Its `value`, or its `coords`; absent with neither.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional, type = "unknown"))]
    pub value: Option<Value>,
}

/// A diagnostic a reference causes ([`ReferenceShown::diagnostics`]).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ReferenceDiagnostic {
    /// The diagnostic.
    #[serde(flatten)]
    pub record: DiagnosticRecord,
    /// Whether it is marked in the reference: its position is then in the
    /// reference, not the document's source.
    pub in_reference: bool,
}

/// The flags a document takes: each changes only how the document is
/// presented, never its values, its credit or its structure (Decision 2).
/// A flag left out keeps its value; on a load, its default.
///
/// The host's own flags (saving and loading state, events, messaging the
/// parent page) are its wrapper's, not the core's, and `autoSubmit` and
/// `maxNumAttempts` change credit, so they are in [`Attempt`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct Flags {
    /// Show whether a response is correct.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub show_correctness: Option<bool>,
    /// Show feedback.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub show_feedback: Option<bool>,
    /// Show hints.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub show_hints: Option<bool>,
    /// How solutions are shown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub solution_display_mode: Option<SolutionDisplayMode>,
    /// The document refuses every change a student asks for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub read_only: Option<bool>,
    /// Draw every graph this way, whatever its `renderer` attribute says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub graph_renderer: Option<GraphRenderer>,
    /// Show every step of every cascade, whatever its `revealAll` says.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub reveal_cascades: Option<bool>,
}

/// How solutions are shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub enum SolutionDisplayMode {
    /// Behind a button.
    Button,
    /// Behind a button that asks the host first.
    ButtonRequirePermission,
    /// Shown.
    Displayed,
    /// Not shown.
    None,
}

/// How every graph is drawn, when a host overrides the authors.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub enum GraphRenderer {
    /// As PreFigure.
    Prefigure,
}

/// Who is taking the document, and the host's limits on credit.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct Attempt {
    /// The activity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub activity_id: Option<String>,
    /// The document within the activity.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub doc_id: Option<String>,
    /// Which attempt, from 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub attempt_number: Option<u32>,
    /// Submit an answer as its response changes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub auto_submit: Option<bool>,
    /// A cap on each answer's submissions, on top of the author's.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional, type = "number | null"))]
    pub max_num_attempts: Option<u32>,
}

/// The document's language: the `@doenet/i18n` `LocaleData` a host already
/// has.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct LocaleData {
    /// The content locale, such as `"es-MX"`.
    pub locale: String,
    /// The FTL source of each locale's catalog.
    #[cfg_attr(feature = "tsify", tsify(type = "Record<string, string>"))]
    pub resources: BTreeMap<String, String>,
}

/// A snapshot (A18), one envelope for every core. `state` is opaque to all but
/// the core that wrote it; a document refuses a state of another core or
/// release, and says why.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    /// The envelope's version.
    #[serde(rename = "data_format_version")]
    pub data_format_version: String,
    /// The core that wrote it, such as `"cells"`.
    pub core_kind: String,
    /// The release of the core that wrote it.
    pub release: String,
    /// Who is taking it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub attempt: Option<Attempt>,
    /// The variant it was saved at, from 1.
    pub variant_index: u32,
    /// The core's own state, opaque to everyone else.
    pub state: String,
}

/// A change a consumer asks for: a new value of a public property, in the
/// encoding `readProperties` returns it in. A math may also be given as
/// `{ "latex": "..." }`, the LaTeX a math input's editor holds, read as the
/// input reads it from its editor (with its options; LaTeX that does not
/// parse is the blank). On a `<mathInput>`'s `value` it is typed and
/// entered, as Enter enters it (#3597); on the `immediateValue` of one
/// bound to a number, which has no edit, it changes nothing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct PropertyRequest {
    /// The component.
    pub component: ComponentIdx,
    /// The property.
    pub property: String,
    /// One item of a list property, from 1 (`vertices` item 2): the change
    /// writes that item alone. Absent, it writes the whole value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub index: Option<u32>,
    /// Its new value.
    #[cfg_attr(feature = "tsify", tsify(type = "unknown"))]
    pub value: Value,
}

/// What a `request` call says beside its changes (ADR 0120, A20).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct RequestOptions {
    /// The changes are a move of a reader's drag: each move of one drag
    /// carries the same id, and its last, or a call of no changes at the
    /// release, `end`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub drag: Option<Drag>,
}

/// One reader's drag, from press to release (ADR 0120, A20). While it is
/// open, a `<sort>` keeps the order it had as it opened, so the point a
/// drag started on stays the one it moves (#4314); a host saves and records
/// once it ends. A new id, a request with no drag, or any other verb ends
/// an open one; an end of a drag that isn't open does nothing.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct Drag {
    /// The drag's id, the same for each of its moves: the press's
    /// timestamp, say.
    pub id: f64,
    /// This is its last call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub end: Option<bool>,
}

// --- Output -------------------------------------------------------------

/// Everything a call produced, in one value (Decision 3). `changes` and
/// `questions` are for a viewer; the rest is for the host only, and a remote
/// wrapper forwards only the first part.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct Update {
    /// False when the call failed: `failure` says why, and the document is
    /// as it was. A fatal failure (a panic, a document that cannot go on)
    /// is returned by every later call until the document is loaded again.
    pub ok: bool,
    /// Why the call failed, when `ok` is false (step D).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub failure: Option<Failure>,

    // Small state, whole, in every update (A17).
    /// The document's credit as last submitted.
    pub credit: DocumentCredit,
    /// When to call `setTime` next, in ms; `null` for never.
    #[cfg_attr(feature = "tsify", tsify(type = "number | null"))]
    pub next_wake_at: Option<f64>,
    /// The snapshot (`snapshot()`) is now out of date.
    pub snapshot_changed: bool,

    // Large state, deltas: absent means unchanged (A17).
    /// What changed in the tree; never present for a document made with
    /// `render: false`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub tree: Option<TreeChanges>,
    /// Each answer whose credit or submission changed, whole.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub answers: Option<Vec<AnswerChange>>,

    // Events of this call alone, always present.
    /// What the host is asked to answer with a later call.
    pub questions: Vec<HostQuestion>,
    /// What this call refused, with why: a request, an action its target
    /// doesn't allow now, a change past the size budget. Said once, here
    /// alone; never kept (step D).
    pub refused_requests: Vec<RefusedRequest>,

    // From a load only (step D).
    /// The document's diagnostics, on a call that compiles (a load, or one
    /// that reloads) and on no other: a run makes none (ADR 0013).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub diagnostics: Option<Vec<DiagnosticRecord>>,
    /// A load's external references that the consumer must fetch.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub unresolved_externals: Option<Vec<ExternalReference>>,
    /// A load's seed, as given or drawn, so a host can record it and
    /// replay the load (A11); absent from every other call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub seed: Option<f64>,
    /// A load's anchor salt, as given or drawn (A11); absent from every
    /// other call.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub anchor_salt: Option<f64>,
}

/// What a document asks its host, to be answered with another call.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum HostQuestion {
    /// May the student see this solution? Answered by `grantSolutionView`.
    SolutionView {
        /// The solution.
        component: ComponentIdx,
    },
}

/// What a call refused (step D): a requested change, or an action its
/// target doesn't allow now, or a change whose rebuild asked for more than
/// the core builds. Said once, in the update of the call that asked.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct RefusedRequest {
    /// The component: the request's, the action's, or the input whose
    /// change was refused.
    pub component: ComponentIdx,
    /// The property a request named; absent for an action's refusal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub property: Option<String>,
    /// The item of a list property the change named, from 1.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub index: Option<u32>,
    /// Why.
    pub reason: RefusalReason,
    /// The stable name of the situation, as a diagnostic's (`doenet-w0223`,
    /// `cells-action-refused`, `cells-too-large`), where a message goes
    /// with the refusal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub code: Option<String>,
    /// That message, an English sentence, for a renderer to show at the
    /// component for as long as it likes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub message: Option<String>,
    /// Where in the source the component was written.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub position: Option<Position>,
}

/// Why a call failed (`ok: false`, step D): the core could not do it, and
/// the document is as it was.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct Failure {
    /// The stable name of the failure.
    pub code: String,
    /// It as an English sentence.
    pub message: String,
    /// Where in the source, when it is at a component.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub position: Option<Position>,
}

/// Why a call refused what it was asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub enum RefusalReason {
    /// The property is not in the element's `editableProperties`.
    NotEditable,
    /// The component is `fixed`.
    Fixed,
    /// The component's location is fixed (`fixLocation`).
    FixLocation,
    /// The document is read-only.
    ReadOnly,
    /// The value is not one the property takes: math text that does not
    /// parse, or a value of another type.
    InvalidValue,
    /// A write its target can't take, so the action changed nothing
    /// (`doenet-w0223`, ACTIONS-1.4).
    ChangedNothing,
    /// An action its target doesn't allow now (`cells-action-refused`).
    NotAllowedNow,
    /// A change whose rebuild asked for more than the core builds
    /// (`cells-too-large`, #3042).
    TooLarge,
}

/// An answer whose credit or submission a call changed: every field a
/// `submitted` statement needs, so the wrapper builds it from the call and
/// this (Decision 3).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct AnswerChange {
    /// The component.
    pub component: ComponentIdx,
    /// Its type when it is not an `<answer>`: a component scored as one
    /// block (a `<matching>`, a `<pretzel>`), which submits as an answer
    /// does (CORE-REQUESTS row 102).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub component_type: Option<String>,
    /// Its place among the answers written in the source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub answer_number: Option<u32>,
    /// Its name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub name: Option<String>,
    /// Its id in the viewer's page, as its element's `htmlId`: the
    /// shortest reference to it from the document (`s.P`, `r:2:1`), else
    /// `_id_<n>`. Never absent, and distinct between answers, so a host
    /// can record and look up each answer's submissions under it.
    pub root_name: String,
    /// As last submitted.
    pub credit_achieved: f64,
    /// How many times it was submitted.
    pub num_submissions: u32,
    /// Its cap on submissions, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub max_num_attempts: Option<u32>,
    /// How many submissions are left, if capped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub num_attempts_left: Option<u32>,
    /// Present when this call submitted it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub submitted: Option<Submission>,
}

/// What an answer submitted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct Submission {
    /// The responses, as values.
    #[cfg_attr(feature = "tsify", tsify(type = "unknown[]"))]
    pub response: Vec<Value>,
    /// The responses, as text.
    pub response_text: Vec<String>,
    /// Where each response comes from: the name a field of the answer's
    /// responses reaches its input by (`ti`, `sec1.m`, ANSWERS-1.2), or
    /// none for a value the answer records or an input with no name.
    pub response_sources: Vec<Option<String>>,
    /// The type of each response.
    pub component_types: Vec<String>,
    /// Which of its submissions this was, where the same call submitted it
    /// again after, by an extend of it: else the answer's
    /// `num_submissions`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub num_submissions: Option<u32>,
    /// The attempts it left then, where that is not the answer's
    /// `num_attempts_left`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub num_attempts_left: Option<u32>,
    /// What it counts toward.
    pub context: SubmissionContext,
}

/// What a submission counts toward, once the call that made it is done: a
/// `submitted` statement's `context`, which a host records it under (#5944).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct SubmissionContext {
    /// The place, from 1, of the scored item it is in among the document's:
    /// the outermost section around it that aggregates its scores, else the
    /// answer itself. None where it scores nothing (in a `<setup>`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub component_number: Option<u32>,
    /// That item's credit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub component_credit_achieved: Option<f64>,
    /// The document's credit.
    pub doc_credit_achieved: f64,
}

/// An external reference a load could not resolve.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ExternalReference {
    /// Its URI.
    pub uri: String,
    /// Its content id, when it names one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub cid: Option<String>,
    /// Where it is in the source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub position: Option<Position>,
}

// --- The tree -----------------------------------------------------------

/// What changed in the tree. A load returns the whole of it, as changes
/// from an empty document; a rebuild returns only what differs.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct TreeChanges {
    /// Each element that changed, by its id.
    #[cfg_attr(feature = "tsify", tsify(type = "Record<ComponentIdx, ElementChange>"))]
    pub elements: BTreeMap<ComponentIdx, ElementChange>,
}

/// How one element changed: replaced whole, or some of its parts. Never
/// both, so a consumer handles one shape or the other (ADR 0120, A4).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(untagged)]
pub enum ElementChange {
    /// The whole element: new to the consumer, or of another type.
    Whole {
        /// The element.
        element: Element,
    },
    /// The parts of it that changed.
    Parts(ElementParts),
}

impl ElementChange {
    /// The whole element, when it is sent whole.
    pub fn element(&self) -> Option<&Element> {
        match self {
            ElementChange::Whole { element } => Some(element),
            ElementChange::Parts(_) => None,
        }
    }

    /// The properties that changed, when it is sent in parts.
    pub fn properties(&self) -> Option<&BTreeMap<String, Value>> {
        match self {
            ElementChange::Parts(p) => p.properties.as_ref(),
            ElementChange::Whole { .. } => None,
        }
    }

    /// Its whole new list of children, when it is sent in parts.
    pub fn children(&self) -> Option<&Vec<Child>> {
        match self {
            ElementChange::Parts(p) => p.children.as_ref(),
            ElementChange::Whole { .. } => None,
        }
    }

    /// Its new `editableProperties`, when it is sent in parts.
    pub fn editable_properties(&self) -> Option<&Vec<EditableProperty>> {
        match self {
            ElementChange::Parts(p) => p.editable_properties.as_ref(),
            ElementChange::Whole { .. } => None,
        }
    }
}

/// The parts of an element that changed ([`ElementChange::Parts`]).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct ElementParts {
    /// The properties whose values changed, only those.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional, type = "Record<string, unknown>"))]
    pub properties: Option<BTreeMap<String, Value>>,
    /// Its whole new list of children.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub children: Option<Vec<Child>>,
    /// Its new `editableProperties`, when it changed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub editable_properties: Option<Vec<EditableProperty>>,
}

/// The whole tree, as `getTree` returns it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct Tree {
    /// The document element, the same for the document's life.
    pub root: ComponentIdx,
    /// Each element, by its id.
    #[cfg_attr(feature = "tsify", tsify(type = "Record<ComponentIdx, Element>"))]
    pub elements: BTreeMap<ComponentIdx, Element>,
}

/// A child: text, or an element by its id. An element appears in at most
/// one list of children; one a property names (`labelElementId`) is in
/// none, and its renderer places it (ADR 0120, A1).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(untagged)]
pub enum Child {
    /// Text.
    Text(String),
    /// An element, by its id.
    Element(ComponentIdx),
}

/// An element of the tree: a component as its renderer draws it, or an
/// error box in its place.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Element {
    /// A component.
    #[serde(rename_all = "camelCase")]
    Component {
        /// Its id.
        id: ComponentIdx,
        /// The renderer to use: `point`, `p`, `span`, ...
        #[serde(rename = "type")]
        #[cfg_attr(feature = "tsify", tsify(type = "string"))]
        component_type: String,
        /// Its id in the viewer's page: the shortest reference to the
        /// component from the document (`a.b:2.c` for `$a.b[2].c`), else
        /// `_id_<n>`, else an opaque id where a name would tell the order
        /// its author wrote it in. None for an element the core gives none.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "tsify", tsify(optional))]
        html_id: Option<String>,
        /// The DAST node it was built from, numbered as `Diagnostic.node`
        /// is, so an editor can go from the element to its source. None for
        /// one built from no node of its own (the input an answer makes).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "tsify", tsify(optional))]
        node: Option<u32>,
        /// The values of its properties. JSON has no NaN: a number property
        /// that may be NaN is `number | null`, and a viewer reads null as
        /// NaN.
        #[cfg_attr(feature = "tsify", tsify(type = "Record<string, unknown>"))]
        properties: BTreeMap<String, Value>,
        /// The properties a consumer may request now.
        editable_properties: Vec<EditableProperty>,
        /// Its children.
        children: Vec<Child>,
    },
    /// An error box (ADR 0096).
    #[serde(rename_all = "camelCase")]
    Error {
        /// Its id.
        id: ComponentIdx,
        /// What the error box says.
        message: String,
        /// Whether it is an error or a warning.
        severity: Severity,
        /// Where in the source what it shows is: the position the
        /// document's diagnostics give the diagnostic it shows
        /// (`getDiagnostics`), so a viewer can say where it was found. None
        /// for a box no diagnostic of the source makes (a failed
        /// rebuild's), and as the core's view sends it: the core API fills
        /// it in.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "tsify", tsify(optional))]
        position: Option<Position>,
        /// The DAST node it stands for, numbered as `Diagnostic.node` is;
        /// None for a box about no node.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "tsify", tsify(optional))]
        node: Option<u32>,
        /// Its id in the viewer's page, as a component's `htmlId`: a box
        /// that stands for a named element (an element that could not be
        /// built) has that element's, as DoenetViewer gives it
        /// (CORE-REQUESTS row 250). None for any other box.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        #[cfg_attr(feature = "tsify", tsify(optional))]
        html_id: Option<String>,
        /// Its children.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        #[cfg_attr(feature = "tsify", tsify(optional))]
        children: Vec<Child>,
    },
}

impl Element {
    /// Its id.
    pub fn id(&self) -> ComponentIdx {
        match self {
            Element::Component { id, .. } | Element::Error { id, .. } => *id,
        }
    }

    /// Its children.
    pub fn children(&self) -> &[Child] {
        match self {
            Element::Component { children, .. } | Element::Error { children, .. } => children,
        }
    }

    /// Its children, to change.
    pub fn children_mut(&mut self) -> &mut Vec<Child> {
        match self {
            Element::Component { children, .. } | Element::Error { children, .. } => children,
        }
    }
}

/// A property a consumer may request now (ADR 0120, #3369). `{ property }`
/// alone: the whole property, and each of its items alone. Where a list's
/// items differ (a polygon some of whose vertices may not be dragged
/// alone), `items` lists those that may, from 1; `whole: false` says the
/// whole property may not be written, only the items listed.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct EditableProperty {
    /// The property.
    pub property: String,
    /// The items that may be written alone, when not all may.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub items: Option<Vec<u32>>,
    /// `false` when the whole property may not be written; absent when it
    /// may.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional, type = "false"))]
    pub whole: Option<bool>,
}

/// What an error box shows.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub enum Severity {
    /// An error.
    #[default]
    Error,
    /// A warning.
    Warning,
}

// --- Diagnostics and positions -----------------------------------------

/// A place in the source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct Position {
    /// Where it starts.
    pub start: Point,
    /// Where it ends.
    pub end: Point,
}

/// A point in the source: a line and a column, from 1, and an offset.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct Point {
    /// The line, from 1.
    pub line: u32,
    /// The column, from 1.
    pub column: u32,
    /// The offset from the start of the source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub offset: Option<u32>,
}

/// A diagnostic, as `@doenet/utils`' `DiagnosticRecord` has it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum DiagnosticRecord {
    /// An error.
    Error(DiagnosticBody),
    /// A warning.
    Warning(DiagnosticBody),
    /// Information.
    Info(DiagnosticBody),
    /// An accessibility diagnostic.
    Accessibility {
        /// What every diagnostic has.
        #[serde(flatten)]
        body: DiagnosticBody,
        /// 1, a WCAG AA violation; 2, advice.
        level: u8,
    },
}

/// What every diagnostic has.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct DiagnosticBody {
    /// The diagnostic as a finished sentence, in English.
    pub message: String,
    /// The stable code naming the situation, in `@doenet/i18n`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub code: Option<String>,
    /// The values filling the coded message in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional, type = "Record<string, unknown>"))]
    pub args: Option<BTreeMap<String, Value>>,
    /// Where it is in the source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub position: Option<Position>,
    /// The source document, when there are several.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub source_doc: Option<u32>,
}

// --- Reads --------------------------------------------------------------

/// A component and its type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct DocumentComponent {
    /// The component.
    pub component: ComponentIdx,
    /// Its type.
    pub component_type: String,
}

/// What a path resolves to in a document.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum PathResolution {
    /// It resolves.
    Resolved {
        /// The component it resolves to.
        component: DocumentComponent,
    },
    /// Nothing answers to the path.
    NotFound,
    /// More than one component answers to a step of the path.
    NotUnique,
}

/// A scored part of a document, with its credit as last submitted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct DocumentAnswer {
    /// The component.
    pub component: ComponentIdx,
    /// Its place among the answers written in the source.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub answer_number: Option<u32>,
    /// Its name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub name: Option<String>,
    /// Its id in the viewer's page, as its element's `htmlId` (`s.P`,
    /// `r:2:1`, `_id_<n>`), as [`AnswerChange::root_name`] gives it.
    pub root_name: String,
    /// The shortest path from the document that resolves to it, as
    /// `resolvePath` takes it (`r[2].a`); none for an answer no path of
    /// names reaches alone.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub path: Option<String>,
    /// Where it is in the source: where its `<answer>` is written, for
    /// each the source makes of it (a repeat's).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub position: Option<Position>,
    /// The credit as last submitted, from 0 to 1.
    pub credit_achieved: f64,
    /// How many times it was submitted.
    pub num_submissions: u32,
}

/// The document's credit, from its parts' credit as last submitted.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct DocumentCredit {
    /// The credit as last submitted, from 0 to 1.
    pub credit_achieved: f64,
}

/// The document's variant: the index loaded, from 1, and how many there are.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct Variant {
    /// Its indices, as written.
    pub index: u32,
    /// How many variants there are.
    pub count: u32,
    /// Its name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional))]
    pub name: Option<String>,
}

/// What a host's `documentStructureCallback` receives today.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct DocumentStructure {
    /// Every variant the document may be.
    #[cfg_attr(feature = "tsify", tsify(type = "unknown"))]
    pub all_possible_variants: Value,
    /// The counts of its base components.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[cfg_attr(feature = "tsify", tsify(optional, type = "unknown"))]
    pub base_component_counts: Option<Value>,
}

// --- Analysis -----------------------------------------------------------

/// A path as the language server writes it: names, each with its indices.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(rename_all = "camelCase")]
pub struct FlatPathPart {
    /// Its name.
    pub name: String,
    /// Its indices, as written.
    pub index: Vec<String>,
}

/// What a path resolves to in an analysis, with the rest of the path it
/// could not follow.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[cfg_attr(feature = "tsify", derive(Tsify))]
#[serde(tag = "status", rename_all = "camelCase")]
pub enum AnalysisResolution {
    /// It resolves.
    Resolved {
        /// The source node.
        node: SourceNodeIdx,
        /// The rest of the path it could not follow.
        unresolved: Vec<FlatPathPart>,
    },
    /// Nothing answers to the path.
    NotFound,
    /// More than one component answers to a step of the path.
    NotUnique,
    /// The name depends on what the document computes.
    Indeterminate,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// A load's result as a consumer reads it: camelCase, optional fields
    /// left out, the envelope's `data_format_version` as hosts write it.
    #[test]
    fn a_call_result_reads_as_the_api_says() {
        let mut elements = BTreeMap::new();
        elements.insert(
            1,
            ElementChange::Whole {
                element: Element::Component {
                    id: 1,
                    component_type: "textInput".into(),
                    html_id: None,
                    node: None,
                    properties: BTreeMap::from([("value".into(), json!("x"))]),
                    editable_properties: vec![
                        EditableProperty {
                            property: "vertices".into(),
                            items: Some(vec![1, 3]),
                            whole: Some(false),
                        },
                        EditableProperty {
                            property: "value".into(),
                            items: None,
                            whole: None,
                        },
                    ],
                    children: vec![Child::Text("a".into()), Child::Element(2)],
                },
            },
        );
        elements.insert(
            2,
            ElementChange::Parts(ElementParts {
                properties: Some(BTreeMap::from([("value".into(), json!(3))])),
                ..Default::default()
            }),
        );
        let result = Update {
            ok: true,
            failure: None,
            credit: DocumentCredit {
                credit_achieved: 0.5,
            },
            tree: Some(TreeChanges { elements }),
            questions: vec![HostQuestion::SolutionView { component: 2 }],
            snapshot_changed: true,
            next_wake_at: Some(1500.0),
            answers: None,
            diagnostics: None,
            refused_requests: vec![
                RefusedRequest {
                    component: 1,
                    property: Some("x".into()),
                    index: None,
                    reason: RefusalReason::FixLocation,
                    code: None,
                    message: None,
                    position: None,
                },
                RefusedRequest {
                    component: 3,
                    property: None,
                    index: None,
                    reason: RefusalReason::NotAllowedNow,
                    code: Some("cells-action-refused".into()),
                    message: Some("m".into()),
                    position: None,
                },
            ],
            unresolved_externals: None,
            seed: None,
            anchor_salt: None,
        };
        let read = json!({
            "ok": true,
            "credit": { "creditAchieved": 0.5 },
            "tree": {
                "elements": {
                    "1": { "element": {
                        "kind": "component",
                        "id": 1,
                        "type": "textInput",
                        "properties": { "value": "x" },
                        "editableProperties": [
                            { "property": "vertices", "items": [1, 3], "whole": false },
                            { "property": "value" },
                        ],
                        "children": ["a", 2],
                    } },
                    "2": { "properties": { "value": 3 } },
                },
            },
            "questions": [{ "type": "solutionView", "component": 2 }],
            "snapshotChanged": true,
            "nextWakeAt": 1500.0,
            "refusedRequests": [
                { "component": 1, "property": "x", "reason": "fixLocation" },
                {
                    "component": 3,
                    "reason": "notAllowedNow",
                    "code": "cells-action-refused",
                    "message": "m",
                },
            ],
        });
        assert_eq!(serde_json::to_value(&result).unwrap(), read);
        assert_eq!(serde_json::from_value::<Update>(read).unwrap(), result);
    }

    /// A load given its seed and anchor salt, and the result that reports
    /// them (A11).
    #[test]
    fn a_load_takes_and_reports_its_seed_and_anchor_salt() {
        let input: LoadInput = serde_json::from_value(json!({
            "source": "<p/>",
            "seed": 7,
            "anchorSalt": 0.25,
        }))
        .unwrap();
        assert_eq!((input.seed, input.anchor_salt), (Some(7.0), Some(0.25)));
        let read = json!({
            "ok": true,
            "credit": { "creditAchieved": 0.0 },
            "nextWakeAt": null,
            "questions": [],
            "snapshotChanged": false,
            "refusedRequests": [],
            "seed": 7.0,
            "anchorSalt": 0.25,
        });
        let result: Update = serde_json::from_value(read.clone()).unwrap();
        assert_eq!((result.seed, result.anchor_salt), (Some(7.0), Some(0.25)));
        assert_eq!(serde_json::to_value(&result).unwrap(), read);
    }

    /// An error box: its severity always given, its children only when it
    /// has some.
    #[test]
    fn an_error_box_reads_as_the_api_says() {
        let e = Element::Error {
            id: 4,
            message: "m".into(),
            severity: Severity::Warning,
            position: None,
            node: Some(7),
            html_id: None,
            children: vec![],
        };
        let read =
            json!({ "kind": "error", "id": 4, "message": "m", "severity": "warning", "node": 7 });
        assert_eq!(serde_json::to_value(&e).unwrap(), read);
        assert_eq!(serde_json::from_value::<Element>(read).unwrap(), e);
    }

    #[test]
    fn a_load_input_takes_only_what_is_given() {
        let input: LoadInput = serde_json::from_value(json!({
            "source": "<p>hi</p>",
            "flags": { "solutionDisplayMode": "buttonRequirePermission",
                       "graphRenderer": "prefigure" },
            "attempt": { "attemptNumber": 2, "maxNumAttempts": 3 },
            "snapshot": {
                "data_format_version": "cells-1",
                "coreKind": "cells",
                "release": "r",
                "variantIndex": 1,
                "state": "{}",
            },
        }))
        .unwrap();
        assert_eq!(input.source, "<p>hi</p>");
        assert!(input.externals.is_empty());
        let flags = input.flags.unwrap();
        assert_eq!(
            flags.solution_display_mode,
            Some(SolutionDisplayMode::ButtonRequirePermission)
        );
        assert_eq!(flags.graph_renderer, Some(GraphRenderer::Prefigure));
        assert_eq!(flags.show_hints, None);
        let attempt = input.attempt.unwrap();
        assert_eq!(attempt.max_num_attempts, Some(3));
        assert_eq!(attempt.auto_submit, None);
        assert_eq!(input.snapshot.unwrap().core_kind, "cells");
    }

    #[test]
    fn a_diagnostic_reads_as_the_utils_record() {
        let d = DiagnosticRecord::Accessibility {
            body: DiagnosticBody {
                message: "m".into(),
                code: Some("c".into()),
                args: None,
                position: None,
                source_doc: None,
            },
            level: 1,
        };
        assert_eq!(
            serde_json::to_value(&d).unwrap(),
            json!({ "type": "accessibility", "message": "m", "code": "c", "level": 1 })
        );
        let resolved = PathResolution::Resolved {
            component: DocumentComponent {
                component: 3,
                component_type: "point".into(),
            },
        };
        assert_eq!(
            serde_json::to_value(&resolved).unwrap(),
            json!({ "status": "resolved",
                    "component": { "component": 3, "componentType": "point" } })
        );
    }
}
