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
core sends the renderer, are its paginator's; a case reads them with `renders` (`page`).

## [`paginator.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/paginator.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 15 | Multiple sections in paginator | tag spec case | `paginatorControls.page: the controls say the page and the number of pages, as the page is turned`, `paginator.pages: the answers on every page count in the score, and the work on a page is kept as the pages are turned, through a reload` | The pages turned by buttons, with the credit of the answers on each and a text input's value, and the controls' page and count: the cases. | internal |
| 356 | Set page action ignores read only flag | principle case | `INHERITANCE-1.4: read-only, a reader turns a paginator's pages, with its controls, a button or an action that something triggers, and a reload keeps the page`, `paginator.set-page: setPage goes to the page numbered, to the last or the first past an end, and nowhere for what is no whole number` | The pages turned in a read-only document. | internal |
| 438 | Paginator controls can handle bad paginator attribute | tag spec case | `paginatorControls.paginator: controls that name no paginator, or something else, are an error, and the rest renders` | Controls that name a section, which don't stop the document. The test has them at page 1 of 1; reversed on purpose: they are an error at the attribute (DIAGNOSTICS-2.8, #5557). |  |
