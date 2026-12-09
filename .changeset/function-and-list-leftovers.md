---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Functions and lists: wrong argument counts, lists read as one value, and a few load checks now say what happened.

- A function given the wrong number of arguments (`$$f((2,3))` or `$$f($P)` for a function of two variables, or an `<evaluate>` whose `input` gives one value) is still a blank, and now says so with the new `doenet-w0249`, suggesting separate arguments (`$$f(2,3)`, `$$f($P.x, $P.y)`) or a list (`$$f($P.xs)`). It is a warning when the DoenetML decides the count (also in a graph, where a drag changes values, not how many, as with `$$g($ci.center)` of a `<circle>`), and an info when a value does (a `<mathInput>`). A function whose `variables` are not variables has only `doenet-w0017`. `$$h()` of a `<function numInputs="0">` is its value (was a blank). An `<updateValue>` refused for giving a point that takes a `<circle>`'s center another dimension is now a warning when the circle is written with literals (was an info).
- A setting after a list a property makes (`$P.xs.hide`) is `doenet-w0200`, suggesting `$P.hide`. Any other name after such a list that was left to run time (`$P.xs.styleNumber`, `$P.xs.displayDigits`, a miscased `$P.xs.Hide`) is `doenet-w0200` too, as `$P.xs.latex` already was (was the info `doenet-i0018`).
- A `<function>` whose formula calls a function with a tuple (`$$f2((x, y))`) no longer stops the document from loading.
- `<point>$l</point>`, `<vector>$l</vector>` and `coords="$l"` of a `<mathList>`, and `<math>$g</math>` of a group holding a list or a `<repeat>`, are `doenet-w0203`.
- `$$f($g)` of a `<group>` holding one list spreads its items, as `$$f($l)` does.
- `<interval extend="$f.domain"/>` of a function of two inputs, `<point extend="$t.vertices"/>` of a triangle, and `<point extend="$poly.vertices"/>` of a polygon with no vertices are `doenet-e0064` at load.
- A `<function numOutputs="1">` (written) of an `<evaluate>` of a vector-valued function gives the first entry, as `<function numOutputs="1">(2x,2)</function>` does.
- A `<derivative>` whose `variables` (or `variable`) leaves out some of the variables of the function it differentiates (`variable="a"` of a function of `a` and `b`) is still a function of the variables written, and now says so with the new `doenet-w0251`, suggesting `derivVariable="a"` (an info when a value decides it). The reference page now says that `variables` replaces the function's variables.
- A `<collect>` with no `componentType` collects nothing, and now says so with the new `doenet-w0252`, suggesting a `componentType`. A list, a case or an answer holding what it collects no longer reports a second diagnostic for it (`doenet-w0213`, `doenet-w0224`, `doenet-w0221`).
- A `<sort extend="$s"/>` in a case is compared by the items of `$s`; a `<repeat for="">` in one case is `doenet-e0072` alone; an attribute a tag doesn't have holding a reference is `doenet-e0004` alone.
- A `<vector>` has an `xs` property, the displacement's components as a list, as its `xs` attribute gives them (`$v.xs` named nothing before). `$$f($v.xs)` gives a function the components, `<mathList extend="$v.xs"/>` and `$v.xs[2]` read them, and a write to it (an `<updateValue>`, a `<mathInput>`, a drag of a point made from its items) changes the displacement. `doenet-w0249` for `$$f($v)` now suggests `$$f($v.xs)` too, as for a point.

Closes #2794.
