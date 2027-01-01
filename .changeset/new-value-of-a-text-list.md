---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

In the cells core, the `newValue` an `<updateValue>` gives a list of texts or booleans is split at its spaces, as the list's own content is (#2690).
