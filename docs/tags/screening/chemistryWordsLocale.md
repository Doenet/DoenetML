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

The tests are screened against `document.language` and the specs of [`<atom>`](../atom.md),
[`<ion>`](../ion.md) and [`<ionicCompound>`](../ionicCompound.md). The cells core has these words in
English in every language (#5573).

## [`chemistryWordsLocale.test.ts`](../../../packages/doenetml-worker-javascript/src/test/chemistry/chemistryWordsLocale.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 61 | renders English by default | tag spec case | `atom.properties: hydrogen, then helium, magnesium and tellurium, by an input` | The names of elements in English. The case has hydrogen and three others. |  |
| 70 | renders the document's names when it declares a language | tag spec case | `atom.properties: its name is in the document's language, and its symbol, its group's name, its phase and its category, which an answer may compare, are the same in every language` | The same four in Spanish. |  |
| 79 | leaves the symbol alone, in every language | tag spec case | `atom.properties: its name is in the document's language, and its symbol, its group's name, its phase and its category, which an answer may compare, are the same in every language` | An element's symbol is the same in Spanish. |  |
| 90 | names every element in the database, with the name it had | JavaScript internals |  | Every element's name, and its anion's, in English, as the core's own functions give them, against the atom database: no document is loaded. | internal |
| 159 | names a periodic group the same in every language | tag spec case | `atom.properties: its name is in the document's language, and its symbol, its group's name, its phase and its category, which an answer may compare, are the same in every language`, `atom.properties: hydrogen, then helium, magnesium and tellurium, by an input` | `groupName` in English and in Spanish. Hydrogen has none, an empty text in the test; it is a blank (VALUES-2.3, #5523). |  |
| 166 | gives an ion the same group as an atom, in every language | tag spec case | `ion.name: its name is in the document's language, an anion's its own there, with the numeral as it is`, `atom.properties: its name is in the document's language, and its symbol, its group's name, its phase and its category, which an answer may compare, are the same in every language`, `ion.properties: copper's` | An ion's `groupName` is its atom's, in English and in Spanish. |  |
| 183 | reports a phase at STP the same in every language | tag spec case | `atom.properties: its name is in the document's language, and its symbol, its group's name, its phase and its category, which an answer may compare, are the same in every language`, `atom.properties: hydrogen, then helium, magnesium and tellurium, by an input` | `phaseAtSTP` in English and in Spanish. |  |
| 191 | reports a metal category the same in every language | tag spec case | `atom.properties: its name is in the document's language, and its symbol, its group's name, its phase and its category, which an answer may compare, are the same in every language`, `ion.name: its name is in the document's language, an anion's its own there, with the numeral as it is`, `atom.properties: hydrogen, then helium, magnesium and tellurium, by an input` | `metalCategory` in English and in Spanish, an ion's too. |  |
| 217 | renders English by default | tag spec case | `ion.name: anions`, `ion.name: cations of one element, from no charge to 9`, `ion.name: which metals have a numeral` | The names of ions in English. |  |
| 229 | renders the document's names when it declares a language | tag spec case | `ion.name: its name is in the document's language, an anion's its own there, with the numeral as it is` | The same five in Spanish. |  |
| 241 | calls an anion with no derived name by its element's name | tag spec case | `ion.name: anions`, `ion.name: its name is in the document's language, an anion's its own there, with the numeral as it is` | An anion of iron is called Iron, and Hierro in Spanish. |  |
| 257 | renders English by default | tag spec case | `atom.no-element: while what an input holds names no element, the atom says so, and its properties are blanks`, `ion.no-element: while an input names no element`, `ionicCompound.two-ions: two cations, or an ion with no charge` | What a symbol of no element and a compound that is none show, in English. The test's compound has two symbols of no element, the case's two cations. |  |
| 267 | renders the document's words when it declares a language | tag spec case | `atom.no-element: what it shows with no element is in the document's language, the brackets outside the words in LaTeX`, `ionicCompound.two-ions: what it shows as no compound is in the document's language` | The same in Spanish. |  |
| 277 | keeps the brackets outside the LaTeX text command | tag spec case | `atom.no-element: what it shows with no element is in the document's language, the brackets outside the words in LaTeX` | Its LaTeX in Spanish: the words in a `\text`, the brackets outside it. |  |
| 288 | takes the language from a `<document lang>` on the root | tag spec case | `atom.properties: its name is in the document's language, and its symbol, its group's name, its phase and its category, which an answer may compare, are the same in every language`, `ion.name: its name is in the document's language, an anion's its own there, with the numeral as it is`, `atom.no-element: what it shows with no element is in the document's language, the brackets outside the words in LaTeX`, `document.language: a document's language is its lang, else the page's` | The names, the group's name and what an invalid symbol shows, in a document that writes its `lang`. The cases have the page's language, and the first a `lang` too, French. |  |
