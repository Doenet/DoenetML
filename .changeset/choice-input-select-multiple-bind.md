---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: a `<choiceInput selectMultiple bindValueTo>` bound to a text is no longer refused. The choices named by the text's comma-separated items are chosen, in the order shown. Choosing writes the chosen choices' texts back, joined by `, `.
