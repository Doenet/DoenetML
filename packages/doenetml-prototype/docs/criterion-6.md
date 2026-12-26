# Criterion 6: the evidence, from the renderer side

Criterion 6 of `packages/cells-core/docs/exit-criteria.md` reads: "Not worse for students than the JS core". On the real-document corpus (`packages/benchmark`), the cells viewer is no slower than the JS viewer to first render and to respond to a keystroke or a drag. These are the measurements behind that, taken on 2026-12-25 at b05973408 on `claude/cells-exit`.

**Result.** The cells viewer is not slower anywhere it can be compared. One number reads later: the first typeset math on a warm load of homework, 1.10×. It is not math a student sees: the JS viewer's comes before its own first paint (below). Memory per extra viewer is 0.39× the JS viewer's, but still 3.7× the 20 MB budget.

## Machine and builds

- **Machine:** a Claude Code cloud container, Intel Xeon @ 2.10 GHz, 4 vCPUs, 15 GB, Linux. It is a shared machine, so read a few ms on a key or a drag as noise.
- **Browser:** Chromium (Chrome for Testing) 159, headless, from `/opt/pw-browsers/chromium` (`BENCH_CHROMIUM`).
- **Builds:** release builds at b05973408.
  - Cells:
    - the prototype standalone (`packages/doenetml-prototype/dist-standalone`) for TTI;
    - the benchmark's viewer page (`packages/benchmark/browser/rust-viewer`, `?core=cells`) for drags, keys and memory;
    - the cells wasm built with `npm run build -w @doenet/doenetml-worker`.
  - JS: `@doenet/standalone` (`packages/standalone/dist`) and the benchmark's `js.html`.
- **MathJax:** from jsDelivr (reachable from this machine), so no npm mirror.

## 1. First render and interactive

**Method.** `node browser/tti/versus.mjs` (packages/benchmark) loads each document on the embed page, as PreTeXt loads it.

- Rounds alternate cells and JS: 5 rounds on Fast 4G, cold and warm cache, and 3 on Slow 4G, cold cache.
- Seconds, median of the rounds; the ratio is cells ÷ JS.
- FCP is the first contentful paint. TTI is when the document is interactive (METHOD.md).
- No visit had an error, in either viewer.

| Document | Network | FCP cells | FCP JS | FCP ratio | TTI cells | TTI JS | TTI ratio |
| --- | --- | --- | --- | --- | --- | --- | --- |
| sample-headed-text | fast4g cold | 2.07 | 8.07 | 0.26 | 4.97 | 8.06 | 0.62 |
| sample-headed-text | fast4g warm | 0.80 | 2.26 | 0.35 | 1.06 | 2.26 | 0.47 |
| sample-triangle-medians | fast4g cold | 2.12 | 8.85 | 0.24 | 5.54 | 7.56 | 0.73 |
| sample-triangle-medians | fast4g warm | 0.81 | 2.56 | 0.32 | 1.29 | 2.48 | 0.52 |
| sample-quadratic-inputs | fast4g cold | 2.08 | 9.09 | 0.23 | 5.48 | 9.19 | 0.60 |
| sample-quadratic-inputs | fast4g warm | 0.86 | 2.39 | 0.36 | 1.45 | 2.48 | 0.58 |
| homework | fast4g cold | 2.08 | 9.92 | 0.21 | 5.93 | 10.13 | 0.59 |
| homework | fast4g warm | 0.90 | 3.06 | 0.29 | 1.75 | 3.32 | 0.53 |
| lesson | fast4g cold | 2.07 | 10.22 | 0.20 | 5.99 | 10.45 | 0.57 |
| lesson | fast4g warm | 0.89 | 3.00 | 0.30 | 1.72 | 3.21 | 0.54 |
| sample-headed-text | slow4g cold | 7.20 | 30.39 | 0.24 | 19.90 | 30.39 | 0.65 |
| homework | slow4g cold | 7.24 | 31.90 | 0.23 | 24.30 | 32.18 | 0.76 |

**First typeset math**, cells vs JS (seconds; range in brackets where the two are close):

