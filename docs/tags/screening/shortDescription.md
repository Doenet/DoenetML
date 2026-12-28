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
name (no short description, no label, not `decorative`), or when its short description holds math.
A case checks them with `accessibility`: the cases are DIAGNOSTICS-1.3's and `shortDescription.math`'s.
What a short description names, and that an empty or blank one names nothing, are
`shortDescription.md`'s cases; what a `<label>` and its `for` do is the `<label>` spec's.

## [`accessibility.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/accessibility.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 10 | emits level 1 accessibility diagnostics for missing or blank short description in graph, image, video | principle case | `DIAGNOSTICS-1.3: a graph, an image and a video with no short description, or an empty or blank one, are each reported at the opening tag` | A graph, an image and a video with no short description, an empty one or a blank one each get a level-1 accessibility diagnostic at the opening tag, and one with a short description gets none; the document has no other diagnostic. The test's images and videos have no source; the case's `i5` and `v5` are such an image and video, with no warning on either core. | |
| 64 | emits level 1 accessibility diagnostics for missing or blank short description and label in input | principle case | `DIAGNOSTICS-1.3: an input with no short description and no label is reported; a short description, a label or labelIsName with a name names it`, `DIAGNOSTICS-1.3: a short description or a label with no text in it is none` | A math input with no short description and no label, an empty or blank one of either, a label holding a blank `<m>`, or `labelIsName` with no name gets a level-1 diagnostic; a short description, a label (one holding `<m>x</m>` too) or `labelIsName` with a name names it. | |
| 109 | emits level 2 accessibility diagnostics if short description contains math | tag spec case | `shortDescription.math: a math, an m, a reference to an interval or a math input get the advisory; a text and a number don't` | A `<math>`, an `<m>` or a reference to an `<interval>` in a graph's short description gets a level-2 advisory at `<shortDescription`; plain text, a `<text>` holding a math and a `<number>` get none. The message names the tag; its words aren't the rule (Tier 3). | |
| 151 | follows references when determining accessibility diagnostics | principle case | `DIAGNOSTICS-1.3: a label that is a reference whose value is blank at load is none`, `DIAGNOSTICS-1.3: a label that is a reference whose value isn't blank at load names the input` | A text input labelled by a reference to its own empty value gets a level-1 diagnostic; one whose value is prefilled doesn't, as DIAGNOSTICS-1.3 says of a label blank at load. The test loads both in one document; the cases load each alone, since a diagnostic marks only `<textInput`, which can't tell the two apart. | |
| 176 | external labels with `for` attribute satisfy input accessibility requirements | principle case | `DIAGNOSTICS-1.3: a label for an input names it; one placed in a graph doesn't, with a warning`, `DIAGNOSTICS-1.3: a label for an answer names the input it makes` | A `<label for>` names a text input, a choice input, a matrix input and an answer; each unlabelled twin gets a level-1 diagnostic, the answer's at `<answer`. | |
| 247 | graphical for-labels do not satisfy input accessibility requirements | principle case | `DIAGNOSTICS-1.3: a label for an input names it; one placed in a graph doesn't, with a warning` | A `<label for>` that is a point's label in a graph doesn't name the text input it points to, which keeps its diagnostic. | |
| 271 | answer for-labels do not satisfy accessibility for explicitly authored inputs | principle case | `DIAGNOSTICS-1.3: a label for an answer holding two written inputs names neither, with a warning` | A `<label for>` naming an answer that holds two written text inputs gives a warning at the label to name an input directly, and each input keeps its diagnostic. | |
| 300 | narrows accessibility diagnostic range to the opening tag | principle case | `DIAGNOSTICS-1.3: a graph written over several lines is reported at its opening tag's name alone` | A graph's diagnostic is placed at its opening tag's name, `<graph`, not the whole tag, which spans several lines. | |
| 330 | rejects accessibility diagnostics without a level | JavaScript internals | | Adding an accessibility diagnostic with no level throws: the core's diagnostic machinery, not a document. | internal |
