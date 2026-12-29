# Budgets: 2026-12-22-claude-cloud-128b7a4e

Machine **claude-cloud** (Intel(R) Xeon(R) Processor @ 2.10GHz, 4 cores, 16087 MB, Linux 6.18.44-fc-v3140 x64, Node v22.24.0); commit `128b7a4e`; 2026-12-22.

Builds: JS: source, bundled by src/bundle-driver.mjs; cells-prototype: wasm-pack --release (npm run build -w packages/cells-core).

Notes: Run in a Claude Code cloud container (4 vCPUs of a shared Intel Xeon host), not a dedicated machine: other tenants' load can move a number by several percent. Three rounds of the browser layer, each fixture in each viewer in turn; a page's figure is the median of the rounds. The JS viewer is the standalone build as published (its Rust wasm the workspace's --dev build, as the publish workflow builds it); the cells core built with wasm-pack --release and binaryen 117's wasm-opt from npm, since GitHub's binaryen download is blocked here. Chromium is Playwright's headless shell 1243 (BENCH_CHROMIUM). The second round ran with uncommitted changes to files the browser layer does not load (.github/workflows/ci.yml, docs/TEST_INVENTORY.md, the benchmark's package.json, scripts/render.mjs, and the new src/viewers.mjs, scripts/viewer-check.mjs and scripts/render-viewers.mjs), so it was recorded under a -dirty id; its records are merged here in order. The third round was rerun at a clean tree after the container restarted during it.

Each core in a real page with its own viewer, against the product budgets in [METHOD.md](../../../METHOD.md). These numbers include each viewer, which differ in maturity, so they are not a comparison between cores.

## Frame latency of a drag

Median time from a pointer move to the frame that shows the point moved: 16 ms per frame, 50 ms for a rebuild. Under it: p90 and how many of the moves got a frame. †: the Node layer did not check this core's values on the shape (it was skipped there, or did not finish), so the time is of work that was not checked.

| Fixture | JS | cells-prototype |
|---|---|---|
| lesson | ✗ 23 ms<br><sub>p90 28 ms · 59/61 frames</sub> | ✗ 18 ms<br><sub>p90 20 ms · 58/61 frames</sub> |
| sir | ✗ 2.0 s<br><sub>p90 2.0 s · 1/61 frames</sub> | ✗ 66 ms<br><sub>p90 157 ms · 21/61 frames</sub> |
| unit-circle-labeling | no frames | unsupported at locate |

## Frame rate during a drag

Animation frames the page drew per second, from the first pointer move of the drag to the last: 55 fps, whatever the points did. A page busy with a tick draws no frame. Under it: the p95 gap between frames.

| Fixture | JS | cells-prototype |
|---|---|---|
| dot-plot-drag-50 | unsupported at locate | error at tick |
| lesson | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> |
| sir | ✓ 58 fps<br><sub>p95 gap 17 ms</sub> | ✗ 55 fps<br><sub>p95 gap 33 ms</sub> |
| unit-circle-labeling | ✓ 56 fps<br><sub>p95 gap 17 ms</sub> | unsupported at locate |

## Load

Text to first render. The budget, 100 ms, is for `homework`; the other loads are for reference.

| Fixture | JS | cells-prototype |
|---|---|---|
| discrete-sir | timeout at load | 1.4 s |
| dot-plot-4 | 1.9 s | 387 ms |
| dot-plot-drag-50 | 1.1 s | 469 ms |
| hardware-assignment-2 | 9.6 s | 1.3 s |
| homework | ✗ 1.6 s | ✗ 648 ms |
| lesson | 1.5 s | 660 ms |
| measures-of-spread | 6.4 s | 874 ms |
| sir | 9.3 s | 1.3 s |
| textbook | 30 s | 5.1 s |
| unit-circle-labeling | 2.7 s | 747 ms |
| venn | 2.2 s | 753 ms |

## Bundle

Everything a page fetches to render a document, brotli: 1 MB. Under it: raw.

| Set | Size |
|---|---|
| javascript (eager set) | ✗ 4.83 MB<br><sub>raw 24.65 MB</sub> |
| javascript (whole dist, no maps) | ✗ 13.93 MB<br><sub>raw 65.32 MB</sub> |
| rust (wasm only) | ✓ 0.62 MB<br><sub>raw 7.39 MB</sub> |
| rust (prototype viewer page) | ✗ 3.50 MB<br><sub>raw 21.81 MB</sub> |
| cells (prototype viewer page) | ✗ 3.07 MB<br><sub>raw 12.43 MB</sub> |

Memory per viewer (budget 20 MB) is measured by `packages/memory-benchmark`, not in a run.