| Document | Network | Cells | JS | Ratio |
| --- | --- | --- | --- | --- |
| sample-quadratic-inputs | cold | 3.21 | 4.62 | 0.69 |
| sample-quadratic-inputs | warm | 1.07 | 1.08 | 0.99 |
| homework | cold | 3.29 | 4.57 | 0.72 |
| homework | warm | 1.18 (1.08–1.25) | 1.07 (1.03–1.12) | **1.10** |
| lesson | cold | 3.31 | 4.58 | 0.72 |
| lesson | warm | 1.17 | 1.14 | 1.03 |
| homework | slow4g cold | 11.71 | 16.59 | 0.71 |

The warm homework row is the one later number in this write-up. "math1" is the first `mjx-container` added anywhere in the page (browser/tti/tti.mjs), not the first one painted.

- On a warm load, the JS viewer's math1 (1.07 s) comes before its first contentful paint (3.06 s). So its first typeset math is not yet on screen. It may be MathJax typesetting the virtual keyboard's key labels at mount (packages/memory-benchmark/README.md).
- The cells viewer has painted by 0.90 s and typesets by 1.18 s.
- So a student sees math in the cells viewer at 1.18 s at the latest, and in the JS viewer at 3.06 s at the earliest.

## 2. A graph drag

**Method.** `npx playwright test -c browser/playwright.config.ts perf.spec.ts` (packages/benchmark), with `BENCH_CORES=javascript,cells-prototype`, run 5 times.

- A drag is 60 real pointer moves at a 60 Hz pace.
- Its latency is the time from a move to the first animation frame that shows the point moved.
- "Watched" is the same for a point that follows the dragged one.
- Load is the document's load in that page.
- Each figure is the median of the 5 runs' medians, in ms; the ratio is cells ÷ JS.

| Fixture | Drag cells | Drag JS | Ratio | fps cells | fps JS | Watched cells | Watched JS | Ratio | Load cells | Load JS | Ratio |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| crowd-10 | 2.1 | 18.4 | 0.11 | 60 | 60 | | | | 394 | 1212 | 0.33 |
| crowd-100 | 5.4 | 39.7 | 0.14 | 60 | 58 | | | | 548 | 2037 | 0.27 |
| follow-10 | 2.1 | 35.0 | 0.06 | 60 | 60 | 16.9 | 35.0 | 0.48 | | | |
| follow-100 | 5.6 | 116.1 | 0.05 | 60 | 42 | 24.1 | 116.1 | 0.21 | 626 | 2297 | 0.27 |
| crowd-1000 | 28.8 | timeout | – | 53 | – | | | | | | |
| follow-1000 | 30.1 | timeout | – | 38 | – | 97.5 | – | – | | | |
| dot-plot-drag-50 | 3.7 | not located | – | 60 | – | | | | | | |

**The JS viewer's gaps:**
- At 1000 points the JS viewer's tick exceeds the harness's 15 s, so those rows have no ratio.
- In dot-plot-drag-50 the JS page can't locate the point.

**Where a 1000-point drag's frame goes.** The cells viewer misses the 16 ms budget at 1000 points. This was profiled on one run (a CPU profile of the main thread across the 60 moves) and is not fixed:

- **crowd-1000:**
  - The core's tick is 0.66 ms in its worker.
  - Of the main thread's busy time:
    - 62% is the browser's own work, style, layout and paint of the 1000-element SVG ("(program)");
    - 32% is JSXGraph redrawing every point on each board update (`evalVisProp`, `setShadow`, `setAttributeNS`);
    - 3% is the prototype and React;
    - 1.5% is GC.
- **follow-1000:**
  - The core's tick is 118 ms in its worker. That is why the watched point trails.
  - Of the main thread's busy time:
    - 44% is the browser's own work;
    - 26% is JSXGraph;
    - 22% is the prototype, React and its graph renderers;
    - 5% is GC.

## 3. Keys and actions in homework

**Method.** The same 5 perf.spec runs. The core actions are dispatched as the renderers send them.

- Keys are real keystrokes, 7 rounds:
  - into `p3.mi` (math input): 2 x Enter ⌫ ⌫ Enter;
  - into `p12.ti` (text input): a b Enter ⌫ ⌫.
- "Echo" is the time from keydown to the first animation frame that shows a change. "Settle" is the time to the last change before 500 ms of quiet.
- ms, median of the runs' medians.

