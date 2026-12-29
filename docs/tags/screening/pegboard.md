# Screening: the `<pegboard>` tests

Where each of the JavaScript core's `<pegboard>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in the tag spec,
[`pegboard.md`](../pegboard.md), or under a principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`pegboard.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/pegboard.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

## [`pegboard.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/pegboard.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 6 | refuses a label child rather than accepting one it cannot draw | tag spec case | `pegboard.no-label: a label in it does nothing, with a warning at it` | The label isn't read, with a warning. The test's is at the pegboard, the case's at the label (#5232). |  |
| 33 | exposes its lattice attributes | tag spec case | `pegboard.lattice: the lattice when nothing is written, and as written` | The settings, by default and as written. |  |
