---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
"@doenet/doenetml-headless": patch
---

A `<list>` with a `type` reads an entry of another type as if it were wrapped in the type's tag (LISTS-2.8). For example, `<list type="point">$mi (3,4)</list>` takes the tuple the math input holds, as `<point>$mi</point>` does.

- **Entries of another type now convert:** a value, a point, a vector or an interval in `<list type>`, or a tag built on one (a `<matrix>` among texts), is no longer an error (`doenet-e0076`). It is what the type's tag makes of it: a math input or a text among points is a point, a point among vectors is the vector to it, and a boolean among maths, or a math or a point among booleans, is a blank with a warning. An entry in a `<group>` in the list converts as one written in the list does.
- **An object the type's tag reads converts too:** a `<label>` or an `<atom>` among texts is its text (an atom's name), and an `<angle>`, a `<line>` (its equation) or an `<m>` among maths is its math, as `<text>$L</text>` and `<math>$k</math>` read them.
- **What the typed list takes, `<list type>` takes:** a `<group>` of entries, a `<matrix>` among maths, and a list-valued property after an index (`$g[1].list`).
- **An input in a group in a list of values is an error, `doenet-e0100`,** as in a typed list.
- **An entry the type's tag can't read is still `doenet-e0076`:** a `<line>` in a list of points or of numbers, or an `<m>` in a list of numbers.
- **A point or a vector in a `<boolean>` is a blank with a warning** (`doenet-w0203`, VALUES-1.4), where it was `false` with none.
