# Screening: the tests of `<solveEquations>`

Where each of the JavaScript core's tests in `solveequations.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`solveequations.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/solveequations.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests are screened against the [`<solveEquations>`](../solveEquations.md) spec. The solutions are
numerical, so the cases check the digits both cores agree on.

## [`solveequations.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/solveequations.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 49 | solve single equation | tag spec case | `solveEquations.settings: the equation, the variable and the ends of the range follow inputs, through a reload`, `solveEquations.solutions: the solutions of a polynomial, an exponential and a trigonometric equation, in increasing order`, `solveEquations.solutions: a letter without a value leaves an equation unsolved, unless the solution doesn't depend on it` | One equation after another, and one variable after another, typed into inputs: a polynomial, an exponential, a sine, a variable with a subscript, and an equation in another letter. |  |
| 124 | solve single equation, minVar and maxVar | tag spec case | `solveEquations.settings: the equation, the variable and the ends of the range follow inputs, through a reload`, `solveEquations.solutions: the solutions of a polynomial, an exponential and a trigonometric equation, in increasing order`, `solveEquations.solutions: a solution where the two sides touch, or where a side ends, is found`, `solveEquations.solutions: two solutions close together are both found, and there is none where the sides come close and don't meet`, `solveEquations.settings: a solution at an end of the range is one, and one past an end isn't`, `solveEquations.solutions: a letter without a value leaves an equation unsolved, unless the solution doesn't depend on it` | The same with `minVar` and `maxVar` from inputs: solutions at the ends of the range, close together, where the sides touch, under a square root and with a very large or small factor. |  |
| 389 | handle bad equation | tag spec case | `solveEquations.not-solvable: an equation that can't be evaluated is a warning at the tag, and one with a letter without a value isn't` | The same equation. |  |
| 414 | solve composition of equations | tag spec case | `solveEquations.solutions: the equation may call a function made from another` | The same document. |  |
| 428 | is one thing: an index after it names nothing, and the solutions are reached by name (LISTS-1.3) | principle case | `LISTS-1.3: an index after a solveEquations names nothing`, `solveEquations.solutions: the solutions of a polynomial, an exponential and a trigonometric equation, in increasing order` | An index after the tag names nothing, with a warning; the solutions are reached by an index after `solutions`, and `numSolutions` counts them, in the second case. The message's words aren't specified. |  |
