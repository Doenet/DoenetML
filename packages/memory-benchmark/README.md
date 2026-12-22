# @doenet/memory-benchmark

Headless-browser memory benchmark for the prototype viewer on the cells core.
It serves packages/benchmark's prototype viewer page (at `?core=cells`)
locally, loads it in headless Chromium, one same-origin iframe per viewer,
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

# A machine that cannot reach cdn.jsdelivr.net (MathJax and its font):
# answer those requests from unpacked npm tarballs, <dir>/<package>@<version>/,
# as packages/benchmark's browser harness does. Without it, the viewers run
# without MathJax and measure light.
BENCH_NPM_MIRROR=<dir> node src/measure.mjs
```

Playwright's Chromium must be installed once: `npx playwright install chromium`.

## Scenarios

| Scenario   | What it models                                                                                 |
| ---------- | ---------------------------------------------------------------------------------------------- |
| `blank`    | Browser baseline, no DoenetML                                                                  |
| `iframe-N` | N viewers in one same-origin iframe each                                                       |
| `repeat-S` | One viewer with a generated `<repeatForSequence>` document of S iterations (≈5S components) — document scaling |

Each scenario runs in a fresh browser instance. The harness waits for every
viewer to load its document, lets workers/MathJax settle, forces a GC, then
measures.

## Metrics

- **`totalPssMB`** (Linux only, the primary metric): PSS summed over the whole
  browser process tree, from `/proc/<pid>/smaps_rollup`. PSS apportions shared
  pages among sharers, so totals are meaningful across multi-process Chromium.
  Also broken down by process type (`byType`).
- **`mainRealmJsHeapMB`**: the top page realm's `performance.memory` JS heap.
  It does *not* include worker or iframe heaps, so use PSS for conclusions.
- **`workers` / `frames`**: live worker and frame counts.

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

## Caveats

- PSS requires Linux (`/proc`). On other platforms only the JS-heap metric is
  reported.
- Results vary a few percent run to run; compare like against like on the same
  machine, and prefer the marginal (slope) numbers over absolute totals.
- The default document is small; document-scaling costs (component tree,
  dependency graph in the worker) need a larger `--doenetml` to show up.
