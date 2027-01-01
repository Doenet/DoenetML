# Known reds on the tip of `claude/cells-exit`

Stream T (tip health) keeps this list. It has one line for each test or case that is red on the
current tip, and one for each regression that a cells marker hides. Stream T updates it at each
pass, about every six hours, and when a stream reports a fix. Before you push, check your red
against this list. A red listed here is not yours to chase.

**Status** is one of: _routed_ (sent to the owner or the orchestrator, no reply yet), _owned_ (the owner has taken it),
_fixing_ (a fix is in progress), _fixed in `sha`_ (fixed, to be confirmed on the next pass) or
_decided_ (an accepted divergence, with its reference).

**Confirmed** is the time (UTC) and commit of the last pass that saw the red.

A red you see that isn't here may come from stale builds: rebuild the wasm (pkg and pkg-test) and
run `npm run test:before -w @doenet/doenetml-worker-javascript` first. Don't build while tests run:
a build replaces the packages that the tests are loading.

## Red on the tip

A regression is not re-recorded to keep the tip clean. These fail until their owner fixes them.

| Test or case | Since | Owner | Status | Confirmed |
| --- | --- | --- | --- | --- |
| perf gate: peak memory of a load, 8 to 14% up in most cases, over two budgets (breadth-10000 2,727 bytes an element of 2,590; refs-10000 5,477 of 4,892), and the exact counts | `1b0359972` | C9 | routed; the next checkpoint waits for it | 2026-12-31 23:16, 7d56eb1ac |
| doenetml-core `document.test.ts` (2 tests) and doenetml-headless `check.test.ts` and `setValue.test.ts`: an answer in a repeat's group is `r[1].g.a` to the host, not `r[1].a` | `517d73c59` | C1 | fixed in `7e9d83c09` | 2026-12-31 23:04, 7d56eb1ac |
| JS core `countoperators.test.ts` "non-numeric values are a warning" | `5a3ba4e97` | stream I | fixed in `3a2903b8f` | 2026-12-31 22:24, 7d56eb1ac |
| nightly fuzz on main (094083628, 12-31, the 12th red night; before the checkpoint 799033a26): `load_binary`, `load_and_tick` and `load_json` panic at `compile/stages/plan/copies.rs:1317`; `math_text` passes. The inputs are only in the run's artifacts, which a cloud session can't download | 12-20 onward | C4 | owned | 2026-12-31 06:49, 094083628 (main) |

### Regressions under a marker

A marked case doesn't fail its test on cells, so these show only as a drift, or not at all.

| Case | Since | Owner | Status | Confirmed |
| --- | --- | --- | --- | --- |
| references.md "an input written in a list operator, a collect…": `<math>1 + <mathInput/></math>` has a `cells-bad-math` warning beside the input's error | most likely `f2afe3c14` (#3490), not traced | C11 | routed, 1 drift held | 2027-01-01 00:05, f2afe3c14 |

## Pass 53 (7d56eb1ac)

- The first pass with every job of CI that can run here. Green: the build, typecheck, the four size checks, i18n lint
  and instances, state instances, prettier, the test inventory, filename collisions, schema freshness, docs coverage,
  the long-session memory, fmt and clippy on both workspaces, `doc:public`, `doc`, the harness's own tests.
- The JavaScript core: groups 1 to 4 pass 970, 1,955, 4,349 (296 expected failures) and 7,532, with the one red above;
  its spec cases 9,209 of 9,209.
- Cells: spec cases 9,209 of 9,209; the other principle tests all pass; docs examples 4,936; native 4,538 passed, none
  failed, 6 ignored.
- Packages: doenetml-core 297 of 299 and doenetml-headless 54 of 56 (above); doenetml-worker 342; the prototype 737; i18n
  2,475; to-pretext 168, 5 skipped. Every other package's tests pass.
- Fixed since Pass 52, and seen to pass: `answer.rs`, `curve_piecewise.rs`, `release_contract.rs`, `screening.test.ts`,
  `rendererProtocol.test.ts`, and the two #5401 drifts (choices.md, diagnostics.md).
- The perf gate fails on memory (above). Its first run also had loads at 1.27 to 1.75 times the merge base's; five
  rounds on a quiet machine put every one within its limit, 1.18 at worst.
