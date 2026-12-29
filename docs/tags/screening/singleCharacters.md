# Screening: the tests of the tags that draw one character

Where each of the JavaScript core's tests in `singlecharactercomponents.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`singlecharactercomponents.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/singlecharactercomponents.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests are screened against the specs of the tags, [`<ndash>`](../ndash.md),
[`<mdash>`](../mdash.md), [`<nbsp>`](../nbsp.md), [`<ellipsis>`](../ellipsis.md) and
[`<lq>`](../lq.md), which states the other three quotation marks too.

## [`singlecharactercomponents.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/singlecharactercomponents.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 9 | dashes | tag spec case | `ndash.character: it draws an en dash`, `mdash.character: it draws an em dash` | Both dashes in a paragraph. |  |
| 24 | nbsp | tag spec case | `nbsp.character: it draws a no-break space` | The paragraph's text has the no-break space. |  |
| 38 | ellipsis | tag spec case | `ellipsis.character: it draws an ellipsis` | An ellipsis at the end of a paragraph. |  |
| 52 | unmatched quotes | tag spec case | `lq.characters: each draws its mark` | The four marks, in the paragraph's text too. |  |
