---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
"@doenet/doenetml-headless": patch
---

A component's own `hide` carries to every reference to it, and a hidden component keeps its label.

- **A reference to a hidden group, select, repeat or list is hidden** (D9, D66 decision 1, #246). A component written with `hide` was hidden wherever it was referenced only when it was a plain component such as a `<math>` or a `<point>`. A bare reference to a hidden `<group>`, `<select>`, `<repeat>`, `<repeatForSequence>`, `<conditionalContent>`, `<sequence>`, sampler, `<sort>`, `<shuffle>`, `<intersection>`, `<substitute>` or list (`<numberList>`, `<pointList>`, `<cumulativeSum>`, …) was shown, and so was `<text extend="$s"/>` of a hidden select. Each is now hidden, as `<group extend="$g"/>` and `$c` of a `<collect hide>` already were. This is a breaking change for content that hid one of these and showed it elsewhere with `$x`: move the definition into a `<setup>`, or write `hide="false"` on the reference. Hiding that comes from a container or a `<setup>` still does not carry, a reference with its own `hide` is hidden or shown as it says, and a reference to one part of a hidden component (`$s[1]`, `$s.t`, `$l[2]`) or to a property of it is shown. A bare reference to an input or an `<answer>` is still shown, since it is the value entered or submitted, a property; `<mathInput extend="$mi"/>` of a hidden input is hidden with it.
- **A hidden component keeps its label** (#571). `$P.label` of a `<point hide>` with a `<label>` child was blank, and so was the label of `<point extend="$P" hide="false"/>`; both now show the label, as `<point copy="$P" hide="false"/>` did. The same held for the children of a `<label>`: a `<text>` or `<m>` in the label of a hidden point, or in a `<label>` inside a hidden `<p>`, was left out of the label, and `$l.text` of a `<label name="l" hide>` left out all its components. Only a `<label hide>`, or a child of the label with its own `hide`, is left out of an object's label now, and a label's own value keeps every child without a `hide` of its own. A reference in a `<label>` or a `<choice>` (`$t`) is left out of its text when its referent is hidden, as it is not drawn there; a `<choice>`'s text used to include it, and such a reference no longer leads a list item (`<li>$t more</li>`) as if it were drawn.
- **A reference to a label in the loose text of a `<section>` no longer reports a cycle** (#1463). `Click the $toggle.label button.` written directly in a `<section>` that holds `toggle` gave `doenet-e0005`; it now shows the label.

Closes #246, #571, #1463.
