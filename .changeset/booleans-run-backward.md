---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

In the cells core, a boolean that is another or its `not` once its fixed operands are filled in runs backward, whichever side the fixed one is on: `$b = false`, `$b != true`, `$b or false`, `$b and true`, and the tags `<and>`, `<or>`, `<xor>`, `<iff>` and `<implies>` (#3208).
