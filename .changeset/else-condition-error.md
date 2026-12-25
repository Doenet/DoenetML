---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A `condition` written on an `<else>` is now an error at the attribute, and the `<else>` is shown as if it weren't written. Before, the `<else>` read it with no message, so `<else condition="false">` never showed.
