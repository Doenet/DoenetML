---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: a fraction input's and a matrix input's `splitSymbols`, `functionSymbols` and `parseScientificNotation` now reach their boxes and their written prefills, as a math input's do, and a fraction input reads `format`. Written prefills in LaTeX together with one of those three are refused with an error, not read without them. Both inputs have a `text` property, and a fraction input has `immediateValue`.
