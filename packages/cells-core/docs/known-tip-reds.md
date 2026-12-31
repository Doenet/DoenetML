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
| native `answer.rs`, `an_entry_of_a_list_field_is_the_responses_entry`: gets `doenet-i0054` infos at `$a.submittedResponse[2]` and `$a.submittedResponses.mi[2]` | between d2f8816ff and 03074eef2, not traced | D1 | routed by the orchestrator | 2026-12-31 20:10, 03074eef2 |
| native `curve_piecewise.rs` (2 tests) and `release_contract.rs`, reported by C12 on c378cad1d | after 03074eef2, where both files pass | C10's second session; the API stream | routed by the orchestrator | 2026-12-31 20:03, c378cad1d (C12's run) |
| principles `screening.test.ts` (2 tests): `docs/tags/screening/prefigureGraph.md` names tests of `src/test/prefigure` that were renamed or moved | C10's PreFigure commits | C10's second session (019Xq7C39vmFfGtgnWxRtKp3) | routed | 2026-12-31 20:10, 03074eef2 |
| doenetml-core `rendererProtocol.test.ts`: renderer-protocol.md lacked the inputs' `focusChanged` | before 03074eef2 | the renderer protocol's stream | fixed in `b84a4e6cc` | 2026-12-31 20:10, 03074eef2 |
| nightly fuzz on main (094083628, 12-31, the 12th red night; before the checkpoint 799033a26): `load_binary`, `load_and_tick` and `load_json` panic at `compile/stages/plan/copies.rs:1317`; `math_text` passes. The inputs are only in the run's artifacts, which a cloud session can't download | 12-20 onward | C4 | owned | 2026-12-31 06:49, 094083628 (main) |

### Regressions under a marker

A marked case doesn't fail its test on cells, so these show only as a drift, or not at all.

| Case | Since | Owner | Status | Confirmed |
| --- | --- | --- | --- | --- |
| choices.md "content that reads nothing from the variant…" and diagnostics.md "a selection in error is reported once…": `to="$$f($a)"` says "attribute 'to' cannot be 'evaluate'", where it was `doenet-e0074` | d36811010 (#5401) | 019Xq7C2wQghUsXPnxmDHBR4 | routed, 2 drifts held | 2026-12-31 20:10, 03074eef2 |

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

## Pass 49 (d460e7856; markers on bb7a4c8ff)

- Cargo 4079/0 (batched): C12's fb978315 fixed the 5 #5180 reds, and `grown_list.rs:204` passes again.
  fmt and clippy clean. Events 146/146; worker.test 87/87; docs examples 4936/4936.
- doenetml-core 294/295: `bridgeAsView.test.ts` chemistry, from 8f288f876 (row above).
- Principles 31500/31503: `inputBoxes.test.ts` (with the maintainer) and the 2 `visibility.test.ts` draws
  from 78b53ad2a (row above; checked on the wasm at it and at its parent).
- Drifts: 46 on d460e7856, 45 on bb7a4c8ff. 44 re-recorded (`cf42f7b2d`): 22 stale, 22 new marks, mostly
  e5d693855's errors (#3311), some shown in the text as ⟦w0203⟧, ⟦w0139⟧ and ⟦w0221⟧. No wrong values
  besides fractionInput.md, still held.
- Perf counts drifted +2 allocs per document and +16 bytes per element. Bisected on the gate's build to
  61657e6a0 (#5558 and others: lists of problems, asides, lorem), a deliberate feature; re-recorded in
  `c56433996`.
- Markers on cf42f7b2d: 1,024 of 9,169 (1,009 to do, 15 accepted), from 1,128 at Pass 48 (the baseline
  after #5194 is 740). The JavaScript core: 3,070.
- No checkpoint newer than 07c918b1b.

Earlier passes are in this file's history: `git log -p -- packages/cells-core/docs/known-tip-reds.md`.
