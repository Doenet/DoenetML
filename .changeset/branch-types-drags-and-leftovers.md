---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A name the branches of a `<conditionalContent>` or `<select>` type differently, whole objects whose points read one value, and several smaller cases now follow the rules for references, types and drags.

- A scalar tag of a name the branches type differently, such as `<math extend="$cc.x"/>` where `x` is a `<math>` in one case and a `<text>` in another, is the error `doenet-e0094`, as the bare reference `$cc.x` and a list tag are. It was `doenet-e0066` (or `doenet-e0065` for a `<boolean>` or a `<point>`), with a different message.
- A `<number name="x">` in one branch and a `<math name="x">` in another are one type, the widest present (a math), as for the items of collections. `$cc.x` is no longer an error there. The same holds for what a `<conditionalContent>` or `<select>` shows: `<math extend="$cc"/>` of a number in one case and a math in another is a math. A number beside a text is still `doenet-e0094`. The editor's autocomplete offers such a name.
- **Behavior change:** a whole object dragged when its points read one value in different ways, such as `<lineSegment endpoints="($x, 1) (2$x, 3)"/>` dragged by (2, 0), takes what its points' writes give, with the first write winning, and deforms: `x` is 3 and the segment runs from (3, 1) to (6, 3). It used to shift the rest by how far one point missed, so `x` became 5. The same holds for a `<vector>`, `<polyline>`, `<polygon>`, `<triangle>`, `<rectangle>`, `<regularPolygon>`, and a `<line>` or `<circle>` through such points. An object whose points agree still moves rigidly, also when they agree only up to rounding. A `rigid` `<polyline>`, `<polygon>` or `<triangle>` whose drag can't be rigid because its points read one value in different ways stays where it was, and what its vertices read is left as written (`<math>1/3</math>` stays `1/3`); its `triggerWhen` actions run once the drag is kept, so a drag that stays sets none off. That includes turning it by one vertex when its vertices read one value, as `vertices="($x, 1) ($x+1, 3) (5, 5)"` does: it used to turn and deform. A `rigid` shape whose vertices are constrained so that no one move suits them all (points on grids of different spacing) still deforms, as before.
- A `<row>` written in a `<setup>` or a `<tabular>` and referenced in a `<matrix>` gets a warning that says it is a tabular's row and how to write a matrix row in a setup. It used to say "Invalid children for `<matrix>`".
- `<mathList>$x $x</mathList>` given (3, 7) in one update keeps 3, the first write, as a `<math>` and a point do. The same holds for number and text lists.
- `$$f($r[1].x)` of a list in a repeat's template gives the list's items as the arguments, as `<evaluate input="$r[1].x">` does. `$$f($r[1])` of an iteration holding several components is a blank with the warning `doenet-w0203`, as for a `<group>` of several.
- An `<evaluate>` or `$$f(...)` whose argument is the error `doenet-e0093` or `doenet-e0094` no longer also gets the warning `doenet-w0106` ("Invalid format for attribute function"), which had no position for `$$f(...)`.
- `<choiceInput extend="$s[1]" shuffleOrder/>` of a `<select>` that picks several is the error `doenet-e0059` when the document loads, as for an iteration of a repeat, even where the extend is not yet shown.
- A `<repeat>` with a written `type` gives `$v` that type for every check at load, even when the load can't read the `for`.
- `<function symbolic="false">$$f(x)</function>` of a vector-valued `f`, and `<evaluate forceNumeric>` of such a function, give each output. They gave `(NaN, NaN)`.
- `{<sort/>, 7}` written in a math is `{7}`, as `{$s, 7}` of an empty sort is. It was `{＿, 7}`.

Closes #2781.
