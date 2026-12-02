---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

The input of a copied `<answer>` is labeled by that answer. When an `<answer>` with a `<label>` and no input of its own is copied, extended, or used in a `<module>` copy, the input it shows takes the copy's label: a `<label>` written in the copy, or one the source hides with `hide`, now labels the input, where before it showed the source's label (or none). The label is shown with its markup (`<em>`, math) rather than as plain text.
