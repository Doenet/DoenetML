---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

An `<answer>` whose award is a list of maths adds a `<mathInput list>` for the reader to enter it, and compares the entries one by one, as before: in order, or as multisets with `unorderedCompare` or `unordered`, with partial credit per entry with `matchPartial`. A list is decided from what is written, whatever its count: a `<list>`, `<mathList>` or `<numberList>`, a `<sequence>`, a `<collect>`, a chooser of several, a `<select>` whose every option is a list, a reference to one (`<answer>$l</answer>`, `$P.xs`, a `<group>` holding a list or a `<collect>`, a `<math copy>` of a math with a comma), or text with a comma outside brackets (`<answer>1, 2</answer>`, `<award>2, -5</award>`, `x=1, y=2`), which the award reads as a `<mathList>`. This restores the credit such answers gave before `<mathInput>` took one value. An answer with a plain `<mathInput>` written in it whose award is a list of maths warns, `doenet-w0221`, suggesting `<mathInput list>`. The reader's list is recorded as one response, as before.
