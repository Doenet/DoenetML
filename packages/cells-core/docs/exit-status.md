# Exit status: where `claude/cells-exit` stands against the exit criteria

Measured 2026-12-23 against [exit-criteria.md](exit-criteria.md), on the
`claude/cells-exit` tip (`a845345e59` and the merges after it). Criterion 2 is
re-checked separately. This file is replaced at each re-check.

| Criterion                          | Status  | In one line                                                                                         |
| ---------------------------------- | ------- | --------------------------------------------------------------------------------------------------- |
| 1. The specification holds         | fail    | 4,406 cases; 1,404 carry a `cells` marker, 1,385 of them citing to-do issues, 18 a divergence        |
| 3. Every consumer on the core API  | fail    | Prototype specs run on cells (#2933 closed); behavioral specs (#2934) open; 37 parity rows open      |
| 4. Students' work is safe          | unknown | The case runner's round trip fails on 11 marked cases; docs examples aren't round-tripped            |
| 5. No known crash from author input | fail    | 5 open "stops the core" issues and a panic in a spec case; the nightly fuzzer failed its last 3 runs |
| 6. Not worse for students          | pass    | Every measure no slower, within the 8 ms tolerance; prototype page 3.49 MB, under 3.52 MB budget     |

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
- **Viewer parity rows** (`packages/test-cypress/parity/CORE-REQUESTS.md`): 151 rows.
  - 113 fixed.
  - 1 divergence.
  - 37 open, some of them parked (row 68, for example).
- **Other consumers:**
  - The language server and PreTeXt export load documents through the API in their own tests (`lsp/test/cells-core.test.ts`, `pretextThroughApi.test.ts`).
  - Headless grading, printing, the docs site and the editor were not checked in this pass. They count as unknown.
- **Biggest blockers:** #2934, the 37 open parity rows, and an API test for each of the remaining consumers.

## 4. Students' work is safe: unknown

- **Cases:** the case runner saves and reloads at the end of every cells case. 11 markers still name a failure "after a save and reload".
  - #3462 (written list entries lost on reload) now holds on the tip. Its markers were retired in `83ef77edb5`.
  - Two `repeat.md` drag cases newly differ after the reload, in a point's `selectedStyle`. That's for stream 14.
- **Docs examples:** they aren't round-tripped, so this half of the check can't be measured yet.
- **Clean slate:** decided (2026-12-16). Nothing to check.

## 5. No known crash from author input: fail

- **Open issues that stop the core:**
  - #3746: an answer holding a list math input and a selectMultiple choice input.
  - #4579: a list holding an atom from a nested repeat.
  - #4348: a `<sequence>` of 254 or more values.
  - #4591: a copy of an answer holding a bare `<when>`.
  - #3939: a stack overflow isn't handled as a trap.
- **Not filed yet:** the case `lists.md` "a collected input is the input, not its value, by reference too" panics at `sym/engine.rs:1192` (index out of bounds) on load.
- **Fuzzer:** the nightly `Cells core fuzz` failed on 12-20, 12-21 and 12-22. Its last clean runs were 12-18 and 12-19, against two clean weeks needed.
- **Biggest blockers:** the six crashes above, and getting the fuzzer back to green.

## 6. Not worse for students: pass

Source: benchmark run `2026-12-23-claude-cloud-c0cff0ca` (`packages/benchmark/results/runs/…/viewers.md`, `budgets.md`).

- **Medians of cells/JS** over 26 documents (22 comparable):

  | Measure      | Median cells/JS | Slower on |
  | ------------ | --------------- | --------- |
  | First render | 0.45×           | 0 of 26   |
  | Drag         | 0.06×           | 1 of 5    |
  | Key          | 0.05×           | 0 of 12   |
  | Action       | 1.00×           | 7 of 15   |
  | Enter        | 0.98×           | 5 of 12   |

- **Within tolerance:** every slower measure is at most 2 ms behind, inside the 8 ms tolerance in `viewer-budgets.json`. Examples: homework Enter 28 → 30 ms; triangle-medians drag 1.4 → 1.5 ms.
- **Bundle:** the cells prototype viewer page is 3.49 MB brotli, against the 3.52 MB budget.
- **Caveats:**
  - One shared-host run.
  - `homework` misses the 100 ms first-render product budget on both viewers (cells 869 ms, JS 1.5 s). The criterion compares to the JS viewer, so this isn't a gate.
  - The Enter and action gaps should close before the tolerance drops to 0.
