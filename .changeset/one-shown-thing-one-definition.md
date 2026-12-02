---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

What shows one thing is decided one way by every check made when a document loads. A `<select>` written with `copy` (`<select name="c" copy="$s"/>`) and no `numToSelect` of its own shows one when the select it copies picks one, so a function given `$c` (`$$f($c)`) takes the list it shows as its arguments, as `$$f($s)` already did, where it was a blank. A `<select>` whose `numToSelect` is a reference (`numToSelect="$n"`) picks a collection, whatever `$n` is: a `<list>` or `<mathList>` holding only it no longer passes a `<mathInput list>`'s write through to the list it picks when `$n` is `1`, so another count snaps back.
