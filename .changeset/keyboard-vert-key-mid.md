---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Math input: students can enter a "given" or "such that" bar, as in `P(A|B)` or `{x|x>0}`, without LaTeX.

- Typing `|` still starts an absolute value. But if the student then types the closing `)`, `]` or `}` of the bracket around it, before any second `|`, the bar becomes a single `\mid` bar. Before, `P(A|B)` came out as `P(A|(B)|)`. Absolute values such as `|x|` and `f(|x-1|)` are unchanged.
- If the student meant an absolute value and forgot its closing bar, typing the missing `|` later in the same bracket turns the given bar back into an absolute value: `f(|x)` becomes `f(∣x)`, and typing `|` after `x` gives `f(|x|)`. The virtual keyboard's `|a|` key never does this; it always starts a new absolute value.
- The `|` key on the virtual keyboard's `$%∞` palette now inserts that bar. It used to show the words "vertical bar". Typing `\vert` now displays a bar too.
