---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: a `<number>` whose content reads a text that math reads as no number (`hello`, `xy`) is `NaN`, as the current core's, where it was blank. A text math reads as blank, and a `<number extend>` of a text, are still missing.
