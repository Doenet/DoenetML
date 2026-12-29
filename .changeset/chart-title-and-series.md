---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: a `<chart>`'s `<title>`, short description or label is no longer one of its values, and its `<series>` children are sent as series, each with its values, label and style, as the current core's. Values written beside series are not drawn, with the current core's warning.
