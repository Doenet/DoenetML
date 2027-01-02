# AGENTS.md

Canonical guide for agents (and humans) working in this repository. Covers architecture, build commands, testing, coding conventions, commit hygiene, PR creation, and changesets.

## High-Level Architecture

DoenetML is a semantic markup language for building interactive web activities. The system has three layers:

### Layer 1: Parsing (Input)
The **parser** (`packages/parser`) converts DoenetML XML into a **DAST** (Document Abstract Syntax Tree). It handles XML parsing, validation, and normalization. Key exports: `stringToLezer()`, `lezerToDast()`, `normalizeDocumentDast()`.

### Layer 2: Computation (Worker)
The **worker** (`packages/doenetml-worker`) runs in a Web Worker and manages document state and computation. There are two cores:
- **Cells core** (`packages/cells-core`), Rust compiled to wasm and organized around a flat array of cells: the core the published packages run. The viewer reaches it through the core API (`packages/doenetml-core`, its bridge in `src/cells/bridge`). It runs in a worker of its own, built as `packages/doenetml-worker/dist-cells/cells-worker.js` and shipped as `doenetml-worker/index.js`. Its own `ARCHITECTURE.md`, `GLOSSARY.md` and `docs/adr/` describe it; `npm run adr-index -w @doenet/cells-core` prints the ADRs with their statuses.
- **JavaScript core** (`packages/doenetml-worker-javascript`, with reference resolution in Rust, `packages/doenetml-worker-rust/lib-js-wasm-binding`), the 0.7 core: component evaluation, dependency tracking and state updates. Nothing published from `main` holds it (`npm run check:published-files` checks). It runs in development, under the 0.7 viewer, and as the core the specs are compared against.

Communication between main thread and worker uses structured messages. The worker is responsible for evaluating components, tracking dependencies (DAG), and managing variants.

### Layer 3: UI (Viewer/Editor)
**`packages/doenetml`** (`@doenet/doenetml`) exports two top-level React components:
- **`DoenetViewer`** (`src/DoenetML.tsx`) — read-only rendering of DoenetML
- **`DoenetEditor`** (`src/doenet-editor.tsx`) — editor UI with live preview

It draws the cells core's flat DAST, one renderer per element type (`src/renderers/`), and keeps it in a Redux store (`src/state/`).

**`packages/doenetml-legacy`** (`@doenet/doenetml-legacy`, private) holds the 0.7 viewer and editor on the JavaScript core. Only private development packages may depend on it. [`docs/cells-cutover-plan.md`](docs/cells-cutover-plan.md) says how the two came to be. Older comments and docs call `packages/doenetml` "the prototype".

The editor itself is **`packages/doenetml-editor`** (`@doenet/doenetml-editor`, internal), which each viewer package's `DoenetEditor` draws around its own viewer. It holds no viewer and no core. Click-to-navigate and the renderers' shared stylesheets (`src/styles/`) live there too, and a change to those reaches both viewers. So do the chrome's language (`utils/i18n.tsx`) and theme, which the 0.7 `DocViewer` shares with the editor; `packages/doenetml`'s viewer has its own. See [`packages/doenetml-editor/README.md`](packages/doenetml-editor/README.md).

### Connected Packages
- **`@doenet/prefigure`** — backend for executing Python/computation-heavy activities
- **`@doenet/standalone`, `@doenet/doenetml-iframe`** — bundled variants of the main library for different hosting scenarios
- **`@doenet/doenetml-headless`** — runs a document in plain Node, with no browser: grades a saved state, checks a document, drives its inputs; a CLI too. It depends only on the `HeadlessCore` interface in `@doenet/utils`, and runs the cells core's (`packages/doenetml-worker/src/cells/headless.ts`) unless given another, such as the JavaScript core's (`@doenet/doenetml-worker-javascript/headless`). See [`packages/doenetml-headless/README.md`](packages/doenetml-headless/README.md)
- **`@doenet/codemirror`** — code editor integration
- **`@doenet/ui-components`** — reusable UI components (used across doenetml, prefigure, etc.)
- **`@doenet/i18n`** — message catalogs (Fluent `.ftl`) and the translator/locale-negotiation utilities shared by the viewer, the worker, and the LSP. See [`packages/i18n/README.md`](packages/i18n/README.md); run `npm run lint:i18n` after touching a catalog.
- **`packages/vscode-extension`** — VS Code extension with LSP support (`packages/lsp`)

