# Screening: the tests of when two maths are equal

Where each of the JavaScript core's tests in `mathExpressionsEquality.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`mathExpressionsEquality.test.ts`](../../../packages/doenetml-worker-javascript/src/test/math/mathExpressionsEquality.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

One test, run for each of a table's pairs of maths, compares them in a `<boolean>` four ways: equal,
as written (`symbolicEquality`), simplified first, and expanded too.

## [`mathExpressionsEquality.test.ts`](../../../packages/doenetml-worker-javascript/src/test/math/mathExpressionsEquality.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 1053 | equivalences ${info.expr1} = ${info.expr2} | tag spec case | `boolean.symbolic-equality: integrals are equal with dx before or after the integrand, and not with another integrand or other limits`, `boolean.symbolic-equality: a tuple equals a vector and an interval, sums and multiples of vectors are worked out, and a vector is no interval`, `boolean.symbolic-equality: matrices are added and multiplied when they are simplified`, `boolean.symbolic-equality: angles and line segments are the same named from either end`, `boolean.symbolic-equality: percents, degrees and dollars are what they stand for, and not the plain number`, `boolean.symbolic-equality: an inverse function by either of its names, and a power of a function written on its name`, `boolean.symbolic-equality: logarithms and counts of choices are worked out when they are simplified`, `boolean.symbolic-equality: vectors with an arrow, statements with exists, forall, union and intersect, and a not`, `boolean.symbolic-equality: exponentials that differ by a constant, however small, are not equal, alone, in a tuple or in an equation`, `boolean.symbolic-equality: a product, a complex number and a plus or minus sign` | The cases have every pair of the table, by kind, each compared the same four ways. |  |
