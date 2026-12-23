# Exit status: where `claude/cells-exit` stands against the exit criteria

Measured 2026-12-23 against [exit-criteria.md](exit-criteria.md). Criteria 1
and 2 are counted from markers and re-checked separately; their sections
below are from `a845345e59`. Criteria 3 to 6, and the core's performance,
memory and determinism checks, were re-measured at 19:10 to 20:20 UTC on
the tip `7555f9aba` (stream 1's six-hourly re-check). CI has finished no
run of the branch since 12-22: every push cancels the last, so these are
local runs on the cloud container. This file is replaced at each re-check.

| Criterion                           | Status | In one line                                                                                                  |
| ----------------------------------- | ------ | ------------------------------------------------------------------------------------------------------------ |
| 1. The specification holds          | fail   | 4,406 cases; 1,404 carry a `cells` marker, 1,385 of them citing to-do issues, 18 a divergence (`a845345e59`) |
| 3. Every consumer on the core API   | fail   | Behavioral specs (#2934) open; 181 parity rows, 117 fixed, about 59 open                                     |
| 4. Students' work is safe           | fail   | 4 cases reload to another document (#3611/#4099, #4433, #3786, #4125); 2 more don't reach the reload         |
| 5. No known crash from author input | fail   | 9 open "stops the core" issues; the nightly fuzzer failed its last 4 runs (`math_text`)                      |
| 6. Not worse for students           | pass   | Every measure within the 8 ms tolerance; prototype page 3.72 MB brotli, under the 3.76 MB budget             |
| Core performance gate               | fail   | `coords-1000` load 1.24× the merge base (limit 1.2×); every fixed budget met                                 |
| Long-session memory                 | pass   | 130 of 138 pages; no core leaves a byte behind                                                               |
| Determinism on wasm32               | pass   | `determinism` and `symbolic_number` pass on wasm32                                                           |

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

Source: benchmark run `2026-12-23-claude-cloud-7555f9aba` (`packages/benchmark/results/runs/…`): CI's eight documents, both viewers in one run on the cloud container, then `npm run viewer-check` (passes).

- **Medians of cells/JS** over 8 documents (5 comparable):

    | Measure      | Median cells/JS | Slower on |
    | ------------ | --------------- | --------- |
    | First render | 0.39×           | 0 of 8    |
    | Drag         | 0.03×           | 0 of 3    |
    | Key          | 0.34×           | 0 of 3    |
    | Action       | 0.86×           | 0 of 3    |
    | Enter        | 0.88×           | 1 of 3    |

- **Within tolerance:** the one slower measure is homework `p12.ti` Enter, 24 → 28 ms, inside the 8 ms tolerance in `viewer-budgets.json`. Each key is now typed 7 times (7555f9aba), so an Enter is a median of 7 presses.
- **Bundle:** the cells prototype viewer page is 3.72 MB brotli, against the 3.76 MB budget (3.49 MB at the last check).
- **Caveats:**
    - One shared-host run, one round.
    - dot-plot-4, measures-of-spread and venn aren't comparable: the cells viewer draws an error box the JS page lacks.

## The core's own checks

- **Performance gate** (`scripts/perf-gate.sh` against the merge base with `main`, `6c7046cad6`, 5 runs each): fail.
    - `coords-1000` load is 19.6 → 24.3 ms, 1.24× (limit 1.2×). `refs-1000` is 1.19×, and `refs-10000` and `coords-10000` 1.16× and 1.15×. The cloud container's own noise on this comparison is up to 11%.
    - Every tick is within 1.08× (1.23× on `refs-1000`, under 0.05 ms, not compared).
    - Scaling from 10k to 40k: loads 1.15 (depth) and 1.12 (refs), against 1.35.
    - Fixed budgets are all met. `breadth-10000` peak heap is 2,588 bytes per element against 2,590, and `refs-10000` 4,649 against 4,742. `refs-10000` load is 353 ms against 500.
    - The exact counts match `perf-gate-counts/`.
- **Long-session memory** (`node scripts/wasm-memory.mjs --session --check`): pass. It starts at 2.88 MiB (46 pages) and ends at 130 of 138 pages. The keystrokes' text is as recorded, and no core leaves a byte behind.
- **Determinism on wasm32** (`cargo test -p cells-wasm --target wasm32-unknown-unknown --test determinism --test symbolic_number`): pass.