## Monorepo Structure

This is an npm workspace monorepo. Key points:
- All packages build via **Vite** and **Wireit** (a task orchestration tool that manages build dependencies)
- **Wireit** is configured in each `package.json`'s `wireit` field; it automatically rebuilds dependencies when inputs change
- Each package can be built/tested independently with `-w <package-name>` or `-w @scope/package-name` flags
- **Every `@doenet/*` package exports only from its `dist/`.** Importing one *by package name* gets the built code, never the other's `src/`. Nothing rebuilds it for you at test time — see [Cross-package edits need a rebuild](#cross-package-edits-need-a-rebuild-before-testing)

## Build & Development Commands

### Daily Development

```bash
# Start dev server (port 8012, builds doenetml and dependencies)
npm run dev

# Build a single package (rebuilds dependencies automatically via wireit)
npm run build -w @doenet/doenetml

# Build all packages (one-shot, no watch)
npm run build:all

# Format code with Prettier (required before commits)
npm run prettier:format

# Check formatting
npm run prettier:check
```

### Run docs locally

```bash
npm run docs
```

Builds prerequisites and serves docs (Nextra-based) at `http://localhost:3000`.

## Testing

### Cross-package edits need a rebuild before testing

**After editing a package's `src/`, build that package before running tests in any other package:** `npm run build -w @doenet/<edited-package>`.

Every `@doenet/*` package's `exports` point at `dist/`, and no vitest config aliases them back to `src/`. So a test in package B that imports `@doenet/A` gets A's last build. Almost no `test` script rebuilds anything — most are a bare `vitest` — so neither `npm run test -w B` nor `npx vitest` rebuilds A, and an edit-then-test loop across a package boundary reads stale code. Eight `test` scripts run a Wireit build first: `doenetml-to-pretext` rebuilds `parser`, `doenetml-worker` and the cells core's WASM, `doenetml-worker-rust` and `cells-core` rebuild `parser`, `doenetml-worker` and `doenetml-core` rebuild the cells core's test WASM, `doenetml-worker-javascript` rebuilds its own dependencies plus the Rust WASM (see below), `doenetml-headless` rebuilds itself and its dependencies, and `math` rebuilds only itself. `doenetml`'s is a bare `vitest`, though its tests run the cells core: after a change to the cells core or to a package they import, build it first (`npm run build -w @doenet/doenetml-worker` builds that WASM too).

A *relative* path is the exception, because it bypasses `exports` and resolves to whatever it points at. Where that is a sibling's `src/`, an edit is picked up with no rebuild: `packages/static-assets/scripts/get-schema.ts` and `check-docs-coverage.ts` read `doenetml-worker-javascript/src`, which is why the schema is generated from component source, and `doenetml-worker-javascript/src/test/utils/test-core.ts` — the harness under every worker test — reads `doenetml-legacy/src/flags`. It is not only tests and scripts; `packages/standalone/src/coordinator.ts` imports `doenetml-iframe/src` the same way. Where a relative path points at a `dist/` instead, the build is still needed: `doenetml-worker-rust/lib-doenetml-core/tests/parse-dast.ts` reads `parser/dist`.

A third route reaches neither a `dist/` nor a `src/`: `node_modules/lib-doenetml-worker` is a symlink into `doenetml-worker-rust/lib-js-wasm-binding/pkg`, the untracked output of `wasm-pack`. `doenetml-worker-javascript/src/test/utils/test-core.ts` imports the Rust core through it, so every Vitest test in that package runs against whatever WASM was last built — and nothing in the package's *build* graph produces it, because the JavaScript worker only imports types from `@doenet/doenetml-worker`. A WASM older than the Rust sources fails silently and in the worst possible way: the core still runs and still answers, just with the behavior of the older build. That is how `statePersistenceKeying` and `statePersistenceShadows` came to fail locally while CI was green on the same commit (Doenet/DoenetML#1976) — CI builds `packages/doenetml-worker` before the test job, and a local run had no equivalent step. Its `test` scripts now depend on `../doenetml-worker-rust:build:rust`, so `npm run test -w @doenet/doenetml-worker-javascript` rebuilds the WASM; a bare `npx vitest` inside the package still does not, which is one more reason to use the workspace script.

