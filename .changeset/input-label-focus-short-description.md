---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---
Cells core: every input has the `label`, `focused` and `shortDescription` properties the current core has. A matrix input, a fraction input, a slider, a Parsons problem, a matching, a card sort, a subset-of-reals input and a series now take a `label`. An input's `focused` is false, since the core follows no focus. An input's `shortDescription` with none written is the empty text. Where the current core gives it another one, it is refused: an extend's or a copy's, or an input written in math with no label. A slider passes `rotateTickLabels` to its renderer. `labelIsName` splits a name into words as the spec says and keeps their case: `myPoint` is labeled `my Point`, `ABCdef` `AB Cdef`, `x2Go` `x2 Go` (#3621).
