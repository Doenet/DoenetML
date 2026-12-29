# Screening: `<matrix>`

Where each test of `matrix.test.ts` went, by the line it starts on, sorted into the categories of the
[README](../README.md#the-categories): a case in a tag spec or under a principle; a principle or a
tag statement with no case yet; the JavaScript core's internals; a duplicate of another test; or
open, with why. A test that checks several things is sorted by the part least covered, and the
cases that check the rest are named beside it. `src/test/principles/screening.test.ts` checks the
record against the tests and the spec files.

**Covers:**

- [`matrix.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/matrix.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

No step types into a matrix input's box, so the cases change an entry through a math input bound to an
index into the matrix (NAMES-1.3), which reaches the same entry.

## [`matrix.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/matrix.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 347 | no arguments, 0x0 matrix | tag spec case | `matrix.entries: by rows, by columns, one entry, and nothing`, `matrix.entries: a matrix made from another, its value or a matrix in it is that matrix`, `matrixInput.bound-fixed-size: bound to a vector or a matrix, there is an info that its size controls aren't drawn, unless showSizeControls is written false, and an action that sets its size is an error at load` | A matrix with nothing in it has no rows and no columns. Each test of this file from here to 501 reads the matrix, six made from it and seven matrix inputs, types into each input, and tries to resize it. The cases read the same matrices, change entries through math inputs bound to an index, and leave the resize to `matrixInput.bound-fixed-size`. | internal |
| 354 | specify numRows, get 1 column, 2x1 matrix of 0s | tag spec case | `matrix.size: a size with no entries is filled with 0, or the defaultEntry`, `matrix.change: an entry the size alone gives takes a change, kept through a reload` | `numRows` alone: a column of zeros, whose entries take a change. | internal |
| 366 | specify numColumns, get 1 row, 1x2 matrix of zeros | tag spec case | `matrix.size: a size with no entries is filled with 0, or the defaultEntry`, `matrix.change: an entry the size alone gives takes a change, kept through a reload` | `numColumns` alone: a row of zeros. | internal |
| 378 | with string/math children get 1x1 matrix | tag spec case | `matrix.entries: by rows, by columns, one entry, and nothing`, `matrix.change: the one entry of a matrix, from text, a math or a reference, takes a change` | Text and a math in it are one entry, simplified, which takes a change. | internal |
| 390 | 2x3 matrix by rows | tag spec case | `matrix.entries: by rows, by columns, one entry, and nothing`, `matrix.entries: a matrix made from another, its value or a matrix in it is that matrix`, `matrix.change: an entry changed through an index into the matrix, its extends and the matrices made from it, and a copy's its own`, `matrix.properties: the size, the value, the text and the LaTeX` | A matrix by rows, those made from it, a change through each, and its size. | internal |
| 405 | 2x3 matrix by columns | tag spec case | `matrix.entries: by rows, by columns, one entry, and nothing`, `matrix.change: an entry changed through an index into the matrix, its extends and the matrices made from it, and a copy's its own` | The same by columns. | internal |
| 421 | 3x2 matrix, rows, change size | tag spec case | `matrix.size: a size from inputs follows them, and an entry cut off comes back`, `matrix.size: rows and columns past the size are cut off, and those the content doesn't have filled out`, `matrix.change: an entry the size alone gives takes a change, kept through a reload` | The size from inputs, larger and smaller, for a matrix of rows; an entry the size adds takes a change. | internal |
| 445 | 3x2 matrix, columns, change size | tag spec case | `matrix.size: a size from inputs follows them, and an entry cut off comes back`, `matrix.size: rows and columns past the size are cut off, and those the content doesn't have filled out` | The same for a matrix of columns. | internal |
| 470 | 3x2 matrix, rows, change size, change default entry | tag spec case | `matrix.size: a defaultEntry from an input follows it`, `matrix.size: a size from inputs follows them, and an entry cut off comes back`, `matrix.change: the entries filled in keep following defaultEntry after an entry is changed, a written one or a filled one, which keeps its value` | A `defaultEntry` from an input, and a size from inputs: the first two. The test pins that a change to one entry holds every entry filled in as it then is; they keep following `defaultEntry`, which the last checks (#5421). | internal |
| 501 | 3x2 matrix, columns, change size, change default entry | tag spec case | `matrix.size: a defaultEntry from an input follows it`, `matrix.size: a size from inputs follows them, and an entry cut off comes back`, `matrix.change: the entries filled in keep following defaultEntry after an entry is changed, a written one or a filled one, which keeps its value` | As 470, for a matrix of columns. | internal |
| 533 | functionSymbols | tag spec case | `matrix.reading-settings: functionSymbols on the matrix, a row, a column or an entry` | The same document. |  |
| 625 | referencesAreFunctionSymbols | tag spec case | `matrix.reading-settings: referencesAreFunctionSymbols on a row, a column or an entry`, `matrix.reading-settings: referencesAreFunctionSymbols on the matrix is its rows' and columns' that write none` | On the matrix, a row, a column and an entry. |  |
| 724 | splitsymbols | tag spec case | `matrix.reading-settings: splitSymbols on the matrix, a row, a column or an entry` | The same document. |  |
| 802 | displayBlanks | tag spec case | `matrix.properties: displayBlanks false shows a blank in an entry as nothing, in the text too` | The matrix's text with and without `displayBlanks`. |  |
| 828 | a matrix with no entries written through an input reloads as a matrix | tag spec case | `matrix.change: an entry the size alone gives takes a change, kept through a reload` | An entry of a zero matrix changed, there and in its extend, through a reload. |  |