The same dependency closes a route back into the *JavaScript* worker's own `dist/`. `@doenet/debug-hooks` is bundled with `@doenet/doenetml-worker-javascript` left external, so `resolvePathImmediatelyToNodeIdx` — which `test-core.ts` hands every test as `resolvePathToNodeIdx` — calls `expandCompositeComponent` out of the built worker while the test around it reads `src/`. `test:before` depends on `../debug-hooks:build`, which depends on this package's `build`, so an edit under `src/` is now rebuilt before the suite runs rather than half-ignored. That one build is why a test run straight after a source edit pays a `vite build` instead of a cache hit. It runs once per invocation of the script, though, so an `npm run test -w @doenet/doenetml-worker-javascript` left sitting in vitest's watch mode keeps re-running against the build it started with — pass `-- --run` and start a new one after an edit.

The failure is usually silent and misleading. A missing export throws (`X is not a function`), which is at least obvious; more often the old code still runs and the test **passes against the previous behavior**, or a fix you just made appears not to work. Do not conclude a change had no effect until you have rebuilt.

A build that is already up to date is a Wireit cache hit and takes well under a second, so just run it — do not try to reason about whether it is needed.

Two extra traps:

- **Generated sources.** A generator that writes into `src/generated/` (`npm run build:schema -w packages/static-assets`, `npm run codegen -w @doenet/i18n`) has not produced a `dist/` yet. Run the package's `build` afterwards, or consumers keep reading the old artifact. Adding an i18n locale needs the full sequence: `codegen -w @doenet/i18n` → `build -w @doenet/i18n` → `build:schema -w packages/static-assets` → `build -w @doenet/static-assets`.
- **`@doenet/test-cypress`** has its own rule, below, and a root `npm run build` does not cover it.

Commonly edited packages that others consume: `utils`, `parser`, `i18n`, `static-assets`, `lsp-tools`, `doenetml-worker-javascript`, `ui-components`. When in doubt about the graph, `npm run build:all` is the blunt instrument.

### What tests exist

[docs/TEST_INVENTORY.md](docs/TEST_INVENTORY.md) lists every kind of test, benchmark and check, grouped by what it guards. The page is edited by hand, and CI reads its tables: it fails when a test file belongs to no kind there. Before adding a new kind of test, check that page's Overlaps; to add one, add a row to the right table and run `npm run check:test-inventory`.

### Running the tests

Read [TEST_RUN_INSTRUCTIONS_FOR_AGENTS.md](TEST_RUN_INSTRUCTIONS_FOR_AGENTS.md) before running tests. Highlights:
- For `@doenet/test-cypress`, rebuild before Cypress runs after code changes. The same built pages serve the 0.7 viewer's e2e specs, which live in `packages/doenetml-legacy/test/cypress/e2e`.
- Follow the required sequence: `build -> preview -> cypress run`.
- Run Cypress with `test-cypress-fast-fail` or `test-cypress-all`. **`npm run test-cypress`
  is `cypress open`** — it opens a GUI and never exits; so is
  `test:prefigure-live-accessibility`.
- Do not rely on an old build or an already-running preview server after source edits.
- The runbook includes non-interactive test commands, Cypress preview-server workflow, fail-fast Cypress commands, and stale-asset troubleshooting.

### Test Tooling

- **Vitest** for unit tests, component logic, and utility functions (files: `*.test.ts`, `*.test.tsx`)
- **Cypress** for e2e tests, user interactions, and full rendering (files: `cypress/e2e/*.cy.js`)
- **Cargo** for the cells core in `packages/cells-core` (`npm test -w @doenet/cells-core` builds the parser first, since the tests shell out to it; `npm run lint` there is the fmt and clippy gate CI runs)
- **Cargo** for the Rust core in `packages/doenetml-worker-rust` — reference resolution, the flattener, the resolver and the name maps (files: `lib-doenetml-core/src/**/*.test.rs`, `lib-doenetml-core/tests/`)
- **Performance harness** (`packages/doenetml-worker-javascript/src/test/perf/`): a component census of twelve one-construct documents, snapshotted in the ordinary test groups, and an opt-in bench (`PERFBENCH_RESULT=<path>`) over the slow-document fixtures, with drag timing on a 50-point dot plot, that CI writes to the `Perf Bench` job summary. A change to what a reference, attribute or repeat creates shows up as a snapshot change: update it deliberately and paste the before/after bench rows in the PR. See the README there.
- Tests are grouped; run by group number to parallelize CI

