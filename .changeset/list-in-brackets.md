---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A list in brackets in a `<math>` is its items written there, also when it has one item or none. `<math>($l)</math>` is a tuple of the list's items, `[$l]` an array and `{$l}` a set, and `($l, 7)` and `{$l, 7}` add `7` after them, for a `<list>`, a typed list (`<mathList>`, `<numberList>`, …), a `<sequence>`, a `<collect>`, and a property of several values (`$P.xs`), referenced in the math or written in the brackets (`<math>{<sequence length="$n"/>}</math>`). `{$l}` is what the set written out is: for `<list name="l">3 1 3</list>`, what `<math>{3, 1, 3}</math>` is. A list of one item gives that item: `($l)` is `5`, `{$l}` is `{5}`. A list with no items gives none (breaking): `{$l}` is the empty set `{}` (it was `{＿}`), `($l, 7)` is `7` (it was `(＿, 7)`) and `{$l, 7}` is `{7}`, also where another component reads its children as a math (`<number>($l, 7)</number>` is `7`, it was `NaN`). There is no empty tuple or array, so `($l)` and `[$l]` of an empty list are still a blank, now with an info at the reference (or at the list written there) saying the list has no items (`doenet-i0064`), which goes away once the list has items. An input bound to such a math types over the value it shows: `<math>($l, x)</math>` of an empty `l` shows `x`, and typing `y` there makes it `y`, as typing over `(＿, x)` did before. A point written around an empty list (`<point>($l, 7)</point>`) still has a blank coordinate for it.
