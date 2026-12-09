---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

An index after a property selects the entries of the property's value, as an index into a `<math>` holding that value does: `$P.coords[1]` of `<point name="P">(3,4)</point>` is `3` (as `$P[1]` and `$P.xs[1]` are), and `$mi.immediateValue[2][1]` of a matrix is its entry in row 2, column 1. The same holds after an entry of a list (`$pl[2].coords[1]`), after a reference to the component, with an index from a value, in an attribute and written as a tag, and a write through one (`<mathInput bindValueTo="$P.coords[1]"/>`) changes that coordinate. It holds too for a property whose type the document decides when it loads, such as `$a.submittedResponse[2]` of an `<answer>` with a `<mathInput>`, and for `$a.currentResponse[2]`. An index after a property whose value is a list selects the list's entry: `$a.submittedResponse[2]` of an answer whose response is a `<choiceInput selectMultiple>` is the second choice selected, and `$img.licenseCodes[1]` an image's first license code. A property whose value has no entries (`$n.value[1]`) still names nothing with warning `w0100`; an index past the entries names nothing, silently.

**Breaking:** `$P.coords[1]` and `$pl[2].coords[1]` were a blank with warning `w0100`, and now give the coordinate; `$a.submittedResponse[2]` of a list response and `$img.licenseCodes[1]` were the same blank, and now give the entry. `$a.currentResponse[1]` was the whole response and `$a.currentResponse[2]` a blank; they now give the response's entries, as `$a.submittedResponse[1]` does.

**Breaking:** an index after a property that stands for an array's entry (`x` for the first coordinate, a `<choiceInput>`'s `selectedValue`, an `<odeSystem>`'s `numericalSolution`), or after that entry named directly (`$P.x1[2]`), now selects the entries of that entry's value, as after any property, instead of the array's other entries. `$P.x[2]` of `<point name="P">(3,4)</point>` was `4` and `$P.x[1]` was `3`; both now name nothing with `w0100`. `$ci.selectedValue[2]` of a choice holding `(7,8)` was a blank and is now `8`. `$ode.numericalSolution[2]` was the second solution and now names nothing with `w0100`: write `$ode.numericalSolutions[2]`.
