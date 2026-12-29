---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: a text input bound to a number, an integer or a math, by its content or its `bindValueTo`, shows its text, and an entry is read back as a number's content (`2/4` is 0.5) or as math in text notation. One that reads as no number or no math is refused, and the value stays. Before, the input was refused as a value that doesn't fit.