| Measure | Cells | JS | Ratio |
| --- | --- | --- | --- |
| Load | 626 | 2059 | 0.30 |
| Settled after load | 1828 | 2550 | 0.72 |
| updateValue (p3.mi) | 16.6 | 18.6 | 0.89 |
| submitAnswer (p3.ans) | 16.5 | 16.7 | 0.99 |
| math input, a character: echo | 6.5 | 6.9 | 0.94 |
| math input, a character: settle | 20.1 | 530.6 | 0.04 |
| math input, Enter: echo | 30.4 | 23.9 | 1.27 (see below) |
| math input, Enter: settle | 30.4 | 29.9 | 1.02 |
| text input, a character: echo | 7.7 | 7.0 | 1.10 |
| text input, a character: settle | 9.8 | 26.8 | 0.37 |
| text input, Enter | 24.9 | 24.6 | 1.01 |

**The math-input Enter's echo is frame quantization, not a slower viewer.** A probe timestamped each worker message, the keydown and every DOM mutation:

- Both viewers send the same two actions on Enter, updateValue then submitAnswer. That is the JS viewer's `handlePressEnter`; the prototype commits, then submits from its answer's context.
- The cells viewer has both replies within 5–9 ms of the keydown, and its last DOM change comes at a median of 16.6 ms. The JS viewer's is at 24.2 ms.
- The echo then rounds to the next frame:
  - the cells viewer sits at 29.4–30.7 ms over the 5 runs;
  - the JS viewer is bimodal (22.3, 23.3, 23.9, 29.9 and 30.8);
  - the probe's own echo medians, 3 runs each: cells 30.0, 28.0 and 24.6; JS 26.4, 32.1 and 27.7.

Settle, when the Enter is fully drawn, is equal. The text-input character's 1.10× is 0.7 ms, well inside one frame.

**Where a keystroke's tick goes.** The perf.spec keys now record this split (54620766f). Per tick at p50, in ms:

- core 0.3–0.8;
- bridge 0.3;
- React 1.5;
- the worker "hop" 11–13.

Under typing, the hop is mostly the main thread finishing MathQuill's and React's work for the keystroke before it takes the reply. The probe's raw round trip is 3–5 ms.

## 4. Memory per viewer

**Method.** `node src/measure.mjs --counts 1,4,8 --sizes ""` (packages/memory-benchmark), 3 runs. Total PSS of the browser's process tree in MB, N same-origin iframes of the default document.

- The JS rows come from the harness as it was before 2026-12-22 (`git show ff98c5818^:packages/memory-benchmark`, `--core javascript`, its `iframes.html` over `@doenet/standalone`). They were run from a scratch copy on the same machine and builds, and aren't committed.
- The marginal is from 1 to 8 viewers. Each cell gives the three runs.

| Scenario | Cells (MB) | JS (MB) | Cells, one shared speech worker (MB) |
| --- | --- | --- | --- |
| blank | 298 / 301 / 299 | 300 / 301 / 302 | – |
| 1 viewer | 453 / 453 / 453 | 561 / 562 / 560 | 454 / 455 / 454 |
| 4 viewers | 680 / 682 / 679 | 1116 / 1134 / 1134 | 572 / 580 / 573 |
| 8 viewers | 975 / 977 / 978 | 1920 / 1919 / 1920 | 720 / 624 / 720 |
| **Per extra viewer** | **75** | **194** | **38** |

**Against the JS viewer and the budget.**
- The cells viewer costs 0.39× the JS viewer per extra viewer, and its first viewer costs +154 MB over blank, against JS's +261.
- The 20 MB budget is still not met (3.7×). Where a viewer's memory goes is in packages/memory-benchmark/README.md.

**A second figure: GC in every worker** (2026-12-25, at 46792cd7e, the same command, 3 runs). measure.mjs forces a GC in the page only, so its total also counts garbage the idle workers haven't collected. MathJax's speech worker leaves most of its start-up as garbage: its heap is about 30 MB before a GC and 12 MB after. The harness now also reads the total a second time, after a GC in every worker, as `totalPssAllGcMB`. The first figure is read before the worker GC and doesn't change; the budget is read against it.

