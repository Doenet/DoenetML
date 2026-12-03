---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

The rest of what a copy given children makes, and some values and messages left over from the rules on which value a tag may be made from:

- **A tag whose children are a set of like things it holds adds children on a copy, as a container does.** `<considerAsResponses copy="$c">`, `<constraintUnion copy>`, `<annotations copy>`, `<styleDefinitions copy>` and `<feedbackDefinitions copy>` given children keep their source's and add the written ones after them; they held only the written ones. `<answer>`, `<choiceInput>` and `<triggerSet>` copies add children as before.
- **A child a copy doesn't take replaces nothing.** `<number copy="$n"><point/></number>` of `2` is `2`, with a warning that the `<point>` is an invalid child (it was `NaN`, with no warning). So is a `<label>` written on a copy of a tag that takes no label (`<text copy="$t"><label>L</label></text>` of `hi` is `hi`; it was `hiL`), and a list copy given only a child that is no entry keeps its source's entries, with the warning: `<mathList copy="$ml">$lab</mathList>` of a `<label>`, `<mathList copy="$ml"><circle/></mathList>` and `<numberList copy="$nl"><point/></numberList>` (they had none, or a `NaN` entry).
- **A name among the entries a list copy's own replace is an error.** In `<mathList copy="$L" name="L2"><math>3</math></mathList>`, `$L2.h` of an entry `<math name="h">` of `L` names nothing, and never will: it is now an error when the document loads (`doenet-w0104`, saying why); it was a blank with no message.
- **An entry of a list copy given entries may read an earlier one**, as in a list written on its own: `<numberList name="L2" copy="$L">5 <number>$L2[1]+1</number></numberList>` is `5, 6`; it was a circular-dependency error.
- **A composite written in a value tag is judged as what it shows.** `<number><conditionalContent>…<line/>…</conditionalContent></number>` is a blank with a warning naming the line's slope (`doenet-w0203`), as `<number>$cc</number>` is; it was a silent `NaN`.
- **Writing back.** Typing something that isn't a number (`x`) into an input bound to an entry of a `<numberList>` made from a text input leaves the text input as it was, and the input snaps back; it wrote `NaN` to it.
- **Angles.** An angle made from a text holding LaTeX without `isLatex` (`\frac{\pi}{2}`) is still the blank `<math extend="$t"/>` makes, now with an info saying the text can't be read as math (`doenet-i0053`). An angle's `degrees` after an edit through `radians` to a multiple of π is exact (`60`, not `60.00000000000001`).

Closes #2707.
