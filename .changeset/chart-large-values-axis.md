---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A `<chart>` of large values close together, such as `1000000000000001 1000000000000002 1000000000000003`, has an axis that holds them, numbered at each. Both ends of the axis were the same number, and nothing was drawn.
