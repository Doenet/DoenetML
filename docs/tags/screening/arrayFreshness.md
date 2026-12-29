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
array are up to date. No case checks those. Each test also checks what a reader sees, and is sorted by
that.

## [`arrayFreshness.test.ts`](../../../packages/doenetml-worker-javascript/src/test/baseComponent/arrayFreshness.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 67 | the count of fresh keys matches the keys marked fresh, and values follow changes | principle case | `LISTS-2.2: a polyline through points a repeat makes from a value, and a spreadsheet's cells, follow the value as a drag or an input changes it`, `LISTS-2.2: a polyline whose vertices are a repeat of points follows it as it grows and shrinks, and one whose vertices are a collect moves the points collected` | A polyline and a spreadsheet's cells follow a value a drag and an input change, and the polyline follows the number of its points. The count of fresh entries, checked after each change, is the core's own. | internal |
| 140 | a key an array entry asks for outside the array's size is not counted | tag spec case | `function.global-extrema: a minimum gives way to a maximum, and comes back, as an input changes the function`, `function.global-extrema: the location and the value of each, and a blank for one there isn't` | The extrema of a function an input changes, and a blank for the one there isn't. The count of fresh entries in their arrays, whose definition the test replaces, is the core's own. | internal |
| 210 | invalidating an array entry by entry does not build its keys each time | principle case | `LISTS-2.2: a polyline through points a repeat makes from a value, and a spreadsheet's cells, follow the value as a drag or an input changes it` | A polyline follows a drag that changes the value its points are made from. How often the core lists the entries in the drag is its own. | internal |
| 247 | a key a definition returns outside the array's size is not counted | principle case | `LISTS-2.2: a polyline through points a repeat makes from a value, and a spreadsheet's cells, follow the value as a drag or an input changes it` | A polyline follows an input that changes the value its points are made from. The count of fresh entries, with one outside the array that the test's own definition returns, is the core's own. | internal |
