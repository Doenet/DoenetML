---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

Leftovers of the boolean and cycle work. A `<group extend="$g">` with children of its own, in an option of a `<select>` or the template of a `<repeat>`, loads, holding `g`'s content and then its own, where it stopped with a false circular dependency. `$q` in the label of a point that `<p name="q">` (or a `<graph>`, a `<caption>`) holds, also through a `<group>` or a `<conditionalContent>` between them, is a circular dependency (`e0005`) found when the document loads, also in a case not shown, where before it was found only when shown. So is such a copy made through a `<group>` holding `$q`, a `copy` of a tag holding it (`<text copy="$t"/>`) or a tag extending one, a `<collect>` of what holds it (also through a copy or another `<collect>` in what it collects from), or an index into a `<repeat>` or `<collect>` holding it, or into an extend of one (`$r[1]`), which ran away, overflowed the stack or threw when the document ran. A reference to a `<sort>`, a `<shuffle>` or a `<collect>` where a value is read (in a label) reads each point it makes as its value, so `$s` in the label of a point that `s` sorts an extend of is no false circular dependency; nor is a `<sort>` of values made a list, a `<sort>` or `<shuffle>` in error, or an `extend` of a `<module>` (or of an extend of one) that sets a module attribute, which make no copy. What reads the value of a tag reads no label in it and nothing a `<text>` drops: `$t` of `<text name="t">$q</text>` is no false circular dependency in the label of a point that `q` holds or extends, or in a `<text>` written in `q`. An index after a `<select>` some of whose options hold nothing and others something is an info, not a warning, in the variants picking an empty one. The advice of `w0191` and `e0095` through a group made from a reference (`$g`, `<group extend="$g"/>`) now works: name the group in each option (`<group name="h" extend="$g"/>`) and write `$s.h.P`. `w0203` calls a math a math, and a warning quotes an operator as written (`!=`, `not`, `<=`), not as `≠`, `¬`, `≤`.

**Breaking:** an index after a pick that may be empty reports an info, not a warning, in those variants.
