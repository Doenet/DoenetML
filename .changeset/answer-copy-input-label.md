---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

The input of a copied `<answer>` is labeled by that answer. When an `<answer>` whose `<label>` labels its input (one the answer adds, or its one written input with no label of its own) is copied, extended, or used in a `<module>` copy, the input takes the copy's label: a `<label>` written in the copy now labels the input, where before the input showed the source's label, or none when the source's label was hidden with `hide`. The label is shown with its markup (`<em>`, math) rather than as plain text.
