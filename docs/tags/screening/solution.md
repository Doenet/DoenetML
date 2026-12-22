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
is the host's (PLACEMENT-1.5's exceptions); a case sets the flag in its `flags`, but no statement
says what each mode does. The last two tests read what the core sends the renderer, which is what
the document draws, and are sorted by it.

## [`solution.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/solution.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 51 | solution isn't created before opening | tag spec case | `solution.open: a solution opens and closes, and a reload keeps it open`, `PLACEMENT-1.5: a solution's content is not sent until revealed` | A solution's content isn't there until the solution is opened, then is: the first case shows it only once opened, and the second that it isn't sent before. That it isn't created is a Tier 3 note. |  |
| 74 | Can open solution in read only mode | open: unstated, checkable now | `solution.open: a solution opens and closes, and a reload keeps it open` | With the host's `readOnly` flag, which disables the text input beside it, a reader can still open a solution and see its content. No statement says what `readOnly` leaves the reader; a case sets it in its `flags`. The test also reads the text of the solution's `<title>`, which the solution spec doesn't state. |  |
| 112 | empty solution | tag statement, no case yet | `solution.open`, `solution.open: the open property says whether it is open` | A solution with no content opens and closes, and `$sol.open` follows (it once looped forever). `solution.open` states it of any solution; its cases give the solution content (the second checks `$sol.open`). |  |
| 149 | solution display mode = displayed | open: unstated, checkable now | `solution.open: a solution opens and closes, and a reload keeps it open` | With the host's `solutionDisplayMode` `displayed`, a solution starts open, its content shown, and a click doesn't close it. The mode is the host's (PLACEMENT-1.5), and no statement says what it does; a case sets it in its `flags`. |  |
| 182 | solution display mode = none | open: unstated, checkable now | `PLACEMENT-1.5: a solution's content is not sent until revealed` | With the host's `solutionDisplayMode` `none`, a solution is hidden, closed, and a click doesn't open it or show its content. Unstated, as at line 149. |  |
| 222 | request solution view, solution display mode = buttonRequirePermission | open: another spec | `the host's permission to view a solution`, `PLACEMENT-1.5: a solution's content is not sent until revealed` | With `buttonRequirePermission`, a click asks the host (`requestSolutionView`) once per click, and the solution opens only if the host allows it; a close asks nothing. That is the host's permission, which a case can't give: it has no host callback, and no spec states it. That the content isn't there until opened is the case's. | PLACEMENT-1.5 |
| 319 | referenced solution | principle, no case yet | `SAVING-2.2` | A solution shown again by `$sol` in another section: opening the reference opens the source too, and both show the content. A reference that is the same component again shares its source's state (SAVING-2.2); no case opens a solution through a reference. The test reads the content through `activeChildren`. | internal |
| 351 | extended solution | principle, no case yet | `SAVING-2.2`, `REFERENCES-1.6` | An extend of a solution with a paragraph of its own: opening the extend opens the source too, the extend showing the source's paragraph and then its own (REFERENCES-1.6), and the paragraphs are reached through each one's name. That the extend shares the source's `open` is SAVING-2.2's rule, which no case checks for a solution; a hint's extend keeps its `open` for itself (the exception SAVING-2.2 states; `hint.md`'s record, line 103). | internal |
| 422 | copied solution | principle, no case yet | `COPIES-1.1`, `COPIES-1.10` | A `copy` of a solution with a paragraph of its own: opening the copy shows its content and the paragraph after it (COPIES-1.10), and leaves the source closed; opening the source then shows its content. A copy is unlinked from its source (COPIES-1.1), its open state its own; no case checks it for a solution. | internal |
| 525 | extend section containing solution | principle, no case yet | `SAVING-2.2` | The test at line 351 with the solution in a section that is extended: opening the extend's solution, `$sec2.sol`, opens the source's too. | internal |
| 595 | copy section containing solution | principle, no case yet | `COPIES-1.1` | The test at line 422 with the solution in a section that is copied: opening the copy's solution leaves the source's closed, and opening the source's then opens it. | internal |
| 678 | a hidden solution is not sent to the renderer | principle, no case yet | `INHERITANCE-1.12`, `ATTRIBUTES-1.2: a hide that is one reference follows it` | A solution and a `<givenAnswer>` whose `hide` is a `<booleanInput>`: they are drawn, not drawn once it is checked, and drawn again when it is unchecked. A hidden component isn't drawn (INHERITANCE-1.12), and a `hide` that is one reference follows it (the case, for a paragraph); no case hides a solution. The test reads what the core sends the renderer. | internal |
| 719 | solution display mode none: solution is not sent to the renderer | duplicate | `182: solution display mode = none` | With `solutionDisplayMode` `none`, the solution isn't drawn, only the paragraph beside it: the test at line 182 reads the same through the solution's `hidden`. | PLACEMENT-1.5, internal |
