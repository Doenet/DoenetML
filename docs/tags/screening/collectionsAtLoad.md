# Screening: what a list holds, and the kind of each tag

Where each of the JavaScript core's tests in `collectionsAtLoad.test.ts` and `componentKinds.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`collectionsAtLoad.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/collectionsAtLoad.test.ts)
- [`componentKinds.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/componentKinds.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

Both files call the JavaScript core's own functions, on components they build or on a tag's name, not
on a document. What those functions decide, an author sees: what an index or a property after a tag
reaches, the type of a list's items, and which `type` a list takes.

## [`collectionsAtLoad.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/collectionsAtLoad.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 66 | a typed list: its tag, the type of its entries, and its count | principle case | `LISTS-2.8: a number in a list of maths`, `DIAGNOSTICS-2.7: a literal index past an end the DoenetML fixes is an error` | A list of maths has the type written, and its count, known at load, decides which index is past its end. | internal |
| 80 | a sort of text, read before the sugar, holds what its sugar makes | principle case | `TYPES-2.6: plain text in a sort is maths, letters, numbers beside a letter, tuples, words and fractions, and a written type text makes texts, through a reload`, `TYPES-2.6: plain text in a shuffle is maths, tuples and letters, and a written type text makes texts, through a reload` | Plain text in a `<sort>` or a `<shuffle>` is maths, letters and tuples too, unless `type` is `text`. | internal |
| 116 | a reference stands for what it names | principle case | `LISTS-2.5: a reference to a sort of points is its points: beside a point they are of one type, and beside a text an error`, `LISTS-2.8: a typed list read in another, through a reference or written in it, has its written type`, `LISTS-1.3: a tag from a collect, a sequence or an intersection is an error even while it holds one, and one from its first entry is made` | A reference to a collection is that collection: the test has a `<sort>` of points, as the first case does. | internal |
| 124 | a chooser is a collection unless it picks one | principle case | `CHOICES-1.8: a select of several is indexed by pick and has numItems`, `CHOICES-1.8: an index after a select that picks one reaches into its pick`, `CHOICES-1.8: a conditional and a one-pick select have no numItems` | A `<select>` of several is a collection, and one that picks one stands for its pick. | LISTS-1.3, internal |
| 141 | a group and a conditionalContent are not collections | principle case | `LISTS-2.4: a property after a group of several is an error`, `CHOICES-1.8: a conditional has no numItems`, `CHOICES-1.8: an index after a conditional reaches into what it shows` | A `<group>` of several only holds them, and a `<conditionalContent>` stands for what it shows. | LISTS-1.3, internal |
| 155 | a copy of a one-pick select shows one, and a reference to it names a list as it does (CHOICES-1.8) | principle case | `CHOICES-1.8: a copy of a select that picks one of its lists is that list where it is read, and one that picks several is a collection of lists`, `CHOICES-1.8: a copy of a select picks as many as its own numToSelect says, else as many as its source`, `CHOICES-1.8: an extend or a copy of a select that picks one picks one, and has no numItems, through a reload` | A copy of a one-pick select whose options are lists picks one, which is a list where it is read, and with a `numToSelect` of its own, several. | LISTS-1.3, internal |
| 202 | the tag of a list's entries, also by a `type` it is written with | principle case | `LISTS-2.5: a sequence of letters and a selection of letters are texts, and a sequence of numbers is of one type with a math`, `LISTS-2.8: a number in a list of maths` | The entries of a sequence or a selection of letters are texts, those of a plain one numbers, and those of a list what its type says. A `<group>` has no entries of its own. | internal |

## [`componentKinds.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/componentKinds.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 375 | lists every author tag once | JavaScript internals |  | That the test's own table names each of the JavaScript core's classes once. |  |
| 388 | each tag is of the kind and type listed | open: pending a decision | #3867, `LISTS-2.5: each tag whose value is a math or a number is of one type with a math`, `LISTS-2.5: each tag whose value is a text is of one type with a text, in a list and in a sort`, `LISTS-2.5: each tag whose value is a boolean is of one type with a boolean`, `LISTS-2.5: content of different tags is one type`, `LISTS-2.5: a reference to an m or to a label, and a displayDoenetML, are content beside a paragraph`, `LISTS-2.8: an object type takes each tag built on it, and an entry has the type's properties` | Which kind each tag is. The values, by their type, and content are the cases'. Of the objects, LISTS-2.5's table says which tags are built on which, and a `<collect>`'s case checks it: a `<circle>` and a `<parabola>` are not curves nor a `<polygon>` a polyline, as the test has them. Open is whether a `<cardSort>`, a `<matching>` and a `<pretzel>` are content, as the test has them, or objects, as it has a `<parsons>`. | internal |
| 436 | content is what renders its children, but for inputs and some objects | JavaScript internals |  | Which of the JavaScript core's classes draw their children, compared with the test's table of content. |  |
| 451 | a list's type names a value type, an object tag or content, by these kinds (LISTS-2.8) | open: pending a decision | #3867, `LISTS-2.8: a content tag's name is an error`, `LISTS-2.8: type integer is an error`, `LISTS-2.8: a type that names no type is an error at it, and the list's type is decided from what it holds`, `LISTS-2.8: a group, an input, a repeat, an operator or a typed list's tag as a type is an error at it, and the list's type is decided from what it holds`, `LISTS-2.8: a matrix, a periodic set, a subset of the reals, a spreadsheet and an orbital diagram are objects, so each names a list's type`, `LISTS-2.8: a slider, a code editor, another input or a curve's controlVectors as a type is an error at it, and the list's type is decided from what it holds` | What a list's `type` may name: a value type, an object's tag or `content`, and an error for the rest, which suggests `number` for `integer` and `content` for a content tag. The cases check each kind of name. Whether `cardSort`, `matching` and `pretzel` name content is open. | internal |
