# Screening: the tests of math values after a reload

Where each of the JavaScript core's tests in `essentialMathReload.test.ts` went, by the line it starts on,
sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals;
a duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`essentialMathReload.test.ts`](../../../packages/doenetml-worker-javascript/src/test/baseComponent/essentialMathReload.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here; tags written on a `describe` aren't read.

These tests are about a value saved as a bare math tree and restored as a math. Two read only
the core's classes and state; one moves a text in a PreFigure graph; the drag of a math, a number
or a text by its anchor, through a reload, is a SAVING-2.1 case (`graph.anchor`: one with an anchor
of its own stays there on a reload).

## [`essentialMathReload.test.ts`](../../../packages/doenetml-worker-javascript/src/test/baseComponent/essentialMathReload.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 22 | every essential state variable whose default is a math-expression has a set | JavaScript internals |  | It scans the core's component classes: every essential state variable whose default is a math-expression has a `set`. Nothing it reads is public. | internal |
| 86 | a dragged ${componentType} without an anchor attribute reloads its anchor as a math | open: needs a format feature | `a drag by one coordinate`, `SAVING-2.1: a math, a number or a text with no anchor written, dragged by its anchor, keeps it through a reload, and what reads the anchor reads it as a point` | A math, a number or a text in a graph with no `anchor` written, dragged by its anchor, saved and reloaded: its anchor is `(3,4)`, a point extended from it is there, and a math and a paragraph reading it show `(3, 4)`, which the case checks for each; then a move that gives only `y` keeps the reloaded `x`, which no step can send. The test also reads that the anchor is a math-expression, the core's internals. |  |
| 144 | a text moved through its anchor stays there in a PreFigure graph after a reload | open: another spec | `<prefigure>` | A text moved through its anchor stays there in a PreFigure graph after a reload: the test reads the PreFigure XML the graph makes, which belongs to a `<prefigure>` spec. |  |
| 178 | the desired vertices of a dragged ${componentType} reload as maths | JavaScript internals |  | The desired vertices of a dragged polygon and polyline reload as math-expressions: `desiredUnconstrainedVertices` and their class, neither public. | internal |
