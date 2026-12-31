# Screening: the tests of a copy of an extend

Where each of the JavaScript core's tests in `copy_of_extend.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a
principle or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's
internals; a duplicate of another test; or open, with why. A test that checks several things is
sorted by the part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`copy_of_extend.test.ts`](../../../packages/doenetml-worker-javascript/src/test/copying/copy_of_extend.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here; tags written on a `describe` aren't read.

The tests are about COPIES-2.1, a copy of a reference pastes what the reference points to: a copy of
an extend keeps the references in what the extend names and holds the rest as it was when copied.
They read coordinates from the core's state, with the core holding them either of two ways, which is
its own; the cases read what the document shows.

## [`copy_of_extend.test.ts`](../../../packages/doenetml-worker-javascript/src/test/copying/copy_of_extend.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 58 | a point's coordinates read references, which the copy follows and writes | principle case | `COPIES-2.1: a copy of an extend of a point keeps the reference in its coordinates, which it follows and writes, and holds the other as it was when copied` | The source dragged, the input typed in, then the copy dragged. | COPIES-2.1 |
| 108 | a point with no references is copied as the value it has | principle case | `COPIES-2.1: a copy of an extend of a point written with numbers holds them, whichever of the two is dragged` | The source dragged. The case also drags the copy. |  |
| 131 | a vector's coordinates read references, which the copy follows and writes | principle case | `COPIES-2.1: a copy of an extend of a vector keeps the reference in its displacement, which it follows and writes, and holds the other as it was when copied` | The input typed in, the source dragged by its head, then the copy. | COPIES-2.1 |
| 180 | a copy of a linked copy of a vector builds, with the tail and head it has | principle case | `COPIES-2.1: a copy of an extend of a vector, written with its ends or its displacement, has its tail and head`, `COPIES-1.5: a copy of an entry of a sort of vectors is a vector with the entry's tail and head` | The copies of the two extends, and the copy of an entry of a sort. |  |
| 213 | a copy of a linked copy of a ray builds, with the endpoint and through point it has | principle case | `COPIES-2.1: a copy of an extend of a ray, written with an endpoint, a point it passes through or a direction, has its endpoint and that point` | The three ways a ray is written. |  |
| 244 | a copyWithState of a repeat of vectors and rays builds, with the values they were moved to | principle case | `COPIES-1.2: a copyWithState of a repeat of vectors and rays starts from the ends they were dragged to` | The vector dragged by each end, and the ray moved through points that extend its endpoint and the point it passes through, as no reader's drag of a ray moves its ends by different amounts; the test moves both ends of each at once. |  |
