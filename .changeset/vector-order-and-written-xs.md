---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A `<vector>` takes its displacement in the same order as a `<point>` takes its coordinates, and a written `xs` comes before the content (D67).

- **A vector's `x`, `y` and `z` come first**, then `displacement` or `xs`, then its content, coordinate by coordinate, as a point's do. `<vector x="3" y="4">(5,6)</vector>` is `(3, 4)`, where it was `(5, 6)`; `<vector x="3">(5,6)</vector>` is `(3, 6)`; `<vector x="3" displacement="(5,6)"/>` is `(3, 6)`; `<vector z="7" displacement="(1,2)"/>` is `(1, 2, 7)`. Dragging such a vector writes each coordinate where it comes from: to `x`, `y` or `z` where one is written, and to the rest otherwise. `<vector x="3" y="4">$nothing</vector>` is `(3, 4)`, no longer missing.
- **A written `xs` gives the whole value, as `coords` and `displacement` do**, so it comes before the content: `<point xs="3 4">(5,6)</point>` and `<vector xs="3 4">(5,6)</vector>` are `(3, 4)`, where the content was used, and `<vector xs="3 4"><point>(5,6)</point></vector>` is `(3, 4)`, where the point inside was used.
- **`doenet-w0202` warns of content these attributes override entirely**: `<vector x="3" y="4">(5,6)</vector>`, `<point xs="3 4">(5,6)</point>`, and content that isn't a tuple and gives one coordinate, such as `<point x="1">5</point>`, which gave no warning.
- **Content written on a copy replaces the source's `x`, `y`, `z`, `xs`, `coords` and `displacement`** along with its content: `<point copy="$S">(3,4)</point>` of `<point name="S" x="1" y="2"/>` is `(3, 4)`, where it was `(1, 2)`. Those written on the copy still come first.
- **A `<latex>` shows a missing child as `＿`**, as a `<text>` does: `<latex>a $nothing b</latex>` is `a ＿ b`, where it was `a b`.
