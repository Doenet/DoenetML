---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

On a `<graph>` with an axis from a larger number to a smaller one, such as `xMin="8" xMax="-6"`, a `<curve>` of a function is drawn only over the function's `domain`. It was drawn over the whole graph.
