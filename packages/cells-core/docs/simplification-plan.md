# Simplification plan for `crates/cells-core`

An audit of where the cells core could be smaller without changing behaviour
(stream 15, 2026-12-22, on `claude/cells-exit` at 3b5502ba). Every item keeps what
the core does and is checked by the suites that exist today: `cargo test
--workspace`, clippy, the spec cases and docs examples on cells, the perf gate's
exact counts, and the wasm size.

**NOW** means the files it touches had no commit on `claude/cells-exit` in the
6 hours before the audit, so the change can land beside the 13 active streams.
**WAIT** means it touches a file under active edit (`components/`, `compile/stages/`,
`view/`, `program/instr.rs`, `program/vector.rs`, …) and should land after the exit
freeze or after the merge of #4042.

## What the crate is made of

| | lines |
|---|---|
| `src` (all `.rs`) | 177,975 |
| comment lines (`//`, `///`, `//!`, outside spec/test files) | 28,351 |
| inline `*.spec.rs` / `*.test.rs` | ≈20,000 |
| `tests/` | ≈27,500 (972 `#[test]`) |

Main findings:

- **Little dead code remains in the shipped path.** The crate already denies
  `dead_code` in its private modules (`compile`, `document`, …). To see the public
  modules, all of `lib.rs` was made crate-private in a scratch copy, and
  `crates/cells-wasm/src` was compiled into the crate as its only root. Then
  `cargo check` was run with no `testing` feature. It reports 89 dead items. Most
  are API types that exist only to make TypeScript types (`api.rs`, through tsify),
  or test and bench helpers (`Document::load`, `memory_estimate`, `heap_bytes`).
  Those stay. The items that really are dead come to about 250 lines (items D1–D6).
- **The comment bulk is spread thin.** 67% of comment lines are `///` on single
  items, which `missing_docs` requires. Only 98 comment blocks run 12 lines or
  more (2,090 lines). Moving the blocks that restate an ADR saves about 220 lines
  at the conservative estimate and 650–700 at the optimistic one.
- **Per-tag boilerplate is already declarative.** The 140 `component!` blocks
  are tables. What repeats are the `echo` props: 592 lines, 40 of them the
  identical `labelIsName: echo("false")`. Grouping them is item W4.
- **The largest structural duplication is `compile/graph` mirroring `build/`.**
  The template graph's `Stamp` repeats the stamped build's steps so the load-time
  check matches the build (ADR 0032). About 550 lines on each side are near-copies.
- **The largest single cut needs no logic change.** `style/palettes.rs` is 1,759
  lines of generated data, one `(Key, Value)` pair per line.

Realistic total (as estimated at the audit; 1,317 have since landed, see the
Phase 2 log): about **2,000 lines NOW**, and **3,500–5,000 more** once the
freeze lifts. That is roughly 3–4% of the crate. It is not a halving. A much
smaller core would need the design changes listed at the end, which this plan does
not propose.

## Ranked candidates

Lines are estimated net removals. Wasm sizes are brotli figures, measured for the
items done in Phase 2.

