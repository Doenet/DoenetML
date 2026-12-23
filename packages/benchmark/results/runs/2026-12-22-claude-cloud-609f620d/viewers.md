# Viewers: 2026-12-22-claude-cloud-609f620d

Machine **claude-cloud** (Intel(R) Xeon(R) Processor @ 2.10GHz, 4 cores, 16087 MB, Linux 6.18.44-fc-v4990 x64, Node v22.24.0); commit `609f620d`; 2026-12-22.

Builds: JS: source, bundled by src/bundle-driver.mjs; cells-prototype: wasm-pack --release (npm run build -w packages/cells-core).

Notes: Run in a Claude Code cloud container (4 vCPUs of a shared Intel Xeon host), not a dedicated machine: other tenants' load can move a number by several percent. Three rounds of the browser layer, each fixture in each viewer in turn; a page's figure is the median of the rounds. The JS viewer is the standalone build as published (its Rust wasm the workspace's --dev build, as the publish workflow builds it); the cells core built with wasm-pack --release and binaryen 117's wasm-opt from npm, since GitHub's binaryen download is blocked here. Chromium is Playwright's headless shell 1243 (BENCH_CHROMIUM).

The cells core behind the prototype's renderers against the JS viewer, on the real documents in one run of the browser layer: criterion 6 of `packages/cells-core/docs/exit-criteria.md`, that the cells viewer is no slower to first render, to answer a keystroke or a drag, and keeps within its bundle budget.

Each measure is the median of the run's rounds; under 1× the cells viewer is faster. ⚠: the cells viewer is slower.

## Summary

The median over the documents of each kind's ratio, cells/JS, and how many of the measures the cells viewer is slower on: over every document, and over the comparable ones only (19 of 25): those where the cells viewer drew at least 90% of the JS viewer's elements and no error box the JS page lacks ("What each viewer drew" below).

| Kind | Median cells/JS | Slower on | Comparable: median | Slower on |
|---|---|---|---|---|
| first render | 0.46× | 0 of 25 | 0.70× | 0 of 19 |
| drag | 0.78× | 1 of 4 | 0.78× | 1 of 4 |
| action | 1.00× | 6 of 15 | 1.00× | 6 of 14 |
| key | 0.02× | 2 of 12 | 0.02× | 2 of 12 |
| Enter | 1.21× ⚠ | 10 of 12 | 1.21× ⚠ | 10 of 12 |

## By document

First render: from the render call to the later of the document's element on screen and the page's last change before a second of quiet. Drag: from a pointer move to the frame that showed the point where the core put it. Action: a step through the core, to its next frame. Key and Enter: a real keystroke into the input, to the frame after the page's last change, the core's answer included.

| Document | Measure | JS | cells | cells/JS | Rounds |
|---|---|---|---|---|---|
| dot-plot-4 | first render | 2.4 s | 546 ms | 0.23× (not comparable) | 3 |
| dot-plot-drag-50 | first render | 1.5 s | 1.2 s | 0.79× (not comparable) | 3 |
| hardware-assignment-2 | first render | 13 s | 2.7 s | 0.22× (not comparable) | 3 |
| homework | first render | 2.5 s | 1.8 s | 0.71× | 3 |
| homework | submitAnswer p3.ans | 16 ms | 16 ms | 1.01× ⚠ | 3 |
| homework | updateValue p3.mi | 16 ms | 16 ms | 1.01× ⚠ | 3 |
| homework | p12.ti key | 29 ms | 29 ms | 1.00× ⚠ | 3 |
| homework | p3.mi key | 526 ms | 11 ms | 0.02× | 3 |
| homework | p12.ti Enter | 28 ms | 27 ms | 0.95× | 3 |
| homework | p3.mi Enter | 24 ms | 30 ms | 1.21× ⚠ | 3 |
| lesson | first render | 2.9 s | 2.6 s | 0.87× | 3 |
| lesson | drag | 31 ms | 18 ms | 0.58× | 3 |
| lesson | mi1 key | 525 ms | 10 ms | 0.02× | 3 |
| lesson | mi1 Enter | 24 ms | 29 ms | 1.21× ⚠ | 3 |
| measures-of-spread | first render | 8.7 s | 1.2 s | 0.14× (not comparable) | 3 |
| sample-atom | first render | 1.5 s | 1.3 s | 0.83× | 3 |
| sample-boolean-tests | first render | 1.3 s | 1.1 s | 0.83× | 3 |
| sample-boolean-tests | updateValue userNumber | 17 ms | 16 ms | 1.00× | 3 |
| sample-boolean-tests | userNumber key | 526 ms | 7.5 ms | 0.01× | 3 |
| sample-boolean-tests | userNumber Enter | 38 ms | 47 ms | 1.24× ⚠ | 3 |
| sample-feedback | first render | 1.5 s | 1.1 s | 0.78× | 3 |
| sample-feedback | submitAnswer a1 | 17 ms | 17 ms | 1.00× | 3 |
| sample-feedback | updateValue mi1 | 17 ms | 17 ms | 1.00× | 3 |
| sample-feedback | mi1 key | 523 ms | 9.7 ms | 0.02× | 3 |
| sample-feedback | mi1 Enter | 25 ms | 30 ms | 1.21× ⚠ | 3 |
| sample-headed-text | first render | 1.1 s | 382 ms | 0.35× | 3 |
| sample-input-labels | first render | 1.1 s | 407 ms | 0.37× | 3 |
| sample-input-labels | updateValue mi1 | 17 ms | 17 ms | 1.00× | 3 |
| sample-input-labels | mi1 key | 524 ms | 9.1 ms | 0.02× | 3 |
| sample-input-labels | mi1 Enter | 26 ms | 29 ms | 1.11× ⚠ | 3 |
| sample-list-collects | first render | 1.4 s | 1.0 s | 0.73× | 3 |
| sample-list-collects | updateValue mi | 17 ms | 17 ms | 1.00× ⚠ | 3 |
| sample-list-collects | mi key | 26 ms | 7.4 ms | 0.29× | 3 |
| sample-list-collects | mi Enter | 45 ms | 67 ms | 1.49× ⚠ | 3 |
| sample-matches-pattern | first render | 1.6 s | 1.1 s | 0.70× | 3 |
| sample-matches-pattern | submitAnswer ans1 | 17 ms | 17 ms | 1.00× ⚠ | 3 |
| sample-matches-pattern | updateValue mi | 17 ms | 17 ms | 1.01× ⚠ | 3 |
| sample-matches-pattern | mi key | 526 ms | 8.0 ms | 0.02× | 3 |
| sample-matches-pattern | mi Enter | 24 ms | 30 ms | 1.27× ⚠ | 3 |
| sample-math-list | first render | 1.8 s | 1.4 s | 0.78× | 3 |
| sample-ode-initial | first render | 1.6 s | 1.6 s | 0.95× | 3 |
| sample-ode-initial | updateValue ic1 | 17 ms | 17 ms | 1.00× | 3 |
| sample-ode-initial | ic1 key | 523 ms | 8.2 ms | 0.02× | 3 |
| sample-ode-initial | ic1 Enter | 110 ms | 127 ms | 1.16× ⚠ | 3 |
| sample-point-styles | first render | 1.1 s | 410 ms | 0.36× | 3 |
| sample-point-styles | drag | 17 ms | 17 ms | 0.98× | 3 |
| sample-quadratic-inputs | first render | 1.7 s | 1.2 s | 0.70× | 3 |
| sample-quadratic-inputs | updateValue a | 17 ms | 17 ms | 1.00× | 3 |
| sample-quadratic-inputs | a key | 24 ms | 10 ms | 0.42× | 3 |
| sample-quadratic-inputs | a Enter | 43 ms | 67 ms | 1.55× ⚠ | 3 |
| sample-set-answers | first render | 1.4 s | 448 ms | 0.31× | 3 |
| sample-set-answers | submitAnswer a | 17 ms | 17 ms | 1.00× ⚠ | 3 |
| sample-style-palette | first render | 1.1 s | 425 ms | 0.37× | 3 |
| sample-styled-graph | first render | 1.2 s | 463 ms | 0.37× | 3 |
| sample-triangle-medians | first render | 1.3 s | 409 ms | 0.31× | 3 |
| sample-triangle-medians | drag | 2.6 ms | 17 ms | 6.59× ⚠ | 3 |
| sir | first render | 11 s | 2.2 s | 0.20× | 3 |
| sir | drag | 2.3 s | 74 ms | 0.03× | 3 |
| textbook | first render | 84 s | 38 s | 0.46× | 3 |
| textbook | submitAnswer set1.p3.ans | 79 ms | 9.8 ms | 0.12× | 3 |
| textbook | updateValue set1.p3.mi | 179 ms | 9.3 ms | 0.05× | 3 |
| textbook | set1.p12.ti key | 48 ms | 73 ms | 1.51× ⚠ | 3 |
| textbook | set1.p3.mi key | 85 ms | 5.0 ms | 0.06× | 3 |
| textbook | set1.p12.ti Enter | 26 ms | 32 ms | 1.23× ⚠ | 3 |
| textbook | set1.p3.mi Enter | 98 ms | 45 ms | 0.46× | 3 |
| unit-circle-labeling | first render | 4.0 s | 1.6 s | 0.41× (not comparable) | 3 |
| unit-circle-labeling | drag | 122 ms |  |  | 0 |
| venn | first render | 2.4 s | 1.3 s | 0.53× (not comparable) | 3 |
| venn | triggerActions flip_btn | 252 ms | 19 ms | 0.07× (not comparable) | 3 |

## What each viewer drew

Each viewer's settled page: its elements and its error boxes (a gap in the core, drawn in its element's place). Comparable: the cells viewer drew at least 90% of the JS viewer's elements and no error box the JS page lacks; a time compares only there.

