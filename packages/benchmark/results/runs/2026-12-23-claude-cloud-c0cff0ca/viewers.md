# Viewers: 2026-12-23-claude-cloud-c0cff0ca

Machine **claude-cloud** (Intel(R) Xeon(R) Processor @ 2.10GHz, 4 cores, 16087 MB, Linux 6.18.44-fc-v5705 x64, Node v22.24.0); commit `c0cff0ca`; 2026-12-23.

Builds: JS: source, bundled by src/bundle-driver.mjs; cells-prototype: wasm-pack --release (npm run build -w packages/cells-core).

Notes: Run in a Claude Code cloud container (4 vCPUs of a shared Intel Xeon host), not a dedicated machine: other tenants' load can move a number by several percent. Three rounds of the browser layer, each fixture in each viewer in turn; a page's figure is the median of the rounds. The JS viewer is the standalone build as published (its Rust wasm the workspace's --dev build, as the publish workflow builds it); the cells core built with wasm-pack --release and binaryen 117's wasm-opt from npm, since GitHub's binaryen download is blocked here. Chromium is Playwright's headless shell 1243 (BENCH_CHROMIUM). MathJax 4.1.3 and its font are served from a local mirror of their npm tarballs (BENCH_NPM_MIRROR), not jsDelivr, so a first render does not wait on the network.

The cells core behind the prototype's renderers against the JS viewer, on the real documents in one run of the browser layer: criterion 6 of `packages/cells-core/docs/exit-criteria.md`, that the cells viewer is no slower to first render, to answer a keystroke or a drag, and keeps within its bundle budget.

Each measure is the median of the run's rounds; under 1× the cells viewer is faster. ⚠: the cells viewer is slower.

## Summary

The median over the documents of each kind's ratio, cells/JS, and how many of the measures the cells viewer is slower on: over every document, and over the comparable ones only (22 of 26): those where the cells viewer drew at least 90% of the JS viewer's elements and no error box the JS page lacks ("What each viewer drew" below).

| Kind | Median cells/JS | Slower on | Comparable: median | Slower on |
|---|---|---|---|---|
| first render | 0.45× | 0 of 26 | 0.47× | 0 of 22 |
| drag | 0.06× | 1 of 5 | 0.06× | 1 of 5 |
| action | 1.00× | 7 of 15 | 1.00× ⚠ | 7 of 14 |
| key | 0.05× | 0 of 12 | 0.05× | 0 of 12 |
| Enter | 0.98× | 5 of 12 | 0.98× | 5 of 12 |

## By document

First render: from the render call to the later of the document's element on screen and the page's last change before a second of quiet. Drag: from a pointer move to the frame that showed the point where the core put it. Action: a step through the core, to its next frame. Key and Enter: a real keystroke into the input, to the frame after the page's last change, the core's answer included.

| Document | Measure | JS | cells | cells/JS | Rounds |
|---|---|---|---|---|---|
| discrete-sir | first render | 8.7 s | 1.5 s | 0.17× | 3 |
| discrete-sir | updateValue a |  | 34 ms |  | 0 |
| discrete-sir | a key |  | 9.2 ms |  | 0 |
| discrete-sir | a Enter |  | 120 ms |  | 0 |
| dot-plot-4 | first render | 3.8 s | 639 ms | 0.17× (not comparable) | 3 |
| dot-plot-drag-50 | first render | 1.7 s | 731 ms | 0.44× (not comparable) | 3 |
| hardware-assignment-2 | first render | 9.1 s | 1.7 s | 0.19× | 3 |
| homework | first render | 1.8 s | 1.1 s | 0.63× | 3 |
| homework | submitAnswer p3.ans | 16 ms | 16 ms | 1.00× ⚠ | 3 |
| homework | updateValue p3.mi | 16 ms | 16 ms | 1.00× | 3 |
| homework | p12.ti key | 26 ms | 9.3 ms | 0.36× | 3 |
| homework | p3.mi key | 528 ms | 19 ms | 0.04× | 3 |
| homework | p12.ti Enter | 26 ms | 27 ms | 1.06× ⚠ | 3 |
| homework | p3.mi Enter | 28 ms | 30 ms | 1.08× ⚠ | 3 |
| lesson | first render | 2.0 s | 1.3 s | 0.64× | 3 |
| lesson | drag | 20 ms | 1.3 ms | 0.06× | 3 |
| lesson | mi1 key | 529 ms | 16 ms | 0.03× | 3 |
| lesson | mi1 Enter | 30 ms | 24 ms | 0.80× | 3 |
| measures-of-spread | first render | 8.2 s | 1.6 s | 0.19× (not comparable) | 3 |
| sample-atom | first render | 1.0 s | 571 ms | 0.57× | 3 |
| sample-boolean-tests | first render | 857 ms | 411 ms | 0.48× | 3 |
| sample-boolean-tests | updateValue userNumber | 17 ms | 17 ms | 1.00× | 3 |
| sample-boolean-tests | userNumber key | 528 ms | 29 ms | 0.05× | 3 |
| sample-boolean-tests | userNumber Enter | 29 ms | 29 ms | 1.00× | 3 |
| sample-feedback | first render | 1.0 s | 461 ms | 0.46× | 3 |
| sample-feedback | submitAnswer a1 | 17 ms | 17 ms | 1.00× ⚠ | 3 |
| sample-feedback | updateValue mi1 | 17 ms | 17 ms | 1.00× | 3 |
| sample-feedback | mi1 key | 528 ms | 29 ms | 0.06× | 3 |
| sample-feedback | mi1 Enter | 29 ms | 30 ms | 1.02× ⚠ | 3 |
| sample-headed-text | first render | 791 ms | 307 ms | 0.39× | 3 |
| sample-input-labels | first render | 788 ms | 330 ms | 0.42× | 3 |
| sample-input-labels | updateValue mi1 | 17 ms | 17 ms | 1.00× ⚠ | 3 |
| sample-input-labels | mi1 key | 530 ms | 24 ms | 0.05× | 3 |
| sample-input-labels | mi1 Enter | 30 ms | 30 ms | 1.00× ⚠ | 3 |
| sample-list-collects | first render | 932 ms | 460 ms | 0.49× | 3 |
| sample-list-collects | updateValue mi | 17 ms | 17 ms | 1.00× ⚠ | 3 |
| sample-list-collects | mi key | 29 ms | 8.9 ms | 0.31× | 3 |
| sample-list-collects | mi Enter | 43 ms | 32 ms | 0.73× | 3 |
| sample-matches-pattern | first render | 883 ms | 447 ms | 0.51× | 3 |
| sample-matches-pattern | submitAnswer ans1 | 17 ms | 17 ms | 1.00× ⚠ | 3 |
| sample-matches-pattern | updateValue mi | 17 ms | 17 ms | 1.00× ⚠ | 3 |
| sample-matches-pattern | mi key | 529 ms | 28 ms | 0.05× | 3 |
| sample-matches-pattern | mi Enter | 30 ms | 29 ms | 0.97× | 3 |
| sample-math-list | first render | 1.1 s | 738 ms | 0.65× | 3 |
| sample-ode-initial | first render | 1.2 s | 641 ms | 0.55× | 3 |
| sample-ode-initial | updateValue ic1 | 17 ms | 17 ms | 1.00× | 3 |
| sample-ode-initial | ic1 key | 528 ms | 29 ms | 0.05× | 3 |
| sample-ode-initial | ic1 Enter | 96 ms | 92 ms | 0.96× | 3 |
| sample-point-styles | first render | 825 ms | 354 ms | 0.43× | 3 |
| sample-point-styles | drag | 17 ms | 1.1 ms | 0.06× | 3 |
| sample-quadratic-inputs | first render | 1.0 s | 509 ms | 0.50× | 3 |
| sample-quadratic-inputs | updateValue a | 17 ms | 17 ms | 1.00× | 3 |
| sample-quadratic-inputs | a key | 29 ms | 9.7 ms | 0.34× | 3 |
| sample-quadratic-inputs | a Enter | 47 ms | 45 ms | 0.96× | 3 |
| sample-set-answers | first render | 990 ms | 514 ms | 0.52× | 3 |
| sample-set-answers | submitAnswer a | 17 ms | 17 ms | 1.00× ⚠ | 3 |
| sample-style-palette | first render | 937 ms | 393 ms | 0.42× | 3 |
| sample-styled-graph | first render | 940 ms | 365 ms | 0.39× | 3 |
| sample-triangle-medians | first render | 1.0 s | 384 ms | 0.38× | 3 |
| sample-triangle-medians | drag | 1.4 ms | 1.5 ms | 1.03× ⚠ | 3 |
| sir | first render | 8.5 s | 1.6 s | 0.18× | 3 |
| sir | drag | 1.9 s | 21 ms | 0.01× | 3 |
| textbook | first render | 58 s | 25 s | 0.43× | 3 |
| textbook | submitAnswer set1.p3.ans | 59 ms | 8.4 ms | 0.14× | 3 |
| textbook | updateValue set1.p3.mi | 73 ms | 8.1 ms | 0.11× | 3 |
| textbook | set1.p12.ti key | 30 ms | 11 ms | 0.35× | 3 |
| textbook | set1.p3.mi key | 584 ms | 23 ms | 0.04× | 3 |
| textbook | set1.p12.ti Enter | 26 ms | 27 ms | 1.01× ⚠ | 3 |
| textbook | set1.p3.mi Enter | 72 ms | 34 ms | 0.48× | 3 |
| unit-circle-labeling | first render | 2.5 s | 1.2 s | 0.50× | 3 |
| unit-circle-labeling | drag | 82 ms | 2.0 ms | 0.02× | 3 |
| venn | first render | 2.0 s | 906 ms | 0.46× (not comparable) | 3 |
| venn | triggerActions flip_btn | 197 ms | 17 ms | 0.08× (not comparable) | 3 |

## What each viewer drew

Each viewer's settled page: its elements and its error boxes (a gap in the core, drawn in its element's place). Comparable: the cells viewer drew at least 90% of the JS viewer's elements and no error box the JS page lacks; a time compares only there.

