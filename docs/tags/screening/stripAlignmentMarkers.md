# Screening: the tests of the marks that align an equation's rows

Where each of the JavaScript core's tests in `stripAlignmentMarkers.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`stripAlignmentMarkers.test.ts`](../../../packages/doenetml-worker-javascript/src/test/math/stripAlignmentMarkers.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests call the core's function with no document. What a reader or an author sees of it is that the
text of an aligned row leaves the marks out, which the case checks.

## [`stripAlignmentMarkers.test.ts`](../../../packages/doenetml-worker-javascript/src/test/math/stripAlignmentMarkers.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 5 | removes a bare ampersand | tag spec case | `md.rows: a row aligned with \amp is drawn as one aligned with &, and its text leaves both out` | An `&`. | internal |
| 9 | removes the \amp macro | tag spec case | `md.rows: a row aligned with \amp is drawn as one aligned with &, and its text leaves both out` | An `\amp`. | internal |
| 13 | removes a marker from every row | tag spec case | `md.rows: a row aligned with \amp is drawn as one aligned with &, and its text leaves both out` | One mark in each row, of either kind. | internal |
| 19 | leaves a longer control sequence that starts with amp alone | JavaScript internals |  | Which commands that start with `\amp` are no mark. The text of a row with one of them can't be read as math, so it is the row's LaTeX, marks and all, and shows nothing of this. | internal |
| 29 | leaves an escaped ampersand alone | JavaScript internals |  | An `\&` is no mark, and stays. No text shows it: the text of a row with one can't be read as math, and is the row's LaTeX, marks and all. The JavaScript core reads an `\&` in a document as a space and a mark before it gets there, though `$d.latex` should have it as written (`m.latex`, #5599). | internal |
| 34 | reads a row break as a break, not as an escape | tag spec case | `md.rows: a line break written in a row ends it, an & after it aligns the next one, and amp there is letters` | After a line break an `&` is a mark, which the text leaves out, and `amp` is letters. | internal |
| 45 | leaves a string with no markers unchanged | tag spec case | `m.latex: latex is the LaTeX drawn, and text its text` | LaTeX with no marks: an `<m>`'s text. | internal |
