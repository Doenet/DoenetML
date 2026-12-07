---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Leftovers of the deforming drag and of shapes that keep their shape.

- **The first write wins across a whole object's points** when they read one value: `<ray endpoint="($x, 1)" through="(2$x, 3)"/>` dragged by (2, 0) gives `x` = 3 (it gave 2), `<vector tail="($x, 1)" displacement="($x, 2)"/>` moves, with `x` = 3 (it stayed), and `<circle center="($x, 1)" through="(2$x, 3)"/>` with its center dragged to (3, 1) gives `x` = 3 (it gave 3/2).
- **A `<rectangle>` that is `rigid` or has `preserveSimilarity` keeps its shape.** It stays upright, so it never turns: dragging a vertex of a `rigid` one translates it (it resized it), one with `preserveSimilarity` scales about its center (`rotateAround`), no nearer it than `minShrink`, and a drag that its constraints or its values would end otherwise is refused.
- A `<polyline>` or `<polygon>` of one vertex that is `rigid` or has `preserveSimilarity` is moved by dragging its vertex (it stayed).
- A drag that changes how many vertices a `rigid` polygon has (a vertex reading the value that decides how many points a repeat makes) no longer throws; it is refused.
- A whole object whose points read one value through a `<math>` that reads a point (`($P.x, 1) (2$m.x, 3)` with `<math name="m">$P</math>`) deforms as the writes give, as others whose writes disagree do, rather than shifting on by how far a point missed.
