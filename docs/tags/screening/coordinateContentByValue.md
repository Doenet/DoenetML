# Screening: the tests of a point's or vector's content read as its value

Where each of the JavaScript core's tests in `coordinateContentByValue.test.ts` went, by the line it starts on,
sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals;
a duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`coordinateContentByValue.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/coordinateContentByValue.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here; tags written on a `describe` aren't read.

These tests are about VALUES-2.6 for a `<point>` and a `<vector>`: `x`, `y` and `z` come before the content,
coordinate by coordinate, and content they override entirely is a warning, or an info where a value that can change
could make it so (DIAGNOSTICS-2.2, DIAGNOSTICS-2.9). The tests pin the whole of each message; the cases, its level and place, and the
attributes, the array and the tuple to write that DIAGNOSTICS-2.3 asks it to name, where they quote them. The tests write
`<mathList>`, `<pointList>` and `<vectorList>`, the cases `<list>` with a `type`. Where a test's index goes past the end of
a list, there is an info at it from the load (DIAGNOSTICS-2.9).

## [`coordinateContentByValue.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/coordinateContentByValue.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 66 | <${componentType} x="3">$ml[$i]</${componentType}>: coordinate by coordinate, with an info while the content is overridden entirely (VALUES-2.6) | principle case | `VALUES-2.6: a point's content whose value may have one coordinate is an info at load: x overrides it then, and it gives y when it has two`, `VALUES-2.6: a point's content from an input is an info at load beside an x, which overrides it when it has one coordinate; of two, it gives y`, `VALUES-2.6: a vector's content whose value may have one coordinate is an info at load: x overrides it then, and it gives y when it has two`, `VALUES-2.6: a vector's content from an input is an info at load beside an x, which overrides it when it has one coordinate; of two, it gives y`, `VALUES-2.6: a point whose content is a blank entry it uses is a blank` | `<point x="3">$ml[$i]</point>`, and the same for a vector: with a value of one coordinate it is `3`; with two, `(3, 5)`; there is an info at the tag and one at the index from the load. The cases check both, as the index changes and back. The test also takes the index past the end, where the point is missing, as a point whose content is a blank entry is. | DIAGNOSTICS-2.2, VALUES-2.6 |
| 105 | <${componentType}> content overridden entirely is the same message, a warning, when the DoenetML decides it | principle case | `VALUES-2.6: content of a point or a vector its attributes give every coordinate of is a warning naming them, whatever its form; content that gives another is used` | Content of one coordinate beside `x`, as text, a math or in angle brackets, is a warning; a math of two coordinates is used. | DIAGNOSTICS-2.2 |
| 125 | <${componentType}> content in angle brackets has its size known at load | principle case | `VALUES-2.6: content of a point or a vector its attributes give every coordinate of is a warning naming them, whatever its form; content that gives another is used` | `⟨5,6⟩` beside `x` and `y` is a warning naming both; beside `x` alone it gives `y`. |  |
| 143 | <${componentType}> doesn't take an array as coordinates (LISTS-2.9) | principle case | `DIAGNOSTICS-2.2: an array isn't coordinates of a point or a vector: one warning, or an info where a value that can change gives it` | `[5,6]` as content is a blank, with one warning, also beside `x` and `y`; from an input, an info that is there from the load and stays (DIAGNOSTICS-2.9). | DIAGNOSTICS-2.2 |
| 180 | <${componentType} x="3" z="7"> overrides content of one coordinate entirely: its \`y\` is 0, not from the content | principle case | `VALUES-2.6: a point's content whose value may have one coordinate is an info at load: x overrides it then, and it gives y when it has two`, `VALUES-2.6: a vector's content whose value may have one coordinate is an info at load: x overrides it then, and it gives y when it has two`, `VALUES-2.6: content of a point or a vector its attributes give every coordinate of is a warning naming them, whatever its form; content that gives another is used` | Content of one coordinate beside `x` and `z` is overridden, and `y` is 0; of two, it gives `y`. An info where a value decides it, a warning naming `x` and `z` where the DoenetML does. |  |
| 210 | <${componentType} copy="$P"/> doesn't report again what P's content gives | principle case | `DIAGNOSTICS-2.4: a copy of a point doesn't report again what the point's content gives`, `DIAGNOSTICS-2.4: a copy of a vector doesn't report again what the vector's content gives` | A copy of a point or vector with an overridden or an array content gives one diagnostic, at the original. The test writes the `copy` attribute. |  |
| 229 | <vector>$Q</vector> of a point drags, writing Q only its own coordinates (INTERACTION-1.6) | principle case | `INTERACTION-1.6: a vector whose content is a point drags, writing the point only its own coordinates` | A vector whose content is a point, plain, with a `z` or an `x` of its own, or an extend of the point: its head or the whole of it dragged writes the point only its own coordinates. The case also drags the one with an `x`, which the test doesn't. | INTERACTION-1.2, INTERACTION-1.6 |
| 277 | <vector z="7">$m</vector> of a <math> keeps the math's dimension when dragged (INTERACTION-1.6) | principle case | `INTERACTION-1.6: a vector with a z of its own whose content is a math writes the math only its own coordinates when dragged` | The same with a math of one coordinate or of two. |  |
| 295 | a vector of one dimension moves along its one axis | tag spec case | `vector.drag: a vector of one dimension is dragged along its one axis, by its head, its tail or whole` | A vector of one dimension, by its `displacement` or its content, dragged by its head, its tail and whole. |  |
| 337 | the warning for a vector whose pieces have different dimensions says what to write | tag spec case | `vector.head-tail: a vector whose pieces have different numbers of coordinates is an error naming them, or a warning where one is its content` | Eight vectors whose content, `x`, `xs`, `displacement`, `head` or `tail` give different numbers of coordinates, and one that agrees: each is a warning naming the pieces. |  |
| 366 | an array written as an entry of a list of points or vectors, or as an attribute, is blank, and the message names what was written (DIAGNOSTICS-2.3) | open: unstated, checkable now | `DIAGNOSTICS-2.3: an array among a shape's points, in a list or as an attribute, is a warning at a list or a point, and an error at an attribute, naming the array and the tuple` | An array among a segment's endpoints, a polygon's vertices or the entries of a list of points or vectors, or as an attribute: a warning at what is written, naming the array and the tuple to write, and the coordinate it gives is blank: the case. Unstated: the segment's endpoint from an array has a `y` too, which the test has as 0. | DIAGNOSTICS-2.3, DIAGNOSTICS-2.4 |
