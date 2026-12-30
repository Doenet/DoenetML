---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A `<graph>` whose `displayXAxis` or `displayYAxis` refers to a text that isn't `full`, `none`, `positiveOnly` or `negativeOnly` now draws the axis, as if the attribute weren't written, instead of hiding it with no explanation. There is a warning at the attribute, or, if the text can change, an info. A text that says `true` or `false` is treated the same way: to test one, write a comparison, such as `displayXAxis="$t = true"`.
