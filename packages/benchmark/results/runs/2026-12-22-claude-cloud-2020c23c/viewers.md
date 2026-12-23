# Viewers: 2026-12-22-claude-cloud-2020c23c

Machine **claude-cloud** (Intel(R) Xeon(R) Processor @ 2.10GHz, 4 cores, 16087 MB, Linux 6.18.44-fc-v4990 x64, Node v22.24.0); commit `2020c23c`; 2026-12-22.

Builds: JS: source, bundled by src/bundle-driver.mjs; cells-prototype: wasm-pack --release (npm run build -w packages/cells-core).

The cells core behind the prototype's renderers against the JS viewer, on the real documents in one run of the browser layer: criterion 6 of `packages/cells-core/docs/exit-criteria.md`, that the cells viewer is no slower to first render, to answer a keystroke or a drag, and keeps within its bundle budget.

Each measure is the median of the run's rounds; under 1× the cells viewer is faster. ⚠: the cells viewer is slower.

## Summary

The median over the documents of each kind's ratio, cells/JS, and how many of the measures the cells viewer is slower on: over every document, and over the comparable ones only (2 of 11): those where the cells viewer drew at least 90% of the JS viewer's elements and no error box the JS page lacks ("What each viewer drew" below).

| Kind | Median cells/JS | Slower on | Comparable: median | Slower on |
|---|---|---|---|---|
| first render | 0.43× | 0 of 10 | 0.54× | 0 of 2 |
| drag | 0.39× | 0 of 2 | 0.39× | 0 of 2 |
| action | 0.25× | 1 of 5 |  |  |
| key | 0.02× | 2 of 5 | 0.01× | 0 of 1 |
| Enter | 1.12× ⚠ | 3 of 5 | 1.12× ⚠ | 1 of 1 |

## By document

First render: from the render call to the later of the document's element on screen and the page's last change before a second of quiet. Drag: from a pointer move to the frame that showed the point where the core put it. Action: a step through the core, to its next frame. Key and Enter: a real keystroke into the input, to the frame after the page's last change, the core's answer included.

| Document | Measure | JS | cells | cells/JS | Rounds |
|---|---|---|---|---|---|
| discrete-sir | first render |  | 2.3 s |  | 0 |
| discrete-sir | updateValue a |  | 98 ms |  | 0 |
| discrete-sir | a key |  | 5.5 ms |  | 0 |
| discrete-sir | a Enter |  | 179 ms |  | 0 |
| dot-plot-4 | first render | 2.1 s | 391 ms | 0.19× (not comparable) | 3 |
| dot-plot-drag-50 | first render | 1.3 s | 928 ms | 0.69× (not comparable) | 3 |
| hardware-assignment-2 | first render | 11 s | 2.3 s | 0.21× (not comparable) | 3 |
| homework | first render | 2.2 s | 1.9 s | 0.87× (not comparable) | 3 |
| homework | submitAnswer p3.ans | 16 ms | 16 ms | 1.00× ⚠ (not comparable) | 3 |
| homework | updateValue p3.mi | 16 ms | 16 ms | 1.00× (not comparable) | 3 |
| homework | p12.ti key | 31 ms | 31 ms | 1.00× ⚠ (not comparable) | 3 |
| homework | p3.mi key | 523 ms | 9.8 ms | 0.02× (not comparable) | 3 |
| homework | p12.ti Enter | 30 ms | 19 ms | 0.64× (not comparable) | 3 |
| homework | p3.mi Enter | 24 ms | 29 ms | 1.19× ⚠ (not comparable) | 3 |
| lesson | first render | 2.5 s | 2.1 s | 0.86× | 3 |
| lesson | drag | 24 ms | 18 ms | 0.74× | 3 |
| lesson | mi1 key | 524 ms | 6.9 ms | 0.01× | 3 |
| lesson | mi1 Enter | 24 ms | 27 ms | 1.12× ⚠ | 3 |
| measures-of-spread | first render | 6.7 s | 1.0 s | 0.15× (not comparable) | 3 |
| sir | first render | 9.8 s | 2.0 s | 0.21× | 3 |
| sir | drag | 2.1 s | 78 ms | 0.04× | 3 |
| textbook | first render | 63 s | 31 s | 0.49× (not comparable) | 3 |
| textbook | submitAnswer set1.p3.ans | 65 ms | 16 ms | 0.25× (not comparable) | 3 |
| textbook | updateValue set1.p3.mi | 140 ms | 14 ms | 0.10× (not comparable) | 3 |
| textbook | set1.p12.ti key | 49 ms | 56 ms | 1.15× ⚠ (not comparable) | 3 |
| textbook | set1.p3.mi key | 591 ms | 11 ms | 0.02× (not comparable) | 3 |
| textbook | set1.p12.ti Enter | 24 ms | 31 ms | 1.32× ⚠ (not comparable) | 3 |
| textbook | set1.p3.mi Enter | 80 ms | 33 ms | 0.41× (not comparable) | 3 |
| unit-circle-labeling | first render | 3.6 s | 1.4 s | 0.39× (not comparable) | 3 |
| unit-circle-labeling | drag | 115 ms |  |  | 0 |
| venn | first render | 2.3 s | 1.1 s | 0.47× (not comparable) | 3 |
| venn | triggerActions flip_btn | 237 ms | 21 ms | 0.09× (not comparable) | 3 |

## What each viewer drew

Each viewer's settled page: its elements and its error boxes (a gap in the core, drawn in its element's place). Comparable: the cells viewer drew at least 90% of the JS viewer's elements and no error box the JS page lacks; a time compares only there.

| Document | JS elements | cells elements | JS error boxes | cells error boxes | Comparable |
|---|---|---|---|---|---|
| discrete-sir |  | 4761 |  | 3 |  |
| dot-plot-4 | 981 | 39 | 0 | 7 | no |
| dot-plot-drag-50 | 256 | 136 | 0 | 3 | no |
| hardware-assignment-2 | 4879 | 4756 | 0 | 223 | no |
| homework | 971 | 868 | 0 | 1 | no |
| lesson | 1515 | 1382 | 0 | 0 | yes |
| measures-of-spread | 3819 | 1544 | 0 | 99 | no |
| sir | 1189 | 4750 | 0 | 0 | yes |
| textbook | 48210 | 43011 | 0 | 50 | no |
| unit-circle-labeling | 1225 | 911 | 0 | 42 | no |
| venn | 392 | 300 | 0 | 30 | no |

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
| cells (prototype standalone) | 5.18 MB | 23.02 MB |
| cells (prototype viewer page) | 3.09 MB | 12.17 MB |