### Tagging tests by principle

The principles in [`docs/principles/`](docs/principles/README.md) each have an id `FAMILY-t.n` (`INTERACTION-1.4`, `ATTRIBUTES-2.2`): the family, the tier `t` (1 or 2; Tier 3 notes have no id), and its number in that family and tier. In `doenetml-worker-javascript`, a Vitest test that checks a principle carries its id as a native Vitest tag, so the suite can be run, and a new core judged, principle by principle ([`testing-principles.md`](docs/principles/testing-principles.md) §2.2). **Tag each test you add or change:**

```ts
import { principle } from "../principles/principle";

it("drags a polygon rigidly", { tags: principle("INTERACTION-1.4") }, async () => { … });
```

- `principle("INTERACTION-1.4")` gives `["INTERACTION-1.4", "tier1"]`: the id and its tier, read from `src/test/principles/registry.ts`. Several ids give all of them and the lowest tier: `principle("ANSWERS-1.5", "DIAGNOSTICS-2.4")`.
- Tag what the test **checks**, not every id its name or comments mention in passing.
- A test that depends on private state also gets `internal`: `{ tags: [...principle("ANSWERS-1.5"), "internal"] }`, or `{ tags: ["internal"] }` alone. An alternative core runs `--tags-filter '!internal'`. The tag is decided by what the test does when it runs, not by its text. `npm run trace:internal -w @doenet/doenetml-worker-javascript` runs the suite with each test's core wrapped (`src/test/utils/trace-internal-reads.ts`) and records, per test, every:
  - read of a `stateValues` name that no component in `packages/static-assets/src/generated/doenet-schema.json` lists as a property;
  - read of an entry's `activeChildren`, `replacements` or `sharedParameters`;
  - read or write of `core.core.<anything>` (`componentInfoObjects` included), other than `core.core.diagnostics` and `core.core.saveImmediately`, which stand for a public diagnostics list and a save;
  - call of `takeErrorsReportedAfterLoad`, which reads the core's `DiagnosticsManager`;
  - use of `rustCore`, the JavaScript core's name resolver, which `createTestCore` returns beside the core.

  A read made by an action helper of `utils/actions.ts` doesn't count: those read `activeChildren` only to find an input's cell, the driver layer an alternative core supplies. A test with a recorded read is `internal`; one without is not, except for what the run can't see, which is tagged by hand:
  - a test that calls a module of the JavaScript core directly instead of loading a document (`utils/validCombinations.test.ts`; `diagnostics/errorsAfterLoad.test.ts`, which unit-tests `DiagnosticsManager`): another core won't have the module;
  - a test that spies on a core's internals (`vi.spyOn(RustCore.prototype, …)`, `vi.spyOn(Copy, …)`; a spy on `console` is not);
  - a `describe` whose `beforeAll` reads private state for its tests (the collections conformance matrix, which reads its cells' text through `core.core.components`; the run records such a read with no test);
  - the `describe.skipIf(DOENET_TEST_CORE === "rust")` blocks.

  The run writes `out/trace-internal/report.json` and prints how many tests read private state without the tag, and how many have the tag without a recorded read (the matrix and the hand-tagged tests above are among them). Tag a new test by what it does, and re-run the check when in doubt (for a few files, see the header of `scripts/trace-internal-report.ts`). A test that only uses a JavaScript helper to compute its expected values (`latexToText`, `latexToMathFactory`), or switches a build flag (`setListFormsEnabled`), reads nothing private and is not `internal`.
- A test of a Tier 3 note, which has no id, is tagged `{ tags: ["tier3"] }`.
- A test of behavior that was deliberately changed from what the JavaScript core did before (an older core fails it by design) also gets `changed`. A `D…` decision is never a tag: tag the principle that states the behavior now.
- Tags are strict: an unknown id throws when the file loads.
- The EDITOR principles are tested in `packages/lsp-tools` (`test/editor-principles.test.ts`), tagged the same way with `principle` from `test/principle.ts`; its `vite.config.ts` registers the same tags.
- The registry is read from the headings of `docs/principles/*.md`, `### FAMILY-t.n: statement`, so a principle added, renamed or re-tiered there is a tag at once. The tag specs' statements, `### tag.slug: statement` in `docs/tags/<tag>.md` (`point.coordinates`, under `##` group headings that carry no id), are read the same way and tagged the same way: `principle("point.coordinates")`. A tag statement has no tier, so naming only tag statements adds no `tierN` tag ([`docs/tags/README.md`](docs/tags/README.md)). `src/test/principles/registry.test.ts` checks the headings (each principle id once, numbered 1, 2, 3, … per family and tier; each tag statement id once, in its tag's file) and every `principle()` call in a test file, and prints how many calls name each id.

