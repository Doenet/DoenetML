# Exit status: where `claude/cells-exit` stands against the exit criteria

Measured 2026-12-28 against [exit-criteria.md](exit-criteria.md), at 14:50 to 16:00 UTC on `d65aece56`
unless a line names another commit. The runs are local, on a cloud container, on a fresh release wasm
built with binaryen 117, as CI's. On `d65aece56` CI's "Cells core" workflow is green (cargo and the perf
gate), as on the four tips before it; in its "CI" workflow every job is green except Cypress e2e-group3,
which fails only on the odesystem row of [known-tip-reds.md](known-tip-reds.md). Stream T (tip health)
replaces this file at each six-hourly re-check. Streams S and W measured what is marked with their letter,
on 12-26; those lines are carried over.

| Criterion | Status | In one line |
| --- | --- | --- |
| 1. The specification holds | fail | 6,605 cases; 823 carry a `cells` marker: 641 to do, 182 accepted divergences |
| 2. Nothing silently missing | gap | 152 schema gaps; 26 docs examples known to fail, 4,952 of 4,952 as recorded |
| 3. Every consumer on the core API | gap | #2930 and #2934 open; 11 of 249 parity rows open, 5 of them on the core |
| 4. Students' work is safe | fail | 83 marked cases fail at a reload, none of them only there |
| 5. No known crash from author input | fail | The nightly fuzzer on `main` failed its last 9 runs; 12-28 found 2 panics that are on the tip too |
| 6. Not worse for students | pass | CI's Viewer Perf on `d65aece56`: first render 0.32×, drag 0.02×, key 0.03× |
| The wasm's size | pass | 8,962.8 kB raw (97.7% of the ceiling), 2,441.7 kB brotli (95.2%) |
| Long-session memory | pass | CI's Checks job, which runs the session check, is green on `d65aece56` |
| Load time against the merge base | pass | CI's perf gate on `d65aece56`: 0.99 to 1.08 times (limit 1.2) |
| Exact counts of the core's work | pass | CI's perf gate on `d65aece56`: every count of the 16 cases equal |

## 1. The specification holds: fail

- **Cases:** 6,605 on each core. On cells 5,782 pass and 823 fail as marked; no unmarked failure and no
  unexpected pass. 9 drifts remain, the regressions listed in [known-tip-reds.md](known-tip-reds.md) since
  12-26, now owned by stream C1. The JavaScript core: 5,157 pass, 1,448 marked.
- **Markers:** 823, from 411 on 12-26. Most of the rise comes from the cases main added (5,485 to 6,605),
  not from regressions. The largest cause is #3949 (diagnostics at compile stage only, ADR 0013), with
  121 markers, all accepted divergences. `node scripts/cells-markers.mjs` gives the table.
- **Tag coverage:** 121 of the 272 schema tags have neither a page in `docs/tags` nor an entry in
  [removed-in-0.8.md](removed-in-0.8.md), from 142 on 12-25. [tags-without-a-page.md](tags-without-a-page.md)
  still counts 142.
- **Divergence list:** there is no single list reviewed by the maintainer yet.

## 2. Nothing an author can write is silently missing: gap

- **Properties and attributes:** `schema-gaps.txt` has 152 entries.
- **Docs examples:** 4,952 of 4,952 as recorded, with 26 known failures and no stale record. Since this
  tip, 6301b6b2 makes 6 orbitalDiagramInput examples pass.
- **Compared with JavaScript** (stream 19, on `e8e7183bd`, not re-run): 133 documents different in
  silence, 114 of them in what shows, not all judged.

## 3. Every consumer on the core API: gap

- **Parity rows:** 249 in [CORE-REQUESTS.md](../../test-cypress/parity/CORE-REQUESTS.md), 11 open by what
  each row says (P2's recount, which agrees with the row texts). 5 are on the core: 29, 44, 56, 68 and 187
  (54 is a refused divergence, decided in #4057 on 12-23). 4 are with P2: 119 and 120 (`<animateFromSequence>`) and 140 and 151 (the math parse layer).
  41 is with P1, and 234 waits on spec #4807. The other 18 whose status doesn't say "fixed" are passing,
  withdrawn, decided, not reproduced, or folded into another row.
- **Parity lock:** CI's job is green on `d65aece56`.
- **Issues:** #2930 (UI strings through `@doenet/i18n`), #2934 (porting the behavioural specs) and #2868
  (the prototype viewer becomes the viewer) are open; #2933, #2918 and #2919 are closed.
- **Other consumers** (P2, on `7268f4aff` with a fresh wasm): headless grading 99 passed and 2 failed as
  expected; the language server's cells-core tests 2/2 and lsp-tools' api-resolver-core 3/3; PreTeXt
  export 329/329; printing (print-api) 3/3; the editor (`prototype/editorViewer.cy.js`) 6/6; the docs site
  (docs-cypress examples on cells) 4/4.

## 4. Students' work is safe: fail

- **Reloads:** 83 marked cases name a failure at a reload, from 21 on 12-26 (new cases). None fails only
  there: each fails before its first reload too.
- **Rows:** CORE-REQUESTS rows 1, 43, 62 and 111 (criterion 4) are still only received; 63 and 64 pass.
- **Saving** (stream 7, 12-26, not re-run): the unmarked cases with steps keep every value through a save
  and reload after each step.
- **Clean slate:** decided (2026-12-16). Nothing to check.

## 5. No known crash from author input: fail

- **Fuzzer:** it has failed on `main` every night from 12-20 to 12-28; the last clean run was 12-19. On
  12-28: `load_and_tick` (#3775) and `load_binary` (#5127) panic at `plan/condition.rs` `refs[k]` (index out
  of bounds), and `load_json` (#3776) at `ir/math.rs` "a plan per reference". The same lines are on the
  tip. The `math_text` timeout (#4213) doesn't reproduce natively on the tip. Two clean weeks are needed.
- **Reproducing:** the crash inputs are only in the run's artifacts, which a cloud session can't download.
  Both panics are stream C4's; it says 6eb1fa03, on the tip but not in main, fixed the condition.rs one.

## 6. Not worse for students: pass

CI's Viewer Perf on `d65aece56`, the median of cells/JS over 8 documents: first render 0.32× (0 slower),
drag 0.02×, key 0.03×, action 1.00×, Enter 1.01× (2 of 3 slower, within noise). W's fuller evidence is in
[criterion-6.md](../../doenetml-prototype/docs/criterion-6.md), on `b05973408`.

## Speed of a load

- **Against the merge base** (`495fc8a6a`, CI on `d65aece56`): 0.99 to 1.08 times, and 1.00 to 1.01 for
  symbolic documents; 10k to 40k scaling 1.08 and 1.12 (limit 1.35). Peak heap per element 2,451 and
  4,572 bytes, under 2,590 and 4,742.
- **Exact counts:** equal to `perf-gate-counts/` in all 16 cases.
