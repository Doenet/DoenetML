# Screening: the codeEditor tests

Where each of the JavaScript core's tests of `<codeEditor>` went, by the line it starts on, sorted
into the categories of the [README](../README.md#the-categories): a case in a tag spec or under a
principle; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`codeEditor.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/codeEditor.test.ts)

The last column is the tags each test carries: `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"), here the document's variants. The
suite is frozen, so a test's tags don't follow its category here.

The tests are screened against the [`<codeEditor>`](../codeEditor.md) spec. One test expects the
JavaScript core's marking of an input a change is written back to (#3631), which the case pins the
other way, after INTERACTION-1.8; one row is open, the variants of a code editor's content.

## [`codeEditor.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/codeEditor.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 13 | code editor with no arguments | tag spec case | `codeEditor.value: a code editor starts from its prefill, or empty, and holds what is entered` | A code editor starts empty; typing changes `immediateValue`, and only entering it changes `value`, twice over. The case types without entering and then enters. |  |
| 126 | bind value to | tag spec case | `codeEditor.bound: a code editor bound to a text input follows it, and what is entered goes back` | Bound to a text input: it shows the text input's `Hello!`, and an edit in either, not entered, stays in that input, while an entry goes to both. The case's documents and steps. |  |
| 229 | prefill from children, ignore indenting | tag spec case | `codeEditor.content: the content is the text it starts from, its shared indentation taken off`, `codeEditor.value: a code editor starts from its prefill, or empty, and holds what is entered` | Its content is its starting text, the DoenetML as written, indentation taken off, and the `<text>` and `<p>` in it aren't made, read from the core's components; then an edit and its entry. The cases check the starting text and an edit before and after its entry; that names written in the content name nothing is in the spec's Open items, since the cores differ on the diagnostic. |  |
| 291 | valueChanged | principle case | `INTERACTION-1.8: a code editor a change is written back to isn't marked changed`, `codeEditor.value: a code editor starts from its prefill, or empty, and holds what is entered`, `codeEditor.bound: a code editor bound to a text input follows it, and what is entered goes back` | `valueChanged` and `immediateValueChanged` of four code editors, two bound to the others' value and immediate value, through typing, entries and a reload. The test expects a code editor a change is written back to to be marked changed, the JavaScript core's behavior (#3631); the case pins INTERACTION-1.8, that it isn't, with an expected failure on the JavaScript core. |  |
| 659 | ignore variants from children | tag spec case | `codeEditor.content: a selection in its content is text, and adds no variants to the document` | A `<selectFromSequence>` in a code editor's content adds no variants to the document: it has one. | internal |
| 675 | initialOpenTab attribute | tag spec case | `codeEditor.initial-open-tab: initialOpenTab in any letter case, first by default` | `initialOpenTab` is `first` where not written, and each of its values is read as written. |  |
| 740 | initialOpenTab case insensitive | tag spec case | `codeEditor.initial-open-tab: initialOpenTab in any letter case, first by default` | `initialOpenTab="NONE"`, `"First"`, `"ERRORS"`, `"Warnings"` are read in lowercase. |  |
