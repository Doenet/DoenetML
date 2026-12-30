# Screening: the tests of the words of tables, figures and pagination controls in the document's language

Where each of the JavaScript core's tests in `containerWordsLocale.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`containerWordsLocale.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/containerWordsLocale.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests are screened against `document.language` and the specs of [`<table>`](../table.md) and
[`<figure>`](../figure.md). Several read the `tableNamePrefix` and `figureNamePrefix` the core sends
the renderer; a case reads the name drawn. The controls'
"Page 1 of 3" is sent to the renderer, and `renders` has no field for it.

## [`containerWordsLocale.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/containerWordsLocale.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 46 | renders English by default | tag spec case | `table.number: tables are numbered in order, with a figure between them taking its place in the count`, `table.number-false: an unnumbered table draws Table, with a colon before a title, and the next table takes its number` | The names of two numbered tables and one with `number="false"`, in English. |  |
| 54 | renders the document's words when it declares a language | tag spec case | `table.number: a name drawn is in the page's language, with a colon before a title, and the name read has none` | The same in Spanish. |  |
| 62 | leaves the enumeration alone, which is the number and not the name | tag spec case | `table.number: a name drawn is in the page's language, with a colon before a title, and the name read has none`, `table.number: the name is in the document's language, and the number isn't` | The number alone is the same in Spanish. |  |
| 81 | ends the renderer's prefix with it when a title follows | tag spec case | `table.title: a titled table draws its name, a colon and its title, and one with no title its name alone`, `table.number-false: an unnumbered table draws Table, with a colon before a title, and the next table takes its number` | A colon and a space between the name drawn and a title, for a table with no number too. | internal |
| 91 | leaves the prefix bare when nothing follows | tag spec case | `table.title: a titled table draws its name, a colon and its title, and one with no title its name alone` | A table with no title draws its name alone. | internal |
| 101 | comes from the document's catalog, not from the renderer | tag spec case | `table.number: a name drawn is in the page's language, with a colon before a title, and the name read has none` | The name drawn before a title in Spanish. | internal |
| 111 | stays out of the name an author and a cross-reference read | tag spec case | `table.number: a name drawn is in the page's language, with a colon before a title, and the name read has none` | `$t.tableName` has no colon, though the name drawn has. |  |
| 129 | renders English by default | tag spec case | `figure.name: a figure's number and name are properties`, `figure.name: a figure with number="false" is named Figure, with a colon before a caption, and takes no number` | The names of numbered figures and one with `number="false"`, in English. |  |
| 137 | renders the document's words when it declares a language | tag spec case | `figure.name: the name is in the document's language, and the number isn't` | The same in Spanish. |  |
| 152 | ends the renderer's prefix with it when a caption follows | tag spec case | `figure.caption: a figure draws its content and then its caption` | A colon and a space between the name drawn and a caption, and none without one. | internal |
| 166 | comes from the document's catalog, not from the renderer | tag spec case | `figure.name: the name is in the document's language, and the number isn't` | The name drawn before a caption in Spanish. | internal |
| 181 | stays out of the name an author and a cross-reference read | tag spec case | `figure.name: the name is in the document's language, and the number isn't` | `$f.figureName` has no colon, though the name drawn has. |  |
| 219 | renders English by default | tag spec case | `paginatorControls.page: the controls say the page and the number of pages, as the page is turned`, `paginatorControls.labels: the labels read back as written, and by default` | The controls' three labels in English, and the page and how many there are. The words around the numbers, in the document's language, no field reads: the cells core's viewer writes them. | internal |
| 228 | renders the document's words when it declares a language | tag spec case | `paginatorControls.page: the controls say the page and the number of pages, as the page is turned`, `paginatorControls.labels: labels not written are in the document's language, and those written stay as they are` | The same in Spanish. The words around the numbers, in the document's language, no field reads: the cells core's viewer writes them. | internal |
| 241 | passes authored labels through verbatim, in every language | tag spec case | `paginatorControls.labels: labels not written are in the document's language, and those written stay as they are`, `paginatorControls.labels: the labels read back as written, and by default` | The controls' labels as written, in English and in Spanish. |  |
| 262 | passes an authored label through even when it is the English default | tag spec case | `paginatorControls.labels: labels not written are in the document's language, and those written stay as they are` | A label written as "Next" stays so in Spanish. |  |
| 275 | keeps the whole page status in one language, around the author's own word | tag spec case | `paginatorControls.page: the controls say the page and the number of pages, as the page is turned`, `paginatorControls.labels: labels not written are in the document's language, and those written stay as they are` | A `pageLabel` written, in a Spanish sentence: the label reads back as written, beside one in Spanish. The words around the numbers, in the document's language, no field reads: the cells core's viewer writes them. | internal |
| 297 | keeps the pre-localization value out of an author's reach, an error at load (DIAGNOSTICS-2.1) | principle case | `DIAGNOSTICS-2.7: a property the component doesn't have is an error on a tag, as it is bare`, `paginatorControls.labels: the labels read back as written, and by default` | `$pc.nextLabel` is the label written, as in the second case. `nextLabelPreLocalize`, a name of the core's own, is a property the tag doesn't have: an error at the reference, as in the first. The message's words aren't specified. | DIAGNOSTICS-2.1, DIAGNOSTICS-2.7, changed |
| 345 | names a table in the language the root declares | tag spec case | `table.number: the name is in the document's language, and the number isn't` | The same document. |  |
| 354 | names a figure in the language the root declares | tag spec case | `figure.name: the name is in the document's language, and the number isn't` | A figure in a document that writes its `lang`: the case's second document, in French. |  |
| 363 | writes the paginator's status in the language the root declares | tag spec case | `paginatorControls.page: the controls say the page and the number of pages, as the page is turned`, `paginatorControls.labels: labels not written are in the document's language, and those written stay as they are` | The controls' label in a `<document lang="es">`, and the page and how many there are. The words around the numbers, in the document's language, no field reads: the cells core's viewer writes them. | internal |
