# Budgets: 2026-12-23-claude-cloud-c0cff0ca

Machine **claude-cloud** (Intel(R) Xeon(R) Processor @ 2.10GHz, 4 cores, 16087 MB, Linux 6.18.44-fc-v5705 x64, Node v22.24.0); commit `c0cff0ca`; 2026-12-23.

Builds: JS: source, bundled by src/bundle-driver.mjs; cells-prototype: wasm-pack --release (npm run build -w packages/cells-core).

Notes: Run in a Claude Code cloud container (4 vCPUs of a shared Intel Xeon host), not a dedicated machine: other tenants' load can move a number by several percent. Three rounds of the browser layer, each fixture in each viewer in turn; a page's figure is the median of the rounds. The JS viewer is the standalone build as published (its Rust wasm the workspace's --dev build, as the publish workflow builds it); the cells core built with wasm-pack --release and binaryen 117's wasm-opt from npm, since GitHub's binaryen download is blocked here. Chromium is Playwright's headless shell 1243 (BENCH_CHROMIUM). MathJax 4.1.3 and its font are served from a local mirror of their npm tarballs (BENCH_NPM_MIRROR), not jsDelivr, so a first render does not wait on the network.

Each core in a real page with its own viewer, against the product budgets in [METHOD.md](../../../METHOD.md). These numbers include each viewer, which differ in maturity, so they are not a comparison between cores.

## Frame latency of a drag

Median time from a pointer move to the frame that shows the point moved: 16 ms per frame, 50 ms for a rebuild. Under it: p90 and how many of the moves got a frame. †: the Node layer did not check this core's values on the shape (it was skipped there, or did not finish), so the time is of work that was not checked.

| Fixture | JS | cells-prototype |
|---|---|---|
| lesson | ✗ 21 ms<br><sub>p90 23 ms · 59/61 frames</sub> | ✓ 1.51 ms<br><sub>p90 2.57 ms · 116/61 frames</sub> |
| sample-point-styles | ✗ 17 ms<br><sub>p90 66 ms · 27/61 frames</sub> | ✓ 1.08 ms<br><sub>p90 52 ms · 27/61 frames</sub> |
| sample-triangle-medians | ✓ 1.43 ms<br><sub>p90 17 ms · 32/61 frames</sub> | ✓ 1.52 ms<br><sub>p90 2.38 ms · 32/61 frames</sub> |
| sir | ✗ 1.9 s<br><sub>p90 1.9 s · 1/61 frames</sub> | ✗ 20 ms<br><sub>p90 63 ms · 42/61 frames</sub> |
| unit-circle-labeling | ✗ 80 ms<br><sub>p90 194 ms · 18/61 frames</sub> | ✓ 1.83 ms<br><sub>p90 2.50 ms · 56/61 frames</sub> |

## Frame rate during a drag

Animation frames the page drew per second, from the first pointer move of the drag to the last: 55 fps, whatever the points did. A page busy with a tick draws no frame. Under it: the p95 gap between frames.

| Fixture | JS | cells-prototype |
|---|---|---|
| dot-plot-drag-50 | unsupported at locate | unsupported at locate |
| lesson | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> |
| sample-point-styles | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> |
| sample-triangle-medians | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> |
| sir | ✓ 59 fps<br><sub>p95 gap 17 ms</sub> | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> |
| unit-circle-labeling | ✓ 58 fps<br><sub>p95 gap 17 ms</sub> | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> |

## Load

Text to first render. The budget, 100 ms, is for `homework`; the other loads are for reference.

| Fixture | JS | cells-prototype |
|---|---|---|
| discrete-sir | 8.2 s | 1.3 s |
| dot-plot-4 | 3.8 s | 639 ms |
| dot-plot-drag-50 | 1.6 s | 756 ms |
| hardware-assignment-2 | 8.6 s | 1.5 s |
| homework | ✗ 1.5 s | ✗ 869 ms |
| lesson | 1.4 s | 869 ms |
| measures-of-spread | 8.1 s | 1.4 s |
| sample-atom | 976 ms | 429 ms |
| sample-boolean-tests | 892 ms | 354 ms |
| sample-feedback | 985 ms | 427 ms |
| sample-headed-text | 833 ms | 311 ms |
| sample-input-labels | 818 ms | 320 ms |
| sample-list-collects | 895 ms | 431 ms |
| sample-matches-pattern | 827 ms | 378 ms |
| sample-math-list | 930 ms | 561 ms |
| sample-ode-initial | 946 ms | 446 ms |
| sample-point-styles | 807 ms | 341 ms |
| sample-quadratic-inputs | 932 ms | 432 ms |
| sample-set-answers | 1.0 s | 539 ms |
| sample-style-palette | 952 ms | 382 ms |
| sample-styled-graph | 934 ms | 369 ms |
| sample-triangle-medians | 1.0 s | 389 ms |
| sir | 8.3 s | 1.3 s |
| textbook | 27 s | 5.9 s |
| unit-circle-labeling | 2.2 s | 1.1 s |
| venn | 1.9 s | 873 ms |

## Bundle

Everything a page fetches to render a document, brotli: 1 MB. Under it: raw.

| Set | Size |
|---|---|
| javascript (eager set) | ✗ 4.83 MB<br><sub>raw 24.66 MB</sub> |
| javascript (whole dist, no maps) | ✗ 14.01 MB<br><sub>raw 65.65 MB</sub> |
| rust (wasm only) | ✓ 0.62 MB<br><sub>raw 7.39 MB</sub> |
| rust (prototype viewer page) | ✗ 3.60 MB<br><sub>raw 22.05 MB</sub> |
| cells (prototype standalone) | ✗ 4.18 MB<br><sub>raw 17.22 MB</sub> |
| cells (prototype viewer page) | ✗ 3.49 MB<br><sub>raw 13.94 MB</sub> |

Memory per viewer (budget 20 MB) is measured by `packages/memory-benchmark`, not in a run.