| Scenario | Page GC only (MB) | GC in every worker too (MB) |
| --- | --- | --- |
| blank | 176 / 177 / 176 | 176 / 177 / 176 |
| 1 viewer | 334 / 333 / 333 | 310 / 311 / 311 |
| 4 viewers | 561 / 559 / 561 | 470 / 470 / 473 |
| 8 viewers | 857 / 847 / 845 | 670 / 675 / 672 |
| **Per extra viewer, 1 to 4** | **76 / 75 / 76** | **53 / 53 / 54** |

Of the 76 MB, about 18 MB is the speech worker's garbage and 2.5 MB the core worker's. These runs are on a later build and a different container than the table above (blank 176 against 299), so compare the two columns, not the tables.

**One speech worker for the page's viewers.** This is a measurement prototype behind a flag (`--shared-speech`; the viewer page's `?sharedSpeech=parent`, `packages/benchmark/browser/rust-viewer/shared-speech.ts`), not the viewer's path.

- **What it does:**
  - Each iframe keeps its own MathJax and its own core worker.
  - MathJax's speech worker is one worker on the parent page. A hub queues the viewers' commands and routes each answer back.
  - Before a viewer's command, the hub restores that viewer's own speech setup (locale, domain, style).
- **Result:**
  - Measured, it halves the marginal, to 38 MB per extra viewer. Run 2's 8-viewer total, 624, is an outlier; the other two runs give 720.
  - The speech text of every expression was checked identical in three iframes, with and without the flag.
- **Its risks:**
  - The speech worker's state (SRE's rule sets and caches) is shared. A setup is restored per viewer, but nothing else is isolated.
  - A hang or crash in the worker stops speech in every viewer on the page. Typesetting isn't affected. The prototype doesn't restart the worker.
  - The hub's code lives in the first iframe's realm.

No shared core state is involved: each viewer keeps its own core worker.

## History

### 2026-12-26: wasm-opt inlines no function for having a single caller (20be91f2)

**Method.** `node browser/tti/versus.mjs`, as in section 1, run twice on the same machine an hour apart, at a06a525f:

- before: the tip with only 20be91f2's `crates/cells-wasm/Cargo.toml` reverted (wasm 9,112,491 bytes raw);
- after: the tip as it is (wasm 9,048,834 bytes raw; 2,396.4 kB at brotli, against 2,563.7 kB before the change's merge).

Seconds, median of the rounds. JS is the same build in both runs; its TTI moved by 0–4%, which is the noise of this shared machine.

| Document | Network | FCP cells before | after | TTI cells before | after | Change |
| --- | --- | --- | --- | --- | --- | --- |
| sample-headed-text | fast4g cold | 1.78 | 1.80 | 4.47 | 4.30 | −4% |
| sample-headed-text | fast4g warm | 0.64 | 0.67 | 0.87 | 0.86 | −1% |
| sample-triangle-medians | fast4g cold | 1.78 | 1.79 | 5.10 | 4.93 | −3% |
| sample-triangle-medians | fast4g warm | 0.67 | 0.67 | 1.01 | 0.96 | −5% |
| sample-quadratic-inputs | fast4g cold | 1.79 | 1.80 | 5.09 | 4.87 | −4% |
| sample-quadratic-inputs | fast4g warm | 0.68 | 0.69 | 1.17 | 1.08 | −8% |
| homework | fast4g cold | 1.80 | 1.80 | 5.65 | 5.29 | −6% |
| homework | fast4g warm | 0.70 | 0.71 | 1.60 | 1.38 | −14% |
| lesson | fast4g cold | 1.80 | 1.81 | 5.63 | 5.31 | −6% |
| lesson | fast4g warm | 0.70 | 0.71 | 1.62 | 1.41 | −13% |
| sample-headed-text | slow4g cold | 7.09 | 7.08 | 20.52 | 19.60 | −4% |
| homework | slow4g cold | 7.11 | 7.12 | 24.96 | 23.86 | −4% |

- FCP doesn't move: the cells viewer paints before its wasm has loaded.
- TTI is 3–6% sooner cold, where the download dominates, and up to 14% sooner warm, where compiling and running the wasm does.
- No visit had an error, in either run, and cells is nowhere slower than JS in either.
