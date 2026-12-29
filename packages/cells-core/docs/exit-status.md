# Exit status: where `claude/cells-exit` stands against the exit criteria

Measured 2026-12-28 against [exit-criteria.md](exit-criteria.md), at 20:00 to 21:30 UTC. The runs are on
`3d8663ac` (Pass 35, local, a fresh release wasm built with binaryen 117, as CI's), and the marker and
record counts are on the checkpoint `6ca87755f` (#5173, `claude/cells-exit-ci`), whose CI was still running. CI is from the checkpoint `f79f5e75d` (`claude/cells-exit-ci`, #5128),
where both "Cells core" and "CI" are green; CI on the branch tip itself is cancelled by each next push.
Stream T (tip health) replaces this file at each six-hourly re-check. Reds on the tip are in
[known-tip-reds.md](known-tip-reds.md).

| Criterion | Status | In one line |
| --- | --- | --- |
| 1. The specification holds | fail | 6,679 cases (main's #5148 included); 676 carry a `cells` marker: 480 to do, 196 accepted divergences |
| 2. Nothing silently missing | gap | 128 schema gaps; 20 docs examples known to fail, 4,946 of 4,946 as recorded |
| 3. Every consumer on the core API | gap | #2930 and #2934 open; 10 of 252 parity rows open, 4 of them on the core |
| 4. Students' work is safe | fail | 68 marked cases fail at a reload, none of them only there |
| 5. No known crash from author input | fail | The nightly fuzzer on `main` failed its last 9 runs; its 12-28 panics are with stream C4 |
| 6. Not worse for students | pass | CI's Viewer Perf on `f79f5e75d`: first render 0.32×, drag 0.02×, key 0.04× |
| The wasm's size | pass | CI on `f79f5e75d`: 8,964.0 kB raw (97.7% of the ceiling), 2,441.2 kB brotli (95.2%) |
| Long-session memory | pass | CI's Checks job, which runs the session check, is green on `f79f5e75d` |
| Load time against the merge base | pass | CI's perf gate on `f79f5e75d`: 1.00 to 1.07 times (limit 1.2) |
| Exact counts of the core's work | pass | CI's perf gate on `f79f5e75d`: every count of the 16 cases equal |

## 1. The specification holds: fail

- **Cases** (on `3d8663ac`, 6,605 then): on cells 5,942 pass and 663 fail as marked, with no unexpected
  pass and no drift. One test of the principles directory fails, `visibility.test.ts`'s Parsons order
  (0db3ca5f, routed). The JavaScript core: 1,466 markers on `8818b1e5`.
- **Markers:** 676 of 6,679 on the checkpoint `6ca87755f` (#5173, with main's #5148 cases), 675 on `8818b1e5`; from 823 of 6,607 at 16:00. 196 are accepted divergences, of
  which #3949 (diagnostics at compile stage only, ADR 0013) is the largest cause. `node
  scripts/cells-markers.mjs` gives the table.
- **Tag coverage:** 121 of the 272 schema tags have neither a page in `docs/tags` nor an entry in
  [removed-in-0.8.md](removed-in-0.8.md).
- **Divergence list:** there is no single list reviewed by the maintainer yet.

## 2. Nothing an author can write is silently missing: gap

- **Properties and attributes:** `schema-gaps.txt` has 128 entries, from 152.
- **Docs examples:** 4,946 of 4,946 as recorded on `3d8663ac`, with no stale record; 20 known failures on
  `8818b1e5`, from 26.
- **Compared with JavaScript** (stream 19, on `e8e7183bd`, not re-run): 133 documents different in
  silence, 114 of them in what shows, not all judged.

## 3. Every consumer on the core API: gap

- **Parity rows:** 252 in [CORE-REQUESTS.md](../../test-cypress/parity/CORE-REQUESTS.md), 10 open by what
  each row says. 4 are on the core: 29 and 187 (partly fixed), and 250 and 251 (new, open). 4 are with P2:
  119 and 120 (`<animateFromSequence>`) and 140 and 151 (the math parse layer). 41 is with P1, and 234
  waits on spec #4807. Since 16:00, 44 (the perf gate on time), 56 and 68 are fixed; 54 is a refused
  divergence (#4057).
- **Parity lock:** CI's job is green on `f79f5e75d`.
- **Issues:** #2930 (UI strings through `@doenet/i18n`), #2934 (porting the behavioural specs) and #2868
  (the prototype viewer becomes the viewer) are open; #2933, #2918 and #2919 are closed.
- **Other consumers** (P2, on `7268f4aff` with a fresh wasm): headless grading 99 passed and 2 failed as
  expected; the language server's cells-core tests 2/2 and lsp-tools' api-resolver-core 3/3; PreTeXt
  export 329/329; printing (print-api) 3/3; the editor (`prototype/editorViewer.cy.js`) 6/6; the docs site
  (docs-cypress examples on cells) 4/4.
- **What a host receives** (`doenetml-worker` `test/events.test.ts`, on `3d8663ac`): 145 of 146; the
  pretzel's response comes in the other order (29d5824a, routed).

## 4. Students' work is safe: fail

- **Reloads:** 68 marked cases name a failure at a reload, from 83 at 16:00. None fails only there: each
  fails before its first reload too.
- **Rows:** CORE-REQUESTS rows 1, 43, 62 and 111 (criterion 4) are still only received; 63 and 64 pass.
- **Saving** (stream 7, 12-26, not re-run): the unmarked cases with steps keep every value through a save
  and reload after each step.
- **Clean slate:** decided (2026-12-16). Nothing to check.

## 5. No known crash from author input: fail

- **Fuzzer:** it has failed on `main` every night from 12-20 to 12-28; the last clean run was 12-19. On
  12-28: `load_and_tick` (#3775) and `load_binary` (#5127) panic at `plan/condition.rs` `refs[k]`, and
  `load_json` (#3776) at `ir/math.rs` "a plan per reference". Both are stream C4's. C4 says 6eb1fa03, on
  the tip but not in `main`, fixed the condition.rs one. The `math_text` timeout (#4213) doesn't reproduce
  natively on the tip. Two clean weeks are needed; the next nightly is 12-29.
- **Reproducing:** the crash inputs are only in the run's artifacts, which a cloud session can't download.

## 6. Not worse for students: pass

CI's Viewer Perf on `f79f5e75d`, the median of cells/JS over 8 documents: first render 0.32× (0 slower),
drag 0.02×, key 0.04×, action 1.00×, Enter 0.83× (1 of 3 slower). W's fuller evidence is in
[criterion-6.md](../../doenetml-prototype/docs/criterion-6.md), on `b05973408`.

## Speed of a load

- **Against the merge base** (CI on `f79f5e75d`): 1.00 to 1.07 times for every case. On `d65aece56` it was
  0.99 to 1.08, with peak heap per element 2,451 and 4,572 bytes, under 2,590 and 4,742.
- **Exact counts:** equal to `perf-gate-counts/` in all 16 cases.
