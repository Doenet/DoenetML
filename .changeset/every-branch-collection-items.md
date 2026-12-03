---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A name the cases of a `<conditionalContent>` or the options of a `<select>` that picks one all declare as collections is checked, when the document loads, to hold one type of item in every branch, in every form a reference takes.

- A collection whose item type can't be read when the document loads (a `<collect>` with no `componentType`, a `<repeat>` over one) is the new warning `doenet-w0224`. It used to be the error `doenet-e0094` beside a collection whose type could be read, and said nothing beside another unreadable one. A collection beside a single component is still `doenet-e0094`. The warning suggests what makes the items readable: `componentType` on the `<collect>`, `type` on a `<repeat>` over one when that type fits its `for`, or otherwise items of a known type. A `<repeat>` whose `for` is already the error `doenet-e0081` gets no second message.
- A `<repeat>` with a written `type` holds items of that type, even when its `for` can't be read: `<repeat for="$c" type="math">$v</repeat>` beside a `<mathList>` says nothing, and beside a `<textList>` is `doenet-e0094`.
- A bare reference to a collection (`<group name="x">$ml</group>`) holds that collection's items, where it was compared by the collection's tag. Beside a `<mathList>`, a `<group>` of `$r`, a `<repeat>` of maths, is no longer an error. A bare reference to a wrapper (a `<group>` of one component, a one-pick `<select>`, a `<conditionalContent>`) stands for what the wrapper stands for, as the wrapper written in the branch does: `<group name="x">$g</group>`, where `g` is a `<group>` of `$ml`, beside a `<mathList>` is no longer an error, nor is a `<group>` of `$g` beside a `<math>` when `g` is a `<group>` of one math.
- A `<sort>` or `<shuffle>` of a property of several values (`<sort>$P.xs</sort>`) holds items of the property's type. Beside a `<mathList>` it was a false `doenet-e0094`.
- A name inside the items is checked too: `$cc.x[1].y`, where `y` is a `<math>` in one case's items and a `<text>` in another's, is `doenet-e0094`. `$cc.r.P`, after a `<repeat>` in one case and a component in another, is `doenet-e0094` where it was the warning `doenet-w0200`.
- An iteration of a `<repeat>` that isn't one component makes the repeat a collection of iterations. So beside a `<select numToSelect="2">` of maths it is `doenet-e0094`, and `<math extend="$cc.x[1]"/>` of it is `doenet-e0066`.
- Choosers nested in the branches are compared by what they show, as other one-shown-things are. **This reverses the earlier rule that compared them by tag.** A one-pick `<select>` of texts beside one of numbers is now `doenet-e0094`, and a `<conditionalContent>` whose cases each show a one-pick `<select>` of maths, beside a one-pick `<select>` of texts, is too. A one-pick `<select>` of a math beside a `<math>` is still no error.
- A tag made from an item of such a name (`<math extend="$cc.x[1]"/>`, `<text extend="$cc.x[1]"/>`) is `doenet-e0066` when the item types differ, agreeing with the bare reference.
- An index into a `<select>` with no options (`$s[1]`, `<math extend="$s[1]"/>`) is the new error `doenet-e0103` at load, in place of the info `doenet-i0054` on a tag and the warning `doenet-w0181` bare.
- A `<select copy="$s" numToSelect="1"/>` is read as the one pick it makes, so `<math extend="$t"/>` of it is a math. Before, it was the error `doenet-e0064` whenever `$s` picks several. Writing `numToSelect="2"` on a copy of a one-pick select now gives that error, where it gave a blank with no message.
- A `<math extend="$s"/>` of a pick or case holding a `<setup>` and a math is made from the math, as one of such an iteration already was. It was blank.
