---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: a reference in a container with a `styleNumber` always takes the container's style when its source writes none. In `<p styleNumber="3">$n</p>`, the number was in the page's text color when something else on the page read `$n.styleNumber` (#5166). An entry of a list of points that names a point with a `styleNumber` is in that point's style.
