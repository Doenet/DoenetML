# Screening: the tests of `<latex>`

Where each of the JavaScript core's tests in `latex.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`latex.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/latex.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests are screened against the [`<latex>`](../latex.md) spec.

## [`latex.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/latex.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 21 | text child without a latex state variable does not crash | tag spec case | `latex.value: a latex is its text and the LaTeX of the values in it, and shows it as characters` | A `<text>` in a `<latex>`. |  |
| 32 | $math.latex as a latex child renders the math as latex | tag spec case | `latex.value: a latex is its text and the LaTeX of the values in it, and shows it as characters` | A math's `latex` property in a `<latex>`. |  |
| 46 | $mathInput.latex as a latex child resolves without crashing | tag spec case | `latex.value: a latex is its text and the LaTeX of the values in it, and shows it as characters` | A math input's `latex` in a `<latex>`, which follows what is typed; the test asks only that it is a text. |  |
| 65 | full docs example renders without a worker error | tag spec case | `latex.value: a latex is its text and the LaTeX of the values in it, and shows it as characters` | The two before it together, as the docs page has them. |  |
| 99 | takes a value written into it to its one child | tag spec case | `latex.change: a text typed for a latex is its text, the value's in it or its own, through a reload` | The same four `<latex>`s and entries. |  |
