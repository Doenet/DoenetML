---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

A list of texts with an entry holding a comma, which shows as more entries than it has (`<text>red, green</text>` and `blue` show `red, green, blue`), gives an info naming the entry (`doenet-i0065`), which follows the entry's text as it changes. A function given a list of what aren't values (`$$f($cl)` of a list of `<circle>`s, `<p>`s, or `<group>`s of several, or `<evaluate input="$cl">`) gives a blank with `doenet-w0203`, which suggests an item's property (`$cl[1].radius`), or, for an item of several components, a name given to one (`$l[1].P`), where it was a silent blank or `doenet-w0106` (a list holding a `<group>` of several maths gave the group's maths as the arguments); a list of objects that stand in as maths (`<atom>`s, `<point>`s) still gives their maths, and a list of booleans keeps its `doenet-w0203` saying they are true or false, not numbers. A `<conditionalContent>` or one-pick `<select>` given to a function stands for what it shows, as in an `<evaluate>`'s `input`: a list shown gives its items as the arguments, one value is one argument, and nothing shown gives none (`$$f($cc)` was a blank when a list was shown); when what is shown isn't the arguments the function takes, the whole call is a blank, as an `<evaluate>` is (`$$f($cc, 1)` was `＿ + 1`). Messages name a `<list>` as written: a circular dependency through one (`doenet-e0005`) names `<list>`, not `<mathList>`, and `<atom extend="$l"/>` of a `<list>`, `<sort>` or `<shuffle>` of several atoms suggests `$l[1]` (`doenet-e0064`), unless an item is a `<group>` of several, which `$l[1]` picks whole, or one item can't make the tag (`<text extend="$l"/>` of `<p>`s). The editor reports a `<list>`'s `type` naming no type of list as the error `doenet-e0099`, as the document does, not the warning `doenet-w0116`.