Run by tag with `--tags-filter`, which takes `!`, `&&`, `||` and `*`:

```bash
npm run test -w @doenet/doenetml-worker-javascript -- --run --tags-filter tier1
npm run test -w @doenet/doenetml-worker-javascript -- --run --tags-filter INTERACTION-1.4
npm run test -w @doenet/doenetml-worker-javascript -- --run --tags-filter 'VALUES-* && !internal'
```

A tag statement has no tier, so `tier1` and `tier2` select only tests that name a principle; select a tag's tests by its statements, `--tags-filter 'point.*'`.

### Expected-failure markers

A spec case (`yaml case` in `docs/principles/*.md` and `docs/tags/*.md`) that a core is known to fail carries a marker, `expectedFailures: { js | cells: { ref, reason, fails } }`; a docs example a core is known to fail is listed in `src/test/docsExamples/knownFailures/` of `doenetml-worker-javascript`. On the JavaScript core a marker is exact: a marked case that passes, or fails other than as its `fails` names, fails its test. On the cells core, whose markers move each time main is merged, that is reported instead of failed (`src/test/principles/markerDrift.ts`): the run ends with "unexpected passes: N" and "drifts: M", and on CI the same goes into the job summary. An unmarked case that fails still fails on both cores, and so does a `fails` of the wrong form. The cells integrator's hourly pass clears what is reported, so don't leave a reported line for long, and don't count on a cells marker to catch a regression in a marked case: check the summary.

After merging main, or pulling a merge of it, rebuild before trusting a failure: `npm run test:before -w @doenet/doenetml-worker-javascript` (the parser, now in `packages/parser`, among what it builds) and the cells wasm (`npm run build:rust -w @doenet/cells-core` and `build:rust:test`). A stale built parser or wasm fails cases that pass, such as a `<select>`'s w0145/e0099 and TYPES-2.5.

### Common Test Commands

```bash
# Every workspace's `test` script (very slow): Vitest across the JS packages,
# plus `doenetml-worker-rust`, whose `test` compiles and runs the Rust suite.
npm run test

# The same set minus `doenetml-worker-javascript`, Rust suite included.
# This is what CI's `Test Main` job runs.
npm run test:all-no-worker-js

# Run targeted Vitest (e.g., prefigure package)
npm run test -w @doenet/prefigure -- --run test/index-api.test.ts

# Run the Rust core suite on its own (builds the node parse harness, then cargo).
# See TEST_RUN_INSTRUCTIONS_FOR_AGENTS.md — a bare `cargo test` runs nothing.
npm run test -w @doenet/doenetml-worker-rust

# Run Cypress e2e tests in groups (recommended)
npm run test:e2e-group1
npm run test:e2e-group2
npm run test:e2e-group3
npm run test:e2e-group4
npm run test:e2e-group5
npm run test:codemirror-cypress

# Run a single Cypress spec (fast-fail mode)
npm run test-cypress-fast-fail -w @doenet/test-cypress -- --config specPattern=cypress/e2e/prototype/choiceInputTag.cy.js
```

## Coding Conventions

