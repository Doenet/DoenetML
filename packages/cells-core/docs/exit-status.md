# Exit status: where `claude/cells-exit` stands against the exit criteria

Measured on 2026-12-31 against [exit-criteria.md](exit-criteria.md).
- The runs are Pass 52, the full pass on `03074eef2`, run locally on a fresh release wasm built with
  binaryen 117, as CI builds it. [known-tip-reds.md](known-tip-reds.md) says what wasn't run.
- Marker counts are on `60234f5ab`.
- CI evidence comes from the checkpoint `799033a26` (#5888, now on `main`): 35 jobs succeeded, 1 was
  skipped, none failed. The next one, `0ae524491` (#5939), isn't merged: 4 of its jobs fail.

Stream T (tip health) replaces this file at each six-hourly re-check. Reds on the tip are in
[known-tip-reds.md](known-tip-reds.md).

| Criterion | Status | In one line |
| --- | --- | --- |
| 1. The specification holds | fail | 9,211 cases; 592 carry a `cells` marker (584 to do, 8 accepted divergences) |
| 2. Nothing silently missing | gap | 102 schema gaps; docs examples known to fail on 7 pages |
| 3. Every consumer on the core API | gap | #2868 open; 7 of 260 parity rows open when last checked (12-30) |
| 4. Students' work is safe | fail | 14 marked cases fail at a reload, none of them only there |
| 5. No known crash from author input | fail | The nightly fuzzer on `main` failed its last 12 runs (12-20 to 12-31); its panics are with stream C4 |
| 6. Not worse for students | pass | CI's Viewer Perf on `799033a26`: first render 0.31×, drag 0.02×, key 0.04×, Enter 0.93× |
| The wasm's size | pass, close to its ceilings | On `03074eef2`: 10,439.2 kB raw and 2,839.6 kB brotli, 98.7% and 98.5% of the ceilings then; since raised |
| Long-session memory | pass | CI's Checks job, which runs the session check, is green on `799033a26` |
| Load time against the merge base | pass | CI's perf gate on `799033a26`: within every limit |
| Exact counts of the core's work | pass | CI's perf gate on `799033a26`; not run locally in this pass |

## 1. The specification holds: fail

- **Cells cases:** on `03074eef2`, 9,209 of 9,209 pass their test, where a marked case passes by failing. Two
  drifts are held as regressions (choices.md and diagnostics.md, from #5401).
- **Other principle tests:** every file in the directory passes but `screening.test.ts`, whose record names tests
  that were renamed. The JavaScript core's spec cases were not run in this pass, nor its own suites
  (`test:group1` to `test:group4`); group4 fails on #5939.
- **Markers:** 592 of 9,211 on `60234f5ab`, down from 925 of 9,210 at the last status (the baseline after
  #5194 is 740). Accepted divergences: 8, as before. The JavaScript core has 3,067.
  `node scripts/cells-markers.mjs` gives the table.
- **What the markers were** (on `772baaa08`, not measured again since; 948 of them read by a script that
  compares each case's actual failures with what it expects): 543 are a document that renders or behaves wrongly, 340 only a missing,
  extra or misplaced diagnostic, and 65 both.
- **Tag coverage:** 70 of the 272 schema tags have neither a page in `docs/tags` nor an entry in
  [removed-in-0.8.md](removed-in-0.8.md), as before.
- **Divergence list:** no change is known to stream T since the last status, when the maintainer hadn't
  reviewed a list yet.

## 2. Nothing an author can write is silently missing: gap

- **Silent values:** none is known to stream T. The last one, a blank `copyWithState` in fractionInput.md, is
  fixed (`42da5f566`).
- **Properties and attributes:** `schema-gaps.txt` has 102 entries on `60234f5ab`. The 4 new ones are
  `rendered` on a group and a module, removed from the language (#5406).
- **Docs examples** (on `03074eef2`): 4,936 of 4,936 pass their test. Known failures are recorded for 7 pages;
  one record is gone, as its example passes (answer.mdx, #2991).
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
- **What a host receives** (on `03074eef2`): doenetml-worker passes 342 of 342, `test/events.test.ts` included, and
  doenetml-core 296 of 297. The one red was the generated part of the renderer protocol's document, written
  again in `b84a4e6cc`.
- **The other packages** (on `03074eef2`): the prototype viewer 716 of 716, doenetml-headless 56, with 2 expected
  failures; i18n 2,475 of 2,475; PreTeXt parity 1,838 of 1,838; doenetml-to-pretext 168, with 5 skipped.
- **Native tests** (on `03074eef2`): 4,368 pass, 1 fails (`answer.rs`, with D1) and 6 are ignored.

## 4. Students' work is safe: fail

- **Reloads** (on `60234f5ab`): 14 marked cases name a failure at a reload, down from 17. None fails only there.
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

On `03074eef2` the wasm is 10,439.2 kB raw and 2,839.6 kB brotli, 98.7% and 98.5% of the ceilings of 10,578.5 and
2,884.3 kB that `8cdb5b0ff` set. On `3ee8fc07b` it was 10,530.6 and 2,869.5 kB, 99.5% of both, and the maintainer agreed
to raise them to 5% over that: 11,057.2 and 3,013.0 kB. It has grown by 687 kB raw since `07c918b1b` (9,752.3 kB). Commits after
`03074eef2` take some off again, measured as shipped:

| Commit | Raw | Brotli |
| --- | --- | --- |
| `e4097c2f1`, the view's contracts as constant data | 5.0 kB | 2.8 kB |
| `58e567935`, an error's Debug as its message | 13.4 kB | 3.2 kB |
| `95e3b8e65`, Cargo's folder left out of panic messages | 4.9 kB | none |
| `a65e40fcf`, the last standard sorts | 10.1 kB | 0.8 kB |

`ba2e9336d` (an unused export removed) is not measured yet.

Compiling math-expressions, num-bigint, num-rational and serde_json at opt-level "z" would save 146.5 kB raw and
22.9 kB brotli, and slow the drags heavy in computation. In 8 interleaved rounds of `packages/benchmark`'s Node driver
on `03074eef2`, sir's drag took 25% longer (13.3 to 16.6 ms) and a chain of 1,000 symbolic expressions 13% (55 to
63 ms), slower in every round; loads didn't change measurably. Without math-expressions it saves only 12.1 and 1.8 kB.
