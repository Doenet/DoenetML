# Screening: the tests of errors that leave the rest of the document

Where each of the JavaScript core's tests in `errorsLeaveTheRest.test.ts` and `removedComponents.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`errorsLeaveTheRest.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/errorsLeaveTheRest.test.ts)
- [`removedComponents.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/removedComponents.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here; tags written on a `describe` aren't read.

The tests write an attribute a tag doesn't have, an unknown tag in a graph or a point, and tags
removed from the language, and check that the rest is made (DIAGNOSTICS-2.5, DIAGNOSTICS-2.8). Then
they check where the warning about a misplaced `<award>` is; an award outside an answer has none now
(ANSWERS-2.2).

## [`errorsLeaveTheRest.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/errorsLeaveTheRest.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 42 | is an error at the attribute, and the tag is made without it | principle case | `DIAGNOSTICS-2.8: an attribute a paragraph, a number or a point doesn't have, with a value or none, is an error at it, and the attributes the tag has still apply`, `DIAGNOSTICS-2.4: an attribute the tag doesn't have is an error at the attribute; the tag is made, a box after it` | An error at the attribute on a math, a paragraph (written with no value), a number and a point, each made without it, with the attributes it has still applied. | DIAGNOSTICS-2.4, DIAGNOSTICS-2.5 |
| 69 | is not reported inside a code editor, which ignores its children's errors | tag spec case | `codeEditor.content: an attribute a tag doesn't have and an unknown tag in its content are text, with no error` | What is in a code editor is text, so it has no diagnostic. The JavaScript core reports a reference in it that names nothing, which the test doesn't write (#5070). |  |
| 77 | on a module, plainly, copied or extended, is at the attribute (#2738 item 3) | principle case | `DIAGNOSTICS-2.8: an attribute a module doesn't declare is an error at it on a module written plainly, a copy, a copyWithState and an extend, and the module's own attributes still apply` | The four forms, written plainly, with `copy`, `copyWithState` and `extend`: one error at the attribute each. | DIAGNOSTICS-2.4, DIAGNOSTICS-2.8 |
| 98 | a module attribute named like the module's own is marked at that child | tag spec case | `module.attributes: a declared asList is one warning at the declaration, written on the definition and on a copy, and keeps its default` | One warning, at the component declared, though the definition and a copy both write the name. | DIAGNOSTICS-2.4, DIAGNOSTICS-2.8 |
| 124 | is left out of the graph, which draws the rest | principle case | `DIAGNOSTICS-2.5: an unknown tag in a graph, or in a line in it, leaves the rest of the graph drawn, with its box below` | An error at each unknown tag, and the points are drawn. The test expects the line holding one to be the error itself, which DIAGNOSTICS-2.5 reverses on purpose: a tag that can't show an error is made with the box after it (#2857). | internal |
| 149 | is left out of a point, which keeps its value and has no such constraint | principle case | `DIAGNOSTICS-2.5: an unknown tag in a point leaves the point at its coordinates, and it drags freely, with a box below the graph`, `DIAGNOSTICS-2.5: a constraint inside an unknown tag in a point doesn't constrain it, and one beside an attractTo in error does` | Three points in a graph: one keeps its coordinates beside an unknown tag, one has no constraint where the constraint is inside an unknown tag (`<constraints>`), and one is still constrained to the grid beside an `<attractTo>` holding an unknown tag. That the boxes are below the graph is in the first case. | internal |
| 181 | shows below the outermost graph what a point or a graph in it left out | principle case | `DIAGNOSTICS-1.2: a box says the line its error is on, or the first and the last`, `DIAGNOSTICS-1.2: the errors of a graph in a graph, and of a point in it, show their boxes below the outermost graph`, `DIAGNOSTICS-2.5: an opening tag with no > is an error at the start of the tag, and it and what follows it still show` | The boxes are below the outermost graph: the first of these cases by what is shown, which writes an attribute in error on the point in place of an unknown tag in it, as the runner doesn't read the box the JavaScript core draws for that. A point whose tag isn't closed is drawn, with an error at the start of its tag. Each box says the line its error is on: the case for a tag in a graph in a graph. | internal |
| 207 | keeps an error a composite in it produces, shown below the outermost graph | principle case | `DIAGNOSTICS-1.2: an unknown tag in a group or a repeat in a graph shows its box below the graph, once for each iteration, not beside it` | The boxes of an unknown tag in a group, and in a repeat in a graph inside, are below the outermost graph and not beside it; each error is reported once, though the repeat shows two boxes. | internal |
| 256 | is marked at the child | principle case | `ANSWERS-2.2: an award outside an answer gets no warning, at the top level, in a document tag, in a repeat, and with a property of it read` | The test expects a warning at an `<award>` at the top level, which ANSWERS-2.2 reverses on purpose: an award outside an answer gets none (#5071). That a warning about a misplaced tag at the top level marks the tag is checked by the `<legend>` spec (`legend.outside-graph`). |  |
| 264 | is marked at the child when the document is written, too | principle case | `ANSWERS-2.2: an award outside an answer gets no warning, at the top level, in a document tag, in a repeat, and with a property of it read` | The same inside a written `<document>`: a step of the case. |  |
| 280 | is a definition, with no w0107 | principle case | `ANSWERS-2.2: an award written in an iteration, of a repeat or of a repeat in one, is copied into an answer by index, with no diagnostic` | An award in an iteration, copied by index into an answer, has no warning, and the answer gives credit by it. |  |
| 289 | named after an index through a repeat in the item, too | principle case | `ANSWERS-2.2: an award written in an iteration, of a repeat or of a repeat in one, is copied into an answer by index, with no diagnostic` | The same through a repeat in the repeat: a step of the case. |  |
| 298 | a property after an index still uses no tag | principle case | `ANSWERS-2.2: an award outside an answer gets no warning, at the top level, in a document tag, in a repeat, and with a property of it read` | The test expects a warning at the award whose `awarded` is read, which ANSWERS-2.2 reverses on purpose: an award outside an answer gets none (#5071). |  |

## [`removedComponents.test.ts`](../../../packages/doenetml-worker-javascript/src/test/diagnostics/removedComponents.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 36 | <collaborateGroups> is an unknown tag | principle case | `DIAGNOSTICS-2.5: a tag removed from the language is an unknown tag, and an attribute removed from an input is one it doesn't have; the rest renders` | An error at the tag, and the paragraph after it shows. |  |
| 43 | <collaborateGroupSetup> is an unknown tag | principle case | `DIAGNOSTICS-2.5: a tag removed from the language is an unknown tag, and an attribute removed from an input is one it doesn't have; the rest renders` | An error at the tag, and the paragraph after it shows. |  |
| 50 | <randomizedTextList> is an unknown tag | principle case | `DIAGNOSTICS-2.5: a tag removed from the language is an unknown tag, and an attribute removed from an input is one it doesn't have; the rest renders` | An error at the tag, and the paragraph after it shows. |  |
| 57 | collaborateGroups on an input is an invalid attribute | principle case | `DIAGNOSTICS-2.5: a tag removed from the language is an unknown tag, and an attribute removed from an input is one it doesn't have; the rest renders` | An error at the attribute, on a text input and on a boolean input, that quotes it. | DIAGNOSTICS-2.8 |
| 76 | <constraints> is an unknown tag | principle case | `DIAGNOSTICS-2.5: a constraint inside an unknown tag in a point doesn't constrain it, and one beside an attractTo in error does` | `<constraints>` in a point is an unknown tag, an error at it, and the graph is drawn. |  |
