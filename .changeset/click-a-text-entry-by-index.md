---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

In the cells core, an action that waits on a click of a text entry of a list named by an index that changes (`triggerWhenObjectsClicked="$l[$i]"`) runs when the entry the index names is clicked (#5801).
