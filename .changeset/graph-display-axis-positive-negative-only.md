---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A `<graph>` can display only half of an axis: `displayXAxis` and `displayYAxis` now accept `positiveOnly` and `negativeOnly`, along with `full` and `none`, which mean the same as `true` and `false`.

An attribute that takes both a boolean and other words, such as `simplify` on `<math>`, now follows a `<booleanInput>` it refers to: `simplify="$b"`.
