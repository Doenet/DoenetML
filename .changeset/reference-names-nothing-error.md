---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A reference the DoenetML proves can never name anything is an error when the document loads, bare or on a tag, also in a case, option or iteration not shown.

- **Breaking: a name no component has** (`$totl`, usually a typo) is `doenet-e0104`, keeping its "Did you mean" suggestion; so is a literal index below 1 (`$l[0]`). Before, it was the warning `doenet-w0104` with a blank, `＿`.
- **Breaking: a name more than one component has where the reference is written** is `doenet-e0105`. Before, it was the warning `doenet-w0105` with a blank.
- **Breaking: a property the tag of its component doesn't have** (`$m.bogus` of a `<math>`, `$P.X` of a `<point>`, which suggests `$P.x`) is `doenet-e0106`. Before, it was the warning `doenet-w0104` with a blank.
- **Where the error is shown.** Written in a paragraph, a section or the document, the reference (or a tag made with `extend` of it) is shown as the error in its place. A tag holding such a reference that can't show an error among what it holds, such as `<math>$totl + 1</math>`, a list, a `<line>`, or an `<answer>` whose condition holds it, **is still made**, with a blank in the reference's place, as before: `<math>$totl + 1</math>` is `＿ + 1`, and the answer keeps its input and its other awards. The error is reported once and shown right after the outermost such tag (with each iteration of a repeat holding it), in the nearest tag that can show it, or below a `<graph>`; a `<feedback>`, a table cell or an `<answer>` holding a paragraph with such a reference is kept too, with the error after it. The same holds for such a reference in an attribute: `<point styleNumber="$missing">(1,2)</point>` is the point (1,2), with the error after it, `<case condition="$missing">` is never true, `<award credit="$missing">` gives no credit.
- What may name something as the document runs is unchanged, a blank with a warning or an info: an index past the end of a list or repeat, an index from a value, a property of a `<group>`, of an iteration or of a repeat's value, a step after a property's value or an index, and an index into a group of one holding a reference.
