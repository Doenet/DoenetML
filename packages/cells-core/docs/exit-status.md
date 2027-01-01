# Exit status: where `claude/cells-exit` stands against the exit criteria

Measured on 2026-12-31 and 2027-01-01 against [exit-criteria.md](exit-criteria.md).
- The runs are Pass 53, the full pass on `7d56eb1ac`, run locally on a fresh release wasm built with
  binaryen 117, as CI builds it. [known-tip-reds.md](known-tip-reds.md) says what wasn't run.
- Marker counts are on `eddce6ccc`.
- CI evidence comes from the checkpoint #5939, merged to `main` as `a1112b638`: on `main`, 38 jobs
  succeeded, 3 were skipped, none failed.

Stream T (tip health) replaces this file at each six-hourly re-check. Reds on the tip are in
[known-tip-reds.md](known-tip-reds.md).

| Criterion | Status | In one line |
| --- | --- | --- |
| 1. The specification holds | fail | 9,212 cases; 417 carry a `cells` marker (409 to do, 8 accepted divergences) |
| 2. Nothing silently missing | gap | 102 schema gaps; docs examples known to fail on 5 pages |
| 3. Every consumer on the core API | gap | #2868 open; 7 of 260 parity rows open when last checked (12-30) |
| 4. Students' work is safe | fail | 10 marked cases fail at a reload, none of them only there |
| 5. No known crash from author input | fail | The nightly fuzzer on `main` failed its last 12 runs (12-20 to 12-31); its panics are with stream C4 |
| 6. Not worse for students | pass | CI's Viewer Perf on `a1112b638`: first render 0.31×, drag 0.50×, key 0.03×, Enter 0.87× |
| The wasm's size | pass | On `7d56eb1ac`: 10,594.4 kB raw and 2,887.0 kB brotli, 95.8% of both ceilings |
| Long-session memory | pass | On `7d56eb1ac`, and in CI on `a1112b638` |
| Load time against the merge base | pass, close to its limit | On `7d56eb1ac`, timed again on a quiet machine: 1.18× at worst, of 1.2× |
| Memory of a load | fail | On `7d56eb1ac`: over two budgets, from `1b0359972`, with stream C9 |
| Exact counts of the core's work | fail | On `7d56eb1ac`, mostly from `1b0359972`. CI's gate passes on `a1112b638` |

## 1. The specification holds: fail

- **Cells cases:** on `7d56eb1ac`, 9,209 of 9,209 pass their test, where a marked case passes by failing. On
  `f2afe3c14`, 9,210 of 9,210, with one drift held as a regression (references.md, with C11).
- **Other principle tests:** every file in the directory passes on `7d56eb1ac`.
- **The JavaScript core** (on `7d56eb1ac`): its spec cases pass, 9,209 of 9,209, and its own suites but one test,
  corrected since in `3a2903b8f`.
- **Markers:** 417 of 9,212 on `eddce6ccc`, down from 592 of 9,211 at the last status (the baseline after
  #5194 is 740). Accepted divergences: 8, as before. The JavaScript core has 3,069.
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
- **Properties and attributes:** `schema-gaps.txt` has 102 entries on `eddce6ccc`, as at the last status.
- **Docs examples:** 4,936 of 4,936 pass their test, on `7d56eb1ac` and on `f2afe3c14`. Known failures are
  recorded for 5 pages; math.mdx's record is gone, as its example passes (#3490).
- **#4019's most common issues:** of the 50 with a nonzero count, 44 have a "Fixed on claude/cells-exit"
  comment. The other 6 (#5182, #5218, #3680, #5828, #5222 and #4886) work on cells on the wasm of
  `7687fd9e7`.

## 3. Every consumer on the core API: gap

- **Issues:** #2930 (UI strings through `@doenet/i18n`) and #2934 (porting the behavioural specs) closed on
  2026-12-29. #2868 (the prototype viewer becomes the viewer) is open.
- **Parity rows:** [CORE-REQUESTS.md](../../test-cypress/parity/CORE-REQUESTS.md) has 260 rows. Which are
  open wasn't rechecked in this pass; the last status had 7: 119, 120, 140, 187, 234, 259 and 260.
- **Parity lock** (on `7d56eb1ac`): 62 documents, 44 identical; one new difference, which was a recorded one under
  another name, recorded again in `7d603a5e0`. CI's is green on `a1112b638`.
- **What a host receives** (on `7d56eb1ac`): doenetml-worker passes 342 of 342, `test/events.test.ts` included;
  doenetml-core 297 of 299 and doenetml-headless 54 of 56, with 2 expected failures. Their four reds are one fault, the
  path of an answer in a repeat's group, mended in `7e9d83c09` and not run again yet.
- **The other packages** (on `7d56eb1ac`): the prototype viewer 737 of 737; i18n 2,475 of 2,475;
  doenetml-to-pretext 168, with 5 skipped.
- **Native tests** (on `7d56eb1ac`): 4,538 pass, none fails and 6 are ignored.

## 4. Students' work is safe: fail

- **Reloads** (on `eddce6ccc`): 10 marked cases name a failure at a reload, down from 14. None fails only there.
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

CI's Viewer Perf on `a1112b638`, as the median of cells over JS across its documents:

| Measure | Cells / JS |
| --- | --- |
| First render | 0.31× |
| Drag | 0.50× |
| Key | 0.03× |
| Action | 1.00× |
| Enter | 0.87× |

Enter is slower than JS on 1 of its 3 documents. W's fuller evidence is in
[criterion-6.md](../../doenetml-prototype/docs/criterion-6.md), on `b05973408`.

## Speed of a load

On `7d56eb1ac`, in five rounds on a quiet machine against `13012ba71`, every load and tick is within its limit; the
slowest load is refs-40000's, 1.18× of 1.2×. Loads take 8 to 14% more memory at their peak in most cases, over the budget
in two: breadth-10000 at 2,727 bytes an element of 2,590, and refs-10000 at 5,477 of 4,892. It comes from
`1b0359972`. By the orchestrator's decision neither the counts are re-recorded nor the budgets raised.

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

On `7d56eb1ac`, with all of these, it is 10,594.4 and 2,887.0 kB, 95.8% of both ceilings.
`ba2e9336d` (an unused export removed) is not measured by itself.

Compiling math-expressions, num-bigint, num-rational and serde_json at opt-level "z" would save 146.5 kB raw and
22.9 kB brotli, and slow the drags heavy in computation. In 8 interleaved rounds of `packages/benchmark`'s Node driver
on `03074eef2`, sir's drag took 25% longer (13.3 to 16.6 ms) and a chain of 1,000 symbolic expressions 13% (55 to
63 ms), slower in every round; loads didn't change measurably. Without math-expressions it saves only 12.1 and 1.8 kB.
