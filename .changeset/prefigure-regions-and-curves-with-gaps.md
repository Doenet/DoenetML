---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

In a graph with `renderer="prefigure"`, a `<regionBetweenCurves>` or a `<curve>` of two functions is drawn where both functions have a value, such as `sqrt(x)` and `x`. Before, it and everything after it in the graph were missing. A curve of two functions with a pole, such as `1/x` and `x`, is drawn on each side of it. Before, the graph was never finished.
