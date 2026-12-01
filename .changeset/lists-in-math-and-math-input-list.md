---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A math is one value, and several values are a `<list>`. Breaking: a list in a `<math>` outside brackets is now a type mismatch, a blank with the warning `doenet-w0203`, for every number of items, one or none included: `<math>$l + 1</math>` is `＿ + 1` and a bare `<math>$l</math>` is `＿` (they were `(3, 4) + 1` and `3, 4`), and so is a list written in the math (`<math><sequence length="1"/> + 1</math>`, also with `asList="false"`, which multiplied the items). The same list is a `<sequence>`, `<collect>`, `<sort>`, `<shuffle>`, `<repeat>`, chooser of several, or a property holding several values (`$P.xs`). In brackets a list is still its items, also inside an operation (`($l) + 1`), and `$$f($l)` gives them to a function; `<sum>` and `<product>` of a list, and an index (`$l[1] + 1`), are unchanged. New: `<mathInput list>` takes a list, items separated by commas; its value is a list of maths, so `$mi[2]` is an item and `$mi.numItems` counts them, and it binds to a list (`<mathInput list>$l</mathInput>`), writing back the same number of items. `list` is literal (a reference there is `doenet-e0090`). A plain `<mathInput>` takes one value: what the reader enters with a comma outside brackets (`1, 2`) is refused as invalid input, with an info (`doenet-i0066`) suggesting `list`, and one bound to a list is bound to a blank, with `doenet-w0203` suggesting `list`. An `<answer>` whose award holds a `<mathList>` or `<numberList>` adds a `<mathInput list>`. A `<textInput>` keeps commas as text.
