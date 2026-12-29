# Screening: the `<cobwebPolyline>` tests

Where each of the JavaScript core's `<cobwebPolyline>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in the tag spec,
[`cobwebPolyline.md`](../cobwebPolyline.md), or under a principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`cobwebpolyline.test.ts`](../../../packages/doenetml-worker-javascript/src/test/dynamicalsystem/cobwebpolyline.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

## [`cobwebpolyline.test.ts`](../../../packages/doenetml-worker-javascript/src/test/dynamicalsystem/cobwebpolyline.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 15 | logistic system | tag spec case | `cobwebPolyline.drag: the first vertex, from a point attracted to a grid, from an input, and from nothing`, `cobwebPolyline.vertices: a vertex added, placed, taken away and brought back is where it was left, after a reload too`, `cobwebPolyline.attraction: a cobweb built step by step, each vertex wrong, then near enough`, `cobwebPolyline.adjusted: three iterations required`, `cobwebPolyline.answer: a cobweb built, graded at each submission, its vertices the responses`, `cobwebPolyline.iterates: the iterates of a cobweb, right and wrong`, `cobwebPolyline.iterates: a table of the iterates, by a repeat in typeset math` | An activity: buttons add and take away vertices, a reader drags the last one, the initial point is a point attracted to a grid, a table shows the iterates, and an answer's credit is `fractionCorrectVerticesAdjusted`, its responses the vertices. The cases divide it. The test also has the answer still just submitted when the first vertex, the only one, is moved after a submission: nothing grades it (answer.just-submitted). | internal |
| 461 | handle bad initial point, lock to solution | tag spec case | `cobwebPolyline.lock: an initial point from an input that is empty, a number and a point`, `cobwebPolyline.lock: a drag leaves each vertex where it belongs, and iterates may grow without bound`, `cobwebPolyline.vertices: a hundred vertices` | With `lockToSolution`, an initial point from an input that is empty, then a number, then a point, whose iterates grow without bound. After an empty one the test has vertices of `NaN`; the case has blanks (VALUES-2.3, #3210). |  |
| 534 | a vertex with no numeric value is never marked correct | tag spec case | `cobwebPolyline.correct: a vertex with no numeric value is never right` | Two vertices left at `defaultPoint="(a,b)"` are not right, and one placed where it belongs is. |  |
| 567 | moved vertices are kept through a reload | tag spec case | `cobwebPolyline.drag: each vertex placed in turn is kept through a reload`, `cobwebPolyline.drag: the first vertex, from a point attracted to a grid, from an input, and from nothing` | Three vertices moved, the first with no `initialPoint` written, and kept by a reload. The test moves the three at once, which no reader can; the case adds and drags them one by one. |  |
