# Screening: the tests of the cells core's table of actions

Where the tests in `currentActions.test.ts` went, by the line each starts on, sorted into the
categories of the [README](../README.md#the-categories): a case under a principle or in a tag spec;
a principle or a tag statement with no case yet; the JavaScript core's internals; a duplicate of
another test; or open, with why. `src/test/principles/screening.test.ts` checks the record against
the tests and the spec files.

**Covers:**

- [`currentActions.test.ts`](../../../packages/doenetml-worker-javascript/src/test/cells/currentActions.test.ts)

## [`currentActions.test.ts`](../../../packages/doenetml-worker-javascript/src/test/cells/currentActions.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 105 | has every tag's actions, inherited ones too | JavaScript internals | | Compares the cells core's table of the actions each tag has on the JavaScript core with that core's classes, so that the table holds the actions a class inherits. It loads no document. What an action does is stated by the tag specs of the tags that have it. | |
| 119 | reads an action a parent class assigns | JavaScript internals | | Checks how the test above reads the actions of a class: a constructor that calls its parent's has the parent's actions too. | |
