# @doenet/benchmark

The performance suite: how the JS core, the Rust core and the cells core
compare on tick, load and memory, what each can run, and whether each
meets the product budgets in a real page, where the cells viewer's load
spends its time, step by step (the trace layer), and how long a student
waits for a document on a phone (the load layer). `METHOD.md` says what is
measured and why; this file says how to run it. The results are in
`results/README.md`, one directory per run.

## Layout

- `src/`: the layers that run in Node (`run.mjs` with `measure-one.ts`,
  the comparison; `bundle.mjs`, the bundle sizes) and what every layer
  shares: the corpus (`fixtures.mjs`, `generate.mjs`), the runs
  (`results.mjs`), the load layer's devices, the trace layer's glossary
  (`steps.mjs`) and its reader of Chrome traces.
- `browser/`: the layers that run in a browser, as Playwright specs
  (`perf`, `trace`, `load`, `interaction`), the pages and adapters each
  core is driven through, and the server that serves them (`serve.mjs`).
- `scripts/`: what a person runs besides a layer: the pages
  (`render.mjs`, with a module per page that has one of its own), the
  corpus listing, the regression check.
- `fixtures/`: the real documents and their manifests. Generated text
  lands in `fixtures/generated/`, ignored by git.
- `results/`: the committed runs, their pages and the index, all
  generated and never edited by hand.

## A run

A run measures every core on one machine at one commit. Build each core
as `METHOD.md` asks (the Rust core and the cells core in
release), then:

```bash
npm run node -- --machine=<id>      # the comparison and coverage (Node)
npm run render                      # the run's pages and the index
```

`<id>` names the machine: lowercase letters, digits and dashes, the same
every time you run on it. The run lands in
`results/runs/<date>-<id>-<commit>/`; commit it with its pages. A
trace-only run replaces the machine's previous one (`METHOD.md`).

Options: `--cores=javascript,cells` (default all three), and
`--fixtures=depth,rebuild-1000,homework`, a list of fixture names or whole
shapes. `BENCH_SIZES=10,100` replaces the sizes, to check the harness
quickly; such a run is not one to keep.

The driver, `src/run.mjs`, measures each core's adapter floor, then every
fixture across the cores in turn, each in its own process running
`src/measure-one.ts`, prebundled by `src/bundle-driver.mjs` into `.bench/`
(rebuilt when a source is newer). The JS and Rust cores run through the
JavaScript worker's test utilities (`DOENET_TEST_CORE` selects the core;
the Rust adapter is `test-core-rust.ts` there), the cells core through
`src/cells-adapter/`. The cells core loads pruned, as a browser loads it
(`CELLS_PRUNE=1`, ADR 0019): it computes only what a renderer or a grader
reads, where the adapter otherwise loads every prop. A record in `node.json`:

| Field                             | Meaning                                                                                                                                                                                                                                                                                                                  |
| --------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `status`                          | `ok`; `unsupported` (the adapter refused the document or the action: a gap, not a failure); `timeout`, with the `stage` that ran out of time (`load` after 120 s, `tick` after 15 s); `error`, with its `message`; `skipped`, with the `reason` (a smaller size of the shape it could not finish, or could barely load). |
| `parse_ms`                        | The text to normalized DAST, by `@doenet/parser` alone.                                                                                                                                                                                                                                                                  |
| `load_ms`                         | `createTestCore` on the text: parse, core construction and the first state.                                                                                                                                                                                                                                              |
| `heap_bytes`                      | JS heap growth across the load, after a forced GC on each side.                                                                                                                                                                                                                                                          |
| `wasm_bytes`                      | Wasm linear memory after the load. The JS core's is the Rust binding its worker holds for DAST normalization.                                                                                                                                                                                                            |
| `warmup_ms`, `samples_ms`         | The warm-up ticks and the timed ticks of the primary action.                                                                                                                                                                                                                                                             |
| `check`                           | The value check: `ok`, the `values` read and the `expected` ones. Real documents have none.                                                                                                                                                                                                                              |
| `state_bytes`, `state_gzip_bytes` | The session's saved state after the ticks. The JS core's is the `coreState` of its persistence payload; `state_envelope_bytes` is the whole payload a host stores.                                                                                                                                                       |
| `error_components`                | Error components in the loaded document, where the core can report them; real documents only, since a shape's value check already says whether the work was done.                                                                                                                                                        |

