# Screening: the tests of lists of graphical objects

Where each test of the JavaScript core's two files about lists of graphical objects went, by the
line it starts on, sorted into the categories of the [README](../README.md#the-categories): a case
in a tag spec or under a principle; a principle or a tag statement with no case yet; the JavaScript
core's internals; a duplicate of another test; or open, with why. A test that checks several things
is sorted by the part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`graphicalListLeftovers.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/graphicalListLeftovers.test.ts)
- [`listcomponentvaluelistgraphs.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/listcomponentvaluelistgraphs.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

These two files have a record of their own, not a place in a shape's record, because neither is
about one tag. `graphicalListLeftovers.test.ts` is about lists of points and vectors (`<pointList>`,
`<vectorList>`) written to by actions, the dimension of what they hold, and a whole drag of each
graphical object beside a fixed point that isn't a number; only one row (the loop over objects at
line 352) and one other (line 382) are about a segment or a polygon. `listcomponentvaluelistgraphs.test.ts`
is about the entries of lists of numbers, maths, texts and intervals drawn in a graph, which no shape
is. A file's rows can't be split across records, so each file is screened here whole. Rows about a
tag outside the graph shapes are open on that tag's spec, unless a case already checks them.

## [`graphicalListLeftovers.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/graphicalListLeftovers.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 69 | a list of maths or vectors as newValue writes its points or vectors (ACTIONS-1.3, REFERENCES-2.2) | open: another spec | `<pointList>`, `<vectorList>`, `ACTIONS-1.4: a list target is set as a whole, and can grow` | A `<mathList>` or a `<vectorList>` as `newValue` of an `<updateValue>` on a point list or a vector list writes points or vectors, the first entry through to the vector it is written from. No case writes a list of points or vectors. | ACTIONS-1.3, REFERENCES-2.2, internal |
| 105 | an extend of a list whose entries come from elsewhere takes a write of as many (ACTIONS-1.2, REFERENCES-2.3) | open: another spec | `<pointList>`, `ACTIONS-1.4: entries from elsewhere: the same count writes each through; another count the DoenetML fixes is an error at load` | An extend of a point list or a math list whose entries come from points takes a write of as many entries through to the points, and refuses another count (with a warning in the test; under ACTIONS-1.4 a count the DoenetML fixes is an error at load). The case checks the rule on a list of numbers, not through an extend of a list of points. | ACTIONS-1.2, REFERENCES-2.3, internal |
| 144 | an entry's displacement or coords of another dimension is refused, saying so (DIAGNOSTICS-2.1) | open: another spec | `<pointList>`, `<vectorList>`, `INTERACTION-1.6: an updateValue that would change a point's dimension, both written, is an error at load` | A write to one entry's `coords` or `displacement` of a point list or a vector list in another dimension is refused, with a warning saying both dimensions (under INTERACTION-1.6, both written, an error at load); one of its own dimension is taken. The case checks it on a point. | DIAGNOSTICS-2.1, internal |
| 186 | a bare one-coordinate piece is a literal piece of the list (ACTIONS-1.2) | open: another spec | `<pointList>`, `<vectorList>` | A point list or a vector list written with a piece of one coordinate (`(1,2) 2`, `x`) takes a write of the whole; a piece reading a reference comes from elsewhere, and refuses it. | ACTIONS-1.2, internal |
| 219 | angle brackets group a list entry, as the others do (LISTS-1.6) | principle, no case yet | `LISTS-1.6`, `LISTS-1.6: angle brackets keep their contents together` | `⟨5,6⟩` is one entry of a point list, a vector list, a math list and a text list. The case checks a list of vectors only. | LISTS-1.6, internal |
| 352 | a whole ${name} beside a fixed point that isn't a number doesn't move (INTERACTION-1.4, INTERACTION-1.1) | open: another spec | `<ray>`, `<circle>`, `INTERACTION-1.4: a drag never leaves a value that isn't a number`, `INTERACTION-1.4: a whole line with a fixed point doesn't move`, `INTERACTION-1.4: a whole vector with a fixed end doesn't move`, `INTERACTION-1.4: a polygon or a polyline with a vertex that isn't a number doesn't move whole`, `lineSegment.drag: an endpoint from a fixed point holds, and the whole segment doesn't move; the other endpoint does` | A loop over a segment, a line, a polygon, a polyline, a rectangle, a ray, a vector and a circle, each written from a fixed point: whole-dragged beside a point `(x,0)`, none moves; beside `(1,0)` each but the circle moves, the request not being a translation, which no case sends. The cases check the segment, the line, the vector and the polygon; the ray and the circle are their specs'. | INTERACTION-1.4, INTERACTION-1.1, internal |
| 382 | a whole line segment with a blank endpoint doesn't move (INTERACTION-1.4, INTERACTION-1.1) | open: unstated, checkable now | `INTERACTION-1.4: a line segment with an endpoint that isn't a number doesn't move whole` | An endpoint written from a `<math>` holding an array (`[3,4]`) is blank, and the whole segment doesn't move. What an array as an endpoint gives is stated nowhere: the JavaScript core makes one coordinate blank, with an info after a drag; the cells core refuses the segment, with an error. | INTERACTION-1.4, INTERACTION-1.1, internal |
| 407 | a list of literal points as newValue of a point is refused with a warning (DIAGNOSTICS-2.2) | open: another spec | `<point>`, `INTERACTION-1.6: an updateValue that would change a point's dimension, both written, is an error at load` | A point list of three-dimensional points as `newValue` of a point is refused, with a warning in the test; since the DoenetML decides both dimensions, INTERACTION-1.6 makes it an error at load. | DIAGNOSTICS-2.2 |
| 428 | a copy's own tail of another dimension is a warning; from an input, an info (DIAGNOSTICS-2.2) | open: another spec | `<vector>` | An extend or a copy of a vector writing a `tail` of three coordinates: a warning that it has no value; from a math input, an info. | DIAGNOSTICS-2.2 |
| 456 | tuples of different dimensions added as newValue are refused saying so (DIAGNOSTICS-2.3) | open: another spec | `<point>`, `INTERACTION-1.6: an updateValue that would change a point's dimension, both written, is an error at load` | A `newValue` adding tuples of different dimensions (`$P+(1,1,1)`) is refused with a warning saying they have no sum, and a number is refused saying its dimension; INTERACTION-1.6 makes a change of dimension both written an error at load. | DIAGNOSTICS-2.3 |
| 488 | x, y or z against a piece of one coordinate says to give it more or remove them (DIAGNOSTICS-2.1) | open: another spec | `<vector>` | A vector's `x` or `y` beside a `head` or `tail` of another dimension: a warning saying what to write. | DIAGNOSTICS-2.1 |

