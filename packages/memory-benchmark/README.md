# @doenet/memory-benchmark

Headless-browser memory benchmark for embedded DoenetML. It serves the built
`@doenet/standalone` bundle locally, loads it in headless Chromium under
several embedding scenarios, and reports steady-state memory per scenario.

This harness produced the baseline numbers in the memory meta-issue,
[Doenet/DoenetML#1441](https://github.com/Doenet/DoenetML/issues/1441). Re-run
it after changes tracked there to measure progress.

## Usage

```bash
# Builds @doenet/standalone first (via wireit), then runs all scenarios
npm run benchmark -w @doenet/memory-benchmark

# Custom instance counts, document-scaling sizes, or a custom document
node src/measure.mjs --counts 1,8
node src/measure.mjs --sizes 25,100,500
node src/measure.mjs --doenetml path/to/doc.doenetml

# Run a subset of scenarios (regex over scenario names)
node src/measure.mjs --only 'workers' --sizes ""

# The cells or Rust core instead of the JS core (packages/benchmark's
# comparison). Only the scenarios with an equivalent run: blank, iframe-N and
# repeat-S; neither viewer has an embed API, so one-realm, shared-worker,
# raw-worker and windowed scenarios are the JS core's alone. Both run in the
# prototype viewer (packages/doenetml-prototype) through packages/benchmark's
# page for it (the cells core at ?core=cells). The Rust core skips repeat-S,
# since it drops a repeat's iterations. Build the page first:
# npm run build:rust-viewer -w @doenet/benchmark
node src/measure.mjs --core cells
node src/measure.mjs --core rust

# A machine that cannot reach cdn.jsdelivr.net (MathJax and its font):
# answer those requests from unpacked npm tarballs, <dir>/<package>@<version>/,
# as packages/benchmark's browser harness does. Without it, the viewers run
# without MathJax and measure light.
BENCH_NPM_MIRROR=<dir> node src/measure.mjs --core cells
```

Playwright's Chromium must be installed once: `npx playwright install chromium`.

## Scenarios

| Scenario           | What it models                                                                                                |
| ------------------ | ------------------------------------------------------------------------------------------------------------- |
| `blank`            | Browser baseline, no DoenetML                                                                                   |
| `direct-N`         | N viewers sharing one realm (`renderDoenetViewerToContainer` on one page)                                       |
| `iframe-N`         | N viewers in one iframe each, the way `@doenet/doenetml-iframe` and PreTeXt embed documents                     |
| `iframe-xorigin-N` | Like `iframe-N`, but the standalone bundle (and its co-located worker) is served from a second, CORS-enabled origin — the cross-origin CDN situation PreTeXt and doenet.org are actually in |
| `shared-N`         | Like `direct-N`, but with the shared core-worker host (#1466) opted in (`doenetGlobalConfig.useSharedCoreWorker`) — cores multiplex onto shared workers instead of one dedicated worker per viewer |
| `iframe-shared-N`  | The full #1466 deployment model: cross-origin CDN bundle AND a parent-owned shared host worker the iframes' cores multiplex onto (as `doenetml-iframe`'s `useSharedCoreWorker` arranges) |
| `workers-parse-N`  | N raw core workers, script evaluated only, no document — isolates the per-worker script parse/eval floor       |
| `workers-init-N`   | `workers-parse-N` + WASM compile/instantiate + the document-independent core handshake on an empty document — the per-instance share a shared/multiplexed worker (#1441 stream E) would eliminate |
| `repeat-S`         | One viewer with a generated `<repeatForSequence>` document of S iterations (≈5S components) — document scaling |

Each scenario runs in a fresh browser instance. The harness waits for every
core to report ready (`initializedCallback`), lets workers/MathJax settle,
forces a GC, then measures.

## Metrics

- **`totalPssMB`** (Linux only, the primary metric): PSS summed over the whole
  browser process tree, from `/proc/<pid>/smaps_rollup`. PSS apportions shared
  pages among sharers, so totals are meaningful across multi-process Chromium.
  Also broken down by process type (`byType`).
- **`mainRealmJsHeapMB`**: the top page realm's `performance.memory` JS heap.
  Note this does *not* include worker heaps, so it dramatically understates
  per-instance cost — use PSS for conclusions.
- **`workers` / `frames`**: live worker and frame counts (each viewer boots a
  core worker; MathJax v4 adds one worker per realm).

The summary printed to stderr includes the **marginal cost per additional
instance** for both embedding styles and the **document-scaling cost** of each
`repeat-S` scenario over the small document — the headline numbers tracked in
Doenet/DoenetML#1441.

## Baseline (2026-07, @doenet/standalone 0.7.20)

| Scenario   | totalPssMB | headline                                        |
| ---------- | ---------- | ----------------------------------------------- |
| blank      | 207        | —                                               |
| direct-1   | 552        | first instance ≈ +345 MB                        |
| iframe-1   | 554        | —                                               |
| direct-4   | 944        | ≈ +131 MB per additional direct instance        |
| iframe-4   | 1153       | ≈ +200 MB per additional iframe instance        |
| repeat-25  | 766        | ~125 components: ≈ +214 MB over the small doc   |
| repeat-250 | 2046       | ~1250 components: ≈ +1494 MB over the small doc |

In the `repeat` scenarios the main realm's JS heap grows only 78 → 93 MB
while the renderer process grows by ~1.5 GB — i.e. essentially all of the
document-scaling cost is inside the core worker, which is what
Doenet/DoenetML#1428–#1431 target.

## The cells core (2026-12, `main` at c53a7d6)

**Budget: 20 MB marginal per viewer on a page** (`packages/benchmark/METHOD.md`).
**Measured: about 100 MB per additional viewer, five times the budget.**

Setup:
- `node src/measure.mjs --core cells --counts 1,4,8 --sizes 25,250`, three runs.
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
- **The JS core, for comparison:** the 2026-07 baseline above measured about 200 MB per additional iframe viewer. These are different machines and viewers, so compare the shapes, not the numbers.

The budget is not met. Sharing one MathJax across a page's viewers, and one core worker across them (as `shared-N` does for the JS core), are the largest levers. Neither is available to the prototype viewer's iframes today.

## Caveats

- PSS requires Linux (`/proc`). On other platforms only the JS-heap metric is
  reported.
- Results vary a few percent run to run; compare like against like on the same
  machine, and prefer the marginal (slope) numbers over absolute totals.
- The default document is small; document-scaling costs (component tree,
  dependency graph in the worker) need a larger `--doenetml` to show up.
