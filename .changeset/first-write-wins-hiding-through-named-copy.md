---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Fixes from the follow-up to hiding references and drags that reach one value twice:

- A drag that writes one value twice, as `<polygon vertices="($x, $x)"/>` does, now keeps the first write for every graphical component (polygon, polyline, triangle, rectangle, regular polygon, line segment, ray, vector, curve, circle and the repeat-made lists), as point, line and a circle's center already did. Several of them used to keep the last, as did coordinates given as one math (`<point coords="($x, $x+1)"/>`). A `<math>($x, $x+1)</math>` changed through an input bound to it keeps the first write too.
- A write to `fixLocation` through a property or a list entry is refused, as a write to `fixed` already was; through a reference to the component it still goes to the source.
- A reference to a named copy is hidden as that copy is: with `<select name="s" hide>` and `<group name="g" extend="$s"/>`, `$g` is hidden, as is `<text extend="$e"/>` for an `e` that extends `$s`.
- `$nl.text` on a list now suggests `<text>$nl</text>`.
