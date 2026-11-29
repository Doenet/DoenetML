---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Two regressions found converting activities written for 0.7:

- **An entry of a list may read another entry of the same list.** `<numberList name="L"><number>3</number><number>$L[1]+1</number></numberList>` is `3, 4` again; it was a circular-dependency error (`doenet-e0005`), and everything that read the list was blank. An index into a list reads that one entry, and the entries before it whose number of entries can vary, since they decide where it is. So an entry may read an earlier one, or a later one when every entry before it is one entry (a `<number>`, a `<text>`, a `<boolean>` or a piece of text), in a `<mathList>`, `<numberList>`, `<textList>` or `<booleanList>` (`<mathList name="m">1 $m[1]</mathList>` is `1, 1`), and an index past the end of a list whose entries are one each is a blank entry (`<numberList name="n">1 $n[9]</numberList>`). Not so in a list with `mergeMathLists`, nor, in a list with a child that may itself be a list (a `<sequence>`, another list, a `<repeat>`, a reference to a list or to a property with several values such as `$P.xs`), for an entry that is a component: the list reads every child to find it, so an entry of that list that reads it is still `doenet-e0005`. Two entries that read each other are still `doenet-e0005`, and so is a `<math>`, or a reference to a math, that reads an entry after it, since its value may be a list that moves that entry: `<mathList name="l">1 $mi 3</mathList>` with `<mathInput name="mi" prefill="$l[3]"/>` is now `doenet-e0005`, where it loaded before.
- **A property after an index into a list is the entry's own, as on the entry written alone.** `$g[2].list` of `<mathList name="g"><math>(1,2)</math><math>(3,4)</math></mathList>` is `3, 4`, as `$w.list` of `<math name="w">(3,4)</math>` is; it was the tuple `(3, 4)`. `$g[2].list[2]` is `4`, where it was blank with a warning that blamed the list, and `<numberList>$g[2].list</numberList>` and `numInCategories="$g[1].list"` read the entry's items. Where a tuple was wanted, the entry's `list` no longer gives one: `<point coords="$g[2].list"/>` was the point `(3, 4)` and is now what `<point coords="$w.list"/>` is (use `coords="$g[2]"`).
