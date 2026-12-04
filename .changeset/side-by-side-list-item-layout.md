---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Viewer: a `<sideBySide>` that leads a list item now lays out its panels the same way it does elsewhere.

Graphs in its panels used to keep their natural width instead of shrinking to the panel, so a left graph ran into the right one and the right one ran past the margin. And when the first panel was a `<p>`, the panels were lined up by their baselines, which put the paragraph, and the list number with it, level with the bottom of a graph beside it. The panels now shrink their content to fit and sit at the top of the row, with the list number on the paragraph's first line. A `<graph>` or `<image>` narrower than its panel also follows its `horizontalAlign` now, rather than sitting at the panel's left edge.
