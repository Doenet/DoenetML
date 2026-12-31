---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

In a graph with `renderer="prefigure"`, a function such as `x^(1/2)` or `sin(x)/x` is drawn wherever it has a value. Before, it was missing from the first point without one on: all of `x^(1/2)`, and `sin(x)/x` to the right of 0.
