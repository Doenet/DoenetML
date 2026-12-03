---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A write to a list goes where the document's DoenetML says it goes, as the document runs too. A `<list>` holding only a reference to a `<select>` whose `numToSelect` is a reference or a number written other than as `1` (`<list>$sel</list>`, with `numToSelect="$n"`) has its count fixed, as a `<list>` holding that `<select>` written in it already did: a bound `<mathInput list>` snaps back on another count, where it took any count while the select picked one. A `<list>` holding only a `<group>` of one list and a `<setup>` (`<list><group><mathList>1 2</mathList><setup>…</setup></group></list>`) passes a write to that list, which takes any count, as it does without the `<setup>`; another count snapped back. `<list extend="$cc.x"/>`, where `x` is a `<group>`, a `<conditionalContent>` or a `<select>` that picks one in one case and a list, `<repeat>` or `<sequence>` in another, is the error `<list>$cc.x</list>` already was (`doenet-e0094`), where it loaded with no message. A `<math>` (or other tag) made from a `<select>` or `<selectFromSequence>` whose `numToSelect` is written as a number other than `1`, such as `01`, is `doenet-e0064`, as for any chooser of several; it was made from the pick.
