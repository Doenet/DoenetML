---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---
Cells core: a plain `<mathInput>` bound to a list, by its content (`<mathInput>$l</mathInput>`) or by `bindValueTo`, no longer refuses the document. As LISTS-1.7 says, it is bound to a blank, an input of its own, with a warning at the list that suggests `<mathInput list>` (doenet-w0203).
