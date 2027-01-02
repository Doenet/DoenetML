---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Draw a graph with the PreFigure renderer, which includes printed documents, more as the interactive graph shows it:

- What a graph holds is painted in the interactive graph's order: by `layer`, points over lines and shapes, then as written, with text over everything. A point could be hidden under a line, `layer` did nothing, and a function's curve covered shapes written after it.
- A `<vector>`'s label is on the part of the vector in view, on the side its `labelPosition` names. It was always above the vector, and could be outside the graph.
- A `<curve>` whose `parMin` or `parMax` is past its function's domain stops at the end of the domain.
- A `<text>` or other text whose `anchor` has a coordinate that is not a number is not drawn until it is one. The coordinate was taken as 0.
- A graph with `xMin` above `xMax`, or `yMin` above `yMax`, passes its grid to PreFigure, and draws the labels of its lines in view, upright, and on the side of the screen that `labelPosition` names. A `grid` spacing too large to have a line in the graph no longer removes the other axis's lines.
- An `<annotation>` that refers to an `<angle>` finds the angle.

Closes #995, closes #5665, closes #5667, closes #5680.
