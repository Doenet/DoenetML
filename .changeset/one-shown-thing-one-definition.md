---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

What shows one thing is decided one way by every check made when a document loads. A `<select>` written with `copy` (`<select name="c" copy="$s"/>`) and no `numToSelect` of its own shows one when the select it copies picks one, so a function given `$c` (`$$f($c)`) takes the list it shows as its arguments, as `$$f($s)` already did, where it was a blank. A `<select>` whose `numToSelect` is a reference (`numToSelect="$n"`), or a number written other than as `1` (`numToSelect="01"`), picks a collection, whatever it picks as the document runs: a `<list>` or `<mathList>` holding only it no longer passes a `<mathInput list>`'s write through to the list it picks when it picks one, so another count snaps back. A `<list>` or `<mathList>` with a component written in it that shows nothing now, alone or beside its own text, such as `<mathList><group/><group/></mathList>` or `<mathList>1 2 <group/></mathList>` (or a `<conditionalContent>` showing no case beside `1 2`), has its count fixed as any list holding a written component does: a bound `<mathInput list>` snaps back on another count, where such a list could take any count before.
