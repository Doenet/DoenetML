# Screening: the tests of values computed only when they are read

Where each of the JavaScript core's tests in `lazyStateVariables.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`lazyStateVariables.test.ts`](../../../packages/doenetml-worker-javascript/src/test/baseComponent/lazyStateVariables.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The JavaScript core works out what a value depends on only when the value is first read. The first test
checks that, and a value it reads; the others that a reader sees no difference, which holds of both cores.

## [`lazyStateVariables.test.ts`](../../../packages/doenetml-worker-javascript/src/test/baseComponent/lazyStateVariables.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 15 | undemanded state variables have no dependency structures until first read | tag spec case | `function.extrema: extrema in order, their locations and their values`, `function.extrema: the extrema of a formula and of a function through points` | The number of maxima of a function given two. That no dependencies are recorded for a value until it is read is the core's own. | internal |
| 62 | inverse-setting a never-read variable of a never-rendered component works | principle case | `SAVING-2.1: a number in a setup takes what an updateValue writes, read by nothing or in a paragraph, and a reload keeps it` | The case's `n`. |  |
| 81 | saved state restores into variables of a never-rendered component | principle case | `SAVING-2.1: a number in a setup takes what an updateValue writes, read by nothing or in a paragraph, and a reload keeps it` | The case's `m`. |  |
| 123 | array entry of a never-rendered shadow list materializes on demand | principle case | `LISTS-1.2: an index into an extend of a list, both in a setup, is its entry` | The same document, with `<list>` for the deprecated `<mathList>`. |  |
