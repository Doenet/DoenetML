# Screening: the tests of children written in an extend

Where each of the JavaScript core's tests in `extend_children_of_values.test.ts` went, by the line it starts on, sorted into
the categories of the [README](../README.md#the-categories): a case under a principle or in a tag
spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a duplicate
of another test; or open, with why. A test that checks several things is sorted by the part least
covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`extend_children_of_values.test.ts`](../../../packages/doenetml-worker-javascript/src/test/copying/extend_children_of_values.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here; tags written on a `describe` aren't read.

The tests are about what is written inside an `extend`: an error in the extend of a value or an object, an
addition in the extend of a container, and new content in a `copy`. Most of it is REFERENCES-1.9.

## [`extend_children_of_values.test.ts`](../../../packages/doenetml-worker-javascript/src/test/copying/extend_children_of_values.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 172 | what | principle case | `REFERENCES-1.9: content written in an extend of a value or an object is an error at the extend, a box in its place, beside a label or a description too, the same after a reload`, `REFERENCES-1.9: content written in an extend of a mathInput is an error at the extend, a box in its place, the same after a reload` | Fourteen tests, named by the loop's variable: the one error, the box in place of the extend, and the same after a reload. The first case has all but the mathInput, which is the second. The wording of the message isn't checked. | REFERENCES-1.9, internal |
| 209 | made from ${what} | principle case | `REFERENCES-1.9: content written in an extend of a property is an error at the extend, a box in its place, and a reference to it is a blank, the same after a reload`, `REFERENCES-1.9: content written in an extend of a list's entry or of a polygon's vertex is an error at the extend, a box in its place, and a reference to it is a blank, the same after a reload` | Three tests: a property, an entry of a list and a vertex. The one error, the box, a math of a reference to it a blank, and a reload. | REFERENCES-1.9, DIAGNOSTICS-2.5, internal |
| 229 | made from a property, in a case made true later | principle case | `REFERENCES-1.9: content written in an extend in a case not shown is an error at load, its box at the case's place from the start, through a reload` | The error at load, and the box, from the start in the case (DIAGNOSTICS-1.2) and once the case shows in the test. The first extend of the case. | REFERENCES-1.9, internal |
| 248 | not a mathList, which adds entries after its source's (REFERENCES-1.9) | principle case | `REFERENCES-1.6: an extend of a list given entries is linked with its source both ways, counts its own entries too, and a name after it is the source's, through a reload` | The count of entries with one more written in the extend, no diagnostic, and a reload. The case writes `<list type="math">`. |  |
| 259 | in a case not yet true, at load | principle case | `REFERENCES-1.9: content written in an extend in a case not shown is an error at load, its box at the case's place from the start, through a reload` | The error at load. The second extend of the case. | REFERENCES-1.9 |
| 274 | each suggested form works | principle case | `REFERENCES-1.9: the forms to write in place of an extend with content make a new value or object, with no diagnostic` | What each form the messages suggest makes, with no diagnostic. |  |
| 299 | a label, a shortDescription or a description on a tag that takes none (user decision on REFERENCES-1.9) | principle case | `REFERENCES-1.9: a label, a shortDescription or a description alone in an extend of a tag that takes none is an error at the extend, a box in its place, and a reference to it is a blank, the same after a reload` | The seven errors, the boxes, a reference to one a blank, and a reload. | REFERENCES-1.9, internal |
| 339 | beside other children, the form suggested leaves out what the tag doesn't take | principle case | `REFERENCES-1.9: content written in an extend of a value or an object is an error at the extend, a box in its place, beside a label or a description too, the same after a reload` | The errors of a point's extend with a description or a label beside its coordinates, the last two of the case. The form each message suggests is wording, which no case checks. | REFERENCES-1.9 |
| 359 | a label on a tag that takes none, in a case that isn't true, at load | principle case | `REFERENCES-1.9: a label alone in an extend of a number, in a case not shown, is an error at load, its box at the case's place from the start` | The error at load, and the box, from the start in the case (DIAGNOSTICS-1.2) and once the case shows in the test. | REFERENCES-1.9, internal |
| 380 | a label, a shortDescription or a description, where the tag takes one | principle case | `REFERENCES-1.9: a label, a shortDescription or a description is allowed in an extend of a point, an input, an angle or a graph, which stays linked` | The same extends, with no diagnostic, and the label of each that has one. |  |
| 398 | a bare, named or appearance-only extend | principle case | `REFERENCES-1.9: an extend bare, named or given only a look shows its source, no error, and follows it` | No error, the math it shows, and the one info, at the `styleNumber` of a point drawn as text. |  |
| 415 | of a value and of an object | principle case | `COPIES-1.10: content written in a copy of a number, a math, a text, a boolean or a function replaces what it held, and the source keeps its own`, `COPIES-1.10: on a point, written coordinates replace the source's` | What each copy holds. The test keeps the space at the start of ` there`, as VALUES-2.10 has it; the case writes none. |  |
| 439 | a section, given a title and a paragraph | principle case | `REFERENCES-1.6: content added in an extend of a section, a paragraph, a graph or a group comes after the source's, still linked, and is reached through the extend's name` | Both titles, and the added paragraph reached through the extend's name. |  |
| 450 | a paragraph, a graph and a group | principle case | `REFERENCES-1.6: content added in an extend of a section, a paragraph, a graph or a group comes after the source's, still linked, and is reached through the extend's name` | What the extend of each shows, and the added point reached through the graph's extend. | internal |
| 466 | its children are judged as a type mix, as the container's own are | tag spec case | `REFERENCES-1.6: a value added in an extend of a chart is read as the chart's own are, a number one more and a boolean a type mix, a warning at it, through a reload`, `chart.diagnostics: a value beside a series is a warning at the chart, and isn't data`, `chart.diagnostics: a tag that doesn't belong beside a series is one warning, at that tag` | A boolean beside the `<series>` of a chart's extend is one warning, at the boolean, as the last case has it of the chart itself (decided by the maintainer (#3250, December 28)). The first case checks the type mix in the extend of a chart with no series, through a reload. |  |
