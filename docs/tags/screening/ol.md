# Screening: the `<ol>`, `<ul>` and `<li>` tests

Where each of the JavaScript core's tests of `<ol>`, `<ul>` and `<li>` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case in the tag
specs, [`ol.md`](../ol.md), [`ul.md`](../ul.md) and [`li.md`](../li.md), or under a principle; a
principle or a tag statement with no case yet; the JavaScript core's internals; a duplicate of
another test; or open, with why. A test that checks several things is sorted by the part least
covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`lists.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/lists.test.ts)

The file tests the lists `<ol>` and `<ul>` draw, not the `<list>` value tag, whose tests are
screened with the LISTS principles. The last column is the tags each test carries: the id of each
statement or principle it checks, whatever it is sorted as, and `internal` for a test that reads
private state ([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen,
so a test's tags don't follow its category here.

Every test is tagged `internal`. A list's `marker` and `numbered`, and the state that decides
where an item's marker sits beside its first drawn child (`listItemInlineAlignment`,
`renderInlineForListItem`, `firstChildListItemAlignment`), aren't in the schema, but each is sent to
the renderer, so they aren't internal: the marker a list draws, and where it sits, on the first line of
text or at the top of a block, are read by the cases through `renders` (`marker`, `markerAt`). Only `childrenToRenderInlineForListItem`, which isn't sent, is internal. Where a test also
reads something public (a diagnostic, a component's `hidden`), it is sorted by that. `npm run
trace:internal` runs the
whole suite under vitest, so it wasn't run for this record: each test was sorted by reading its
code against `doenet-schema.json`.

## [`lists.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/lists.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 11 | marker reaches the renderer on both kinds of list | tag spec case | `ol.marker: marker sets the style of the numbers`, `ul.marker: marker sets the bullet` | It reads an `<ol>`'s `marker` (`a`) and `numbered` (true) and a `<ul>`'s (`square`, false), which the schema doesn't list but which are sent to the renderer, which draws the markers from them: letters for `marker="a"` and a square for `marker="square"`, an item numbered or bulleted, as the cases check through each item's `marker`. | internal |
| 48 | ul enforces its marker values, ol does not | tag spec case | `ul.marker: a marker is read without case, and one a bulleted list doesn't take is an error, and the list keeps its bullet`, `ol.marker: a decorated marker is read by its first character, and level sets the style, around again after five` | A `<ul>`'s `marker="SQUARE"` is read as `square`, and `marker="lower-greek"`, a keyword it doesn't take, is a diagnostic naming the value, the list keeping its default bullet, as the first case checks (ATTRIBUTES-1.1); the test checks an info where ATTRIBUTES-1.1 states an error at the attribute, the JavaScript core's expected failure (#3072). An `<ol>`'s `marker="a)"` is kept as written, and its items are drawn `a.`, `b.`, the second case's. | internal |
| 89 | li publishes its first visible child for list-item alignment | tag spec case | `li.number-place: the number is at the top of a choice input's choices, in an answer, a div, a quotation or a panel, and on the line of an inline one` | A choice input in an `<answer>` at the start of an item has the item's number at the top of its choices. That what leads the item is drawn with no margin above it (`renderInlineForListItem`) isn't checked. | internal |
| 139 | reaches a choiceInput through wrappers and a <sideBySide> panel | tag spec case | `li.number-place: the number is at the top of a choice input's choices, in an answer, a div, a quotation or a panel, and on the line of an inline one`, `li.number-place: a part drawn as an item has its number so, passing over what is hidden` | The same through a `<div>`, a `<blockQuote>` and a `<sideBySide>` panel, and in a `<task>` through a `<div>`, where the case has a graph in a `<part>`. That what leads the item is drawn with no margin above it (`renderInlineForListItem`) isn't checked. | internal |
| 221 | li publishes a directly-nested choiceInput (no <answer> wrapper) for list-item alignment | tag spec case | `li.number-place: the number is at the top of a choice input's choices, in an answer, a div, a quotation or a panel, and on the line of an inline one` | A choice input written directly in an item has the item's number at the top of its choices. That what leads the item is drawn with no margin above it (`renderInlineForListItem`) isn't checked. | internal |
| 249 | does not delegate list-item alignment to a leading blank string | JavaScript internals | | A blank line before an `<answer>` in a list item doesn't lead it; the answer does. Read through `childrenToRenderInlineForListItem`. | internal |
| 286 | does not delegate list-item alignment past a leading non-blank string | tag spec case | `li.number-place: the number is on the first line of a text, a paragraph or an input` | An item that starts with text has its number on the text's line, whatever block follows: the case has a graph after it, the test an answer. | internal |
| 377 | li reports where its number goes for a lead that is %s | tag spec case | `li.number-place: the number is on the first line of a text, a paragraph or an input`, `li.number-place: the number is at the top of a graph, an image, a tabular, a spreadsheet or a figure` | Where an item's number is for each kind of thing it starts with: the same, but for a graph in a `<div>`, which `li.number-place`'s case of a hidden start has. | internal |
| 406 | a figure leading a list item forwards the signal to its content, not its caption | tag spec case | `li.number-place: the number is at the top of a graph, an image, a tabular, a spreadsheet or a figure` | A figure's number is at the top of its graph, with its caption written first or last. That what leads the item is drawn with no margin above it (`renderInlineForListItem`) isn't checked. | internal |
| 444 | does not delegate list-item alignment when the list item renders nothing | JavaScript internals | | An empty list item has no lead, read through `childrenToRenderInlineForListItem`. | internal |
| 467 | answer does not forward list-item alignment for an inline choiceInput | tag spec case | `li.number-place: the number is at the top of a choice input's choices, in an answer, a div, a quotation or a panel, and on the line of an inline one` | An inline choice input has the item's number on its line. | internal |
| 500 | does not delegate list-item alignment to an answer/choiceInput that isn't the first child | tag spec case | `li.number-place: what is hidden at the start of an item is passed over, and the number moves as it is hidden and shown` | A paragraph before a block has the item's number on its line: the case has a graph after it, the test an answer. | internal |
| 750 | hidden-child lead selection: $rule | tag spec case | `li.number-place: what is hidden at the start of an item is passed over, and the number moves as it is hidden and shown`, `li.number-place: a part drawn as an item has its number so, passing over what is hidden` | What is hidden at the start of an item, a part, a `<div>` or a `<sideBySide>` is passed over, and what is hidden after its start changes nothing. A hidden choice input in an `<answer>` is passed over too. That what leads the item is drawn with no margin above it (`renderInlineForListItem`) isn't checked. | internal |
| 762 | moves the lead when a first child's hide toggles | tag spec case | `li.number-place: what is hidden at the start of an item is passed over, and the number moves as it is hidden and shown` | The number moves as the first paragraph is hidden and shown. That what leads the item is drawn with no margin above it (`renderInlineForListItem`) isn't checked. | internal |
| 833 | skips the replacements of a leading composite that hides itself | tag spec case | `li.number-place: what is hidden at the start of an item is passed over, and the number moves as it is hidden and shown` | What a hidden `<repeat>` or `<conditionalContent>` makes is passed over, and what a shown one makes isn't. That what leads the item is drawn with no margin above it (`renderInlineForListItem`) isn't checked. | internal |
| 918 | keeps the lead of a list item whose container is hidden | principle case | `INHERITANCE-1.12: what is in a hidden list is hidden, and still computed` | A paragraph in an item of a hidden list is hidden, as the case checks. Which child would lead the item, with nothing drawn, is no reader's. | internal |
| 958 | loads a list item whose child's hide references another child's hidden | principle case | `ATTRIBUTES-1.2: a hide that is one reference to a sibling's hidden follows it, in a list item` | A paragraph in a list item whose `hide` is `$b.hidden`, a hidden sibling's, loads and is hidden, as the case checks. That the item's lead skips both hidden paragraphs is read through `childrenToRenderInlineForListItem`, which isn't sent to the renderer: internal. | internal |
| 997 | forwards a wrapper's lead past a label and past a child of a kind that draws nothing | tag spec case | `li.number-place: what draws nothing at the start of a div is passed over`, `li.number-place: a label at the start of a div that labels nothing is drawn there, and the number is on its line` | What draws nothing at the start of a `<div>` is passed over. A `<label>` written there is drawn, with a warning (`label.alone`), so `li.number-place` puts the number on its line, where the test has it at the top of the graph after it. That what leads the item is drawn with no margin above it (`renderInlineForListItem`) isn't checked. | internal |
