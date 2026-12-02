---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

**Breaking:** text written in `<sort>`, `<shuffle>`, `<sortIndices>`, `<tally>`, `<indexOf>`, `<argMin>`, `<argMax>` and `<searchSorted>` is maths unless `type` says otherwise, as the text of a `<list>`, a `<repeat>`'s `for`, `<select>` and `<answer>` is. It was read as numbers when every piece named a number, and as texts otherwise.

- `<sort>10 9 x</sort>` is `9, 10, x` (was the texts `10, 9, x`): when not every value is a number, the maths with a numerical value come first, ordered by it, and the others after them, ordered by their text. `<sortIndices>`, `<argMin>`, `<argMax>`, `<searchSorted>` and the categories `<tally>` finds use the same order.
- `<sort>(3,4) (1,2)</sort>` is the tuples `(1, 2), (3, 4)` (was texts), so `<list>$so[1] $so[2]</list>` is a list of maths.
- `<indexOf target="b">a b c</indexOf>` is `2` (was `0`): the `target` of `<indexOf>` and `<searchSorted>` is a math too, unless `type` says otherwise.
- `<sort>3 1 2</sort>` is three maths, as `<list>3 1 2</list>` is; `1/3` stays `1/3`. `type="number"` asks for numbers.
- Words need `type="text"`, as in a `<list>`: `<sort>banana apple</sort>` shows the maths `a p p l e, b a n a n a`; `<sort type="text">banana apple</sort>` shows `apple, banana`.
- `<tally>1 2 1</tally>`'s `categories` are texts, as a `<tally>` of `<math>`s' are (they were numbers).
