# Budgets: 2026-12-22-claude-cloud-2ff60f03

Machine **claude-cloud** (Intel(R) Xeon(R) Processor @ 2.10GHz, 4 cores, 16087 MB, Linux 6.18.44-fc-v4990 x64, Node v22.24.0); commit `2ff60f03`; 2026-12-22.

Builds: JS: source, bundled by src/bundle-driver.mjs; cells-prototype: wasm-pack --release (npm run build -w packages/cells-core).

Notes: Run in a Claude Code cloud container (4 vCPUs of a shared Intel Xeon host), not a dedicated machine: other tenants' load can move a number by several percent. Three rounds of the browser layer, each fixture in each viewer in turn; a page's figure is the median of the rounds. The JS viewer is the standalone build as published (its Rust wasm the workspace's --dev build, as the publish workflow builds it); the cells core built with wasm-pack --release and binaryen 117's wasm-opt from npm, since GitHub's binaryen download is blocked here. Chromium is Playwright's headless shell 1243 (BENCH_CHROMIUM). MathJax 4.1.3 and its font are served from a local mirror of their npm tarballs (BENCH_NPM_MIRROR), not jsDelivr, so a first render does not wait on the network.

Each core in a real page with its own viewer, against the product budgets in [METHOD.md](../../../METHOD.md). These numbers include each viewer, which differ in maturity, so they are not a comparison between cores.

## Frame latency of a drag

Median time from a pointer move to the frame that shows the point moved: 16 ms per frame, 50 ms for a rebuild. Under it: p90 and how many of the moves got a frame. †: the Node layer did not check this core's values on the shape (it was skipped there, or did not finish), so the time is of work that was not checked.

| Fixture | JS | cells-prototype |
|---|---|---|
| lesson | ✗ 32 ms<br><sub>p90 44 ms · 60/61 frames</sub> | ✓ 1.91 ms<br><sub>p90 2.35 ms · 116/61 frames</sub> |
| sample-point-styles | ✗ 17 ms<br><sub>p90 66 ms · 27/61 frames</sub> | ✓ 1.61 ms<br><sub>p90 52 ms · 27/61 frames</sub> |
| sample-triangle-medians | ✓ 1.68 ms<br><sub>p90 122 ms · 32/61 frames</sub> | ✓ 1.92 ms<br><sub>p90 3.17 ms · 32/61 frames</sub> |
| sir | ✗ 2.2 s<br><sub>p90 2.2 s · 1/61 frames</sub> | ✗ 28 ms<br><sub>p90 95 ms · 42/61 frames</sub> |
| unit-circle-labeling | ✗ 128 ms<br><sub>p90 328 ms · 18/61 frames</sub> | ✓ 2.75 ms<br><sub>p90 3.84 ms · 56/61 frames</sub> |

## Frame rate during a drag

Animation frames the page drew per second, from the first pointer move of the drag to the last: 55 fps, whatever the points did. A page busy with a tick draws no frame. Under it: the p95 gap between frames.

| Fixture | JS | cells-prototype |
|---|---|---|
| dot-plot-drag-50 | unsupported at locate | unsupported at locate |
| lesson | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> |
| sample-point-styles | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> |
| sample-triangle-medians | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> |
| sir | ✓ 58 fps<br><sub>p95 gap 17 ms</sub> | ✓ 55 fps<br><sub>p95 gap 33 ms</sub> |
| unit-circle-labeling | ✗ 53 fps<br><sub>p95 gap 33 ms</sub> | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> |

## Load

Text to first render. The budget, 100 ms, is for `homework`; the other loads are for reference.

| Fixture | JS | cells-prototype |
|---|---|---|
| discrete-sir | timeout at load | timeout at load |
| dot-plot-4 | 2.4 s | 652 ms |
| dot-plot-drag-50 | 1.3 s | 725 ms |
| hardware-assignment-2 | 13 s | 2.0 s |
| homework | ✗ 2.1 s | ✗ 1.2 s |
| lesson | 2.0 s | 1.1 s |
| measures-of-spread | 7.4 s | 1.4 s |
| sample-atom | 1.1 s | 609 ms |
| sample-boolean-tests | 1.1 s | 469 ms |
| sample-feedback | 1.1 s | 493 ms |
| sample-headed-text | 1.0 s | 351 ms |
| sample-input-labels | 1.0 s | 376 ms |
| sample-list-collects | 1.1 s | 493 ms |
| sample-matches-pattern | 1.0 s | 437 ms |
| sample-math-list | 1.1 s | 646 ms |
| sample-ode-initial | 1.1 s | 507 ms |
| sample-point-styles | 1.0 s | 375 ms |
| sample-quadratic-inputs | 1.2 s | 504 ms |
| sample-set-answers | 1.3 s | 593 ms |
| sample-style-palette | 1.2 s | 486 ms |
| sample-styled-graph | 1.2 s | 432 ms |
| sample-triangle-medians | 1.2 s | 411 ms |
| sir | 10 s | 1.5 s |
| textbook | 35 s | 7.1 s |
| unit-circle-labeling | 3.0 s | 1.3 s |
| venn | 2.4 s | 1.0 s |

## Bundle

Everything a page fetches to render a document, brotli: 1 MB. Under it: raw.

| Set | Size |
|---|---|
| javascript (eager set) | ✗ 4.83 MB<br><sub>raw 24.66 MB</sub> |
| javascript (whole dist, no maps) | ✗ 13.97 MB<br><sub>raw 65.49 MB</sub> |
| rust (wasm only) | ✓ 0.62 MB<br><sub>raw 7.39 MB</sub> |
| rust (prototype viewer page) | ✗ 3.60 MB<br><sub>raw 22.03 MB</sub> |
| cells (prototype standalone) | ✗ 7.84 MB<br><sub>raw 50.84 MB</sub> |
| cells (prototype viewer page) | ✗ 3.36 MB<br><sub>raw 13.41 MB</sub> |

Memory per viewer (budget 20 MB) is measured by `packages/memory-benchmark`, not in a run.
