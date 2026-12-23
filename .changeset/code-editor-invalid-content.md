---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: a `<codeEditor>` whose content the parser cannot read (`<p>mismatched</div>`) is drawn with that content as its text, as the JavaScript core draws it, and no longer becomes error boxes. Its content is another document's source, so its parse errors are not reported.
