---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A graph drawn by PreFigure whose `xMin` is greater than its `xMax`, or whose `yMin` is greater than its `yMax`, has its grid, its functions' graphs and the numbers on its axes. PreFigure left them out.

`$curve.parMin` and `$curve.parMax` of a function's curve in such a graph run from the smaller number to the larger.
