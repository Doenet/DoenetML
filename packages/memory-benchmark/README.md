# @doenet/memory-benchmark

Headless-browser memory benchmark for the viewer on the cells core.
It serves packages/benchmark's viewer page locally, loads it in headless Chromium, one same-origin iframe per viewer,
and reports steady-state memory per scenario. It measures the budget of
20 MB marginal per viewer on a page (`packages/benchmark/METHOD.md`).

Its JavaScript-core and older-Rust-core scenarios (one realm, cross-origin
CDN, shared workers, raw workers, windowed mounting) were removed on
2026-12-22; the 2026-07 JS-core baseline is in
[Doenet/DoenetML#1441](https://github.com/Doenet/DoenetML/issues/1441) and in
this file's git history.

## Usage

```bash
# Build the viewer page first: npm run build:rust-viewer -w @doenet/benchmark
npm run benchmark -w @doenet/memory-benchmark

# Custom viewer counts, document-scaling sizes, or a custom document
node src/measure.mjs --counts 1,8
node src/measure.mjs --sizes 25,100,500
node src/measure.mjs --doenetml path/to/doc.doenetml

# Run a subset of scenarios (regex over scenario names)
node src/measure.mjs --only 'iframe' --sizes ""

# Also run shared-core-N: the iframes' cores on one cells worker, as a host's
# shared core pool would host them (the viewer page's ?sharedCore=parent)
node src/measure.mjs --shared-core

# Also run shared-speech-N: the iframes' MathJax speech workers as one on the
# parent page, each viewer keeping its own core worker (the viewer page's
# ?sharedSpeech=parent; a measurement prototype, not the viewer's path)
node src/measure.mjs --shared-speech

# A machine that cannot reach cdn.jsdelivr.net (MathJax and its font):
# answer those requests from unpacked npm tarballs, <dir>/<package>@<version>/,
# as packages/benchmark's browser harness does. Without it, the viewers run
# without MathJax and measure light.
BENCH_NPM_MIRROR=<dir> node src/measure.mjs
```

Playwright's Chromium must be installed once: `npx playwright install chromium`.

## Scenarios

| Scenario          | What it models                                                                                                 |
| ----------------- | -------------------------------------------------------------------------------------------------------------- |
| `blank`           | Browser baseline, no DoenetML                                                                                  |
| `iframe-N`        | N viewers in one same-origin iframe each                                                                       |
| `shared-core-N`   | `--shared-core`: N viewers whose cores share one cells worker                                                  |
| `shared-speech-N` | `--shared-speech`: N viewers whose MathJax speech workers are one worker on the parent page                    |
| `repeat-S`        | One viewer with a generated `<repeatForSequence>` document of S iterations (≈5S components) — document scaling |

Each scenario runs in a fresh browser instance. The harness waits for every
viewer to load its document, lets workers/MathJax settle, forces a GC, then
measures.

## Metrics

- **`totalPssMB`** (Linux only, the primary metric): PSS summed over the whole
  browser process tree, from `/proc/<pid>/smaps_rollup`. PSS apportions shared
  pages among sharers, so totals are meaningful across multi-process Chromium.
  Also broken down by process type (`byType`).
- **`totalPssAllGcMB`** (Linux only): the same total, read again after a
  forced GC in every worker as well as the page. `totalPssMB` forces a GC in
  the page only, so it also counts garbage idle workers haven't collected
  (about 18 MB per viewer is MathJax's speech worker's start-up). Read after
  `totalPssMB`, so it can't change it; the summary prints both marginals. The
  budget is read against `totalPssMB`.
- **`mainRealmJsHeapMB`**: the top page realm's `performance.memory` JS heap.
  It does _not_ include worker or iframe heaps, so use PSS for conclusions.
- **`workers` / `frames`**: live worker and frame counts.
- **`speechWorkers` / `workerKinds`** (the summary's `speech` column): how many of the workers are MathJax's speech worker (one per document it typesets, so one per iframe; about 2.4 MB fixed and 8.5–12 MB of heap each, below), and every worker by its script's file name.

The summary printed to stderr includes the **marginal cost per additional
viewer** and the **document-scaling cost** of each `repeat-S` scenario over
the small document.

## The cells core (2026-12, `main` at c53a7d6)

**Budget: 20 MB marginal per viewer on a page** (`packages/benchmark/METHOD.md`).
**Measured: about 100 MB per additional viewer, five times the budget.**

Setup:

- `node src/measure.mjs --counts 1,4,8 --sizes 25,250`, three runs.
- The cells core in the prototype viewer, one same-origin iframe per viewer.
- MathJax served from a local npm mirror (`BENCH_NPM_MIRROR`), since the machine could not reach the CDN.
- Chromium headless shell 1243 on a Claude Code cloud container (Intel Xeon @ 2.80 GHz, 4 vCPUs).

| Scenario   | totalPssMB (3 runs) | main-realm JS heap | workers |
| ---------- | ------------------- | ------------------ | ------- |
| blank      | 177, 179, 179       | 10 MB              | 0       |
| iframe-1   | 357, 357, 357       | 58 MB              | 2       |
| iframe-4   | 654, 657, 642       | 150 MB             | 8       |
| iframe-8   | 1032, 1034, 1078    | 257 MB             | 16      |
| repeat-25  | 372, 371, 372       | 58 MB              | 2       |
| repeat-250 | 429, 437, 426       | 69 MB              | 2       |

- **Marginal per additional viewer:** 96, 97 and 103 MB (iframe-1 to iframe-8, by run). By range: 95–100 MB from 1 to 4 viewers, 94–109 MB from 4 to 8.
- **The first viewer:** about +180 MB over the blank page.
- **Document scaling:** repeat-250 (about 1,250 components) costs +69 to +80 MB over iframe-1.
- **Where the per-viewer cost goes.** Each viewer starts two workers: the cells core's and MathJax's. About 28 MB of each viewer is JS heap in its iframe (the prototype viewer's React app and MathJax's main-thread part). A run with MathJax unreachable measured about 53 MB per viewer (iframe-1 306, iframe-4 469, iframe-8 679 MB). So MathJax (its worker and fonts) is roughly 45 MB of each viewer, and the core, its worker and the viewer page the other roughly 55 MB.
- **The JS core, for comparison:** the 2026-07 baseline (#1441) measured about 200 MB per additional iframe viewer. These are different machines and viewers, so compare the shapes, not the numbers.

The budget is not met. Sharing one MathJax across a page's viewers, and one core worker across them (as the JS core's shared-worker host did), are the largest levers. Neither is available to the prototype viewer's iframes today.

## Where one viewer's memory goes (2026-12-22, at 2ff60f03)

What the ~100 MB is made of, measured on the default document and three corpus documents (`packages/benchmark/fixtures`: plain `<p>Hello.</p>`, `sample-quadratic-inputs`, `homework`).

**Method.** A throwaway probe served `pages/cells-iframes.html` as `src/measure.mjs` does, with MathJax from the npm mirror, or blocked for the "without" columns. Each scenario ran in a fresh browser, measured 10 s after the last viewer initialized and 3 s after a forced GC in every isolate. Per scenario, the probe read:

- PSS of the browser's process tree, with the renderer's split by mapping (anonymous, executable, files);
- over raw CDP (`Target.attachToTarget`, flattened), `Runtime.getHeapUsage` for the page, each iframe and each worker, and `Memory.getDOMCounters`;
- the core worker's wasm memory, by wrapping `WebAssembly.instantiate` in a line prepended to `cells-worker.js`.

Control pages split the worker's costs: 4 empty workers; iframes of the viewer page with no document; workers that only `compileStreaming` the cells wasm; and workers that are posted one module compiled on the page. One run per scenario, so read ±2 MB as noise. The marginal below is from 1 to 2 viewers. It is smaller than the 1 → 8 slope above (about 68 against about 100 MB on the default document), which this probe does not explain. The parts are per viewer either way.

| Document         | Marginal, with MathJax | Without MathJax |
| ---------------- | ---------------------- | --------------- |
| plain `<p>`      | 57 MB                  | 38 MB           |
| default          | 68 MB                  | 44 MB           |
| sample-quadratic | 66 MB                  | 43 MB           |
| homework         | 72 MB                  | 47 MB           |

**The default document's ~68 MB:**

| Part                                                                                                                                             | MB                 | Whose                  |
| ------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------ | ---------------------- |
| The viewer page, before any document: the iframe's JS heap (the prototype bundle, React, Redux, i18n) of 14.7 MB, plus Blink and CSS             | ~20                | prototype              |
| The document's React tree, store and DOM (homework the most)                                                                                     | 1–5                | prototype              |
| MathJax: its speech worker (2.4 MB fixed, 8.5–12 MB heap), its main-thread heap (~3 MB), fonts, CHTML styles and about twice the DOM nodes       | ~24 (20–26)        | MathJax                |
| The compiled wasm module: the 7.6 MB of wasm bytes plus metadata, kept by each worker. Executable code is only ~1 MB, because V8 compiles lazily | ~9.2               | how the core is loaded |
| Wasm linear memory: 48 initial pages (3.0 MB, of which 0.63 MB data segments), grown 0.3 MB by the default document and 0.8 MB by homework       | 3.3 (homework 3.8) | core                   |
| The core worker's JS heap (glue, Comlink, bridge, session)                                                                                       | 2.2                | core                   |
| A worker's fixed cost (from 4 empty workers)                                                                                                     | 2.4                | —                      |
| Not attributed                                                                                                                                   | ~4–6               | —                      |

The core's own data is small. Of the core's ~17 MB per viewer, more than half is how the wasm is loaded.

**Levers:**

- **Compile the wasm once, and post the `WebAssembly.Module` to each worker.** Measured: an extra worker then costs 2.6 MB instead of 11.6 MB, so about −9 MB per viewer.
- **One core worker for several viewers** (`createCore` on the cells worker): about −15 MB per viewer: the module, the worker and the glue, and most of the initial 3 MB of linear memory. The sessions are small enough to share one linear memory.
- **One MathJax and speech worker for several viewers:** about −17 to −20 MB of its ~24.
- **Viewers in one realm instead of an iframe each:** −15 to −20 MB, the second copy of the prototype bundle's heap.

With the first three, a viewer comes to roughly 35 MB. With the fourth as well, it comes near the 20 MB budget.

**One core worker, measured** (2026-12-23, at 9bcc903f, `--counts 1,2,4 --shared-core`, one run; the iframes' cores on one cells worker through `createExternalCoreWorkerPort`):

| Viewers | Own workers (MB) | One core worker (MB) |
| ------- | ---------------- | -------------------- |
| 1       | 341              | 343                  |
| 2       | 433              | 409                  |
| 4       | 607              | 543                  |

The marginal from 1 to 4 viewers goes from about 89 to about 67 MB, so about −22 MB per viewer. That is more than the estimate above.

**Compiling the wasm once** (2026-12-23, after ee43106a0: the page compiles the cells wasm and gives the module to each worker it starts; one run each, total PSS for 1 / 2 / 4 viewers):

| Build                                                           | Own workers (MB) | One core worker (MB) |
| --------------------------------------------------------------- | ---------------- | -------------------- |
| Before (9bcc903f)                                               | 341 / 433 / 607  | 343 / 409 / 543      |
| After (ee43106a0)                                               | 340 / 426 / 598  | 340 / 408 / 537      |
| Cache on the top window (local experiment, before 5853b671)     | 339 / 418 / 568  | 340 / 406 / 537      |
| Top window, finished modules only (64dd8373)                    | 340 / 428 / 599  | 342 / 408 / 538      |
| Top window, pending compiles shared too (37f53701, at 5fd10ebb) | 342 / 419 / 573  | 341 / 409 / 539      |

- As committed, the module is compiled once per realm, and each iframe is a realm of its own. So the marginal barely moves (89 → 86 MB per viewer); it helps several viewers in one realm.
- Kept on the topmost same-origin window instead, the cache is shared by the iframes. Storing only finished modules shares nothing when the iframes start together (each looks before any compile has finished). Sharing the pending compile as well brings the marginal to about 77 MB, the ~10 MB expected.
- With one core worker, there is only one module to share, so compiling once adds nothing.

**One MathJax speech worker, probed; future work** (a page of 12 expressions per iframe, MathJax only, no viewer). Parked: the 20 MB budget is a goal for later, not a switch gate (2026-12-23), and the context menu below would need MathJax patched.

- With MathJax loaded by each iframe, each extra iframe costs about 65 MB.
- One engine on the parent page, with a MathDocument per iframe (`mathjax.document(iframeDocument, …)` with a handler on the iframe's window), still starts a speech worker per document and costs the same.
- Pointing every document at one speech worker (`doc.webworker = MathJax.startup.document.webworker`) costs about 5–7 MB per extra iframe, with speech on every expression and each document's CHTML styles in its own head.
- What it still lacks: MathJax's context menu fails in an iframe document. Its `instanceof HTMLElement` check is the parent realm's, and its popup lives in the parent document.
- Layout: a CHTML output per document renders 46.5 px wide where MathJax's own renders 50.2 px, even built from the startup output's options. With the one startup output shared instead, and a copy of its stylesheet (`chtmlStyles`) put in each iframe's head after typesetting, every iframe renders at 50.2 px. The copy is a snapshot: characters typeset later add rules to the shared sheet, so the copy must be refreshed after each typeset.

**One speech worker, measured** (2026-12-25, at b05973408, `--counts 1,4,8 --sizes "" --shared-speech`, three runs). Each iframe keeps its own MathJax; only the speech worker is one worker on the parent page. A hub queues the viewers' commands, restores each viewer's speech setup before its commands, and routes each answer back (`packages/benchmark/browser/rust-viewer/shared-speech.ts`).

| Viewers | Own speech workers (MB) | One speech worker (MB) |
| ------- | ----------------------- | ---------------------- |
| 1       | 453 / 453 / 453         | 454 / 455 / 454        |
| 4       | 680 / 682 / 679         | 572 / 580 / 573        |
| 8       | 975 / 977 / 978         | 720 / 624 / 720        |

- The marginal goes from 75 to about 38 MB per extra viewer. Run 2's 624 at 8 viewers is an outlier.
- Speech was the same in three iframes with and without it.
- Its risks are in `packages/doenetml/docs/criterion-6.md` §4.
- The same machine's JS viewer, run with this harness as it was before 2026-12-22, costs about 194 MB per extra viewer.

**What each iframe repeats at boot; future levers** (2026-12-23, at cc893a7ff; test-cypress pages in 3 or 4 same-origin iframes in Chromium, warm HTTP cache, network logged per frame). Parked with the speech worker above: the 20 MB budget is a goal for later, and both levers change packages the legacy viewer uses too.

- **Speech maps nobody asked for.** Each iframe's speech worker fetches and parses SRE's `base`, `en` and `nemeth` mathmaps; Nemeth is braille, loaded with braille off. The config is `@doenet/utils`' `mathjaxConfig`, the legacy viewer's too. Levers: start speech when it is first needed, or leave Nemeth out unless braille is turned on. Both are accessibility choices. The speech worker's cost is in the table above (2.4 MB fixed, 8.5–12 MB heap); what the maps add is not measured apart.
- **Keyboard keys typeset at mount.** On a one-formula page, 20 of the 21 `mjx-container`s are the virtual keyboard's key labels, typeset when it mounts with its tray closed (height 0). Under `@doenet/doenetml-iframe` this happens once, not per iframe: the wrapper hosts the keyboard and sets `externalVirtualKeyboardProvided` in each iframe, which the prototype honours. A host that puts viewers in iframes itself pays it per iframe. Lever: typeset the keys when the tray first opens (`@doenet/virtual-keyboard`).
- **Not repeated:** no schema or locale fetch (both bundled for English), and the cells wasm is compiled once for the page (37f537016).
- **Time, not memory:** from the document's message to its text, 0.6 s for one iframe, and 1.5–1.85 s each for four started together. Same-origin iframes share one renderer main thread, so their bundle evaluation and MathJax startup run one after another; the host's lazy mount is what helps there.

## Caveats

- PSS requires Linux (`/proc`). On other platforms only the JS-heap metric is
  reported.
- Results vary a few percent run to run; compare like against like on the same
  machine, and prefer the marginal (slope) numbers over absolute totals.
- The default document is small; document-scaling costs (component tree,
  dependency graph in the worker) need a larger `--doenetml` to show up.
