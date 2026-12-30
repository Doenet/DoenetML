//! A DoenetML core organized around a flat list of `f64` cells.
//!
//! Cells are the nodes of the dependency graph; components and props are a
//! naming layer over cell indices.
//!
//! # The pipeline, by type
//!
//! Each stage is one function from the type above it to the type below it.
//! [`Document::load`] runs the build-time stages; [`Document::request`]
//! runs a tick.
//!
//! ```text
//!  bytes: the parser's DAST as JSON or binary
//!    │ dast::load
//!    ▼
//!  Dast           flat, columnar nodes and one string table
//!    │ compile::compile                                        once per load
//!    │   lint → outline → parse → plan → link → seal → share
//!    │   → check (stamps a TemplateGraph, reads it, drops it)
//!    ▼
//!  Compiled       { dast, plans: Plans { templates, .. },
//!    │              diagnostics }
//!    │ build::build(&Compiled, &Session,                       per structure
//!    │              &mut MathStore, &Counts)                         ▲
//!    │   expand → resolve → define → emit                            │
//!    ▼                                                               │
//!  BuildOutput    cells, Vec<Instr>, ComponentTable,                 │
//!    │            and the Session after the build                    │
//!    │ BuildOutput::schedule_built → Program::schedule               │
//!    ▼                                                               │
//!  Document       { built: Built { cells, program, components,       │
//!    │              .. }, session, math, loaded }                    │
//!    │ Document::request(&[Request]),                                │
//!    │ Document::request_points(&[PointRequest])                     │
//!    │   snap → invert → recompute                          per tick │
//!    │   a repeat's count changed: Document::rebuild ────────────────┘
//!    ▼
//!  TickOutcome    the cells that changed, the requests dropped,
//!                 whether it rebuilt
//! ```
//!
//! | Stage | Entry point | Takes | Makes |
//! |---|---|---|---|
//! | Parse | [`dast::load`] | wire-format bytes | [`Dast`](dast::Dast) |
//! | Compile | [`compile::compile`] | [`Dast`](dast::Dast) | [`Compiled`], holding [`Plans`](compile::ir::Plans) and a [`Template`](compile::ir::Template) per document, repeat body and choice branch |
//! | Check (in compile) | [`compile::graph::template_graph_checked`] | the plans | a [`TemplateGraph`](compile::graph::TemplateGraph), read for errors and port attributes |
//! | Build | [`build::build`] | [`Compiled`], [`Session`](session::Session), [`MathStore`](session::MathStore), [`Counts`](session::Counts) | [`BuildOutput`](build::BuildOutput) |
//! | Schedule | [`BuildOutput::schedule_built`](build::BuildOutput::schedule_built) | [`BuildOutput`](build::BuildOutput) | [`Built`] with its [`Program`](program::Program), and the next [`Session`](session::Session) |
//! | Load (all of the above) | [`Document::load`], [`Document::load_dast`] | bytes or a [`Dast`](dast::Dast) | [`Document`] |
//! | Tick | [`Document::request`], [`Document::request_points`] | [`Request`]s, [`PointRequest`]s | [`TickOutcome`] |
//! | Rebuild | [`Document::rebuild`] | the counts the count cells hold | a new [`Built`] |
//!
//! A renderer reads a document through its [`ComponentTable`]: each
//! component's type, name, children and the cell of each prop.
//! `ARCHITECTURE.md` has the full map and `GLOSSARY.md` the vocabulary.
//!
//! New here? Start at [`_guide`].
//!
//! # Modules, in pipeline order
//!
//! - [`_guide`]: reading paths through the crate, by what you came to do.
//! - [`api`] (API): the consumer API's data (ADR 0120), every value a
//!   consumer passes to a document or gets back, as serde types.
//! - [`dast`] (API): the input, the parser's DAST in flat, columnar form.
//! - [`components`] (API): the tag vocabulary: each type's props and where
//!   their values come from.
//! - [`compile`]: the source made, once per load, into the templates every
//!   build stamps. Its API is re-exported here: [`Compiled`], [`diagnose`],
//!   [`lint()`], [`compare_versions`].
//! - [`session`] (API): what a session accumulates and every build reads.
//! - [`build`] (API, for tests): the compile stamped into cells and
//!   instructions; `tests/load_check_is_sound.rs` builds at chosen counts.
//! - [`program`] (API): the instruction set the build emits and a tick runs.
//! - [`sym`] (API): the symbolic engine behind math cells; a math cell holds
//!   a [`Handle`](sym::Handle) into it.
//! - [`document`]: the loaded [`Document`] and its request and read API,
//!   re-exported here.
//! - [`tick`] (API): run time: a request is inverted to essential cells and
//!   recomputed.
//! - [`view`] (API): what a viewer is sent of a document: the flat DAST,
//!   what the host's flags withhold, and each tick's diff (ADR 0120).
//! - [`testing`] (API, `testing` feature): the reference oracle and test
//!   helpers.
//! - [`trace`] (API): named spans over a load.
//! - [`diagnostics`], [`limits`], [`index`], [`error`], [`profile`]: the
//!   crate's own; what a consumer needs of them is re-exported here.
//!
//! A module marked API is `pub` because a consumer (`cells-wasm`,
//! `cells-bench`, `tests/`) imports a path in it; every other module is
//! private, and the contributor docs (`npm run doc`) show it.

