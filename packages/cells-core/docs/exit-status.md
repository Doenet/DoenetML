# Exit status: where `claude/cells-exit` stands against the exit criteria

Measured on 2026-12-31 against [exit-criteria.md](exit-criteria.md).
- The runs are Pass 50: the full pass on `7687fd9e7`, with some suites on `5f52802bc` and `772baaa08`,
  and the cells cases and the event and bridge tests again on `ed13cdae2`. They ran locally on a fresh
  release wasm built with binaryen 117, as CI builds it. [known-tip-reds.md](known-tip-reds.md) says which
  suite ran on which commit, and what wasn't run.
- Marker counts are on `c20d1026c`.
- CI evidence comes from the checkpoint `799033a26` (#5888, now on `main`): 35 jobs succeeded, 1 was
  skipped, none failed.

Stream T (tip health) replaces this file at each six-hourly re-check. Reds on the tip are in
[known-tip-reds.md](known-tip-reds.md).

| Criterion | Status | In one line |
| --- | --- | --- |
| 1. The specification holds | fail | 9,210 cases; 925 carry a `cells` marker (917 to do, 8 accepted divergences) |
| 2. Nothing silently missing | gap | 98 schema gaps; docs examples known to fail on 8 pages; one silent wrong value routed (fractionInput) |
| 3. Every consumer on the core API | gap | #2868 open; 7 of 260 parity rows open when last checked (12-30) |
| 4. Students' work is safe | fail | 17 marked cases fail at a reload, one of them only there (#5820) |
| 5. No known crash from author input | fail | The nightly fuzzer on `main` failed its last 12 runs (12-20 to 12-31); its panics are with stream C4 |
| 6. Not worse for students | pass | CI's Viewer Perf on `799033a26`: first render 0.31×, drag 0.02×, key 0.04×, Enter 0.93× |
| The wasm's size | pass, ceilings raised | On `7687fd9e7`: 10,063.4 kB raw and 2,743.3 kB brotli; the ceilings are now 10,578.5 and 2,884.3 kB |
| Long-session memory | pass | CI's Checks job, which runs the session check, is green on `799033a26` |
| Load time against the merge base | pass | CI's perf gate on `799033a26`: within every limit |
| Exact counts of the core's work | pass | CI's perf gate on `799033a26`; not run locally in this pass |

## 1. The specification holds: fail

- **Cells cases:** on `ed13cdae2`, 9,207 of 9,208 pass their test, where a marked case passes by failing. The one red is
  matrixInput.md, which still expects a warning where cells gives the info REFERENCES-1.7 asks for; its
  correction waits for the maintainer. Two drifts are held as regressions
  (choices.md and diagnostics.md, from #5401).
- **Other principle tests:** `visibility.test.ts` has one red (copies.md: the test is wrong, and C10 is fixing it); every other file in the
  directory passes, `inputBoxes.test.ts` included, which was red at the last status. The JavaScript core's
  spec cases were not run in this pass.
- **Markers:** 925 of 9,210 on `c20d1026c`, down from 1,128 of 9,169 at the last status (the baseline after
  #5194 is 740). Accepted divergences: 8, from 15. The JavaScript core has 3,088.
  `node scripts/cells-markers.mjs` gives the table.
- **What the markers are** (on `772baaa08`, 948 of them read by a script that compares each case's actual
  failures with what it expects): 543 are a document that renders or behaves wrongly, 340 only a missing,
  extra or misplaced diagnostic, and 65 both.
- **Tag coverage:** 70 of the 272 schema tags have neither a page in `docs/tags` nor an entry in
  [removed-in-0.8.md](removed-in-0.8.md), as before.
- **Divergence list:** no change is known to stream T since the last status, when the maintainer hadn't
  reviewed a list yet.

## 2. Nothing an author can write is silently missing: gap

- **Silent values:** fractionInput.md, "what a reader types in an extend's box…": a `copyWithState` first
  shown after the reader typed is blank. Its marker names it. Routed to C3.
- **Properties and attributes:** `schema-gaps.txt` has 98 entries, as before.
- **Docs examples** (on the wasm of `7687fd9e7`): 4,936 of 4,936. Known failures are recorded for 8 pages.
  Three of the records had drifted and were re-recorded (`772baaa08`).
- **#4019's most common issues:** of the 50 with a nonzero count, 44 have a "Fixed on claude/cells-exit"
  comment. The other 6 (#5182, #5218, #3680, #5828, #5222 and #4886) work on cells on the wasm of
  `7687fd9e7`.

## 3. Every consumer on the core API: gap

- **Issues:** #2930 (UI strings through `@doenet/i18n`) and #2934 (porting the behavioural specs) closed on
  2026-12-29. #2868 (the prototype viewer becomes the viewer) is open.
- **Parity rows:** [CORE-REQUESTS.md](../../test-cypress/parity/CORE-REQUESTS.md) has 260 rows. Which are
  open wasn't rechecked in this pass; the last status had 7: 119, 120, 140, 187, 234, 259 and 260.
- **Parity lock** (CI on `799033a26`): 62 documents, 44 identical, no new difference, one recorded
  difference gone.
- **What a host receives:** on `ed13cdae2`, doenetml-worker passes 341 of 342, `test/events.test.ts` included, and
  doenetml-core 294 of 295. Both reds are one fault: the reason given when a drag is refused (5224814b6, #5802).
- **The other packages:** the prototype viewer 695 of 695 and doenetml-headless 56, with 2 expected
  failures (both on `772baaa08`); i18n 2,475 of 2,475 (`7687fd9e7`); PreTeXt parity 1,835 of 1,835
  (`772baaa08`). doenetml-to-pretext had one red on `5f52802bc`, a test whose document broke a newer rule,
  fixed in `c20d1026c`.
- **Native tests** (on `7687fd9e7`): 4,195 pass, none fails, 6 are ignored. fmt and clippy are clean.

## 4. Students' work is safe: fail

- **Reloads:** 17 marked cases name a failure at a reload, down from 25. One fails only there:
  fractionInput.md, "what is typed in a box and not entered is entered at a reload" (#5820).
- **Saving** (stream 7, 12-26, not re-run): the unmarked cases with steps keep every value through a save
  and reload after each step.
- **Clean slate:** decided on 2026-12-16. Nothing to check.

## 5. No known crash from author input: fail

- **Fuzzer:** it has failed on `main` every night from 12-20 to 12-31; the last clean run was 12-19. On
  12-31 (`094083628`, before the checkpoint `799033a26` reached `main`), `load_binary`, `load_and_tick` and
  `load_json` panic at `compile/stages/plan/copies.rs:1317`, and `math_text` passes. They are stream C4's.
  Two clean weeks are needed.
- **Reproducing:** the crash inputs exist only in the run's artifacts, which a cloud session can't
  download.

## 6. Not worse for students: pass

CI's Viewer Perf on `799033a26`, as the median of cells over JS across its documents:

| Measure | Cells / JS |
| --- | --- |
| First render | 0.31× |
| Drag | 0.02× |
| Key | 0.04× |
| Action | 1.00× |
| Enter | 0.93× |

Enter is slower than JS on 1 of its 3 documents. W's fuller evidence is in
[criterion-6.md](../../doenetml-prototype/docs/criterion-6.md), on `b05973408`.

## Speed of a load

CI's perf gate on `799033a26` is within every limit, the exact counts included.

## Size, for trimming after exit

On `7687fd9e7` the wasm was 10,063.4 kB raw and 2,743.3 kB brotli, over the old ceilings of 9,856.8 and
2,682.7 kB. The maintainer had authorized a raise, and `8cdb5b0ff` set the ceilings 5% over the tip's
10,074.8 and 2,746.9 kB. That is 322.5 kB raw over the last checkpoint measured (`07c918b1b`, 9,752.3 kB).
Which commits the growth came from is being measured.