| Document | JS elements | cells elements | JS error boxes | cells error boxes | Comparable |
|---|---|---|---|---|---|
| dot-plot-4 | 593 | 53 | 0 | 7 | no |
| dot-plot-drag-50 | 159 | 125 | 0 | 3 | no |
| hardware-assignment-2 | 4879 | 5212 | 34 | 223 | no |
| homework | 874 | 857 | 0 | 0 | yes |
| lesson | 1418 | 1368 | 0 | 0 | yes |
| measures-of-spread | 2560 | 1797 | 0 | 99 | no |
| sample-atom | 175 | 159 | 0 | 0 | yes |
| sample-boolean-tests | 35 | 33 | 0 | 0 | yes |
| sample-feedback | 83 | 82 | 0 | 0 | yes |
| sample-headed-text | 30 | 29 | 0 | 0 | yes |
| sample-input-labels | 48 | 47 | 0 | 0 | yes |
| sample-list-collects | 83 | 76 | 0 | 0 | yes |
| sample-matches-pattern | 60 | 57 | 0 | 0 | yes |
| sample-math-list | 350 | 338 | 0 | 0 | yes |
| sample-ode-initial | 327 | 328 | 0 | 0 | yes |
| sample-point-styles | 43 | 39 | 0 | 0 | yes |
| sample-quadratic-inputs | 164 | 157 | 0 | 0 | yes |
| sample-set-answers | 394 | 382 | 0 | 0 | yes |
| sample-style-palette | 95 | 88 | 0 | 0 | yes |
| sample-styled-graph | 95 | 88 | 0 | 0 | yes |
| sample-triangle-medians | 65 | 60 | 0 | 0 | yes |
| sir | 1095 | 1695 | 0 | 0 | yes |
| textbook | 43360 | 42559 | 0 | 0 | yes |
| unit-circle-labeling | 939 | 982 | 0 | 42 | no |
| venn | 296 | 366 | 0 | 30 | no |

## What did not finish

A viewer's first record of each document that did not finish; its other measures, if any, are above.

| Document | Viewer | Status | Why |
|---|---|---|---|
| discrete-sir | JS | timeout at load |  |
| discrete-sir | cells | timeout at load |  |
| dot-plot-drag-50 | JS | unsupported at locate | cannot locate Ps[1].P |
| dot-plot-drag-50 | cells | error at tick | mouse.move: Protocol error (Input.dispatchMouseEvent): Invalid parameters |
| unit-circle-labeling | cells | unsupported at locate | cannot locate P |

## Bundle

What each page fetches before a document renders (`src/bundle.mjs`), brotli at quality 11, and raw.

| Page | Brotli | Raw |
|---|---|---|
| javascript (eager set) | 4.83 MB | 24.66 MB |
| cells (prototype standalone) | 7.77 MB | 50.57 MB |
| cells (prototype viewer page) | 3.29 MB | 13.16 MB |
