# Screening: how saved state is keyed

Where each of the JavaScript core's tests in `statePersistenceKeying.test.ts` went, by the line it starts on,
sorted into the categories of the [README](../README.md#the-categories): a case under a principle or
in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`statePersistenceKeying.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/statePersistenceKeying.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

These tests are about the keys a reader's saved state is stored under, which SAVING-2.3 says come
from what is written, not from the order a core builds components in. A case sees the keys only
through what a reload brings back: the tests of what a reader sees are cases, and those of the
keys themselves are the JavaScript core's internals. Two load the saved state into an edited
document, which no step does.

## [`statePersistenceKeying.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/statePersistenceKeying.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 55 | restores one saved payload to one document, every time | principle case | `SAVING-2.3: a point written with x and y, dragged, comes back where it was dragged at each reload` | A point written with `x` and `y`, dragged to (3, -5), comes back at (3, -5), not with its coordinates swapped, however many times the saved state is loaded: the case reloads three times, the test loads the same saved state twenty times. | SAVING-2.3 |
| 88 | keys the reader's work by where it sits in the document | JavaScript internals |  | It checks the keys the JavaScript core saves a dragged point under (`/~P@x`, `/~P@y`): the saved state's form, which no case reads. What the reader sees, the point back where it was dragged, is the test at line 55. | SAVING-2.3 |
| 157 | hands a composite's replacements the same keys on every build | JavaScript internals |  | It compares the saved state of twenty builds, key by key: the JavaScript core's saved form. What the reader sees, the copy back where it was dragged, is the test at line 176. | SAVING-2.3 |
| 176 | restores an unlinked copy's drag to the same place, every time | principle case | `SAVING-2.3: a copy of a point, dragged, comes back where it was dragged at each reload, and its source stays` | A copy of a point (`copy="$A"`), dragged to (3, -5), comes back there at every load of the saved state, with its source where it was. | SAVING-2.3 |
| 212 | survives an edit elsewhere in the document | open: needs a format feature | `a reload into an edited document` | A point dragged, saved, and loaded into the document with a paragraph inserted above it comes back where it was dragged. SAVING's Tier 3 note: today every edit of the document discards saved state, and carrying it over is a product decision not yet made, so this checks the JavaScript core, not a principle; a `load` step loads with nothing saved. |  |
| 263 | leaves nothing in this document on a bare component index, adapters included | JavaScript internals |  | It reads the key each of the core's components carries, adapters included. | internal |
| 305 | saves nothing under a bare component index | JavaScript internals |  | It reads the keys of the saved state after a drag, an entry and a drag of an adapter: the saved state's form. | internal |
| 343 | keeps a reader's drag of an adapted component through an edit above it | open: needs a format feature | `a reload into an edited document`, `a drag of a <boolean> in a graph` | A `<boolean>` drawn in a graph is dragged by its anchor, and the saved state is loaded into the document with a paragraph inserted above it. SAVING's Tier 3 note: today every edit of the document discards saved state, and carrying it over is a product decision not yet made, so this checks the JavaScript core, not a principle; a `load` step loads with nothing saved. The drag step doesn't take a `<boolean>` either. | internal |
| 396 | hands the same document the same keys on every build | JavaScript internals |  | It reads which of the core's components each key names, build after build. | internal |