| # | What | Lines | Files | Risk | NOW/WAIT |
|---|---|---|---|---|---|
| 1 | Compact `style/palettes.rs`: one row per style in place of one line per pair, the same `const` data in the same order | ~1,200 | `style/palettes.rs` | none: same constant, wasm byte-identical | **NOW** |
| 2 | Unify `compile/graph` `Stamp` with `build/` `Builder` steps behind a shared trait (node, arena and constant making): `lower` (`graph/math.rs:115` ↔ `build/expand/math.rs:544`), `orient` (`graph/define.rs:375-470` ↔ `build/orient.rs:36-112`), `prefill_rule`, `value_lists`/`grids`/`aggregates`, `made_point`, `stand_in`, `rows_of`, … | 300–450 | `compile/graph/*`, `build/expand/*`, `build/orient.rs`, `build/define.rs` | med-high | WAIT (`build/expand`, `graph/mod.rs` are hot). Possible first step: `orient` alone, both files quiet (NOW-able, ~70) |
| 3 | Table macros for operator properties: a `vec_ops!` in the style of `scalar_ops!` for `VecOp::{n_in, writes, n_out, strict_in_missing}` (`program/vector.rs:2236-2530`), and the nine `SymKind` matches in `program/instr.rs:1013-1404` | 180–270 | `program/vector.rs`, `program/instr.rs`, `program/ops.rs` | low-med | WAIT (`vector.rs`, `instr.rs` hot) |
| 4 | Group the repeated `echo` props into named bundles in `component!` (label trio + `positionFromAnchor`, ~117 lines; math-parse trio, ~56; compare trio, ~33) | 150–250 | `components/define.rs`, ~60 component files | med: prop order sets port numbers, so bundles must expand in place (cost snapshots catch a change) | WAIT |
| 5 | Test helpers into `tests/common` / `testing::test_utils` | done −132; ~200 left | `tests/*.rs` | low | Done for the quiet files: `text`/`shown` (29 files), `golden_paths`/`stem`/`doenet_files` (6), `cells` (2). Left (WAIT or judgment): the copies in `principles.rs`, `immediate_value.rs`, `anchor.rs`, `live.rs` and `writable.rs` (busy at the time); `codes`/`errors` (11+7, three signatures); `type_text` (4 copies that differ: some assert, some act, so merging changes what a test checks); the local `close`/`v` in `constraint_union`, `iterates`, `inverse_context` and `orient`, which differ from `common`'s (tolerance, prop) and stay |
| 6 | Table-drive the 128 load-and-assert-only tests (`principles.rs` 22, `diagnostics.rs` 9, `view.rs`, `extend.rs`, …), with a `rendered` op in `testing/spec.rs` | 400–600 | `tests/*.rs`, `testing/spec.rs` | med (test names → case labels) | WAIT |
| 7 | Comment blocks that restate ADRs or `ARCHITECTURE.md`: the 119-line plan-ctx changelog in a test (`components/mod.rs:2005`), the pipeline diagram in `lib.rs:1` (~40, duplicates `ARCHITECTURE.md:66+`), the stage table in `compile/mod.rs:1` (duplicates `compile/stages/mod.rs:1`), `graph/cycles.rs:1` (ADR 0012), `graph/mod.rs:1` (ADR 0032), `build/mod.rs:1` | 220 (conservative) – 700 | as listed | none | `lib.rs`, `graph/cycles.rs`, `build/mod.rs`, `compile/mod.rs` NOW (~80); the rest WAIT |
| 8 | Fold author prop types (`components/types.props.rs`, 1,474 lines; one match restating every prop of every type) into the `component!` props, so a prop is declared once. Its own header says it sits "beside today's flags … until planners read them" | 800–1,000 | `components/types.props.rs`, `define.rs`, every component | med-high | WAIT (after exit) |
| 9 | Exact copies: `swapped(OpSpec)` (`graph/define.rs:564` = `build/orient.rs:19`), `value_list_width` (`graph/expand.rs:665` ≈ `build/expand/mod.rs:1708`), `group_digits` (`document/table.rs:1045` ≈ `view/values.rs:166`) | ~50 | as listed | low | `swapped` NOW; others WAIT |
| 10 | Dead code (D1–D6 below) | ~250 | as listed | none–low | D1, D3 done; D2 kept; rest WAIT |
| 11 | Build-side re-checks of author errors that ADR 0014 makes unreachable (`build/define.rs:100-123`, `build/expand/resolve.rs:32-40, 542-580`, `build/expand/math.rs:342-350`): collapse to one invariant check | ~60 | `build/*` | med: changes only messages on core-bug paths, but needs a maintainer call | WAIT + decision |
| 12 | Three union-finds into one generic (`build/define.rs:147`, `compile/stages/share.rs:143`, `graph/define.rs:90`) | ~25 | as listed | low | WAIT (`share.rs` hot) |
| 13 | View walkers through transparent components: `view/layout.rs:77,673`, `view/graph.rs:255,271`, `view/inputs.rs:755`; `shown_parent`/`parent_of_type` | ~40 | `view/*` | low | WAIT (view is the hottest module) |
| 14 | Near-copies within one file: `refs.rs` `lookup`/`lookup_in_doc`, `points.rs` `point_per_iteration`/`one_per_iteration`, `document/functions.rs` `function_symbolic`/`function_numeric`, `boxes.rs` `make_box*`, `rebase.rs`, the `count` closure in `vector.rs:600` | ~60 | as listed | low | `points.rs`, `functions.rs`, `boxes.rs` NOW (~35); rest WAIT |
| 15 | Two test-only lists of every operator (`program/vector.rs:4228-4491` `ops()`, `program/instr.rs:1485-1735` `every()`) into one `VecOp::samples()` | ~100 (test) | `program/*` | low | WAIT |