## Fixtures

`npm run fixtures` lists the corpus: every shape at every size, then the
real documents, each with where its text comes from, its size, the
actions its manifest drives and the values it checks. A real document is
a DoenetML file and a manifest beside it, `fixtures/<name>.json`; the
shapes' manifests are made by `src/generate.mjs`.

| Field                     | Meaning                                                                                                                                                                                                                                                                                                                                  |
| ------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `name`                    | The fixture's name, the file's own.                                                                                                                                                                                                                                                                                                      |
| `tier`                    | `real`; a shape is `synthetic`, the adapter floor `floor`.                                                                                                                                                                                                                                                                               |
| `mechanism`, `notes`      | What the document exercises, and what a reader should know about it.                                                                                                                                                                                                                                                                     |
| `source`                  | Where the text is: `file`, relative to `fixtures/`; `path`, relative to the repository; or `generate`, a shape and size (`depth-1000`).                                                                                                                                                                                                  |
| `steps`                   | The primary action, as steps taken in turn, each with its `target` (a name path, `p3.mi`): `movePoint` (`x`, `y`); `updateValue` (`value`, and `kind: "text"` for a text input, which the JS core takes differently from a math input); `submitAnswer`; `triggerActions`. The browser layer drags a `movePoint` target with the pointer. |
| `in_graph`                | The first step's target is drawn in a graph and has no element of its own in the JS viewer, whose load waits for the board instead.                                                                                                                                                                                                      |
| `start`, `watch`, `check` | The shapes' own: where the dragged point starts, so a page can find it on screen without asking the core; a point the drag moves that the browser layer times too (`follow`); and the value check (`METHOD.md`).                                                                                                                         |

## The browser layer

```bash
npm run build -w packages/standalone -w packages/cells-viewer -w packages/doenetml-prototype
npm run build:rust-viewer
BENCH_MACHINE=<id> BENCH_CORES=javascript,rust,cells BENCH_FIXTURES=depth,homework npm run browser
BENCH_MACHINE=<id> npm run bundle
npm run render
```

`browser/perf.spec.ts` runs each fixture in each core's viewer under
headless Chromium, into the same day's run for the machine and commit
(`browser.json`): the JS core through the standalone bundle on
`browser/js.html`; the Rust core through the prototype viewer on
`browser/rust-viewer/`, with `browser/rust-adapter.js`; the cells core
through its viewer with `browser/cells-adapter.js`, and, as the core
`cells-prototype`, through the same prototype viewer as the Rust core
(`rust-viewer/?core=cells`, ADR 0020 in `packages/cells-core`). All of them
implement one `window.__bench` protocol (`load`, `locate`, `position`,
`act`), served by `browser/serve.mjs`.

