# Screening: a reference's saved state

Where each of the JavaScript core's tests in `statePersistenceShadows.test.ts` went, by the line it starts on,
sorted into the categories of the [README](../README.md#the-categories): a case under a principle or
in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`statePersistenceShadows.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/statePersistenceShadows.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

These tests are about SAVING-2.2: a reference that is the same component again (an extend) shares
its source's state, and the work is saved once, under the source; a `copy` keeps its own. Whether
something is saved once is in the saved state, which no case reads, so those tests are SAVING-2.2's
with no case yet, naming the cases that check what the reader sees through a reload.

## [`statePersistenceShadows.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/statePersistenceShadows.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 97 | writes one entry for a copied input, whichever half the reader typed into | principle, no case yet | `SAVING-2.2`, `SAVING-2.2: an input shown twice is one input, before and after a reload` | Typing into a math input or its extend saves one entry, the source's: the work is saved once (SAVING-2.2), which no case can read; that the two are one input through a reload is the case. | SAVING-2.2 |
| 121 | restores the copy from the source's entry alone | principle, no case yet | `SAVING-2.2`, `SAVING-2.2: an input shown twice is one input, before and after a reload` | The saved state holds the source's entry alone, which no case reads; that both inputs come back with the value, the box's text and `valueChanged` true is the case. | SAVING-2.2 |
| 155 | restores a copied text input from the source's entry alone | principle, no case yet | `SAVING-2.2`, `SAVING-2.2: a text input shown twice is one input, and a reload restores both` | The same for a text input: the saved state holds the source's entry alone, and both inputs come back with the value and `valueChanged` true, which the case checks. | SAVING-2.2 |
| 179 | drops a shadow's copy of a primitive defining child's value | principle, no case yet | `SAVING-2.2`, `SAVING-2.2: an action on an extend of a number changes the number, and a reload restores both` | An `<updateValue>` on an extend of a `<number>` changes both, saved once under the source (its key is the core's own); that both come back changed at a reload is the case. |  |
| 207 | drops a dragged copy's duplicate of a point's position | principle, no case yet | `SAVING-2.2`, `SAVING-2.2: a point dragged through its extend in a graph moves the point, through reloads and a second drag` | A point dragged through its extend in a graph is saved once, under the source; that both come back where they were dragged, through a second drag and a second reload, is the case. |  |
| 271 | keeps an unlinked copy's own state | principle case | `SAVING-2.3: a copy of a point, dragged, comes back where it was dragged at each reload, and its source stays` | A copy of a point (`copy="$A"`) dragged to (3, -5) comes back there at a reload while its source stays at (1, 2): the copy's state is its own. That it is saved as two entries is the core's form. |  |
| 307 | keeps an adapter's own state | open: needs a format feature | `a drag of a <boolean> in a graph` | A `<boolean>` drawn in a graph, dragged by its anchor to (7, -7), comes back there at a reload (SAVING-2.1); the drag step doesn't take a `<boolean>`. | internal |
| 347 | keeps an entry whose component the document no longer builds | open: needs a format feature | `a reload into an edited document` | Work in two inputs, saved and loaded into the document with one of them removed, is saved again with the removed input's entry. SAVING's Tier 3 note: today every edit of the document discards saved state, and carrying it over is a product decision not yet made, so this checks the JavaScript core, not a principle; a `load` step loads with nothing saved. |  |
| 387 | keeps a copied hint's own open state | tag spec case | `hint.extend: opening an extended hint leaves its source closed, and a reload keeps each` | Opening an extend of a hint leaves its source closed, and a reload keeps each, as SAVING-2.2's exception says of a hint's `open`. That the saved state has one entry is its form. | SAVING-2.2 |
| 415 | keeps the submitted marking on a shuffled choice | principle case | `SAVING-2.2: a shuffled choice keeps its submitted mark through a reload` | A choice of a shuffled choice input, chosen and submitted, keeps `submitted` through a reload, and the others don't have it, as SAVING-2.2's exception says. The test also reads `hasBeenSubmitted`, which isn't public. | internal |
