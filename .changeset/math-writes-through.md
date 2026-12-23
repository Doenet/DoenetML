---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: a `<mathInput>` bound to a `<math>` that holds other maths or references (`<math>x + <math>y</math></math>`, `<math>x + $n</math>`) now writes an entered value through to them, as the JavaScript core does: entering `x+2` sets the inner math to `2`. A value of another shape, or a part that is no number for a `<number>`, is refused and the input snaps back.
