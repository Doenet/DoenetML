# Screening: the tests of nothing shown as null

Where each of the JavaScript core's tests in `never_shows_null.test.ts` went, by the line it starts on, sorted into
the categories of the [README](../README.md#the-categories): a case under a principle or in a tag
spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a duplicate
of another test; or open, with why. A test that checks several things is sorted by the part least
covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`never_shows_null.test.ts`](../../../packages/doenetml-worker-javascript/src/test/copying/never_shows_null.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here; tags written on a `describe` aren't read.

The tests check that a missing value is shown as a blank, never as a word of JavaScript: one goes through
every property of every component type that loads bare, the other reads four by name.

## [`never_shows_null.test.ts`](../../../packages/doenetml-worker-javascript/src/test/copying/never_shows_null.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 39 | shows no null, undefined or [object in a property of any component type, or what is drawn | principle, no case yet | `VALUES-1.2`, `VALUES-2.3`, `VALUES-2.3: an award's feedbackText and an image's aspectRatio not written are blanks, which equal nothing and make a sum of numbers a blank` | Every property of every component type that loads written bare, and all that is sent to be drawn: none holds the word `null` or `undefined`, or `[object`. The principles state it (what is missing is a blank), and cases check single properties, such as the one named; none goes through them all. | VALUES-1.2, internal |
| 113 | shows the sizes of a subsetOfRealsInput, and no property declared a number that holds another value (DIAGNOSTICS-2.1) | tag spec case | `subsetOfRealsInput.properties: its size, unless written, is 800 by 300 pixels`, `DIAGNOSTICS-2.7: a property the component doesn't have is an error`, `slider.items: numbers written in a slider are its values, in order, and it moves to the nearest` | The default width and height of a `<subsetOfRealsInput>`, which the JavaScript core shows as nothing (#4006); the test reads the paragraph's `text`. The cases check the rest: a property that a component doesn't have, and the items of a slider. | DIAGNOSTICS-2.1, changed |
