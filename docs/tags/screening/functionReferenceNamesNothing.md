# Screening: the tests of a function reference that names nothing

Where each of the JavaScript core's tests in `functionReferenceNamesNothing.test.ts` and `failedFunctionReferenceArguments.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`functionReferenceNamesNothing.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/functionReferenceNamesNothing.test.ts)
- [`failedFunctionReferenceArguments.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/failedFunctionReferenceArguments.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here; tags written on a `describe` aren't read.

The tests write `$$f(…)` where nothing, or more than one thing, is named `f`, and check the error, the
text it marks and quotes, and what is made of its arguments (DIAGNOSTICS-2.7, NAMES-1.5).

## [`functionReferenceNamesNothing.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/functionReferenceNamesNothing.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 46 | is an error in its place, coded, quoting the whole function reference (DIAGNOSTICS-2.1, DIAGNOSTICS-2.5) | principle case | `DIAGNOSTICS-2.7: a function reference that names nothing, or a name two functions have, is an error that marks it whole, in a paragraph or a math, with parentheses around its name or an index in them, and quotes it without them`, `DIAGNOSTICS-2.5: an index that isn't math, after a name that names nothing or that two components have, doesn't stop the document`, `DIAGNOSTICS-2.5: a function reference that names nothing, or a property a function doesn't have, as a point's coordinate is a blank there, and the point is made` | The table's thirteen references: an error that marks the whole reference and quotes it. An index that isn't math is in the second case, and one in a point's coordinate in the third. The words around the quote are wording. For `$$(f[$(i)])(2)` the case checks the quote only up to the index: the test expects `$$f[$(i)](2)`, and the cells core writes `$$f[$i](2)`. | DIAGNOSTICS-2.1, DIAGNOSTICS-2.4, DIAGNOSTICS-2.5, changed |
| 183 | quotes the arguments after an index (#2434) | principle case | `NAMES-1.3: an index into one function is an error at the call, whether the index is a number, a reference or an expression, one or two`, `NAMES-1.3: in a function call, an index after a group of one function, into a group of two, and past a repeat's iterations is an error at the call, and one that names an iteration's function calls it` | The test expects a warning and a blank for an index that names nothing, which DIAGNOSTICS-2.7 reverses on purpose: each is an error, with its box (#2674). The suggestion in the message is wording. |  |
| 272 | still reports a reference in its arguments (#2434) (DIAGNOSTICS-2.1, DIAGNOSTICS-2.4) | principle case | `DIAGNOSTICS-2.4: a reference that names nothing in the arguments of a function reference that names nothing is an error too, each with its box`, `DIAGNOSTICS-2.4: a function reference that names nothing, written in the arguments of another, and a reference in a math in the arguments, are each an error with its box`, `NAMES-1.5: a group, and a name in it or in a case, in the arguments of a function reference that names nothing are named from beside it`, `NAMES-1.5: a name in the arguments of a function reference that names nothing is found through an enclosing name and by an extend, and is found first beside the reference`, `DIAGNOSTICS-2.5: a function reference that names nothing, or a property a function doesn't have, as a point's coordinate is a blank there, and the point is made` | Each reference in the arguments that names nothing is an error of its own, and names in the arguments are found from beside it. In a point's coordinate, the last case has the function reference; that a reference in its arguments is an error too is the rule of the first two. | DIAGNOSTICS-2.1, DIAGNOSTICS-2.4, DIAGNOSTICS-2.5, changed |

## [`failedFunctionReferenceArguments.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/failedFunctionReferenceArguments.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 38 | makes a component named in them, which its name names | principle case | `NAMES-1.5: names in the arguments of a function reference that names nothing are made` | The function reference is the one error, and `$m` is the math in its arguments. | NAMES-1.5, DIAGNOSTICS-2.1, DIAGNOSTICS-2.5, changed |
| 55 | reaches a component named in them through an enclosing name, and an extend of it | principle case | `NAMES-1.5: a name in the arguments of a function reference that names nothing is found through an enclosing name and by an extend, and is found first beside the reference` | Through the section's name and by an extend. | NAMES-1.5, DIAGNOSTICS-2.1, DIAGNOSTICS-2.5, changed |
| 67 | declares a name in them where the reference is, as a setup there would | principle case | `NAMES-1.5: a name in the arguments of a function reference that names nothing is found through an enclosing name and by an extend, and is found first beside the reference`, `NAMES-1.5: a name in the arguments of a function reference that names nothing makes the same name ambiguous beside it and from further out, as one in a setup there does` | Beside the reference the name in the arguments is found first; from further out, and beside another of the name, it is ambiguous, as one in a `<setup>` there is. | NAMES-1.5, DIAGNOSTICS-2.1, DIAGNOSTICS-2.5, changed |
| 107 | reports a reference in them that names nothing, with the function reference | principle case | `DIAGNOSTICS-2.4: a reference that names nothing in the arguments of a function reference that names nothing is an error too, each with its box` | An error for each, which quotes its reference. | NAMES-1.5, DIAGNOSTICS-2.1, DIAGNOSTICS-2.5, changed |
| 122 | makes what is named in the arguments of nested function references that name nothing | principle case | `DIAGNOSTICS-2.4: a function reference that names nothing, written in the arguments of another, and a reference in a math in the arguments, are each an error with its box` | An error for each function reference, and the name in the inner one's arguments is found. | NAMES-1.5, DIAGNOSTICS-2.1, DIAGNOSTICS-2.5, changed |
