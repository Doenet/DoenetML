---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
"@doenet/doenetml-headless": patch
---

An empty `<list>` with no `type`, written directly in a list, takes that list's type (D46 part 1 item 16, amended, #2735).

- **A list of references can hold an empty list of its own to add to.** In `<list name="l">$a $b <list name="l2"/></list>` with `a` and `b` texts, `l2` is now a list of texts, where it was a list of maths and the whole list `doenet-e0076`. The same in a `<textList>`, `<numberList>`, `<booleanList>`, `<pointList>` or a `<list>` with `type`, and through other empty lists (`<textList><list><list/></list></textList>` is all texts). When every list around it is also empty with no `type`, it is a list of maths, as before; in a list of objects such as `<atom>`s, it is an empty list of those objects, where it was `doenet-e0076` (and, like any empty list, of that type where it is named: beside a `<math>` it is `doenet-e0076`).
- **Not through a reference, nor in other surroundings.** `<list>$a $e</list>` of `<list name="e"/>` written elsewhere is still `doenet-e0076`, whose message now says that `e` is a list of maths and to write `type` on it. An empty list in a `<sort>`, a `<math>`, a `<tally>` or another tag that reads a list, a list with anything written in it, and a list with `type` written are unchanged.

Closes #2735.
