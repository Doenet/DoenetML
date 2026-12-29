# Screening: the `<atom>`, `<ion>`, `<ionicCompound>` and `<orbitalDiagram>` tests

Where each of the JavaScript core's `<atom>`, `<ion>`, `<ionicCompound>` and `<orbitalDiagram>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in the tag specs,
[`atom.md`](../atom.md), [`ion.md`](../ion.md), [`ionicCompound.md`](../ionicCompound.md), [`orbitalDiagram.md`](../orbitalDiagram.md) and [`electronConfiguration.md`](../electronConfiguration.md), or under a principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`atom.test.ts`](../../../packages/doenetml-worker-javascript/src/test/chemistry/atom.test.ts)
- [`ion.test.ts`](../../../packages/doenetml-worker-javascript/src/test/chemistry/ion.test.ts)
- [`ionicCompound.test.ts`](../../../packages/doenetml-worker-javascript/src/test/chemistry/ionicCompound.test.ts)
- [`orbitalDiagram.test.ts`](../../../packages/doenetml-worker-javascript/src/test/chemistry/orbitalDiagram.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests of these tags' words in other languages have a record of their own,
[chemistryWordsLocale.md](chemistryWordsLocale.md).

## [`atom.test.ts`](../../../packages/doenetml-worker-javascript/src/test/chemistry/atom.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 13 | information on atom | tag spec case | `atom.properties: hydrogen, then helium, magnesium and tellurium, by an input`, `atom.properties: a property the table has nothing for is a blank`, `atom.properties: its electron configuration and its orbital diagram`, `atom.properties: the electron configuration of hydrogen, with one electron, and of tellurium, with counts of ten`, `atom.shows: in a paragraph, in typeset math, in a math and in a text`, `atom.shows: a math or a text made from an atom`, `electronConfiguration.shows: written by hand, its latex and its text` | Every property of hydrogen, helium, magnesium and tellurium, as an input goes from one to the next, with the atom's symbol as its text, its LaTeX and its math. The cases have the same four elements. A number the table has nothing for is `NaN` in the test, and a missing group name an empty text; the cases have a blank for each (VALUES-2.3, #5523). |  |
| 184 | sort atoms | tag spec case | `atom.sort: the atoms a collect gathers from a group, sorted`, `atom.sort: atoms sorted by atomic number, by radius and by ionization energy` | Four atoms collected from a group and sorted by atomic number, by atomic radius and by ionization energy. |  |

## [`ion.test.ts`](../../../packages/doenetml-worker-javascript/src/test/chemistry/ion.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 10 | ion names and charges | tag spec case | `ion.element: by symbol, by atomic number, by an atom in it, and made from an atom`, `ion.charge: with no charge written, the common ion's, or 0`, `ion.charge: a charge written, whatever the common ion's`, `ion.name: cations of one element, from no charge to 9`, `ion.name: anions`, `ion.shows: a charge of one, of more, and of none`, `ion.shows: a reference in a paragraph, in typeset math and in a math shows it, and a text of it is its name` | Ions of hydrogen, chlorine and iron, named by a symbol, an atomic number or an atom in them, with the common charge and with charges from -1 to 10: each one's symbol, name and charge. |  |
| 461 | anion names | tag spec case | `ion.name: anions` | The `-ide` names of the twelve elements that have one of their own. |  |
| 580 | caion name suffixes | tag spec case | `ion.name: which metals have a numeral`, `ion.name: cations of one element, from no charge to 9` | Which metals' cations are named with a Roman numeral, and which not, whatever their charge. |  |
| 825 | answer ion symbols | tag spec case | `ion.answer: an ion in a math in an answer, by an atom in it and made from one`, `ion.answer: an ion's math as the answer`, `ion.answer: an ion written in an answer, by an atom in it and made from one` | Five answers, each an ion written in another way, take the symbol with its charge and not the symbol alone. | internal |

## [`ionicCompound.test.ts`](../../../packages/doenetml-worker-javascript/src/test/chemistry/ionicCompound.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 11 | answer compounds from atom and ions | tag spec case | `ionicCompound.formula: from atoms, from ions, from one of each, and from ions by reference`, `ionicCompound.shows: its latex, its text and its math, and a reference to it`, `ionicCompound.answer: written in an answer, and in a math in one`, `ionicCompound.answer: two symbols with no subscript between them are written apart` | Compounds of two atoms, of two ions and of one of each: the LaTeX, the text and the math of each, and the responses an answer takes. | internal |
| 125 | warnings | tag spec case | `ionicCompound.two-ions: three ions, one, or none`, `ionicCompound.two-ions: two cations, or an ion with no charge` | A warning at a compound of three ions, and one at a compound of two cations. |  |

## [`orbitalDiagram.test.ts`](../../../packages/doenetml-worker-javascript/src/test/chemistry/orbitalDiagram.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 9 | original diagram sugar works | tag spec case | `orbitalDiagram.content: rows of boxes, some empty, with labels` | Two rows, one with an empty box, and their labels. The test reads the rows as state, and the case as they are drawn. |  |
