# Test inventory

Every kind of test, benchmark and check in the repository, grouped by what it guards. A kind is a family of tests with one purpose and one way of running; adding cases to an existing kind changes nothing here.

How to run tests (rebuilds, Cypress, the non-interactive commands) is in [TEST_RUN_INSTRUCTIONS_FOR_AGENTS.md](../TEST_RUN_INSTRUCTIONS_FOR_AGENTS.md).

## How this page is checked

This page is edited by hand, and CI reads it. `node scripts/check-test-inventory.mjs` (`npm run check:test-inventory`) parses the tables below and fails when:

- a tracked file that looks like a test, benchmark or check (see [What counts as a test file](#what-counts-as-a-test-file)) belongs to no kind;
- two kinds claim the same file, other than a fallback;
- a glob in the Where column matches no tracked file (moved or gone?);
- a kind that doesn't gate CI doesn't say why;
- two kinds share a name, or an overlap names a kind that isn't listed.

So a new kind of test can't land without a row here, where a reviewer can ask whether we already have it. Before adding a kind, read [Overlaps](#overlaps). Adding a row to the end of a table is the only change most PRs need; if two PRs both do, keep both rows.

**Columns:**

- **Where:** globs over tracked files, from the repository root (`*`, `**`, `{a,b}`), separated by `<br>`. `not` before a glob carves files out of the kind, for another kind to claim. `fallback` before every glob of a kind makes it a catch-all, which claims a file only when no other kind does.
- **CI:** `gate` (a failure fails CI), `records` (runs in CI and records numbers, but doesn't fail on them) or `manual` (run by hand). `records` and `manual` are followed by a colon and why the kind doesn't gate CI: most are too long, too noisy on shared runners, or need something CI doesn't have.
- **Run:** the command, from the repository root unless it says otherwise.

**The cores:** the JS core is `packages/doenetml-worker-javascript`, 0.7's, which nothing published from `main` holds. The cells core is `packages/cells-core`, the Rust/wasm core the published packages run. The Rust core is `packages/doenetml-worker-rust`, an earlier Rust core.

## Correctness

Does it compute and show the right thing?

| Kind | What it checks | Where | CI | Run |
| --- | --- | --- | --- | --- |
| Unit tests (TypeScript) | A function, module or React component on its own (Vitest). | fallback `**/*.test.{ts,tsx,js,mjs}` | gate | `npm run test -w <package> -- --run` |
| Unit tests (Rust) | A function or module on its own, in `#[cfg(test)]` modules beside the code. | fallback `packages/cells-core/crates/cells-core/src/**/*.rs`<br>fallback `packages/doenetml-worker-rust/lib-doenetml-core/src/**/*.rs` | gate | `npm test -w @doenet/cells-core` |
| JS core document tests | A DoenetML document's values after load and after actions, by component, on the JS core. | `packages/doenetml-worker-javascript/src/test/**/*.test.ts`<br>not `packages/doenetml-worker-javascript/src/test/perf/**`<br>not `packages/doenetml-worker-javascript/src/test/principles/**`<br>not `packages/doenetml-worker-javascript/src/test/docsExamples/**`<br>not `packages/doenetml-worker-javascript/src/test/{memory-bench,drag-bench}.test.ts` | gate | `npm run test -w @doenet/doenetml-worker-javascript -- --run` |
| Cells component specs | What an author sees for one component: DoenetML, requests, and the public props expected after each. Each spec also writes a cost snapshot. | `packages/cells-core/crates/cells-core/src/**/*.spec.rs`<br>`packages/cells-core/crates/cells-core/src/testing/spec.rs` | gate | `npm test -w @doenet/cells-core` |
| Cells integration tests | Whole documents through the cells core, one file per topic. | `packages/cells-core/crates/cells-core/tests/**/*.rs`<br>not `packages/cells-core/crates/cells-core/tests/{principles,round_trip,safe_edits,every_count,load_check_is_sound,template_graph}.rs`<br>not `packages/cells-core/crates/cells-core/tests/{load_errors,refuse,parse_errors_and_blank_text,size_budget}.rs` | gate | `npm test -w @doenet/cells-core` |
| Rust core integration tests | Whole documents through the earlier Rust core (`doenetml-worker-rust`). | `packages/doenetml-worker-rust/lib-doenetml-core/tests/**/*.rs` | gate | `npm run test -w @doenet/doenetml-worker-rust` |
| Principle cases | The DoenetML principles (`docs/principles/`) and the tag specs (`docs/tags/`) as shared cases, `yaml case` blocks under the statements of the spec files, run on both cores by one runner through `HeadlessCore`, checking what a renderer would show and what references are. | `docs/principles/*.md`<br>`docs/tags/*.md`<br>`packages/doenetml-worker-javascript/src/test/principles/**` | gate | `npm run test -w @doenet/doenetml-worker-javascript -- --run src/test/principles` |
| Cells principle tests | Cells-only cases, each named by the principle it pins. | `packages/cells-core/crates/cells-core/tests/principles.rs` | gate | `npm test -w @doenet/cells-core` |
| Docs examples | Every example in the docs site loads on both cores, and an example that shows an error still loads; an example's `yaml expect` block, what its page says it shows, is checked on both cores with the principle cases' code. | `packages/doenetml-worker-javascript/src/test/docsExamples/**` | gate | `npm run test:docs-examples -w @doenet/doenetml-worker-javascript -- --run` |
| Worker and bridge tests | The worker package: the cells bridge, session, headless core and actions, end to end through the wasm. | `packages/doenetml-worker/src/**/*.test.ts` | gate | `npm run test -w @doenet/doenetml-worker` |
| Renderer component tests | React components mounted in a real browser (Cypress component testing). | `packages/{doenetml-legacy,doenetml-iframe,codemirror}/test/cypress/component/**` | gate | `npm run test:doenetml-cypress (and :doenetml-iframe-cypress, :codemirror-cypress)` |
| Viewer prop audit | Nothing an author writes is silently missing on screen (exit criterion 2): on every spec case and every schema tag, each prop the cells view sends is read by the viewer's renderer while it draws, and each element has a renderer, unless `test/prop-audit.allowlist.ts` gives the reason. | `packages/doenetml/test/prop-audit.{audit.tsx,allowlist.ts}` | manual: minutes long, so out of the default Vitest run | `npm run test:prop-audit -w @doenet/doenetml` |
| Viewer renderer crash audit | No renderer crashes on what an author writes (exit criterion 5): every spec case, every DoenetML example of the docs site and every schema tag alone, and with `CRASH_FUZZ=1` every tag with each attribute set to an odd value (empty, negative, huge, `NaN`, a reference to nothing, a list), is drawn with no error-boundary hit, uncaught error, `console.error` (React's warnings among them) or core panic that `test/renderer-crash.allowlist.ts` doesn't name. | `packages/doenetml/test/{renderer-crash.audit.tsx,renderer-crash.allowlist.ts,audit-corpus.ts}` | manual: about 8 minutes, the fuzz about half an hour, so out of the default Vitest run | `npm run test:prop-audit -w @doenet/doenetml` (with `CRASH_FUZZ=1` for the fuzz) |
| End-to-end tests | The built viewer in Chrome: rendering, interaction, standalone, editor; and the 0.7 viewer, from `doenetml-legacy`. | `packages/test-cypress/cypress/e2e/**`<br>`packages/doenetml-legacy/test/cypress/e2e/**`<br>not `packages/test-cypress/cypress/e2e/prototype/a11y*`<br>not `packages/doenetml-legacy/test/cypress/e2e/accessibility/**`<br>not `packages/{test-cypress/cypress/e2e/prototype,doenetml-legacy/test/cypress/e2e/prefigure}/prefigureLiveAccessibility.cy.js` | gate | `npm run test:e2e-group1 (groups 1–5)` |
| Docs site search | Search on the built docs site. | `packages/docs-cypress/cypress/e2e/search/**` | gate | `npm run test:docs-cypress` |
| Docs site examples in a browser | The docs site's live examples run in a real browser (exit criterion 3): one loads the standalone bundle built here, a computed value shows, an answer is checked, a graph draws. | `packages/docs-cypress/cypress/e2e/examples/**` | manual: needs the docs site built with this checkout's bundle (CI's build loads the published `dev` one) | `npm run test-cypress-docs-examples -w @doenet/docs-cypress (after npm run build:local-bundle in packages/docs-nextra, served on :3000)` |
| PreFigure browser runtime | PreFigure diagrams build and render in a real browser. | `packages/prefigure/scripts/run-browser-runtime-check.ts`<br>`packages/prefigure/test/cypress/**` | gate | `npm run test:browser-runtime -w @doenet/prefigure` |
| Tests in the devcontainer | The PreTeXt conversion and CodeMirror tests pass inside the repository's devcontainer image. | `.devcontainer/**` | gate | `devcontainer exec … (ci.yml, the two devcontainer jobs)` |
| Golden behavior dump (cells) | Every prop of the golden documents after a fixed script of requests, diffed between two commits. | `packages/cells-core/crates/cells-bench/examples/golden.rs`<br>`packages/cells-core/crates/cells-bench/golden/*.doenet`<br>`packages/cells-core/scripts/golden-diff.sh` | manual: compares two commits, for checking a refactor by hand | `npm run golden-diff -w @doenet/cells-core` |

## Invariants

Properties that must hold for every document in a corpus, checked independently of the code that claims them.

| Kind | What it checks | Where | CI | Run |
| --- | --- | --- | --- | --- |
| Evaluators agree | The full recompute and the dirty-closure recompute (what the browser runs) hold identical bits after every step. | `packages/cells-core/crates/cells-bench/tests/evaluators.rs` | gate | `npm test -w @doenet/cells-core` |
| Round trip | Every interactive number's request comes out exact, projected, unchanged, dropped or rebuilt, never unstable. | `packages/cells-core/crates/cells-core/tests/round_trip.rs`<br>`packages/cells-core/crates/cells-bench/examples/round_trip.rs` | gate | `npm test -w @doenet/cells-core` |
| Safe edits | An edit `compare_versions` calls safe harms no saved student state. | `packages/cells-core/crates/cells-core/tests/safe_edits.rs` | gate | `npm test -w @doenet/cells-core` |
| Load check is sound | A document that passes the load-time cycle check has no loop at any reachable repeat count, and the template graph covers every dependency the build makes. | `packages/cells-core/crates/cells-core/tests/{every_count,load_check_is_sound}.rs` | gate | `npm test -w @doenet/cells-core` |
| Template graph findings | The compile's diagnostics over the template graph, word for word. | `packages/cells-core/crates/cells-core/tests/template_graph.rs` | gate | `npm test -w @doenet/cells-core` |

## Robustness

Bad, hostile or huge input never crashes or hangs. These don't check that answers are right.

| Kind | What it checks | Where | CI | Run |
| --- | --- | --- | --- | --- |
| Binding input checks | Every wasm export returns an empty answer, never panics, for any index or wrong-kind cell a caller passes. | `packages/cells-core/crates/cells-wasm/tests/**/*.rs` | gate | `npm test -w @doenet/cells-core` |
| Load errors | Malformed or refused input gives a diagnostic, and the rest of the document still loads. | `packages/cells-core/crates/cells-core/tests/{load_errors,refuse,parse_errors_and_blank_text}.rs` | gate | `npm test -w @doenet/cells-core` |
| Size limits | A document larger than the core builds is refused (`cells-too-large`), at load or on a student's change. Every cap is in `limits.rs`. | `packages/cells-core/crates/cells-core/tests/size_budget.rs`<br>`packages/cells-core/crates/cells-core/src/limits.rs` | gate | `npm test -w @doenet/cells-core` |
| Fuzzing (cells) | Loading arbitrary bytes, DAST JSON, documents with a student's acts, and math text never panics, hangs or runs out of memory. Crash inputs are replayed on stable Rust by `tests/fuzz_regressions.rs`. | `packages/cells-core/fuzz/fuzz_targets/*.rs`<br>`packages/cells-core/scripts/fuzz-seeds.sh`<br>`packages/cells-core/scripts/fuzz-corpus.mjs`<br>`.github/workflows/cells-core-fuzz.yml` | records: runs nightly, not per PR, because it needs nightly Rust and minutes per target; a scheduled run that crashes opens an issue per target | `cargo +nightly fuzz run <target> (in packages/cells-core); seeds: packages/cells-core/scripts/fuzz-seeds.sh` |

## Performance

Time, memory and size. Most are instruments run by hand, because timing on shared CI runners is too noisy to gate on.

| Kind | What it checks | Where | CI | Run |
| --- | --- | --- | --- | --- |
| JS census | Components, state variables and dependencies the JS core creates per construct, as a snapshot. | `packages/doenetml-worker-javascript/src/test/perf/census.test.ts`<br>`packages/doenetml-worker-javascript/src/test/perf/census.ts` | gate | `npm run test -w @doenet/doenetml-worker-javascript -- --run src/test/perf/census.test.ts` |
| JS perf bench | JS core load time, per-phase timings and drag cost per fixture. | `packages/doenetml-worker-javascript/src/test/perf/perf-bench.test.ts` | records: timing on shared runners is too noisy to gate on; the numbers go to the job summary | `PERFBENCH_RESULT=<path> npm run test -w @doenet/doenetml-worker-javascript -- --run src/test/perf/perf-bench.test.ts` |
| JS drag bench | Where the time in one JS-core drag goes, phase by phase. | `packages/doenetml-worker-javascript/src/test/drag-bench.test.ts` | manual: a profiling instrument; skipped unless DRAGBENCH_RESULT is set | `DRAGBENCH_RESULT=<path> npm run test -w @doenet/doenetml-worker-javascript -- --run src/test/drag-bench.test.ts` |
| JS heap bench | JS core heap on a profiling document. | `packages/doenetml-worker-javascript/src/test/memory-bench.test.ts` | manual: a profiling instrument; skipped unless MEMBENCH_RESULT is set | `MEMBENCH_RESULT=<path> npm run test -w @doenet/doenetml-worker-javascript -- --run src/test/memory-bench.test.ts` |
| Cells A/B load and tick (native) | Cells load or tick time, working tree against a base commit, as ratios. | `packages/cells-core/scripts/{load,tick}-diff.sh`<br>`packages/cells-core/crates/cells-bench/examples/{load_cost,tick_cost}.rs` | manual: seven alternating runs per side take minutes, and shared runners are too noisy | `packages/cells-core/scripts/load-diff.sh [base] (and tick-diff.sh)` |
| Cells A/B load, tick and memory (wasm in Node) | The same comparison as the native one, through the built wasm. | `packages/benchmark/scripts/perf-diff.sh` | manual: builds the base's wasm in a worktree; minutes per run, and noisy | `packages/benchmark/scripts/perf-diff.sh [base] [fixtures]` |
| Cells analysis cost | Of a load, what name resolution needs (reading the DAST, the lint, outlining) against the whole compile and load: what the language server's analysis would cost. | `packages/cells-core/crates/cells-bench/examples/analysis_cost.rs` | manual: a measurement for one design question | `cargo run --release -p cells-bench --example analysis_cost -- <files or shape:name:n> (in packages/cells-core)` |
| Cells check cost | What the load-time cycle check adds to a load. | `packages/cells-core/crates/cells-bench/examples/cycle_check_cost.rs` | manual: a measurement for one design question | `cargo run --release -p cells-bench --example cycle_check_cost (in packages/cells-core)` |
| Cells per-phase profile | A load's or rebuild's spans, printed to stderr. | `packages/cells-core/crates/cells-core/src/profile.rs` | manual: an instrument for profiling one document | `CELLS_BUILD_PROFILE=1 <any command that loads a document>` |
| Cross-core benchmark | The JS, Rust and cells cores on load, tick and memory over one corpus, in Node and in a browser, against the product budgets. Runs are committed under `results/`. | `packages/benchmark/{src,browser,scripts}/**`<br>not `packages/benchmark/scripts/perf-diff.sh`<br>not `packages/benchmark/src/bundle{,-driver}.mjs`<br>not `packages/benchmark/src/viewers.mjs`<br>not `packages/benchmark/scripts/{viewer-check,render-viewers}.mjs` | manual: a full run needs every core built in release and takes a long time | `npm run node -w @doenet/benchmark -- --machine=<id> (and npm run browser)` |
| Embedding memory | Steady-state browser memory per viewer on the cells core, one iframe each, and with a large repeat. | `packages/memory-benchmark/src/**` | manual: drives headless Chromium over many scenarios; minutes per run | `npm run benchmark -w @doenet/memory-benchmark` |
| Cells wasm memory | The wasm linear memory a cells load grows, per fixture. | `packages/cells-core/scripts/wasm-memory.mjs` | manual: an instrument run against a built pkg/ | `node packages/cells-core/scripts/wasm-memory.mjs <fixture>…` |
| Cells long session | What a long student session accumulates in one document: exact native counts of expressions and runtime strings, and the release wasm's linear memory after each drive. A recorded count fails the check when it moves, and a page count when it moves by more than 2% (at least 2 pages), until it is re-recorded in the same change. | `packages/cells-core/crates/cells-bench/tests/long_session.rs`<br>`packages/cells-core/scripts/wasm-memory-session.json` | gate | `npm test -w @doenet/cells-core; node packages/cells-core/scripts/wasm-memory.mjs --session --check` |
| Cells structure stats | Cells, instructions, components and estimated bytes per fixture. | `packages/cells-core/crates/cells-bench/src/bin/stats.rs` | manual: a report | `npm run stats -w @doenet/cells-core` |
| Cells property probe | Which of the schema's public properties and attributes the cells core has, on every tag both cores have: each property as `$x.P` and each attribute on a minimal document (#2981). | `packages/cells-core/crates/cells-bench/src/bin/probe.rs`<br>`packages/cells-core/docs/property-probe.{json,md}` | manual: a report of what is missing, regenerated as it closes | `npm run probe -w @doenet/cells-core` |
| Cost snapshots | The cells, essential cells, constants and instructions each component spec case compiles to. | `packages/cells-core/crates/cells-core/src/components/snapshots/*.cost` | gate | `npm test -w @doenet/cells-core (SPEC_UPDATE=1 to rewrite)` |
| Program size report | The same counts for whole golden documents. | `packages/cells-core/crates/cells-bench/examples/program_size.rs` | manual: a report | `cargo run --release -p cells-bench --example program_size (in packages/cells-core)` |
| Standalone bundle size | The standalone bundles don't grow silently, and no wasm core sits where it doesn't belong. | `packages/standalone/scripts/check-bundle-size*` | gate | `npm run check:size -w packages/standalone` |
| Published packages' files | No published package carries a file of the JavaScript core or the 0.7 viewer, and `doenetml-worker/` holds the cells worker. | `scripts/check-published-files.mjs` | gate | `npm run check:published-files` |
| Language server bundle | The language server bundle the editor embeds doesn't grow silently. | `packages/lsp/scripts/check-server-bundle*` | gate | `npm run check:size -w packages/lsp` |
| Cells worker bundle size | The cells core's worker (`dist-cells/`) doesn't grow silently, raw and at brotli 11, every file in it has a budget, and the wasm holds no large table twice. | `packages/doenetml-worker/scripts/check-cells-size.mjs` | gate | `npm run check:size -w packages/doenetml-worker` |
| One copy of i18n | Each bundle holds one copy of `@doenet/i18n`; a chunk of `test-viewer` or `test-cypress`, which draw both viewers, up to two. | `packages/i18n/scripts/{check-bundle-instances,bundleInstances}.ts` | gate | `npm run check:i18n-instances` |
| One copy of shared state | `doenetml`, `doenetml-legacy` and `standalone` (both variants) each hold one copy of every module whose state the viewer and the editor share. | `scripts/check-state-instances.mjs` | gate | `npm run check:state-instances` |
| Bundle bytes per core | Everything a page fetches to render a document, per core, raw and brotli. | `packages/benchmark/src/bundle{,-driver}.mjs` | manual: part of a benchmark run; needs every core's dist built | `npm run bundle -w @doenet/benchmark` |
| Viewer comparison | The cells viewer against the JS viewer on the real documents in one browser run: first render, a drag, an action, a keystroke and Enter, each as a ratio cells/JS, and each page's bundle (criterion 6 of `packages/cells-core/docs/exit-criteria.md`). | `packages/benchmark/src/viewers.mjs`<br>`packages/benchmark/scripts/{viewer-check,render-viewers}.mjs` | records: CI's Viewer Perf job writes it to the job summary; it fails on the budgets in `packages/benchmark/viewer-budgets.json` | `BENCH_MACHINE=<id> BENCH_CORES=javascript,cells-prototype npm run browser -w @doenet/benchmark && npm run viewer-check -w @doenet/benchmark` |
| Cells performance gate | Exact counts of a load's and a tick's work on generated shapes of 10,000 and 40,000 elements (allocations, bytes, peak and kept heap, from a counting allocator, with the core's shipped features), each equal to what `perf-gate-counts/` records (one file per case) until it is re-recorded in the same change; the fixed budgets of `perf-budgets.json` (peak heap per element, load and tick time, the 10k-to-40k scaling exponent); and load and tick time against the merge base, alternating rounds on one runner. It builds the core natively, so it doesn't see what the wasm alone pays: its lower inlining limits (`packages/cells-core/.cargo/config.toml`, which says what they cost). | `packages/cells-core/scripts/perf-gate.sh`<br>`packages/cells-core/crates/cells-gate/**` | gate | `packages/cells-core/scripts/perf-gate.sh <merge-base> (from packages/cells-core)` |

## Accessibility

| Kind | What it checks | Where | CI | Run |
| --- | --- | --- | --- | --- |
| Docs site axe scan | Docs pages pass axe's WCAG 2.x A/AA and best-practice rules. | `packages/docs-cypress/cypress/e2e/accessibility/**` | gate | `npm run test:docs-cypress` |
| Viewer accessibility | Labels, roles, tab order, contrast and dark mode, keyboard and touch targets in the viewer. | `packages/test-cypress/cypress/e2e/prototype/a11y*`<br>`packages/doenetml-legacy/test/cypress/e2e/accessibility/**` | gate | `npm run test:e2e-group1 (groups 1–5)` |
| PreFigure live accessibility | PreFigure diagrams' accessible output, from the live service. | `packages/{test-cypress/cypress/e2e/prototype,doenetml-legacy/test/cypress/e2e/prefigure}/prefigureLiveAccessibility.cy.js` | manual: calls the live PreFigure service | `npm run test:prefigure-live-accessibility -w @doenet/test-cypress` |

## Static checks

Lint, types, formatting, generated files and docs.

| Kind | What it checks | Where | CI | Run |
| --- | --- | --- | --- | --- |
| Formatting | Prettier, and `cargo fmt` for both Rust workspaces. | `.prettierignore`<br>`.prettierignoreci` | gate | `npm run prettier:check; cargo fmt --all -- --check` |
| Types | TypeScript across the packages. | `scripts/typecheck.mjs` | gate | `npm run typecheck` |
| Rust lint | clippy with `-D warnings`, for both Rust workspaces. (TypeScript has no lint step in CI.) | `.github/workflows/ci.yml` | gate | `cargo clippy --workspace --all-targets -- -D warnings (in packages/cells-core)` |
| Filename collisions | No two source files differ only by case or extension. | `.github/workflows/ci.yml` | gate | `ci.yml, the Lint Typescript Code job` |
| Cells API docs | The cells core's rustdoc builds with no broken link or missing doc. | `.github/workflows/cells-core.yml` | gate | `npm run doc:public -w @doenet/cells-core` |
| Message catalogs | i18n catalogs parse, keys are unique, plural categories fit each locale. | `packages/i18n/scripts/lint-catalogs.ts` | gate | `npm run lint:i18n` |
| Schema freshness | The committed schema matches what the component source generates. | `packages/static-assets/scripts/get-schema.ts` | gate | `npm run build:schema -w packages/static-assets, then git diff` |
| Reference docs coverage | Every component in the schema has a reference page. | `packages/static-assets/scripts/check-docs-coverage.ts` | gate | `npm run check:docs-coverage -w packages/static-assets` |
| Cells capabilities map | `capabilities.mjs` names only files and functions that exist, each file once. | `packages/cells-core/scripts/capabilities-check.mjs` | manual: part of the package's `npm run lint`, which CI doesn't run | `npm run lint -w @doenet/cells-core` |
| VS Code extension versions | The extension's version fields agree. | `packages/vscode-extension/scripts/check-version-consistency.ts` | manual: runs before publishing the extension (`vscode:prepublish`) | `npm run vscode:prepublish (in packages/vscode-extension/extension)` |
| This inventory | Every test, benchmark and check file belongs to a kind on this page, and every kind's files exist. | `scripts/check-test-inventory.mjs` | gate | `npm run check:test-inventory` |

## Progress tracking

How far a migration has come. Reports, not pass/fail.

| Kind | What it checks | Where | CI | Run |
| --- | --- | --- | --- | --- |
| JS suite on the Rust core | The JS worker's tests, run against the Rust core. | `packages/doenetml-worker-javascript/src/test/utils/test-core.ts` | manual: most tests are expected to fail; read through the parity dashboard | `npm run test:rust-core -w @doenet/doenetml-worker-javascript` |
| Coverage matrix | Which tests reach which lines of the cells core; writes `docs/rare-code.md`. | `packages/cells-core/scripts/coverage-{matrix,report}.mjs` | manual: runs every test in its own process with instrumentation; long | `npm run coverage -w @doenet/cells-core` |
| Viewer parity report | How far the viewer (cells core) draws what the 0.7 viewer draws: DOM, computed styles and pixels of the same documents, ranked by renderer. | `packages/test-cypress/parity/**` | manual: a report, not yet a gate (Doenet/DoenetML#2868) | `npm run parity -w @doenet/test-cypress` |

## Overlaps

Kinds that measure close to the same thing. Before adding another, extend one of these. The linked issues propose merging them down. Each kind is named in italics, exactly as in its table.

- **Timing a commit against a base** ([#3174](https://github.com/Doenet/DoenetML/issues/3174)): _Cells A/B load and tick (native)_, _Cells A/B load, tick and memory (wasm in Node)_, _Cells performance gate_.
- **Memory** ([#3175](https://github.com/Doenet/DoenetML/issues/3175)): _JS heap bench_, _Embedding memory_, _Cells wasm memory_, _Cells structure stats_, _Cells long session_, _Cross-core benchmark_, _Cells performance gate_.
- **Drag and tick cost** ([#3176](https://github.com/Doenet/DoenetML/issues/3176)): _JS drag bench_, _JS perf bench_, _Cells A/B load and tick (native)_, _Cross-core benchmark_, _Viewer comparison_, _Cells performance gate_.
- **Bundle size**: _Standalone bundle size_, _Language server bundle_, _Cells worker bundle size_, _Bundle bytes per core_. The gates guard different bundles, so this one is smaller: the last reports what the gates already measure.

## What counts as a test file

Every tracked file matching one of these globs must belong to some kind above. Anything that looks like a test, a benchmark or a check.

- `**/*.test.{ts,tsx,js,mjs}`
- `**/*.cy.{js,ts,tsx}`
- `**/*.spec.{rs,ts}`
- `packages/*/crates/*/tests/**/*.rs`
- `packages/*/*/tests/**/*.rs`
- `packages/cells-core/crates/cells-bench/{examples,src/bin}/*.rs`
- `packages/*/scripts/*{bench,diff,size,memory,coverage,perf,fuzz,golden,check,lint}*`
- `packages/benchmark/{src,browser,scripts}/**/*.{mjs,ts,sh}`
- `packages/memory-benchmark/src/**`
- not `**/node_modules/**`
