---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: a `<selectFromSequence>` of several picks with `fixed="false"` (or `fixed` read from elsewhere) loads when its first pick is read: each pick reads the one draw, where the first pick's had read the value written over it and loaded as a cycle. A write to one pick leaves the others as drawn.
