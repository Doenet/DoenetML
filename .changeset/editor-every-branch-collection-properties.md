---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Editor: after `$cc.x.`, where the branches of a `<conditionalContent>` or a one-pick `<select>` declare `x` as collections of different tags, autocomplete offers only the properties every one of those collections has. Before, it offered the first branch's. Choosers nested in the branches are compared by what they show, as the document does, so a `<selectFromSequence>` in every branch is still offered.
