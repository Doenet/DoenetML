---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: a text written to a `<choiceInput>`'s value chooses the choice it names, and one naming no choice is refused, as the current core does. With `selectMultiple`, an entry of `selectedValues` or `selectedIndices` written replaces the choice it held, and typing into a text input whose value is missing (such an entry past those chosen) enters what is typed.
