# Screening: the tests of `<page>`

Where each of the JavaScript core's tests in `page.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`page.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/page.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests are screened against the [`<page>`](../page.md) spec. They read which children a page
renders and whether a problem is an item of a list, which aren't public; `shows` and `renders` see
both.

## [`page.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/page.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 26 | problems each on a page in a problems list are its items | tag spec case | `page.transparent: in a problems, the problems on pages are items of its list, numbered with those beside the pages, in a cascade too`, `page.transparent: in a problems, the problems on pages, in a cascade too, are drawn as numbered items` | Each problem of a list on a page of its own. | internal |
| 81 | problems beside a page continue its numbering | tag spec case | `page.transparent: in a problems, the problems on pages are items of its list, numbered with those beside the pages, in a cascade too` | The case's first list. |  |
| 98 | sections on pages are numbered as if written beside each other | tag spec case | `page.transparent: sections on pages are numbered and headed with those beside the pages` | The test's three sections, beside one with a problem on a page. |  |
| 110 | a page outside a list does not make its sections list items | tag spec case | `page.transparent: sections on pages are numbered and headed with those beside the pages` | A problem on a page in a section is headed as a problem, not as an item of a list, and the page's `asList` is false. | internal |
| 139 | a page in a list renders only what the list renders | tag spec case | `page.transparent: a paragraph or a math beside the problems of a list isn't shown, on a page in the list too, and one on a page elsewhere is` | A paragraph on a page in a list isn't shown, and one on a page elsewhere is. | internal |
| 178 | a page in a cascade in a list is rendered, and its problems are items | tag spec case | `page.transparent: in a problems, the problems on pages are items of its list, numbered with those beside the pages, in a cascade too`, `page.transparent: in a problems, the problems on pages, in a cascade too, are drawn as numbered items` | Pages in a cascade in a list. | internal |
| 216 | a section is scored on the answers inside a page | tag spec case | `page.transparent: an answer on a page counts in the score of what holds the page` | The same document. | internal |
