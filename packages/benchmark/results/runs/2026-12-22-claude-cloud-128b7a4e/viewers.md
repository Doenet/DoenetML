# Viewers: 2026-12-22-claude-cloud-128b7a4e

Machine **claude-cloud** (Intel(R) Xeon(R) Processor @ 2.10GHz, 4 cores, 16087 MB, Linux 6.18.44-fc-v3140 x64, Node v22.24.0); commit `128b7a4e`; 2026-12-22.

Builds: JS: source, bundled by src/bundle-driver.mjs; cells-prototype: wasm-pack --release (npm run build -w packages/cells-core).

Notes: Run in a Claude Code cloud container (4 vCPUs of a shared Intel Xeon host), not a dedicated machine: other tenants' load can move a number by several percent. Three rounds of the browser layer, each fixture in each viewer in turn; a page's figure is the median of the rounds. The JS viewer is the standalone build as published (its Rust wasm the workspace's --dev build, as the publish workflow builds it); the cells core built with wasm-pack --release and binaryen 117's wasm-opt from npm, since GitHub's binaryen download is blocked here. Chromium is Playwright's headless shell 1243 (BENCH_CHROMIUM). The second round ran with uncommitted changes to files the browser layer does not load (.github/workflows/ci.yml, docs/TEST_INVENTORY.md, the benchmark's package.json, scripts/render.mjs, and the new src/viewers.mjs, scripts/viewer-check.mjs and scripts/render-viewers.mjs), so it was recorded under a -dirty id; its records are merged here in order. The third round was rerun at a clean tree after the container restarted during it.

The cells core behind the prototype's renderers against the JS viewer, on the real documents in one run of the browser layer: criterion 6 of `packages/cells-core/docs/exit-criteria.md`, that the cells viewer is no slower to first render, to answer a keystroke or a drag, and keeps within its bundle budget.

Each measure is the median of the run's rounds; under 1× the cells viewer is faster. ⚠: the cells viewer is slower.

## Summary

The median over the documents of each kind's ratio, cells/JS, and how many of the measures the cells viewer is slower on: over every document, and over the comparable ones only (0 of 0): those where the cells viewer drew at least 90% of the JS viewer's elements and no error box the JS page lacks ("What each viewer drew" below).

| Kind | Median cells/JS | Slower on | Comparable: median | Slower on |
|---|---|---|---|---|
| first render | 0.33× | 0 of 10 | 0.33× | 0 of 10 |
| drag | 0.37× | 0 of 2 | 0.37× | 0 of 2 |
| action | 0.69× | 0 of 5 | 0.69× | 0 of 5 |
| key | 0.20× | 1 of 5 | 0.20× | 1 of 5 |
| Enter | 1.11× ⚠ | 4 of 5 | 1.11× ⚠ | 4 of 5 |

## By document

First render: from the render call to the later of the document's element on screen and the page's last change before a second of quiet. Drag: from a pointer move to the frame that showed the point where the core put it. Action: a step through the core, to its next frame. Key and Enter: a real keystroke into the input, to the frame after the page's last change, the core's answer included.

| Document | Measure | JS | cells | cells/JS | Rounds |
|---|---|---|---|---|---|
| discrete-sir | first render |  | 2.1 s |  | 0 |
| discrete-sir | updateValue a |  | 66 ms |  | 0 |
| dot-plot-4 | first render | 2.1 s | 408 ms | 0.19× | 3 |
| dot-plot-drag-50 | first render | 1.3 s | 1.1 s | 0.83× | 3 |
| hardware-assignment-2 | first render | 11 s | 2.0 s | 0.19× | 3 |
| homework | first render | 2.1 s | 1.8 s | 0.89× | 3 |
| homework | submitAnswer p3.ans | 16 ms | 16 ms | 1.00× | 3 |
| homework | updateValue p3.mi | 16 ms | 16 ms | 1.00× | 3 |
| homework | p12.ti key | 29 ms | 27 ms | 0.94× | 3 |
| homework | p3.mi key | 525 ms | 6.3 ms | 0.01× | 3 |
| homework | p12.ti Enter | 27 ms | 29 ms | 1.07× ⚠ | 3 |
| homework | p3.mi Enter | 25 ms | 28 ms | 1.11× ⚠ | 3 |
| lesson | first render | 2.4 s | 1.9 s | 0.81× | 3 |
| lesson | drag | 24 ms | 17 ms | 0.72× | 3 |
| lesson | mi1 key | 523 ms | 9.7 ms | 0.02× | 3 |
| lesson | mi1 Enter | 23 ms | 29 ms | 1.23× ⚠ | 3 |
| measures-of-spread | first render | 6.7 s | 889 ms | 0.13× | 3 |
| sir | first render | 9.8 s | 1.9 s | 0.19× | 3 |
| sir | drag | 2.1 s | 67 ms | 0.03× | 3 |
| textbook | first render | 67 s | 34 s | 0.51× | 3 |
| textbook | submitAnswer set1.p3.ans | 65 ms | 45 ms | 0.69× | 3 |
| textbook | updateValue set1.p3.mi | 148 ms | 45 ms | 0.31× | 3 |
| textbook | set1.p12.ti key | 31 ms | 63 ms | 2.04× ⚠ | 3 |
| textbook | set1.p3.mi key | 66 ms | 13 ms | 0.20× | 3 |
| textbook | set1.p12.ti Enter | 33 ms | 56 ms | 1.66× ⚠ | 3 |
| textbook | set1.p3.mi Enter | 79 ms | 50 ms | 0.63× | 3 |
| unit-circle-labeling | first render | 3.6 s | 718 ms | 0.20× | 3 |
| venn | first render | 2.3 s | 1.1 s | 0.46× | 3 |
| venn | triggerActions flip_btn | 233 ms | 20 ms | 0.09× | 3 |

## What did not finish

A viewer's first record of each document that did not finish; its other measures, if any, are above.

| Document | Viewer | Status | Why |
|---|---|---|---|
| discrete-sir | JS | timeout at load |  |
| dot-plot-drag-50 | JS | unsupported at locate | cannot locate Ps[1].P |
| dot-plot-drag-50 | cells | error at tick | mouse.move: Protocol error (Input.dispatchMouseEvent): Invalid parameters |
| unit-circle-labeling | cells | unsupported at locate | cannot locate P |

## Bundle

What each page fetches before a document renders (`src/bundle.mjs`), brotli at quality 11, and raw.

| Page | Brotli | Raw |
|---|---|---|
| javascript (eager set) | 4.83 MB | 24.65 MB |
| cells (prototype viewer page) | 3.07 MB | 12.43 MB |
