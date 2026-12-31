---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Points and vectors read content whose size is known only from its value coordinate by coordinate, and vectors made from a point, or of one dimension, can be dragged.

- `<point x="3">$ml[$i]</point>` (and the same `<vector>`) is `(3, 5)` while the entry is `(4,5)`, and `3`, of one dimension, while it is `5`. While `x`, `y` and `z` override the content entirely, the point says so, with the message `<point x="3">5</point>` gives: an info when the content can change, and a warning when the DoenetML decides it, as for `<point x="3"><math>5</math></point>`, which had no message before. `<point x="3" z="7">5</point>` is `(3, 0, 7)`, its `y` not from the content, and now says so too.
- Content in angle brackets, such as `⟨5,6⟩`, warns like `(5,6)` when `x` and `y` override it.
- An array in square brackets, such as `<point>[5,6]</point>`, isn't coordinates: its coordinate is blank (before, the point was one-dimensional with `[5, 6]` as its coordinate), with a warning suggesting `(5, 6)`, or an info when the content can change. So is an entry of a list of points or vectors written that way, such as `[3,4]` in `<lineSegment endpoints="[3,4] (1,2)"/>`, a `<polygon>`'s `vertices` or a `<pointList>`: before, its first coordinate was `[3, 4]`; now it is blank, and the warning, at the list, says which entry. A point written as an attribute that way, such as `<ray endpoint="[3,4]">` or `<circle center="[3,4]">`, is blank too, with the warning at the attribute.
- Dragging `<vector z="7">$Q</vector>` of a point `Q` in the plane moves `Q` and keeps the vector's `z`. Before, the vector didn't move. Of a `<math>` of one coordinate, `<vector z="7">$m</vector>` dragged now keeps `m` one coordinate; before, `m` became three coordinates, the last blank.
- A vector of one dimension (`<vector x="3"/>`, `<vector displacement="3"/>`, `<vector>(7)</vector>`) moves along its axis when dragged by its head or tail. Before, it became `NaN`.
- The warning for a vector whose pieces have different numbers of coordinates names them and says what to write: "`x` gives this `<vector>` 1 coordinate, and its `head` has 2, so the vector has no value. Write `y` too, so that both have 2." It said "numDimensions mismatch in vector."
