# Screening: the parsons tests

Where each of the JavaScript core's tests of `<parsons>` went, by the line it starts on, sorted
into the categories of the [README](../README.md#the-categories): a case in a tag spec or under a
principle; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`parsons.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/parsons.test.ts)

The last column is the tags each test carries: `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"), here the grading functions called
directly, the blocks' `<anyOrder>` groups or the order the blocks start in. The suite is frozen, so
a test's tags don't follow its category here. A test tagged `internal` that also checks something
public (`correct`, `partialCredit`, an answer's credit) is sorted by that.

The tests are screened against the [`<parsons>`](../parsons.md) spec. Most arrange blocks, which no
step does yet (`a step for <parsons>`): the cases check what holds before the reader places
anything, and those rows name the statement that states the rest. The grading functions called
directly are the rules `correct` and `partialCredit` follow, which a case reaches only through an
arrangement. The order the blocks start in is drawn by the renderer from what no `renders` field
describes (`a renders field`).

## [`parsons.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/parsons.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 38 | accepts the authored order | open: needs a format feature | `a step for <parsons>`, `parsons.correct` | The blocks in the order written, at their indents, are correct, by the grading function called directly. It is what `correct` is, which a case reaches only by arranging blocks. | internal |
| 41 | accepts anyOrder blocks swapped | open: needs a format feature | `a step for <parsons>`, `parsons.correct` | The blocks of an `<anyOrder>` in either order are correct. As at 38. | internal |
| 44 | rejects a missing block | open: needs a format feature | `a step for <parsons>`, `parsons.correct` | A solution without a needed block isn't correct. As at 38. | internal |
| 47 | rejects an included distractor | open: needs a format feature | `a step for <parsons>`, `parsons.correct` | A distractor in the solution makes it not correct. As at 38. | internal |
| 50 | rejects wrong order across segments | open: needs a format feature | `a step for <parsons>`, `parsons.correct` | Two blocks outside any `<anyOrder>` swapped aren't correct. As at 38. | internal |
| 53 | rejects an anyOrder group split by another block | open: needs a format feature | `a step for <parsons>`, `parsons.correct` | The blocks of an `<anyOrder>` with another block between them aren't correct. As at 38. | internal |
| 60 | rejects wrong indentation | open: needs a format feature | `a step for <parsons>`, `parsons.correct` | A block at the wrong indent isn't correct when indentation is graded. As at 38. | internal |
| 63 | ignores indentation when not graded | open: needs a format feature | `a step for <parsons>`, `parsons.correct` | Indents don't matter when indentation isn't graded. As at 38. | internal |
| 66 | is never correct when no block belongs in the solution | tag spec case | `parsons.correct: a problem with no needed block isn't correct, even with its solution column empty` | With only a distractor and an empty solution, it isn't correct: the case, which loads such a problem. The test calls the grading function directly. | internal |
| 80 | rejects duplicates and out-of-range indices | JavaScript internals |  | The grading function called with a block twice, or a place past the last block: an arrangement no reader can make, since the core refuses it before it is graded (291). | internal |
| 101 | is 1 exactly when correct | open: needs a format feature | `a step for <parsons>`, `parsons.partial-credit` | Partial credit is 1 for a correct solution, the `<anyOrder>` swapped too, by the function called directly. A case reaches it only by arranging blocks. | internal |
| 105 | is 0 for an empty solution | tag spec case | `parsons.correct: an answer submitted with an empty solution earns no credit, and keeps it at a reload`, `parsons.properties: the properties of a problem, written and by default` | Partial credit is 0 for an empty solution: both cases show `$p.partialCredit` as 0 before anything is placed. The test calls the function directly. | internal |
| 108 | counts the longest run of blocks in the right order | open: needs a format feature | `a step for <parsons>`, `parsons.partial-credit` | The longest run in a right order over the blocks needed, an `<anyOrder>` pair counting together. As at 101. | internal |
| 126 | gives credit for the blocks placed so far | open: needs a format feature | `a step for <parsons>`, `parsons.partial-credit` | Three of six blocks placed right earn half. As at 101. | internal |
| 133 | takes off a block for each distractor | open: needs a format feature | `a step for <parsons>`, `parsons.partial-credit` | Each distractor takes off a block, never below 0. As at 101. | internal |
| 140 | counts a block at the wrong indent as half | open: needs a format feature | `a step for <parsons>`, `parsons.partial-credit` | A block at the wrong indent counts half when indentation is graded, whole when it isn't. As at 101. | internal |
| 151 | splitting an anyOrder group is not full credit | open: needs a format feature | `a step for <parsons>`, `parsons.partial-credit` | An `<anyOrder>` split by another block earns 5 of 6. As at 101. | internal |
| 198 | tracks arrangement, correctness, and answer credit | open: needs a format feature | `a step for <parsons>`, `parsons.correct`, `parsons.properties: the properties of a problem, written and by default`, `parsons.reader: before the reader places a block, the solution column is empty` | The counts, graded indentation and an empty solution that isn't correct at load: the cases. Then an arrangement, correct with the `<anyOrder>` swapped and an answer's credit 1, and not at a wrong indent, which needs a step. The blocks' groups and the starting order are read from state that isn't public. | internal |
| 257 | partialCredit gives an answer partial credit | open: needs a format feature | `a step for <parsons>`, `parsons.partial-credit`, `parsons.correct: an answer submitted with an empty solution earns no credit, and keeps it at a reload` | Partial credit is 0 at load, the case; after arrangements an answer whose award's credit is `$p.partialCredit` earns 5/6, then 1, which needs a step. |  |
| 291 | ignores invalid arrangements | JavaScript internals |  | The core's `updateArrangement` refuses a block twice, a place out of range and rows and indents of different lengths, which no renderer sends: what the action takes is between the core and its renderer. |  |
| 327 | clamps indents to maxIndent | open: needs a format feature | `a step for <parsons>`, `parsons.reader`, `parsons.properties: the properties of a problem, written and by default` | `maxIndent` is one more than the largest indent written, the case; an indent past it is held at `maxIndent`, which needs a step (and a reader's renderer can't send one past it). |  |
| 345 | order only when no indent specified | open: needs a format feature | `a step for <parsons>`, `a renders field`, `parsons.correct`, `parsons.properties: the properties of a problem, written and by default` | With no block writing `indent`, indentation isn't graded, the case; with `shuffle="false"` the blocks start in the order written, which the renderer draws from what no `renders` field describes; and the needed blocks at any indents are correct, which needs a step. | internal |
| 377 | shuffle is deterministic for a variant | open: needs a format feature | `a renders field`, `parsons.order` | The blocks start in the same order in the same variant and in another in another. The order is sent only to the renderer, in what no `renders` field describes, and the JavaScript core has no property for it. | internal |
| 402 | restores arrangement from saved state | open: needs a format feature | `a step for <parsons>`, `parsons.saving` | An arrangement, rows and indents, survives a reload. It needs a step. |  |
| 426 | math and code blocks | open: needs a format feature | `a step for <parsons>`, `parsons.correct`, `parsons.blocks: a block's text, indent and distractor` | Blocks holding math and code are counted and graded, with no diagnostic. The case checks a block holding a tag, a `<number>`, read as text with no diagnostic; the grade needs a step. |  |
| 451 | length state variables drive feedback on submit | open: needs a format feature | `a step for <parsons>`, `parsons.correct`, `parsons.properties: the properties of a problem, written and by default` | `numBlocksNeeded`, `numBlocksInSolution`, `solutionTooShort` and `solutionTooLong` before anything is placed, the case; feedback with `updateWith` on the answer follows them only at a submission, after arrangements, which need a step. |  |
| 505 | horizontal layout ignores indentation | open: needs a format feature | `a step for <parsons>`, `parsons.correct`, `parsons.properties: the properties of a problem, written and by default`, `parsons.diagnostics: no needed block, one, indents in a horizontal problem, and a block outside a problem are warnings` | `layout` and `horizontalAlign`, read in any case, and indentation not graded in a horizontal problem, with a warning about the indent written: the cases. The needed blocks placed are correct, which needs a step. |  |
| 536 | authoring diagnostics | tag statement, no case yet | `parsons.diagnostics`, `parsons.diagnostics: no needed block, one, indents in a horizontal problem, and a block outside a problem are warnings`, `parsons.diagnostics: a child a problem doesn't take is a warning at the problem` | No needed block, one, a block outside a problem, a child the problem doesn't take, look-alike blocks side by side in an `<anyOrder>` being none, and a well-formed problem being silent: the cases. A distractor in an `<anyOrder>`, an indent past `maxIndent`, a nested `<anyOrder>`, a long block in a horizontal problem, an `<anyOrder>` of one block, an empty block and look-alike blocks are warnings, the statement; no case checks them, since a case checks where a warning is marked, and that is an open item. |  |
| 621 | blank rows are kept but ignored by grading | open: needs a format feature | `a step for <parsons>`, `parsons.reader`, `parsons.saving` | Empty rows between blocks are kept, those below the last dropped, ignored by the grade, and kept at a reload; an arrangement of too many rows is refused. The rows need a step, and the refusal is of what no renderer sends. | internal |