| Field            | Meaning                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `load_ms`        | DoenetML text to first render: for the cells viewer its own `firstRender`; for the JS core from the render call to the first frame after the core is initialized and the fixture's target is in the DOM; for the Rust core to the first frame after its first flat DAST is in the viewer's store and the target is in the DOM.                                                                                                                                                                                                                                                                                                                                                                                                        |
| `drag`           | 60 real pointer moves paced at 16 ms. `latency` is, for each frame in which the dragged point moved on screen, the time since the oldest pointer move it answers. `frames / moves` says how many moves got a frame. `fps` is the frames the page drew from the first move to the last, with the gaps between them (`frame_gap`). A shape whose drag moves other points (`follow`) names one to `watch`: its frames, how many a second, and its latency, measured the same way. For the cells core, `cells` adds the viewer's own per-tick core, commit and paint times. The prototype viewer lets JSXGraph move a dragged point before the core answers, so for the Rust core the point's position is the one the core last returned. |
| `steps`          | An action that is not a drag goes through the core (`act`), timed to the next animation frame (`frame`) and to a task after it (`paint`).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `breakdown`      | The cells core only (`cells`, `cells-prototype`): each tick of the drag or the steps split into `core`, `bridge`, `hop` (the worker round trip beyond the core and bridge, waiting behind earlier ticks included), `react` (to React's commit) and `redraw` (the boards), and their `total`, as quantiles. In the viewer the bridge and the hop are nil.                                                                                                                                                                                                                                                                                                                                                                              |
| `load_breakdown` | `cells-prototype` only: the worker's share of the load, split into `encode`, `core` and `bridge`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |

If this machine's Playwright is newer than its installed browsers, set
`BENCH_CHROMIUM` to an installed executable.

`src/bundle.mjs` measures everything a page fetches to render a document,
raw and brotli (quality 11), into the run's `bundle.json`: the JS core's
eager set, the whole standalone dist for context, the Rust wasm alone, the
Rust core's page, and the cells viewer build. A set whose dist is not
built is skipped.

Memory per viewer on a page is `packages/memory-benchmark`
(`--core cells` or `--core rust` for the scenarios with an equivalent).

## The trace layer

```bash
npm run build -w packages/cells-viewer
BENCH_MACHINE=<id> npm run trace
npm run render
```

`browser/trace.spec.ts` loads `homework` in the cells viewer, by
navigation, in every scenario `METHOD.md` describes (visits cold, warm,
hot and edit; the editor page and the viewer alone; CPU ×1 and ×4; the
document at several sizes), and records every step of the load with its
timing and work, and the main thread's work by kind from a Chrome trace,
into the run's `trace.json`. `npm run render` makes `trace.md`: the
waterfall of each visit (`trace-*.svg`), the steps' times side by side
across visits, pages, CPU rates and sizes, and the glossary of what every
step does and where its code is.

| Variable            | Default         | Meaning                                                    |
| ------------------- | --------------- | ---------------------------------------------------------- |
| `BENCH_TRACE_RUNS`  | `5`             | untraced runs per scenario; one traced run is made besides |
| `BENCH_TRACE_CPU`   | `1,4`           | CPU throttling rates                                       |
| `BENCH_TRACE_SIZES` | `1,4,16`        | the sizes of `homework-x<n>` on the editor page            |
| `BENCH_TRACE_PAGES` | `editor,viewer` | the pages                                                  |

The traced runs' full Chrome traces are in `results/traces/<run>/`
(ignored by git); open one in Chrome's DevTools (Performance, Load
profile) to see every task. The same `cells:` steps show in the
Performance panel when recording the dev page by hand.

## The load layer

```bash
npm run build -w packages/cells-viewer
BENCH_MACHINE=<id> npm run load
npm run render
```

`browser/load.spec.ts` loads `homework` in the cells viewer's build on each
device of `src/devices.mjs` (a CPU class, a network and a screen), cold
and warm, served compressed as a deployed host serves it (port 4177 of
`browser/serve.mjs`), into the run's `load.json`. It first times a fixed
workload on this machine to turn each CPU class into a throttling factor
(`METHOD.md`). `npm run render` makes `load.md`: the devices as
calibrated, the budget, first paint, readable, usable, largest paint,
blocking time, layout shift and bytes per scenario, the page's steps, and
every file with its bytes on the wire and when it arrived.

| Variable              | Default                        | Meaning                                                                     |
| --------------------- | ------------------------------ | --------------------------------------------------------------------------- |
| `BENCH_LOAD_RUNS`     | `5`                            | runs per scenario, each in a new browser profile                            |
| `BENCH_LOAD_DEVICES`  | `desktop,mid-phone,slow-phone` | the devices                                                                 |
| `BENCH_LOAD_NETWORKS` | each device's own              | networks to load every device over (`none`, `4g`, `slow-4g`, `3g`), instead |
| `BENCH_LOAD_PAGES`    | `viewer`                       | the pages: `viewer` (`?editor=0`) and `editor`                              |

Load on a network of `none` to read a device's CPU alone, as in
`BENCH_LOAD_NETWORKS=none,slow-4g`.

## The interaction layer

```bash
npm run build -w packages/cells-viewer
npm run interaction
```

`browser/interaction.spec.ts` drives the cells viewer's build with real
pointer and keyboard events and checks the outcome in the core: a point
dragged on a graph moves, with nothing focused and with a `<mathInput>`
focused. Nothing is timed or recorded; a failure is a bug in the viewer.

## Regressions

`scripts/perf-diff.sh [base] [fixtures]` compares the cells core on a base
commit with the working tree through the Node driver, interleaved, and
prints new/base ratios. Nothing it measures is committed.
