---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A `<slopeField>` or `<vectorField>` whose function has no value at some points, such as `sqrt(y)`, is drawn at the others in a graph with `renderer="prefigure"`. Before, the field and everything after it in the graph were missing, with a warning. A slope field has an upright mark where a logarithm is infinite, and no mark at 0/0.
