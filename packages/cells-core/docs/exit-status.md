# Exit status: where `claude/cells-exit` stands against the exit criteria

Measured on 2026-12-30 at 15:15 UTC against [exit-criteria.md](exit-criteria.md). It was due at 02:45 and
is late, because the maintainer paused all work from 00:30 to 13:20.
- The runs are Pass 46, on `a3e6824f2`; markers and rechecks are on `83cee54c2`. They ran locally on a
  fresh release wasm built with binaryen 117, as CI builds it.
- The parity lock ran on `054b65176` (not re-run since 12-29 08:40).
- CI evidence comes from the checkpoint `6e0d7bb9e` on `claude/cells-exit-ci`, because each next push
  cancels CI on the branch tip itself.

Stream T (tip health) replaces this file at each six-hourly re-check. Reds on the tip are in
[known-tip-reds.md](known-tip-reds.md).

| Criterion | Status | In one line |
| --- | --- | --- |
| 1. The specification holds | fail | 8,908 cases; 1,464 carry a `cells` marker (1,454 to do, 10 accepted divergences) |
| 2. Nothing silently missing | gap | 109 schema gaps; 12 docs examples known to fail, none failing otherwise |
| 3. Every consumer on the core API | gap | #2930 and #2934 open; 5 of 257 parity rows open, 1 of them on the core |
| 4. Students' work is safe | fail | 35 marked cases fail at a reload, none of them only there |
| 5. No known crash from author input | fail | The nightly fuzzer on `main` failed its last 11 runs (12-20 to 12-30); its panics are with stream C4 |
| 6. Not worse for students | pass | CI's Viewer Perf on `6e0d7bb9e`: first render 0.31×, drag 0.02×, key 0.04× |
| The wasm's size | pass | CI on `6e0d7bb9e`: 9,418.4 kB raw (95.6% of the raised ceiling), 2,563.6 kB brotli (95.6%) |
| Long-session memory | pass | CI's Checks job, which runs the session check, is green on `6e0d7bb9e` |
| Load time against the merge base | pass | CI's perf gate on `6e0d7bb9e`: 1.00 to 1.05 times (limit 1.2) |
| Exact counts of the core's work | pass | CI's perf gate on `6e0d7bb9e`: every count of the 16 cases equal |

## 1. The specification holds: fail

- **Cases** (Pass 46, on `a3e6824f2`): 27,687 tests in the principles directory pass, none fails.
  - On cells, on `5853a5ba5`: 2 unexpected passes lifted, 4 stale entries cleared (`83cee54c2`), and one
    drift from 48ad0eaaa re-recorded as the same gap.
  - The checkpoint's 2 odeSystem.md failures pass on the tip: d33ccf6b6 marks 3 odeSystem.md cases as
    accepted divergences (#5622), which want a maintainer's sign-off.
- **Markers:** 1,464 of 8,908 on `83cee54c2`; Pass 44 had 683 of 7,576 (the baseline after #5194 is
  740). The rise is the 1,332 cases main's spec merges added since (through #5610 and after). Accepted
  divergences went from 22 to 10. The JavaScript core has 2,989. `node scripts/cells-markers.mjs` gives
  the table.
- **Tag coverage:** 70 of the 272 schema tags have neither a page in `docs/tags` nor an entry in
  [removed-in-0.8.md](removed-in-0.8.md), down from 109.
- **Divergence list:** the maintainer hasn't reviewed a single list yet.

## 2. Nothing an author can write is silently missing: gap

- **Audit:** P1's audit (not re-run) found no silent gap and 11 loud core gaps, all assigned.
- **Properties and attributes:** `schema-gaps.txt` has 109 entries, down from 113.
- **Docs examples** (on `a3e6824f2`): 4,948 of 4,948. The cells known failures hold 12 records, down
  from 18.

## 3. Every consumer on the core API: gap

- **Parity rows:** [CORE-REQUESTS.md](../../test-cypress/parity/CORE-REQUESTS.md) has 257 rows. By what
  each row says, 5 are open:
  - On the core: 187 (partly fixed). Row 257 (an input's `anchor`) now reads done.
  - With the prototype team: 119 and 120 (`<animateFromSequence>`), and 140 (the math parse layer). Row
    151 passes under alpha.2 (stream I).
  - Waiting on spec #4807: 234.
- **Parity lock** (on `054b65176`): 62 documents, 47 identical, no new difference.
- **Issues:** #2930 (UI strings through `@doenet/i18n`), #2934 (porting the behavioural specs) and #2868
  (the prototype viewer becomes the viewer) are open.
- **What a host receives** (`doenetml-worker`, on `a3e6824f2`): `test/events.test.ts` 146 of 146 and
  `test/worker.test.ts` 87 of 87. An action returns an `Update`, and its click-time messages are
  Refusals in `Update.refusedRequests`. A `Diagnostic` is made only in the compile (guard test
  `made_only_in_the_compile::what_makes_a_diagnostic_is_the_compiles`).
- **Checkpoint CI:** on `6e0d7bb9e`, 30 jobs succeeded, 1 was skipped and Principle cases (both cores)
  failed (the odeSystem.md cases above). doenetml-core passes 292/292 and cargo 3,916/0 on `a3e6824f2`.

## 4. Students' work is safe: fail

- **Reloads:** 35 marked cases name a failure at a reload, up from 29 with the cases main added. None
  fails only there: each fails before its first reload too (checked at 29; the new ones not yet).
- **Saving** (stream 7, 12-26, not re-run): the unmarked cases with steps keep every value through a save
  and reload after each step.
- **Clean slate:** decided on 2026-12-16. Nothing to check.

## 5. No known crash from author input: fail

- **Fuzzer:** it has failed on `main` every night from 12-20 to 12-30; the last clean run was 12-19. On
  12-30 (`887ce3355`):
  - `load_and_tick` and `load_json` panic at `compile/stages/plan/copies.rs:1317`.
  - `load_binary` panics at `compile/read/reader.rs:353`.
  - `math_text` passes.

  The time-outs of 12-29 are gone; the panics are new lines. All are stream C4's. Two clean weeks are
  needed.
- **Reproducing:** the crash inputs exist only in the run's artifacts, which a cloud session can't
  download.

## 6. Not worse for students: pass

CI's Viewer Perf on `6e0d7bb9e`, as the median of cells over JS across 8 documents:

| Measure | Cells / JS | Slower |
| --- | --- | --- |
| First render | 0.31× | — |
| Drag | 0.02× | — |
| Key | 0.04× | — |
| Action | 1.00× | 1 of 3 |
| Enter | 1.01× | 2 of 3 |

Enter went from 0.90× to 1.01× and is now slower on 2 of the 3 documents; the report flags it (⚠).
W's fuller evidence is in [criterion-6.md](../../doenetml-prototype/docs/criterion-6.md), on
`b05973408`.

## Speed of a load

- **Against the merge base** (CI on `6e0d7bb9e`): 1.00 to 1.05 times for every case.
- **Exact counts:** equal to `perf-gate-counts/` in every one of the 16 cases.

## Size, for trimming after exit

On `6e0d7bb9e` the wasm is 9,418.4 kB raw and 2,563.6 kB brotli, as on `1933a2ab4` (+0.2 kB brotli); the
ceilings are 9,856.8 / 2,682.7 kB. Eager JavaScript is 4,822.3 kB raw (95.1%) and 1,124.1 kB brotli
(95.7%).
