<!-- Generated from scripts/test-inventory.mjs by scripts/check-test-inventory.mjs --write. Edit that file, not this one. -->

# Test inventory

Every kind of test, benchmark and check in the repository, grouped by what it guards. A kind is a family of tests with one purpose and one way of running; adding cases to an existing kind changes nothing here.

How to run tests (rebuilds, Cypress, the non-interactive commands) is in [TEST_RUN_INSTRUCTIONS_FOR_AGENTS.md](../TEST_RUN_INSTRUCTIONS_FOR_AGENTS.md).

**This page is generated, and CI keeps it true.** The list lives in [`scripts/test-inventory.mjs`](../scripts/test-inventory.mjs). `node scripts/check-test-inventory.mjs` fails CI when a file that looks like a test, benchmark or check belongs to no kind, when a kind's files are gone, or when this page is out of date. So a new kind of test can't land without a line in that file, where a reviewer can ask whether we already have it. Before adding a kind, read [Overlaps](#overlaps).

**The CI column:**

- **gate:** a failure fails CI.
- **records:** runs in CI and records numbers, but doesn't fail on them.
- **manual:** run by hand. Each says why it isn't in CI: most are too long, too noisy on shared runners, or need something CI doesn't have.

**The cores:** the JS core is `packages/doenetml-worker-javascript`, the one that ships today. The cells core is `packages/cells-core`, the Rust/wasm core meant to replace it. The Rust core is `packages/doenetml-worker-rust`, an earlier Rust core.

Paths below leave out the leading `packages/`.

## Correctness

Does it compute and show the right thing?

| Kind | What it checks | Where | CI | Run |
| --- | --- | --- | --- | --- |
| Unit tests (TypeScript) | A function, module or React component on its own (Vitest). | `**/*.test.{ts,tsx,js,mjs}` | gate | `npm run test -w <package> -- --run` |
| Unit tests (Rust) | A function or module on its own, in `#[cfg(test)]` modules beside the code. | `cells-core/crates/cells-core/src/**/*.rs`<br>`doenetml-worker-rust/lib-doenetml-core/src/**/*.rs` | gate | `npm test -w @doenet/cells-core` |
| JS core document tests | A DoenetML document's values after load and after actions, by component, on the JS core. | `doenetml-worker-javascript/src/test/**/*.test.ts` | gate | `npm run test -w @doenet/doenetml-worker-javascript -- --run` |
| Cells component specs | What an author sees for one component: DoenetML, requests, and the public props expected after each. Each spec also writes a cost snapshot. | `cells-core/crates/cells-core/src/**/*.spec.rs`<br>`cells-core/crates/cells-core/src/testing/spec.rs` | gate | `npm test -w @doenet/cells-core` |
| Cells integration tests | Whole documents through the cells core, one file per topic. | `cells-core/crates/cells-core/tests/**/*.rs` | gate | `npm test -w @doenet/cells-core` |
| Rust core integration tests | Whole documents through the earlier Rust core (`doenetml-worker-rust`). | `doenetml-worker-rust/lib-doenetml-core/tests/**/*.rs` | gate | `npm run test -w @doenet/doenetml-worker-rust` |
| Principle cases | The DoenetML principles (`docs/principles/`) as shared JSON cases, run on both cores by one runner through `HeadlessCore`, checking what a renderer would show. | `docs/principles/cases/*.json`<br>`doenetml-worker-javascript/src/test/principles/**` | gate | `npm run test -w @doenet/doenetml-worker-javascript -- --run src/test/principles` |
| Cells principle tests | Cells-only cases, each named by the principle it pins. | `cells-core/crates/cells-core/tests/principles.rs` | gate | `npm test -w @doenet/cells-core` |
| Docs examples | Every example in the docs site loads, and an example that shows an error still loads. | `doenetml-worker-javascript/src/test/docsExamples/**` | gate | `npm run test:docs-examples -w @doenet/doenetml-worker-javascript -- --run` |
| Worker and bridge tests | The worker package: the cells bridge, session, headless core and actions, end to end through the wasm. | `doenetml-worker/src/**/*.test.ts` | gate | `npm run test -w @doenet/doenetml-worker` |
| Renderer component tests | React components mounted in a real browser (Cypress component testing). | `{doenetml,doenetml-iframe,codemirror}/test/cypress/**` | gate | `npm run test:doenetml-cypress (and :doenetml-iframe-cypress, :codemirror-cypress)` |
| End-to-end tests | The built viewer in Chrome: rendering, interaction, standalone, editor. | `test-cypress/cypress/e2e/**` | gate | `npm run test:e2e-group1 (groups 1–5)` |
| Docs site search | Search on the built docs site. | `docs-cypress/cypress/e2e/search/**` | gate | `npm run test:docs-cypress` |
| PreFigure browser runtime | PreFigure diagrams build and render in a real browser. | `prefigure/scripts/run-browser-runtime-check.ts`<br>`prefigure/test/cypress/**` | gate | `npm run test:browser-runtime -w @doenet/prefigure` |
| Tests in the devcontainer | The PreTeXt conversion and CodeMirror tests pass inside the repository's devcontainer image. | `.devcontainer/**` | gate | `devcontainer exec … (ci.yml, the two devcontainer jobs)` |
| Golden behavior dump (cells) | Every prop of the golden documents after a fixed script of requests, diffed between two commits. | `cells-core/crates/cells-bench/examples/golden.rs`<br>`cells-core/crates/cells-bench/golden/*.doenet`<br>`cells-core/scripts/golden-diff.sh` | manual: compares two commits, for checking a refactor by hand | `npm run golden-diff -w @doenet/cells-core` |

## Invariants

Properties that must hold for every document in a corpus, checked independently of the code that claims them.

| Kind | What it checks | Where | CI | Run |
| --- | --- | --- | --- | --- |
| Evaluators agree | The full recompute and the dirty-closure recompute (what the browser runs) hold identical bits after every step. | `cells-core/crates/cells-bench/tests/evaluators.rs` | gate | `npm test -w @doenet/cells-core` |
| Round trip | Every interactive number's request comes out exact, projected, unchanged, dropped or rebuilt, never unstable. | `cells-core/crates/cells-core/tests/round_trip.rs`<br>`cells-core/crates/cells-bench/examples/round_trip.rs` | gate | `npm test -w @doenet/cells-core` |
| Safe edits | An edit `compare_versions` calls safe harms no saved student state. | `cells-core/crates/cells-core/tests/safe_edits.rs` | gate | `npm test -w @doenet/cells-core` |
| Load check is sound | A document that passes the load-time cycle check has no loop at any reachable repeat count, and the template graph covers every dependency the build makes. | `cells-core/crates/cells-core/tests/{every_count,load_check_is_sound}.rs` | gate | `npm test -w @doenet/cells-core` |
| Template graph findings | The compile's diagnostics over the template graph, word for word. | `cells-core/crates/cells-core/tests/template_graph.rs` | gate | `npm test -w @doenet/cells-core` |

## Robustness

Bad, hostile or huge input never crashes or hangs. These don't check that answers are right.

| Kind | What it checks | Where | CI | Run |
| --- | --- | --- | --- | --- |
| Binding input checks | Every wasm export returns an empty answer, never panics, for any index or wrong-kind cell a caller passes. | `cells-core/crates/cells-wasm/tests/**/*.rs` | gate | `npm test -w @doenet/cells-core` |
| Load errors | Malformed or refused input gives a diagnostic, and the rest of the document still loads. | `cells-core/crates/cells-core/tests/{load_errors,refuse,parse_errors_and_blank_text}.rs` | gate | `npm test -w @doenet/cells-core` |
| Size limits | A document larger than the core builds is refused (`cells-too-large`), at load or on a student's change. Every cap is in `limits.rs`. | `cells-core/crates/cells-core/tests/size_budget.rs`<br>`cells-core/crates/cells-core/src/limits.rs` | gate | `npm test -w @doenet/cells-core` |

## Performance

Time, memory and size. Most are instruments run by hand, because timing on shared CI runners is too noisy to gate on.

| Kind | What it checks | Where | CI | Run |
| --- | --- | --- | --- | --- |
| JS census | Components, state variables and dependencies the JS core creates per construct, as a snapshot. | `doenetml-worker-javascript/src/test/perf/census.test.ts`<br>`doenetml-worker-javascript/src/test/perf/census.ts` | gate | `npm run test -w @doenet/doenetml-worker-javascript -- --run src/test/perf/census.test.ts` |
| JS perf bench | JS core load time, per-phase timings and drag cost per fixture. | `doenetml-worker-javascript/src/test/perf/perf-bench.test.ts` | records: timing on shared runners is too noisy to gate on; the numbers go to the job summary | `PERFBENCH_RESULT=<path> npm run test -w @doenet/doenetml-worker-javascript -- --run src/test/perf/perf-bench.test.ts` |
| JS drag bench | Where the time in one JS-core drag goes, phase by phase. | `doenetml-worker-javascript/src/test/drag-bench.test.ts` | manual: a profiling instrument; skipped unless DRAGBENCH_RESULT is set | `DRAGBENCH_RESULT=<path> npm run test -w @doenet/doenetml-worker-javascript -- --run src/test/drag-bench.test.ts` |
| JS heap bench | JS core heap on a profiling document. | `doenetml-worker-javascript/src/test/memory-bench.test.ts` | manual: a profiling instrument; skipped unless MEMBENCH_RESULT is set | `MEMBENCH_RESULT=<path> npm run test -w @doenet/doenetml-worker-javascript -- --run src/test/memory-bench.test.ts` |
| Cells A/B load and tick (native) | Cells load or tick time, working tree against a base commit, as ratios. | `cells-core/scripts/{load,tick}-diff.sh`<br>`cells-core/crates/cells-bench/examples/{load_cost,tick_cost}.rs` | manual: seven alternating runs per side take minutes, and shared runners are too noisy | `packages/cells-core/scripts/load-diff.sh [base] (and tick-diff.sh)` |
| Cells A/B load, tick and memory (wasm in Node) | The same comparison as the native one, through the built wasm. | `benchmark/scripts/perf-diff.sh` | manual: builds the base's wasm in a worktree; minutes per run, and noisy | `packages/benchmark/scripts/perf-diff.sh [base] [fixtures]` |
| Cells check cost | What the load-time cycle check adds to a load. | `cells-core/crates/cells-bench/examples/cycle_check_cost.rs` | manual: a measurement for one design question | `cargo run --release -p cells-bench --example cycle_check_cost (in packages/cells-core)` |
| Cells per-phase profile | A load's or rebuild's spans, printed to stderr. | `cells-core/crates/cells-core/src/profile.rs` | manual: an instrument for profiling one document | `CELLS_BUILD_PROFILE=1 <any command that loads a document>` |
| Cross-core benchmark | The JS, Rust and cells cores on load, tick and memory over one corpus, in Node and in a browser, against the product budgets. Runs are committed under `results/`. | `benchmark/{src,browser,scripts}/**` | manual: a full run needs every core built in release and takes a long time | `npm run node -w @doenet/benchmark -- --machine=<id> (and npm run browser)` |
| Embedding memory | Steady-state browser memory per viewer, under several embedding scenarios (iframes, shared workers, repeats). | `memory-benchmark/src/**` | manual: drives headless Chromium over many scenarios; minutes per run | `npm run benchmark -w @doenet/memory-benchmark` |
| Cells wasm memory | The wasm linear memory a cells load grows, per fixture. | `cells-core/scripts/wasm-memory.mjs` | manual: an instrument run against a built pkg/ | `node packages/cells-core/scripts/wasm-memory.mjs <fixture>…` |
| Cells structure stats | Cells, instructions, components and estimated bytes per fixture. | `cells-core/crates/cells-bench/src/bin/stats.rs` | manual: a report | `npm run stats -w @doenet/cells-core` |
| Cost snapshots | The cells, essential cells, constants and instructions each component spec case compiles to. | `cells-core/crates/cells-core/src/components/snapshots/*.cost` | gate | `npm test -w @doenet/cells-core (SPEC_UPDATE=1 to rewrite)` |
| Program size report | The same counts for whole golden documents. | `cells-core/crates/cells-bench/examples/program_size.rs` | manual: a report | `cargo run --release -p cells-bench --example program_size (in packages/cells-core)` |
| Standalone bundle size | The standalone bundles don't grow silently, and no wasm core sits where it doesn't belong. | `standalone/scripts/check-bundle-size*` | gate | `npm run check:size -w packages/standalone` |
| Language server bundle | The language server bundle the editor embeds doesn't grow silently. | `lsp/scripts/check-server-bundle*` | gate | `npm run check:size -w packages/lsp` |
| One copy of i18n | Each bundle holds one copy of `@doenet/i18n`. | `i18n/scripts/{check-bundle-instances,bundleInstances}.ts` | gate | `npm run check:i18n-instances` |
| Bundle bytes per core | Everything a page fetches to render a document, per core, raw and brotli. | `benchmark/src/bundle{,-driver}.mjs` | manual: part of a benchmark run; needs every core's dist built | `npm run bundle -w @doenet/benchmark` |

## Accessibility

| Kind | What it checks | Where | CI | Run |
| --- | --- | --- | --- | --- |
| Docs site axe scan | Docs pages pass axe's WCAG 2.x A/AA and best-practice rules. | `docs-cypress/cypress/e2e/accessibility/**` | gate | `npm run test:docs-cypress` |
| Viewer accessibility | Labels, roles, tab order, contrast and dark mode, keyboard and touch targets in the viewer. | `test-cypress/cypress/e2e/accessibility/**` | gate | `npm run test:e2e-group1 (groups 1–5)` |
| PreFigure live accessibility | PreFigure diagrams' accessible output, from the live service. | `test-cypress/cypress/e2e/prefigure/prefigureLiveAccessibility.cy.js` | manual: calls the live PreFigure service | `npm run test:prefigure-live-accessibility -w @doenet/test-cypress` |

## Static checks

Lint, types, formatting, generated files and docs.

| Kind | What it checks | Where | CI | Run |
| --- | --- | --- | --- | --- |
| Formatting | Prettier, and `cargo fmt` for both Rust workspaces. | `.prettierignore`<br>`.prettierignoreci` | gate | `npm run prettier:check; cargo fmt --all -- --check` |
| Types | TypeScript across the packages. | `scripts/typecheck.mjs` | gate | `npm run typecheck` |
| Rust lint | clippy with `-D warnings`, for both Rust workspaces. (TypeScript has no lint step in CI.) | `.github/workflows/ci.yml` | gate | `cargo clippy --workspace --all-targets -- -D warnings (in packages/cells-core)` |
| Filename collisions | No two source files differ only by case or extension. | `.github/workflows/ci.yml` | gate | `ci.yml, the Lint Typescript Code job` |
| Cells API docs | The cells core's rustdoc builds with no broken link or missing doc. | `.github/workflows/cells-core.yml` | gate | `npm run doc:public -w @doenet/cells-core` |
| Message catalogs | i18n catalogs parse, keys are unique, plural categories fit each locale. | `i18n/scripts/lint-catalogs.ts` | gate | `npm run lint:i18n` |
| Schema freshness | The committed schema matches what the component source generates. | `static-assets/scripts/get-schema.ts` | gate | `npm run build:schema -w packages/static-assets, then git diff` |
| Reference docs coverage | Every component in the schema has a reference page. | `static-assets/scripts/check-docs-coverage.ts` | gate | `npm run check:docs-coverage -w packages/static-assets` |
| Cells capabilities map | `capabilities.mjs` names only files and functions that exist, each file once. | `cells-core/scripts/capabilities-check.mjs` | manual: part of the package's `npm run lint`, which CI doesn't run | `npm run lint -w @doenet/cells-core` |
| VS Code extension versions | The extension's version fields agree. | `vscode-extension/scripts/check-version-consistency.ts` | manual: runs before publishing the extension (`vscode:prepublish`) | `npm run vscode:prepublish (in packages/vscode-extension/extension)` |
| This inventory | Every test, benchmark and check file belongs to a kind here, every kind's files exist, and the page is up to date. | `scripts/{test-inventory,check-test-inventory}.mjs` | gate | `node scripts/check-test-inventory.mjs (--write to regenerate the page)` |

## Progress tracking

How far a migration has come. Reports, not pass/fail.

| Kind | What it checks | Where | CI | Run |
| --- | --- | --- | --- | --- |
| Rust parity dashboard | How much of the JS core the Rust core implements, and how the JS suite does on it, by principle. | `rust-parity/*.ts` | manual: a dashboard | `npm run parity -w @doenet/rust-parity` |
| JS suite on the Rust core | The JS worker's tests, run against the Rust core. | `doenetml-worker-javascript/src/test/utils/test-core.ts` | manual: most tests are expected to fail; read through the parity dashboard | `npm run test:rust-core -w @doenet/doenetml-worker-javascript` |
| Coverage matrix | Which tests reach which lines of the cells core; writes `docs/rare-code.md`. | `cells-core/scripts/coverage-{matrix,report}.mjs` | manual: runs every test in its own process with instrumentation; long | `npm run coverage -w @doenet/cells-core` |

## In open PRs

New kinds proposed but not yet merged. When one merges, its PR moves it into the kinds above (the check fails until it does, if it adds files).

| PR | Kind | Section | What it adds |
| --- | --- | --- | --- |
| [#3090](https://github.com/Doenet/DoenetML/pull/3090) | Load check is sound | Invariants | Replaces `every_count.rs` with a corpus chosen for coverage (under a minute). |
| [#3125](https://github.com/Doenet/DoenetML/pull/3125) | Determinism | Invariants | Native and wasm32 compute the same bits; replayed and restored sessions end the same; a hash-order lint. |
| [#3112](https://github.com/Doenet/DoenetML/pull/3112) | Fuzzer | Robustness | Four cargo-fuzz targets (DAST JSON, binary DAST, math text, load-and-tick), a nightly workflow, and found crashes replayed in the ordinary suite. |
| [#3086](https://github.com/Doenet/DoenetML/pull/3086) | Math depth limit | Robustness | Math nested too deep is refused instead of overflowing the stack. |
| [#3117](https://github.com/Doenet/DoenetML/pull/3117) | Panic lints | Static checks | clippy forbids `unwrap`, `panic` and unchecked indexing at the core's boundaries (more modules in the PRs stacked on it). |
| [#3098](https://github.com/Doenet/DoenetML/pull/3098) | Perf gate | Performance | Exact work and allocation counts against budgets, A/B timing against the merge base, and scaling checks, in CI. |
| [#3097](https://github.com/Doenet/DoenetML/pull/3097) | Long-session memory | Performance | Exact native and wasm-page memory over a long session; the 100th reload must equal the first. |
| [#3096](https://github.com/Doenet/DoenetML/pull/3096) | Cells bundle size | Performance | The cells worker's dist held to a size budget. |
| [#3114](https://github.com/Doenet/DoenetML/pull/3114) | Real-document corpus | Performance | The JS core's slow documents and a textbook-sized page in the benchmark corpus. |

## Overlaps

Kinds that measure close to the same thing. Before adding another, extend one of these. The linked issues propose merging them down.

- **Timing a commit against a base** ([#3174](https://github.com/Doenet/DoenetML/issues/3174)): Cells A/B load and tick (native), Cells A/B load, tick and memory (wasm in Node); pending: [#3098](https://github.com/Doenet/DoenetML/pull/3098).
- **Memory** ([#3175](https://github.com/Doenet/DoenetML/issues/3175)): JS heap bench, Embedding memory, Cells wasm memory, Cells structure stats, Cross-core benchmark; pending: [#3097](https://github.com/Doenet/DoenetML/pull/3097), [#3098](https://github.com/Doenet/DoenetML/pull/3098).
- **Drag and tick cost** ([#3176](https://github.com/Doenet/DoenetML/issues/3176)): JS drag bench, JS perf bench, Cells A/B load and tick (native), Cross-core benchmark.
- **Bundle size**: Standalone bundle size, Language server bundle, Bundle bytes per core; pending: [#3096](https://github.com/Doenet/DoenetML/pull/3096).
  The gates guard different bundles, so this one is smaller: `bundle-per-core` reports what the gates already measure.
