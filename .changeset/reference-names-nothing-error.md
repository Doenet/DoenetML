---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A reference the DoenetML proves can never name anything is an error when the document loads, shown in its place, bare or on a tag, also in a case, option or iteration not shown.

- **Breaking: a name no component has** (`$totl`, usually a typo) is `doenet-e0104`, keeping its "Did you mean" suggestion; so is a literal index below 1 (`$l[0]`). Before, it was the warning `doenet-w0104` with a blank, `＿`.
- **Breaking: a name more than one component has where the reference is written** is `doenet-e0105`. Before, it was the warning `doenet-w0105` with a blank.
- **Breaking: a property the tag of its component doesn't have** (`$m.bogus` of a `<math>`, `$P.X` of a `<point>`, which suggests `$P.x`) is `doenet-e0106`. Before, it was the warning `doenet-w0104` with a blank.
- A tag holding such a reference that can't show an error in its content, such as `<math>$totl + 1</math>`, a list, or an `<answer>` whose condition holds it, is the error, as for any other error in its content. **A tag with such a reference in an attribute is still made**, with the error at the reference and a blank in its place, as before: `<point styleNumber="$missing">(1,2)</point>` is the point (1,2), `<case condition="$missing">` is never true, `<award credit="$missing">` gives no credit.
- What may name something as the document runs is unchanged, a blank with a warning or an info: an index past the end of a list or repeat, an index from a value, a property of a `<group>`, of an iteration or of a repeat's value, a step after a property's value or an index, and an index into a group of one holding a reference.
