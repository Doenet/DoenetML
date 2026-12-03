---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

An edit no longer changes the dimension of a point, vector or other graphical object. Typing `(4,5,6)` into a `<mathInput>` bound to a two-dimensional `<point>` or `<vector>` (or `4`, or into one bound to a three-dimensional one `(4,5)`) leaves it as it was, and the input shows its value again, rather than keeping some of the coordinates typed. The same holds for a point that takes its coordinates from elsewhere (`<point coords="$m"/>`, whose `m` is left unchanged), a line's points (`$l.points[1]`), a polygon's vertices (`$poly.vertices[1]`), an item of a `<pointList>` (`$pl[1]`), a vector's `head`, `tail` and `displacement`, a ray's `endpoint`, `through` and `direction`, and a `<matrixInput>` bound to a vector, whose rows can't be added. An `<updateValue>` that would do so changes nothing and gives `doenet-w0223`, naming the dimension (a warning, or an info when its target or new value can change). The forward direction still changes it: `<point coords="$m"/>` follows `m` to three dimensions, a `<math>` takes any value, and a `<matrixInput>` bound to a `<math>` still changes size. Dragging never changes a dimension: dragging `<point z="7">$Q</point>`, for a one-dimensional point or math `Q`, writes to `Q` only its one coordinate and keeps the point's own middle coordinate.

An item of a `<pointList>` or of a `<collect>` of points keeps its own dimension beside points of another: `<pointList>(1,2) (3,4,5)</pointList>` is `(1, 2), (3, 4, 5)`, not `(1, 2, 0), (3, 4, 5)`. In `<pointList>$P $Q</pointList>`, of a two-dimensional `P` and a three-dimensional `Q`, typing `(7,8)` into the first item, setting it with an `<updateValue>`, or dragging it changes `P`; giving that item three coordinates is refused. A `<vectorList>`'s items still share the largest dimension, but the `<vector>` an item comes from keeps its own: in `<vectorList>$V $W</vectorList>`, of a two-dimensional `V` and a three-dimensional `W`, the first item shows `(1, 2, 0)`, and typing `(7,8)` or `(7,8,0)` into it changes `V` to `(7, 8)`, while `(7,8,3)` is refused rather than losing its last coordinate. An item a `<vectorList>` reads from text keeps its own dimension the same way: in `<vectorList>(1,2) (3,4,5)</vectorList>`, the first item shows `(1, 2, 0)`, typing `(7,8)` or `(7,8,0)` into it sets it to `(7, 8)`, still shown as `(7, 8, 0)` and two-dimensional, and `(7,8,9)` is refused. The same holds through a `<vector>` copying the item (`<vector extend="$vl[1]"/>`), whether the edit is typed into the vector or given by an `<updateValue>`. Typed into that vector's `displacement`, a three-coordinate edit is refused too, but `(7,8)` is also refused there; write `(7,8,0)`.

This is a breaking change for documents that relied on an edit truncating or extending a point.

Closes #2734.
