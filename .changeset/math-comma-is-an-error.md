---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A math is one value, so a comma outside brackets in any math the author writes is now an error at load, `doenet-e0098`, as it already was for a `<math>` written in a list. This covers a `<math>` anywhere (`<math>1, 2</math>`, also in an award or a `<when>`), a math attribute (`prefill="1, 2"` on a `<mathInput>`, `x="1, 2"`, `assumptions="x > 0, y > 0"`, `newValue="1, 2"` for a math target), and the content of a tag that makes a math of it (`<mathInput>1, 2</mathInput>`, and `<function>x^2, x^3</function>`, which was a function with two outputs: write `<function>(x^2, x^3)</function>`). The message suggests a `<list>` (`<list>1, 2</list>`), or the fix that fits where the math is: `<mathInput list>` for an input, `and` for `assumptions`, brackets for one value. Commas inside brackets are unaffected: tuples, intervals, sets, function arguments, `\{…\}` and `\left(…\right)`; so is LaTeX's thin space `\,`. `newValue` for a list target (a `<mathInput list>`, `$P.xs`, a list) keeps its commas. A `<math>` in a `<p>`, section or list is shown as the error; elsewhere (an award, a graph, a `<setup>`) it is a blank, so the rest of its tag still works, and an answer whose award holds such a `<math>` still gets a list input. A `<mathInput list>`'s own content (beside its `<label>`) and `prefill` keep their commas, and `<m>`, `<me>`, `<md>` and texts are unaffected. A `<mathInput list>` bound to a `<math>` that holds one value (`bindValueTo="$m"`, or `<mathInput list>$m</mathInput>`) no longer writes several items into it: the input snaps back. Bound to another `<mathInput list>`, it still takes any number of items.