- Parity lock: one new difference (image.mdx:355), a recorded one under another name, recorded again in `7d603a5e0`.
- The wasm: 10,594.4 kB raw and 2,887.0 kB brotli, 63.8 and 17.5 kB over 3ee8fc07b.
- `PlanCtx` has 427 methods there. The limit is 448 since `34da334b4`.
- On f2afe3c14, for C11's two commits: cells spec cases 9,210 of 9,210, with the drift above; docs examples 4,936. Three
  markers and records are gone (#3490, #5274).
- Markers on eddce6ccc: 417 of 9,212 (409 to do, 8 accepted). The JavaScript core: 3,069.
- Checkpoint #5939, merged as a1112b638: on main 38 jobs succeeded, 3 skipped, none failed.
- Not run: Cypress (stream Y1 ran it on this commit), Build Docs and its accessibility check, Viewer Perf, determinism
  on wasm32, the Prefigure browser check, the devcontainer jobs, the fuzzer, the everyday sweep and debug loads.

## Pass 52 (03074eef2), with Pass 51 (d2f8816ff)

- Fixed since Pass 50, and seen to pass on both: the refused drag's reason (`d0bcba5a0`), copies.md (`8014aa991`),
  fractionInput.md's `copyWithState` (`42da5f566`) and matrixInput.md, whose case was corrected.
- On 03074eef2: cells spec cases 9,209 of 9,209, with the 2 held drifts; the rest of the principles pass but
  `screening.test.ts`; native 4,368 passed, 1 failed (`answer.rs`), 6 ignored; docs examples 4,936; PreTeXt parity
  1,838; i18n 2,475; to-pretext 168, 5 skipped; doenetml-core 296 of 297; doenetml-worker 342; the prototype 716;
  doenetml-headless 56, with 2 expected failures.
- On d2f8816ff: native 4,335 passed, 1 failed (`content_of_one.rs`, fixed in `615bfd735`). No other red than the
  above and `runCase.test.ts` "an object focused", which passes on 03074eef2.
- `valueless_in_value_tag.rs` was red from 1e190e481 (#5646), after this pass: the test was out of date
  (REFERENCES-1.3), corrected in `6fd8d5a9b`.
- One docs known-failure record is gone (answer.mdx, #2991): its example passes on both commits.
- The wasm on 03074eef2: 10,439.2 kB raw and 2,839.6 kB brotli, 98.7% and 98.5% of the ceilings.
- Markers on 60234f5ab: 592 of 9,211 (584 to do, 8 accepted), from 925 of 9,210 at Pass 50 (the baseline after
  #5194 is 740). The JavaScript core: 3,067.
- Checkpoint 0ae524491 (#5939, not merged): 27 jobs succeeded, 1 skipped, 4 failed (Cypress doenetml-cypress and
  e2e-group2, Test Worker JS group4, Principle cases). Stream T hasn't traced these.
- Not run: **the JavaScript core's own suites, `test:group1` to `test:group4`** (part of CI; no earlier pass ran them
  either, and #5939's group4 failed; in every pass from the next one on), its spec cases, the perf gate, the memory
  session, determinism on wasm32, `npm run doc`, the everyday sweep, debug loads and the parity lock. clippy, fmt and
  the typecheck weren't run on 03074eef2.

## Pass 50 (7687fd9e7, 5f52802bc and 772baaa08; cells cases, events and bridge on ed13cdae2)

- On 7687fd9e7: cargo 4195/0 (6 ignored); fmt, clippy, the capabilities check and the ADR index clean; the test
  inventory; i18n 2475/2475; docs examples 4936/4936. The cells spec cases had matrixInput.md (row above) and 9
  drifts: 7 stale markers re-recorded (`5f52802bc`), 2 held (above). `visibility.test.ts` 11038/11039 (row above).
- On ed13cdae2, the first tip with C1's, C6's and C11's core changes merged: cells spec cases 9207/9208
  (matrixInput.md), doenetml-core 294/295 and doenetml-worker 341/342, `events.test.ts` included (the
  `is_drag_refused` row). No new red. 4 drifts: the 2 held, and 2 cases new from main's #5930 (lists.md "a repeat
  with two points in each iteration…", mathInput.md "a label or a short description of an input bound to a
  formula…"), whose markers didn't fit this branch. Both fail the same way on 7687fd9e7's wasm, so no commit since
  caused them; re-recorded.
- The lists.md drift C6 saw ("a collection reached through a case, a pick or an iteration…") was one of the 7
  stale markers. It is gone on ed13cdae2.
- The other principle tests ran on 7687fd9e7's wasm or 772baaa08 and pass, `inputBoxes.test.ts` included.
- PreTeXt parity: 3 failures on 7687fd9e7, re-keyed by fb3fc5a19; 1835/1835 on 772baaa08.
- doenetml-to-pretext on 5f52802bc: the paginator test, whose controls named no paginator, an error since
  9d822273a (#5557). Its document is corrected in `c20d1026c`; that test passes.
- On 772baaa08: the prototype 695/695; doenetml-headless 56 passed, 2 expected failures.
- The wasm was over its ceilings (10,063.4 kB raw, 2,743.3 kB brotli on 7687fd9e7); raised in `8cdb5b0ff`, as the
  maintainer had authorized.
- 3 docs known-failure records re-recorded (`772baaa08`).
- Markers on c20d1026c: 925 of 9,210 (917 to do, 8 accepted), from 1,024 of 9,169 at Pass 49 (the baseline after
  #5194 is 740). The JavaScript core: 3,088.
- Checkpoint 799033a26 (#5888, on main): 35 jobs succeeded, 1 skipped, none failed.
- Not run: the JavaScript core's spec cases, the perf gate, the memory session, determinism on wasm32,
  `npm run doc`, the everyday sweep, debug loads, the parity lock and the typecheck. Nothing in this pass covers
  the commits after ed13cdae2.

Earlier passes are in this file's history: `git log -p -- packages/cells-core/docs/known-tip-reds.md`.
