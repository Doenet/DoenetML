---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Written inputs, one diagnostic per cause, names the branches type differently, and what a function or a reference is given (#2731).

- An input written in a `<textInput>` is `doenet-e0100`, as in a `<mathInput>`: its children are its value. It was a positionless `doenet-w0107` from the hidden `<text>`.
- A `copy` whose source is a name in an iteration of a repeat (`copy="$r[1].c"`) is read at load, so the input it pastes, or the `inline` of a `<choiceInput>` it copies, is checked as for any other source. A `<group copy>` of a `<conditionalContent>` or `<select>` pastes what its cases or options hold, so an input there is `doenet-e0100` in a tag that doesn't show it.
- An inline `<choiceInput>` or `<answer>` made with `copy` or `extend` from one shown as a list of choices, one of whose choices holds an input, is `doenet-e0100` at the copy; the input showed as `＿` in its menu.
- An input made from an `<answer>` (`<choiceInput copy="$a"/>`, `<mathInput copy="$a"/>`) is `doenet-e0065` at load. It was an uncoded internal error, or stopped the document, and a `<choiceInput>` made from an inline `<answer>` was read as inline, giving a false `doenet-e0100`.
- One cause, one diagnostic: an input written in an `extend` is `doenet-e0100` alone (no `doenet-e0057` or `doenet-w0169` beside it, and `doenet-e0057` for other children suggests a form without the input); a list's item that is an error of its own (`doenet-e0091`, `doenet-e0093`, `doenet-e0094`, or a repeat's value whose `for` is `doenet-e0081`) gives no `doenet-w0213`; a value holding an error in a list (`<math><bogus/></math>`, `<math><mathInput/></math>`) is read as that error, so a list, sort, tally, repeat or comparison reading it adds no `doenet-e0076`, `doenet-e0081` or `doenet-w0203`; a tag made from a `<sort>` or `<shuffle>` in error, or from a list holding only errors, adds no `doenet-e0064` or `doenet-e0065`.
- A list tag of a name the cases declare with different types (`<mathList extend="$cc.x"/>`, `<list extend>` through an iteration or a copy, a `<textList>` in one case and a `<mathList>` in another) is `doenet-e0094`, as `<list>$cc.x</list>` is. A scalar tag (`<math extend="$cc.x"/>`) stays `doenet-e0066`, now naming the cases and their tags instead of suggesting `<math>$cc.x</math>`, which is `doenet-e0094` itself.
- A collection of numbers in one case and of maths in another (`<numberList name="x">` and `<mathList name="x">`, or a `<list>` of each) is one type, a collection of maths, so `$cc.x`, `<list extend="$cc.x"/>` and `$cc.x[1]` work as the case changes. A scalar `<number name="x">` in one case and `<math name="x">` in another stays `doenet-e0094`.
- A repeat with `type` written types every item of its `for` (`<repeat for="$nl" type="math">` of a `<numberList>`, a `<sequence>` or a `<collect>` of numbers has math values), in each iteration and in the messages that name it. A referenced `<choiceInput>` in a mix of types is named by its value's type.
- What isn't a value given to a function by itself (`$$f($c)` of a `<circle>`, `$$f($g)` of a `<group>` of several, also as what a `<conditionalContent>` shows or in an `<evaluate>`'s `input`, as is a case holding several components, which was spread) is `doenet-w0203` at the reference and a blank, as a list of them is. The message suggests the property to write, or a `<collect>` to make a group's components a list. An input or slider given so is still given its value (`$$f($s)`).
- A name every case or option declares as a list, given to a function (`$$f($cc.x)`, `$$f($s.x)`), gives the shown list's items as the arguments, as `<evaluate input="$cc.x">` does; it was a blank with no diagnostic. A list of what aren't values there is `doenet-w0203`. Lists whose items are of different types there (maths in one case, circles in another) stay `doenet-e0094`, as for the reference alone.
- `doenet-e0064` suggests no index into a list or group whose items can't make the tag either; it says so instead.
- The editor reports a list's `type` or a `<collect>`'s `componentType` naming a tag in another case (`type="Math"`) as `doenet-w0197`, as the core does, and names the list's type as the core reads it.
- The info `doenet-i0065` for a text entry holding a comma is reported once, at the list that shows it: not again at a list that is another list's item, nor at a hidden list, once their entries are computed.

Part of #2731.