- **No `private` class fields or methods.** Use an underscore prefix for internal members (`_field`).
- **No fire-and-forget promises.** Always attach an explicit `.catch(...)` handler to intentionally unawaited Promises, or use `async`/`await`.
- **Prefer function declarations** over function-valued variables (`function foo() {}` over `const foo = () => {}`), unless reassignment or dynamic replacement is required.
- **Prefer `async`/`await`** over `.then(...)` / `.catch(...)` chains.

## Commit Hygiene

- Format changed files with Prettier before committing: `npm run prettier:format`
- Files that should never be staged or committed (local development / planning notes):
  - `packages/doenetml/dev/testCode.doenet` and `packages/doenetml-legacy/dev/testCode.doenet`
  - Untracked `*.md` files in the repository root

If you edit these during development they will show as modified, but should not be staged. (Each package's `dev/main.tsx` is shared dev-harness infrastructure: intentional changes to it may be committed, but avoid committing throwaway local edits such as the legacy one's `USE_LOCAL_PREFIGURE` toggle.)

### Agent attribution on commits

When an agent composes a commit, credit it with a `Co-authored-by:` trailer (a blank line before the trailer block) rather than a marketing-style "Generated with …" footer in the commit body. Use the actual model/agent name and its no-reply email — do not hardcode one specific model. For example:

    Co-authored-by: Claude Opus 4.8 <noreply@anthropic.com>

The goal is simply to record that an agent helped author the change; substitute whatever model or agent is actually composing the commit.

## PR Creation

This checkout may use a personal fork as `origin` and the canonical `Doenet/DoenetML` as `upstream`.

