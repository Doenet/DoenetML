---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A `<conditionalContent>` and a chooser that picks one stand for what they show, in more places. **This is a breaking change for authors** in two ways: a few references that loaded are now errors (a property only some collections' tags have, and the every-branch rule through an iteration or a copy, below), and `$s2[1]` and `$s2.numItems` of a chooser written with `extend`, or `copy` and no `numToSelect`, of one that picks one now mean something else.

- **A document with a reference through a composite named in a `<section>` in an option of a one-pick `<select>`, itself in a `<section>` in an option of another (`$s2.s1.cc`), loads.** It stopped with "Attempting to set value of stateVariable replacementSourceIdentities … while it is still unresolved!".
- **A chooser written with `extend`, or with `copy` and no `numToSelect`, of one that picks one picks one too**, as the one it copies does: `$s2[1]` of `<select name="s2" extend="$s"/>` reaches into the pick, and `$s2.numItems` names nothing (`doenet-w0104`). They were the pick and `1`. Of a one-pick `<selectFromSequence>`, `$s2[1]` names nothing, as `$s[1]` does; it was its value. An index after one, and after a copy written with `numToSelect="1"` of a select of several, is now decided when the document loads (`doenet-e0095` when the options hold different types), as after the select it copies.
- **A tag made from a case or pick that holds a `<conditionalContent>` or a one-pick `<select>` is made from what that shows** (`<math extend="$s"/>` of an option holding a `<conditionalContent>`), and follows it as it changes. It was a blank with no message.
- **A tag made with `extend` as another type is fixed when its source is**: `<text extend="$m"/>` of a fixed `<math>`, `<vector extend="$P"/>` of a point in a `<graph fixed>`, `<text extend="$a"/>` of a `<selectFromSequence>`, whose value is fixed, and one made from a property or a list entry, as `<text extend="$m.value"/>`, `<text extend="$P.x"/>` and `<text extend="$ml[1]"/>` of a `<mathList fixed>`. Its `fixed` (and `fixLocation`) read `false`, though edits through it were refused.
- **An index after a `<group>` holding only `$cc`, while no case of `cc` is shown,** gives what `$cc[1]` gives (an info while a case can be shown, `doenet-i0054` for a tag), not `doenet-w0188`.
- **The editor no longer offers `numItems` after `$s.` of a one-pick select**, or of a `<conditionalContent>`.
- **The every-branch rule compares collections by the type of their items** (CHOICES-1.5): `$cc.x` with `x` a `<repeat>` of maths in one case and a `<select>` of maths (picking several) in another shows the list, `$cc.x[2]` is a math, and `<mathList extend="$cc.x"/>` works. They were `doenet-e0094`. A property only some of their tags have (`$cc.x.displayDigits` of a `<repeat>` and a `<selectFromSequence>`) is `doenet-e0093`; collections of maths and of texts are still `doenet-e0094`, and `<repeat extend="$cc.x"/>` is still `doenet-e0071`.
- **The every-branch rule holds through an iteration or a copy**: `$outer[1].cc.r` and `$sec2.cc.r` of a `<section name="sec2" copy="$sec"/>` are `doenet-e0093` when a case (or an option of a one-pick `<select>`) lacks `r` (they were a blank with no message) and `doenet-e0094` (`doenet-e0066` on a tag) when `r` has different types in different cases (they changed type with the case).
