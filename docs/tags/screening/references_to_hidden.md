# Screening: the tests of references to hidden components

Where each of the JavaScript core's tests in `references_to_hidden.test.ts` went, by the line it
starts on, sorted into the categories of the [README](../README.md#the-categories): a case under a
principle or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's
internals; a duplicate of another test; or open, with why. A test that checks several things is
sorted by the part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`references_to_hidden.test.ts`](../../../packages/doenetml-worker-javascript/src/test/copying/references_to_hidden.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

These tests are about INHERITANCE-2.4: a component's own `hide` carries to every reference to it,
of every kind; hiding from a container or a `<setup>` doesn't; a reference that writes `hide`
decides; and a part, a property, or a bare reference to an input or an answer is shown. The tests
read a paragraph's `text`; the cases read what the document shows. A list is written with `<list>`
in the cases, not the typed list tags the tests use (`<numberList>`, `<pointList>`), which are being
phased out.

## [`references_to_hidden.test.ts`](../../../packages/doenetml-worker-javascript/src/test/copying/references_to_hidden.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 35 | a reference to a component with its own hide is hidden, whatever its kind | principle case | `INHERITANCE-2.4: a reference to a hidden component is hidden, whatever its kind: a value, a group, a selection, a repeat, a conditional, a sequence, and tags made from them`, `INHERITANCE-2.4: a reference to a hidden list, list operator or collect is hidden, and so is a tag made from one` | Every kind the test hides, a math, a text, a group, a select, a repeat, a conditional, a selection, a sequence, lists, a cumulative sum, a sort, a shuffle, an intersection, a substitute, a sampler and a collect, is hidden through a bare reference, and so is a group, a list or a sort made from one, and a text made from the select. The cases split them in two, values and composites, then lists and operators; the intersection's lines are named in a `<setup>`. The cells core refuses `hide` on several of these (#2982) and some of the references (#3015), and shows a hidden select's pick (#3897). | INHERITANCE-2.4 |
| 91 | hiding from an ancestor does not carry, and a reference's own hide wins | principle case | `INHERITANCE-2.4: hiding from a container or a setup does not carry to a reference, and hide written on the reference decides, for a group, a list and a select`, `INHERITANCE-2.4: an extend of a text in a hidden section is shown` | References to a math, a group, a list and a select in a hidden paragraph, and to a group in a `<setup>`, are shown; an extend or a copy writing `hide="false"` of a hidden group, list or select is shown; a group holding a hidden group shows only the rest, and a group holding a reference to a hidden group, or made from it, shows nothing. The first case is the test's document. | INHERITANCE-2.4 |
| 129 | a reference to part or a property of a hidden component is shown | principle case | `INHERITANCE-2.4: a reference to a part, an entry or a property of a hidden group, select, repeat, list or sort is shown`, `INHERITANCE-2.4: a property of a hidden component is shown` | A name in a hidden select's pick, an iteration and a value in a hidden repeat, an entry of a hidden list and of a hidden sort, a point in a hidden group, its `x`, and a hidden list's `numItems` are each shown: the test's document. | PROPERTIES-1.1, INHERITANCE-2.4 |
| 163 | a reference to a named reference is hidden as that reference is | principle case | `INHERITANCE-2.4: a reference to a named reference is hidden as that reference is, and follows its source as its hide changes` | A group and texts made from a select whose `hide` follows an input, an extend of such a text, a text made from a shown select and written `hide`, one written `hide="false"`, a name added inside an extend of a hidden group, and a name in a hidden group: each reference is hidden as the reference it names is, and follows the input. The case is the test's document. | INHERITANCE-2.4 |
| 210 | a bare reference to a hidden input or answer is shown, and an extend of the input is hidden | principle case | `INHERITANCE-2.4: a bare reference to a hidden input is its value, shown; an extend of it is hidden`, `INHERITANCE-2.4: a bare reference to a hidden answer is its submitted response, shown` | A bare reference to a hidden math input shows its value, and an extend of the input is hidden with it, which the first case checks; a bare reference to a hidden answer is a blank until a submission and then the response, the second's. The test reads that the extend is `hidden`; the case reads that it isn't drawn. | REFERENCES-1.3, PROPERTIES-1.1, INHERITANCE-2.4 |
| 245 | a reference follows its source's hide as it changes | principle case | `INHERITANCE-2.4: a reference to a group or a list is hidden and shown with it as its hide changes`, `INHERITANCE-2.4: a reference to a select is hidden and shown with it as its hide changes` | References to a group, a select and a list whose `hide` follows an input are hidden, shown and hidden again with them: the group and the list are the first case's, the select the second's. | INHERITANCE-2.4 |
| 283 | inside a repeat's template, in a choice's text, and leading a list item | principle case | `INHERITANCE-2.4: in a repeat's template, a reference to a hidden group is hidden, and so is a reference to the iteration holding it`, `INHERITANCE-2.4: a reference to a hidden text is left out of a choice's text and of a list item, and comes back as the text is shown` | In a repeat's template, references to a hidden group of the iteration and to one outside are hidden, and so are a reference to that group from outside and to the iteration; a reference to a hidden text is left out of a choice's `text` and of a list item, and is there once the text is shown; the repeat's and the iteration's references are checked again after the text's `hide` changes, as the test does. The test reads which children lead the list item, which isn't public; the case reads what the item shows. The cells core keeps the hidden reference in the choice's text (#4585) and refuses the reference to an iteration of several components (#4586). | internal |
