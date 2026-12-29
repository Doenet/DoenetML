# Screening: the tests of the credit a periodic set earns

Where each of the JavaScript core's tests in `periodicSetEquality.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`periodicSetEquality.test.ts`](../../../packages/doenetml-worker-javascript/src/test/math/periodicSetEquality.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests call the core's function with no document. The credit it gives is the credit an answer earns,
which the case checks.

## [`periodicSetEquality.test.ts`](../../../packages/doenetml-worker-javascript/src/test/math/periodicSetEquality.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 28 | awards nothing for offsets that are not constants | tag spec case | `periodicSet.value: a list of numbers against a periodic set earns part of the credit, and letters and numbers that aren't real earn nothing` | Numbers of the set earn credit, letters nothing, one that would cancel (`x-x`) too. Letters earn nothing without `matchPartial` either. | internal |
| 50 | declines a covering piece whose offset has no real value | tag spec case | `periodicSet.value: a list of numbers against a periodic set earns part of the credit, and letters and numbers that aren't real earn nothing` | A set whose offset is the root of -4 earns nothing. | internal |
| 73 | still credits the constant prefix of a partly symbolic answer | tag spec case | `periodicSet.value: a list of numbers against a periodic set earns part of the credit, and letters and numbers that aren't real earn nothing` | A letter after a number of the set leaves the credit of the number. | internal |
