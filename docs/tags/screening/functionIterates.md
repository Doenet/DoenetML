# Screening: the `<functionIterates>` tests

Where each of the JavaScript core's `<functionIterates>` tests went, by the line it starts on,
sorted into the categories of the [README](../README.md#the-categories): a case in the tag spec,
[`functionIterates.md`](../functionIterates.md), or under a principle; a principle or a tag
statement with no case yet; the JavaScript core's internals; a duplicate of another test; or open,
with why. A test that checks several things is sorted by the part least covered, and the cases that
check the rest are named beside it. `src/test/principles/screening.test.ts` checks the record
against the tests and the spec files.

**Covers:**

- [`functioniterates.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/functioniterates.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

Most of these tests build the function from math inputs, a variable, a formula, an initial value
and a count each typed by the reader, and change them in turn. Iterating a function whose formula
or initial value holds symbols is open (#354), and so is a numerical function at a value it has
none for: those parts are what keeps several rows open.

## [`functioniterates.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/functioniterates.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 29 | 1D user-defined function | open: pending a decision | #354, `functionIterates.follows: the count, the initial value and the formula from math inputs, and a reload` | A function `ax` of a typed variable, from a typed initial value `3v`, iterated a typed number of times: the iterates are symbolic (`3av`, `3a²v`, …), shown in an `<m>` through a math list extending them. Changing the formula, the count and the initial value recomputes them, which the case checks with numbers; iterating symbolically is open (#354). The test also changes the variable to one the formula doesn't hold, which makes each iterate the formula itself, `bx²`; no case checks that. |  |
| 157 | 1D user-defined numerical function | open: unstated, checkable now | `functionIterates.follows: the count, the initial value and the formula from math inputs, and a reload`, `functionIterates.iterates: the iterates, the final iterate, and with the initial value` | The same with `symbolic="false"`: `6, 18, 54`, then `2x^2` from 1/4 shown to 10 digits, recomputed as the inputs change, which the cases check for a function that isn't numerical, with whole numbers. The variable changed to one the formula doesn't hold makes each iterate `NaN`, and `y+5` gives `5.25…`: what a numerical function gives where its formula is a constant in another symbol is stated nowhere. |  |
| 369 | 2D linear function | tag spec case | `functionIterates.follows: a function of two variables, its variables, a coefficient, the initial value and the count from math inputs`, `functionIterates.vector: each iterate is a tuple` | `(ax+by, cx+dy)` with both variables, every coefficient, the initial value and the count typed: the iterates are the matrix's powers applied to the initial value, recomputed as each input changes. The case types one variable and one coefficient. | internal |
| 386 | 2D linear function, with alt vectors | tag spec case | `functionIterates.vector: a formula and an initial value written as vectors in angle brackets iterate as tuples do, and the initial value is shown as written` | The test at line 369 with angle-bracket vectors `⟨ ⟩` for the formula and the initial value, a math input's: the iterates are the same, as a coefficient, the initial value and the count are typed. The case names its variables in the text; they are typed in line 369's case. | internal |
| 406 | warning for scalar function of two variables | tag spec case | `functionIterates.mismatch: a function of two inputs and one output, an error at function` | A function of two variables with one output: a diagnostic at `function="$f"`. The test checks a warning (`w0056`); the statement makes it an error, and the case fails on the JavaScript core for that (#4292). |  |
| 431 | change dimensions | tag spec case | `functionIterates.mismatch: a formula, variables and an initial value from math inputs are an info at load, and the iterates blank until all three have one size` | Typed variables, formula and initial value change the function's dimension from 2 to 3: the iterates are blank while the sizes differ, and come back when they agree. The function is `symbolic`, but every iterate is a tuple of numbers, so nothing here waits on #354. The test also reads the private `numDimensions`. | internal |
| 527 | change dimensions, numerical | tag spec case | `functionIterates.iterates: a numerical function's iterates from an initial value with a symbol in it are NaN`, `functionIterates.mismatch: a formula, variables and an initial value from math inputs are an info at load, and the iterates blank until all three have one size` | The test at line 431 with `symbolic="false"`: blank iterates while the sizes differ, and a function of three variables iterates, which the second case checks for a function that isn't numerical. An initial value with a symbol in it, `(2,1a)`, gives `NaN` entries, as an evaluation of a numerical function does (`evaluate.symbolic`). | internal |
| 665 | a symbolic initial value never yields the orbit of the origin | open: pending a decision | #354 | With `forceNumeric`, an initial value `(a,b)` gives `NaN` entries, and a scalar `a` a blank, not the iterates of the origin. Whether iterates are forced numeric, and `forceNumeric` itself, are open (#354). | internal |
| 708 | is a collection: shows its iterates as a list, and an index selects one (LISTS-1.3) | tag spec case | `functionIterates.collection: written in text it shows its iterates, and an index picks one`, `functionIterates.follows: the count, the initial value and the formula from math inputs, and a reload` | Written in a paragraph it shows `2, 4, 8`; `$fi[2]`, `numItems`, `<sum>`, `.iterates` and `.finalIterate`; then a typed count of 4. The cases check each, and a count typed by the reader. After the typed count, the cases check only `.iterates` and `.finalIterate`; the test checks the rest again too. |  |
