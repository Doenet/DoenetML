---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: an input whose change can only reach values that are fixed, such as a `<choiceInput bindValueTo="$t">` bound to a `fixed` text, now warns at its binding that a choice snaps back.
