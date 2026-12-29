# Screening: the tests of the DoenetML of a component, and `<displayDoenetML>`

Where each of the JavaScript core's tests in `doenetMLtext.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`doenetMLtext.test.ts`](../../../packages/doenetml-worker-javascript/src/test/baseComponent/doenetMLtext.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests are screened against PROPERTIES-2.3 (the `doenetML` every component has) and the
[`<displayDoenetML>`](../displayDoenetML.md) spec.

## [`doenetMLtext.test.ts`](../../../packages/doenetml-worker-javascript/src/test/baseComponent/doenetMLtext.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 9 | doenetML state variable | principle case | `PROPERTIES-2.3: the indentation the lines of a tag share is dropped from its doenetML`, `PROPERTIES-2.3: a component's doenetML is its tag as written, whatever it shows now, and takes no change` | A paragraph's `doenetML`, its lines' shared indentation dropped, shown in a `<pre>`. | internal |
| 51 | doenetML from displayDoenetML | tag spec case | `displayDoenetML.content: the indentation its lines share, and the line breaks at its start and its end, are dropped`, `displayDoenetML.content: tags, attributes and references in it are shown as their characters, and report nothing` | Three `<displayDoenetML>`s: lines with an indentation, a text alone and a reference. |  |
| 102 | doenetML from displayDoenetML, remove preceding spacing in pre | tag spec case | `displayDoenetML.content: the indentation its lines share, and the line breaks at its start and its end, are dropped` | The same among the text of a `<pre>`. How the `<pre>` draws the line breaks around one isn't checked by the test's expectations. |  |
| 183 | copying displayDoenetML, with or without linking | principle case | `displayDoenetML.content: a reference to it, an extend, a copy and its text show the same, from an extend and a copy of what holds it too`, `PROPERTIES-2.3: the doenetML of an extend or a copy is its own tag, and that of its counterpart in an extend or a copy of what holds it is the same` | References, copies and texts of a `<displayDoenetML>`, in an extend and a copy of its section too, and a paragraph's `doenetML` there. |  |
| 259 | doenetML inside groups | principle case | `PROPERTIES-2.3: the doenetML of an extend or a copy is its own tag, and that of its counterpart in an extend or a copy of what holds it is the same` | The `doenetML` of what a group holds, and of its counterpart and of what is added in the group's extend. |  |
| 300 | doenetML of copySource shows the doenetML of the copy | principle case | `PROPERTIES-2.3: the doenetML of an extend or a copy is its own tag, and that of its counterpart in an extend or a copy of what holds it is the same` | The `doenetML` of extends, in an extend and a copy of their section. |  |
| 352 | doenetML of self-closing tags | principle case | `PROPERTIES-2.3: the indentation the lines of a tag share is dropped from its doenetML`, `PROPERTIES-2.3: a component's doenetML is its tag as written, whatever it shows now, and takes no change`, `PROPERTIES-2.3: the doenetML of an extend or a copy is its own tag, and that of its counterpart in an extend or a copy of what holds it is the same` | Tags that close themselves, one with a line break in it. How a line of spaces alone in such a tag is kept isn't specified. |  |
| 409 | doenetML with external copies | principle, no case yet | `NAMES-1.6`, `PROPERTIES-2.3: the doenetML of an extend or a copy is its own tag, and that of its counterpart in an extend or a copy of what holds it is the same`, `displayDoenetML.content: the indentation its lines share, and the line breaks at its start and its end, are dropped` | The `doenetML` of what a copy of another document holds, reached through the copy's name. The runner loads no URI, so no case can copy another document. |  |
