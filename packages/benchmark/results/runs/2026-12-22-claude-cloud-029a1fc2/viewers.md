# Viewers: 2026-12-22-claude-cloud-029a1fc2

Machine **claude-cloud** (Intel(R) Xeon(R) Processor @ 2.10GHz, 4 cores, 16087 MB, Linux 6.18.44-fc-v4990 x64, Node v22.24.0); commit `029a1fc2`; 2026-12-22.

Builds: JS: source, bundled by src/bundle-driver.mjs; cells-prototype: wasm-pack --release (npm run build -w packages/cells-core).

Notes: Run in a Claude Code cloud container (4 vCPUs of a shared Intel Xeon host), not a dedicated machine: other tenants' load can move a number by several percent. Three rounds of the browser layer, each fixture in each viewer in turn; a page's figure is the median of the rounds. The JS viewer is the standalone build as published (its Rust wasm the workspace's --dev build, as the publish workflow builds it); the cells core built with wasm-pack --release and binaryen 117's wasm-opt from npm, since GitHub's binaryen download is blocked here. Chromium is Playwright's headless shell 1243 (BENCH_CHROMIUM).

The cells core behind the prototype's renderers against the JS viewer, on the real documents in one run of the browser layer: criterion 6 of `packages/cells-core/docs/exit-criteria.md`, that the cells viewer is no slower to first render, to answer a keystroke or a drag, and keeps within its bundle budget.

Each measure is the median of the run's rounds; under 1× the cells viewer is faster. ⚠: the cells viewer is slower.

## Summary

The median over the documents of each kind's ratio, cells/JS, and how many of the measures the cells viewer is slower on: over every document, and over the comparable ones only (20 of 25): those where the cells viewer drew at least 90% of the JS viewer's elements and no error box the JS page lacks ("What each viewer drew" below).

| Kind | Median cells/JS | Slower on | Comparable: median | Slower on |
|---|---|---|---|---|
| first render | 0.62× | 4 of 25 | 0.81× | 4 of 20 |
| drag | 0.07× | 0 of 5 | 0.07× | 0 of 4 |
| action | 1.00× ⚠ | 8 of 15 | 1.00× ⚠ | 8 of 14 |
| key | 0.05× | 0 of 12 | 0.05× | 0 of 12 |
| Enter | 1.16× ⚠ | 9 of 12 | 1.16× ⚠ | 9 of 12 |

## By document

First render: from the render call to the later of the document's element on screen and the page's last change before a second of quiet. Drag: from a pointer move to the frame that showed the point where the core put it. Action: a step through the core, to its next frame. Key and Enter: a real keystroke into the input, to the frame after the page's last change, the core's answer included.

| Document | Measure | JS | cells | cells/JS | Rounds |
|---|---|---|---|---|---|
| dot-plot-4 | first render | 2.1 s | 549 ms | 0.26× (not comparable) | 3 |
| dot-plot-drag-50 | first render | 1.3 s | 1.3 s | 0.96× (not comparable) | 3 |
| hardware-assignment-2 | first render | 11 s | 2.1 s | 0.18× | 3 |
| homework | first render | 2.1 s | 2.4 s | 1.12× ⚠ | 3 |
| homework | submitAnswer p3.ans | 16 ms | 16 ms | 1.00× ⚠ | 3 |
| homework | updateValue p3.mi | 16 ms | 16 ms | 1.00× ⚠ | 3 |
| homework | p12.ti key | 27 ms | 11 ms | 0.41× | 3 |
| homework | p3.mi key | 525 ms | 20 ms | 0.04× | 3 |
| homework | p12.ti Enter | 24 ms | 29 ms | 1.24× ⚠ | 3 |
| homework | p3.mi Enter | 23 ms | 30 ms | 1.31× ⚠ | 3 |
| lesson | first render | 2.7 s | 2.5 s | 0.94× | 3 |
| lesson | drag | 24 ms | 1.7 ms | 0.07× | 3 |
| lesson | mi1 key | 524 ms | 15 ms | 0.03× | 3 |
| lesson | mi1 Enter | 24 ms | 30 ms | 1.27× ⚠ | 3 |
| measures-of-spread | first render | 6.7 s | 1.4 s | 0.21× (not comparable) | 3 |
| sample-atom | first render | 1.2 s | 1.1 s | 0.94× | 3 |
| sample-boolean-tests | first render | 1.1 s | 1.4 s | 1.24× ⚠ | 3 |
| sample-boolean-tests | updateValue userNumber | 17 ms | 17 ms | 1.00× ⚠ | 3 |
| sample-boolean-tests | userNumber key | 528 ms | 27 ms | 0.05× | 3 |
| sample-boolean-tests | userNumber Enter | 27 ms | 43 ms | 1.56× ⚠ | 3 |
| sample-feedback | first render | 1.2 s | 1.2 s | 1.03× ⚠ | 3 |
| sample-feedback | submitAnswer a1 | 17 ms | 17 ms | 1.00× | 3 |
| sample-feedback | updateValue mi1 | 17 ms | 17 ms | 1.00× | 3 |
| sample-feedback | mi1 key | 526 ms | 28 ms | 0.05× | 3 |
| sample-feedback | mi1 Enter | 25 ms | 28 ms | 1.12× ⚠ | 3 |
| sample-headed-text | first render | 862 ms | 419 ms | 0.49× | 3 |
| sample-input-labels | first render | 894 ms | 803 ms | 0.90× | 3 |
| sample-input-labels | updateValue mi1 | 17 ms | 17 ms | 1.00× ⚠ | 3 |
| sample-input-labels | mi1 key | 528 ms | 28 ms | 0.05× | 3 |
| sample-input-labels | mi1 Enter | 26 ms | 31 ms | 1.20× ⚠ | 3 |
| sample-list-collects | first render | 1.2 s | 1.0 s | 0.88× | 3 |
| sample-list-collects | updateValue mi | 17 ms | 17 ms | 1.00× ⚠ | 3 |
| sample-list-collects | mi key | 28 ms | 8.7 ms | 0.31× | 3 |
| sample-list-collects | mi Enter | 47 ms | 50 ms | 1.07× ⚠ | 3 |
| sample-matches-pattern | first render | 1.5 s | 1.2 s | 0.80× | 3 |
| sample-matches-pattern | submitAnswer ans1 | 17 ms | 17 ms | 1.01× ⚠ | 3 |
| sample-matches-pattern | updateValue mi | 17 ms | 17 ms | 1.00× | 3 |
| sample-matches-pattern | mi key | 527 ms | 30 ms | 0.06× | 3 |
| sample-matches-pattern | mi Enter | 26 ms | 31 ms | 1.21× ⚠ | 3 |
| sample-math-list | first render | 1.7 s | 1.6 s | 0.95× | 3 |
| sample-ode-initial | first render | 1.4 s | 1.6 s | 1.10× ⚠ | 3 |
| sample-ode-initial | updateValue ic1 | 17 ms | 17 ms | 1.00× ⚠ | 3 |
| sample-ode-initial | ic1 key | 525 ms | 26 ms | 0.05× | 3 |
| sample-ode-initial | ic1 Enter | 94 ms | 100 ms | 1.06× ⚠ | 3 |
| sample-point-styles | first render | 895 ms | 402 ms | 0.45× | 3 |
| sample-point-styles | drag | 17 ms | 1.3 ms | 0.07× | 3 |
| sample-quadratic-inputs | first render | 1.5 s | 1.2 s | 0.82× | 3 |
| sample-quadratic-inputs | updateValue a | 17 ms | 17 ms | 1.00× | 3 |
| sample-quadratic-inputs | a key | 29 ms | 8.8 ms | 0.30× | 3 |
| sample-quadratic-inputs | a Enter | 46 ms | 44 ms | 0.96× | 3 |
| sample-set-answers | first render | 1.1 s | 531 ms | 0.46× | 3 |
| sample-set-answers | submitAnswer a | 17 ms | 17 ms | 1.00× ⚠ | 3 |
| sample-style-palette | first render | 1.1 s | 508 ms | 0.48× | 3 |
| sample-styled-graph | first render | 1.1 s | 426 ms | 0.38× | 3 |
| sample-triangle-medians | first render | 1.1 s | 428 ms | 0.38× | 3 |
| sample-triangle-medians | drag | 1.6 ms | 1.6 ms | 1.00× | 3 |
| sir | first render | 9.9 s | 2.0 s | 0.20× | 3 |
| sir | drag | 2.0 s | 24 ms | 0.01× | 3 |
| textbook | first render | 63 s | 27 s | 0.42× | 3 |
| textbook | submitAnswer set1.p3.ans | 64 ms | 8.3 ms | 0.13× | 3 |
| textbook | updateValue set1.p3.mi | 140 ms | 8.1 ms | 0.06× | 3 |
| textbook | set1.p12.ti key | 32 ms | 11 ms | 0.35× | 3 |
| textbook | set1.p3.mi key | 592 ms | 20 ms | 0.03× | 3 |
| textbook | set1.p12.ti Enter | 29 ms | 26 ms | 0.90× | 3 |
| textbook | set1.p3.mi Enter | 68 ms | 34 ms | 0.50× | 3 |
| unit-circle-labeling | first render | 3.5 s | 2.1 s | 0.59× (not comparable) | 3 |
| unit-circle-labeling | drag | 115 ms | 2.3 ms | 0.02× (not comparable) | 3 |
| venn | first render | 2.3 s | 1.4 s | 0.62× (not comparable) | 3 |
| venn | triggerActions flip_btn | 235 ms | 18 ms | 0.07× (not comparable) | 3 |

## What each viewer drew

Each viewer's settled page: its elements and its error boxes (a gap in the core, drawn in its element's place). Comparable: the cells viewer drew at least 90% of the JS viewer's elements and no error box the JS page lacks; a time compares only there.

