---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Lists of points and vectors take a few more writes, angle brackets group a list entry, and a few messages about dimensions are clearer:

- **A list of maths or vectors as `newValue` of a `<pointList>` or `<vectorList>` writes its entries.** `<updateValue target="$pl" newValue="$ml"/>` with `<mathList name="ml">(1,1) (2,2)</mathList>` made the points blank; it now gives `(1, 1)` and `(2, 2)`. The same holds for `newValue="$vl"` of a `<pointList>` and `newValue="$ml"` of a `<vectorList>`, and `<pointList>$ml</pointList>` or `<vectorList>$ml</vectorList>` shows the points or vectors rather than blanks.
- **`<pointList extend="$pl"/>` takes a whole-list write** as `pl` does, rather than refusing it as a list of none.
- **A bare one-coordinate entry** (`<pointList>(1,2) 2</pointList>`) no longer makes the list's entries count as coming from elsewhere, so `newValue="(1,2)"` is taken, as for `<mathList>`.
- **`$vl[1].displacement` or `$pl[1].coords` given another dimension** is refused with `doenet-w0223`, where it changed nothing without a message.
- **Angle brackets group a written list entry, as `( [ {` do**: `<pointList>⟨5,6⟩ (1,2)</pointList>` is two entries, not three.
- **Dragging a whole line, segment, ray, vector, polygon, polyline, rectangle or circle whose fixed point isn't a number** no longer moves its other points to `NaN`: the move is refused.
- **Levels and messages.** A list as `newValue` of a point (`newValue="$Qs"`), a blank in a math whatever its entries, is a warning; a copy's own written `tail` of another dimension (`<vector extend="$w" tail="(1,2,3)"/>`) is a warning; `newValue="$P+(1,1,1)"` says the new value adds tuples of different dimensions; and `<vector x="3" head="5"/>` says to give the `head` two coordinates or remove `x`.

Closes #2809.
