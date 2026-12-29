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
| 19 | leaves a longer control sequence that starts with amp alone | JavaScript internals |  | Which commands that start with `\amp` are no mark: the text of a row with one of them can't be read as math, so no text shows it. | internal |
| 29 | leaves an escaped ampersand alone | JavaScript internals |  | An `\&` stays: the text of a row with one can't be read as math, so no text shows it. | internal |
| 34 | reads a row break as a break, not as an escape | JavaScript internals |  | How the string is read at a row's end: the core gives each row of an `<md>` by itself. | internal |
| 45 | leaves a string with no markers unchanged | tag spec case | `m.latex: latex is the LaTeX drawn, and text its text` | LaTeX with no marks: an `<m>`'s text. | internal |
