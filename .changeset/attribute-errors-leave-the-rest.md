---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

An error in one attribute or child no longer takes the rest of a tag, or a whole graph, with it, and the checks of sizes and modes run on copies too.

- An attribute a tag doesn't have is an error at the attribute, and the tag is made as if it weren't written: `<math foo="1">x</math>` shows `x`, as a `copy` or `extend` already did. The same holds for a `<list>` with an attribute its type doesn't take, and a `<module>`'s undeclared attribute is now marked at the attribute rather than at the `<module>` tag.
- An unknown tag, or any child in error, inside a `<graph>` or a `<point>` is left out of what it draws: the rest of the graph is drawn, the error is shown below the graph, and a point whose constraint is in error keeps its value with no such constraint. Before, the whole graph was replaced by the error. An error from a `<group>`, `<repeat>` or `<conditionalContent>` in a graph is shown below the graph too, rather than before it. A point outside a graph, or a hidden graph, reports what it left out in the document's diagnostics only.
- A tag that no parent uses, written at the top of the document (an `<award>`, a `<legend>`), is marked at the tag. An `<award>` in a `<repeat>` used as `<award copy="$r[1].aw"/>` is no longer warned of.
- On a tag written with `copy`, `copyWithState` or `extend`, a size it can't read (`width="wide"`, `-20px`) is warned of and read as if not written, so the tag keeps the size of what it is made from, and a size past 100% is warned of and read as 100%. An attribute its mode doesn't read (`<chart copy="$c" type="pie" yMin="0"/>`) is warned of, with the mode written on the copy, else the one written on what it copies.
- A size in scientific notation (`1e2px`) is read as 100 pixels, as in CSS, and a `<math>` holding a percentage referenced as a size (`width="$m"` with `m` being `50%`) is read as that percentage.
- `from`, `to` and `step` on a `<slider type="text">` are warned of: a text slider takes its values from its children.
