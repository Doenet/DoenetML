---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Math input: the `|` key on the virtual keyboard now inserts a single "given" bar (`\mid`), so students can enter expressions like `P(A|B)` without LaTeX. Previously it showed the words "vertical bar". Typing `\vert` in a math input now displays a bar too, instead of those words.
