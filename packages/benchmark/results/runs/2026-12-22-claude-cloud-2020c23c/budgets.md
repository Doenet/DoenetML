# Budgets: 2026-12-22-claude-cloud-2020c23c

Machine **claude-cloud** (Intel(R) Xeon(R) Processor @ 2.10GHz, 4 cores, 16087 MB, Linux 6.18.44-fc-v4990 x64, Node v22.24.0); commit `2020c23c`; 2026-12-22.

Builds: JS: source, bundled by src/bundle-driver.mjs; cells-prototype: wasm-pack --release (npm run build -w packages/cells-core).

Each core in a real page with its own viewer, against the product budgets in [METHOD.md](../../../METHOD.md). These numbers include each viewer, which differ in maturity, so they are not a comparison between cores.

## Frame latency of a drag

Median time from a pointer move to the frame that shows the point moved: 16 ms per frame, 50 ms for a rebuild. Under it: p90 and how many of the moves got a frame. †: the Node layer did not check this core's values on the shape (it was skipped there, or did not finish), so the time is of work that was not checked.

| Fixture | JS | cells-prototype |
|---|---|---|
| lesson | ✗ 24 ms<br><sub>p90 31 ms · 60/61 frames</sub> | ✗ 18 ms<br><sub>p90 20 ms · 59/61 frames</sub> |
| sir | ✗ 2.1 s<br><sub>p90 2.1 s · 1/61 frames</sub> | ✗ 76 ms<br><sub>p90 452 ms · 21/61 frames</sub> |
| unit-circle-labeling | ✗ 131 ms<br><sub>p90 351 ms · 18/61 frames</sub> | unsupported at locate |

## Frame rate during a drag

Animation frames the page drew per second, from the first pointer move of the drag to the last: 55 fps, whatever the points did. A page busy with a tick draws no frame. Under it: the p95 gap between frames.

| Fixture | JS | cells-prototype |
|---|---|---|
| dot-plot-drag-50 | unsupported at locate | error at tick |
| lesson | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> |
| sir | ✓ 58 fps<br><sub>p95 gap 17 ms</sub> | ✓ 57 fps<br><sub>p95 gap 17 ms</sub> |
| unit-circle-labeling | ✗ 55 fps<br><sub>p95 gap 33 ms</sub> | unsupported at locate |

## Load

Text to first render. The budget, 100 ms, is for `homework`; the other loads are for reference.

| Fixture | JS | cells-prototype |
|---|---|---|
| discrete-sir | timeout at load | 1.5 s |
| dot-plot-4 | 2.0 s | 487 ms |
| dot-plot-drag-50 | 1.2 s | 573 ms |
| hardware-assignment-2 | 10 s | 1.7 s |
| homework | ✗ 1.8 s | ✗ 732 ms |
| lesson | 1.7 s | 658 ms |
| measures-of-spread | 6.4 s | 956 ms |
| sir | 9.4 s | 1.4 s |
| textbook | 31 s | 4.8 s |
| unit-circle-labeling | 2.9 s | 987 ms |
| venn | 2.2 s | 892 ms |

## Bundle

Everything a page fetches to render a document, brotli: 1 MB. Under it: raw.

| Set | Size |
|---|---|
| javascript (eager set) | ✗ 4.83 MB<br><sub>raw 24.65 MB</sub> |
| javascript (whole dist, no maps) | ✗ 13.96 MB<br><sub>raw 65.46 MB</sub> |
| rust (wasm only) | ✓ 0.62 MB<br><sub>raw 7.39 MB</sub> |
| rust (prototype viewer page) | ✗ 3.46 MB<br><sub>raw 21.30 MB</sub> |
| cells (prototype standalone) | ✗ 5.18 MB<br><sub>raw 23.02 MB</sub> |
| cells (prototype viewer page) | ✗ 3.09 MB<br><sub>raw 12.17 MB</sub> |

Memory per viewer (budget 20 MB) is measured by `packages/memory-benchmark`, not in a run.
