---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

`<updateValue>` sets a list as a whole. Breaking: a list `target` (`target="$l"` of a `<list>`, `<numberList>`, `<mathList>`, `<textList>`, `<booleanList>`, `<pointList>`, …) is the list itself, no longer each of its entries, and `newValue` is read as a list of the list's entries, split at commas and spaces as the list's own content is: `newValue="1 3"` and `newValue="1, 3"` give two entries, `newValue="1"` one, and `newValue="$l 4"` adds 4 at the end (an empty `$l` adds nothing). So `<updateValue target="$scores" newValue="0">` now makes `scores` the one entry `0`, where it set every entry to `0`. The number of entries can change when they are the list's own, written as text in it or not written at all, kept through a reload; this makes an empty list settable, which it never was. When the entries come from elsewhere (`<list>$a $b</list>`, `<mathList><math>1</math><math>2</math></mathList>`, `<list>1 $a</list>`, `<list>$P.xs</list>`), a new value with the same number of entries is written to each (`$a` and `$b` change), and another number changes nothing, with the new warning `doenet-w0223` naming what the entries come from; so does a new value with the same number when an entry is a `fixed` component, a point fixed in place, or an entry of a `<sequence>`, rather than write the others alone, and a `<mathInput list>` bound to such a list now snaps back where it wrote the other entries; to add to such a list, write a list of its own in it and set that list (`<list name="l">$a $b <list name="more"/></list>`, `target="$more"`). A list that is only another list (`<list>$ml</list>`, `<list extend="$ml"/>`) or a `<group>` holding one list passes the new value to that list. A `<sequence>`, `<collect>`, `<sort>`, `<shuffle>` or `fixed` list takes no new value, and a list is not given more entries than its `maxNumber`; each is `doenet-w0223` too, which says why. An index (`$l[2]`, `$pl[2].x`) still sets one entry. A `<pointList>` given entries as a whole, also from a `<mathInput list>` bound to it, keeps all their coordinates (it kept only the first).

Closes #2689.
