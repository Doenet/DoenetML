# Screening: the `<text>` tests

Where each of the JavaScript core's `<text>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in the tag spec,
[`text.md`](../text.md), or under a principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that
checks several things is sorted by the part least covered, and the cases that check the rest are
named beside it. `src/test/principles/screening.test.ts` checks the record against the tests and
the spec files.

**Covers:**

- [`text.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/text.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The decisions on how a number or a math beside other content in a text is written (as shown,
#3582), on an empty text's words and list items and a word's punctuation (#3583), and on how a
text's `list` is split (commas outside matching brackets, never spaces, #3585) move no row: no test
here checks an edge they decide. The tests of words and list items (856, 884) use texts the
decisions read as the tests do.

Not covered:
[`textPiecesAreMaths.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/textPiecesAreMaths.test.ts)
tests how other tags (`<sort>`, `<tally>`, `<math>`, …) read pieces of text, which is theirs;
[`textinput.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/textinput.test.ts)
is `<textInput>`'s and
[`textlist.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/textlist.test.ts)
`<textList>`'s.

## [`text.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/text.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 30 | spaces preserved between tags | open: another spec | `<p>`, `text.content: texts and references written in a text are joined as written` | Texts side by side in a `<p>`, with the space written between them, and a text holding a text and a reference to one: the `<p>`'s `text` property is the `<p>`'s, and the text is the case named. The test reads the reference by an automatic name, `$_text2`; the case names the text. | internal |
| 49 | components adapt to text | tag spec case | `text.values: a boolean, a number and a math in a text are written as their text` | A boolean, a number and a math written as a text's whole content: `true`, `3` and `5 - 2`. | internal |
| 74 | text adapts to components | open: another spec | `<math>`, `<number>`, `VALUES-2.8: a number reads a text, written in it or a reference, as math does`, `VALUES-2.7: a text with isLatex is read as LaTeX in a math of format text`, `text.properties: math and number read the text as a math, as LaTeX with isLatex` | A `<number>` and a `<math>` made from texts: a text read as a math (VALUES-2.8), and as LaTeX with `isLatex` (VALUES-2.7), which the cases named check, and LaTeX without it, which is no math. Two texts side by side in a number or a math (`<text>5</text><text>4</text>`, `5<text>4</text>`) are read as a product, `20`, on both cores: how a math or a number reads pieces of text is theirs. What `convertBoolean` does to a text in a number is stated nowhere (the JavaScript core gives `NaN`, the cells core `2`). | internal |
| 144 | text from paragraph components | open: another spec | `<p>`, `text.markup: markup in a text is its text` | Quotes, emphasis, code and tag markup in a text, which the case named checks, and the same markup in a `<p>`, with the `<p>`'s `text` read by an extend: the `<p>`'s. | internal |
| 179 | text from single character components | open: another spec | `<p>`, `text.markup: a character tag in a text is its character` | Character tags (quotes, dashes, a space that doesn't break, an ellipsis) in a text, which the case named checks, and the same in a `<p>`, with the `<p>`'s `text` read by an extend: the `<p>`'s. | internal |
| 225 | text does not force composite replacement, even in boolean | principle case | `VALUES-2.4: a text of a reference that names nothing now is a blank, which doesn't equal the empty text` | A text of a reference past the end of a list is a blank, which doesn't equal the empty text: `false`. The case takes the index from an input, where the test's is a `<number>`, and checks the info at the reference too (DIAGNOSTICS-2.2). | internal |
| 254 | text in graph | tag spec case | `graph.anchor: a text, a math, a number and an m are drawn at their anchors, the origin and centered unless written`, `graph.anchor: an anchor, a position and the settings that hold a text, from inputs, and an anchor and draggable changed by inputs bound to them`, `graph.anchor: a text held by fixLocation or fixed follows the input its anchor is written from, and refuses one bound to it`, `graph.anchor: draggable="false", fixed and fixLocation hold what is placed at an anchor`, `graph.anchor: a position is read in any case`, `text.graph: a text in a graph and its anchor`, `text.graph: draggable, fixLocation and fixed changed by inputs bound to them hold a text, and a fixed text's position follows what it is written from`, INHERITANCE-1.4 | A text in a graph, moved by a drag, with its anchor, `positionFromAnchor`, `draggable`, `fixed` and `fixLocation` (`test_in_graph`). The settings come from inputs or are changed by inputs bound to them, as in the cases of a text, the last case named among them: a second text's defaults (`center`, not fixed), its `draggable`, `fixLocation` and `fixed` set by inputs bound to them and refusing a drag and a bound anchor or position, and `fixed` set back; the test sets every position, which the case of any case samples. The test also binds inputs to `$item2.disabled` and has it refused once the text is fixed: a text has no `disabled` (INHERITANCE-1.4: an attribute only of what a reader works with), so the spec reverses that part on purpose. |  |
| 265 | text in graph, handle bad anchor coordinates | tag spec case | `math.anchor: an anchor whose value isn't a point is an info, and the last point is kept` | An anchor from a math input whose value isn't a point, then is, then isn't again: an info at the anchor, and the text keeps its last point (math.anchor, #3488), which the case named checks for a text, a math, a label and an image. The test expects the JavaScript core's anchor that takes the value that isn't a point, with no info. | internal |
| 345 | color text via style | principle case | `INHERITANCE-1.5: a text reports the text color of its style, one defined in setup, and of a styleNumber that changes` | A text's `textColor`, `backgroundColor` and `textStyleDescription` with no style, a fixed style and one following an input. The test also places references to the texts in a graph, which it doesn't check. | internal |
| 502 | text copied by plain macro, but not value, reflects style and anchor position | principle case | `INHERITANCE-1.13: in a graph, a text, a math or a number is drawn in the style written on it or around it, else the page's text color`, `INHERITANCE-1.13: a reference to a text is drawn in the style its source writes, else in the style where it sits`, `graph.anchor: an extend that writes no anchor shares its source's, and a drag of either moves both`, `INHERITANCE-2.4`, `PROPERTIES-1.1` | Texts in a graph with styles and anchors, an extend of each in another graph sharing both (INHERITANCE-2.4), and an extend of each one's `value` taking neither (PROPERTIES-1.1), dragged. | internal |
| 827 | numCharacters and characters | tag spec case | `text.characters: the characters of a text, a space and an emoji among them` | `numCharacters` and `characters` of a text with a space, shown and by entry. | internal |
| 856 | numWords and words | tag spec case | `text.words: the words of a text` | `numWords` and `words` of a text of three words, shown and by entry. | internal |
| 884 | numListItems and list | tag spec case | `text.list: the list items of a text` | `numListItems` and `list` of a text with a comma, shown, by entry, and read by a list of texts (the test's `<textList>`, which the parser makes a `<list type="text">`). | internal |
| 920 | a `$` written as a reference is a `$` in the value | open: another spec | `<textInput>`, `<math>`, `<mathInput>`, `text.content: a $ written as &dollar; or &#36; is a $ in the value` | A `$` written as `&dollar;` or `&#36;` in texts, an extend of one and a `<p>`, which the case named checks for the texts, and in text inputs' and a math input's `prefill` and a `<math>`: those tags'. The test also writes a zero-width space after a `$` and has it removed, which it calls incidental and no spec states. | internal |
| 973 | a `$` written as a reference in an attribute read as text at load | open: another spec | `<codeEditor>` | A `$` written as `&#36;` or `&dollar;` in a `<codeEditor>`'s `staticName` and a `<p>`'s `permid`, read as text, with no error. The attribute's value is private (the test reads the core's attribute). | internal |
| 1013 | a `$` written out that starts no reference, in an attribute read as text at load | open: another spec | `<codeEditor>` | A `$` written out that starts no reference in a `<codeEditor>`'s `staticName`, read as text with no error, and a reference there, an error. The attribute's value is private (the test reads the core's attribute). | internal |
