# Screening: the `<textInput>` tests

Where each of the JavaScript core's `<textInput>` tests went, by the line it starts on, sorted into
the categories of the [README](../README.md#the-categories): a case in the tag spec,
[`textInput.md`](../textInput.md), or under a principle; a principle or a tag statement with no
case yet; the JavaScript core's internals; a duplicate of another test; or open, with why. A test
that checks several things is sorted by the part least covered, and the cases that check the rest
are named beside it. `src/test/principles/screening.test.ts` checks the record against the tests
and the spec files.

**Covers:**

- [`textinput.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/textinput.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

What every input shares, its binding, what is typed and entered, `valueChanged`, its label and
`disabled`, is stated by the principles (INTERACTION-1.1, INTERACTION-1.8, INHERITANCE-1.9,
INHERITANCE-1.4), and most of these tests are sorted as their cases. The decisions on a text's words
and list (#3583, #3585) went against what one test expects: its row says so.

Not covered: [`textlist.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/textlist.test.ts)
is `<textList>`'s, and
[`text.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/text.test.ts)
`<text>`'s.

## [`textinput.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/textinput.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 22 | textInput references | principle case | `INTERACTION-1.8: what is typed is the immediate value, only an entry changes the value and what it is bound to, and an extend shows the same edit`, `textInput.value: a text input starts from its prefill, or empty, and holds what is entered` | A text input and an extend of it, typed into and entered in turn, and cleared: what is typed is the immediate value of both, and becomes their value when entered, which the first case checks; a text input with no prefill is empty, and one cleared and entered is the empty text, which the second checks. |  |
| 518 | downstream from textInput | principle case | `INTERACTION-1.1: a text input and a boolean input bound by a child or by bindValueTo, and an extend of each` | A text input bound to a text by `bindValueTo`, and an extend of it: both show the text, and an entry changes it. |  |
| 573 | downstream from textInput prefill ignored | principle case | `INTERACTION-1.1: a bound text input's or boolean input's prefill isn't used` | A text input bound by `bindValueTo` shows the text, not its `prefill`. |  |
| 594 | downstream from textInput, values revert if not updatable | principle case | `INTERACTION-1.8: an entry the value refuses snaps back what is typed too`, `INTERACTION-2.2: a text of several pieces doesn't run backward` | A text input bound by `bindValueTo` to a text of several pieces: what is typed is its immediate value while its value stays, and entering it snaps both back, which the first case checks with a reference child; that such a text takes no change is the second's. The binding can never write, so it is a warning at the input (INTERACTION-1.1, #3178), which the test doesn't read. |  |
| 650 | downstream from textInput via child | principle case | `INTERACTION-1.1: a text input and a boolean input bound by a child or by bindValueTo, and an extend of each` | The test at line 518 with a reference child. |  |
| 705 | downstream from textInput prefill ignored, via child | principle case | `INTERACTION-1.1: a bound text input's or boolean input's prefill isn't used` | The test at line 573 with a reference child. |  |
| 726 | downstream from textInput via child, values revert if not updatable | principle case | `INTERACTION-1.8: an entry the value refuses snaps back what is typed too` | The test at line 594 with a reference child, as the case writes it. |  |
| 782 | downstream from textInput via child, bindValueTo ignored | principle case | `INTERACTION-1.1: a reference child comes before bindValueTo on a text input and a boolean input` | A text input with a reference child and `bindValueTo`: it shows and changes the child's text, and the other text stays. |  |
| 846 | textInput based on value of textInput | principle case | `INTERACTION-1.8: what is typed is the immediate value, only an entry changes the value and what it is bound to, and an extend shows the same edit` | A text input bound to another by `bindValueTo`: what is typed in either reaches the other only when it is entered. |  |
| 957 | textInput based on immediateValue of textInput | principle case | `INTERACTION-1.8: what reads immediateValue follows each keystroke`, `INTERACTION-1.8: a write to an input's immediateValue from another input enters it` | A text input bound to another's `immediateValue` follows each keystroke in it, which the first case checks; what is typed and entered in the bound input enters the other input, its value too, as decided on #3618, which the second checks. |  |
| 1068 | chain update off textInput | principle case | `ACTIONS-1.1: triggerWith naming a text input fires each time a value is entered, not as it is typed`, `ACTIONS-1.1: an action triggered by an entry in a text input reads the value entered` | An `<updateValue>` with `triggerWith` naming a text input acts each time a value is entered in it, not as it is typed, as decided on #3619, which the first case checks; the action reads the value just entered (its `newValue` is `$h$ti`), which the second checks. The cells core acts on an edit not entered, and more than once for an entry (#3014). |  |
| 1167 | text input in graph | open: needs a format feature | `a drag of an input in a graph`, `graph.children: a text input and a math input placed at an anchor in a graph take typing, and a reference outside the graph follows each` | A text input in a graph: its anchor, `positionFromAnchor` (set through a choice input), `draggable`, `disabled`, `fixed` and `fixLocation`, and a drag of it (`test_in_graph`). There is no step that drags an input. The case checks a text input's anchor written in a graph, and that it takes typing there; `positionFromAnchor` from an input, the other settings and the drag are unchecked. |  |
| 1178 | use textInput as basic math input | principle case | `VALUES-2.8: a number reads text as math does`, `VALUES-2.7: what a reader types in a text input has no notation of its own, so a math reads it as text notation, not LaTeX`, `VALUES-2.7: a text with isLatex is read as LaTeX in a math of format text`, `REFERENCES-1.3: a text input and a boolean input are their values` | A text input read by a `<math>` and a `<number>` (`4/2`, `xy`), directly and as a text with `isLatex` (`\frac{a}{b}`): what is typed is read in text notation, so LaTeX typed in it is a blank, which the first VALUES-2.7 case checks; LaTeX is read only with `isLatex`, which the second checks; and a number reads it as a math does. The test's `NaN` for a number of the empty input goes against VALUES-2.3, a blank (#3210). |  |
| 1292 | valueChanged | principle case | `INTERACTION-1.8: only the input the reader entered a value in is marked changed, not one written back to, nor an updateValue's target`, `INTERACTION-1.8: valueChanged and immediateValueChanged say whether the reader entered or typed`, `INTERACTION-1.8: what is typed is the immediate value, only an entry changes the value and what it is bound to, and an extend shows the same edit` | `valueChanged` and `immediateValueChanged` of four inputs, two bound to the others (one to the other's `immediateValue`), as each is typed into and entered, and after a new load, which the cases check. The decision on #3617 went against the test in two places: an entry in a bound input marks only that input, so the input it is bound to isn't marked (the test has `ti1` and `ti2` marked, and their immediate values, when `ti3` and `ti4` are entered). |  |
| 1660 | text input with label | principle, no case yet | `INHERITANCE-1.9`, `INHERITANCE-1.9: an input's label is its label child, or its name with labelIsName, and an extend shows its source's` | A text input's label from its `<label>` child, which the case checks for a label of text. A label with a math in it keeps it as math (INHERITANCE-1.9); its value is LaTeX on one core and text on the other, and no case checks it, since an input's label isn't part of what it shows. |  |
| 1678 | characters, words, and list items | tag spec case | `textInput.characters: the characters of what a text input holds, a space and an emoji among them`, `textInput.words: the words of what a text input holds, punctuation kept, and an empty input has none`, `textInput.list: the list items of what a text input holds, split at commas outside brackets, any closer closing any opener, never at spaces` | The characters, words and list items of what is entered, and their counts, and a `<textList>` of the list items. The decisions on #3583 and #3585 went against the test's expectations for the empty input: it has no words and no list items (the test has one of each). The test splits its list at every comma, which none of its texts has in brackets; a comma in brackets doesn't separate items, which the third case checks. The test reads the `<p>`s' text through private state. | internal |
| 1802 | accessibility diagnostics if no short description or label | open: another spec | `accessibility diagnostics` | A text input with neither a short description nor a label gets an accessibility diagnostic. The cases leave every accessibility diagnostic out, and no principle states them yet. |  |
| 1837 | with description | JavaScript internals |  | The order its children are drawn in (`childIndicesToRender`) and its active children: private state. | internal |
| 1867 | focused state variable | open: another spec | `focused` | `focused` follows the input's focus. No step focuses an input, and no principle states what focus does on every input yet. |  |
| 1917 | focused state variable still updates when readOnly | open: another spec | `focused` | The test at line 1867 under the `readOnly` flag, which no case sets. |  |
