# Screening: the `<slopeField>` tests

Where each of the JavaScript core's `<slopeField>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in the tag spec,
[`slopeField.md`](../slopeField.md), or under a principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`slopeField.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/slopeField.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests read the definitions of a field's function that the core sends its renderer, and evaluate them as the
renderer does; the cases check the marks they give (`renders`, `marks`). They cover the
`<vectorField>` too, whose cases are in [`vectorField.md`](../vectorField.md).

## [`slopeField.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/slopeField.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 32 | slopeField takes a two-input function by reference | tag spec case | `slopeField.marks: a function by reference, by its own variables, of two or of one` | A function of two variables by reference. | internal |
| 60 | slopeField accepts a one-input function | tag spec case | `slopeField.marks: a function by reference, by its own variables, of two or of one` | A function of one variable by reference: the same slope all the way up. | internal |
| 88 | reads a bare expression as a function of x and y | tag spec case | `slopeField.marks: an expression of x and y, of x alone, and with another symbol`, `vectorField.arrows: an expression, and a function by reference, by its own variables` | Expressions of `x` and `y`, one of `x` alone, and a vector. | internal |
| 141 | leaves a referenced function's own variables alone | tag spec case | `slopeField.marks: a function by reference, by its own variables, of two or of one`, `vectorField.arrows: an expression, and a function by reference, by its own variables` | Functions of `u` and `v` and of `t`, by reference, by their own variables. | internal |
| 186 | slopeField reports no function when none is given | tag spec case | `slopeField.not-its-function: nothing in it, or only spaces, draws no marks, with a warning at it` | An empty field and one with spaces draw nothing. The test has no warning on purpose, as the editor leaves an empty tag while the author types; the case has one at each, as a tag without content it needs (DIAGNOSTICS-2.1, #5461). | internal |
| 220 | refuses a label child rather than accepting one it cannot draw | tag spec case | `slopeField.not-its-function: a label in it does nothing, with a warning at it` | A label beside an expression, which is still read. The test's warning is at the field, the case's at the label (#5232). | internal |
| 259 | slopeField exposes grid defaults and honors overrides | tag spec case | `slopeField.lattice: the settings when nothing is written, and as written` | The settings, by default and as written. |  |
| 285 | vectorField takes a two-output function | tag spec case | `vectorField.arrows: an expression, and a function by reference, by its own variables` | A function of two outputs by reference. | internal |
| 318 | warns, rather than drawing nothing in silence, when the function has the wrong number of outputs | tag spec case | `slopeField.not-its-function: a function of two outputs, written or a reference to one, draws no marks, with a warning at the field`, `vectorField.not-its-function: a function of one output, written or a reference to one, draws no arrows, with a warning at the field` | An expression of one output in a vector field, and one of two in a slope field: a warning at each. The cases check where the warning is and its code, not its words, which name the other tag. | internal |
| 371 | reads a bare expression with the variables the field names | tag spec case | `slopeField.variables: an expression in the variables named`, `vectorField.arrows: an expression, and a function by reference, by its own variables` | `variables` on each kind of field. | internal |
| 412 | lets the variable names be references, which keep tracking what they name | tag spec case | `slopeField.variables: variables from maths a button changes trade places`, `slopeField.variables: variables a reader types, with an info at load that stays` | Two math inputs whose letters trade places. The case has buttons change them, and another an input, with an info (DIAGNOSTICS-2.9). | internal |
| 467 | takes an explicit function child as it stands, ignoring the field's variables | tag spec case | `slopeField.variables: variables beside a function, a reference to one or nothing do nothing, with a warning` | A `<function>` with its own variables, beside `variables` on the field. | internal |
| 506 | says the field's variables did nothing when there is no expression | tag spec case | `vectorField.not-its-function: nothing in it, with variables, draws no arrows, with a warning at each` | `variables` on an empty vector field. The case has a warning at the field too (#5461). | internal |
| 541 | keeps a one-input function child's domain | tag spec case | `slopeField.marks: a function written in it, with a domain, draws no mark outside it` | A function of one variable with a domain. | internal |
| 578 | survives a piecewise function whose pieces have symbolic domains | tag spec case | `slopeField.marks: a piecewise function's slope is its piece's, and one whose pieces end at a symbol has none` | A piecewise function whose pieces end at a symbol: the document loads. | internal |
| 611 | vectorField normalize defaults to false and can be set | tag spec case | `vectorField.arrows: normalize, off unless written, and the length of an arrow` | `normalize`, off by default. |  |
