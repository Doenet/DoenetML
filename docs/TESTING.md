# Testing

Every kind of test, benchmark and check in the repository, grouped by what it guards. Use it to find where something is already tested, and to check that a new test isn't a kind we already have.

How to *run* tests (rebuilds, Cypress, the non-interactive commands) is in [TEST_RUN_INSTRUCTIONS_FOR_AGENTS.md](../TEST_RUN_INSTRUCTIONS_FOR_AGENTS.md). This file is the inventory.

**Keeping it current.** A PR that adds a new kind of test, benchmark or check adds a row here. A PR that adds cases to an existing kind doesn't. If you can't find a row that fits, check [Overlaps to watch](#overlaps-to-watch) first: it may be a kind we already have under another name.

**The cores.** Three document cores appear below:
- **JS core:** `packages/doenetml-worker-javascript`, the one that ships today.
- **Cells core:** `packages/cells-core`, the Rust/wasm core meant to replace it.
- **Rust core:** `packages/doenetml-worker-rust`, an earlier Rust core.

**The CI column:**
- **gate:** a failure fails CI.
- **records:** runs in CI and records numbers, but doesn't fail on them.
- **manual:** run by hand.

## Contents

1. [Correctness](#1-correctness): does it compute and show the right thing?
2. [Invariants](#2-invariants): properties that must hold for every document, not just the examples.
3. [Robustness](#3-robustness): bad, hostile or huge input never crashes or hangs.
4. [Performance](#4-performance): load, tick, memory, size.
5. [Accessibility](#5-accessibility)
6. [Static checks](#6-static-checks): lint, types, formatting, docs.
7. [Progress tracking](#7-progress-tracking): how far along a migration is. These are not pass/fail.
8. [In open PRs](#8-in-open-prs)
9. [Overlaps to watch](#overlaps-to-watch)

---

## 1. Correctness

| Kind | What it checks | Where | CI |
| --- | --- | --- | --- |
| Unit tests (TS) | A function or module on its own | `*.test.ts` beside the code, or a package's `test/` (utils, parser, lsp, lsp-tools, i18n, math, static-assets, …) | gate |
| Unit tests (Rust) | A function or module on its own | `#[cfg(test)]` modules in `src/` of `cells-core` and `doenetml-worker-rust` | gate |
| JS core document tests | A DoenetML document's values after load and after actions, by component | `doenetml-worker-javascript/src/test/` (`tagSpecific/`, `copying/`, `diagnostics/`, …), split into groups for CI | gate |
| Cells component specs | What an author sees for one component: DoenetML, requests, expected public props | `cells-core/crates/cells-core/src/components/**/<name>.spec.rs`, macro in `src/testing/spec.rs` | gate |
| Cells integration tests | Whole documents through the cells core, by topic | `cells-core/crates/cells-core/tests/*.rs` | gate |
| Principle cases | The DoenetML principles (`docs/principles/`) as shared JSON cases, run on **both** cores by one runner through the core-neutral `HeadlessCore` interface, checking what a renderer would show | cases: `docs/principles/cases/*.json`; runner: `doenetml-worker-javascript/src/test/principles/cases.test.ts` (with `shows.ts`) | gate |
| Principle tests (cells) | Cells-only cases named by principle id | `cells-core/crates/cells-core/tests/principles.rs` | gate |
| Docs examples | Every example in the docs site loads, and examples that show an error still load | `doenetml-worker-javascript/src/test/docsExamples/` | gate |
| Worker bridge tests | The cells worker bridge, session and actions, end to end through the wasm | `doenetml-worker/src/cells/*.test.ts`, `doenetml-worker/src/*.test.ts` | gate |
| Renderer component tests | React renderers in a real browser | `doenetml/test/cypress/component`, `doenetml-iframe/test/cypress/component`, `codemirror/test/cypress/component` | gate |
| End-to-end tests | The built viewer in Chrome: rendering, interaction, standalone, editor | `test-cypress/cypress/e2e/` (groups 1–5) | gate |
| Headless and packaging | `doenetml-headless`, `prefigure` (unit tests and a browser runtime check), `doenetml-to-pretext` in its devcontainer | each package's `test/`; prefigure's `test:browser-runtime` | gate |
| Golden behavior dump (cells) | Every prop of the golden documents after a fixed script, diffed between two commits, for refactors | `cells-bench/examples/golden.rs`, `scripts/golden-diff.sh`, documents in `cells-bench/golden/` | manual |

## 2. Invariants

Each of these holds for every document in its corpus, checked independently of the code that claims it.

| Kind | What it guarantees | Where | CI |
| --- | --- | --- | --- |
| Evaluators agree | The full recompute and the dirty-closure recompute (what the browser runs) give identical bits after every step | `cells-bench/tests/evaluators.rs` | gate |
| Round trip | Every interactive number's request comes out exact, projected, unchanged, dropped or rebuilt, never unstable | `cells-core/tests/round_trip.rs`; report: `cells-bench/examples/round_trip.rs` | gate |
| Safe edits | An edit `compare_versions` calls safe harms no saved student state | `cells-core/tests/safe_edits.rs` | gate |
| Load check is sound | A document that passes the load-time cycle check has no loop at any reachable repeat count, and the template graph covers every dependency the build makes | `cells-core/tests/every_count.rs` (renamed `load_check_is_sound.rs` in #3090) | gate |
| Template graph findings | The compile's diagnostics over the template graph, word for word | `cells-core/tests/template_graph.rs` | gate |

## 3. Robustness

The fuzzer belongs here: it doesn't check that answers are right, only that no input crashes or hangs the core.

| Kind | What it guarantees | Where | CI |
| --- | --- | --- | --- |
| Binding input checks | Every wasm export returns an empty answer, never panics, for any index or wrong-kind cell a caller passes | `cells-core/crates/cells-wasm/tests/exports.rs` | gate |
| Load errors | Malformed or refused input gives a diagnostic and the rest of the document still loads | `cells-core/tests/load_errors.rs`, `refuse.rs`, `parse_errors_and_blank_text.rs` | gate |
| Size limits | A document larger than the core builds is refused (`cells-too-large`), at load or on a student's change | `cells-core/tests/size_budget.rs`; every cap in `src/limits.rs` | gate |

## 4. Performance

### Load and tick time

| Kind | What it measures | Where | CI |
| --- | --- | --- | --- |
| JS census | Components, state variables and dependencies the JS core creates per construct; a snapshot | `doenetml-worker-javascript/src/test/perf/census.test.ts` | gate |
| JS perf bench | JS core load time, per-phase timings and drag cost per fixture | `doenetml-worker-javascript/src/test/perf/perf-bench.test.ts` (README beside it) | records |
| JS drag bench | Where the time in one JS-core drag goes, phase by phase | `doenetml-worker-javascript/src/test/drag-bench.test.ts` (`DRAGBENCH_RESULT`) | manual |
| Cells A/B load and tick | Cells load or tick time, working tree against a base commit, as ratios | `cells-core/scripts/load-diff.sh`, `tick-diff.sh` (drive `cells-bench/examples/load_cost.rs`, `tick_cost.rs`) | manual |
| Cells check cost | What the load-time cycle check adds to a load | `cells-bench/examples/cycle_check_cost.rs` | manual |
| Cells per-phase profile | A load's or rebuild's spans printed to stderr | `CELLS_BUILD_PROFILE=1`, `cells-core/src/profile.rs` | manual |
| Cross-core comparison | JS, Rust and cells cores on tick, load and memory over one corpus, in Node and in a browser; committed runs with budgets | `packages/benchmark` (`METHOD.md`, `results/`); `npm run node`, `npm run browser` | manual |
| Cells A/B (benchmark driver) | Cells load, tick and memory, working tree against a base commit, through the wasm in Node | `packages/benchmark/scripts/perf-diff.sh` | manual |

### Memory

| Kind | What it measures | Where | CI |
| --- | --- | --- | --- |
| JS heap bench | JS core heap on a profiling document | `doenetml-worker-javascript/src/test/memory-bench.test.ts` (`MEMBENCH_RESULT`) | manual |
| Embedding memory | Steady-state browser memory of the standalone bundle under several embedding scenarios | `packages/memory-benchmark` | manual |
| Cells wasm memory | Wasm linear memory a cells load grows, per fixture | `cells-core/scripts/wasm-memory.mjs` | manual |
| Cells structure stats | Cells, instructions, components and estimated bytes per fixture | `cells-bench/src/bin/stats.rs` (`npm run stats`) | manual |

### Program size and bundle size

| Kind | What it measures | Where | CI |
| --- | --- | --- | --- |
| Cost snapshots | Cells, essential cells, constants and instructions each spec case compiles to | `cells-core/src/components/snapshots/*.cost`; update with `SPEC_UPDATE=1` | gate |
| Program size report | The same counts for whole golden documents | `cells-bench/examples/program_size.rs` | manual |
| Standalone bundle size | The standalone bundles don't grow silently, and no wasm core sits where it doesn't belong | `standalone/scripts/check-bundle-size.mjs` | gate |
| Language server bundle | The LSP bundle the editor embeds doesn't grow silently | `lsp/scripts/check-server-bundle.mjs` | gate |
| Duplicate i18n copies | Each bundle holds one copy of `@doenet/i18n` | `npm run check:i18n-instances` | gate |
| Bundle bytes per core | Everything a page fetches per core, raw and brotli | `packages/benchmark/src/bundle.mjs` | manual |

## 5. Accessibility

| Kind | What it checks | Where | CI |
| --- | --- | --- | --- |
| Docs site axe scan | Docs pages pass axe's WCAG 2.x A/AA and best-practice rules | `packages/docs-cypress` | gate |
| Viewer accessibility | Labels, roles, tab order, contrast and dark mode, keyboard and touch targets in the viewer | `test-cypress/cypress/e2e/accessibility/` | gate |
| Prefigure live accessibility | Prefigure diagrams' accessible output, against the live service | `test-cypress`, `test:prefigure-live-accessibility` | manual |

## 6. Static checks

| Kind | What it checks | Where | CI |
| --- | --- | --- | --- |
| Formatting | Prettier, `cargo fmt` | root `prettier:check`; ci.yml lint job | gate |
| Types | TypeScript across packages | `npm run typecheck` | gate |
| Lint | ESLint, clippy `-D warnings` (both Rust workspaces) | ci.yml lint jobs | gate |
| API docs | Cells rustdoc builds with no broken link or missing doc | `npm run doc:public -w @doenet/cells-core` (CI); `doc` with private items (manual) | gate |
| Message catalogs | i18n catalogs parse, keys are unique, plural categories fit each locale | `npm run lint:i18n` | gate |
| Capabilities map | `cells-core/scripts/capabilities.mjs` names only files and functions that exist, each file once | `cells-core/scripts/capabilities-check.mjs`, part of `npm run lint -w @doenet/cells-core` | manual |

## 7. Progress tracking

| Kind | What it tracks | Where | CI |
| --- | --- | --- | --- |
| Rust parity dashboard | How much of the JS core the Rust core implements, and how the JS suite does on it, by principle | `packages/rust-parity` | manual |
| JS suite on the Rust core | The JS worker's tests run against the Rust core | `npm run test:rust-core -w @doenet/doenetml-worker-javascript` | manual |
| Coverage matrix | Which tests reach which lines of the cells core; writes `docs/rare-code.md` | `cells-core/scripts/coverage-matrix.mjs`, `npm run coverage` | manual |

---

## 8. In open PRs

New kinds of test proposed but not yet merged. When one merges, move its row into the section named. As of 2026-12-12 (main at 5ff702d):

| PR | Kind | Section | What it adds |
| --- | --- | --- | --- |
| #3090 | Load check is sound | Invariants | Replaces `every_count.rs` with a coverage-chosen corpus (under a minute) |
| #3125 | Determinism | Invariants | Native and wasm32 compute the same bits; replayed and restored sessions end the same; hash-order lint |
| #3112 | Fuzzer | Robustness | Four cargo-fuzz targets (DAST JSON, binary DAST, math text, load-and-tick); nightly workflow; crashes replayed in the ordinary suite |
| #3086 | Math depth limit | Robustness | Math nested too deep is refused, not a stack overflow |
| #3117 and after | Panic lints | Static checks | clippy forbids `unwrap`, `panic` and indexing at the core's boundaries |
| #3098 | Perf gate | Performance | Exact work and allocation counts against budgets, A/B timing against the merge base, scaling checks |
| #3097 | Long-session memory | Performance (memory) | Exact native and wasm-page memory over a long session; the 100th reload equals the first |
| #3096 | Cells bundle size | Performance (bundle) | The cells dist held to a size budget |
| #3114 | Real-document corpus | Performance | The JS core's slow documents and a textbook-sized page in the benchmark corpus |
| #3146 | Toolchain pin | (infrastructure) | One Rust version, so recorded numbers are comparable |

## Overlaps to watch

These kinds measure close to the same thing. Before adding another, extend one of these, or replace two with one.

- **Cells A/B timing:** `scripts/load-diff.sh` and `tick-diff.sh` (native), `packages/benchmark/scripts/perf-diff.sh` (wasm in Node), and #3098's merge-base timing in CI. That's three ways to compare a commit against a base.
- **Memory:** five instruments, plus #3097 and #3098:
  - JS: `memory-bench.test.ts` and `packages/memory-benchmark`;
  - cells: `wasm-memory.mjs` and `stats`;
  - all cores: the benchmark package's memory;
  - pending: #3097's wasm pages and #3098's counting allocator.
- **Drag cost:** `drag-bench.test.ts`, the drag fixtures in `perf-bench.test.ts`, `tick_cost.rs`, and the benchmark package's tick and browser layers.
- **Bundle size:** `standalone` and `lsp` size checks (gates), `benchmark/src/bundle.mjs` (a report), and #3096's cells budget.
- **Same answers across runs:** the golden dump, the evaluators-agree test, and #3125's replay all compare whole-document values across two runs. They differ in *what* varies (commit, evaluator, session), which is why all three exist.
