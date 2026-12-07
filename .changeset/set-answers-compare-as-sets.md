---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A set answer compares as a set: a single value no longer matches a set of one, and under `symbolicEquality` a set's repeated elements count.

- **Breaking: a single value never matches a set,** even a set of one element, in an award, a `<when>` or an `=`: `HT` gets no credit for an award `{HT}`, and `{HT}` none for an award `HT`, so `<award credit="0">HT</award>` next to `<award>{HT}</award>` now catches a response without braces. With `matchPartial`, `x` gets no partial credit against `{x, y}` (it got 1/2). Parentheses, square brackets and angle brackets around one value still just group it, so `(x)`, `[x]` and `⟨x⟩` match `x` and not `{x}`. The same holds for the elements `elementof` and `subset` compare: `x elementof {{x}, y}` is now false.
- **Breaking: under `symbolicEquality`, each element of a set counts as often as it is written,** in the award and in the response: `{HT, TH, TH}` doesn't match `{HT, TH}`. Order still doesn't matter. Without `symbolicEquality`, repeated elements still don't count, as in mathematics.

Closes #2792.
