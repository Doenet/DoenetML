# Exit status: where `claude/cells-exit` stands against the exit criteria

Measured on 2026-12-29 at 10:00 UTC against [exit-criteria.md](exit-criteria.md).
- The runs are Pass 40, on `2c864cb79`, which ran locally on a fresh release wasm built with binaryen 117, as CI builds it.
- The parity lock ran on `054b65176`.
- CI evidence comes from the checkpoint `d62a4af3f` on `claude/cells-exit-ci`, because each next push cancels CI on the branch tip itself.

Stream T (tip health) replaces this file at each six-hourly re-check. Reds on the tip are in
[known-tip-reds.md](known-tip-reds.md).

| Criterion | Status | In one line |
| --- | --- | --- |
| 1. The specification holds | fail | 7,045 cases; 670 carry a `cells` marker (646 to do, 24 accepted divergences) |
| 2. Nothing silently missing | gap | 113 schema gaps; 19 docs examples known to fail, and 2 new failures routed |
| 3. Every consumer on the core API | gap | #2930 and #2934 open; 7 of 256 parity rows open, 2 of them on the core |
| 4. Students' work is safe | fail | 27 marked cases fail at a reload, none of them only there |
| 5. No known crash from author input | fail | The nightly fuzzer on `main` failed its last 10 runs (12-20 to 12-29); its panics are with stream C4 |
| 6. Not worse for students | pass | CI's Viewer Perf on `d62a4af3f`: first render 0.31×, drag 0.02×, key 0.03× |
| The wasm's size | pass | CI on `d62a4af3f`: 9,241.9 kB raw (96.4% of the ceiling), 2,515.6 kB brotli (96.3%) |
| Long-session memory | pass | CI's Checks job, which runs the session check, is green on `d62a4af3f` |
| Load time against the merge base | pass | CI's perf gate on `d62a4af3f`: 0.98 to 1.09 times (limit 1.2) |
| Exact counts of the core's work | pass | CI's perf gate on `d62a4af3f`: every count of the 16 cases equal |

## 1. The specification holds: fail

- **Cases** (Pass 40, on `2c864cb79`): every test in the principles directory passes (24,665). On cells
  there was 1 unexpected pass and 5 drifts:
  - The unexpected pass (selectPrimeNumbers.md) and the stale entries in lists.md and names.md were
    cleared on `0474190a1`.
  - The 3 drifts in interaction.md and matrixInput.md are P2's (#5179).
- **Markers:** 670 of 7,045 on `2c864cb79`, down from 825 at Pass 39 (the baseline after #5194 is 740).
  24 are accepted divergences. The JavaScript core has 2,065. `node scripts/cells-markers.mjs` gives the
  table.
- **Tag coverage:** 114 of the 272 schema tags have neither a page in `docs/tags` nor an entry in
  [removed-in-0.8.md](removed-in-0.8.md), the same as at the last re-check.
- **Divergence list:** the maintainer hasn't reviewed a single list yet.

## 2. Nothing an author can write is silently missing: gap

- **Audit:** P1's audit (not re-run) found no silent gap and 11 loud core gaps, all assigned.
- **Properties and attributes:** `schema-gaps.txt` has 113 entries, down from 128.
- **Docs examples** (on `2c864cb79`): 4,949 of 4,951. The cells known failures hold 19 records. The 2
  failures are new load-time infos, routed:
  - `circle.mdx:200` comes from 6730af674 (#5180).
  - `updateValue.mdx:140` comes from 976e1d87e (#5179).

## 3. Every consumer on the core API: gap

- **Parity rows:** [CORE-REQUESTS.md](../../test-cypress/parity/CORE-REQUESTS.md) has 256 rows. By what
  each row says, 7 are open:
  - On the core: 187 and 250.
  - With P2 and the prototype team: 119 and 120 (`<animateFromSequence>`), and 140 and 151 (the math parse
    layer).
  - Waiting on spec #4807: 234.

  Row 252 is fixed in both halves; rows 253 to 256 are decided or fixed.
- **Parity lock** (on `054b65176`): 62 documents, 47 identical, no new difference. The legend document
  went back to 0.092% with d85f311e.
- **Issues:** #2930 (UI strings through `@doenet/i18n`), #2934 (porting the behavioural specs) and #2868
  (the prototype viewer becomes the viewer) are open.
- **What a host receives** (`doenetml-worker` `test/events.test.ts`, on `2c864cb79`): 146 of 146. Since
  step D (6e048606f), an action returns an `Update`, and its click-time messages are Refusals in
  `Update.refusedRequests`. A `Diagnostic` is made only in the compile (guard test
  `made_only_in_the_compile::what_makes_a_diagnostic_is_the_compiles`).
- **Checkpoint CI:** all green on `d62a4af3f` (31 succeeded, 1 skipped). doenetml-core passes 291/291 on
  `2c864cb79`.

## 4. Students' work is safe: fail

- **Reloads:** 27 marked cases name a failure at a reload, down from 43. None fails only there: each
  fails before its first reload too.
- **Saving** (stream 7, 12-26, not re-run): the unmarked cases with steps keep every value through a save
  and reload after each step.
- **Clean slate:** decided on 2026-12-16. Nothing to check.

## 5. No known crash from author input: fail

- **Fuzzer:** it has failed on `main` every night from 12-20 to 12-29; the last clean run was 12-19. On
  12-29 (`d31de6158`):
  - `load_and_tick` panics at `compile/read/reader.rs:343`.
  - `load_json` and `load_binary` time out on an input (32 s and 42 s; the limit is 30 s).
  - `math_text` passes.

  C4 says 6eb1fa03 fixed the 12-28 `plan/condition.rs` panic, but that commit is not in `main` yet. All
  are stream C4's. Two clean weeks are needed.
- **Reproducing:** the crash inputs exist only in the run's artifacts, which a cloud session can't
  download.

## 6. Not worse for students: pass

CI's Viewer Perf on `d62a4af3f`, as the median of cells over JS across 8 documents:

| Measure | Cells / JS | Slower |
| --- | --- | --- |
| First render | 0.31× | — |
| Drag | 0.02× | — |
| Key | 0.03× | — |
| Action | 1.00× | 1 of 3 |
| Enter | 0.90× | — |

W's fuller evidence is in [criterion-6.md](../../doenetml-prototype/docs/criterion-6.md), on
`b05973408`.

## Speed of a load

- **Against the merge base** (CI on `d62a4af3f`): 0.98 to 1.09 times for every case.
- **Exact counts:** equal to `perf-gate-counts/` in every one of the 16 cases.

## Size, for trimming after exit

On `d62a4af3f` the wasm is +107.1 kB raw and +28.6 kB brotli over `cf202c790` (9,134.8 / 2,487.0). Eager
JavaScript is 4,820.2 kB raw (98.1%) and 1,116.4 kB brotli (98.0%).
