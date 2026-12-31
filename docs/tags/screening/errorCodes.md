# Screening: the tests of the codes errors carry

Where each of the JavaScript core's tests in `errorCodes.test.ts`, `errorRendererState.test.ts`, `errorsAfterLoad.test.ts` and `errorsAfterLoadInProduction.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`errorCodes.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/errorCodes.test.ts)
- [`errorRendererState.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/errorRendererState.test.ts)
- [`errorsAfterLoad.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/errorsAfterLoad.test.ts)
- [`errorsAfterLoadInProduction.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/errorsAfterLoadInProduction.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here; tags written on a `describe` aren't read.

Most of the tests call the JavaScript core's own functions: how an error's code and arguments travel
to its box and to the list of diagnostics, and how the core treats an error found after load (Tier 3
of diagnostics.md). Which code a condition gets, and the words of its message, are not the rule.

## [`errorCodes.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/errorCodes.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 29 | carries the code and arguments onto the `_error` it becomes | JavaScript internals |  | How the JavaScript core carries a diagnostic's code and arguments onto the component it makes for an error. | DIAGNOSTICS-2.8, internal |
| 70 | leaves an uncoded error uncoded rather than inventing a code | JavaScript internals |  | How the JavaScript core carries a diagnostic's code and arguments: an error with no code gets none. | internal |
| 95 | renders its message from the English catalog | JavaScript internals |  | That a thrown error's message comes from the English catalog. | internal |
| 119 | adds nothing when the source has no code to give | JavaScript internals |  | How the JavaScript core carries a diagnostic's code and arguments: a source with no code. | internal |
| 129 | takes the code from a diagnostic record | JavaScript internals |  | How the JavaScript core carries a diagnostic's code and arguments, from a record. | internal |
| 151 | reads the slot off an `_error` component's state | JavaScript internals |  | How the JavaScript core carries a diagnostic's code and arguments, from an error component's state. | internal |
| 167 | ignores a code no registry entry defines | JavaScript internals |  | How the JavaScript core carries a diagnostic's code and arguments: a code no registry entry defines is ignored. | internal |
| 182 | drops arguments that aren't a record | JavaScript internals |  | How the JavaScript core carries a diagnostic's code and arguments: arguments that aren't a record are dropped. | internal |
| 193 | reaches the record for an attribute a component doesn't have | principle case | `DIAGNOSTICS-2.4: an attribute the tag doesn't have is an error at the attribute; the tag is made, a box after it`, `DIAGNOSTICS-2.8: an attribute a paragraph, a number or a point doesn't have, with a value or none, is an error at it, and the attributes the tag has still apply` | One error at the attribute. Its code and its message's words are not the rule (Tier 3 of diagnostics.md). |  |
| 220 | reaches the record for an unknown component type | principle case | `DIAGNOSTICS-1.2: an unknown child shows its box in its place` | One error at the unknown tag. Its code and its message's words are not the rule (Tier 3 of diagnostics.md). |  |
| 238 | reaches the record for an attribute in another case, with its suggestion | principle case | `NAMES-1.1: a NAME beside a name is another attribute, one the tag doesn't have, an error at it that suggests name, and the tag keeps its name` | One error, at `NAME`. Its message suggests `name` (NAMES-1.1): the case checks that it holds both names, as written. | DIAGNOSTICS-2.8 |

## [`errorRendererState.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/errorRendererState.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 24 | exposes the code and arguments a coded error arrived with | open: needs a format feature | `a renders field` | The code and the arguments sent with an error's box: the box's message in the reader's language is drawn from it, and no check reads an error box's message. The document's `displayDigits` with no value leaves the tag made without it now (DIAGNOSTICS-2.8). | internal |
| 52 | codes the box a `<select>` replaces itself with | open: needs a format feature | `a renders field` | The same for the box a `<select>` in error shows: the box's message in the reader's language is drawn from it, and no check reads an error box's message. | internal |
| 88 | takes the source location apart instead of only spelling it out | principle case | `DIAGNOSTICS-1.2: a box says the line its error is on, or the first and the last` | The line the box says its error is on. The case has an unknown tag, as the test's error, an attribute with no value, leaves the tag made now (DIAGNOSTICS-2.8). | internal |
| 116 | says when an error spans more than one line | principle case | `DIAGNOSTICS-1.2: a box says the line its error is on, or the first and the last` | The lines the box says its error is on, for one that spans several. | internal |

## [`errorsAfterLoad.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/errorsAfterLoad.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 28 | is reported as it is before load | JavaScript internals |  | The JavaScript core's `DiagnosticsManager`, called directly: an error before the end of load. |  |
| 38 | is recorded, to fail the test, in development and tests | JavaScript internals |  | The JavaScript core's `DiagnosticsManager`, called directly: an error after load is recorded, to fail a test. |  |
| 50 | is a warning in production, kept once | JavaScript internals |  | The JavaScript core's `DiagnosticsManager`, called directly: an error after load is a warning in production. |  |
| 62 | given by a condition, is also an assertion or a warning | JavaScript internals |  | The JavaScript core's `DiagnosticsManager`, called directly: the same for an error given by a condition. |  |
| 79 | is not one when reported at load and again later | JavaScript internals |  | The JavaScript core's `DiagnosticsManager`, called directly: an error reported at load isn't one after it. |  |
| 93 | is not one when reported at load, after the cap has dropped it | JavaScript internals |  | The JavaScript core's `DiagnosticsManager`, called directly: the same once the cap has dropped it. |  |
| 115 | warnings and infos after load are reported as they are | JavaScript internals |  | The JavaScript core's `DiagnosticsManager`, called directly: warnings and infos after load. |  |

## [`errorsAfterLoadInProduction.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/errorsAfterLoadInProduction.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 69 | is a warning, with the component missing | JavaScript internals |  | How the JavaScript core shows an error it finds only after load, as a warning in production (Tier 3 of diagnostics.md). Its document, a math made from a list, is an error at load now (REFERENCES-2.2). | DIAGNOSTICS-1.1, internal |
| 92 | control: in development and tests, it is an error, recorded | JavaScript internals |  | How the JavaScript core records the same error in its tests. | internal |
