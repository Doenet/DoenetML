# Screening: the `<intervalList>` tests

Where each of the JavaScript core's `<intervalList>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in a tag spec, or under a
principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`intervallist.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/intervallist.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

## [`intervallist.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/intervallist.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 30 | intervalList and rounding, from strings | tag spec case | `list.typed-tags: the display settings reach the ends of the intervals written as text in a list of intervals, and an extend and a copy keep them` | The display settings of a list of intervals, in the list, an extend and a copy, and in extends and copies of the section they are in. The case writes `<list type="interval">`: `<intervalList>` is being phased out (#2678). |  |
| 113 | compare unordered interval lists | tag spec case | `boolean.lists: lists of intervals and of numbers, unordered as an input says, in an extend and a copy too` | Lists of intervals compared in any order while an input says so, extended and copied. The case writes `<list type="interval">`. |  |
