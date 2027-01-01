//! Browser binding. The renderer reads cells and component tables through
//! typed-array views over wasm memory and writes with cell-addressed
//! requests.

// The boundary of ADR 0114: what comes from outside the core is checked
// here, so nothing in it may panic on input.
#![warn(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::unreachable,
    clippy::indexing_slicing
)]

use cells_core::build::ScopeId;
use cells_core::dast::{NodeId, StrId};
use cells_core::{CellIdx, CompIdx, Document, LoadOptions, PointRequest, Request};
use wasm_bindgen::prelude::*;

#[cfg(feature = "alloc-count")]
mod alloc_count;
mod analysis;
mod host;
mod panic;
#[cfg(test)]
mod positions;
pub use analysis::Analysis;
pub use panic::{install_panic_hooks, take_last_panic_message};

/// Every diagnostic of a document, as a JSON array, from one build through
/// the exhaustive view: every option of every select and every repeat body,
/// whatever the seed or the counts. A function of the wire-format bytes
/// alone. Each entry has `kind` (error, warning, info, accessibility),
/// `code`, `message`, `node` (the DAST node, absent for a finding about the
/// whole document), and `level` and `args` where the kind has them.
#[wasm_bindgen]
pub fn diagnose_json(dast: &[u8]) -> Result<String, JsError> {
    let dast = cells_core::dast::load(dast).map_err(|e| JsError::new(&e.to_string()))?;
    serde_json::to_string(&cells_core::diagnose(&dast)).map_err(|e| JsError::new(&e.to_string()))
}

/// Whether publishing the document `new` over `old` is safe for every
/// student: their saved state then carries over exactly. Both are DAST
/// bytes in either wire format; `renames` is a JSON array of
/// `[oldKey, newKey]` pairs an editor recorded. The result is JSON: `safe`,
/// and `failures`, each with the input's `key`, the `condition` (1 to 3)
/// it fails, its DAST `node` in `new` and `oldNode` in `old` where it has
/// one, and a `reason`. An error when either version does not load under
/// this release, which makes the edit not safe for attempts pinned to it.
#[wasm_bindgen]
pub fn compare_versions_json(old: &[u8], new: &[u8], renames: &str) -> Result<String, JsError> {
    let err = |e: cells_core::Error| JsError::new(&e.to_string());
    let old = cells_core::dast::load(old).map_err(err)?;
    let new = cells_core::dast::load(new).map_err(err)?;
    let renames: Vec<(String, String)> = if renames.trim().is_empty() {
        Vec::new()
    } else {
        serde_json::from_str(renames).map_err(|e| JsError::new(&e.to_string()))?
    };
    let report = cells_core::compare_versions(&old, &new, &renames).map_err(err)?;
    let failures: Vec<serde_json::Value> = report
        .failures
        .iter()
        .map(|f| {
            serde_json::json!({
                "key": f.key,
                "condition": f.condition,
                "node": f.node,
                "oldNode": f.old_node,
                "reason": f.reason,
            })
        })
        .collect();
    Ok(serde_json::json!({ "safe": report.safe(), "failures": failures }).to_string())
}

#[wasm_bindgen]
pub struct Core {
    doc: Document,
    timings: cells_core::LoadTimings,
    last_rebuilt: bool,
    last_rebuild_error: Option<String>,
    /// The last tick's failure of the core, as JSON.
    last_failure: Option<String>,
    /// What the last tick refused (`doenet-w0223`, `cells-action-refused`,
    /// `cells-too-large`), as JSON: said once, never kept (step D).
    last_refusals: String,
    /// The ids of the load's `words` that were refused, as JSON.
    refused_words: String,
    /// The flat DAST a viewer is sent (ADR 0120, step 5), once
    /// `view_enable` asks for one: each tick then updates it.
    view: Option<cells_core::view::View>,
    /// The change to the view's flat DAST since it was last taken: the
    /// ticks', merged.
    last_view_diff: Option<cells_core::api::TreeChanges>,
}

#[wasm_bindgen]
extern "C" {
    /// The host's renderer of style descriptions.
    #[wasm_bindgen(
        typescript_type = "{ render(request: string, sides: number): string | undefined }"
    )]
    pub type StyleDescriber;

    /// The description `request` asks for (`cells_core::words::Describe`).
    #[wasm_bindgen(method, catch)]
    fn render(this: &StyleDescriber, request: &str, sides: f64) -> Result<Option<String>, JsValue>;

    /// The host's renderer of a style's descriptions in the language of a
    /// document in the document, by its `lang` in lower case (#5574).
    #[wasm_bindgen(
        typescript_type = "{ render(lang: string, request: string, sides: number): string | undefined }"
    )]
    pub type NestedDescriber;

    /// The description `request` asks for, in `lang`.
    #[wasm_bindgen(method, catch)]
    fn render(
        this: &NestedDescriber,
        lang: &str,
        request: &str,
        sides: f64,
    ) -> Result<Option<String>, JsValue>;

    /// The host's reader of its source.
    #[wasm_bindgen(typescript_type = "{ written(node: number): string | undefined }")]
    pub type SourceReader;

    /// The source of the element at `node` (`LoadOptions::written`).
    #[wasm_bindgen(method, catch)]
    fn written(this: &SourceReader, node: u32) -> Result<Option<String>, JsValue>;
}