| Document | JS elements | cells elements | JS error boxes | cells error boxes | Comparable |
|---|---|---|---|---|---|
| dot-plot-4 | 593 | 53 | 0 | 7 | no |
| dot-plot-drag-50 | 159 | 125 | 0 | 3 | no |
| hardware-assignment-2 | 4879 | 4525 | 34 | 32 | yes |
| homework | 874 | 857 | 0 | 0 | yes |
| lesson | 1418 | 1360 | 0 | 0 | yes |
| measures-of-spread | 2560 | 1887 | 0 | 58 | no |
| sample-atom | 175 | 159 | 0 | 0 | yes |
| sample-boolean-tests | 35 | 33 | 0 | 0 | yes |
| sample-feedback | 83 | 82 | 0 | 0 | yes |
| sample-headed-text | 30 | 29 | 0 | 0 | yes |
| sample-input-labels | 48 | 47 | 0 | 0 | yes |
| sample-list-collects | 83 | 76 | 0 | 0 | yes |
| sample-matches-pattern | 60 | 57 | 0 | 0 | yes |
| sample-math-list | 350 | 338 | 0 | 0 | yes |
| sample-ode-initial | 327 | 320 | 0 | 0 | yes |
| sample-point-styles | 43 | 39 | 0 | 0 | yes |
| sample-quadratic-inputs | 164 | 157 | 0 | 0 | yes |
| sample-set-answers | 394 | 382 | 0 | 0 | yes |
| sample-style-palette | 95 | 88 | 0 | 0 | yes |
| sample-styled-graph | 95 | 88 | 0 | 0 | yes |
| sample-triangle-medians | 65 | 60 | 0 | 0 | yes |
| sir | 1095 | 1681 | 0 | 0 | yes |
| textbook | 43360 | 42559 | 0 | 0 | yes |
| unit-circle-labeling | 939 | 861 | 0 | 2 | no |
| venn | 296 | 259 | 0 | 3 | no |

## What did not finish

A viewer's first record of each document that did not finish; its other measures, if any, are above.

| Document | Viewer | Status | Why |
|---|---|---|---|
| discrete-sir | JS | timeout at load |  |
| discrete-sir | cells | timeout at load |  |
| dot-plot-drag-50 | JS | unsupported at locate | cannot locate Ps[1].P |
| dot-plot-drag-50 | cells | unsupported at locate | cannot locate Ps[1].P |

## Bundle

What each page fetches before a document renders (`src/bundle.mjs`), brotli at quality 11, and raw.

| Page | Brotli | Raw |
|---|---|---|
| javascript (eager set) | 4.83 MB | 24.66 MB |
| cells (prototype standalone) | 7.82 MB | 50.75 MB |
| cells (prototype viewer page) | 3.34 MB | 13.33 MB |
