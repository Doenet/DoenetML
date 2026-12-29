# Screening: when the JavaScript core saves, and which save wins

Where each of the JavaScript core's tests in `statePersistenceRace.test.ts` and `statePersistenceTimers.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`statePersistenceRace.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/statePersistenceRace.test.ts)
- [`statePersistenceTimers.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/statePersistenceTimers.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests drive the JavaScript core's saving by its own methods: `statePersistenceRace.test.ts`
with a stand-in for the core, so that two saves overlap as the test says, and
`statePersistenceTimers.test.ts` by the timers it sets. A case can't make two saves overlap or see a
timer. What a reader relies on, that a reload brings back the last work, is SAVING-2.1's. What a host is
sent, and when, no spec states, as in [statePersistence.md](statePersistence.md).

## [`statePersistenceRace.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/statePersistenceRace.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 156 | keeps the newest work when an older save reaches the store last | open: another spec | `how a document reports its state to its host`, `SAVING-2.1: a reload restores what the reader entered` | Of two saves that overlap, the later work is kept, whichever ends last, and the host is sent it alone, with its credit. | internal |
| 196 | never pairs a payload with a score from the other side of a save | open: another spec | `how a document reports its state to its host` | The credit a host is sent is that of the work sent with it. | internal |
| 234 | keeps an older save out of local storage as well as out of the pair | JavaScript internals | `SAVING-2.1: a reload restores what the reader entered` | Of two saves that overlap, the later work is what the browser keeps. | internal |
| 261 | still reports a submission that an ordinary save overtook | open: another spec | `how a document reports its state to its host` | A submission that another save overtakes is still reported to the host as one. | internal |
| 307 | hands over a submission overtaken while it was writing local state | open: another spec | `how a document reports its state to its host` | The same when it is overtaken as it writes to the browser. | internal |
| 363 | stores nothing for a document that has been replaced | open: another spec | `how a document reports its state to its host` | A save begun before the document was replaced sends the host nothing. That nothing is stored is internal. | internal |

## [`statePersistenceTimers.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/statePersistenceTimers.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 26 | a submission's save cancels the pending debounce and saves once | JavaScript internals |  | A submission saves once, and cancels the save an edit before it had set. | internal |
| 64 | terminate saves once and leaves neither the debounce nor the throttle armed | open: another spec | `how a document reports its state to its host` | Closing a document reports its last edit to the host, once. That it leaves no timer is internal. | internal |
| 109 | the test harness disposes the cores a test made when the test ends | JavaScript internals |  | The test harness closes the cores a test made. It checks the tests' own code. | internal |
