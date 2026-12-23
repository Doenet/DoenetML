---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: `$mi.rawRendererValue` of a `<mathInput>` is the LaTeX its box holds: what was typed while it is typed and once entered (LaTeX that doesn't parse included, and after a reload), else the value's LaTeX. It was always blank.
