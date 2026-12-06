---
"@doenet/doenetml": patch
"@doenet/standalone": patch
"@doenet/doenetml-iframe": patch
"@doenet/doenetml-headless": patch
"@doenet/vscode-extension": patch
"doenet-vscode-extension": patch
---

The rest of what a copy given children makes, and some values and messages left over from the rules on which value a tag may be made from:

- **A list copy given entries adds them after its source's.** Lists hold a set of like things, as a container does: `<mathList copy="$ml">3 4</mathList>` of `<mathList name="ml">1 2</mathList>` is `1, 2, 3, 4` (it was `3, 4`), and so for `<list>` and every typed list. A `<matrix>`'s `<row>` or `<column>` and a curve's `<controlVectors>` are not collections, so their copies given children still replace the source's (`<row copy="$r">5</row>` is the row `5`). The source's entries are copied as they were, unlinked, and a name among them names the copy's entry (`$L2.h` of an entry `h` of `L`; it was a blank). A child the list doesn't take, such as a `<circle>` or a `<label>` in a `<mathList>`, is left out with a warning, as in the list written alone, and the source's entries stay.
- **A list's `extend` may be given entries.** `<mathList extend="$l">3 4</mathList>` of `<mathList name="l">1 2</mathList>` is `1, 2, 3, 4`: `l`'s entries, shared (an edit of one reaches `l`), then its own, as `<mathList>$l 3 4</mathList>` is; it was an error (`doenet-e0057`). Its `numItems` is its own (4), a name among `l`'s entries reaches `l`'s, and a write to it as a whole keeps its count. A `<label>` or `<shortDescription>` on it is read as in that list too (left out with a warning in a `<mathList>`, an entry in a `<textList>`), no longer an error. This holds for a list made from any collection: `<list extend="$s">3</list>` of a `<sequence>`, `<sort>`, `<shuffle>`, `<collect>` or `<repeat>`, or of `$P.xs`, is its items then `3`. The extend of a `<sequence>`, `<sort>`, `<shuffle>` or `<collect>` itself given children is still an error, which now suggests `<list>$s 3</list>`.
- **A tag whose children are a set of like things it holds adds children on a copy, as a container does.** `<considerAsResponses copy="$c">` and `<annotations copy>` given children keep their source's and add the written ones after them; they held only the written ones. `<answer>`, `<choiceInput>`, `<triggerSet>` and `<constraintUnion>` copies add children as before.
- **A child a copy doesn't take replaces nothing.** `<number copy="$n"><point/></number>` of `2` is `2`, with a warning that the `<point>` is an invalid child (it was `NaN`, with no warning). So is a `<label>` written on a copy of a tag that takes no label (`<text copy="$t"><label>L</label></text>` of `hi` is `hi`; it was `hiL`). So is a reference to a `<point>` on a `<text>` or `<textInput>` copy, as a `<point>` written there is (`<text copy="$t">$P</text>` is `hi`; it was the point's text).
- **A composite written in a value tag is judged as what it shows.** `<number><conditionalContent>…<line/>…</conditionalContent></number>` is a blank with a warning naming the line's slope (`doenet-w0203`), as `<number>$cc</number>` is; it was a silent `NaN`.
- **Writing back.** Typing something that isn't a number (`x`) into an input bound to an entry of a `<numberList>` made from a text input leaves the text input as it was, and the input snaps back; it wrote `NaN` to it.
- **Angles.** An angle made from a text holding LaTeX without `isLatex` (`\frac{\pi}{2}`) is still the blank `<math extend="$t"/>` makes, now with an info saying the text can't be read as math (`doenet-i0053`). An angle's `degrees` after an edit through `radians` to a multiple of π is exact (`60`, not `60.00000000000001`).

Closes #2707.
