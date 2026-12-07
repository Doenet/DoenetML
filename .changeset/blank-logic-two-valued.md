---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A blank (`＿`) is one value, "no usable value", and logic over it is true or false again: a `<boolean>` is never blank. This reverses the earlier change that made logic with a missing operand a blank. New: `<isBlank>` and `isblank()`, and a `valueOnBlank` attribute on `<math>`, `<number>`, `<integer>` and `<text>`.

- **Breaking: a comparison with a blank operand is `false`,** whichever comparison it is: `$x = 1`, `$x != 1` and `$x < 2` are all `false` while `$x` is blank (an input left empty, a response not yet submitted, a reference that names nothing, or a value computed from one). Before, a comparison with a reference that names nothing was a blank, and `$mi != 1` was `true` while the input `mi` was empty.
- **Breaking: a blank operand of `not`, `and` and `or` is not true:** `not ＿` is `true`, `＿ and true` is `false`, `＿ or true` is `true`, in a `<boolean>`, a `<when>`, a `hide` or `condition`, `<and>`/`<or>`/`<not>`, a `credit`, and a `<number convertBoolean>`. Before, each was a blank. So `hide="not $selected"` with `$selected` comparing a response not yet given now hides, and `not ($x = 1)` is `true`.
- **A `<boolean>` always shows `true` or `false`,** also when it is made from a reference that names nothing (`<boolean extend="$l[5]"/>` is `false`). Logic holding a boolean–number mix has a blank in place of the mix, as before, and so is `false` for a comparison (`<boolean>$b = 1</boolean>`) and `true` for `not ($b = 1)`, in an attribute as in a tag (`hide="not ($b = 1)"` hides). The same for a literal number where true or false is wanted: `<boolean>not 1</boolean>` is `true` and `<boolean>1 or true</boolean>` `true` (before, both were a blank). `<isNumber>`, `<isInteger>`, `<isBetween>`, `<matchesPattern>` and `<hasSameFactoring>` with a blank operand are `false`.
- **A blank still equals nothing:** a blank response earns no credit unless `matchBlanks`. A math or text holding a blank part (`x + ＿`, `x ＿ y`) is compared by its value, in which the blank equals nothing, so `$t = $t` is `false` and `$t != hello` `true` for the text `x ＿ y` (before, `$t = $t` was `true`). A number or math computed from a blank still shows `＿`.
- **New: `<isBlank>` and `isblank()`.** `<isBlank>$x</isBlank>` is `true` when `$x` is blank as a whole and `false` otherwise, never blank itself; `isblank($x)` asks the same inside a `<boolean>` or a condition. A math or text holding a blank among other things (`x + ＿` from a student who typed `x +`, `<text>x $nothing y</text>`) is not blank. An empty text is blank.
- **New: `valueOnBlank`** on `<math>`, `<number>`, `<integer>` and `<text>`: while the tag would be blank as a whole, it is this value instead, an ordinary value that is shown and compared (`<number valueOnBlank="0">$ans</number>` is `0` until the answer is submitted). A math or text holding a blank part keeps it. An input bound to the tag still writes through to what it is computed from. On a `<number>`, `valueOnNaN` still covers any `NaN`, a blank included; with both, a blank takes `valueOnBlank` and a `NaN` from a computation (`0/0`) takes `valueOnNaN`.
- **An answer's `submittedResponse` is blank before the first submission,** as `$ans` and the fields of `$ans.submittedResponses` are. Before, it named nothing.
