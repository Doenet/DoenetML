---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Points and vectors set by an edit keep their number of dimensions in a few more places, and take a few edits they refused:

- **A whole-list write to a list of its own pieces may change its entries' dimensions.** `<updateValue target="$pl" newValue="(1,2,3) (4,5,6)"/>` on `<pointList name="pl">(1,2) (3,4)</pointList>` gives two three-dimensional points, as typing into a `<mathInput list>` bound to it does. The same now holds for a `<vectorList>` of its own pieces, whose new entries keep the dimension each is written with (`(7,8,9) (1,1)` is a three- and a two-dimensional vector, shown as `(1, 1, 0)`), rather than all taking the largest. Setting one entry (`$pl[1]`) still keeps its dimension.
- **A list whose entries come from elsewhere says why a whole-list write giving one of them another dimension changes nothing.** In `<pointList>$P $Q</pointList>`, each entry is set through its point, which keeps its dimension, so `newValue="(1,2,3) (5,6)"` for two-dimensional `P` and `Q` changes neither; the `<updateValue>` now gives `doenet-w0223` naming the entry, where it gave no message. It is a warning when the DoenetML decides the entry's number of dimensions and the new value's (`$P` written with a literal, though a reader can drag it, or a point with `coords="$P"`), naming that entry, and an info only when every offending entry's, or the new value's, comes from a value that can change (`coords="$mi"` with `mi` a `<mathInput>`).
- **Arithmetic on coordinates is written as what it evaluates to.** `<updateValue target="$P" newValue="$P+(1,1)"/>` (with no `simplify`), or `2(3,4)` typed into a `<mathInput>` bound to a point, was refused as one coordinate; it now gives `(2, 3)` and `(6, 8)`, as `simplify` does. This holds for a point, a vector, its `head` and `tail`, a polygon's vertices, and an item of a `<pointList>` or `<vectorList>`, set alone or with the whole list (`(1,1)+(2,2), (3,4)` typed into a `<mathInput list>` bound to it).
- **A `<vector>` whose content or `displacement` is an item of a `<vectorList>`** (`<vector>$vl[1]</vector>`, `<vector displacement="$vl[1]"/>`) judges an edit by the item's own dimension, as `<vector extend="$vl[1]"/>` does: for a two-dimensional item beside a three-dimensional one, `(7,8)` is taken and `(7,8,9)` is refused, with `doenet-w0223` from an `<updateValue>`.
- **The tail of an item of a `<vectorList>`** (`$vl[1].tail`) given another dimension than the item's is refused, rather than cut to the `<vector>` the item comes from, and one of the item's dimension is taken. An `<updateValue>` giving its `head` another dimension now says why with `doenet-w0223`, where it changed nothing without a message.
- **An entry of a `<collect componentType="vector">` of a `<vectorList>`** keeps its item's dimension: typing `(1,3)` into `$c[1]` of a two-dimensional item beside a three-dimensional one sets it.
- **The level of a refused write of another dimension follows where the dimensions come from.** `<updateValue target="$Pc" newValue="(4,5,6)"/>` for `<point name="Pc" coords="$P"/>`, `<point extend="$P"/>`, `<vector displacement="$V"/>`, or `newValue="$Q"` for a point `Q` in a graph, now gives a warning, as for `$P` itself, where it gave an info because a reader can drag `P`; one whose point takes its coordinates from an input (`coords="$mi"`) or whose `newValue` reads an input stays an info.

Closes #2775.
