# Screening: the tests of a drag that writes one value twice

Where each of the JavaScript core's tests in `dragWritesOneValueTwice.test.ts` went, by the line it starts on,
sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals;
a duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`dragWritesOneValueTwice.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/dragWritesOneValueTwice.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here; tags written on a `describe` aren't read.

These tests are about INTERACTION-2.4: where one change writes one value twice, the first write
wins, the first coordinate's of the first point. Most of the tests make each move twice, as a move during a drag (`transient: true`) and as the
release. A case's drag step sends the release alone; INTERACTION-2.4 says that a drag and its release give
the same result, and the cases check the result. The tests run each document with
a repeat made a list and left a composite, two paths of the JavaScript core. They write
`<numberList>`, the cases `<list type="number">`.

## [`dragWritesOneValueTwice.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/dragWritesOneValueTwice.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 58 | the first coordinate's write wins: ${doenetML} | principle case | `INTERACTION-2.4: a point whose coordinates both read an entry of a list, alone or in a repeat, takes its first coordinate's write`, `INTERACTION-2.4: a drag writing one value twice: the first write wins` | A point at `($a,$a)`, with a number, a math, an entry of a list, or a repeat's value or entry: `a` takes the first coordinate. | INTERACTION-2.4, internal |
| 93 | a square's size follows its first coordinate while a corner is dragged and on release (#1510) | principle case | `INTERACTION-2.4: a square whose width and height read one value takes its corner's first coordinate, also where only the second changed` | A square's corner dragged several times and released: its size follows the first coordinate each time. | INTERACTION-2.4 |
| 135 | a square's size follows its first coordinate when only the height changed | principle case | `INTERACTION-2.4: a square whose width and height read one value takes its corner's first coordinate, also where only the second changed` | The corner dragged straight up: the first coordinate's write, though it changes nothing, wins. | INTERACTION-2.4 |
| 419 | the first write wins through a math whose children read one value | principle case | `INTERACTION-2.4: an action on a list whose entries read one value, or an entry typed into a math whose components do, writes the first`, `INTERACTION-2.4: a typed edit writing one value twice: the first write wins` | A pair typed into an input bound to a math `($x,$x+1)`: the first component's write wins. | INTERACTION-2.4 |
| 447 | the first write wins through a list whose entries read one value (#2781) | principle case | `INTERACTION-2.4: an action on a list whose entries read one value, or an entry typed into a math whose components do, writes the first` | A list of maths, of numbers or of texts whose two entries read one value, set by an action: the first entry's write wins. | INTERACTION-2.4, internal |
| 492 | the first coordinate's write wins: ${name} | principle case | `INTERACTION-2.4: a ray's endpoint, through point or direction, or a regular polygon's vertex or center, whose coordinates read one value, and a whole ray`, `curve.drag-point: a point or a control whose coordinates read one value gives it the first coordinate`, `INTERACTION-2.4: a vertex of a polygon, a polyline, a triangle or a rectangle, or a whole polygon, whose coordinates read one value`, `INTERACTION-2.4: a vertex from a repeat's point, a list's entry or a point, whose coordinates read one value`, `INTERACTION-2.4: an endpoint of a segment or a vector whose coordinates read one value, and a whole segment, vector or line`, `INTERACTION-2.4: a circle's center or a point it goes through, and a point's coords or content, whose coordinates read one value` | Thirty-three shapes with a point at `($x,$x+1)`, dragged by that point or whole, each with a number and a math: `x` takes the first coordinate. The cases check a polygon, a polyline, a triangle, a rectangle, a segment, a vector, a line, a circle, a curve, a point, a ray and a regular polygon, each with one of the two. | INTERACTION-2.4 |
