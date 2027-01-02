# @doenet/benchmark

The performance suite: how the JS core, the Rust core and the cells core
compare on tick, load and memory, what each can run, and whether each
meets the product budgets in a real page. `METHOD.md` says what is
measured and why; this file says how to run it. The results are in
`results/README.md`, one directory per run.

## Layout

- `src/`: the layers that run in Node (`run.mjs` with `measure-one.ts`,
  the comparison; `bundle.mjs`, the bundle sizes) and what every layer
  shares: the corpus (`fixtures.mjs`, `generate.mjs`), the runs
  (`results.mjs`), and what the pages of past runs' trace and load layers
  read (the devices, the steps' glossary and the reader of Chrome traces).
- `browser/`: the layers that run in a browser, as Playwright specs
  (`perf`), the pages and adapters each
  core is driven through, and the server that serves them (`serve.mjs`).
  `browser/tti/`: the viewer's time to interactive over
  emulated networks, run by hand (METHOD.md, "The TTI layer").
- `wasm-use/`: how much of the cells wasm documents use, run by hand
  (below).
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
quickly; such a run is not one to keep. `BENCH_NOTES` puts a note in the
run's manifest and under each page's title: what the machine is (a cloud
container shared with other work, a laptop on battery), anything else
that ran beside the run.

The driver, `src/run.mjs`, measures each core's adapter floor, then every
fixture across the cores in turn, each in its own process running
`src/measure-one.ts`, prebundled by `src/bundle-driver.mjs` into `.bench/`
(rebuilt when a source is newer). The JS and Rust cores run through the
JavaScript worker's test utilities (`DOENET_TEST_CORE` selects the core;
the Rust adapter is `test-core-rust.ts` there), the cells core through
`src/cells-adapter/`, as the cells worker runs it for a student: its
session loads a core API document that renders, pruned to what a renderer
or a grader reads (ADR 0019), and sends the flat DAST; each action is the
renderer action a viewer sends, answered with the flat DAST's diff. So a
cells load and tick include the core's view, as a student's page does; a
value check reads on a second document, restored from the saved state, that
computes every prop. A record in `node.json`:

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

