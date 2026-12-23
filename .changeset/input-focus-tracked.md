---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: an input's `focused` follows the reader's focus, as the current core's does. It is written by the input's `focusChanged` action and is never saved, so a reload starts unfocused. Focusing an input presses nothing that waits on it. An answer's `focused` is true while one of its inputs has the focus, the input it makes included.
