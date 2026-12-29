# Screening: the tests of what the JavaScript core waits for before it computes a value

Where each of the JavaScript core's tests in `blockerLedger.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`blockerLedger.test.ts`](../../../packages/doenetml-worker-javascript/src/test/baseComponent/blockerLedger.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests drive the JavaScript core's record of what each value waits for, by its own methods. The
documents they load, one or two numbers, only give them a core. They load a document, so the file
isn't among those `NOT_SCREENED` leaves out.

## [`blockerLedger.test.ts`](../../../packages/doenetml-worker-javascript/src/test/baseComponent/blockerLedger.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 51 | files a blocker under both items, once | JavaScript internals |  | Each entry is recorded once on both sides. | internal |
| 85 | removing one blocker takes it out of both sides | JavaScript internals |  | Removing an entry takes it from both sides. | internal |
| 121 | removing a blocker type takes every blocker of that type | JavaScript internals |  | The same for every entry of a kind. | internal |
| 136 | removing the blocked item clears it from its blockers | JavaScript internals |  | The same for all an item waits for. | internal |
| 148 | removing from the blocker's side takes it out of both sides | JavaScript internals |  | The same from the other side. | internal |
| 174 | removing a blocked type from the blocker's side takes every item of that type | JavaScript internals |  | The same for a kind from the other side. | internal |
| 210 | an item with no state variable is filed under its index | JavaScript internals |  | How an item with no state variable is recorded. | internal |
| 262 | an item with no state variable leaves both sides when removed by its code | JavaScript internals |  | The same, removed from the other side. | internal |
| 309 | fits every blocker that spreads upstream | JavaScript internals |  | The order the entries are kept in. | internal |
| 373 | is a frozen copy of the component's position, shared by every read | JavaScript internals |  | The source position a dependency's value carries is one frozen copy. | internal |