### Dead code (item 10)

These items are unreachable from `cells-wasm` and from every test, bench, gate and
fuzz target.

- **D1** `compile/ir/expr_measure.spec.rs` (162 lines): no `mod` or `#[path]`
  includes it, so it is never compiled, and it calls `Parser::parse`, which ADR
  0115 removed. It is the only orphan `.rs` file (checked against the compiler's
  dep-info). Keep the math corpus it reads: `lower.spec.rs` still uses it. **NOW.**
- **D2** `fmath::ln_1p`, `fmath::exp2`: never called, but kept: `clippy.toml`
  names them as the replacements for `f64::ln_1p` and `f64::exp2`, so they are
  the crate's deterministic-math API, not dead code.
- **D3** `sym::chemistry::Chem::DiagramNumRows`: never constructed. The variant,
  its arity arm, its text arm and its evaluation (`sym/chemistry.rs:228, 263, 288,
  317-322`), about 10 lines. **NOW.**
- **D4** Never-constructed variants in hot files: `VecOp::ProjectCircle` /
  `ProjectLine` (`program/vector.rs:255-257`, with their eval, invert and arity
  arms and `project_circle`/`project_line`, ~60 lines; the comment at :2595 records
  a perf sensitivity in that match, so run the timing half of the perf gate);
  `TextKind::Pair`/`Tuple` (`components/decl.rs:752-755`, the arm at
  `document/table.rs:723`); `AuthorType::Tuple` (`components/types.rs:169` and its
  `fit` and export arms); `sym::tree::Tree::Sub` (`sym/tree.rs:54`, with arms in
  `tape.rs:105`, `engine.rs:1715`, `build/emit.rs:984`). About 120 lines. WAIT.
- **D5** `ComponentType::table_list_item` (`components/mod.rs:1029`, no caller
  anywhere), `ComponentType::is_over_value` (`mod.rs:682`, the free function in
  `over_value.rs:176` is the one in use), `ListShape::lists_points`
  (`shape.rs:66`, duplicates `ComponentType::lists_points` at `mod.rs:1003`). About
  40 lines. WAIT (`components/mod.rs` is hot).
- **D6** API structs never constructed and never named in Rust or TypeScript
  (`api.rs:98 ReferenceShown`, `:275 PropChange`, `:782 DocumentAnswer`, `:817
  DocumentCredit`, `:841 DocumentStructure`): check
  `packages/doenetml-core/src/cells` before removing, because they may be
  documentation-only TS types for a planned API (#2870, out of this stream's
  scope). WAIT.

`api.rs`'s other unconstructed types are tsify-only TypeScript types and stay. So
do `Recompute::Full`, the test oracle, the `slot-records` walks (feature-gated,
not shipped), and the `Inverse` table in `program/ops.rs`, the declaration the
scalar-inverse test checks against.

### Looked at and not proposed

- A second evaluator: `compile/graph/eval.rs` reuses `VecOp::eval`,
  `bind_scalar` and `OpSpec::range`, so there is none.
- `js_number_text` and `js_number` differ for very large and very small numbers.
  Merging them would change output.
- `LegacyCheck` (`seal/types.rs:1437`) is the only place its diagnostics are
  raised. It goes with the typing-stage migration ADR 0105 describes, not before.
- Snapshots (`components/snapshots/*.cost`, 1,583 lines) are approval files.
  Generating them would drop the check.
- Spec/test overlap: only 30 identical documents across 1,594 spec and 1,213 test
  documents, and most assert different things. Less than 150 lines.
- Commented-out code: none.

