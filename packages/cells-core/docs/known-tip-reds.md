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
| doenetml-core `document.test.ts` "refuses what may not be written, with why", and doenetml-worker `headless.test.ts` "says what refuses a switch or a drag of an equilibrium object…": what its own `fixed` holds is refused as "notEditable", or with no reason, in place of "fixed" | 5224814b6 (#5802), the block at the top of `is_drag_refused`; both pass without it | 019Xq7C4yXFaEzHELbHUKxNs | fixed in `d0bcba5a0` | 2026-12-31 16:37, ed13cdae2 |
| principles matrixInput.md "what a reader types in a box of an input bound to a matrix…": no warning at `<matrix name="N">`. Cells gives the info REFERENCES-1.7 asks for; the case still expects the old warning | fedce0629 | the maintainer (a spec case) | someone else corrects the case, on the maintainer's word: don't edit or mark it | 2026-12-31 16:34, ed13cdae2 |
| principles `visibility.test.ts`, copies.md "a copy of a name in a conditional nested in another's case…": two branches sent at once after step 1. The test is wrong, not cells | not traced | C10 | fixed in `8014aa991` | 2026-12-31 15:59, 7687fd9e7 |
| nightly fuzz on main (094083628, 12-31, the 12th red night; before the checkpoint 799033a26): `load_binary`, `load_and_tick` and `load_json` panic at `compile/stages/plan/copies.rs:1317`; `math_text` passes. The inputs are only in the run's artifacts, which a cloud session can't download | 12-20 onward | C4 | owned | 2026-12-31 06:49, 094083628 (main) |

### Regressions under a marker

A marked case doesn't fail its test on cells, so these show only as a drift, or not at all.

| Case | Since | Owner | Status | Confirmed |
| --- | --- | --- | --- | --- |
| fractionInput.md "what a reader types in an extend's box…": a `copyWithState` in a `<conditionalContent>` first shown after the reader typed is "＿", not "2/3", silently. An `extend` there is right | 49d18c33a (#4905) | C3 | fixed in `42da5f566`, its marker removed | 2026-12-31 15:41, 7687fd9e7 |
| choices.md "content that reads nothing from the variant…" and diagnostics.md "a selection in error is reported once…": `to="$$f($a)"` says "attribute 'to' cannot be 'evaluate'", where it was `doenet-e0074` | d36811010 (#5401) | 019Xq7C2wQghUsXPnxmDHBR4 | routed, 2 drifts held | 2026-12-31 16:34, ed13cdae2 |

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

## Pass 48 (3e5dab666; markers on 014f9ac8b)

- Before it: the depth-1000 perf bisect for the orchestrator. `load_allocs` rose in two steps, 0d7cb03bd
  and b53b3acae (019Xq7C19ZP), each building a map of every named element on every load. The fix went to
  the author, landed as b5c0a7a60, and I re-recorded the counts after it (`b9a0f45b7`).
- fmt red on 3e5dab666 (tests/settings.rs, words_setting_of_another_type.rs); clean on the tip.
- Cargo 4015/5: collect_points.rs ×3 (dace10490), list.rs and list_of_repeats.rs (db25812d3). Routed;
  C12's fb978315 fixed them. grown_list.rs:204 is red since e5d693855 (row above).
- Principles 31502/31503: `inputBoxes.test.ts` (row above). 3 drifts on 3e5dab666, 16 on the tip after
  e5d693855; lists.md and names.md re-recorded (`3f464b464`), fractionInput.md held (row above).
- Docs examples 4936/4936; doenetml-core 292/292; events 146/146; worker.test 87/87.
- Markers on 6ece5d169: 1,128 of 9,169 (1,113 to do, 15 accepted), from 1,324 of 8,908 at Pass 47 (the
  baseline after #5194 is 740). The JavaScript core: 3,070.
- Checkpoint 07c918b1b (ci2): Principle cases (inputBoxes) and Test Worker JS group4 (pretextParity
  option.mdx, being ported by C10) failed. The wasm is at 98.9% raw and 99.1% brotli of its ceilings.

Earlier passes are in this file's history: `git log -p -- packages/cells-core/docs/known-tip-reds.md`.
