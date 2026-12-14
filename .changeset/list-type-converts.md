---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
"@doenet/doenetml-headless": patch
---

A `<list>` with a `type` reads an entry of another type as that type's own tag would (LISTS-2.13). For example, `<list type="point">$mi (3,4)</list>` takes the tuple the math input holds, as `<point>$mi</point>` does.

- **These entries now convert:** an entry the typed list tag (`<pointList>`, `<mathList>`, …) reads is no longer an error (`doenet-e0076`) in `<list type>`. This covers a math input or a vector among points, a point among vectors, a text among maths, a math among intervals, and the rest of the table in LISTS-2.13. A math or a text among booleans is a blank with a warning, as in `<booleanList>`.
- **What the typed list takes, `<list type>` takes:** a constraint in a list of points, a `<group>` of entries, a `<matrix>` among maths, and a list-valued property after an index (`$g[1].list`).
- **An input in a group in a list of values is an error, `doenet-e0100`,** as in a typed list.
- **An entry with no conversion is still `doenet-e0076`:** a text among points, or a `<line>` in a list of points.
