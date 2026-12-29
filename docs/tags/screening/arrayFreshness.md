# Screening: the tests of how the JavaScript core counts an array's fresh entries

Where each of the JavaScript core's tests in `arrayFreshness.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`arrayFreshness.test.ts`](../../../packages/doenetml-worker-javascript/src/test/baseComponent/arrayFreshness.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests load documents, and read or replace the JavaScript core's own records of which entries of an
array are up to date. The values they check on the way are named where a case has them.

## [`arrayFreshness.test.ts`](../../../packages/doenetml-worker-javascript/src/test/baseComponent/arrayFreshness.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 67 | the count of fresh keys matches the keys marked fresh, and values follow changes | JavaScript internals | `LISTS-2.2: a polyline whose vertices are a repeat of points follows it as it grows and shrinks, and one whose vertices are a collect moves the points collected` | The count of fresh entries after each change. That the polyline follows its points, and their number, is the case's. | internal |
| 140 | a key an array entry asks for outside the array's size is not counted | JavaScript internals |  | The same for the arrays of a function's global extrema, whose definition the test replaces. | internal |
| 210 | invalidating an array entry by entry does not build its keys each time | JavaScript internals |  | How often the entries are listed in one drag. | internal |
| 247 | a key a definition returns outside the array's size is not counted | JavaScript internals |  | The same for an entry outside the array, which the test's own definition returns. | internal |
