---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

The items of a `<sort>` or `<shuffle>` are read one way by every check made when a document loads. A `<list>` holding a `<sort>` written as text (`<sort name="so">3 1 2</sort>`) now takes the type of its items, so `<list>$so <text>hi</text></list>` is an error for mixing numbers and a text (`doenet-e0076`), as `<sort>$so <text>hi</text></sort>` already was. Likewise `<list>$so</list>` is a list of numbers (it was a list of maths), and a `<sort>` of letters (`b a c`) beside a `<math>` in a `<list>` is the mixing error (it was a list of maths). An index into a `<sort>`, `<shuffle>`, `<select>` or `<collect>` (`$so[2]`) is one of its items: `<list>$so[2] $so[3]</list>` is a list of numbers with no warning that its type can't be read, and `<sort>$so[2] <text>hi</text></sort>` is the mixing error too. A `<repeat>` whose `for` holds such an index (`for="$sh[2] $sh[1]"`) gives its value the items' type, so a `<boolean>` of a `<shuffle>` shows as `true` or `false` in a `<list>` instead of a blank. Such an index beside an item of another type in `for` (`for="$sh[2] $t"`), or of a type other than the repeat's `type`, is now the error the whole `$sh` there already was (`doenet-e0081`). An index into items that are numbers and maths is a math, so `$sh[2]` of `<shuffle><number>1</number><math>x</math></shuffle>` no longer shows `x` as `NaN` in a `<list>`.
