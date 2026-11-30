---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A `<list>` with no `type` warns that an item's type can't be read (`doenet-w0213`) only where the document can't tell when it loads. No warning for a list reading its own entry (`<list name="l">3 $l[1]</list>`) or two lists reading each other's: such a list takes its type from its other items, or, with only text and such entries, from the lists it reads (with `<list name="a"><text>x</text> $b[1]</list>`, `<list name="b">$a[1] y</list>` is a text list too). No warning beside a reference's own diagnostic: `<list>$x.nothere 2</list>` gives only `doenet-w0104`, as `<mathList>` does, and a name the cases of a `<conditionalContent>` (or options of a `<select>`) declare as different tags (`<list>$cc.x</list>`, or `<list extend="$cc.x"/>`) gives only `doenet-e0094`, where the list gave `doenet-e0076` in its place. A reference to a `<slider>` or `<choiceInput>` in a list (`$s`, `$ci`) is read with its value type, with no warning: a `<choiceInput>` of text choices makes a list of texts (`red`, which was read as the math `r e d`), and a number `<slider>` a list of numbers. A list with nothing written in it (`<list/>`, `<textList/>`, `<list type="math"/>`, or one holding only such lists) adds no items, so no type, to a list, `<sort>` or `<shuffle>` holding it: `<list>$a $e</list>` of a list of atoms `a` and an empty `e` is the atoms, where it was `doenet-e0076`. A `<list>` holding only such lists (and text) takes the type they say, as a `<repeat>` over one does: `<list>$tl</list>` of an empty `<textList>` is a list of texts, and `<list>$e</list>` a list of maths.
