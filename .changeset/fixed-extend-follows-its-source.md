---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: a fixed extend of a value (`<math extend="$v" fixed/>`) follows its source again: an input bound to the source sets both, and only a change through the extend is refused. A copy held by a fixed container keeps its texts and maths as such.
