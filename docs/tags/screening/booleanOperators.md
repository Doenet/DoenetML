# Screening: the boolean operator tests

Where each of the JavaScript core's boolean operator tests went, by the line it starts on, sorted
into the categories of the [README](../README.md#the-categories): a case in a tag spec or under a
principle; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`booleanoperators.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/booleanoperators.test.ts)
- [`booleanoperatorsonmath.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/booleanoperatorsonmath.test.ts)

The last column is the tags each test carries; none of these tests has any. The suite is frozen,
so a test's tags don't follow its category here.

The tests are screened against the specs of the tags they test (`<not>`, `<and>`, `<or>`, `<xor>`,
`<iff>`, `<implies>`, `<isInteger>`, `<isNumber>` and `<isBetween>`), and the words `and`, `or`
and `not` written in a condition against boolean.logic, whose cases are joined by the operator
cases that write the words over references that change, and by ATTRIBUTES-1.3's case of a `hide`
written as `not $bi`. Each test reads a value it also shows: what a `<boolean extend>` of an input
is, read beside each operator, the cases show.

## [`booleanoperators.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/booleanoperators.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 14 | not | tag spec case | `not.value: the negation of a word, a boolean and a reference, as the boolean changes` | A `<not>` of an extend of a boolean input, of `true` and of `false`, the input and its extend, before and after the input is checked: the case checks each, with the extend shown, and `<not>$bi</not>` and the word `not $bi` beside them. |  |
| 58 | not when | tag spec case | `not.value: the negation of a condition, as it changes` | A `<not>` of a `<when>` comparing an extend of a math input with 1: `true` while the input is blank, `false` at 2 and `true` at 1, with the input and the extend following; the case checks each, the extend shown and read by reference. |  |
| 194 | and | tag spec case | `and.value: each of three booleans, with true and with false beside them, as they change, and the word and` | An `<and>` of three boolean inputs, and of them with `true` and with `false`, and an extend of each input, as the inputs are checked one by one: the case checks each step, with the extends shown, and the word `and` over the same references. |  |
| 232 | or | tag spec case | `or.value: any of three booleans, with true and with false beside them, as they change, and the word or` | As 194, for `<or>`, with the word `or`. |  |
| 270 | xor | tag spec case | `xor.value: exactly one of three booleans, with true and with false beside them, as they change` | As 194, for `<xor>`: `true` when exactly one operand is, so three `true`s are `false`, as xor.value states. |  |
| 312 | show point based on <xor> logic | principle case | `ATTRIBUTES-1.3: a point's hide written as not a reference is recomputed` | A point in a graph with `hide="not $bi"`, hidden while the input is unchecked and shown once it is checked: the case checks what the graph draws and `$P.hide` at each step. The test uses no `<xor>`, whatever its name says. The cells core refuses `hide` written as an expression on a point (#3010). |  |
| 348 | iff | tag spec case | `iff.value: three booleans all the same, with true and with false beside them, as they change` | As 194, for `<iff>`: `true` when the operands are all the same. |  |
| 386 | show point based on <iff> logic | duplicate | `312: show point based on <xor> logic` | The same document and checks as 312. |  |
| 422 | implies | tag spec case | `implies.operands: three or more operands, written or by reference, are an error, with an error box in its place`, `implies.value: the first implies the second, written as words and references, as they change` | Each `<implies>` of the test has three operands (`$bi1 $bi2 $bi3`, `$bi1 $bi2 true`, `$bi1 $bi2 false`), and the test pins them `false` whatever the inputs are, as both cores make them. The maintainer decided an implies of three or more operands is an error at load, with an error box in its place (implies.operands), so the spec reverses on purpose what the test pins (#4838, #4839); the operands case checks three and four operands, words and references, at load and after an input changes. The extends of the inputs, and what an implies of two operands is, the value case checks. |  |
| 468 | show point based on <implies> logic | duplicate | `312: show point based on <xor> logic` | The same document and checks as 312. |  |

## [`booleanoperatorsonmath.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/booleanoperatorsonmath.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 13 | isinteger, is number | open: pending a decision | #3501, `isInteger.value: as an input changes, of a math, a number and half of each, with isinteger() too`, `isNumber.value: a number however written, and a math with a letter, NaN or a blank, as an input changes, with isnumber() too`, `VALUES-2.9: isnumber() reads the expression as written` | `<isInteger>`, `<isNumber>`, `isinteger(…)` and `isnumber(…)` of a math input, of a `<number>` of it, and of half of each, with `5` and `5.3`, as the input is blank and then `36`, `37`, `37.1`, `42/3`, `x`, `\sqrt{4}`, `2\sin(\pi/4)^2`, `-0` and `0/0`: the two cases check each step, and `-39.6/3.3` too, an integer whether its decimals are read exactly or in floating point within roundoff, as isInteger.value says. Open: the test also pins an isNumber of `10/0` and of `10/-0` `false`, and whether an infinity is a number is #3501; and `1E-300` a number that isn't an integer, which both cores make so only because `E` evaluates to Euler's number (`1 E - 300` is -297.28…); `E` has no numerical value (math.scientific-notation, #4833), so the spec reverses that on purpose, and `math.scientific-notation: E has no numerical value` checks `<isNumber>E</isNumber>` and `<number>1E-300</number>`. |  |
| 250 | isinteger, is number | tag spec case | `isBetween.value: between limits in either order, included or strict, as the value, the limits and strict change` | An `<isBetween>` whose value, `limits` and `strict` are inputs, through the test's steps: blank (`false`), equal limits with and without `strict`, the value at a limit and inside, and limits written in reverse: the case takes the same steps. |  |
| 411 | isBetween is false for a math that is not a constant | tag spec case | `isBetween.value: a math with a letter isn't between the limits, even one that would cancel` | An `<isBetween limits="-1 5">`, strict and not, of a math input: `true` at 2, and `false` at `y`, `x-x`, `y+1` and `0y`: the case takes the same steps. |  |
