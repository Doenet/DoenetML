# Screening: the `<endpoint>` tests

Where each of the JavaScript core's `<endpoint>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in a tag spec, or under a
principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`endpoint.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/endpoint.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

## [`endpoint.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/endpoint.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 10 | endpoint change open | open: needs a format feature | `a step that switches an endpoint`, `point.drawn: an endpoint is open as written, by default closed, or as an input says, in an extend of its graph too` | Endpoints open as written, by default or from an input, in a graph and its extend: the case. The test also switches endpoints by a click, from either graph: one that is `switchable` changes, and the input it is written from with it, and one that isn't doesn't. |  |
