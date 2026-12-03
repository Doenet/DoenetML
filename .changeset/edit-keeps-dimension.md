---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

An edit no longer changes the dimension of a point, vector or other graphical object. Typing `(4,5,6)` into a `<mathInput>` bound to a two-dimensional `<point>` or `<vector>` (or `4`, or into one bound to a three-dimensional one `(4,5)`) leaves it as it was, and the input shows its value again, rather than keeping the first coordinates and dropping the rest. The same holds for a point that takes its coordinates from elsewhere (`<point coords="$m"/>`, whose `m` is left unchanged), a line's points (`$l.points[1]`), a polygon's vertices (`$poly.vertices[1]`), an item of a `<pointList>` (`$pl[1]`), a vector's `head`, `tail` and `displacement`, a ray's `endpoint`, `through` and `direction`, and a `<matrixInput>` bound to a vector, whose rows can't be added. An `<updateValue>` that would do so changes nothing and gives the warning `doenet-w0223`, naming the dimension. The forward direction still changes it: `<point coords="$m"/>` follows `m` to three dimensions, a `<math>` takes any value, and a `<matrixInput>` bound to a `<math>` still changes size. Dragging never changes a dimension: dragging `<point z="7">$Q</point>`, for a one-dimensional point or math `Q`, writes to `Q` only its one coordinate and keeps the point's own middle coordinate.

This is a breaking change for documents that relied on an edit truncating or extending a point.

Closes #2734.
