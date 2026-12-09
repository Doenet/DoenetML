---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A copy as another type keeps its source's `fixed`, the every-branch rule compares collections of one tag by their items, and its messages name what the author wrote. **This is a breaking change for authors** in one way: a reference to a name that is a collection of one item type in one case of a `<conditionalContent>` (or option of a one-pick `<select>`) and of another item type in another, with the same tag, loaded and changed type with the case, and is now an error.

- **An unlinked copy written as another type takes the `fixed` and `fixLocation` written on its source**, as one of the same type does: `<text copy="$m"/>` of a `<math fixed>`, `<math copy="$n"/>` of a `<number fixed>` and `<text copy="$ml[1]"/>` of a `<mathList fixed>` read `fixed` as `true`. They read `false`.
- **Collections of different item types are different types in the every-branch rule, whatever their tags**: `$cc.x` with `x` a `<repeat>` of maths in one case and a `<repeat>` of texts in the other (or two `<select>`s picking several) is `doenet-e0094`, as for a `<repeat>` and a `<select>`. It showed what the case shown held. So is a property of one item, `$cc.x[1].value`, while `$cc.x.numItems` works, and a property neither collection has, `$cc.x.value`, gives `doenet-w0200`, as for collections of one item type. With different tags as well (a `<repeat>` of maths and a `<select>` of texts), these two were `doenet-e0094`; `$cc.x.numItems` now gives the number of items and `$cc.x.value` gives `doenet-w0200`, and a property only one of their tags has, `$cc.x.displayDigits`, is `doenet-e0093`. The message now names the item types: "`x` holds `<math>` items in one case of `cc` and `<text>` items in another".
- **The every-branch messages name the select the reference names**: `$s2[1]`, `$s2.x` and `$s2.y` of `<select name="s2" extend="$s"/>` say "an index after `s2`", "one option of `s2`" and "option 2 of `s2`" (`doenet-e0095`, `doenet-e0094`, `doenet-e0093`); they named `s`. The same holds for a `<conditionalContent>` written with `copy` or `extend` (`$cc2.c` says "case 2 of `cc2`", and `doenet-w0191` for `$cc2.d` says "the case shown by `cc2`").
- **`doenet-e0093` for a property only some collections' tags have says which tag lacks it**: "case 1 of `cc` has `x` as a `<repeat>`, which has no property `displayDigits`", and no longer suggests giving the case one.
- **An index after a `<group>` holding only `$s`, `s` a one-pick `<select>` that made no pick,** gives what `$s[1]` gives (`doenet-w0181`, "the `<select>` made no picks"), not `doenet-w0188`.
- **The editor leaves out `numItems` after `$s2.` of a select written with `copy` or `extend` and no `numToSelect` whose source picks one**, as the document reads it, and **offers `x` after `$cc.` when `x` is a `<repeat>` in one case and a `<select>` in another holding items of one type** (D74's amendment). It still leaves `x` out when the items' type isn't known from what is written.
