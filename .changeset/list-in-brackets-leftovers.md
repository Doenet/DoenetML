---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A list in brackets in a math, written or referenced, gives the same value in every spelling of the brackets, and a few values and messages left over from it:

- **A written `{}` is the empty set**, as `{$l}` of an empty list is. `<math>{}</math>`, `\{\}` and `\left\{ \right\}` in LaTeX, and `{}` typed into a math input were a set holding a blank, so `<boolean>$s = {}</boolean>` was false for `<math name="s">{$l}</math>` of an empty list, and an answer awarding `$s` gave no credit for a typed `{}`.
- **Brackets written with `\left` and `\right` hold a list's items.** `\left\{$l\right\}` of `1 2` is `{1, 2}` (it was `{(1, 2)}`, a set holding a tuple), `\left[$l\right]` is `[1, 2]`, and `\left(7, $l\right)` is `(7, 1, 2)`.
- **Angle brackets around a list follow the round brackets' rules**, written `⟨ ⟩`, `\langle \rangle` or `\left\langle \right\rangle`: `⟨$l⟩` of `3 1 3` is the vector `⟨3, 1, 3⟩`, of `5` is `5`, and of no items a blank with the info `doenet-i0064`; `⟨$l, 7⟩` is `⟨3, 1, 3, 7⟩`, `⟨5, 7⟩` and `7`. `<point>⟨$l, 7⟩</point>` and `<vector>⟨$l, 7⟩</vector>` take the items as coordinates, as `($l, 7)` does. The info now says there is no empty tuple, array or vector.
- **Brackets that only group an empty list give no info.** `(($l), 7)` and `([$l], 7)` of an empty `l` are `7`, as they were, without `doenet-i0064` saying the inner brackets are a blank.
- **An interval written with more than two endpoints is a blank with a warning** (`doenet-w0225`), as `[1, 2, 7)` is, and so `[$l, 7)` of a list of two; it was a blank with no message.
- **Text typed into a math through a bound input stays when a list in the math changes its number of items.** Typing `(1, 2, y)` over `<math>(<sequence length="$n"/>, x)</math>` and then changing `n` to `3` gives `(1, 2, 3, y)`; it went back to `x`.

Closes #2722.
