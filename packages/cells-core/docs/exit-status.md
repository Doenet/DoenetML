# Exit status: where `claude/cells-exit` stands against the exit criteria

Measured on 2026-12-29 at 20:45 UTC against [exit-criteria.md](exit-criteria.md).
- The runs are Pass 44, on `9a9d83371`; markers and rechecks are on `636596a45`. They ran locally on a fresh release wasm built with binaryen 117, as CI builds it.
- The parity lock ran on `054b65176` (not re-run since 08:40).
- CI evidence comes from the checkpoint `1933a2ab4` on `claude/cells-exit-ci` (one Cypress group still running at 20:45), because each next push cancels CI on the branch tip itself.

Stream T (tip health) replaces this file at each six-hourly re-check. Reds on the tip are in
[known-tip-reds.md](known-tip-reds.md).

| Criterion | Status | In one line |
| --- | --- | --- |
| 1. The specification holds | fail | 7,576 cases; 683 carry a `cells` marker (664 to do, 19 accepted divergences) |
| 2. Nothing silently missing | gap | 113 schema gaps; 18 docs examples known to fail, none failing otherwise |
| 3. Every consumer on the core API | gap | #2930 and #2934 open; 7 of 257 parity rows open, 2 of them on the core |
| 4. Students' work is safe | fail | 29 marked cases fail at a reload, none of them only there |
| 5. No known crash from author input | fail | The nightly fuzzer on `main` failed its last 10 runs (12-20 to 12-29); its panics are with stream C4 |
| 6. Not worse for students | pass | CI's Viewer Perf on `1933a2ab4`: first render 0.31×, drag 0.02×, key 0.03× |
| The wasm's size | pass | CI on `1933a2ab4`: 9,418.4 kB raw (95.6% of the raised ceiling), 2,563.4 kB brotli (95.6%) |
| Long-session memory | pass | CI's Checks job, which runs the session check, is green on `1933a2ab4` |
| Load time against the merge base | pass | CI's perf gate on `1933a2ab4`: 0.99 to 1.04 times (limit 1.2) |
| Exact counts of the core's work | pass | CI's perf gate on `1933a2ab4`: every count of the 16 cases equal |

## 1. The specification holds: fail

- **Cases** (Pass 44, on `9a9d83371`): 26,322 tests in the principles directory pass and 3 fail.
  - The 2 numToSelect failures (C10's 2d1c00396 against main's #5479) pass on `636596a45`.
  - `runCase.test.ts` fails from P2's d6c68ce1e and is routed.
  - On cells: 20 unexpected passes and 8 drifts after main's #5479 merge. 19 passes are lifted and the
    drifts re-recorded, in `636596a45` and `e97aa8cc0`.
- **Markers:** 683 of 7,576 on `636596a45`; Pass 42 had 572 of 7,194 (the baseline after #5194 is 740).
  The rise is the 382 cases main added since. 19 are accepted divergences. The JavaScript core has 2,361.
  `node scripts/cells-markers.mjs` gives the table.
- **Tag coverage:** 109 of the 272 schema tags have neither a page in `docs/tags` nor an entry in
  [removed-in-0.8.md](removed-in-0.8.md), down from 114.
- **Divergence list:** the maintainer hasn't reviewed a single list yet.

## 2. Nothing an author can write is silently missing: gap

- **Audit:** P1's audit (not re-run) found no silent gap and 11 loud core gaps, all assigned.
- **Properties and attributes:** `schema-gaps.txt` has 113 entries, down from 128.
- **Docs examples** (on `9a9d83371`): 4,950 of 4,950. The cells known failures hold 18 records, down
  from 19 (C11's 9198f1fc).

## 3. Every consumer on the core API: gap

- **Parity rows:** [CORE-REQUESTS.md](../../test-cypress/parity/CORE-REQUESTS.md) has 257 rows. By what
  each row says, 7 are open:
  - On the core: 187 (partly fixed) and the new 257 (an input in a graph has no referenceable `anchor`).
  - With P2 and the prototype team: 119 and 120 (`<animateFromSequence>`), and 140 and 151 (the math parse
    layer).
  - Waiting on spec #4807: 234.
- **Parity lock** (on `054b65176`): 62 documents, 47 identical, no new difference. The legend document
  went back to 0.092% with d85f311e.
- **Issues:** #2930 (UI strings through `@doenet/i18n`), #2934 (porting the behavioural specs) and #2868
  (the prototype viewer becomes the viewer) are open.
- **What a host receives** (`doenetml-worker` `test/events.test.ts`, on `9a9d83371`): 146 of 146. The
  score report in `worker.test.ts` lost the extend's entry from d72f6442e (routed). Since
  step D (6e048606f), an action returns an `Update`, and its click-time messages are Refusals in
  `Update.refusedRequests`. A `Diagnostic` is made only in the compile (guard test
  `made_only_in_the_compile::what_makes_a_diagnostic_is_the_compiles`).
- **Checkpoint CI:** on `1933a2ab4`, 30 jobs succeeded, 1 was skipped and Cypress e2e-group3 was still
  running at 20:45. doenetml-core passes 292/292 on `9a9d83371`. Cargo on `636596a45`: 3,310/0 on the
  integration tests; the lib has 526 passes and 1 failure (the sort guard, from 81305ad7c, routed).

## 4. Students' work is safe: fail

- **Reloads:** 29 marked cases name a failure at a reload, down from 33. None fails only there: each
  fails before its first reload too.
- **Saving** (stream 7, 12-26, not re-run): the unmarked cases with steps keep every value through a save
  and reload after each step.
- **Clean slate:** decided on 2026-12-16. Nothing to check.

## 5. No known crash from author input: fail

- **Fuzzer:** it has failed on `main` every night from 12-20 to 12-29; the last clean run was 12-19. The
  12-30 run is due at about 06:45 UTC. On
  12-29 (`d31de6158`):
  - `load_and_tick` panics at `compile/read/reader.rs:343`.
  - `load_json` and `load_binary` time out on an input (32 s and 42 s; the limit is 30 s).
  - `math_text` passes.

  C4 says 6eb1fa03 fixed the 12-28 `plan/condition.rs` panic, but that commit is not in `main` yet. All
  are stream C4's. Two clean weeks are needed.
- **Reproducing:** the crash inputs exist only in the run's artifacts, which a cloud session can't
  download.

## 6. Not worse for students: pass

CI's Viewer Perf on `1933a2ab4`, as the median of cells over JS across 8 documents:

| Measure | Cells / JS | Slower |
| --- | --- | --- |
| First render | 0.31× | — |
| Drag | 0.02× | — |
| Key | 0.03× | — |
| Action | 1.00× | — |
| Enter | 0.90× | 1 of 3 |

W's fuller evidence is in [criterion-6.md](../../doenetml-prototype/docs/criterion-6.md), on
`b05973408`.

## Speed of a load

- **Against the merge base** (CI on `1933a2ab4`): 0.99 to 1.04 times for every case.
- **Exact counts:** equal to `perf-gate-counts/` in every one of the 16 cases.

## Size, for trimming after exit

On `1933a2ab4` the wasm is 9,418.4 kB raw and 2,563.4 kB brotli. That is +176.5 and +47.8 kB over `d62a4af3f` (9,241.9 / 2,515.6), and the ceilings were raised to 9,856.8 / 2,682.7 kB. Eager JavaScript is 4,822.3 kB raw (95.1%) and 1,124.2 kB brotli (95.8%).
