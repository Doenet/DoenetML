# Screening: the tests of `<when>`

Where each of the JavaScript core's tests in `when.test.ts` went, by the line it starts on,
sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals;
a duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`when.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/when.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here; tags written on a `describe` aren't read.

These tests read a `<when>` written on its own, outside an answer, with `matchPartial`. No tag
spec states `<when>` yet; an award's `<when>` is the answer spec's (`answer.when-condition`,
`answer.match-partial`).

## [`when.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/when.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 10 | value, fractionSatisfied, conditionSatisfied are public | open: another spec | `<when>` | A `<when>` written alone, with `matchPartial`: its `value`, `conditionSatisfied` and `fractionSatisfied`, read through tags made from them, follow an input (`fractionSatisfied` 0, 0.5, 1). No spec of `<when>` outside an answer is written; `answer.match-partial` states partial credit in an award. |  |
| 90 | fraction satisfied on 2x2 matrix compare | open: another spec | `<when>` | `fractionSatisfied` of `<when matchPartial>` comparing 2×2 matrices is the part of the entries that match (`0.25`, `0.75`, …). `answer.match-partial` states the part credit for an array in an award, with a matrix case, but not the `fractionSatisfied` of a `<when>` read on its own: the `<when>` spec's, as at 10. |  |
| 206 | fraction satisfied on mismatched size matrix compare | open: another spec | `<when>` | The same for matrices of different sizes, counted over the larger rows and columns (`0.5` for `[1]` against `[1 8]`, `0.25` for a row against a column). The `<when>` spec's, as at 10. |  |
