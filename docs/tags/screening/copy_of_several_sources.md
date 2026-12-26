# Screening: the tests of a copy of several sources

Where each of the JavaScript core's tests in `copy_of_several_sources.test.ts` went, by the line it
starts on, sorted into the categories of the [README](../README.md#the-categories): a case under a
principle or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's
internals; a duplicate of another test; or open, with why. A test that checks several things is
sorted by the part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`copy_of_several_sources.test.ts`](../../../packages/doenetml-worker-javascript/src/test/copying/copy_of_several_sources.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here; tags written on a `describe` aren't read.

One test calls a function of the core; the other shows a repeat again by a reference as the repeat
nested in its middle iteration changes length.

## [`copy_of_several_sources.test.ts`](../../../packages/doenetml-worker-javascript/src/test/copying/copy_of_several_sources.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 17 | clears the counts from the source it remakes on | JavaScript internals |  | The counts a function of the core clears. | internal |
| 40 | keeps its replacements in order as a middle source grows and shrinks | principle case | `REFERENCES-1.3: a reference to a repeat whose middle iteration holds a repeat shows every point in order, with commas, as that one grows, empties and shrinks` | The points and their commas at each of the six lengths. |  |
