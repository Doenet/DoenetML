---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A whole object dragged moves rigidly when it can and otherwise deforms, unless it is `rigid` or preserves similarity: then a drag only ever moves it as its attributes allow.

- **Behavior change:** a whole object dragged when its points read one value in different ways, such as `<lineSegment endpoints="($x, 1) (2$x, 3)"/>` dragged by (2, 0), takes what its points' writes give, with the first write winning, and deforms: `x` is 3 and the segment runs from (3, 1) to (6, 3). It used to shift the rest by how far one point missed, so `x` became 5. The same holds for a `<vector>`, `<polyline>`, `<polygon>`, `<triangle>`, `<rectangle>`, `<regularPolygon>`, and a `<line>` or `<circle>` through such points. An object whose points agree still moves rigidly, also when they agree only up to rounding.
- A `<polyline>`, `<polygon>` or `<triangle>` that is `rigid` or has `preserveSimilarity` never ends a drag deformed, or moved in a way its attributes don't allow: it translates only with `allowTranslation`, turns only with `allowRotation` and about the center `rotateAround` chooses, scales only with `allowDilation` and no nearer the center than `minShrink`, and a drag never flips it (only the reflect action does). When constraints move some of its vertices (points on grids, say), it snaps to the nearest allowed move that every vertex's constraint accepts: a `rigid` polygon with `P` on the unit grid and `Q` on a grid offset by (0.5, 0.5) with x step 1/3, dragged by (0.6, -0.2), moves by (1, 0). When there is no such move, the drag is refused: the shape stays where it was, what its vertices read is left as written (`<math>1/3</math>` stays `1/3`), and its `triggerWhen` actions run only once a drag is kept, so a refused drag sets none off. This includes a drag whose points read one value in different ways, turning it by one vertex when its vertices read one value (`vertices="($x, 1) ($x+1, 3) (5, 5)"`), and vertices on grids of different spacing, all of which used to deform it.
- The `allowReflection` attribute's description now says it controls the reflect action (`reflectPolyline`, or `reflectPolygon` on a polygon) and that drags don't check it; a drag of a shape that is `rigid` or has `preserveSimilarity` never reflects it.
- The `minShrink` attribute's description now says what it is: the least distance from the dragged vertex to the rotation center when a drag dilates the shape (it said scaling factor).