#[wasm_bindgen]
impl Core {
    /// Load a document from either wire format (detected by content) and
    /// compute its initial values. `seed` is the document seed load-time
    /// choices draw from (0 without one). With `prune` false every prop of
    /// every component is computed, for a reader of props no renderer reads.
    /// With `state`, `save_state`'s JSON, the document comes back where the
    /// session left it. With `variant`, a variant index as the current
    /// core's `requestedVariantIndex` takes it, the document loads as that
    /// variant (ADR 0085), whose seed replaces `seed`. `max_num_attempts`
    /// and `auto_submit` are the host's flags (`LoadOptions`). `words` is
    /// the words of the document's language as JSON, an object from
    /// `@doenet/i18n` message id to the rendered message
    /// (`cells_core::words`); without it the document shows English.
    /// `show_correctness` and `show_feedback` are the host's flags, true
    /// without them. `load_seed`, a seed of the load's own apart from the
    /// variant's, is what a sampler without `variantDeterminesSeed` draws
    /// from: the host gives a fresh one per new load (#3011); a reload's
    /// state brings back the draws. `solution_display_mode` is the host's
    /// `solutionDisplayMode`, `button` without it. `initialize_counters` is
    /// the host's `initializeCounters` as JSON, an array of `[tag, number]`
    /// in the order given. `describe` renders a
    /// style's description in the document's language
    /// (`cells_core::words::Describe`, #2983); without it they are English.
    /// `written` gives the source of an element by its node in the DAST
    /// (`LoadOptions::written`), which a `doenetML` shows; without it the
    /// element is written back from the DAST. `nested_words` is the words of
    /// each language a document in the document writes, JSON as `words` by
    /// its `lang` in lower case, and `nested_describe` renders a style's
    /// description in it (#5574).
    #[wasm_bindgen(constructor)]
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        dast: Vec<u8>,
        seed: Option<f64>,
        prune: Option<bool>,
        state: Option<String>,
        variant: Option<f64>,
        max_num_attempts: Option<f64>,
        auto_submit: Option<bool>,
        words: Option<String>,
        sites: Option<String>,
        show_correctness: Option<bool>,
        show_feedback: Option<bool>,
        load_seed: Option<f64>,
        solution_display_mode: Option<String>,
        initialize_counters: Option<String>,
        describe: Option<StyleDescriber>,
        written: Option<SourceReader>,
        nested_words: Option<String>,
        nested_describe: Option<NestedDescriber>,
    ) -> Result<Core, JsError> {
        // The reference sites (a core API `showReference`, ADR 0120): a JSON
        // array of `[reference, at]`, each a DAST macro node, `at` null for
        // the root.
        let sites: Vec<(String, Option<String>)> = match sites {
            Some(json) => {
                let raw: Vec<(serde_json::Value, serde_json::Value)> =
                    serde_json::from_str(&json).map_err(|e| JsError::new(&e.to_string()))?;
                raw.into_iter()
                    .map(|(r, at)| (r.to_string(), (!at.is_null()).then(|| at.to_string())))
                    .collect()
            }
            None => Vec::new(),
        };
        let initialize_counters: Vec<(String, f64)> = match initialize_counters {
            Some(json) => serde_json::from_str(&json).map_err(|e| JsError::new(&e.to_string()))?,
            None => Vec::new(),
        };
        let words = match words {
            Some(json) => cells_core::Words::from_json(&json).map_err(|e| JsError::new(&e))?,
            None => cells_core::Words::default(),
        };
        let words = match describe {
            Some(d) => words.describing(std::sync::Arc::new(move |request: &str, sides| {
                d.render(request, sides).ok().flatten()
            })),
            None => words,
        };
        let words = match nested_words {
            Some(json) => {
                let describe = nested_describe.map(std::sync::Arc::new);
                let nested = cells_core::Words::nested_from_json(&json)
                    .map_err(|e| JsError::new(&e))?
                    .into_iter()
                    .map(|(lang, words)| {
                        let words = match &describe {
                            Some(d) => {
                                let (d, lang) = (d.clone(), lang.clone());
                                words.describing(std::sync::Arc::new(
                                    move |request: &str, sides| {
                                        d.render(&lang, request, sides).ok().flatten()
                                    },
                                ))
                            }
                            None => words,
                        };
                        (lang, words)
                    });
                words.with_nested(nested.collect())
            }
            None => words,
        };
        let refused_words = serde_json::to_string(words.refused()).unwrap_or_else(|_| "[]".into());
        // Every field is given unless a feature adds one (`testing`).
        #[allow(clippy::needless_update)]
        let (mut doc, timings) = Document::load_owned(
            dast,
            LoadOptions {
                seed: seed.unwrap_or(0.0) as u64,
                prune: prune.unwrap_or(true),
                variant,
                max_num_attempts,
                auto_submit: auto_submit.unwrap_or(false),
                words,
                sites,
                written: written.map(|w| {
                    cells_core::HostSource(std::sync::Arc::new(move |node| {
                        w.written(node).ok().flatten()
                    }))
                }),
                show_correctness: show_correctness.unwrap_or(true),
                show_feedback: show_feedback.unwrap_or(true),
                solution_display_mode: match solution_display_mode.as_deref() {
                    Some("displayed") => cells_core::api::SolutionDisplayMode::Displayed,
                    Some("none") => cells_core::api::SolutionDisplayMode::None,
                    // How a button asks the host is the host's.
                    _ => cells_core::api::SolutionDisplayMode::Button,
                },
                initialize_counters,
                load_seed: load_seed.map(|s| s as u64),
                ..Default::default()
            },
        )
        .map_err(|e| JsError::new(&e.to_string()))?;
        if let Some(state) = state {
            doc.restore_state(&state)
                .map_err(|e| JsError::new(&e.to_string()))?;
        }
        Ok(Core {
            doc,
            timings,
            last_rebuilt: false,
            last_rebuild_error: None,
            last_failure: None,
            last_refusals: "[]".into(),
            refused_words,
            view: None,
            last_view_diff: None,
        })
    }

    /// The ids of the load's `words` refused because a word held a
    /// template's placeholder character where it would be misread, as a
    /// JSON array; their English stays.
    pub fn refused_words_json(&self) -> String {
        self.refused_words.clone()
    }

    /// The variant the document was loaded as (ADR 0085), as JSON:
    /// `{index, name, seed, allPossibleVariants, allVariantNames,
    /// uniqueIndex}`; `null` for a document loaded at a seed.
    pub fn variant_json(&self) -> String {
        match &self.doc.session.variant {
            None => "null".into(),
            Some(v) => serde_json::json!({
                "index": v.index,
                "name": v.name,
                "seed": v.seed,
                "allPossibleVariants": v.all_possible,
                "allVariantNames": v.all_names,
                "uniqueIndex": v.unique_index,
            })
            .to_string(),
        }
    }

    /// What the document's variant components picked, as the current
    /// core's `generatedVariantInfo` (ADR 0085), as JSON; `null` when this
    /// core does not report it.
    pub fn generated_variant_json(&self) -> String {
        self.doc
            .generated_variant()
            .map_or_else(|| "null".into(), |v| v.to_string())
    }

    /// This core's release id: saved state records it in full, and a core
    /// of the same minor release and no earlier patch restores it (ADR
    /// 0148).
    pub fn release_id() -> String {
        cells_core::RELEASE.to_string()
    }

    /// How many cells a curve's `samples` prop heads: its samples over the
    /// graph's x-range, evenly spaced from `xmin` to `xmax`.
    pub fn n_samples(&self) -> usize {
        cells_core::program::SAMPLES
    }

    /// The session's state as JSON: every essential cell a student
    /// touched, whether or not it equals its default, by its stable key,
    /// with the copies a student made and what they changed in a scope the
    /// document no longer holds (ADR 0017, ADR 0148).
    pub fn save_state(&self) -> String {
        self.doc.save_state()
    }

    /// Parse what a student typed into the engine: the value to request on
    /// a mathInput's `expr` cell.
    pub fn parse_math(&mut self, text: &str) -> Result<f64, JsError> {
        self.doc.parse_math(text).map_err(|e| JsError::new(&e))
    }

    /// The number typed text `text` is, as the current core evaluates a
    /// math to a number (`3/4` is 0.75, `pi` is π; VALUES-2.8): what to
    /// write to a math input bound to a number, in place of JS
    /// `Number(text)`. NaN for text that is no real number, blank included
    /// (CORE-REQUESTS row 173).
    pub fn number_of_text(&mut self, text: &str) -> f64 {
        self.doc.number_of_text(text)
    }

    /// Parse math text typed into math input `input`: a list where it is a
    /// `<mathInput list>` (LISTS-1.7), else one value.
    pub fn parse_math_for(&mut self, input: u32, text: &str) -> Result<f64, JsError> {
        if (input as usize) >= self.doc.n_components() {
            return Err(JsError::new("no such component"));
        }
        self.doc
            .parse_math_for(CompIdx::new(input), text)
            .map_err(|e| JsError::new(&e))
    }

    /// Parse LaTeX typed into math input `input` (MathQuill's, #3359), as
    /// the current core reads it, with the input's options: the value to
    /// request on its `expr` cell, or to act on with
    /// `updateImmediateValue`. LaTeX that does not parse, or a list where
    /// the input holds one value, is refused.
    pub fn parse_math_latex_for(&mut self, input: u32, latex: &str) -> Result<f64, JsError> {
        if (input as usize) >= self.doc.n_components() {
            return Err(JsError::new("no such component"));
        }
        self.doc
            .parse_math_latex_for(CompIdx::new(input), latex)
            .map_err(|e| JsError::new(&e))
    }

    /// Whether what is typed into math input `input` has its multi-letter
    /// symbols split (a literal `splitSymbols="false"` keeps them whole,
    /// ADR 0098).
    pub fn splits_symbols(&self, input: u32) -> bool {
        (input as usize) >= self.doc.n_components() || self.doc.splits_symbols(CompIdx::new(input))
    }

    /// The value to request on a text input's cell for what a student
    /// typed: `text` under an id of its own (a typed text, past every id
    /// of the string table), not interned. The next tick that writes it
    /// makes it the input's text, replacing the one before; a tick that
    /// does not drops it. Read it back with `typed_string`.
    pub fn typed_text(&mut self, text: &str) -> f64 {
        self.doc.typed_text(text)
    }

    /// Whether text cell value `id` is a typed text (`typed_text`), which
    /// `typed_string` reads, not the string table.
    pub fn is_typed(&self, id: f64) -> bool {
        cells_core::program::Typed::is_typed(id)
    }

    /// The current text of typed text `id`, or undefined when it is not
    /// held: what a text cell holding it shows. Read on each use, since an
    /// input's next keystroke drops it.
    pub fn typed_string(&self, id: f64) -> Option<String> {
        self.doc.session.typed.get(id).map(str::to_string)
    }

    /// The bytes of the typed texts the session holds.
    pub fn typed_bytes(&self) -> usize {
        self.doc.typed_held().1
    }

    /// Pointer to the cell array inside wasm memory. Valid until the next
    /// call that may allocate; callers re-derive their view after each call.
    pub fn cells_ptr(&self) -> *const f64 {
        self.doc.cells.as_ptr()
    }

    pub fn cells_len(&self) -> usize {
        self.doc.cells.len()
    }

    pub fn n_essential(&self) -> usize {
        self.doc.n_essential
    }

    /// The load's spans as JSON: name, depth, start and duration in
    /// milliseconds from the start of the load, and the work counted inside
    /// each.
    pub fn load_trace_json(&self) -> String {
        cells_core::trace::to_json(&self.timings.spans)
    }

    /// Stage timings from loading, in milliseconds, as JSON.
    pub fn load_timings_json(&self) -> String {
        let t = &self.timings;
        format!(
            r#"{{"deserialize":{},"build":{},"schedule":{},"initial_compute":{},"cycle_check":{},"passes":{},"structural_depth":{}}}"#,
            t.deserialize.as_secs_f64() * 1e3,
            t.build.as_secs_f64() * 1e3,
            t.schedule.as_secs_f64() * 1e3,
            t.initial_compute.as_secs_f64() * 1e3,
            t.cycle_check.as_secs_f64() * 1e3,
            t.passes,
            t.structural_depth
        )
    }

    // ---- component tables -------------------------------------------------
    //
    // The renderer reads the columnar component layer directly through typed
    // array views over wasm memory, the same way it reads cells. There is no
    // serialized manifest. Pointers are valid until the next allocating call.

    pub fn root(&self) -> u32 {
        self.doc.root.get()
    }

    pub fn n_components(&self) -> usize {
        self.doc.n_components()
    }

    /// `u16` per component: the `ComponentType` discriminant, in the order
    /// of `type_tags()`.
    pub fn comp_type_ptr(&self) -> *const u16 {
        self.doc.components.component_type.as_ptr() as *const u16
    }

    /// Tag names indexed by type discriminant, JSON array.
    pub fn type_tags(&self) -> String {
        serde_json::to_string(
            &cells_core::components::ComponentType::ALL
                .iter()
                .map(|k| k.tag())
                .collect::<Vec<_>>(),
        )
        .unwrap_or_else(|_| "[]".into())
    }

    /// Per type, in the order of `type_tags()`, the types of child it uses
    /// only one of (REFERENCES-1.7, `ComponentDef::read_once`), by
    /// discriminant: JSON array of arrays.
    pub fn type_read_once(&self) -> String {
        serde_json::to_string(
            &cells_core::components::ComponentType::ALL
                .iter()
                .map(|k| {
                    k.def()
                        .read_once
                        .iter()
                        .map(|&t| t as u16)
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>(),
        )
        .unwrap_or_else(|_| "[]".into())
    }

    /// Prop names per type, JSON array of arrays, in the order of `type_tags()`.
    pub fn type_props(&self) -> String {
        serde_json::to_string(
            &cells_core::components::ComponentType::ALL
                .iter()
                .map(|k| k.prop_defs().iter().map(|p| p.name).collect::<Vec<_>>())
                .collect::<Vec<_>>(),
        )
        .unwrap_or_else(|_| "[]".into())
    }

    /// Per component type, the names of its props that echo an attribute
    /// (ADR 0124): props for references, which the bridge's by-name lookup
    /// does not see, since the renderer reads the attribute as written.
    pub fn type_echoes(&self) -> String {
        serde_json::to_string(
            &cells_core::components::ComponentType::ALL
                .iter()
                .map(|k| {
                    k.prop_defs()
                        .iter()
                        .filter(|p| p.echo.is_some())
                        .map(|p| p.name)
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>(),
        )
        .unwrap_or_else(|_| "[]".into())
    }

    pub fn comp_name_ptr(&self) -> *const u32 {
        StrId::u32_ptr(&self.doc.components.name)
    }
    pub fn comp_parent_ptr(&self) -> *const u32 {
        CompIdx::u32_ptr(&self.doc.components.parent)
    }
    pub fn comp_prop_base_ptr(&self) -> *const u32 {
        self.doc.components.prop_base.as_ptr()
    }
    pub fn prop_cells_ptr(&self) -> *const u32 {
        CellIdx::u32_ptr(&self.doc.components.prop_cells)
    }
    pub fn prop_cells_len(&self) -> usize {
        self.doc.components.prop_cells.len()
    }
    pub fn comp_child_start_ptr(&self) -> *const u32 {
        self.doc.components.child_start.as_ptr()
    }
    pub fn comp_child_count_ptr(&self) -> *const u32 {
        self.doc.components.child_count.as_ptr()
    }
    pub fn child_list_ptr(&self) -> *const u32 {
        // `ChildEntry` is a `u32` (`repr(transparent)`): a component, or a
        // string id with `TEXT_BIT` set.
        self.doc.components.child_list.as_ptr() as *const u32
    }
    pub fn child_list_len(&self) -> usize {
        self.doc.components.child_list.len()
    }
    /// Stable identity across rebuilds: DAST node (NONE if synthesized) and scope.
    pub fn comp_node_ptr(&self) -> *const u32 {
        NodeId::u32_ptr(&self.doc.components.dast_node)
    }
    pub fn comp_scope_ptr(&self) -> *const u32 {
        ScopeId::u32_ptr(&self.doc.components.scope)
    }
    /// The component each one is a reference to, or `u32::MAX`.
    pub fn comp_referent_ptr(&self) -> *const u32 {
        CompIdx::u32_ptr(&self.doc.components.referent)
    }
    /// String table: `n_strings + 1` offsets into the UTF-8 byte blob.
    pub fn string_offsets_ptr(&self) -> *const u32 {
        self.doc.strings.offsets.as_ptr()
    }
    pub fn n_strings(&self) -> usize {
        self.doc.strings.len()
    }
    pub fn string_bytes_ptr(&self) -> *const u8 {
        self.doc.strings.bytes.as_ptr()
    }
    pub fn string_bytes_len(&self) -> usize {
        self.doc.strings.bytes.len()
    }

    /// Apply cell-addressed requests. Returns the changed cell indices. When
    /// the tick rebuilt the document (`last_rebuilt`), the list is empty and
    /// every pointer and length above must be re-read. A request on a cell
    /// that is not interactive (`interactive_cells`) is refused.
    pub fn request(&mut self, cells: &[u32], values: &[f64]) -> Vec<u32> {
        let reqs: Vec<Request> = cells
            .iter()
            .zip(values)
            .map(|(&cell, &value)| Request {
                cell: CellIdx::new(cell),
                value,
            })
            .collect();
        self.apply(&reqs, &[])
    }

    /// Holds every `<sort>`'s order where it is (`on`), as a reader's drag
    /// opens, or lets it follow its operands again, as it ends (ADR 0120's
    /// drag identity, #4314). Returns the changed cell indices, as
    /// `request` does.
    pub fn pin_sorts(&mut self, on: bool) -> Vec<u32> {
        self.act(|doc| doc.pin_sorts(on))
    }

    /// `request`, made by a reader of component `comp`, an input: refused
    /// while `comp` is disabled (ADR 0122), whichever cells it names.
    pub fn request_from(&mut self, comp: u32, cells: &[u32], values: &[f64]) -> Vec<u32> {
        let reqs: Vec<Request> = cells
            .iter()
            .zip(values)
            .map(|(&cell, &value)| Request {
                cell: CellIdx::new(cell),
                value,
            })
            .collect();
        let comp = CompIdx::new(comp);
        self.act(|doc| doc.request_from(comp, &reqs))
    }

    /// Points dragged together, as `x0, y0, x1, y1, ...`: one point group,
    /// so a constrained point carries the others with it.
    pub fn request_points(&mut self, cells: &[u32], values: &[f64]) -> Vec<u32> {
        let pts: Vec<PointRequest> = cells
            .as_chunks::<2>()
            .0
            .iter()
            .zip(values.as_chunks::<2>().0)
            .map(|(&[x, y], &values)| PointRequest {
                cells: [CellIdx::new(x), CellIdx::new(y)],
                values,
            })
            .collect();
        self.apply(&[], &[pts])
    }

    /// Requests and points dragged together, as one tick: `cells` and
    /// `values` as `request` takes them, `point_cells` and `point_values`
    /// one point group as `request_points` takes it (the core API's
    /// `request`, ADR 0120).
    pub fn request_with_points(
        &mut self,
        cells: &[u32],
        values: &[f64],
        point_cells: &[u32],
        point_values: &[f64],
    ) -> Vec<u32> {
        let reqs: Vec<Request> = cells
            .iter()
            .zip(values)
            .map(|(&cell, &value)| Request {
                cell: CellIdx::new(cell),
                value,
            })
            .collect();
        let pts: Vec<PointRequest> = point_cells
            .as_chunks::<2>()
            .0
            .iter()
            .zip(point_values.as_chunks::<2>().0)
            .map(|(&[x, y], &values)| PointRequest {
                cells: [CellIdx::new(x), CellIdx::new(y)],
                values,
            })
            .collect();
        let groups: &[Vec<PointRequest>] = if pts.is_empty() { &[] } else { &[pts] };
        self.apply(&reqs, groups)
    }

    /// Submit an answer, an action: copy its live responses into its
    /// submitted cells and count the submission, as one tick. Returns the
    /// changed cells.
    pub fn submit(&mut self, answer: u32) -> Vec<u32> {
        if (answer as usize) >= self.doc.n_components() {
            return Vec::new();
        }
        self.act(|doc| doc.submit(CompIdx::new(answer)))
    }

    /// Press a `<triggerSet>` or a lone `<updateValue>`, an action: each
    /// `<updateValue>` under it sets its target, as one tick. Returns the
    /// changed cells.
    pub fn trigger(&mut self, comp: u32) -> Vec<u32> {
        if (comp as usize) >= self.doc.n_components() {
            return Vec::new();
        }
        self.act(|doc| doc.trigger(CompIdx::new(comp)))
    }

    /// Carry out a component's action by name (ADR 0040), as one tick
    /// with its follow-ups (ADR 0042): a click on a point
    /// (`pointClicked`) that a button waits on. Nothing happens when its
    /// type lists no such action. Returns the changed cells.
    pub fn act_by_name(&mut self, comp: u32, name: &str) -> Vec<u32> {
        if (comp as usize) >= self.doc.n_components() {
            return Vec::new();
        }
        self.act(|doc| doc.act(CompIdx::new(comp), name, &[]))
    }

    /// Carry out a component's action by name with its arguments, as
    /// [`Self::act_by_name`]: a choice input's `updateSelectedIndices`
    /// with the places chosen (ADR 0077, amended). A click or a focus
    /// (`pointClicked`, `polygonFocused`) takes the id of the reader's
    /// gesture, a number (its event's time), if any: what waits on several
    /// objects one gesture lands on is pressed once (#3346). Returns the
    /// changed cells.
    pub fn act_with(&mut self, comp: u32, name: &str, args: Vec<f64>) -> Vec<u32> {
        if (comp as usize) >= self.doc.n_components() {
            return Vec::new();
        }
        self.act(|doc| doc.act(CompIdx::new(comp), name, &args))
    }

    /// When the host next calls `setTime`, in ms (ADR 0120, Decision 1):
    /// `-inf` for at once, NaN when nothing waits for the time.
    pub fn next_wake_at(&self) -> f64 {
        self.doc.next_wake_at().unwrap_or(f64::NAN)
    }

    /// The first animation that time `now` steps, by calling its
    /// `animateTo` with `now`; `u32::MAX` when none.
    pub fn animation_due(&self, now: f64) -> u32 {
        self.doc
            .animation_due(now)
            .map_or(u32::MAX, |c| c.index() as u32)
    }

    /// A renderer's `recordVisibilityChange` (CORE-REQUESTS row 136):
    /// `comp` came into the reader's view (`visible`) or left it, at `now`
    /// (ms). False for a type the current core does not measure.
    pub fn record_visibility(&mut self, comp: u32, visible: bool, now: f64) -> bool {
        self.doc.record_visibility(CompIdx::new(comp), visible, now)
    }

    /// The `isVisible` event's body (`verb`, `object`, `result`) for the
    /// seconds each component was in view since the last call, at `now`
    /// (ms), as JSON; none when there is nothing to send. The host calls it
    /// every minute, as the current core's timer does.
    pub fn take_visibility_event_json(&mut self, now: f64) -> Option<String> {
        self.doc
            .take_visibility_event(now)
            .map(|event| event.to_string())
    }

    /// Suspend the measuring (the reader idle three minutes, or the page
    /// hidden), with the last event's body as
    /// [`Self::take_visibility_event_json`] gives it.
    pub fn suspend_visibility_json(&mut self, now: f64) -> Option<String> {
        self.doc
            .suspend_visibility(now)
            .map(|event| event.to_string())
    }

    /// Resume a suspended measuring from `now` (ms): the reader acted.
    pub fn resume_visibility(&mut self, now: f64) {
        self.doc.resume_visibility(now);
    }

    /// The inputs an answer's responses read.
    pub fn answer_inputs(&self, answer: u32) -> Vec<u32> {
        if (answer as usize) >= self.doc.n_components() {
            return Vec::new();
        }
        raw_comps(self.doc.answer_inputs(CompIdx::new(answer)))
    }

    /// The answer whose credit input `input` shows (its own, or one its
    /// `forAnswer` names), if any.
    pub fn input_answer(&self, input: u32) -> Option<u32> {
        if (input as usize) >= self.doc.n_components() {
            return None;
        }
        self.doc.input_answer(CompIdx::new(input)).map(CompIdx::get)
    }

    /// The cell of input `input`'s own credit under `answer`, which holds
    /// one when the answer colors its inputs separately (ADR 0077) and is
    /// NaN where the input shows the answer's credit; none when no
    /// response of the answer reads the input.
    pub fn answer_input_credit(&self, answer: u32, input: u32) -> Option<u32> {
        let n = self.doc.n_components();
        if (answer as usize) >= n || (input as usize) >= n {
            return None;
        }
        self.doc
            .answer_input_credit(CompIdx::new(answer), CompIdx::new(input))
            .map(|c| c.get())
    }

    /// The name of each input an answer's responses read, in the order of
    /// `answer_inputs`, as a field of its responses reaches it (ANSWERS-1.2): ""
    /// for one with no name.
    pub fn answer_response_names(&self, answer: u32) -> Vec<String> {
        if (answer as usize) >= self.doc.n_components() {
            return Vec::new();
        }
        self.doc
            .answer_response_names(CompIdx::new(answer))
            .into_iter()
            .map(Option::unwrap_or_default)
            .collect()
    }

    /// The source of each response an answer records, in the order of
    /// `answer_submitted`: the name a field of its responses reaches its
    /// input by (ANSWERS-1.2), "" for a value it records or an input with
    /// no name. A submitted event's `responseSources`.
    pub fn answer_response_sources(&self, answer: u32) -> Vec<String> {
        if (answer as usize) >= self.doc.n_components() {
            return Vec::new();
        }
        self.doc
            .answer_response_sources(CompIdx::new(answer))
            .into_iter()
            .map(Option::unwrap_or_default)
            .collect()
    }

    /// The responses an answer last submitted, for the event a host
    /// records, in JSON: each its `response`, `text`, `componentType` and
    /// `source`, read just after the submission.
    pub fn answer_submission_json(&self, answer: u32) -> String {
        if (answer as usize) >= self.doc.n_components() {
            return "[]".into();
        }
        serde_json::to_string(&self.doc.submission(CompIdx::new(answer)))
            .unwrap_or_else(|_| "[]".into())
    }

    /// The text a host records of the choice that choice input `input`
    /// shows at `place`, from 1 (a `selected` event's `responseText`); none
    /// for no such place.
    pub fn choice_recorded_text(&self, input: u32, place: f64) -> Option<String> {
        if (input as usize) >= self.doc.n_components() {
            return None;
        }
        self.doc.choice_recorded_text(CompIdx::new(input), place)
    }

    /// The text of the choice that choice input `input` shows at `place`,
    /// from 1, as it is shown; none for no such place.
    pub fn choice_shown_text(&self, input: u32, place: f64) -> Option<String> {
        if (input as usize) >= self.doc.n_components() {
            return None;
        }
        self.doc.choice_shown_text(CompIdx::new(input), place)
    }

    /// Whether math input `input` takes a list (`<mathInput list>`, or the
    /// input an answer whose content is a list makes).
    pub fn takes_list(&self, input: u32) -> bool {
        (input as usize) < self.doc.n_components() && self.doc.takes_list(CompIdx::new(input))
    }

    /// An answer's submitted cells, one per response it records (a blank
    /// `response=` records none).
    pub fn answer_submitted(&self, answer: u32) -> Vec<u32> {
        if (answer as usize) >= self.doc.n_components() {
            return Vec::new();
        }
        self.doc
            .answer_recorded(CompIdx::new(answer))
            .into_iter()
            .map(|(submitted, _)| submitted.get())
            .collect()
    }

    /// The submitted entries of an answer's own list response (a
    /// `<choiceInput selectMultiple>`'s places, in the order chosen, the
    /// missing value past its length; ADR 0077, amended): its own
    /// response in `answer_submitted`. Empty when its response is one
    /// value.
    pub fn answer_submitted_list(&self, answer: u32) -> Vec<u32> {
        if (answer as usize) >= self.doc.n_components() {
            return Vec::new();
        }
        self.doc
            .answer_submitted_list(CompIdx::new(answer))
            .into_iter()
            .map(|c| c.get())
            .collect()
    }

    /// What was submitted since this was last asked, in turn, three numbers
    /// each: the answer or component scored as one block, or before its
    /// answers the container whose check work was pressed; which of its
    /// submissions it was, from 1; and the attempts it left, NaN where its
    /// own submissions take none. Of an answer and its extends, the ones
    /// pressed or submitted by a check work.
    pub fn take_submitters(&mut self) -> Vec<f64> {
        self.doc
            .take_submitters()
            .into_iter()
            .flat_map(|s| [f64::from(s.comp.get()), s.number, s.left])
            .collect()
    }

    /// The scored item of the document that `answer` counts in: its number,
    /// from 1, and its component, `answer` or the outermost container around
    /// it that aggregates its scores. Empty for one that is no part of the
    /// score.
    pub fn scored_item(&self, answer: u32) -> Vec<u32> {
        if (answer as usize) >= self.doc.n_components() {
            return Vec::new();
        }
        self.doc
            .scored_item(CompIdx::new(answer))
            .map(|(number, item)| vec![number as u32, item.get()])
            .unwrap_or_default()
    }

    /// The input each response in `answer_submitted` reads, in its order:
    /// `u32::MAX` for a value the answer records (ADR 0098).
    pub fn answer_recorded_inputs(&self, answer: u32) -> Vec<u32> {
        if (answer as usize) >= self.doc.n_components() {
            return Vec::new();
        }
        self.doc
            .answer_recorded(CompIdx::new(answer))
            .into_iter()
            .map(|(_, input)| input.map_or(u32::MAX, |c| c.get()))
            .collect()
    }

    fn apply(&mut self, reqs: &[Request], groups: &[Vec<PointRequest>]) -> Vec<u32> {
        self.act(|doc| doc.request_with_groups(reqs, groups))
    }

    /// One tick, its outcome recorded for the rebuild getters.
    fn act(&mut self, tick: impl FnOnce(&mut Document) -> cells_core::TickOutcome) -> Vec<u32> {
        let tick = tick(&mut self.doc);
        if let Some(view) = self.view.as_mut() {
            let diff = view.after_tick(&self.doc, &tick);
            self.last_view_diff = Some(match self.last_view_diff.take() {
                Some(earlier) => view.merge_diffs(earlier, diff),
                None => diff,
            });
        }
        self.last_rebuilt = tick.rebuilt;
        self.last_rebuild_error = tick.rebuild_error;
        self.last_failure = tick
            .failure
            .map(|f| serde_json::to_string(&f).unwrap_or_default());
        self.last_refusals = serde_json::to_string(&tick.refusals).unwrap_or_else(|_| "[]".into());
        raw_cells(tick.changed)
    }

    // ---- by name ----------------------------------------------------------
    //
    // What the core resolves by name, for the bridge (ADR 0020) and for the
    // benchmark, which drives this core through an adapter
    // (`packages/benchmark/src/cells-adapter`). Everything the component table
    // holds, the adapter reads from the bridge's view of the columns above
    // instead.

    /// Component index of a dotted path as the tests write it
    /// (`"g.Ps[2]"`), or `u32::MAX`.
    pub fn resolve_path(&self, path: &str) -> u32 {
        self.doc.resolve_path(path).map_or(u32::MAX, CompIdx::get)
    }

    /// Component index of a path from the document as `$path` resolves
    /// it (no bare name reaches into a repeat): -1 when it names nothing,
    /// -2 when more than one component bears its name.
    pub fn resolve_root_path(&self, path: &str) -> f64 {
        match self.doc.resolve_root_path(path) {
            cells_core::RootPath::Resolved(c) => c.get() as f64,
            cells_core::RootPath::NotFound => -1.0,
            cells_core::RootPath::NotUnique => -2.0,
        }
    }

    /// Component index of a dotted path as the component `origin` sees
    /// it, as a reference written there resolves (a `<ref>` in a repeat
    /// names its own iteration's section, #2947), or `u32::MAX`. An
    /// `origin` past the table resolves from the document.
    pub fn resolve_path_from(&self, path: &str, origin: u32) -> u32 {
        let origin = ((origin as usize) < self.doc.n_components()).then(|| CompIdx::new(origin));
        self.doc
            .resolve_path_from(path, origin)
            .map_or(u32::MAX, CompIdx::get)
    }

    pub fn component_tag(&self, idx: u32) -> Option<String> {
        if (idx as usize) < self.doc.n_components() {
            Some(self.doc.component_type(CompIdx::new(idx)).tag().to_string())
        } else {
            None
        }
    }

    /// Cells of a prop by name, including combined (`coords`, `center`) and
    /// list (`points`, `vertices`) props; empty if no such prop.
    pub fn prop_cells(&self, idx: u32, prop: &str) -> Vec<u32> {
        if (idx as usize) >= self.doc.n_components() {
            return Vec::new();
        }
        raw_cells(
            self.doc
                .prop_cells(CompIdx::new(idx), prop)
                .unwrap_or_default(),
        )
    }

    /// Whether a cell is essential (state), a constant, or derived.
    pub fn cell_class(&self, cell: u32) -> String {
        let cell = CellIdx::new(cell);
        if self.doc.is_essential(cell) {
            "essential".into()
        } else if self.doc.is_const(cell) {
            "constant".into()
        } else {
            "derived".into()
        }
    }

    /// What a cell's value means: "number", "text" (a string id) or
    /// "math" (an expression handle). An entry of a math list may hold
    /// either a number or an expression (ADR 0041).
    pub fn cell_holds(&self, cell: u32) -> String {
        match self.doc.value_types.get(cell as usize) {
            Some(cells_core::ValueType::Text) => "text".into(),
            Some(cells_core::ValueType::Math) => "math".into(),
            _ => "number".into(),
        }
    }

    /// Every cell a renderer may request, ascending; new indices after a
    /// rebuild.
    pub fn interactive_cells(&self) -> Vec<u32> {
        raw_cells(self.doc.interactive_cells())
    }

    /// Every cell a renderer may read or a grader reads, ascending; new
    /// indices after a rebuild.
    pub fn output_cells(&self) -> Vec<u32> {
        raw_cells(self.doc.output_cells())
    }

    /// Whether the document computes `cell`: with `prune` (the default), a
    /// cell no output and nothing in the core reads is left uncomputed, and
    /// its value is not the prop's. For a reader of public properties on a
    /// pruned document (the core API's `readProperties`, ADR 0120).
    pub fn is_live(&self, cell: u32) -> bool {
        self.doc.is_live(CellIdx::new(cell))
    }

    /// Whether a consumer may request prop `prop` of component `comp`,
    /// unless a hold refuses it (`is_held`): its component's definition
    /// marks each of its cells interactive. The core API's `writable`
    /// (ADR 0120).
    pub fn is_writable_prop(&self, comp: u32, prop: &str) -> bool {
        (comp as usize) < self.doc.n_components()
            && self.doc.is_writable_prop(CompIdx::new(comp), prop)
    }

    /// Whether prop `prop` of component `comp` is points, which one core
    /// API request moves as one point group (ADR 0006, ADR 0120).
    pub fn is_point_prop(&self, comp: u32, prop: &str) -> bool {
        (comp as usize) < self.doc.n_components()
            && self.doc.is_point_prop(CompIdx::new(comp), prop)
    }

    /// Whether prop `prop` of component `comp` is a point's or a vector's
    /// own coordinates, as many as it has (#2989): a write of a point in
    /// the plane moves its first two.
    pub fn is_coords_prop(&self, comp: u32, prop: &str) -> bool {
        (comp as usize) < self.doc.n_components()
            && self.doc.is_coords_prop(CompIdx::new(comp), prop)
    }

    /// The name of item `k` (1-based) of list prop `prop` of component
    /// `comp`, or `undefined`: the prop a core API request on one item of
    /// a list writes (ADR 0120).
    pub fn item_prop(&self, comp: u32, prop: &str, k: u32) -> Option<String> {
        if (comp as usize) >= self.doc.n_components() {
            return None;
        }
        self.doc.item_prop(CompIdx::new(comp), prop, k as usize)
    }

    /// The prop a core API request on prop `prop` of component `comp`
    /// writes: the prop itself, or the one a reader moves in its place (a
    /// circle's `center` is its `numericalCenter`, ADR 0120).
    pub fn write_prop(&self, comp: u32, prop: &str) -> String {
        if (comp as usize) >= self.doc.n_components() {
            return prop.to_string();
        }
        self.doc.write_prop(CompIdx::new(comp), prop).to_string()
    }

    /// Whether component `comp`'s type has a drag rule (ADR 0125), which
    /// `drag_rule` applies.
    pub fn has_drag_rule(&self, comp: u32) -> bool {
        (comp as usize) < self.doc.n_components()
            && self
                .doc
                .component_type(CompIdx::new(comp))
                .def()
                .drag
                .rule
                .is_some()
    }

    /// What a core API request's changes on component `comp` write
    /// instead, by its type's drag rule (ADR 0125), or `undefined` to
    /// write them as asked. `asked` and the result are JSON lists of
    /// `{ prop, index?, value }`, each value its numbers.
    pub fn drag_rule(&self, comp: u32, asked: &str) -> Option<String> {
        if (comp as usize) >= self.doc.n_components() {
            return None;
        }
        let asked: Vec<cells_core::components::Asked> = serde_json::from_str(asked).ok()?;
        let written = self.doc.drag_rule(CompIdx::new(comp), &asked)?;
        serde_json::to_string(&written).ok()
    }

    /// The props of component `comp` a core API request on its prop `prop`
    /// asks for where they are, unless it writes them (a ray's other
    /// point, ADR 0120).
    pub fn held_with(&self, comp: u32, prop: &str) -> Vec<String> {
        if (comp as usize) >= self.doc.n_components() {
            return Vec::new();
        }
        self.doc
            .held_with(CompIdx::new(comp), prop)
            .iter()
            .map(|p| p.to_string())
            .collect()
    }

    /// The actions a core API request on prop `prop` of component `comp`
    /// runs in place of a write, the first with the requested value; none
    /// for a plain write: a typed input's `immediateValue` is its
    /// `updateImmediateValue`, its `value` that edit entered (#3277, ADR
    /// 0120).
    pub fn write_actions(&self, comp: u32, prop: &str) -> Vec<String> {
        if (comp as usize) >= self.doc.n_components() {
            return Vec::new();
        }
        self.doc
            .write_actions(CompIdx::new(comp), prop)
            .iter()
            .map(|a| a.to_string())
            .collect()
    }

    /// Whether a core API request on prop `prop` of component `comp` (one
    /// item of it, with `item`) moves one part of it, whose own drag flag
    /// governs it when it is the only part its request moves (a vertex, a
    /// vector's head; ADR 0120, #3369).
    pub fn is_drag_part(&self, comp: u32, prop: &str, item: bool) -> bool {
        (comp as usize) < self.doc.n_components()
            && self.doc.is_drag_part(CompIdx::new(comp), prop, item)
    }

    /// Whether a core API request on prop `prop` of component `comp` (one
    /// item of it, with `item`; the only part of it the request moves, with
    /// `alone`) is refused now because the drag flag that governs it is
    /// false: `draggable`, or the part's own (`verticesDraggable`,
    /// `headDraggable`, ...; ADR 0120, #3369).
    pub fn is_drag_refused(&self, comp: u32, prop: &str, item: bool, alone: bool) -> bool {
        (comp as usize) < self.doc.n_components()
            && self
                .doc
                .is_drag_refused(CompIdx::new(comp), prop, item, alone)
    }

    /// Whether `cell` is held now by a set `fixed`, `fixLocation` or
    /// `fixAxes` flag, so a request on it is refused: with
    /// `is_writable_prop`, whether a consumer may write it now (the core API's
    /// `writable`, ADR 0120).
    /// Whether component `comp` is disabled now (ADR 0122): a consumer
    /// may write none of its props, as a hold refuses a held cell.
    pub fn comp_disabled(&self, comp: u32) -> bool {
        (comp as usize) < self.doc.n_components() && self.doc.comp_disabled(CompIdx::new(comp))
    }

    pub fn is_held(&self, cell: u32) -> bool {
        self.doc.is_held(CellIdx::new(cell))
    }

    pub fn last_rebuilt(&self) -> bool {
        self.last_rebuilt
    }

    pub fn last_rebuild_error(&self) -> Option<String> {
        self.last_rebuild_error.clone()
    }

    /// The last tick's failure of the core, as JSON `{code, message,
    /// node?}`: a rebuild that failed for a reason other than its size, a
    /// core bug. `None` without one. The document is as it was before the
    /// tick.
    pub fn last_failure_json(&self) -> Option<String> {
        self.last_failure.clone()
    }

    /// What the last tick refused, a JSON array of `{component?, node?,
    /// reason, code, message, args?}`, `reason` one of `changedNothing`
    /// (an `<updateValue>` whose write changed nothing, `doenet-w0223`),
    /// `notAllowedNow` (an action its target doesn't allow now) and
    /// `tooLarge` (a change past the size budget, #3042). Said once, in the
    /// call's result: no refusal is kept (ADR 0013, step D).
    pub fn last_refusals_json(&self) -> String {
        self.last_refusals.clone()
    }

    /// The text a component shows (the current core's `text`), through the
    /// active case of a reactive choice only.
    pub fn component_text(&self, idx: u32) -> String {
        if (idx as usize) < self.doc.n_components() {
            self.doc.rendered_text(CompIdx::new(idx))
        } else {
            String::new()
        }
    }

    /// The number a figure, table or footnote takes from its document-wide
    /// counter (ADR 0044), through the active cases; none when it takes
    /// none.
    pub fn counter_number(&self, idx: u32) -> Option<u32> {
        if (idx as usize) >= self.doc.n_components() {
            return None;
        }
        self.doc.counter_number(CompIdx::new(idx)).map(|n| n as u32)
    }

    /// The cells `counter_number` of `idx` reads, for a reader to recompute
    /// it when one changes.
    pub fn counter_reads(&self, idx: u32) -> Vec<u32> {
        if (idx as usize) >= self.doc.n_components() {
            return Vec::new();
        }
        raw_cells(self.doc.counter_reads(CompIdx::new(idx)))
    }

    /// How the cascade above `idx` shows it (ADR 0062): 0 shown, 1 a
    /// held-back step that keeps its heading and hides what it holds, 2
    /// hidden (a step not reached, a message not chosen). A component no
    /// cascade governs is shown.
    pub fn revealed(&self, idx: u32) -> u8 {
        if (idx as usize) >= self.doc.n_components() {
            return 0;
        }
        match self.doc.revealed(CompIdx::new(idx)) {
            cells_core::Revealed::Shown => 0,
            cells_core::Revealed::Heading => 1,
            cells_core::Revealed::Hidden => 2,
        }
    }

    /// The cells `revealed` of `idx` reads, for a reader to recompute it
    /// when one changes.
    pub fn reveal_reads(&self, idx: u32) -> Vec<u32> {
        if (idx as usize) >= self.doc.n_components() {
            return Vec::new();
        }
        raw_cells(self.doc.reveal_reads(CompIdx::new(idx)))
    }

    /// A section's full number, such as "2.1" (ADR 0054): its own number,
    /// after its nearest numbered ancestor's when it includes it and is no
    /// list item; none for a component that is no numbered section. It
    /// reads the `number` cells of `idx` and its numbered ancestors.
    pub fn section_number(&self, idx: u32) -> Option<String> {
        if (idx as usize) >= self.doc.n_components() {
            return None;
        }
        self.doc.section_number(CompIdx::new(idx))
    }

    /// Whether numbered section `idx` is an item of its parent's list (ADR
    /// 0054): a `<part>`, or a `<problems>`'s problem.
    pub fn is_list_item(&self, idx: u32) -> bool {
        (idx as usize) < self.doc.n_components() && self.doc.is_list_item(CompIdx::new(idx))
    }

    /// The function component `idx` is, at `x` (ADR 0049): missing outside
    /// its domain, a piecewise function's piece there; none when it is no
    /// function of one variable.
    pub fn function_value(&mut self, idx: u32, x: f64) -> Option<f64> {
        if (idx as usize) >= self.doc.n_components() {
            return None;
        }
        self.doc.function_value(CompIdx::new(idx), x)
    }

    /// The `k`th function a `<curve>` is drawn by, at `x` (ADR 0092): a
    /// function's graph's, or a parametric curve's coordinate `k`'s;
    /// `None` when it has none.
    pub fn curve_function_value(&mut self, idx: u32, k: u32, x: f64) -> Option<f64> {
        if (idx as usize) >= self.doc.n_components() {
            return None;
        }
        self.doc
            .curve_function_value(CompIdx::new(idx), k as usize, x)
    }

    /// Whether a click on component `idx` presses something (ADR 0092):
    /// the current core's `clickTarget`, which a renderer shows.
    pub fn click_target(&self, idx: u32) -> bool {
        (idx as usize) < self.doc.n_components() && self.doc.click_target(CompIdx::new(idx))
    }

    /// The function component `idx` is at the expressions the math texts
    /// `xs` write, symbolically (ADR 0081), as the JavaScript math tree in
    /// JSON; `None` when it is no function with a formula.
    pub fn function_symbolic(&mut self, idx: u32, xs: Vec<String>) -> Option<String> {
        if (idx as usize) >= self.doc.n_components() {
            return None;
        }
        let xs: Vec<&str> = xs.iter().map(String::as_str).collect();
        self.doc.function_symbolic(CompIdx::new(idx), &xs)
    }

    /// The function component `idx` is at the numbers `xs`, numerically
    /// (ADR 0081): a number, or a vector of them, as the JavaScript math
    /// tree in JSON; `None` when it is no function with a formula.
    pub fn function_numeric(&mut self, idx: u32, xs: &[f64]) -> Option<String> {
        if (idx as usize) >= self.doc.n_components() {
            return None;
        }
        self.doc.function_numeric(CompIdx::new(idx), xs)
    }

    /// The text of the math a number cell's symbolic number stands for
    /// (#3441); none for any other value.
    pub fn symbolic_text(&self, cell: u32) -> Option<String> {
        self.doc.symbolic_text(CellIdx::new(cell))
    }

    /// Text of the expression a math cell holds, for display.
    pub fn expr_text(&self, cell: u32) -> String {
        self.doc.math_text(CellIdx::new(cell))
    }

    /// The expression a math cell holds as the JavaScript math tree, in
    /// JSON; empty for a NaN handle.
    pub fn expr_ast(&self, cell: u32) -> String {
        self.doc.math_ast(CellIdx::new(cell))
    }

    /// LaTeX of the expression a math cell holds, for a renderer that draws
    /// math; empty for a NaN handle.
    pub fn expr_latex(&self, cell: u32) -> String {
        self.doc.math_latex(CellIdx::new(cell))
    }

    /// Text of expression `h`, a value `parse_math_latex_for` returned:
    /// what a math input shows while typed into (#3359).
    pub fn handle_text(&self, h: f64) -> String {
        self.doc.handle_text_latex(h).0
    }

    /// LaTeX of expression `h`, as [`handle_text`](Self::handle_text).
    pub fn handle_latex(&self, h: f64) -> String {
        self.doc.handle_text_latex(h).1
    }

    /// LaTeX of the expression a math cell holds, rounded and written as
    /// the current core writes a math's `latex`, by the settings `display`
    /// (see `display_of`). Empty for a NaN handle.
    pub fn display_latex(&self, cell: u32, display: &[f64]) -> String {
        if (cell as usize) >= self.doc.cells.len() {
            return String::new();
        }
        self.doc
            .display_latex(CellIdx::new(cell), &display_of(display))
    }

    /// LaTeX of the number `value`, rounded and written as `display_latex`
    /// writes an expression: what a math holding a number shows.
    pub fn number_display_latex(&self, value: f64, display: &[f64]) -> String {
        display_of(display).number_latex(value)
    }

    /// The display settings of component `idx` (ADR 0058, ADR 0071), as
    /// the six numbers `display_latex` takes: from the nearest of it and
    /// its referents that writes each, as the core's own text reads them.
    pub fn display_settings(&self, idx: u32) -> Vec<f64> {
        if (idx as usize) >= self.doc.n_components() {
            return Vec::new();
        }
        let (d, _) = self.doc.display_settings(CompIdx::new(idx));
        vec![
            d.digits,
            d.decimals,
            d.small_as_zero,
            f64::from(u8::from(d.pad_zeros)),
            f64::from(u8::from(d.avoid_scientific_notation)),
            f64::from(u8::from(d.show_blanks)),
        ]
    }

    /// The list component `idx` is an entry of (a row, ADR 0041 decision
    /// 4), whose display settings fill in what the entry does not write
    /// (ADR 0071); none for any other component.
    pub fn entry_list(&self, idx: u32) -> Option<u32> {
        if (idx as usize) >= self.doc.n_components() {
            return None;
        }
        self.doc
            .entry_list(CompIdx::new(idx))
            .map(|c| c.index() as u32)
    }

    /// The component whose prop component `idx` is a copy of (`<number
    /// extend="$c.radius"/>`: `c`), whose display settings fill in what
    /// the copy and its referents do not write (ADR 0107); none for any
    /// other component.
    pub fn settings_from(&self, idx: u32) -> Option<u32> {
        if (idx as usize) >= self.doc.n_components() {
            return None;
        }
        self.doc
            .components
            .settings_from
            .get(&CompIdx::new(idx))
            .map(|c| c.index() as u32)
    }

    /// The style number of component `idx` (ADR 0084): the nearest of it
    /// and its referents that writes one, else its parent's, else 1. NaN
    /// for no component.
    pub fn style_number(&self, idx: u32) -> f64 {
        if (idx as usize) >= self.doc.n_components() {
            return f64::NAN;
        }
        self.doc.style_number(CompIdx::new(idx)).0
    }

    /// Whether a reader may drag component `idx`: its `draggable` is not
    /// 0 and neither `fixed` nor `fixLocation` holds it. False for no
    /// component.
    pub fn movable(&self, idx: u32) -> bool {
        (idx as usize) < self.doc.n_components() && self.doc.movable(CompIdx::new(idx))
    }

    /// The style of component `idx` (`selectedStyle`, ADR 0084), every
    /// key, as JSON: what its style number means in its scope's table,
    /// with its own override attributes over it. Empty for no component.
    pub fn selected_style(&self, idx: u32) -> String {
        if (idx as usize) >= self.doc.n_components() {
            return String::new();
        }
        self.doc.selected_style(CompIdx::new(idx)).0
    }

    /// The component `idx`'s `Link` attribute names: a `<ref to="$sec">`'s
    /// target, resolved in its scope as its `linkText` reads it (#2947);
    /// `u32::MAX` for a link written as text, one that names nothing, or
    /// an index past the table.
    pub fn link_target(&self, idx: u32) -> u32 {
        if (idx as usize) >= self.doc.n_components() {
            return u32::MAX;
        }
        self.doc
            .components
            .link_target(CompIdx::new(idx))
            .map_or(u32::MAX, |c| c.get())
    }

    /// The children component `idx` forwards a list item's lead to (ADR
    /// 0084, `childrenToRenderInlineForListItem`).
    pub fn list_item_targets(&self, idx: u32) -> Vec<u32> {
        if (idx as usize) >= self.doc.n_components() {
            return Vec::new();
        }
        self.doc
            .list_item_targets(CompIdx::new(idx))
            .into_iter()
            .map(|c| c.get())
            .collect()
    }

    /// Whether component `idx` leads a list item (ADR 0084,
    /// `renderInlineForListItem`).
    pub fn renders_inline_for_list_item(&self, idx: u32) -> bool {
        (idx as usize) < self.doc.n_components()
            && self.doc.renders_inline_for_list_item(CompIdx::new(idx))
    }

    /// Where component `idx` asks a list item's number to sit (ADR 0084,
    /// `listItemInlineAlignment`): `flex-start`, `baseline` or `none`.
    pub fn list_item_inline_alignment(&self, idx: u32) -> String {
        if (idx as usize) >= self.doc.n_components() {
            return String::new();
        }
        self.doc
            .list_item_inline_alignment(CompIdx::new(idx))
            .to_string()
    }

    /// Where list item `idx`'s own number sits (ADR 0084,
    /// `firstChildListItemAlignment`).
    pub fn first_child_list_item_alignment(&self, idx: u32) -> String {
        if (idx as usize) >= self.doc.n_components() {
            return String::new();
        }
        self.doc
            .first_child_list_item_alignment(CompIdx::new(idx))
            .to_string()
    }

    /// A section's lead as a list item (ADR 0084, `firstVisibleChild`):
    /// the component, -2 for text, -1 for none.
    pub fn first_visible_child(&self, idx: u32) -> i64 {
        if (idx as usize) >= self.doc.n_components() {
            return -1;
        }
        match self.doc.first_visible_child(CompIdx::new(idx)) {
            Some(cells_core::LeadChild::Component(c)) => i64::from(c.get()),
            Some(cells_core::LeadChild::Text) => -2,
            None => -1,
        }
    }

    /// The heading colors of section `idx` (ADR 0084), as JSON: `light`
    /// and `dark`, each its completed, in-progress and not-started colors.
    /// Empty for a component that is no section.
    pub fn heading_colors(&self, idx: u32) -> String {
        if (idx as usize) >= self.doc.n_components() {
            return String::new();
        }
        self.doc
            .heading_colors(CompIdx::new(idx))
            .unwrap_or_default()
    }

    /// Text of the expression a math cell holds, rounded and written by
    /// the settings `display` (see `display_of`), as the current core
    /// writes a math's `text`.
    pub fn display_text(&self, cell: u32, display: &[f64]) -> String {
        if (cell as usize) >= self.doc.cells.len() {
            return String::new();
        }
        self.doc
            .display_text(CellIdx::new(cell), &display_of(display))
    }

    /// The expression a math cell holds, rounded by the settings
    /// `display`, as the JavaScript math tree in JSON: a math's
    /// `valueForDisplay`. Empty for a NaN handle.
    pub fn display_ast(&self, cell: u32, display: &[f64]) -> String {
        if (cell as usize) >= self.doc.cells.len() {
            return String::new();
        }
        self.doc
            .display_ast(CellIdx::new(cell), &display_of(display))
    }

    /// The number `value` as text, rounded and written by the settings
    /// `display`: a number's `text`.
    pub fn number_display_text(&self, value: f64, display: &[f64]) -> String {
        display_of(display).number_text(value)
    }

    /// The number `value` rounded by the settings `display`: a number's
    /// `valueForDisplay`.
    pub fn number_display_value(&self, value: f64, display: &[f64]) -> f64 {
        display_of(display).round_number(value)
    }

    /// LaTeX of the tuple of the numbers `cells` hold (a point's
    /// coordinates), rounded and written as `display_latex` writes them.
    pub fn coords_latex(&self, cells: &[u32], display: &[f64]) -> String {
        let values: Vec<f64> = cells
            .iter()
            .map(|&c| self.doc.cells.get(c as usize).copied().unwrap_or(f64::NAN))
            .collect();
        display_of(display).coords_latex(&values)
    }

    /// Keep the flat DAST a viewer is sent in the core (ADR 0120, step
    /// 5): `flags` as the API's `Flags` JSON, `words` the words of the
    /// document's language by tag, as JSON, and `salt`, the host's entropy
    /// (`Math.random()`), which keys the opaque html ids so they differ
    /// from one run to the next. Each tick from now on updates it;
    /// `view_tree_json` and `view_take_changes_json` read it.
    pub fn view_enable(
        &mut self,
        flags: Option<String>,
        words: Option<String>,
        salt: Option<f64>,
        nested_words: Option<String>,
    ) -> Result<(), JsError> {
        let flags: cells_core::api::Flags = match flags {
            Some(json) => serde_json::from_str(&json).map_err(|e| JsError::new(&e.to_string()))?,
            None => cells_core::api::Flags::default(),
        };
        let words: std::collections::HashMap<String, String> = match words {
            Some(json) => serde_json::from_str(&json).map_err(|e| JsError::new(&e.to_string()))?,
            None => Default::default(),
        };
        // Every bit of a random double is entropy enough.
        let salt = salt.map_or(0, f64::to_bits);
        self.view = Some(cells_core::view::View::with_salt(
            &self.doc,
            (&flags).into(),
            words,
            salt,
        ));
        if let (Some(view), Some(json)) = (self.view.as_mut(), nested_words) {
            view.set_nested_words(nested_view_words(&json)?);
        }
        self.last_view_diff = None;
        Ok(())
    }

    /// Record LaTeX typed into math input `c` and not yet entered (#3359),
    /// for the view to show while the input still holds `base`, the
    /// expression it was typed over: `latex` as typed, and `handle` the
    /// expression the core parsed it to. No `latex` once it is entered.
    /// Nothing without a view.
    pub fn view_type_latex(&mut self, c: u32, latex: Option<String>, handle: f64, base: f64) {
        if (c as usize) >= self.doc.n_components() {
            return;
        }
        // Why LaTeX that gave no expression did not parse, for the preview
        // (CORE-REQUESTS row 37): the bridge sends the blank for LaTeX that
        // doesn't parse, as the current core's immediate value is then the
        // blank, so the blank is read again for its error.
        let gave_blank = handle.is_nan() || self.doc.handle_text_latex(handle).0 == "\u{ff3f}";
        let error = latex
            .as_deref()
            .filter(|l| gave_blank && !l.trim().is_empty())
            .and_then(|l| self.doc.math_latex_error_for(CompIdx::new(c), l));
        if let Some(view) = self.view.as_mut() {
            view.type_latex(CompIdx::new(c), latex.map(|l| (l, handle, base)));
            if error.is_some() {
                view.type_latex_error(CompIdx::new(c), error);
            }
        }
    }

    /// The view's tree, as the API's `Tree` JSON; none until
    /// `view_enable`.
    pub fn view_tree_json(&mut self) -> Option<String> {
        let view = self.view.as_mut()?;
        serde_json::to_string(&view.tree(&self.doc)).ok()
    }

    /// Which of the document's diagnostics, in the core's order, error box
    /// `id` of the view shows (the core API reads it for the box's
    /// `position`); none without a view, or for a box that shows none.
    pub fn view_error_diagnostic(&self, id: u32) -> Option<u32> {
        self.view.as_ref()?.error_diagnostic(id)
    }

    /// The html id the view gives component `c` (its element's `htmlId`);
    /// none without a view, or for a component the view gives none.
    pub fn view_html_id(&self, c: u32) -> Option<String> {
        let view = self.view.as_ref()?;
        view.html_id(CompIdx::new(c)).map(str::to_string)
    }

    /// What the ticks since the last call changed in the view's tree, as
    /// the API's `TreeChanges` JSON, every tick's since they were last
    /// taken, merged; none when no tick ran or without a view.
    pub fn view_take_changes_json(&mut self) -> Option<String> {
        self.last_view_diff
            .take()
            .and_then(|d| serde_json::to_string(&d).ok())
    }

    /// Give the reader's style overrides (`styleOverrides`,
    /// INHERITANCE-1.13), the host's JSON `{ palette?, styles? }`; none or
    /// `null` clears them. What it changes in the view is in the next
    /// `view_take_changes_json`. No tick runs: no cell changes.
    pub fn set_style_overrides(&mut self, json: Option<String>) -> Result<(), JsError> {
        self.doc
            .set_style_overrides(json.as_deref())
            .map_err(|e| JsError::new(&e))?;
        if let Some(view) = self.view.as_mut() {
            let diff = view.restyle(&self.doc);
            self.last_view_diff = Some(match self.last_view_diff.take() {
                Some(earlier) => view.merge_diffs(earlier, diff),
                None => diff,
            });
        }
        Ok(())
    }

    /// What a reference site shows (`showReference`): the tree of
    /// component `idx` alone, drawn as it would be in a graph when
    /// `in_graph`, under `flags` (the API's `Flags` JSON), in `words` (JSON,
    /// by tag), as JSON `{ tree, errorDiagnostics }`: the API's `Tree`,
    /// its ids its own, and which of the document's diagnostics each of
    /// its error boxes shows, by the box's id.
    pub fn view_site_json(
        &self,
        idx: u32,
        in_graph: bool,
        flags: Option<String>,
        words: Option<String>,
        nested_words: Option<String>,
    ) -> Result<String, JsError> {
        if (idx as usize) >= self.doc.n_components() {
            return Err(JsError::new("no such component"));
        }
        let flags: cells_core::api::Flags = match flags {
            Some(json) => serde_json::from_str(&json).map_err(|e| JsError::new(&e.to_string()))?,
            None => cells_core::api::Flags::default(),
        };
        let words: std::collections::HashMap<String, String> = match words {
            Some(json) => serde_json::from_str(&json).map_err(|e| JsError::new(&e.to_string()))?,
            None => Default::default(),
        };
        let (tree, error_diagnostics) = cells_core::view::View::site(
            &self.doc,
            (&flags).into(),
            words,
            match nested_words {
                Some(json) => nested_view_words(&json)?,
                None => Default::default(),
            },
            CompIdx::new(idx),
            in_graph,
        );
        serde_json::to_string(&serde_json::json!({
            "tree": tree,
            "errorDiagnostics": error_diagnostics,
        }))
        .map_err(|e| JsError::new(&e.to_string()))
    }

    /// The tags of the types the view describes as the bridge does, as a
    /// JSON array: what the parity check compares.
    pub fn view_ported_tags_json() -> String {
        serde_json::to_string(&cells_core::view::ported_tags()).unwrap_or_else(|_| "[]".into())
    }

    /// What the load reported about the elements it stamped, as a JSON array
    /// of diagnostics: the errors behind the document's `_error` components
    /// and the lint findings and warnings of the rest. Per seed and per count,
    /// since only stamped elements are in it; the document's own list is
    /// `diagnose_json`'s.
    pub fn diagnostics_json(&self) -> String {
        serde_json::to_string(self.doc.diagnostics()).unwrap_or_else(|_| "[]".into())
    }

    /// The component reference site `site` (by its place in the `sites`
    /// the core was loaded with) makes where it stands in component `at`,
    /// in `at`'s iteration; `u32::MAX` when it does not stand there (a
    /// core API `showReference`, ADR 0120).
    pub fn site_component(&self, site: u32, at: u32) -> u32 {
        if (at as usize) >= self.doc.n_components() {
            return u32::MAX;
        }
        self.doc
            .site_component(site, CompIdx::new(at))
            .map_or(u32::MAX, |c| c.index() as u32)
    }

    /// What reference site `site` causes where it stands, as
    /// `diagnostics_json` lists the document's: none of them is the
    /// document's.
    pub fn site_diagnostics_json(&self, site: u32) -> String {
        serde_json::to_string(self.doc.site_diagnostics(site)).unwrap_or_else(|_| "[]".into())
    }

    /// Where each error's box shows in the rendered document (DIAGNOSTICS-1.2), as a
    /// JSON array of `{diagnostic, at, place}`: the error by its index in
    /// `diagnostics_json`, the component, and `instead`, `before` or
    /// `after` it. An error an `_error` component shows has none.
    pub fn error_boxes_json(&self) -> String {
        serde_json::to_string(&self.doc.error_boxes()).unwrap_or_else(|_| "[]".into())
    }

    /// Choose the recompute strategy: "full" or "dirty-closure".
    pub fn set_evaluator(&mut self, name: &str) -> Result<(), JsError> {
        if self.doc.set_evaluator(name) {
            Ok(())
        } else {
            Err(JsError::new(&format!("unknown evaluator {name}")))
        }
    }
}

/// Cell indices as the renderer reads them.
fn raw_cells(cells: Vec<CellIdx>) -> Vec<u32> {
    cells.into_iter().map(CellIdx::get).collect()
}

/// Component indices as the renderer reads them.
fn raw_comps(comps: Vec<CompIdx>) -> Vec<u32> {
    comps.into_iter().map(CompIdx::get).collect()
}

/// The number-display settings a reader passes as six numbers:
/// `displayDigits` (below 1 rounds by decimals only), `displayDecimals`
/// (not finite rounds by digits only), `displaySmallAsZero`, then
/// `padZeros`, `avoidScientificNotation` and `displayBlanks` as 0 or 1. A
/// missing entry keeps the current core's default.
fn display_of(d: &[f64]) -> cells_core::sym::Display {
    let base = cells_core::sym::Display::default();
    let at = |i: usize| d.get(i).copied();
    cells_core::sym::Display {
        digits: at(0).unwrap_or(base.digits),
        decimals: at(1).unwrap_or(base.decimals),
        small_as_zero: at(2).unwrap_or(base.small_as_zero),
        pad_zeros: at(3).map_or(base.pad_zeros, |v| v != 0.0),
        avoid_scientific_notation: at(4).map_or(base.avoid_scientific_notation, |v| v != 0.0),
        show_blanks: at(5).map_or(base.show_blanks, |v| v != 0.0),
    }
}

/// The view's words of each language a document in the document writes, from
/// JSON.
fn nested_view_words(json: &str) -> Result<cells_core::view::NestedWords, JsError> {
    serde_json::from_str(json).map_err(|e| JsError::new(&e.to_string()))
}

#[cfg(test)]
mod tests {
    use cells_core::testing::test_utils::dast_json;

    /// The JSON a caller parses: the field names are the contract.
    #[test]
    fn diagnose_json_shape() {
        let json = dast_json(r#"<graph name="g"/><number name="n">$nope</number>"#);
        let out = super::diagnose_json(json.as_bytes()).unwrap();
        let list: Vec<serde_json::Value> = serde_json::from_str(&out).unwrap();
        assert_eq!(list.len(), 2, "{out}");
        let a11y = &list[0];
        assert_eq!(a11y["kind"], "accessibility");
        assert_eq!(a11y["level"], 1);
        assert_eq!(a11y["code"], "doenet-a0001");
        assert_eq!(a11y["args"]["component"], "graph");
        assert!(a11y["node"].is_number());
        let err = &list[1];
        // A reference the DoenetML proves names nothing is an error at the
        // reference, which boxes nothing (DIAGNOSTICS-2.7).
        assert_eq!(err["kind"], "error");
        assert_eq!(err["code"], "doenet-e0104");
        assert!(err["message"].as_str().unwrap().contains("nope"));
        assert!(err.get("level").is_none());
        assert_eq!(err["args"]["reference"], "$nope");
    }
}
