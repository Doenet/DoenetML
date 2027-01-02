---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

In the cells core, a chain of more than 64 `<updateValue>`s, each with `triggerWith` on the one before, runs whole instead of stopping silently (#3016).
