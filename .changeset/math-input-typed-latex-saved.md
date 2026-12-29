---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: a `<mathInput>` saves the LaTeX typed into it with its state, so after a reload its field shows what the student typed (`\frac{x2x^{2}}{3}`) rather than the value's own LaTeX, as the JavaScript core restores it. Once the value changes another way, the field shows the value's LaTeX.