- **Always base PRs on `upstream/main`**, not `origin/main`. The one exception is a backport to a maintenance line, which is based on and targets that branch instead — see [Releasing](#releasing).
- Push your branch to your fork (`origin`), then create the PR targeting `Doenet/DoenetML:main`.
- **Preferred method: GitHub CLI (`gh`).** The `mcp_gitkraken_pull_request_create` tool requires authentication that may not be available.
- Command format: `gh pr create --repo Doenet/DoenetML --base main --head <fork-owner>:<branch>`. Replace `<fork-owner>` with your GitHub username (e.g., `dqnykamp:my-branch`).
- Before pushing, run `npm run prettier:format` on modified files.
- Before creating the PR, confirm only intended files are staged — this repository often has unrelated local work in the tree.
- After creating the PR, verify the branch has been pushed to `origin` and the PR links to the correct target branch (`Doenet/DoenetML:main`).
- Do not put the issue number in the PR title or in commit subjects on the branch. Squash-merge appends ` (#<PR-number>)` automatically; a title like `fix: ... (#1179)` becomes `fix: ... (#1179) (#1182)` after merge. Reference issues from the PR body instead (e.g. `Closes #1179.`).

## Agent-Authored GitHub Activity

When an agent posts a PR comment, opens an issue, or comments on an issue, end the body with a footer noting that an agent helped compose the text, so reviewers can see at a glance that it was machine-generated. Use the footer appropriate to whatever agent system is actually in use — the point is to flag agent involvement, not to advertise a particular product. For example:

```
🤖 Generated with [Claude Code](https://claude.com/claude-code)
```
```
🤖 Generated with [GitHub Copilot](https://github.com/features/copilot)
```

Match the footer to the agent that authored the content (and update the link/label accordingly for any other agent system).

This includes review-comment replies posted via `gh api ... /replies`, full reviews (their summary body and any inline comments) posted via `gh api ... /reviews`, top-level PR comments, and any `gh issue create` / `gh issue comment` invocations. PR and issue *descriptions* created via `gh pr create` / `gh issue create` already get the footer through their templated body — this rule is the catch for the smaller surfaces where it's easy to forget. A PR description written with `gh api` (creating a PR, or editing one with `gh api -X PATCH repos/<owner>/<repo>/pulls/<number> -F body=@<file>`, the one kind of PATCH the safety hook allows, which also works on `.../issues/<number>`) needs the footer too, and so does an issue opened with `gh api repos/<owner>/<repo>/issues`, which is how cloud sessions open issues, since they cannot run `gh issue create`. Cloud sessions may also see a second footer, `_Generated by [Claude Code](https://claude.ai/code)_`, appended to what they post; that is added by the hosting environment, not by this rule. On issues and comments it is added after the footer above; on pull request descriptions the environment removes the footer above and leaves only its own. Neither can be prevented from the repository, so include the footer above anyway and don't try to remove the second one.

## Agent Skills

Project skills live in `.claude/skills/<name>/SKILL.md`, where both Claude Code and GitHub Copilot find them; `.agents/skills` is a symlink to the same folder for agents that look there. They cover changesets, DoenetML and PreTeXt authoring, docs authoring, and fetching the DoenetML behind a doenet.org activity link. Add new skills there too.

## Releasing

DoenetML ships from two lines: `main` (current) and a maintenance branch (`0.7`) taking patch-only backports. **[`docs/RELEASING.md`](docs/RELEASING.md)** is the runbook — the dist-tag scheme and why maintenance tags carry a suffix, how a stable release is cut, the backport flow, how to open the next line, and the handful of npm and GitHub Actions behaviours that make this area surprising.

Two things worth knowing before touching anything here: a backport PR is based on the maintenance branch rather than `main`, and `latest` on npm always belongs to whatever line `main` is on — so a change that reaches users on the maintenance line got there by being cherry-picked to it after landing here.

## Changesets

The repo uses Changesets for version management. Configuration is in `.changeset/config.json`. **When creating or editing a file under `.changeset/`, invoke the [`changesets`](.claude/skills/changesets/SKILL.md) skill** — it documents which `@doenet/*` packages a changeset must list, which must never appear, how version propagation works (one-directional, forward to consumers only), the private-flag trap, and the changeset file format. Don't pattern-match the package list from a sibling `.changeset/*.md` without consulting the skill — recurring mistakes have crept in that way, always the same shape: listing an internal package (`@doenet/utils`, `@doenet/lsp-tools`, `@doenet/static-assets`, …) instead of the published packages that carry the change to users. Only six packages are ever published from `main`; the other `@doenet/*` packages are internal, and most are bundled into `@doenet/doenetml` (and the core, into `@doenet/doenetml-headless` too).

### Changes that make a 0.7 document behave differently

A converter from 0.7 to 0.8 is being built from the list in [#2457](https://github.com/Doenet/DoenetML/issues/2457). A change that makes a document written for 0.7 give an error, show something else or grade differently also does one of these, in the same pull request or right after it:

- adds or edits a rule in `packages/v07-to-v08`, once that package is on the branch you work on;
- otherwise adds a line to #2457, as a comment: what the document writes, what it gave in 0.7, what it gives now, and whether a rewrite keeps the old behavior.

This holds for a decision written into `docs/` too. A fix of a plain bug that no document could rely on needs neither.

## Key State & Data Flow

### Redux Store Structure
`packages/doenetml/src/state/` holds the viewer's store: the document's elements, the worker's state and the errors, with thunks that call the core.

The 0.7 viewer's, in `packages/doenetml-legacy/src/state/`:
- **`main` slice** — document state, component data, update queue
- **`keyboard` slice** — virtual keyboard focus tracking

Components dispatch actions to update UI state; the worker listens for changes and updates document computation.

### Worker Communication
The worker receives serialized updates and returns rendered component states. Redux selectors provide derived state to UI components.

## Common Tasks

### Add a new component type
1. Implement the **component** in `packages/cells-core`, as [`docs/guide/component.md`](packages/cells-core/docs/guide/component.md) walks through; if it appears in the DAST/normalized-DAST schema, update the relevant schema definitions too
2. Implement the **UI renderer** in `packages/doenetml/src/renderers/doenet` ([`docs/guide/renderer.md`](packages/cells-core/docs/guide/renderer.md))
3. Add **tests**: a component spec in `cells-core`, and Vitest or Cypress for the renderer
4. Add a **changeset** if user-facing (see the [`changesets`](.claude/skills/changesets/SKILL.md) skill for which packages to list)

### Debug a rendering issue
1. Start `npm run dev` and inspect the browser console
2. Use Redux DevTools to inspect state changes
3. Run `npm run test -w @doenet/test-cypress` to verify e2e tests still pass

## Performance & Notes

- The worker runs heavy computations off the main thread; avoid blocking UI updates
- Large documents or deeply nested variants can cause lag; consider profiling with DevTools
- Rust/WASM changes require a full rebuild of `packages/doenetml-worker-rust`; Wireit handles this but can be slow the first time
