---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Cells core: in a `<choiceInput selectMultiple>`, every `<choice preSelect>` starts chosen; in a shuffled or sorted choice input, the first `preSelect` choice shown starts chosen; and a `preselectChoice` given by a computed value (`preselectChoice="$n"` of a math input, or `"$n+1"`) starts from that value instead of being refused.
