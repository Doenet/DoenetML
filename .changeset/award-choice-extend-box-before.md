---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: an `<award>` or a `<choice>` made with `extend` or `copyWithState` is an error at it, with its box drawn just before the answer or choice input holding it, which works without it; a choice input no longer becomes an error box for such a choice (#3705).
