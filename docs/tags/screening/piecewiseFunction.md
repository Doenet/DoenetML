# Screening: the piecewiseFunction tests

Where each of the JavaScript core's `<piecewiseFunction>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in a tag spec or under a principle;
a principle or a tag statement with no case yet; the JavaScript core's internals; a duplicate of
another test; or open, with why. A test that checks several things is sorted by the part least
covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

The tests are screened against the [`<piecewiseFunction>`](../piecewiseFunction.md) spec. Most open
rows wait on what the global extrema are on a domain with no end (#5212).

**Covers:**

- [`piecewisefunction.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/piecewisefunction.test.ts)

The last column is the tags each test carries: `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"), here mostly a function's compiled
forms. The suite is frozen, so a test's tags don't follow its category here. A test tagged
`internal` that also checks something public (a value, a point's position, what is shown) is sorted
by that.

## [`piecewisefunction.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/piecewisefunction.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 152 | heaviside function | open: pending a decision | `piecewiseFunction.pieces: a step function, by which piece holds 0, with a piece everywhere else, and pieces after it unused`, `piecewiseFunction.shown: each kind of end, one number, and otherwise`, #5212 | Six step functions, by which piece holds 0: their values and their cases. Its global extrema on a domain with no end wait on #5212. | internal |
| 195 | heaviside function, ignore extra pieces | open: pending a decision | `piecewiseFunction.pieces: a step function, by which piece holds 0, with a piece everywhere else, and pieces after it unused`, `piecewiseFunction.shown: each kind of end, one number, and otherwise`, #5212 | The same with pieces after one that holds every number, which change nothing. Its global extrema on a domain with no end wait on #5212. | internal |
| 250 | different variables | open: pending a decision | `piecewiseFunction.variables: pieces in several variables, with the function's written or not`, `piecewiseFunction.extrema: single numbers and gaps, and the global extrema`, #5212 | Pieces in several variables, with the function's written or not, on their own domains or within the function's: values and cases. Its global extrema on a domain with no end wait on #5212. | internal |
| 425 | extrema | open: pending a decision | `piecewiseFunction.extrema: at a jump, by which piece holds the number`, `piecewiseFunction.extrema: where pieces meet, within a piece, and not where an earlier piece is used`, `piecewiseFunction.shown: each kind of end, one number, and otherwise`, #5212 | The extrema of two pieces that meet at a jump, by which holds the number, and of three that meet at corners, with their cases. Its global extrema on a domain with no end wait on #5212. |  |
| 946 | extrema 2, overlap in domains | open: pending a decision | `piecewiseFunction.extrema: where pieces meet, within a piece, and not where an earlier piece is used`, `piecewiseFunction.shown: a piece is shown where no piece before it holds, a computed end that makes one number included`, #5212 | The same with overlapping domains: extrema where pieces meet, and none of a piece where an earlier one is used. Its global extrema on a domain with no end wait on #5212. |  |
| 1449 | ignore function pieces with non-numerical domain when evaluating numerically | open: pending a decision | #5199, `piecewiseFunction.pieces: a piece on an empty interval, or with a letter for an end, holds no number` | Pieces with letters for ends, and an empty interval, hold no number; the values, and the global extrema, of the one that does: the case. The test also pins `NaN` at a number no piece holds (#5199), and the lines it shows for the pieces with letters, which is not stated (an open item of the spec). | internal |
| 1541 | use single point notation | tag spec case | `piecewiseFunction.shown: a piece is shown where no piece before it holds, a computed end that makes one number included`, `piecewiseFunction.extrema: single numbers and gaps, and the global extrema`, `function.global-extrema: of a formula, with each end included or left out` | Pieces on one number, ends computed from a sine or a root, and a piece on what is left: values, cases and extrema. The test reads `NaN` at a number no piece holds from the compiled function: the second case checks that it isn't drawn there. | internal |
| 1606 | global extrema, find single points from gaps | open: unstated, checkable now | `piecewiseFunction.shown: a piece is shown where no piece before it holds, a computed end that makes one number included`, `piecewiseFunction.extrema: single numbers and gaps, and the global extrema` | A function on `(-5,5)` whose fourth piece shows through the gaps of the others, one number among them: the cases check its values, lines, extrema and global extrema. The test also pins the point given for its greatest value, 3 on a whole piece, which is not stated (an open item of the function spec). | internal |
| 1693 | latex combines pieces | open: unstated, checkable now | `piecewiseFunction.shown: pieces with one formula share a line, their numbers joined where they meet` | Pieces with one formula share a line, their numbers joined: the case. The test also has pieces with letters for ends, whose lines are not stated (an open item of the spec); they keep a later piece on a line of its own. |  |
| 1724 | latex is marked forRenderer | tag spec case | `piecewiseFunction.shown: each kind of end, one number, and otherwise` | Its LaTeX is sent to the renderer: the case reads it as drawn in a paragraph. | internal |
| 1741 | extrema of a function with piecewise function child | open: unstated, checkable now | `piecewiseFunction.nested: a function made from a piecewise function` | A function made from a piecewise function on `(-5,8]`: the case checks its lines, its extrema and the values of its global ones. The test also pins which point each is, where several have the value, or one has it and another only nears it, which is not stated (an open item of the function spec). |  |
| 1806 | extrema of piecewise functions with piecewise function children | open: pending a decision | `piecewiseFunction.nested: a piecewise function as a piece, on a domain and everywhere else`, `piecewiseFunction.pieces: a step function, by which piece holds 0, with a piece everywhere else, and pieces after it unused`, #5212 | Piecewise functions as pieces of others: values and extrema. Those of a function that is 0 for every negative number have a global minimum on a domain with no end, which waits on #5212. | internal |
| 1926 | avoidScientificNotation in piecewise function latex | tag spec case | `piecewiseFunction.shown: avoidScientificNotation on it writes out the numbers of its pieces` | `avoidScientificNotation` on it. |  |
| 1958 | a piece's maxima are as exact as its minima | tag spec case | `piecewiseFunction.extrema: a piece's extrema are its formula's, minima and maxima as exact as each other` | The extrema of a rational piece, to eight digits. |  |
| 1992 | evaluates numerically by default | open: unstated, checkable now | `piecewiseFunction.numeric: evaluated each way, in another function's formula and at a symbol, with domains written or read from a sort` | Evaluated in each way, with ends read from a sort: the case. The test also pins that `symbolic="true"` makes every evaluation a blank, which is not stated (an open item of the spec; the cells core evaluates it). |  |
