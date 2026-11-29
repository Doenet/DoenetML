---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

More of what an index into a list reads, and the properties of a list's entries:

- **A `<textList>` or `<booleanList>` that also holds a `<sequence>` no longer stops the document.** `<textList name="t">a <text>$t[3]</text> <sequence type="letters" length="$k"/></textList>` loaded while `k` was 0 and stopped with a circular dependency once `k` grew. It is now a circular-dependency error (`doenet-e0005`) where `$t[3]` is written, as the same list of numbers is. In a list that holds a list (a `<sequence>`, another list, a reference to one), an index that names a piece of text, after children that are one entry each, reads only that piece: `<numberList name="l">3 <number>$l[1]+1</number> <sequence length="2"/></numberList>` is `3, 4, 1, 2`, where it was `doenet-e0005`. An index naming a component there still reads every child, so `<numberList name="l"><number>3</number><number>$l[1]+1</number><sequence/></numberList>` is still `doenet-e0005`.
- **A reference to a property, and an index from a value, are one entry.** `<numberList name="L">$P.x <number>$L[1]+1</number></numberList>` and `<numberList name="L">$o[$i] <number>$L[1]+1</number></numberList>` work; they were `doenet-e0005`, and everything that read the list was blank. An entry after `$o[$i]` is found only once `$i` is known, so `<textList name="l">$o[$n] b</textList>` with `<number name="n">$l[2]</number>` is `doenet-e0005` where `$n` and `$l[2]` are written, where it was at `$o[$n]`.
- **A row, a column or an entry of a list entry read as a matrix.** `$g[2].matrix[1]` of a `<mathList>` is the entry's first row, as `$w.matrix[1]` of a `<math>` is; `$g[2].matrix[1][2]`, `$g[2].columns[2]` and `$g[2].rows[1]` too. They were blank, with a warning that an index can't select anything in the list. They are read only: an input bound to one doesn't change the entry, as it would change the `<math>` written alone.
- **A property the entry doesn't have** (`$g[2].xs` of a `<mathList>`) warns that the reference names nothing (`doenet-w0104`), as `$w.xs` of a `<math>` does, not that an index can't select anything in the list.
