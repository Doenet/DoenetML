---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

An `<award>`'s `credit` written as text that is no number (`credit="abc"`) is now a warning at the attribute, `doenet-w0271`, in both cores, and the award gives no credit. The cells core no longer refuses such an answer (#3734).
