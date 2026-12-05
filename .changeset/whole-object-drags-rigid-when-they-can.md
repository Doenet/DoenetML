---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A whole object dragged moves rigidly when it can and otherwise deforms, unless it is `rigid`.

- **Behavior change:** a whole object dragged when its points read one value in different ways, such as `<lineSegment endpoints="($x, 1) (2$x, 3)"/>` dragged by (2, 0), takes what its points' writes give, with the first write winning, and deforms: `x` is 3 and the segment runs from (3, 1) to (6, 3). It used to shift the rest by how far one point missed, so `x` became 5. The same holds for a `<vector>`, `<polyline>`, `<polygon>`, `<triangle>`, `<rectangle>`, `<regularPolygon>`, and a `<line>` or `<circle>` through such points. An object whose points agree still moves rigidly, also when they agree only up to rounding.
- A `rigid` `<polyline>`, `<polygon>` or `<triangle>` whose drag can't be rigid because its points read one value in different ways stays where it was, and what its vertices read is left as written (`<math>1/3</math>` stays `1/3`); its `triggerWhen` actions run once the drag is kept, so a drag that stays sets none off. That includes turning it by one vertex when its vertices read one value, as `vertices="($x, 1) ($x+1, 3) (5, 5)"` does: it used to turn and deform. A `rigid` shape whose vertices are constrained so that no one move suits them all (points on grids of different spacing) still deforms, as before.
