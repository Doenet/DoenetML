---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

In the cells core, a function of a pair evaluated alone, `$$f(3)`, is the point where a point is read: the content or `coords` of a `<point>`, the `center` of a `<circle>` or a `<rectangle>`, the `displacement` of a `<vector>` and the `anchor` of a `<text>` (#5958).
