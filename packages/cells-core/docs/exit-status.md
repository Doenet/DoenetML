# Exit status: where `claude/cells-exit` stands against the exit criteria

Measured 2026-12-23 against [exit-criteria.md](exit-criteria.md). Criteria 1
and 2 are counted from markers and re-checked separately; their sections
below are from `a845345e59`. Criteria 3 to 6, and the core's performance,
memory and determinism checks, were re-measured at 19:10 to 20:20 UTC on
the tip `7555f9aba` (stream 1's six-hourly re-check). CI has finished no
run of the branch since 12-22: every push cancels the last, so these are
local runs on the cloud container. This file is replaced at each re-check.

| Criterion                           | Status | In one line                                                                                                    |
| ----------------------------------- | ------ | -------------------------------------------------------------------------------------------------------------- |
| 1. The specification holds          | fail   | 4,406 cases; 1,404 carry a `cells` marker, 1,385 of them citing to-do issues, 18 a divergence (`a845345e59`)   |
| 3. Every consumer on the core API   | fail   | Behavioral specs (#2934) open; 181 parity rows, 117 fixed, about 59 open                                       |
| 4. Students' work is safe           | fail   | 4 cases reload to another document (#3611/#4099, #4433, #3786, #4125); 2 more don't reach the reload           |
| 5. No known crash from author input | fail   | 9 open "stops the core" issues; the nightly fuzzer failed its last 4 runs (`math_text`)                        |
| 6. Not worse for students           | pass   | Every measure within the 8 ms tolerance; prototype page 3.75 MB brotli, under the 4.00 MB budget (`2f7401d7c`) |
| Core performance gate               | pass   | Loads ≤ 1.07×, timed ticks ≤ 1.08× the merge base; every fixed budget met (`2f7401d7c`)                        |
| Long-session memory                 | pass   | 131 of 138 pages; no core leaves a byte behind (`2f7401d7c`)                                                   |
| Determinism on wasm32               | pass   | `determinism` and `symbolic_number` pass on wasm32                                                             |

## 1. The specification holds: fail

- **Cases:** 4,406 `yaml case` blocks in `docs/principles` and `docs/tags`.
- **Last full cells run:** 4,398 pass (with their markers) and 6 fail outright. The six are on the tip, not routed yet: CHOICES-2.5, PROPERTIES-2.2, TYPES-1.1, TYPES-2.2, TYPES-2.4 and `answer.text-list`.
- **Markers:** 1,404 cases carry a `cells` marker.
    - 1,385 cite an issue (to-do). These don't count toward the criterion.
    - 18 cite an ADR or a decision (divergences).
    - 1 has no ref.
- **Most-cited refs:** #3163 (91), #3015 (31), #2989 (28), #3178 (26), #3369 (26), #3367 (24), #3075 (24), #4120 (21), #3949 (18), #2983 (17), #4176 (16) and #3441 (16).
- **Tag coverage:** 110 tag pages for 272 author-facing schema tags.
    - 162 tags have neither a page of their own nor an entry in [removed-in-0.8.md](removed-in-0.8.md).
    - Some of these, such as the boolean and math operators, `subsection` and `exercise`, are covered on principle pages or grouped tag pages. The criterion asks for a page or a removal.
- **Divergence list:** there is no single list reviewed by the maintainer yet.
- **Biggest blockers:** the to-do markers, above all #3163 at 91 cases. After that, the uncovered tags.

## 3. Every consumer on the core API: fail

- **Viewer specs:** the prototype viewer's Cypress specs run on the cells core (#2933, closed). Porting the behavioral Cypress specs (#2934) is still open.
- **Viewer parity rows** (`packages/test-cypress/parity/CORE-REQUESTS.md`): 181 rows.
    - 117 fixed.
    - 1 divergence, and 4 withdrawn, closed or passing.
    - About 59 open: 19 assigned, 9 handed over, 2 parked, the rest partly fixed or waiting.
- **Other consumers:** unchanged since the last check.
    - The language server and PreTeXt export load documents through the API in their own tests.
    - Headless grading, printing, the docs site and the editor are unknown.
- **Biggest blockers:** #2934, the open parity rows, and an API test for each of the remaining consumers.

## 4. Students' work is safe: fail

Re-run on `7555f9aba`: the six cells cases whose markers name a line "after a save and reload".

- **The reload gives another document in 4 cases:**
    - actions.md "a prefill written as text takes newValue as a text…" (#3611, #4099): the text reloads as `abc`, was `zz`.
    - saving.md "an input disabled by an edit another input enters is entered too" (#4433): the input reloads disabled, and the saved state differs.
    - answer.md "a write can't raise the limit above the flag…" (#3678, #3786): `numAttemptsLeft` reloads as 1, was 2.
    - lineSegment.md "a drag writes back a vertical slope as Infinity…" (#4125): the endpoints reload blank.
- **2 more don't reach the reload:** choices.md "a case or option that copies one it is in is a cycle…" stops the core (#4595), and copies.md "copies of a repeatForSequence of answers…" (#3015, #4645) fails before its save.
- **Docs examples:** not re-run in this pass. At the last check all 2,452 cells docs tests and 228 known failures' round trips passed, and `knownFailures/roundTrip.ts` is still empty.
- **Clean slate:** decided (2026-12-16). Nothing to check.

## 5. No known crash from author input: fail

- **Open issues that stop the core:**
    - #3746: an answer holding a list math input and a selectMultiple choice input.
    - #4579: a list holding an atom from a nested repeat.
    - #4348: a `<sequence>` of about 254 or more values.
    - #4591: a copy of an answer holding a bare `<when>`.
    - #4595: an `<option copy>` of the option it sits in, through a nested `<select>`.
    - #3913: a reference to a list property, when the list is empty.
    - #4230: a drag of a slider bound to an entry of a list of maths.
    - #3939: a stack overflow isn't handled as a trap (the recursion it was found by is fixed, `e972f4401`).
    - Fuzzer findings #4213 (`math_text`), #3775 (`load_and_tick`) and #3776 (`load_json`).
- **Fuzzer:** the nightly `Cells core fuzz` on `main` failed on 12-20, 12-21, 12-22 and 12-23. On 12-23 only `math_text` failed; `load_binary`, `load_and_tick` and `load_json` passed. Its last clean runs were 12-18 and 12-19, against two clean weeks needed. It runs on `main`, not on this branch.
- **Biggest blockers:** the issues above, and getting the fuzzer back to green.

## 6. Not worse for students: pass

Re-measured 2026-12-24 at 00:30–01:30 UTC on the tip `2f7401d7c`. Source: benchmark run `2026-12-24-claude-cloud-2f7401d7c`: CI's eight documents, both viewers in one run on the cloud container, then `npm run viewer-check` (passes).

- **Medians of cells/JS** over 7 documents that loaded (5 comparable):

    | Measure      | Median cells/JS | Slower on |
    | ------------ | --------------- | --------- |
    | First render | 0.50×           | 0 of 7    |
    | Drag         | 0.03×           | 0 of 3    |
    | Key          | 0.04×           | 0 of 3    |
    | Action       | 0.96×           | 0 of 3    |
    | Enter        | 1.02×           | 2 of 3    |

- **Within tolerance:** homework `p12.ti` Enter 25 → 26 ms and `p3.mi` Enter 31 → 33 ms, inside the 8 ms tolerance. Each Enter is a median of 7 presses.
- **Bundle:** the cells prototype viewer page is 3.75 MB brotli, against the 4.00 MB budget (raised from 3.76 MB by the orchestrator, 40300e8653).
- **measures-of-spread** did not load on cells in this run ("core start failed": a `<median>` and a `<standardDeviation>` of a capped list, after 24fba700b, then a panic in 0ef35db6f's reference quoting). Fixed in 37d4a2703. Its dot plots, empty from a `<count>` of a module attribute's list reading 0, are fixed in 51681cb4a (a module's list attribute is a capped list), and its one error box, a `<searchSorted>` of a capped list, in fbd55c72d. On `227a80329` (run `2026-12-24-claude-cloud-227a80329`, one round) it is comparable: no error box, 2319 of the JS viewer's 2563 elements (90.5%), first render 2.7 s on cells against 11 s on JS (0.26×).
- **Caveats:** one shared-host run, one round. dot-plot-4 and venn aren't comparable: the cells viewer draws fewer elements or an error box the JS page lacks.

## The core's own checks

Re-measured 2026-12-24 on the tip `2f7401d7c`.

- **Performance gate** (`scripts/perf-gate.sh` against the merge base with `main`, `c1f245c33e`, 5 runs each): pass.
    - Loads 0.88–1.07× the base (the most, symbolic-1000); timed ticks 0.96–1.08× (the most, symrepeat-10000).
    - Scaling from 10k to 40k: loads 1.15 (depth) and 1.13 (refs) against 1.35; ticks 1.03 and 1.02 against 1.15.
    - Fixed budgets: `breadth-10000` peak heap 2,459 bytes per element against 2,590 (5% margin, after 9a83cb162); `refs-10000` 4,588 against 4,742 (3%); `refs-10000` load 331 ms against 500; ticks 0.08–0.60 ms against 4.
    - The exact counts match `perf-gate-counts/`.
- **Long-session memory** (`node scripts/wasm-memory.mjs --session --check`): pass. It starts at 2.94 MiB (47 pages) and ends at 131 of 138 pages. The keystrokes' text is as recorded, and no core leaves a byte behind.
- **Determinism on wasm32** (`cargo test -p cells-wasm --target wasm32-unknown-unknown --test determinism --test symbolic_number`): pass.
