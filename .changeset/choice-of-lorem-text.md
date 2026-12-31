---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: a `<choice>` holding a `<lorem>` has its words as its text, so a `<choiceInput>`'s `selectedValue` is the chosen words, not empty. A `<lorem>` gets a `text` property: its words or sentences separated by spaces, as it shows.
