---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Math input: bars pair the way they look, so students never depend on which bars the input has secretly paired.

- Deleting one bar of an absolute value leaves the other as a single bar. Before, a student who left `P(A|B` unfinished got `P(A|B|)` and could not delete the extra bar: it turned faint but stayed an absolute value.
- A typed `|` with something between it and a single bar, on either side, pairs with it into an absolute value. Before, this worked only for a single bar the input itself had made from a typed `|` (and not after a page reload), and only when that bar was to the left.
- The `|` key on the virtual keyboard now types `|`, exactly like the physical key, instead of inserting a single given bar.
