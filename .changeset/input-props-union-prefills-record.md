---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: more input properties, as the current core has them.

- A fraction input's and a matrix input's `unionFromU` makes their boxes read a `U` that stands on its own as a union, as a math input's does.
- A fraction input's `prefillNumerator` and `prefillDenominator` can be read: each box's prefill as written.
- A choice input's `valueToRecordOnSubmit` is its `selectedIndices`.
- An index on a list input named as a field of its answer's record, as in `$a.submittedResponses.mi[2]`, is that entry of the response. It used to be an error (doenet-e0101).
