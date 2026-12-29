# Screening: the `<solution>` tests

Where each of the JavaScript core's `<solution>` tests went, by the line it starts on, sorted into
the categories of the [README](../README.md#the-categories): a case in the tag spec,
[`solution.md`](../solution.md), or under a principle; a principle or a tag statement with no case
yet; the JavaScript core's internals; a duplicate of another test; or open, with why. A test that
checks several things is sorted by the part least covered, and the cases that check the rest are
named beside it. `src/test/principles/screening.test.ts` checks the record against the tests and
the spec files.

**Covers:**

- [`solution.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/solution.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests open and close solutions with the `revealSolution` and `closeSolution` actions, which a
case's `open` and `close` steps send. They read whether a solution's content is there by whether
its components exist, or through the solution's `activeChildren`, which isn't public; that the
content isn't created until it is first shown is a Tier 3 note of PLACEMENT-1.5, and what a reader
sees, the content not shown until the solution is opened, is PLACEMENT-1.5's. A case reads what the
document shows instead. How a host lets a reader open a solution (its `solutionDisplayMode` flag)
is the host's (PLACEMENT-1.5's exceptions); a case sets the flag in its `flags`, and
`solution.display-mode` states what each mode does. The last two tests read what the core sends the renderer, which is what
the document draws, and are sorted by it.

## [`solution.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/solution.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 51 | solution isn't created before opening | tag spec case | `solution.open: a solution opens and closes, and a reload keeps it open`, `PLACEMENT-1.5: a solution's content is not sent until revealed` | A solution's content isn't there until the solution is opened, then is: the first case shows it only once opened, and the second that it isn't sent before. That it isn't created is a Tier 3 note. |  |
| 74 | Can open solution in read only mode | open: unstated, checkable now | `INHERITANCE-1.4: read-only, a reader opens hints and a solution, and an action that only opens a hint acts; nothing else changes`, `solution.open: a solution opens and closes, and a reload keeps it open` | With the host's `readOnly` flag, a reader can still open a solution and see its content while the text input beside it refuses typing, which INHERITANCE-1.4 states and its case checks (the test reads the input's `disabled`; the case, that typing is refused). What stays open is the solution's `<title>`, whose text the test reads before and after opening: no statement gives a solution a title (`solution.open` states only the heading "Solution"). |  |
| 112 | empty solution | tag spec case | `solution.open: an empty solution opens and closes too` | A solution with no content opens and closes, and `$sol.open` follows (it once looped forever), which the case checks. |  |
| 149 | solution display mode = displayed | open: needs a format feature | `a renders field`, `solution.display-mode: with the displayed mode, a solution is open from the load, its content shown` | With the host's `solutionDisplayMode` `displayed`, a solution starts open, its content shown, which `solution.display-mode` states and the case checks. A click doesn't close it: the core sends the renderer that it can't be closed (`canBeClosed`), so the renderer offers no click, which `renders` doesn't read. The test also reads `$sol.open`, `true`; the cells core shows it as `0` (no statement says what it is in this mode). |  |
| 182 | solution display mode = none | tag statement, no case yet | `solution.display-mode`, `solution.display-mode: with the none mode, a solution's content is never shown` | With the host's `solutionDisplayMode` `none`, a solution is hidden and closed, and a click doesn't open it or show its content. `solution.display-mode` states that no solution is drawn and its content is never shown; the case checks the content not shown, but `shows` reads a closed solution and one not drawn alike, so that it isn't drawn has no case. The test also reads `$sol.hidden`, `true`, which the cells core doesn't have. |  |
| 222 | request solution view, solution display mode = buttonRequirePermission | open: another spec | `the host's permission to view a solution`, `PLACEMENT-1.5: a solution's content is not sent until revealed` | With `buttonRequirePermission`, a click asks the host (`requestSolutionView`) once per click, and the solution opens only if the host allows it; a close asks nothing. That is the host's permission, which a case can't give: it has no host callback, and no spec states it. That the content isn't there until opened is the case's. | PLACEMENT-1.5 |
| 319 | referenced solution | tag statement, no case yet | `solution.extend` | A solution shown again by `$sol` in another section: the reference is the solution again, as an extend is (REFERENCES-1.2). The test pins opening it opening the source too; decided on #3250, it opens and closes on its own (`solution.extend`), which the JavaScript core fails (#4132). No case checks a solution shown again by a bare reference. | internal |
| 351 | extended solution | open: pending a decision | #3384, `solution.extend: opening an extended solution leaves its source closed, and a reload keeps each`, `solution.extend: an extended solution shows its own paragraph after the source's, each reached through its name` | An extend of a solution with a paragraph of its own, which it shows after the source's (REFERENCES-1.6), each paragraph reached through the extend's name, `$sol2.p1` and `$sol2.p2` (the second case). The test pins opening the extend opening the source too; decided on #3250, an extended solution opens and closes on its own (`solution.extend`, REFERENCES-1.9, SAVING-2.2), which the JavaScript core fails (#4132; the first case). What a reference to a paragraph inside a closed solution shows waits on authors being asked (#3384): the test reads `""`, which the JavaScript core shows, while the cells core shows the paragraph's text. | internal |
| 422 | copied solution | principle, no case yet | `COPIES-1.1`, `COPIES-1.10` | A `copy` of a solution with a paragraph of its own: opening the copy shows its content and the paragraph after it (COPIES-1.10), and leaves the source closed; opening the source then shows its content. A copy is unlinked from its source (COPIES-1.1), its open state its own; no case checks it for a solution. | internal |
| 525 | extend section containing solution | open: pending a decision | #3384, `solution.extend: a solution in an extended section opens on its own`, `solution.extend: a paragraph in a solution in an extended section is reached through the extend's name` | The test at line 351 with the solution in a section that is extended: the test pins opening the extend's solution, `$sec2.sol`, opening the source's too. Decided on #3250, a solution shown again inside an extended container opens on its own, which the JavaScript core fails (#4132; the first case); its paragraph, once open, is reached as `$sec2.sol.p1` (the second). A reference to a paragraph inside a closed solution waits on #3384, as at line 351. | internal |
| 595 | copy section containing solution | principle, no case yet | `COPIES-1.1` | The test at line 422 with the solution in a section that is copied: opening the copy's solution leaves the source's closed, and opening the source's then opens it. | internal |
| 678 | a hidden solution is not sent to the renderer | principle, no case yet | `INHERITANCE-1.12`, `ATTRIBUTES-1.2: a hide that is one reference follows it` | A solution and a `<givenAnswer>` whose `hide` is a `<booleanInput>`: they are drawn, not drawn once it is checked, and drawn again when it is unchecked. A hidden component isn't drawn (INHERITANCE-1.12), and a `hide` that is one reference follows it (the case, for a paragraph); no case hides a solution. The test reads what the core sends the renderer. | internal |
| 719 | solution display mode none: solution is not sent to the renderer | tag statement, no case yet | `solution.display-mode`, `solution.display-mode: with the none mode, a solution's content is never shown` | With `solutionDisplayMode` `none`, the solution isn't drawn, only the paragraph beside it: the test reads what the core sends the renderer. `solution.display-mode` states it; the case shows only the paragraph, but `shows` reads a closed solution and one not drawn alike, so no case checks that it isn't drawn. Not the test at line 182, which reads the solution's `open` and `hidden`. | PLACEMENT-1.5, internal |
