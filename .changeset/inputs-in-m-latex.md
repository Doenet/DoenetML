---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: an inline `<choiceInput>` written inside an `<m>` adds its selected choices to the expression, or a blank while none is selected, as the JavaScript core does, not the texts of all its choices. A math input's `rawRendererValue` is its `prefillLatex` as written until a value is entered or typed, as its box shows it.
