---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Written inputs, one diagnostic per cause, and names the branches type differently (#2731, items 1–14).

- An input written in a `<textInput>` is `doenet-e0100`, as in a `<mathInput>`: its children are its value. It was a positionless `doenet-w0107` from the hidden `<text>`.
- A `copy` whose source is a name in an iteration of a repeat (`copy="$r[1].c"`) is read at load, so the input it pastes, or the `inline` of a `<choiceInput>` it copies, is checked as for any other source. A `<group copy>` of a `<conditionalContent>` or `<select>` pastes what its cases or options hold, so an input there is `doenet-e0100` in a tag that doesn't show it.
- An inline `<choiceInput>` or `<answer>` made with `copy` or `extend` from one shown as a list of choices, one of whose choices holds an input, is `doenet-e0100` at the copy; the input showed as `＿` in its menu.
- An input made from an `<answer>` (`<choiceInput copy="$a"/>`, `<mathInput copy="$a"/>`) is `doenet-e0065` at load. It was an uncoded internal error, or stopped the document, and a `<choiceInput>` made from an inline `<answer>` was read as inline, giving a false `doenet-e0100`.
- One cause, one diagnostic: an input written in an `extend` is `doenet-e0100` alone (no `doenet-e0057` or `doenet-w0169` beside it, and `doenet-e0057` for other children suggests a form without the input); a list's item that is an error of its own (`doenet-e0091`, `doenet-e0093`, `doenet-e0094`, or a repeat's value whose `for` is `doenet-e0081`) gives no `doenet-w0213`; a value holding an error in a list (`<math><bogus/></math>`, `<math><mathInput/></math>`) is read as that error, so a list, sort, tally, repeat or comparison reading it adds no `doenet-e0076`, `doenet-e0081` or `doenet-w0203`; a tag made from a `<sort>` or `<shuffle>` in error, or from a list holding only errors, adds no `doenet-e0064` or `doenet-e0065`.
- A list tag of a name the cases declare with different types (`<mathList extend="$cc.x"/>`, `<list extend>` through an iteration or a copy, a `<numberList>` in one case and a `<mathList>` in another) is `doenet-e0094`, as `<list>$cc.x</list>` is. A scalar tag (`<math extend="$cc.x"/>`) stays `doenet-e0066`, now naming the cases and their tags instead of suggesting `<math>$cc.x</math>`, which is `doenet-e0094` itself.

Part of #2731.
