---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: a math copying a numeric math input that holds no number (`<mathInput><number/></mathInput>`) shows NaN, as the JavaScript core does. An empty input's copy and an empty table cell's math still show a blank.
