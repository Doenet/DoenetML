# Screening: what the saved state holds

Where each of the JavaScript core's tests in `statePersistenceContents.test.ts` went, by the line it starts on,
sorted into the categories of the [README](../README.md#the-categories): a case under a principle or
in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`statePersistenceContents.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/statePersistenceContents.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

These tests are about what a reader's saved state holds: nothing until the reader acts, only the
reader's work and what can't be computed again, and every act a reload must bring back. A case
reads what a document shows after a `reload`, never the saved state itself, so the tests of what
is saved, and how much, are SAVING-2.1's and SAVING-2.2's with no case yet.

## [`statePersistenceContents.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/statePersistenceContents.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 63 | does not grow with exercises the reader never touched | principle, no case yet | `SAVING-2.2` | A point dragged in one of five copies of an exercise saves exactly what it saves in one copy: the saved state grows only with what the reader does. A case reads what a document shows, never what it saves. | SAVING-2.2 |
| 84 | saves nothing at all until the reader acts | principle, no case yet | `SAVING-2.2` | A document the reader hasn't touched saves nothing, which SAVING-2.2 states; no case can read the saved state. | SAVING-2.2 |
| 99 | keeps a reader's work through a reload | principle case | `SAVING-2.1: a point constrained to a function, dragged, then reloaded` | A point constrained to a function, dragged to (1.7, 0.4), lands on the curve at (1.7, 2.32175) and comes back there at a reload; the case drags one copy of the exercise, the test the first of five. | SAVING-2.1 |
| 162 | a date-seeded sampler draws the same numbers after a reload | principle case | `SAVING-2.1: a reload restores a sampler's draws and a selection after the reader worked elsewhere (three draws each from a continuous range, so a repeat by chance is negligible)`, `CHOICES-1.1: a reload brings back a sampler's draws` | The reader works only in a text input; a reload brings back a sampler's draws and a `<selectRandomNumbers>`'s, as SAVING-2.1 says of every random choice. The test reads the draws from the core's state; the case reads what they show. | internal |
| 211 | but a selection the variant determines still costs nothing | principle, no case yet | `SAVING-2.1` | After the reader types in a text input, the saved state holds the input and the sampler and not the `<selectRandomNumbers>`, which the variant draws again: only what can't be computed again is saved (SAVING-2.1). A case can't read the saved state, and its keys (`/~ti`) are the JavaScript core's own. |  |
| 348 | name | principle case | `solution.open: a solution opens and closes, and a reload keeps it open`, `hint.open: a hint opens and closes, and a reload keeps it open`, `SAVING-2.1: a reload restores the page a paginator was turned to`, `slider.value: a slider goes from 0 to 10 by 1 unless written, starts at its first value, and moves to the nearest value`, `graph.navigate: a pan and a zoom change the bounds, and a reload keeps them`, `SAVING-2.1: a reload restores what was written in a code editor` | Six of the reader's acts, each brought back by a reload: a solution opened, a hint opened, a paginator's page turned (a `<callAction>` turns it in the case), a slider moved, a graph panned, and what was written in a code editor. | SAVING-2.1 |
| 418 | reloads a `<sort>` %s showing what the reader was looking at | principle case | `SAVING-2.1: a reload restores a sort a typed value made sort again, and the input bound to its entry` | Typing 7 in an input bound to `$s[1]` of a sort of 5, 3, 1 writes 7 to the 1, the sort sorts again to 3, 5, 7, and the input shows 3; a reload shows the same, for a sort of numbers and maths and for a sort of a list. The test reads the core's state; the case reads what is shown. | internal |
