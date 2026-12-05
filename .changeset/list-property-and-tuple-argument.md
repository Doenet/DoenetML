---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A property that holds several values, an empty collection in brackets, a group made from one item of a collection, and a tuple given to a function now behave as the collection rules say.

- A property that holds several values, such as `$P.xs` or `$poly.vertices`, is a list. `$P.xs.numItems` counts its items. A property after it that a list doesn't have, such as `$P.xs.text` or `$poly.vertices.x`, is the warning `doenet-w0200`, which suggests what works: `<text>$P.xs</text>`, or an index, `$poly.vertices[1].x`. `$P.xs[2].numItems`, a property that one math doesn't have, is the warning `doenet-w0104`. `<math extend="$P.xs"/>` of two or more items is the error `doenet-e0064`, as for any list. Its count includes a coordinate that `y` or `z` adds, and a point's `coords`, which replace `xs`, decide it when written out as a tuple: `xs="1 2" coords="(1,2,3)"` holds 3.
- `doenet-e0064` for a tag of one value made from a list, a `<collect>`, a `<sequence>`, a `<repeat>`, a `<sort>` or a `<select>` that picks several now suggests `<list extend="$l"/>` to keep them all. It used to suggest `<math>$l</math>`, which is a list in a math, the warning `doenet-w0203`.
- An empty `<sort>`, `<shuffle>` or `<repeat>` in brackets in a math contributes no items, as an empty `<collect>` does. `{$s, 7}` is `{7}`, and `($s)` is the info `doenet-i0064`. The composite used to be a blank there: `{＿, 7}`.
- `<group extend="$s[2]"/>` of a `<collect>`, `<sort>` or `<shuffle>` is the error `doenet-e0065`, since an index picks one component. An index into a `<repeat>` or a `<select>` can still pick several and makes a group.
- A function whose formula evaluates a vector-valued function at its own variable, such as `<function name="g">$$f(x)</function>` for `f(x) = (2x, 2)`, has that vector's entries as its outputs: `$$g(3)` is `(6, 2)`. It was `((6, 2), ＿)`.
- **Breaking:** a tuple given to a function is one argument. `$$f((1,2))`, `$$f($P)` and `<evaluate function="$f" input="(1,2)"/>` give `f` the point. They used to spread its coordinates across the variables of `f`. A function of two variables given one tuple is missing its second argument and is a blank, also as `$$f($v)` in a `<repeat for="(1,2) (3,4)" valueName="v">`. To give each coordinate, write them as separate arguments (`$$f(1, 2)`), or give a list (`$$f($P.xs)`, or a `<mathInput list>`).
