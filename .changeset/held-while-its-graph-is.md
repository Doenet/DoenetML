---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

In the cells core, a reference in a graph or a group whose `fixed` or `fixLocation` is read from a value (`<graph fixed="$b">$A $c[1]</graph>`) is held while that value holds the graph, and no longer moves what it refers to then (#5802).
