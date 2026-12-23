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
the renderer, so they aren't internal: the marker a list draws is read by the cases through
`renders`; where it sits, on the first line of text or at the top of a graph, `renders` doesn't
read, and no statement says, so those tests are open, needing a format feature (`a renders
field`). Only `childrenToRenderInlineForListItem`, which isn't sent, is internal. Where a test also
reads something public (a diagnostic, a component's `hidden`), it is sorted by that. `npm run
trace:internal` runs the
whole suite under vitest, so it wasn't run for this record: each test was sorted by reading its
code against `doenet-schema.json`.

## [`lists.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/lists.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 11 | marker reaches the renderer on both kinds of list | tag spec case | `ol.marker: marker sets the style of the numbers`, `ul.marker: marker sets the bullet` | It reads an `<ol>`'s `marker` (`a`) and `numbered` (true) and a `<ul>`'s (`square`, false), which the schema doesn't list but which are sent to the renderer, which draws the markers from them: letters for `marker="a"` and a square for `marker="square"`, an item numbered or bulleted, as the cases check through each item's `marker`. | internal |
| 48 | ul enforces its marker values, ol does not | tag spec case | `ul.marker: a marker is read without case, and one a bulleted list doesn't take is an error, and the list keeps its bullet`, `ol.marker: a decorated marker is read by its first character, and level sets the style, around again after five` | A `<ul>`'s `marker="SQUARE"` is read as `square`, and `marker="lower-greek"`, a keyword it doesn't take, is a diagnostic naming the value, the list keeping its default bullet, as the first case checks (ATTRIBUTES-1.1); the test checks an info where ATTRIBUTES-1.1 states an error at the attribute, the JavaScript core's expected failure (#3072). An `<ol>`'s `marker="a)"` is kept as written, and its items are drawn `a.`, `b.`, the second case's. | internal |
| 89 | li publishes its first visible child for list-item alignment | open: needs a format feature | `a renders field` | An `<answer>` leading a list item is the child the item lines its number up with, and its `<choiceInput>` learns it leads (`listItemInlineAlignment`, `renderInlineForListItem`, sent to the renderer); the lead itself is read through `childrenToRenderInlineForListItem`, internal. Where the number sits beside its lead no statement says, and `renders` doesn't read it. | internal |
| 139 | reaches a choiceInput through wrappers and a <sideBySide> panel | open: needs a format feature | `a renders field` | A `<choiceInput>` learns it leads a list item through a `<div>`, a `<blockQuote>` and a `<sideBySide>` panel, and leads a `<task>` of a problem through a `<div>`, read through `renderInlineForListItem`, which is sent to the renderer. As at line 89. | internal |
| 221 | li publishes a directly-nested choiceInput (no <answer> wrapper) for list-item alignment | open: needs a format feature | `a renders field` | A `<choiceInput>` written directly in a list item learns it leads it, read through `renderInlineForListItem`, sent to the renderer. As at line 89. | internal |
| 249 | does not delegate list-item alignment to a leading blank string | JavaScript internals | | A blank line before an `<answer>` in a list item doesn't lead it; the answer does. Read through `childrenToRenderInlineForListItem`. | internal |
| 286 | does not delegate list-item alignment past a leading non-blank string | open: needs a format feature | `a renders field` | Text before an `<answer>` in a list item leads it, so the answer and its input don't (`listItemInlineAlignment` `none`, `renderInlineForListItem` false, sent to the renderer). As at line 89. | internal |
| 377 | li reports where its number goes for a lead that is %s | open: needs a format feature | `a renders field` | Where an item's number goes for each kind of first child (text, a paragraph, a matrix input, a graph, an image, a tabular, a spreadsheet, a figure, a graph in a `<div>`), read through `firstChildListItemAlignment`, which the renderer places the number by. As at line 89. | internal |
| 406 | a figure leading a list item forwards the signal to its content, not its caption | open: needs a format feature | `a renders field` | A `<figure>` leading a list item passes the lead to its graph, past a `<caption>` written first (`renderInlineForListItem` of each, sent to the renderer). As at line 89. | internal |
| 444 | does not delegate list-item alignment when the list item renders nothing | JavaScript internals | | An empty list item has no lead, read through `childrenToRenderInlineForListItem`. | internal |
| 467 | answer does not forward list-item alignment for an inline choiceInput | open: needs a format feature | `a renders field` | An `<answer>` doesn't pass the lead to an inline `<choiceInput>` (`listItemInlineAlignment` `none`, `renderInlineForListItem` false, sent to the renderer). As at line 89. | internal |
| 500 | does not delegate list-item alignment to an answer/choiceInput that isn't the first child | open: needs a format feature | `a renders field` | A paragraph before an `<answer>` in a list item leads it, so the answer doesn't (`listItemInlineAlignment`, `renderInlineForListItem`, sent to the renderer). As at line 89. | internal |
| 750 | hidden-child lead selection: $rule | open: needs a format feature | `a renders field` | A first child hidden by its own `hide` doesn't lead a list item, a part, a `<div>`, a `<sideBySide>` or an `<answer>`, and hiding a child that isn't first changes nothing, each shown as a control: read through `renderInlineForListItem`, `listItemInlineAlignment` and `firstChildListItemAlignment`, sent to the renderer. As at line 89. | internal |
| 762 | moves the lead when a first child's hide toggles | open: needs a format feature | `a renders field` | As a boolean input hides and shows a list item's first paragraph, the lead moves to the `<answer>` behind it and back, read through `renderInlineForListItem`, sent to the renderer. As at line 89. | internal |
| 833 | skips the replacements of a leading composite that hides itself | open: needs a format feature | `a renders field` | What a hidden `<repeat>` or `<conditionalContent>` written first in a list item makes doesn't lead it; what a shown `<repeat>` makes does: read through `renderInlineForListItem`, sent to the renderer. As at line 89. | internal |
| 918 | keeps the lead of a list item whose container is hidden | open: needs a format feature | `a renders field`, `INHERITANCE-1.12: what is in a hidden list is hidden, and still computed` | A paragraph in an item of a hidden `<ol>` is hidden, read through its `hidden`, as the case checks (INHERITANCE-1.12; the cells core's expected failure, #2982). That the paragraph still leads the item is read through `renderInlineForListItem`, sent to the renderer, which `renders` doesn't read and no statement covers, as at line 89. | internal |
| 958 | loads a list item whose child's hide references another child's hidden | principle case | `ATTRIBUTES-1.2: a hide that is one reference to a sibling's hidden follows it, in a list item` | A paragraph in a list item whose `hide` is `$b.hidden`, a hidden sibling's, loads and is hidden, as the case checks (the cells core's expected failure, #2982). That the item's lead skips both hidden paragraphs is read through `childrenToRenderInlineForListItem`, which isn't sent to the renderer: internal. | internal |
| 997 | forwards a wrapper's lead past a label and past a child of a kind that draws nothing | open: needs a format feature | `a renders field` | A `<div>` in a list item passes its lead to the graph behind a `<label>` or an `<animateFromSequence>` (`listItemInlineAlignment`, `renderInlineForListItem`, sent to the renderer). As at line 89. A `<label>` written in a `<div>` labels nothing (`label.alone`, decided on #3250: drawn, with a warning); the test reads nothing about it. | internal |
