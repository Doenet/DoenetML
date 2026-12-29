# Exit status: where `claude/cells-exit` stands against the exit criteria

Measured on 2026-12-29 at 02:00 UTC against [exit-criteria.md](exit-criteria.md). The runs are Pass 37,
on `f8b4d26da`, which includes the ADR 0120 rename `b007dabf3`. Pass 37 ran locally on a fresh release
wasm, built with binaryen 117 as CI builds it. The marker counts are on `f2608ed70`. CI evidence comes from
the checkpoint `e90dd1cc2` on `claude/cells-exit-ci`, which was re-cut with main's #5161. CI on the branch
tip itself is cancelled by each next push. Stream T (tip health) replaces this file at each six-hourly
re-check. Reds on the tip are in [known-tip-reds.md](known-tip-reds.md).

| Criterion | Status | In one line |
| --- | --- | --- |
| 1. The specification holds | fail | 6,734 cases; 557 carry a `cells` marker (352 to do, 205 accepted divergences) |
| 2. Nothing silently missing | gap | P1's audit: no silent gap, 11 loud core gaps, each assigned. 128 schema gaps; 18 docs examples known to fail |
| 3. Every consumer on the core API | gap | #2930 and #2934 open; 8 of 253 parity rows open, 3 of them on the core |
| 4. Students' work is safe | fail | 43 marked cases fail at a reload, none of them only there |
| 5. No known crash from author input | fail | The nightly fuzzer on `main` failed its last 9 runs (12-20 to 12-28); its panics are with stream C4 |
| 6. Not worse for students | pass | CI's Viewer Perf on `e90dd1cc2`: first render 0.30×, drag 0.02×, key 0.03× |
| The wasm's size | pass | CI on `e90dd1cc2`: 9,134.8 kB raw (99.6% of the old ceiling), 2,487.0 kB brotli (97.0%); ae7efaacc raised the ceilings to 5% over that build |
| Long-session memory | pass | CI's Checks job, which runs the session check, is green on `e90dd1cc2` |
| Load time against the merge base | pass | CI's perf gate on `e90dd1cc2`: 0.97 to 1.05 times (limit 1.2) |
| Exact counts of the core's work | pass | CI's perf gate on `e90dd1cc2`: every count equal |

## 1. The specification holds: fail

- **Cases** (Pass 37, on `f8b4d26da`): on cells, 6,169 pass and 563 fail as marked, with no unexpected
  pass and no drift. Every test in the principles directory passes (23,693).
- **Markers:** 557 of 6,734 on `f2608ed70`, down from 676 of 6,679 at the last re-check (12-28, 21:30).
  205 are accepted divergences; #3949 (diagnostics at compile stage only, ADR 0013) is the largest cause,
  at 143. The JavaScript core has 1,529. `node scripts/cells-markers.mjs` gives the table.
- **Tag coverage:** 114 of the 272 schema tags have neither a page in `docs/tags` nor an entry in
  [removed-in-0.8.md](removed-in-0.8.md), down from 121.
- **Divergence list:** the maintainer hasn't reviewed a single list yet.

## 2. Nothing an author can write is silently missing: gap

- **Audit:** P1's audit finds no silent gap. It finds 11 loud core gaps, all assigned.
- **Properties and attributes:** `schema-gaps.txt` has 128 entries.
- **Docs examples:** 4,950 of 4,950 as recorded on `f8b4d26da`, with no stale record. 18 known failures,
  down from 20.

## 3. Every consumer on the core API: gap

- **Parity rows:** [CORE-REQUESTS.md](../../test-cypress/parity/CORE-REQUESTS.md) has 253 rows. By what
  each row says, 8 are open:
  - On the core: 187 and 250, plus 252, which P1 reopened.
  - With P2: 119 and 120 (`<animateFromSequence>`), and 140 and 151 (the math parse layer).
  - Waiting on spec #4807: 234.

  Row 41's prototype case passes now (9cb362ec1).
- **Parity lock:** CI's job is green on `e90dd1cc2`, with `matrixinput.cy.js:10` recorded as CI-only.
- **Issues:** #2930 (UI strings through `@doenet/i18n`), #2934 (porting the behavioural specs) and #2868
  (the prototype viewer becomes the viewer) are open.
- **What a host receives** (`doenetml-worker` `test/events.test.ts`, on `f8b4d26da`): 146 of 146.
- **Checkpoint CI:** on `e90dd1cc2`, two jobs were red, and both are fixed on the tip:
  - e2e-group1 failed only because a knownFailure now passes: answerTag.cy.js "integrated submit
    buttons". 9cb362ec1 made it an `it`.
  - Test Main failed on bridgeAsView's curve samples. 6a2d19ba8 fixed them; doenetml-core passes 288/288
    on `f8b4d26da`.

## 4. Students' work is safe: fail

- **Reloads:** 43 marked cases name a failure at a reload, down from 68. None fails only there: each
  fails before its first reload too.
- **Saving** (stream 7, 12-26, not re-run): the unmarked cases with steps keep every value through a save
  and reload after each step.
- **Clean slate:** decided on 2026-12-16. Nothing to check.

## 5. No known crash from author input: fail

- **Fuzzer:** it has failed on `main` every night from 12-20 to 12-28. The last clean run was 12-19.
  - On 12-28, `load_and_tick` (#3775) and `load_binary` (#5127) panic at `plan/condition.rs` `refs[k]`.
  - `load_json` (#3776) panics at `ir/math.rs` "a plan per reference".
  - Both panics are stream C4's. C4 says 6eb1fa03, which is on the tip but not in `main`, fixed the
    condition.rs one.

  Two clean weeks are needed. The 12-29 nightly runs at about 06:45 UTC and goes into the next re-check.
- **Reproducing:** the crash inputs exist only in the run's artifacts, which a cloud session can't
  download.

## 6. Not worse for students: pass

CI's Viewer Perf on `e90dd1cc2`, as the median of cells over JS across 8 documents:

| Measure | Cells / JS | Slower |
| --- | --- | --- |
| First render | 0.30× | — |
| Drag | 0.02× | — |
| Key | 0.03× | — |
| Action | 1.00× | 2 of 3 |
| Enter | 0.99× | — |

W's fuller evidence is in [criterion-6.md](../../doenetml-prototype/docs/criterion-6.md), on
`b05973408`.

## Speed of a load

- **Against the merge base** (CI on `e90dd1cc2`): 0.97 to 1.05 times for every case.
- **Exact counts:** equal to `perf-gate-counts/` in every case. On the earlier checkpoint `6ca87755f`
  they were about 96 to 128 bytes over; they were not re-recorded.
