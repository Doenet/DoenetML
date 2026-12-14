---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A `<vector>` takes its displacement in the same order as a `<point>` takes its coordinates, and a written `xs` comes before the content (VALUES-2.6).

- **A vector's `x`, `y` and `z` come first**, then `displacement` or `xs`, then its content, coordinate by coordinate, as a point's do. `<vector x="3" y="4">(5,6)</vector>` is `(3, 4)`, where it was `(5, 6)`; `<vector x="3">(5,6)</vector>` is `(3, 6)`; `<vector x="3" displacement="(5,6)"/>` is `(3, 6)`; `<vector z="7" displacement="(1,2)"/>` is `(1, 2, 7)`. Dragging such a vector writes each coordinate where it comes from: to `x`, `y` or `z` where one is written, and to the rest otherwise. `<vector x="3" y="4">$nothing</vector>` is `(3, 4)`, no longer missing.
- **A written `xs` gives the whole value, as `coords` and `displacement` do**, so it comes before the content: `<point xs="3 4">(5,6)</point>` and `<vector xs="3 4">(5,6)</vector>` are `(3, 4)`, where the content was used, and `<vector xs="3 4"><point>(5,6)</point></vector>` is `(3, 4)`, where the point inside was used.
- **`doenet-w0202` warns of content these attributes override entirely**: `<vector x="3" y="4">(5,6)</vector>`, `<point xs="3 4">(5,6)</point>`, and content that isn't a tuple and gives one coordinate, such as `<point x="1">5</point>`, which gave no warning.
- **Content written on a copy replaces the source's `x`, `y`, `z`, `xs`, `coords` and `displacement`** along with its content: `<point copy="$S">(3,4)</point>` of `<point name="S" x="1" y="2"/>` is `(3, 4)`, where it was `(1, 2)`. Those written on the copy still come first, also when the source's content had made one of the same name: `<point copy="$S" coords="(7,8)">(3,4)</point>` of `<point name="S"><math>(1,2)</math></point>` is `(7, 8)`, where it was `(3, 4)`. The same holds for a copy of a property: `<point copy="$V.head">(7,8)</point>` is `(7, 8)`, where the content was ignored.
- **A value passed to a module replaces its default's whole value**: with `<point name="P" xs="1 2"/>` (or `x="1" y="2"`, or `coords="(1,2)"`) in `<moduleAttributes>`, `P="(3,4)"` on a copy of the module is `(3, 4)`. So it is for a default whose content is a reference or a tag, such as `<point name="P">$A</point>` or `<point name="P"><math>(1,2)</math></point>`, which kept its own value, with a warning. The default's other attributes stay.
- **Dragging a point or vector whose `x` is written** writes only the other coordinates to a vector inside it: `<point x="3">$V</point>` of `<vector name="V">(1,2)</vector>` keeps `V`'s first coordinate, which a drag used to replace with an internal marker.
- **Dragging a point keeps a coordinate that `y` or `z` adds past a short `xs` or content**, as a vector's drag does: `<point z="7" xs="1"/>` or `<point z="7">(1)</point>` dragged to `(-1, -2)` is `(-1, -2, 7)`, where the `-2` was lost and it was `(-1, 0, 7)`.
- **A `<latex>` shows a missing child as `＿`**, as a `<text>` does: `<latex>a $nothing b</latex>` is `a ＿ b`, where it was `a b`. This reverses the earlier change that made `<latex>$nothing</latex>` `""`: it is `＿`.
- **A value written into a `<latex>` with one child**, such as from a `<textInput>` bound to it, goes to that child. It used to stop with an error.