| Field                     | Meaning                                                                                                                                                                                                                                                                                                                                                                                                                           |
| ------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `name`                    | The fixture's name, the file's own.                                                                                                                                                                                                                                                                                                                                                                                               |
| `tier`                    | `real`, or `sample` for a public example (`METHOD.md`); a shape is `synthetic`, the adapter floor `floor`.                                                                                                                                                                                                                                                                                                                                                                        |
| `mechanism`, `notes`      | What the document exercises, and what a reader should know about it.                                                                                                                                                                                                                                                                                                                                                              |
| `source`                  | Where the text is: `file`, relative to `fixtures/`; `path`, relative to the repository; `generate`, a shape and size (`depth-1000`); or `homework`, a count of sections (the homework page's problems repeated, `homeworkFixture`).                                                                                                                                                                                               |
| `steps`                   | The primary action, as steps taken in turn, each with its `target` (a name path, `p3.mi`): `movePoint` (`x`, `y`); `updateValue` (`value`, and `kind: "text"` for a text input, which the JS core takes differently from a math input); `submitAnswer`; `triggerActions`. The browser layer drags a `movePoint` target with the pointer. A document with none its manifest can name has `[]`: both layers measure its load alone. |
| `in_graph`                | The first step's target is drawn in a graph and has no element of its own in the JS viewer, whose load waits for the board instead.                                                                                                                                                                                                                                                                                               |
| `load_wait`               | The id of an element the load waits for, in place of the first step's target, for a target the page does not draw at load (inside a closed aside: `discrete-sir`).                                                                                                                                                                                                                                                                  |
| `keys`                    | The browser layer only: real keystrokes, each `{target, keys, field?}`, typed into the input named `target` (its field the element whose id is the name path's with `_input`, or `field`), one key at a time once the page is quiet (a field in a closed `<details>`, a collapsible section or aside, is opened first, as a reader would; `open`, an aside's title, opens one that draws its contents only once opened): a key's name as Playwright's `keyboard.press` takes it (`2`, `Enter`, `Backspace`).    |
| `start`, `watch`, `check` | Where the dragged point starts, so a page can find it on screen without asking the core (a shape's, and a real document's whose page cannot ask, `sir`); a point the drag moves that the browser layer times too (`follow`); and the value check (`METHOD.md`).                                                                                                                                                                   |

## The browser layer

```bash
npm run build -w packages/doenetml -w packages/doenetml-legacy
npm run build:rust-viewer && npm run build:legacy-viewer
BENCH_MACHINE=<id> BENCH_CORES=javascript,cells-prototype BENCH_FIXTURES=depth,homework npm run browser
BENCH_MACHINE=<id> npm run bundle
npm run render
```

`browser/perf.spec.ts` runs each fixture in each core's viewer under
headless Chromium, into the same day's run for the machine and commit
(`browser.json`): the JS core through the 0.7 viewer
(`browser/legacy-viewer/`) on `browser/js.html`, and the cells core, as the
core `cells-prototype`, through the new viewer on `browser/rust-viewer/`, with
`browser/rust-adapter.js`. Both
implement one `window.__bench` protocol (`load`, `locate`, `position`,
`act`), served by `browser/serve.mjs`.

| Field                      | Meaning                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| -------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `load_ms`                  | DoenetML text to first render: for the JS core from the render call to the first frame after the core is initialized and the fixture's target is in the DOM; for the Rust core to the first frame after its first flat DAST is in the viewer's store and the target is in the DOM.                                                                                                                                                                                                                                                                                                                                                           |
| `drag`                     | 60 real pointer moves paced at 16 ms. `latency` is, for each frame in which the dragged point moved on screen, the time since the oldest pointer move it answers. `frames / moves` says how many moves got a frame. `fps` is the frames the page drew from the first move to the last, with the gaps between them (`frame_gap`). A shape whose drag moves other points (`follow`) names one to `watch`: its frames, how many a second, and its latency, measured the same way. A point's position is where it is drawn: the centre of its SVG node, read each frame, in both viewers, so a frame counts once the dragged point is drawn at its new place, whether JSXGraph or the core's answer put it there. |
| `settled_ms`               | The same load to the page's last change (a DOM mutation, MathQuill's blinking cursor aside) before it stayed unchanged for 1 s: the whole first render, renderers loaded on demand and MathJax's typesetting included, measured the same way in every viewer. It can be below `load_ms`, which ends a frame after its element appears.                                                                                                                                                                                                                                                                                                       |
| `dom_nodes`, `error_boxes` | What the page drew once it settled: its elements (but an empty SVG `<g>`, of which a JSXGraph board makes one for each layer it might draw in, 100 in the JS viewer and 20 in the prototype), and its error boxes (the prototype's `.dast-error`, and the JS viewer's box, an unclassed `<div>` that opens with a bold "Error"). `viewers.md` compares a document's times only where the cells viewer drew at least 90% of the JS viewer's elements and no error box the JS page lacks, and gives its medians over every document and over those.                                                                                                                                                                                                                                        |
| `steps`                    | An action that is not a drag goes through the core (`act`), timed to the next animation frame (`frame`) and to a task after it (`paint`).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `keys`                     | Each manifest input's real keystrokes, by kind (`char`, or `Enter`): from the key's `keydown` to `echo`, the first frame that showed any change, and to `settle`, the frame after the last change before the page stayed quiet for 500 ms, which is when the core's answer, if the key asked for one, is on screen. Each key 7 times.                                                                                                                                                                                                                                                                                                        |
| `breakdown`                | The cells core only (`cells-prototype`): each tick of the drag or the steps split into `core`, `bridge`, `hop` (the worker round trip beyond the core and bridge, waiting behind earlier ticks included; mostly the main thread's: a reply the worker posts while the page is drawing a frame is handled after it, up to a frame on a small page, about 45 ms on the textbook's), `react` (to React's commit) and `redraw` (the boards), and their `total`, as quantiles.                                                                                                                                                                                                                                                                                                                                            |
| `load_breakdown`           | `cells-prototype` only: the worker's share of the load, split into `encode`, `core` and `bridge`.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                            |

If this machine's Playwright is newer than its installed browsers, set
`BENCH_CHROMIUM` to an installed executable. Both pages fetch MathJax, its
fonts and its speech worker from jsDelivr's npm CDN, so a first render waits
on the network: through a slow or uneven connection MathJax is ready a second
later on some loads, which then also enrich their math twice, and a document's
first render moves between two values from round to round. On such a machine,
or one whose network does not reach the CDN, `BENCH_NPM_MIRROR=<dir>` answers
those requests from `<dir>/<package>@<version>/`, each package's npm tarball
unpacked there (`mathjax@4.1.3`, `@mathjax/mathjax-newcm-font@4.1.3`); say so
in `BENCH_NOTES`. In a Claude Code cloud container, homework's cells first
render took 1.2–2.6 s over the CDN and 1.2–1.4 s from a mirror.

`src/bundle.mjs` measures everything a page fetches to render a document,
raw and brotli (quality 11), into the run's `bundle.json`: the JS core's
eager set, its viewer's whole dist for context, the Rust wasm alone, the
cells core's page, and `@doenet/standalone` with the worker it starts. A set whose dist is not built is skipped.

Memory per viewer on a page is `packages/memory-benchmark`
(`--core cells` or `--core rust` for the scenarios with an equivalent).

## How much of the cells wasm documents use

`npm run wasm-use -w @doenet/benchmark` loads and uses every document of
docs-nextra, the fixtures, the end-to-end tests and the spec cases in a copy
of the release build that notes which functions ran. The report gives, in
bytes of the shipped file, what one document uses, the common core that all
of them use, what goes with a feature, what nothing runs, and what splitting
the file in two would serve. It takes about a quarter of an hour and 12 GB of
memory (`SHARDS=1` for 4 GB), and changes nothing in the shipped build.

It needs a release build of the cells core, `npm run test:before` in
`packages/doenetml-worker-javascript`, and
binaryen 117's `wasm-opt` and `wasm-split` on the PATH or in the folder
`BINARYEN` names. Each run has its own folder, `.bench/wasm-use/run-<time>/`,
with `report.md`, `summary.json` (the numbers to compare between builds) and
`unused.tsv`. Old runs are not deleted.

Read the figures with these limits in mind:

- a function counts whole once any of it runs, so use is overstated, and one
  inlined into its callers counts in each;
- the reader's actions are made up from what is drawn (`actions.ts`), and some
  are missing, so what nothing runs is a place to look, not a list of dead
  code;
- documents are not weighted by how often they are used.

At `8ae95468`, of 10,753 kB of code, every ordinary document ran 1,565 kB, and
the median document 2,436 kB.

## Past layers

Runs before December 2026 also have a trace layer (`trace.json`: each step
of the cells viewer's load, from Chrome traces), a load layer
(`load.json`: the viewer's load on emulated devices), the browser layer's
core `cells` (the cells core in its own viewer), and an interaction
check. They drove `packages/cells-viewer`, which was removed when the
cells core moved behind the prototype's renderers; `npm run render` still
makes those runs' `trace.md` and `load.md`.

## Regressions

`scripts/perf-diff.sh [base] [fixtures]` compares the cells core on a base
commit with the working tree through the Node driver, interleaved, and
prints new/base ratios. Nothing it measures is committed.
