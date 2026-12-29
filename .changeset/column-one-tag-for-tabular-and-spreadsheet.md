---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
"@doenet/doenetml-headless": patch
---

A column of a `<tabular>` or a `<spreadsheet>` is written with one tag, `<column>`, in both. The separate `<col>` tag is gone; it was never in a release.

A `<column>` lands at the column its `colNum` names, or one past the previous `<column>`, the same rule in both. So `<column colNum="3" hAlign="end" />` right-aligns the third column of a `<tabular>` without placeholders for the first two, and when two `<column>`s land at the same column, their settings merge, the later one winning where both set the same attribute.

In a `<tabular>`, which is built row by row, a `<column>` sets only the width, alignment and borders of its column: any `<cell>` inside it is ignored, with a warning. In a `<spreadsheet>`, a `<column>` may hold cells as before, and only its `width` applies; `hAlign`, `topBorder` and `endBorder` are accepted there and have no effect. Every `<column>` of a spreadsheet now makes its column exist, even with no width and no cells, as an empty `<column />` placeholder does in a `<tabular>`.
