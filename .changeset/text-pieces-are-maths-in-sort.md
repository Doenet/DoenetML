---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

**Breaking:** text written in `<sort>`, `<shuffle>`, `<sortIndices>`, `<tally>`, `<indexOf>`, `<argMin>`, `<argMax>` and `<searchSorted>` is maths unless `type` says otherwise, as the text of a `<list>`, a `<repeat>`'s `for`, `<select>` and `<answer>` is. It was read as numbers when every piece named a number, and as texts otherwise.

- `<sort>10 9 x</sort>` is `9, 10, x` (was the texts `10, 9, x`): when not every value is a number, the maths with a numerical value come first, ordered by it, and the others after them, ordered by their text. `<sortIndices>`, `<argMin>`, `<argMax>`, `<searchSorted>` and the categories `<tally>` finds use the same order. A math such as `i`, which has no real value, is one of the others (it was left where it was written).
- Equality is decided pair by pair, as the order is, in `<indexOf>` and `<tally>`: two values that both have a numerical value are equal by it, a value with one and a value without differ, and two without one are compared by their text. One item no longer changes how the others compare: `<indexOf target="0.5">1/2 x</indexOf>` is `1`, as `<indexOf target="0.5">1/2 3</indexOf>` is, and `<tally>1/2 0.5 x</tally>` counts `1/2` and `0.5` as one category. A blank math (one holding `＿`, such as text that does not parse) equals nothing, another blank included: `<indexOf target="＿">＿ y</indexOf>` is `0`, `<tally>` counts a blank in no category and finds no category for it, and `<sort>` puts blanks last in the order written. A `<number>` with no value (`NaN`, such as `<number>x</number>`) is a blank too: `<sort>x $n 1</sort>`, `$n` such a number, is `1, x, NaN`.
- `<sort>(3,4) (1,2)</sort>` is the tuples `(1, 2), (3, 4)` (was texts), so `<list>$so[1] $so[2]</list>` is a list of maths.
- `<indexOf target="b">a b c</indexOf>` is `2` (was `0`): the `target` of `<indexOf>` and `<searchSorted>` is a math too, unless `type` says otherwise.
- `<sort>3 1 2</sort>` is three maths, as `<list>3 1 2</list>` is; `1/3` stays `1/3`. `type="number"` asks for numbers.
- Words need `type="text"`, as in a `<list>`: `<sort>banana apple</sort>` shows the maths `a p p l e, b a n a n a`; `<sort type="text">banana apple</sort>` shows `apple, banana`.
- A `<tally>`'s inferred `categories` keep the type of its values: `<tally>1 2 1</tally>`'s are maths, and so are those of a `<tally>` of `<math>`s (they were texts).