## Bigger levers, not behaviour-preserving refactors

These are noted for the maintainer, not proposed here:

- Retiring the template graph's mirror of the build (item 2) by having the cycle
  check run on the build itself would remove most of `compile/graph` (8k). It
  reverses ADR 0032/0035/0036, so it is a design decision.
- A component's prop list, author types (`types.props.rs`), text kind and echo
  attributes are declared in four places. One declaration per prop (item 8
  generalised) is the largest lever in `components/` (62k).

## How each item is verified

Each Phase 2 commit runs:

- a rebuild of the wasm (`pkg/` and `pkg-test/`), with brotli size before and after;
- `cargo test --workspace`;
- clippy with `-D warnings`;
- `perf_gate --check-counts`;
- the full spec cases (`principles`) and docs examples on cells.

## Post-exit order (what is left, as of this log)

Work in this order once the freeze lifts. Each step is one theme and one commit,
verified as above.

| Order | Item | Lines left | Why this order |
|---|---|---|---|
| 1 | D4 + D5 dead variants and methods | ~160 | no design; shrinks the wasm (tell the wasm-size stream) |
| 2 | Item 3, `vec_ops!` and `SymKind` tables | 180–270 | mechanical; the existing operator tests check it |
| 3 | Item 9 rest, item 12, items 13–15 | ~250 | small and local |
| 4 | Item 5 rest, items 4 and 6 | 550–850 | the test reshaping and the echo bundles; cost snapshots catch port order |
| 5 | Item 2, the `compile/graph` ↔ `build/` shared trait | 300–450 | needs a design pass; start with `lower` |
| 6 | Item 8, one declaration per prop | 800–1,000 | the largest; touches every component |
| — | Item 7 (the `components/mod.rs:2005` changelog only) | ~117 | any time |
| — | Item 11 | ~60 | needs a maintainer decision first |

Total left: about 2,400–3,200 lines.

## Phase 2 log

| Commit | Item | Lines (net) | Wasm, raw / brotli |
|---|---|---|---|
| dead code | D1 (orphan `expr_measure.spec.rs`), D3 (`Chem::DiagramNumRows`) | −174 | see total |
| `OpSpec::swapped` | item 9, `swapped` | −10 | see total |
| palettes | item 1 | −1,001 | byte-identical (checked with `CELLS_CORE_RELEASE` pinned) |
| shared `text` test helper | item 5 | −73 | none (tests only) |
| shared `golden_paths`/`stem`/`doenet_files`/`cells` | item 5 | −59 | none (tests only) |
| **total** | | **−1,317** | **−412 B / −742 B** |

The two test-helper commits were checked with `cargo test --workspace` and
clippy. They touch only `tests/` and the test-only `testing::test_utils`. The one
failure at the time was another stream's: `schema-gaps.txt`'s
`textInput@forAnswer`.

The three code commits were verified together on the final tree. The wasm was built
with wasm-opt 117 and `CELLS_CORE_RELEASE` pinned on both sides.

- `cargo test --workspace --no-fail-fast` and clippy: no new failure or warning.
  The base already fails four tests and two clippy lints. The failing tests are
  `load_check_is_sound` (3 tests, the repeated-answer credit constants) and
  `schema` (`<matrix>` `functionSymbols`/`splitSymbols`). The lints are
  `blocks_in_conditions` at `program/vector.rs:1413, 1421`.
- perf gate `--check-counts`: all 16 cases equal.
- Spec cases: 14,470 pass, 1 fails. Docs examples: 4,902 pass, 2 fail. The base
  wasm fails the same three: `module.types` (a panic at `dast/mod.rs:406`), and
  `answer.mdx:1281` (#3760's marker, which now passes) and `line.mdx:445`.

Dropped after a closer look:

- Item 7's `lib.rs` map is a deliberate copy. `ARCHITECTURE.md` says `lib.rs` has
  the same map with each name linked for rustdoc.
- The other long module headers are rustdoc front pages, not ADR restatements.
- Item 14's `points.rs` pair shares only its first ten lines (net −4).
- The `orient` pair in item 2 differs in structure (the graph's later
  definitions), so it needs the shared trait and stays WAIT.
