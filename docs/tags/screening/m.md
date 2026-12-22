# Screening: the `<m>`, `<me>` and `<md>` tests

Where each of the JavaScript core's tests of `<m>`, `<me>` and `<md>` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case in the tag
specs, [`m.md`](../m.md), [`me.md`](../me.md) and [`md.md`](../md.md), or under a principle; a
principle or a tag statement with no case yet; the JavaScript core's internals; a duplicate of
another test; or open, with why. A test that checks several things is sorted by the part least
covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`mathdisplay.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/mathdisplay.test.ts)
- [`mathEmbeddedInputs.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/mathEmbeddedInputs.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

What is another spec's: how an input in an `<m>` is named for a screen reader (#4259); the text
style and color of an `<m>` (#4258); how the prototype viewer draws an embedded input, and the
`doenet-w0125` warnings about an input it can't draw in the math (#3351); an `<m>` at its anchor in
a graph (`<graph>`, #4243). Open, pending a decision (#3250): `$m.text` for LaTeX that doesn't read
as a math, and a `<choiceInput>` in an `<m>` (#4269 too). The `renderMode`, `latexTemplate`,
`embeddedInputComponentIndices`, `childIndicesToRender`, `typesetsOwnChildren` and `typesetByParent`
the tests read aren't public; a `<ref>`'s `linkText` is read as the paragraph's text shows it.

The text of an `<md>` (`$d.text`: its rows' text joined by `\\` and a line break, a numbered row's
number after it as ` (1)`) is `md.rows`', with one case.

## [`mathdisplay.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/mathdisplay.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 34 | inline and display | tag spec case | `m.latex: latex is the LaTeX drawn, and text its text`, `me.display: an me draws its LaTeX, with no number` | The `latex` and `text` of an `<m>` and an `<me>`, which the cases read; that one is inline and the other displayed it reads from `renderMode`, which isn't public. | internal |
| 65 | numbered equations | tag spec case | `me.number: a men is numbered, and a ref to it shows its number` | Three `<men>` numbered 1, 2 and 3, a `<ref>` to each showing `(1)`, `(2)`, `(3)`, and their `equationTag`s through an extend. | internal |
| 160 | dynamic numbered equations | open: another spec | `<ref>`, `me.number: an equation not shown takes no number, and the rest renumber when it shows`, `me.number: a men is numbered, and a ref to it shows its number` | `<men>`s in two repeats, between three others, renumbered as the repeats' counts change, refs showing each number. A `<ref>` to an iteration that isn't there shows `???`, and an extend of its `equationTag` nothing: what a ref naming nothing shows `ref.text` doesn't say. | internal |
| 414 | math inside | tag spec case | `m.values: a math and a number written in it are typeset`, `me.number: a men is numbered, and a ref to it shows its number` | A `<math simplify>` in an `<m>`, `<me>` and `<men>` puts in its value, `2 x`; the `<men>` is numbered 1. | internal |
| 448 | number inside | open: pending a decision | #3501, `m.values: a math and a number written in it are typeset` | A `<number>` in an `<m>`, `<me>` and `<men>` puts in its value, as a case does; these are complex (`3 + 4 i`, `-i`), and what a complex number is is open (#3501). | internal |
| 509 | align equations | tag spec case | `md.rows: an md draws its rows, aligned, with no numbers`, `md.number: an mdn numbers its rows, and an mrow number one row, with the document's other equations`, `md.number: an mrow number="false" in an mdn is not numbered, and text gives each row's number` | The LaTeX of an `<md>`, an `<mdn>`, an `<md>` of `<mrow number>` rows, numbered on from the `<mdn>`'s, as the cases, with an `<mrow number="false">` in an `<mdn>` not numbered and the `<md>`'s text. | internal |
| 561 | align equations with a literal ampersand | tag spec case | `md.rows: an md draws its rows, aligned, with no numbers` | Rows aligned with `&` in place of `\amp`: the LaTeX keeps `&`, as the case; the text is the same as with `\amp`, and an `<md>`'s text is `md.rows`', which its case checks with `&`. | internal |
| 599 | dynamic numbered aligned equations | open: another spec | `<ref>`, `md.number: an mdn numbers its rows, and an mrow number one row, with the document's other equations`, `me.number: an equation not shown takes no number, and the rest renumber when it shows` | `<mrow>`s a repeat makes in two `<mdn>`s, among `<men>`s, renumbered as the counts change, refs showing each row's number. A ref to an iteration that isn't there shows `???`, which `ref.text` doesn't say. | internal |
| 866 | dynamic numbered aligned equations, numbering swapped | open: another spec | `<ref>`, `md.number: an mdn numbers its rows, and an mrow number one row, with the document's other equations`, `me.number: an equation not shown takes no number, and the rest renumber when it shows` | As 599, with each row's `number` computed (`mod($i,2)=1`), so some rows of an `<mdn>` are unnumbered: they take no number, a ref to one shows `???` and its `equationTag` is missing. A row of an `<mdn>` left unnumbered isn't stated, and a ref to an iteration not there is the ref spec's. | internal |
| 1189 | separate with spaces when concatenate children | tag spec case | `m.values: two references side by side are typeset side by side` | `$b$s` in an `<m>`, an `<me>` and an `<mrow>`: two references side by side are put in with a space, `\beta s`, not `\betas`. The case checks an `<m>`; `m.values` states it, and `<me>` and `<mrow>` read as an `<m>`. | internal |
| 1236 | add commas to large integers | open: pending a decision | #3250, `<intComma>`, `m.latex: an m draws its LaTeX commands and commas as written` | `<intComma>` in a `<p>` and in an `<m>`, of a number or a `<math>`: the `<m>`'s LaTeX `25,236,501.35`, as the case; its `text`, `25, 236, 501.35`, is `$m.text` of LaTeX that doesn't read as one math, open; `<intComma>` outside an `<m>` has no spec. | internal |
| 1274 | lists inside displayed math | open: pending a decision | #3250, `LISTS-1.1: a list in an m shows its items, with no diagnostic` | Lists in an `<m>`, `<me>` and `<mrow>` show their items with commas, or spaces with `asList="false"`, in the LaTeX, as LISTS-1.1 states; their text, `s = 1, 2, 3`, is `$m.text` of LaTeX that doesn't read as one math, open. It writes an `<asList>` tag, which LISTS-1.1 says is gone: the test pins the old behavior. | internal |
| 1365 | a list in displayed math is display: commas, asList applies, no type check | principle, no case yet | `LISTS-1.1`, `LISTS-1.1: a list in an m shows its items, with no diagnostic` | Every kind of list, bare, in brackets and before `+ 1`, in an `<m>`, `<me>` and `<md>`: commas, spaces under `asList="false"`, nothing for an empty list, and no diagnostic. The case has one list before `+ 1` in an `<m>`; the rest LISTS-1.1 states. | LISTS-1.1, internal |
| 1456 | change essential latex | open: unstated, checkable now |  | An `<updateValue>` with `type="text"` writes `\frac{1}{2}` to `$m.latex` of an empty `<m>`, and the `<m>` draws it. No statement says an `<m>`'s `latex` can be written. | internal |
| 1480 | subscripts and superscripts numbers to unicode text | open: unstated, checkable now | `m.latex: latex is the LaTeX drawn, and text its text` | An `<m>`'s text writes numeric subscripts and superscripts as Unicode (`x₁`, `z⁴⁵⁶`, `a₇₊₈₋₉₀`), as the case's `x²`, in a `<p>` and through `$m.text`; an `<md>`'s text likewise, its rows joined by `\\`, as `md.rows` states. | internal |
| 1534 | m in graph | tag spec case | `graph.anchor: a text, a math, a number and an m are drawn at their anchors, the origin and centered unless written`, `graph.anchor: an m and an md are dragged by their anchors`, `graph.anchor: draggable="false", fixed and fixLocation hold what is placed at an anchor`, `graph.anchor: an anchor, a position and the settings that hold a text, from inputs, and an anchor and draggable changed by inputs bound to them` | An `<m>` in a graph at its anchor, `positionFromAnchor`, `draggable`, `fixed` and `fixLocation`, from inputs, and moved by a drag (`test_in_graph`): what a graph places at an anchor, as the cases check for an `<m>` and, from inputs, a text. |  |
| 1545 | m in graph, handle bad anchor coordinates | open: another spec | `<graph>`, #4243 | An `<m>`'s anchor given `x`, then `(6,7)`, then `q`, read through `$math1.anchor`: an anchor is the graph's (#4243). | internal |
| 1609 | me in graph | tag spec case | `graph.anchor: an me is drawn at its anchor and dragged by it, and a fixed one stays`, `graph.anchor: draggable="false", fixed and fixLocation hold what is placed at an anchor`, `graph.anchor: an anchor, a position and the settings that hold a text, from inputs, and an anchor and draggable changed by inputs bound to them` | As `m in graph`, for an `<me>`. |  |
| 1620 | md in graph | tag spec case | `graph.anchor: an m and an md are dragged by their anchors`, `graph.anchor: draggable="false", fixed and fixLocation hold what is placed at an anchor`, `graph.anchor: an anchor, a position and the settings that hold a text, from inputs, and an anchor and draggable changed by inputs bound to them` | As `m in graph`, for an `<md>`. |  |
| 1774 | color m via style | open: another spec | #4258, `<styleDefinition>` | An `<m>`'s `textStyleDescription`, `textColor` and `backgroundColor` from its `styleNumber`, also changed and in a graph: an `<m>`'s style is #4258's. | internal |
| 1800 | color me via style | open: another spec | #4258, `<styleDefinition>` | As `color m via style`, for an `<me>`. | internal |
| 1826 | color md via style | open: another spec | #4258, `<styleDefinition>` | As `color m via style`, for an `<md>`. | internal |
| 1852 | math copied by plain macro, but not value, reflects style and anchor position | open: another spec | `graph.anchor: an extend that writes no anchor shares its source's, and a drag of either moves both`, #4258, `<styleDefinition>` | An `<m>` in a graph extended into another graph and a `<p>` keeps its LaTeX, `styleNumber` and anchor, and follows a drag; a text extending its `latex` doesn't. The anchor and the drag are `graph.anchor`'s, as the case checks for a text and a math; the style waits for #4258. | internal |
| 2177 | m adapts into math, text | tag spec case | `m.as-value: an m read as a math is its math`, `m.as-value: an m or an me read as a text is the text of its math, not its LaTeX` | `$m` in a `<math>` is its math, and in a `<text>` the text of its math, `x² + y`, as the cases. | internal |
| 2208 | can invert adapted math | tag spec case | `m.as-value: an input bound to an m writes back to it` | A `<mathInput>` bound to an `<m>` shows its math, and what is typed is the input's value. | internal |

## [`mathEmbeddedInputs.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/mathEmbeddedInputs.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 26 | an unfilled input leaves a blank in latex and text | tag statement, no case yet | `m.latex`, `m.as-value: an m with an empty input read as a math has a blank in it`, `m.inputs: the latex holds the blank, then the value` | An empty input in an `<m>` is a blank in its LaTeX, and its math has `＿` as an operand of `+`, as the cases check (with a `<mathInput>`, where the test has a `<textInput>`). The `<m>`'s text, `x = ＿ + 3`, no case reads. |  |
| 48 | a filled-in input contributes its value, not a blank | tag spec case | `m.inputs: a filled text input goes in as its text` | A `<textInput>` typed `y^2` puts its value in the LaTeX, `x = y^2 + 3`. |  |
| 68 | an aligned display blanks only the rows that need it | tag statement, no case yet | `m.inputs`, `md.rows` | An empty input in one `<mrow>` is a blank in that row of the `<md>`'s LaTeX only, and the `<md>`'s text holds `＿` and `sin(x)`: `md.rows` with `m.inputs` give both; no case has an input in an `<md>` with its text read. |  |
| 89 | public latex is unchanged by embedding | tag spec case | `m.inputs: the latex holds a reference's value and a prefilled input's value` | A `<textInput prefill="abc">` in an `<m>`: its LaTeX is `x = abc`. |  |
| 105 | an embedded input becomes a marker in the template | JavaScript internals |  | `embeddedInputComponentIndices`, `latexTemplate` and `childIndicesToRender`, which aren't public. | internal |
| 130 | typing changes latex but not the template | tag spec case | `m.inputs: the latex holds the blank, then the value` | Typing in the input changes the `<m>`'s LaTeX, as the case; that `latexTemplate` stays isn't public. | internal |
| 162 | math with no inputs is untouched | JavaScript internals |  | `embeddedInputComponentIndices`, `childIndicesToRender` and `latexTemplate` of an `<m>` with no input, which aren't public. | internal |
| 177 | a choice input contributes its selection, or a blank | open: pending a decision | #3250, #4269 | An inline `<choiceInput>` in an `<m>` is a blank until chosen, then its choice, in the LaTeX and text: a `<choiceInput>` in an `<m>` is open. |  |
| 210 | only an inline choice input is embedded | JavaScript internals | #3250 | Which `<choiceInput>` is embedded, read from `embeddedInputComponentIndices`, which isn't public; a `<choiceInput>` in an `<m>` is open besides. | internal |
| 241 | an input shaped wrongly for an expression warns and is flattened | open: another spec | #3351, `<textInput>` | An `expanded` `<textInput>` in an `<m>` is `doenet-w0125`, and its value is in the LaTeX: whether the viewer can draw an input in the math is #3351's. | internal |
| 271 | a relative width warns, whether a percentage or em | open: another spec | #3351, `<textInput>` | A `<textInput width="10em">` in an `<m>` is `w0220` (a `<textInput>`'s width) and `w0125` (a relative width can't be drawn in the math, #3351's). |  |
| 289 | a block choice input warns for its own reason | open: pending a decision | #3250, #3351 | A `<choiceInput>` not `inline` in an `<m>` is `w0125`: a `<choiceInput>` in an `<m>` is open, and how one is drawn there #3351's. |  |
| 304 | math on a graph embeds nothing and says why | open: another spec | #3351, `<graph>` | An `<m>` in a graph holding a `<textInput>`: `w0125`, the value in the LaTeX. How the input is drawn is #3351's, and an `<m>` in a graph the graph's. | internal |
| 334 | a hidden input is not embedded | tag spec case | `m.inputs: a hidden input's or math's value still goes in` | A hidden `<textInput prefill="abc">` in an `<m>` puts `abc` in the LaTeX, with no warning: an `<m>` is a value (VALUES-1.5), so a hidden child takes part in it (INHERITANCE-1.12). The case checks a hidden `<mathInput>` and `<math>`; a hidden `<textInput>`, as here, goes in as `\text{abc}` on the cells core (#4272). | internal |
| 354 | a math input is embedded | tag spec case | `m.inputs: the latex holds the blank, then the value` | An empty `<mathInput>` in an `<m>` is a blank in its LaTeX; the template it reads isn't public. | internal |
| 370 | a math input contributes latex, not text notation | tag spec case | `m.inputs: LaTeX typed into an input goes into the math as LaTeX`, `m.as-value: an m read as a math is its math` | A `<mathInput>` typed `\sqrt{2}` puts its LaTeX in the `<m>`'s, `x = \sqrt{2}`, not its text `sqrt(2)`, and the `<m>`'s math is `x = sqrt(2)`. The case types `\sqrt{2}` and reads the LaTeX; the math part is `m.as-value`'s. |  |
| 396 | typing in a math input changes latex but not the template | tag spec case | `m.inputs: the latex holds the blank, then the value` | Typing in a `<mathInput>` changes the `<m>`'s LaTeX, as the case; the template isn't public. | internal |
| 425 | a math input on a graph is flattened and says why | open: another spec | #3351, `<graph>` | A `<mathInput>` in an `<m>` in a graph: `w0125`, its value in the LaTeX. How it is drawn is #3351's. | internal |
| 452 | the expression names a math input too | open: another spec | #4259, `<shortDescription>` | A `<mathInput>`'s `shortDescription` from the `<m>` around it, and no `a0003`: how an embedded input is named is #4259's. |  |
| 472 | the expression names the input it holds | open: another spec | #4259, `<shortDescription>` | A `<textInput>`'s `shortDescription` from the `<m>` around it, and no `a0003`. |  |
| 493 | a row of an aligned display names the input it holds | open: another spec | #4259, `<shortDescription>` | An input in an `<mrow>` named from its row, with the alignment marker left out. |  |
| 520 | the expression is spoken as text, not as LaTeX | open: another spec | #4259, `<shortDescription>` | The name read through the math parser, `blank/2 = sin(x)`. |  |
| 536 | an author's own description still wins | open: another spec | #4259, `<shortDescription>` | An input's own `<shortDescription>` names it, not the `<m>`. |  |
| 552 | several blanks in one expression are numbered | open: another spec | #4259, `<shortDescription>` | Two inputs in one `<m>`, each named with its own blank numbered, `blank 1 of 2`. |  |
| 573 | an aligned display composes its rows' templates | JavaScript internals |  | An `<md>`'s `latexTemplate`, `typesetsOwnChildren` and `embeddedInputComponentIndices`, which aren't public. | internal |
| 606 | an external label names the input, so the expression does not | open: another spec | #4259, `<shortDescription>` | A `<label for>` names the input, so its `shortDescription` is empty, with no `a0003`. |  |
| 622 | a row typesets itself only outside an aligned display | JavaScript internals |  | An `<mrow>`'s `typesetByParent`, in an `<md>` and alone, which isn't public. | internal |
