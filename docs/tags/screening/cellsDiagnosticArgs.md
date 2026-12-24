# Screening: the test of the cells core's diagnostic args

Where the test in `cellsDiagnosticArgs.test.ts` went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case under a principle or in a tag spec;
a principle or a tag statement with no case yet; the JavaScript core's internals; a duplicate of
another test; or open, with why. `src/test/principles/screening.test.ts` checks the record against
the tests and the spec files.

**Covers:**

- [`cellsDiagnosticArgs.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/cellsDiagnosticArgs.test.ts)

## [`cellsDiagnosticArgs.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/cellsDiagnosticArgs.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 126 | send every placeholder their catalog entry reads | open: pending a decision | #4800 | Loads every spec case on the cells core and checks that each coded diagnostic sends the args its catalog entry reads, in its text and its selectors, so a reader in another language sees the entry rather than the English message. No spec states which args a diagnostic sends, or when a translation is shown in place of the core's message: that is the policy #4800 records, and a case reads a diagnostic's code and message, not its args. |  |
