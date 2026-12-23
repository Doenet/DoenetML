---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

An `<answer>`'s `<shortDescription>` and `<description>` are warned of as its `<label>` is (`doenet-w0209`, in both cores): with several inputs they are used for none, and an input with one of its own keeps its own (#4249). In the cells core the answer's short description and description also name and describe its one written input.
