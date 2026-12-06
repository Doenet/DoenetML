---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A vector with only `x` is a vector in the plane, as a point is, and what isn't coordinates is blank wherever it is given, with one message:

- **Breaking: `<vector x="3"/>` is `(3, 0)`, two-dimensional**, as `<point x="3"/>` is; it was the one-dimensional `3`. `x`, `y` or `z` written alone give at least two components, the others `0`, so such a vector is drawn and dragged in the graph's plane. Content still gives its own number of components: `<vector>(7)</vector>` and `<vector displacement="3"/>` are one-dimensional.
- **`\langle 5,6 \rangle` written as math is the vector `(5, 6)`**, as `⟨5,6⟩` is and as the same typed into a math input is, in a point's, vector's or math's content, an attribute such as `coords`, or a function or boolean; it was a blank.
- **A set or an interval given as coordinates is a blank, as an array is**: `<point>{5,6}</point>` and `<point>(5,6]</point>` have a blank coordinate, with the warning `doenet-i0053` suggesting `(5, 6)`. They were the set and the interval.
- **A math holding an array as an entry of a `<pointList>` or `<vectorList>`** (`<pointList>$m (1,2)</pointList>` with `m` being `[3,4]`) is a blank entry with the same message, a warning when the math is written and an info when it comes from an input, also where an object reads it (`<lineSegment endpoints="$m (1,2)"/>`, a polygon's `vertices`). It was the array.
- **A blank coordinate takes no drag**: dragging `<vector>$arr</vector>`, `<point>$arr</point>`, or a line segment, polygon or vector list with `$arr` as an entry, of `[5,6]`, leaves `arr` as it is; it wrote the dragged number to it.
- **One cause, one message**: a `head`, `tail`, `endpoint`, `through` or `direction` that isn't coordinates (`tail="[1,2]"`) gives only its own `doenet-i0053`, not also the vector's or ray's dimension mismatch, and a copy of a vector or ray whose pieces disagree doesn't report the mismatch again at its own place.
- **The message about a list entry that isn't coordinates is at the list** inside a `<repeat>` or `<group>` too; it was at the `<repeat>` or `<group>`.
- **Messages say what was written**: the ray's dimension mismatch (`doenet-w0006`) names the attributes and their counts, as the vector's does; the message for content that `x` and `z` override no longer says `y`, which is `0`, is given; `<vector head="[3,4]"/>` shows a blank, not `＿ - 0`. In other languages, the vector's and ray's dimension mismatch is shown in English until it is translated again, since the old translations didn't say what disagrees.

Closes #2778.
