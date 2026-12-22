# Screening: the accessibility diagnostics tests

Where each of the JavaScript core's accessibility diagnostics tests went, by the line it starts on,
sorted into the categories of the [README](../README.md#the-categories): a case in the tag spec,
[`shortDescription.md`](../shortDescription.md), or under a principle; a principle or a tag
statement with no case yet; the JavaScript core's internals; a duplicate of another test; or open,
with why. A test that checks several things is sorted by the part least covered, and the cases that
check the rest are named beside it. `src/test/principles/screening.test.ts` checks the record
against the tests and the spec files.

**Covers:**

- [`accessibility.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/accessibility.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

Every test here is about the `doenet-a…` diagnostics a component gets when it has no accessible
name (no short description, no label, not `decorative`), which a case leaves out on both cores:
they wait on the format feature, and on a decision of what they are decided from (#3250). What a
short description names, and that an empty or blank one names nothing, are `shortDescription.md`'s
cases; what a `<label>` and its `for` do is the `<label>` spec's.

## [`accessibility.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/accessibility.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 10 | emits level 1 accessibility diagnostics for missing or blank short description in graph, image, video | open: needs a format feature | `accessibility diagnostics`, `shortDescription.empty: an empty or blank short description names nothing, and replaces one written before it`, `shortDescription.names: an image and a video are named by their short descriptions` | A graph, an image and a video with no short description, an empty one or a blank one each get a level-1 accessibility diagnostic, and one with a short description gets none; the document has no other diagnostic. That an empty or blank one names nothing, and a written one names its component, are cases. | |
| 64 | emits level 1 accessibility diagnostics for missing or blank short description and label in input | open: needs a format feature | `accessibility diagnostics`, `shortDescription.empty: an empty or blank short description names nothing, and replaces one written before it`, `shortDescription.names: an input is named by its short description` | A math input with no short description and no label, an empty or blank one of either, a label holding a blank `<m>`, or `labelIsName` with no name gets a level-1 diagnostic; a short description, a label or `labelIsName` with a name satisfies it. The labels are the `<label>` spec's. | |
| 109 | emits level 2 accessibility diagnostics if short description contains math | open: needs a format feature | `accessibility diagnostics` | A `<math>`, an `<m>` or a reference to an `<interval>` in a graph's short description gets a level-2 diagnostic naming the tag; plain text, a `<text>` holding a math and a `<number>` get none. What a short description holding math reads as is pending (#3250, #4218). | |
| 151 | follows references when determining accessibility diagnostics | open: needs a format feature | `accessibility diagnostics` | A text input labelled by a reference to its own empty value gets a level-1 diagnostic; one whose value is prefilled doesn't: the diagnostic reads the label's value. | |
| 176 | external labels with `for` attribute satisfy input accessibility requirements | open: needs a format feature | `accessibility diagnostics`, `<label>` | A `<label for>` names a text input, a choice input, a matrix input and an answer; each unlabelled twin gets a level-1 diagnostic, the answer's as an answer creating an input. What `for` labels is the `<label>` spec's. | |
| 247 | graphical for-labels do not satisfy input accessibility requirements | open: needs a format feature | `accessibility diagnostics`, `<label>` | A `<label for>` that is a point's label in a graph doesn't name the text input it points to, which keeps its diagnostic. | |
| 271 | answer for-labels do not satisfy accessibility for explicitly authored inputs | open: needs a format feature | `accessibility diagnostics`, `<label>` | A `<label for>` naming an answer that holds two written text inputs gives a warning to reference an input directly, and each input keeps its diagnostic. The warning is the `<label>` spec's. | |
| 300 | narrows accessibility diagnostic range to the opening tag | open: needs a format feature | `accessibility diagnostics` | A graph's diagnostic is placed at its opening tag's name, `<graph`, not the whole tag, on one line. | |
| 330 | rejects accessibility diagnostics without a level | JavaScript internals | | Adding an accessibility diagnostic with no level throws: the core's diagnostic machinery, not a document. | internal |
