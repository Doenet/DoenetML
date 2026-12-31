# Budgets: 2026-12-11-claude-cloud-8b37910

Machine **claude-cloud** (Intel(R) Xeon(R) Processor @ 2.10GHz, 4 cores, 16087 MB, Linux 6.18.44-fc-v1523 x64, Node v22.23.5); commit `8b37910`; 2026-12-11.

Builds: JS: source, bundled by src/bundle-driver.mjs; Rust: wasm-pack --release, without logging features; cells: wasm-pack --release (npm run build -w packages/cells-core).

Notes: Run in a Claude Code cloud container (4 vCPUs of a shared Intel Xeon host, 16 GB), not a dedicated machine: other tenants' load can move a number by several percent. The Node layer was pinned to two of the four vCPUs (taskset) while native load measurements for packages/cells-core/docs/load-cost.md ran on the other two; each measurement is one process on one thread. The container's network policy blocks cdn.jsdelivr.net, so the JS core has no browser column (its standalone bundle fetches prefigure's pyodide wheels from there at build time), and the browser layer served MathJax 4 and its font from unpacked npm tarballs (BENCH_NPM_MIRROR), without the network's latency. Chromium is Playwright's headless shell 1243 (BENCH_CHROMIUM).

Each core in a real page with its own viewer, against the product budgets in [METHOD.md](../../../METHOD.md). These numbers include each viewer, which differ in maturity, so they are not a comparison between cores.

## Frame latency of a drag

Median time from a pointer move to the frame that shows the point moved: 16 ms per frame, 50 ms for a rebuild. Under it: p90 and how many of the moves got a frame. †: the Node layer did not check this core's values on the shape (it was skipped there, or did not finish), so the time is of work that was not checked.

| Fixture | Rust | cells-prototype |
|---|---|---|
| depth-1000 | ✗ 60 ms<br><sub>p90 110 ms · 28/61 frames</sub> | ✗ 38 ms †<br><sub>p90 47 ms · 46/61 frames</sub> |
| depth-10000 | error at load | ✗ 199 ms †<br><sub>p90 486 ms · 47/61 frames</sub> |
| breadth-1000 | ✗ 30 ms<br><sub>p90 53 ms · 46/61 frames</sub> | ✗ 37 ms †<br><sub>p90 48 ms · 46/61 frames</sub> |
| breadth-10000 | error at load | ✓ 8.71 ms †<br><sub>p90 512 ms · 46/61 frames</sub> |
| inversion-1000 | not comparable<br><sub>wrong values in the Node layer</sub> | ✗ 41 ms †<br><sub>p90 52 ms · 47/61 frames</sub> |
| symbolic-1000 | timeout at tick | ✓ 2.40 ms †<br><sub>p90 137 ms · 46/61 frames</sub> |
| rebuild-1000 | not comparable<br><sub>wrong values in the Node layer</sub> | ✗ 97 ms †<br><sub>p90 122 ms · 46/61 frames</sub> |
| rebuild-10000 | not comparable<br><sub>wrong values in the Node layer</sub> | timeout at tick |
| rebuild-100000 | not comparable<br><sub>wrong values in the Node layer</sub> | timeout at tick |
| crowd-1000 | ✗ 27 ms<br><sub>p90 35 ms · 47/61 frames</sub> | ✗ 23 ms †<br><sub>p90 34 ms · 46/61 frames</sub> |
| crowd-10000 | error at load | ✗ 179 ms †<br><sub>p90 228 ms · 47/61 frames</sub> |
| follow-1000 | ✗ 127 ms<br><sub>p90 249 ms · 47/61 frames</sub> | ✗ 107 ms †<br><sub>p90 131 ms · 47/61 frames</sub> |
| lesson | error at load | ✗ 18 ms<br><sub>p90 22 ms · 60/61 frames</sub> |
| sir | ✗ 17 ms<br><sub>p90 19 ms · 52/61 frames</sub> | ✗ 34 ms<br><sub>p90 155 ms · 4/61 frames</sub> |

## Frame rate during a drag

Animation frames the page drew per second, from the first pointer move of the drag to the last: 55 fps, whatever the points did. A page busy with a tick draws no frame. Under it: the p95 gap between frames.

| Fixture | Rust | cells-prototype |
|---|---|---|
| depth-1000 | ✓ 59 fps<br><sub>p95 gap 17 ms</sub> | ✓ 59 fps †<br><sub>p95 gap 17 ms</sub> |
| depth-10000 | error at load | ✗ 13 fps †<br><sub>p95 gap 233 ms</sub> |
| depth-100000 | error at load | timeout at tick |
| breadth-1000 | ✓ 59 fps<br><sub>p95 gap 17 ms</sub> | ✓ 58 fps †<br><sub>p95 gap 17 ms</sub> |
| breadth-10000 | error at load | ✗ 14 fps †<br><sub>p95 gap 250 ms</sub> |
| breadth-100000 | error at load | timeout at tick |
| inversion-1000 | not comparable<br><sub>wrong values in the Node layer</sub> | ✓ 59 fps †<br><sub>p95 gap 17 ms</sub> |
| inversion-10000 | error at load | timeout at tick |
| inversion-100000 | error at load | timeout at tick |
| symbolic-1000 | timeout at tick | ✗ 32 fps †<br><sub>p95 gap 67 ms</sub> |
| symbolic-10000 | error at load | timeout at tick |
| symbolic-100000 | error at load | timeout at tick |
| rebuild-1000 | not comparable<br><sub>wrong values in the Node layer</sub> | ✗ 24 fps †<br><sub>p95 gap 67 ms</sub> |
| rebuild-10000 | not comparable<br><sub>wrong values in the Node layer</sub> | timeout at tick |
| rebuild-100000 | not comparable<br><sub>wrong values in the Node layer</sub> | timeout at tick |
| crowd-1000 | ✓ 59 fps<br><sub>p95 gap 17 ms</sub> | ✓ 60 fps †<br><sub>p95 gap 17 ms</sub> |
| crowd-10000 | error at load | ✗ 16 fps †<br><sub>p95 gap 167 ms</sub> |
| crowd-100000 | error at load | error at load |
| follow-1000 | ✗ 27 fps<br><sub>p95 gap 117 ms</sub> | ✗ 34 fps †<br><sub>p95 gap 83 ms</sub> |
| follow-10000 | error at load | timeout at tick |
| follow-100000 | error at load | error at load |
| lesson | error at load | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> |
| sir | ✓ 60 fps<br><sub>p95 gap 17 ms</sub> | ✓ 59 fps<br><sub>p95 gap 17 ms</sub> |

## What a drag moves

For a shape whose drag moves other points (`follow`): the median time from a pointer move to the frame that shows the last of them moved, 16 ms. Under it: p90 and how many times a second it moved.

| Fixture | Rust | cells-prototype |
|---|---|---|
| follow-1000 | ✗ 127 ms<br><sub>p90 249 ms · 6.3/s</sub> | ✗ 107 ms †<br><sub>p90 131 ms · 6.7/s</sub> |
| follow-10000 | error at load | timeout at tick |
| follow-100000 | error at load | error at load |

## Load

Text to first render. The budget, 100 ms, is for `homework`; the other loads are for reference.

| Fixture | Rust | cells-prototype |
|---|---|---|
| depth-1000 | 1.6 s | 716 ms |
| depth-10000 | error at load | 2.0 s |
| depth-100000 | error at load | 15 s |
| breadth-1000 | 1.4 s | 814 ms |
| breadth-10000 | error at load | 2.1 s |
| breadth-100000 | error at load | 15 s |
| inversion-1000 | 1.5 s | 843 ms |
| inversion-10000 | error at load | 2.5 s |
| inversion-100000 | error at load | 16 s |
| symbolic-1000 | 22 s | 1.3 s |
| symbolic-10000 | error at load | 4.2 s |
| symbolic-100000 | error at load | 35 s |
| rebuild-1000 | 931 ms | 667 ms |
| rebuild-10000 | 778 ms | 2.8 s |
| rebuild-100000 | 832 ms | 2.9 s |
| crowd-1000 | 1.6 s | 1.1 s |
| crowd-10000 | error at load | 7.0 s |
| crowd-100000 | error at load | error at load |
| follow-1000 | 2.7 s | 1.3 s |
| follow-10000 | error at load | 8.0 s |
| follow-100000 | error at load | error at load |
| homework | error at load | ✗ 818 ms |
| lesson | error at load | 628 ms |
| sir | 969 ms | 1.3 s |
| venn | 999 ms | 847 ms |

## State storage

The `homework` session's saved state after its script, raw: 2 KB. Under it: gzipped.

| Core | State |
|---|---|
| JS | ✓ 0.7 KB<br><sub>gzip 0.4 KB</sub> |
| cells | ✓ 0.4 KB<br><sub>gzip 0.2 KB</sub> |

## Bundle

Everything a page fetches to render a document, brotli: 1 MB. Under it: raw.

| Set | Size |
|---|---|
| rust (prototype viewer page) | ✗ 4.27 MB<br><sub>raw 21.39 MB</sub> |
| cells (prototype viewer page) | ✗ 3.78 MB<br><sub>raw 16.81 MB</sub> |

Memory per viewer (budget 20 MB) is measured by `packages/memory-benchmark`, not in a run.
