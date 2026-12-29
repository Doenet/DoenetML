# Screening: the `<equilibriumPoint>`, `<equilibriumLine>` and `<equilibriumCurve>` tests

Where each of the JavaScript core's `<equilibriumPoint>`, `<equilibriumLine>` and `<equilibriumCurve>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in the tag specs,
[`equilibriumPoint.md`](../equilibriumPoint.md), [`equilibriumLine.md`](../equilibriumLine.md) and [`equilibriumCurve.md`](../equilibriumCurve.md), or under a principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`equilibriumpoint.test.ts`](../../../packages/doenetml-worker-javascript/src/test/dynamicalsystem/equilibriumpoint.test.ts)
- [`equilibriumline.test.ts`](../../../packages/doenetml-worker-javascript/src/test/dynamicalsystem/equilibriumline.test.ts)
- [`equilibriumcurve.test.ts`](../../../packages/doenetml-worker-javascript/src/test/dynamicalsystem/equilibriumcurve.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

A case can't check a drag of an `<equilibriumCurve>` yet: the cells core's headless adapter doesn't
pass one. No test here drags one.

## [`equilibriumpoint.test.ts`](../../../packages/doenetml-worker-javascript/src/test/dynamicalsystem/equilibriumpoint.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 10 | equilibriumPoint change stable | tag spec case | `equilibriumPoint.switchable: four points and an extend of their graph, switched by inputs and by clicks on either` | Four points and an extend of their graph: `stable` not written, `false` and from two inputs, switched by the inputs and by the switch action on the point or on its extend. The case switches by a click, as a reader does. |  |

## [`equilibriumline.test.ts`](../../../packages/doenetml-worker-javascript/src/test/dynamicalsystem/equilibriumline.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 10 | equilibriumLine change stable | tag spec case | `equilibriumLine.switchable: four lines and an extend of their graph, switched by inputs and by clicks on either` | Four lines and an extend of their graph: `stable` not written, `false` and from two inputs, switched by the inputs and by the switch action on the line or on its extend. The case switches by a click, as a reader does. |  |

## [`equilibriumcurve.test.ts`](../../../packages/doenetml-worker-javascript/src/test/dynamicalsystem/equilibriumcurve.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 10 | equilibriumCurve change stable | tag spec case | `equilibriumCurve.switchable: four curves and an extend of their graph, switched by inputs and by clicks on either` | Four curves and an extend of their graph: `stable` not written, `false` and from two inputs, switched by the inputs and by the switch action on the curve or on its extend. The case switches by a click, as a reader does. | internal |
