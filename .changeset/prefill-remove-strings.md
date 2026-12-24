---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: with `removeStrings`, a math input's literal prefill whose LaTeX holds a removed string starts as that LaTeX read as an entry (`prefill="$10" removeStrings="$"` is `10`), and its box shows the prefill as written until it is touched.
