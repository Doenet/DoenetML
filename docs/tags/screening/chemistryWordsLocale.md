# Screening: the tests of the words of the chemistry tags in the document's language

Where each of the JavaScript core's tests in `chemistryWordsLocale.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`chemistryWordsLocale.test.ts`](../../../packages/doenetml-worker-javascript/src/test/chemistry/chemistryWordsLocale.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

`<atom>`, `<ion>` and `<ionicCompound>` have no spec yet. A case can now load a document in another
language (`locale`), so what is left to state is theirs. The cells core has these words in English in
every language (#5573).

## [`chemistryWordsLocale.test.ts`](../../../packages/doenetml-worker-javascript/src/test/chemistry/chemistryWordsLocale.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 61 | renders English by default | open: another spec | `<atom>` | The names of four elements in English. |  |
| 70 | renders the document's names when it declares a language | open: another spec | `<atom>` | The same in Spanish. |  |
| 79 | leaves the symbol alone, in every language | open: another spec | `<atom>` | An element's symbol is the same in every language. |  |
| 90 | names every element in the database, with the name it had | open: another spec | `<atom>`, `<ion>` | Every element's name, and its anion's, in English, against the atom database, through the core's own functions. | internal |
| 159 | names a periodic group the same in every language | open: another spec | `<atom>` | `groupName` is the same in every language: it is what an award compares with. |  |
| 166 | gives an ion the same group as an atom, in every language | open: another spec | `<atom>`, `<ion>` | An ion's `groupName` is its atom's, in every language. |  |
| 183 | reports a phase at STP the same in every language | open: another spec | `<atom>` | `phaseAtSTP` is the same in every language. |  |
| 191 | reports a metal category the same in every language | open: another spec | `<atom>`, `<ion>` | `metalCategory` is the same in every language, an ion's too. |  |
| 217 | renders English by default | open: another spec | `<ion>` | The names of ions in English: "Chloride", "Iron (II)". |  |
| 229 | renders the document's names when it declares a language | open: another spec | `<ion>` | The same in Spanish. |  |
| 241 | calls an anion with no derived name by its element's name | open: another spec | `<ion>` | An anion whose element has no name for one is called by its element's name. |  |
| 257 | renders English by default | open: another spec | `<atom>`, `<ion>`, `<ionicCompound>` | What a symbol that is no element's shows, in English. |  |
| 267 | renders the document's words when it declares a language | open: another spec | `<atom>`, `<ion>`, `<ionicCompound>` | The same in Spanish. |  |
| 277 | keeps the brackets outside the LaTeX text command | open: another spec | `<atom>`, `<ion>` | Its LaTeX in Spanish: the words in a `\text`, the brackets outside it. |  |
| 288 | takes the language from a `<document lang>` on the root | open: another spec | `<atom>`, `<ion>` | The names, the group and the text of an invalid symbol, in a `<document lang="es">`. |  |