// These docs are read with private items (`npm run doc`), so public docs may
// link to private ones.
#![allow(rustdoc::private_intra_doc_links)]
// `pub` means the API: what `cells-wasm`, `cells-bench` and `tests/` may
// import. `pub(crate)` is the interface between stages and modules,
// `pub(in ..)` between a parent and its submodules. Inside a private module
// `pub` would compile as `pub(crate)` and read as API, so it is refused.
#![warn(unreachable_pub)]
// Every item of the API has a doc (`npm run doc:public` is what it reads).
#![warn(missing_docs)]
// What the core computes depends on the source, the seed and what the
// student did, never on a hash map's iteration order (#3044): a loop over a
// `HashMap` or `HashSet` either sorts or says why its order cannot reach an
// output (`tests/replay.rs` checks the outputs).
#![warn(clippy::iter_over_hash_type)]

mod index;

mod aggregate;
pub mod api;
pub mod build;
mod compile;
pub mod components;
pub mod dast;
mod document;
mod error;
pub mod fmath;
pub mod fx;
pub(crate) mod limits;
mod order;
mod profile;
pub mod program;
pub mod session;
mod style;
pub mod sym;
#[cfg(feature = "dast-builder")]
pub mod testing;
pub mod tick;
pub mod trace;
pub mod view;
pub mod words;

/// Reading paths through the crate, by what you came to do. The text of
/// each chapter is a file under `docs/guide/`, readable on GitHub too.
pub mod _guide {
    #[doc = include_str!("../../../docs/guide/renderer.md")]
    pub mod renderer {}
    #[doc = include_str!("../../../docs/guide/component.md")]
    pub mod component {}
    // Written inside `compile`, so its links reach the stages' private
    // modules.
    #[doc(inline)]
    pub use crate::compile::guide as compile;
    #[doc = include_str!("../../../docs/guide/what_happens_when.md")]
    pub mod what_happens_when {}
}

// The API of a loaded document: load it, read it, send it requests.
pub use compile::analysis::Analysis;
pub use compile::compare::signature::{Domain, Input, Signature};
pub use compile::compare::{
    EditFailure, EditReport, compare_signatures, compare_versions, input_signature,
};
pub use compile::lint::lint;
pub use compile::variants::ChosenVariant;
pub use compile::{Compiled, diagnose, lint};
// Diagnostics are made only in the compile (ADR 0013, step D): outside
// it they are read, never made.
pub(crate) use compile::diagnostics;
pub use compile::diagnostics::{Arg as DiagnosticArg, Diagnostic, Kind as DiagnosticKind};
pub use document::{
    ActionView, BoxPlace, Built, CellIdx, Child, CompIdx, ComponentTable, Document, ErrorBox,
    LeadChild, LoadOptions, LoadTimings, NONE, Revealed, RootPath, Submitted, TEXT_BIT,
};
pub use error::{Error, Result};
pub use program::ValueType;
pub use tick::eval::{DirtyClosure, Recompute};
pub use tick::invert::PointRequest;
pub use tick::{Failure, Refusal, RefusalReason, Request, TickOutcome};
pub use words::Words;

/// This build's release id: the crate version and the source revision.
/// Saved state records it in full, and a core of the same minor release
/// restores it (ADR 0148).
pub const RELEASE: &str = env!("CELLS_CORE_RELEASE");

/// The major and minor version of release id `release` (`0.1.0+rev`:
/// `(0, 1)`), or None where it starts with no version.
pub fn release_minor(release: &str) -> Option<(u64, u64)> {
    let version = release.split(['+', '-']).next()?;
    let mut parts = version.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    Some((major, minor))
}

/// Whether a core of release `core` restores state that release `saved`
/// wrote: the same major and minor version, a patch apart or none (ADR
/// 0148, step 4). An id with no version restores only under the same id.
pub fn restores_release(saved: &str, core: &str) -> bool {
    match (release_minor(saved), release_minor(core)) {
        (Some(a), Some(b)) => a == b,
        _ => saved == core,
    }
}
