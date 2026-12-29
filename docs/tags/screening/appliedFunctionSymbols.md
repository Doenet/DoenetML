# Screening: the tests of the functions a formula may use

Where each of the JavaScript core's tests in `appliedFunctionSymbols.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`appliedFunctionSymbols.test.ts`](../../../packages/doenetml-worker-javascript/src/test/math/appliedFunctionSymbols.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests call math-expressions directly, with no document. What they check, that each function has a
value wherever a formula is computed, holds of both cores, so they are screened like the rest.

## [`appliedFunctionSymbols.test.ts`](../../../packages/doenetml-worker-javascript/src/test/math/appliedFunctionSymbols.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 139 | has a probe for every spelling an author can type | JavaScript internals |  | The table of the tests below has each name in the core's own two lists. |  |
| 143 | %s compiles and evaluates through f() | tag spec case | `math.functions: each function a formula may use has its value at a number, in a function and in a number` | Each function computed as a `<function>` is drawn: the case evaluates each at the same number. |  |
| 148 | %s evaluates through the engine's own evaluator | tag spec case | `math.functions: each function a formula may use has its value at a number, in a function and in a number` | Each computed as a `<number>` is: the same functions and numbers. |  |
| 171 | $name at x=$x | tag spec case | `math.functions: the determinant and the trace of a matrix are numbers, equal to their value` | A determinant and a trace of a matrix, as a number, as a function's value and in a comparison. |  |
