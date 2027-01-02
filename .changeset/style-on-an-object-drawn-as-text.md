---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

In the cells core, a `styleNumber` on an object drawn as text (`<p><point styleNumber="3">(1,2)</point></p>`) no longer gets an info that it colors the object only in a graph. One read from an input, which could become 0, has the info it has anywhere else (#5961).
