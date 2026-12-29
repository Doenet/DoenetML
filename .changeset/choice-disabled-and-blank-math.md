---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: `<choice disabled>` is supported. The choice is drawn disabled, choosing it changes nothing, and `$c.disabled` is true. A choice that doesn't hold exactly one math has a blank `math`, which a reference shows as a blank rather than NaN.
