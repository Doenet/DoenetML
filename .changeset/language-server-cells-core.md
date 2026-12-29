---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Editor and VS Code extension: the language server's names and diagnostics come from the cells core, through the core API (`@doenet/doenetml-core/analyze`), so the editor reports what the core will report when the document runs.
