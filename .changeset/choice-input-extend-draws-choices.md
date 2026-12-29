---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: an extend of a choice input with no choices of its own (`<choiceInput extend="$ci"/>`, or one that writes only `inline="false"` or a `placeHolder`) draws its source's choices and shares its choice, so choosing in either chooses in both; its own `inline` is kept (#3692).
