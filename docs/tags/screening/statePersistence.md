# Screening: the tests of saved-state reporting

Where each of the JavaScript core's tests in `statePersistence.test.ts` went, by the line it starts on,
sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals;
a duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`statePersistence.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/statePersistence.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here; tags written on a `describe` aren't read.

These tests read what the JavaScript core reports to its host when it saves (`scoreState`,
the pending reports to the viewer's main realm, the payload). No case can read a report to a host,
and no principle or tag spec states the reporting.

## [`statePersistence.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/statePersistence.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 29 | mirrors the work the throttle withholds, without reporting it | open: another spec | `how a document reports its state to its host` | A save the 60-second throttle holds back is mirrored to the viewer's main realm, marked pending, and isn't reported to the host. What a host is sent, and when, is the viewer's reporting, which no principle or tag spec states. |  |
| 71 | keeps mirroring as the reader works, so the buffer never goes stale | open: another spec | `how a document reports its state to its host` | Each held-back save replaces the mirror, so the last carries the latest work, while the host's copy stays behind. The reporting's, as at 29. |  |
| 96 | carries the data format version inside the state a host stores | open: another spec | `how a document reports its state to its host` | The payload a host stores carries `data_format_version` inside it. What the saved payload holds is the reporting's, as at 29. |  |