## [`listcomponentvaluelistgraphs.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/listcomponentvaluelistgraphs.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 111 | each entry is drawn as the component it comes from is placed | open: needs a format feature | `a renders field`, `a path to an unnamed list entry` | Each entry of a number, math, text and interval list in a graph is drawn at its component's anchor, with its `positionFromAnchor`, `draggable`, `layer`, `fixed` and `fixLocation`. What a number, a math or a text drawn in a graph is drawn as isn't in `renders`, and the entries have no names. | internal |
| 160 | dragging an entry moves the component it comes from | open: needs a format feature | `a drag of a drawn <math>` | A drag of an entry drawn in a graph moves the anchor of the component it comes from (the entry from text stays), transient or not. | internal |
| 263 | a property of an entry that places it is its component's | principle, no case yet | `LISTS-1.4`, `LISTS-1.4: an entry has its source's fixed`, `LISTS-1.5` | `$nl[1].anchor`, `.draggable` and `.fixed` are the entry's component's, and an entry of a fixed list is fixed. The cases check `fixed`; no case reads an entry's anchor or `draggable`. |  |
| 290 | an entry is not dragged when its component or the list is fixed | open: needs a format feature | `a drag of a drawn <math>` | Entries whose component, or whose list, is `fixed`, `fixLocation` or not `draggable`, dragged in a graph, stay; an entry from a reference takes the list's `fixed`. | internal |
| 359 | an entry from a reference or a nested list is drawn and dragged as its component | open: needs a format feature | `a drag of a drawn <math>` | Entries from a reference to a math and from a nested list are drawn and dragged at their component's anchor; one from a property is placed as no component. | internal |
| 423 | an entry from a component of another type is drawn and dragged as that component | open: needs a format feature | `a drag of a drawn <math>` | A number in a math list and a fixed math in a text list, drawn and dragged as the number and the math. | internal |
| 479 | a reference to the whole list drawn in a graph is placed and dragged as the list's entries | open: needs a format feature | `a drag of a drawn <math>`, `a path to an unnamed list entry` | `$nl` in a graph draws the list's entries at their components' anchors, and a drag of one moves its component. | internal |
| 513 | a collect, sort or shuffle of values in a graph is a list, drawn and dragged at its sources | open: needs a format feature | `a drag of a drawn <math>`, `a path to an unnamed list entry` | A `<collect>`, `<sort>` and `<shuffle>` of numbers in a graph draw them at their sources' anchors, and a drag moves the source, the sort keeping its order by value; the test also reads the core's components. | internal |
