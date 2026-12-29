# Screening: the tests of how typed LaTeX is made ready to read

Where each of the JavaScript core's tests in `normalizeLatexString.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`normalizeLatexString.test.ts`](../../../packages/doenetml-worker-javascript/src/test/math/normalizeLatexString.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests call the core's function with no document. What it is for, that a math input reads what an
editor or a paste gives it, holds of both cores: the cases type each string into a `<mathInput>`.

## [`normalizeLatexString.test.ts`](../../../packages/doenetml-worker-javascript/src/test/math/normalizeLatexString.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 5 | converts Greek letter alpha | tag spec case | `mathInput.entry: Greek letters, their other forms, operators and invisible signs in Unicode are read as LaTeX writes them` | Greek letters typed. |  |
| 12 | converts Greek letters pi and theta | tag spec case | `mathInput.entry: Greek letters, their other forms, operators and invisible signs in Unicode are read as LaTeX writes them` | Greek letters typed. |  |
| 19 | converts uppercase Greek letters | tag spec case | `mathInput.entry: Greek letters, their other forms, operators and invisible signs in Unicode are read as LaTeX writes them` | Capital Greek letters. |  |
| 28 | converts minus sign | tag spec case | `mathInput.entry: Greek letters, their other forms, operators and invisible signs in Unicode are read as LaTeX writes them` | A minus sign. |  |
| 34 | converts dot operator | tag spec case | `mathInput.entry: Greek letters, their other forms, operators and invisible signs in Unicode are read as LaTeX writes them` | A dot operator. |  |
| 40 | converts middle dot operator | tag spec case | `mathInput.entry: Greek letters, their other forms, operators and invisible signs in Unicode are read as LaTeX writes them` | A middle dot. |  |
| 46 | converts times operator | tag spec case | `mathInput.entry: Greek letters, their other forms, operators and invisible signs in Unicode are read as LaTeX writes them` | A times sign. |  |
| 52 | converts union and intersection | tag spec case | `mathInput.entry: Greek letters, their other forms, operators and invisible signs in Unicode are read as LaTeX writes them` | A union and an intersection. |  |
| 59 | converts infinity and empty set | tag spec case | `mathInput.entry: Greek letters, their other forms, operators and invisible signs in Unicode are read as LaTeX writes them` | Infinity and the empty set. |  |
| 66 | converts prime symbol | tag spec case | `mathInput.entry: Greek letters, their other forms, operators and invisible signs in Unicode are read as LaTeX writes them` | A prime. |  |
| 73 | handles multiple unicode substitutions in one string | tag spec case | `mathInput.entry: Greek letters, their other forms, operators and invisible signs in Unicode are read as LaTeX writes them` | Several in one entry. |  |
| 83 | converts alternative Greek letter variants | tag spec case | `mathInput.entry: Greek letters, their other forms, operators and invisible signs in Unicode are read as LaTeX writes them` | The other forms of Greek letters. |  |
| 93 | removes invisible times and function operators | tag spec case | `mathInput.entry: Greek letters, their other forms, operators and invisible signs in Unicode are read as LaTeX writes them` | The invisible signs for a product and a function. |  |
| 101 | \text replaced with \operatorname | tag spec case | `mathInput.entry: a word in LaTeX's text command is one name` | A `\text` is read as a name. That a `\textbf` is left as it is isn't specified. |  |
| 110 | collapses double exponents | tag spec case | `mathInput.entry: a script of nothing holding only a script of the same kind is that script, however deep` | A power of nothing's power. |  |
| 116 | collapses double exponents with nested braces | tag spec case | `mathInput.entry: a script of nothing holding only a script of the same kind is that script, however deep` | The same with a fraction. |  |
| 122 | collapses double subscripts | tag spec case | `mathInput.entry: a script of nothing holding only a script of the same kind is that script, however deep` | The same for a subscript. |  |
| 128 | collapses double subscripts with nested braces | tag spec case | `mathInput.entry: a script of nothing holding only a script of the same kind is that script, however deep` | The same with a fraction. |  |
| 134 | handles whitespace between double exponents | tag spec case | `mathInput.entry: a script of nothing holding only a script of the same kind is that script, however deep` | Spaces between the two. |  |
| 140 | does not collapse non-double exponents | tag spec case | `mathInput.entry: Greek letters, an integral as a factor, and LaTeX's space`, `mathInput.entry: a script of nothing holding only a script of the same kind is that script, however deep` | A single power stays as it is, as `x^{8}` in the second case. |  |
| 146 | does not collapse mixed exponent and subscript | tag spec case | `mathInput.entry: a script of nothing holding only a script of the same kind is that script, however deep` | A subscript in a power stays one. |  |
| 152 | handles multiple double exponents in same expression | tag spec case | `mathInput.entry: a script of nothing holding only a script of the same kind is that script, however deep` | Two in one entry. |  |
| 158 | collapses double exponents with complex nested expression | tag spec case | `mathInput.entry: a script of nothing holding only a script of the same kind is that script, however deep` | The same with a root. |  |
| 164 | handles double subscripts with whitespace | tag spec case | `mathInput.entry: a script of nothing holding only a script of the same kind is that script, however deep` | Spaces in a subscript's. |  |
| 170 | handles three superscripts in a row | tag spec case | `mathInput.entry: a script of nothing holding only a script of the same kind is that script, however deep` | Three in a row. |  |
| 176 | handles three subscripts in a row | tag spec case | `mathInput.entry: a script of nothing holding only a script of the same kind is that script, however deep` | Three subscripts in a row. |  |
