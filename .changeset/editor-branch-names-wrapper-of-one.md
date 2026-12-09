---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

The editor's autocomplete compares a name in every case of a `<conditionalContent>` or option of a `<select>` as the document does: a `<group>` of one component as that component. It now offers `$x` for a `<group name="x">` of one `<math>` in one case and a `<math name="x">` in another, which resolves, and no longer offers it for a `<group>` of one math beside a `<group>` of two, or a one-pick `<select>` of a point beside a `<select numToSelect="2">` of points, which are `doenet-e0094`.