| Document | JS elements | cells elements | JS error boxes | cells error boxes | Comparable |
|---|---|---|---|---|---|
| discrete-sir | 1095 | 1681 | 0 | 0 | yes |
| dot-plot-4 | 593 | 205 | 0 | 3 | no |
| dot-plot-drag-50 | 164 | 120 | 0 | 2 | no |
| hardware-assignment-2 | 4879 | 4511 | 34 | 30 | yes |
| homework | 874 | 857 | 0 | 0 | yes |
| lesson | 1418 | 1360 | 0 | 0 | yes |
| measures-of-spread | 2563 | 2211 | 0 | 34 | no |
| sample-atom | 175 | 159 | 0 | 0 | yes |
| sample-boolean-tests | 35 | 33 | 0 | 0 | yes |
| sample-feedback | 83 | 82 | 0 | 0 | yes |
| sample-headed-text | 30 | 29 | 0 | 0 | yes |
| sample-input-labels | 48 | 47 | 0 | 0 | yes |
| sample-list-collects | 83 | 77 | 0 | 0 | yes |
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
| unit-circle-labeling | 939 | 851 | 0 | 0 | yes |
| venn | 296 | 254 | 0 | 2 | no |

## What did not finish

A viewer's first record of each document that did not finish; its other measures, if any, are above.

| Document | Viewer | Status | Why |
|---|---|---|---|
| discrete-sir | JS | timeout at tick |  |
| dot-plot-drag-50 | JS | unsupported at locate | cannot locate Ps[1].P |
| dot-plot-drag-50 | cells | unsupported at locate | cannot locate Ps[1].P |

## Bundle

What each page fetches before a document renders (`src/bundle.mjs`), brotli at quality 11, and raw.

| Page | Brotli | Raw |
|---|---|---|
| javascript (eager set) | 4.83 MB | 24.66 MB |
| cells (prototype standalone) | 4.18 MB | 17.22 MB |
| cells (prototype viewer page) | 3.49 MB | 13.94 MB |
