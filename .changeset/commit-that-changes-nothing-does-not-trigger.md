---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: an input's commit that changes nothing (the blur after an Enter, or the same value entered again) no longer fires `triggerWith` on what waits on the input.
