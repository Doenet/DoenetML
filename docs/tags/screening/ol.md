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

Every test is tagged `internal`, and most read only state the schema doesn't list: a list's
`marker` and `numbered`, and the state that decides where an item's marker sits beside its first
drawn child (`childrenToRenderInlineForListItem`, `listItemInlineAlignment`,
`renderInlineForListItem`, `firstChildListItemAlignment`). The marker a list draws is read by the
cases through `renders`; where it sits, on the first line of text or at the top of a graph, is the
renderer's, checked in `list.cy.js`, and no case reads it. Where a test also reads something public
(a diagnostic, a component's `hidden`), it is sorted by that. `npm run trace:internal` runs the
whole suite under vitest, so it wasn't run for this record: each test was sorted by reading its
code against `doenet-schema.json`.

## [`lists.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/lists.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 11 | marker reaches the renderer on both kinds of list | JavaScript internals | `ol.marker: marker sets the style of the numbers`, `ul.marker: marker sets the bullet` | It reads an `<ol>`'s and a `<ul>`'s `marker` and `numbered`, which the schema doesn't list. The markers they draw, letters for `marker="a"` and a square for `marker="square"`, are the cases'. | internal |
| 48 | ul enforces its marker values, ol does not | principle case | `ATTRIBUTES-1.1: a keyword the attribute doesn't take is an error, and the tag is made without it`, `ATTRIBUTES-1.1: a keyword is read without case` | A `<ul>`'s `marker="lower-greek"`, a keyword it doesn't take, is a diagnostic naming the value, and the list falls back to its default bullet; `marker="SQUARE"` is read as `square`. The test checks an info, where ATTRIBUTES-1.1 states an error at the attribute, a known violation the first case records (#3072). That an `<ol>`'s `marker="a)"` is kept as written is read through `marker`, which isn't public; `ol.marker` reads the style from the first character. | internal |
| 89 | li publishes its first visible child for list-item alignment | JavaScript internals | | An `<answer>` leading a list item is the child the item lines its number up with, and its `<choiceInput>` learns it leads: read through state the schema doesn't list. | internal |
| 139 | reaches a choiceInput through wrappers and a <sideBySide> panel | JavaScript internals | | A `<choiceInput>` learns it leads a list item through a `<div>`, a `<blockQuote>` and a `<sideBySide>` panel, and leads a `<task>` of a problem through a `<div>`: read through `renderInlineForListItem`, which the schema doesn't list. | internal |
| 221 | li publishes a directly-nested choiceInput (no <answer> wrapper) for list-item alignment | JavaScript internals | | A `<choiceInput>` written directly in a list item learns it leads it, read through `renderInlineForListItem`. | internal |
| 249 | does not delegate list-item alignment to a leading blank string | JavaScript internals | | A blank line before an `<answer>` in a list item doesn't lead it; the answer does. Read through `childrenToRenderInlineForListItem`. | internal |
| 286 | does not delegate list-item alignment past a leading non-blank string | JavaScript internals | | Text before an `<answer>` in a list item leads it, so the answer and its input don't. Read through state the schema doesn't list. | internal |
| 377 | li reports where its number goes for a lead that is %s | JavaScript internals | | Where an item's number goes for each kind of first child (text, a paragraph, a matrix input, a graph, an image, a tabular, a spreadsheet, a figure, a graph in a `<div>`), read through `firstChildListItemAlignment`, which the schema doesn't list. | internal |
| 406 | a figure leading a list item forwards the signal to its content, not its caption | JavaScript internals | | A `<figure>` leading a list item passes the lead to its graph, past a `<caption>` written first. Read through state the schema doesn't list. | internal |
| 444 | does not delegate list-item alignment when the list item renders nothing | JavaScript internals | | An empty list item has no lead, read through `childrenToRenderInlineForListItem`. | internal |
| 467 | answer does not forward list-item alignment for an inline choiceInput | JavaScript internals | | An `<answer>` doesn't pass the lead to an inline `<choiceInput>`. Read through state the schema doesn't list. | internal |
| 500 | does not delegate list-item alignment to an answer/choiceInput that isn't the first child | JavaScript internals | | A paragraph before an `<answer>` in a list item leads it, so the answer doesn't. Read through state the schema doesn't list. | internal |
| 750 | hidden-child lead selection: $rule | JavaScript internals | | A first child hidden by its own `hide` doesn't lead a list item, a part, a `<div>`, a `<sideBySide>` or an `<answer>`, and hiding a child that isn't first changes nothing, each shown as a control. Read through state the schema doesn't list. | internal |
| 762 | moves the lead when a first child's hide toggles | JavaScript internals | | As a boolean input hides and shows a list item's first paragraph, the lead moves to the `<answer>` behind it and back. The test checks the boolean through an action and reads only state the schema doesn't list. | internal |
| 833 | skips the replacements of a leading composite that hides itself | JavaScript internals | | What a hidden `<repeat>` or `<conditionalContent>` written first in a list item makes doesn't lead it; what a shown `<repeat>` makes does. Read through state the schema doesn't list. | internal |
| 918 | keeps the lead of a list item whose container is hidden | principle case | `INHERITANCE-1.12: a hidden container isn't drawn, nor what is in it, which is still computed` | A paragraph in an item of a hidden `<ol>` is hidden, read through its `hidden`, which the schema lists: what is in a hidden container isn't drawn, the case's. That the paragraph still leads the item is read through state the schema doesn't list. | internal |
| 958 | loads a list item whose child's hide references another child's hidden | principle case | `ATTRIBUTES-1.2: a hide that is one reference follows it` | A paragraph in a list item whose `hide` is `$b.hidden`, a hidden sibling's, loads and is hidden: a `hide` that is one reference reads what it references, the case's, which references a boolean input. That the item's lead skips both hidden paragraphs is read through state the schema doesn't list. | internal |
| 997 | forwards a wrapper's lead past a label and past a child of a kind that draws nothing | JavaScript internals | | A `<div>` in a list item passes its lead to the graph behind a `<label>` or an `<animateFromSequence>`. Read through state the schema doesn't list. A `<label>` written in a `<div>` labels nothing (`label.alone`, decided on #3250: drawn, with a warning); the test reads nothing about it. | internal |
