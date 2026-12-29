# Screening: the tests of `<paginator>` and `<paginatorControls>`

Where each of the JavaScript core's tests in `paginator.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`paginator.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/paginator.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests are screened against the [`<paginator>`](../paginator.md) and
[`<paginatorControls>`](../paginatorControls.md) specs. The controls' page and its count, which the
core sends the renderer, are its paginator's; no `renders` field has them.

## [`paginator.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/paginator.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 15 | Multiple sections in paginator | open: needs a format feature | `a renders field`, `paginator.pages: the answers on every page count in the score, and the work on a page is kept as the pages are turned, through a reload` | The pages turned by buttons, with the credit of the answers on each and a text input's value: the case. The controls' page and count wait on a field. | internal |
| 356 | Set page action ignores read only flag | open: pending a decision | #5504, `paginator.set-page: setPage goes to the page numbered, to the last or the first past an end, and nowhere for what is no whole number` | Turning a page in a read-only document, which INHERITANCE-1.4 doesn't allow by name. | internal |
| 438 | Paginator controls can handle bad paginator attribute | open: needs a format feature | `a renders field`, `paginatorControls.paginator: controls before or after their paginator leave it as it is, and controls that name no paginator, or something else, let the document render` | Controls that name a section: the document renders, as the case has it. That they show page 1 of 1 waits on a field. |  |
