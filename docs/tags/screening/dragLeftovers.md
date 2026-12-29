# Screening: what was left of the tests of whole drags

Where each of the JavaScript core's tests in `dragLeftovers.test.ts` went, by the line it starts on,
sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals;
a duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`dragLeftovers.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/dragLeftovers.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here; tags written on a `describe` aren't read.

These tests are about INTERACTION-1.4, for the shapes `dragWholeObjectWritesDisagree.test.ts` doesn't
drag, such as a ray, a circle, a vector by its displacement, a rectangle and a shape of one vertex, and
for a shape reading a point through a math of it. Most of the tests make each move twice, as a move during a drag (`transient: true`) and as the
release. A case's drag step sends the release alone; INTERACTION-2.4 says that a drag and its release give
the same result, and the cases check the result.

## [`dragLeftovers.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/dragLeftovers.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 43 | a whole ray whose endpoint and through point read one value takes the endpoint's write (INTERACTION-1.4) | principle case | `INTERACTION-1.4: a whole ray whose endpoint and through point read one value takes the endpoint's write`, `INTERACTION-1.4: a whole segment, vector, polyline, polygon or triangle whose points' writes disagree deforms, its first point where it was dropped` | A ray with its endpoint at `$x` and its through point at `2$x`: the endpoint's write wins, as a segment's first endpoint's does. | INTERACTION-1.4, internal |
| 66 | a whole vector given by its tail and displacement takes the tail's write (INTERACTION-1.4) | tag spec case | `vector.drag: a whole vector whose tail and displacement read one value lands by its tail` | One value read by a vector's tail and by its displacement: a whole drag sets the tail's. The test reads it as an `x` of each, the case whole. | INTERACTION-1.4 |
| 91 | a whole vector given by its head and displacement, or ray by its through point and direction, takes the first point's write, its displacement or direction (INTERACTION-1.4) | open: unstated, checkable now | `<ray>`, `INTERACTION-1.4: a whole segment, vector, polyline, polygon or triangle whose points' writes disagree deforms, its first point where it was dropped` | One value read by a vector's head and by its displacement, or by a ray's through point and direction: which of the two a whole drag sets is not stated. INTERACTION-2.4 has the first write win, and vector.drag says which is first only of a tail and a displacement. The case has a tail and a head. | INTERACTION-1.4, internal |
| 133 | a circle whose center and through point read one value takes the center's write, with no follow-up shift (INTERACTION-1.4) | principle case | `INTERACTION-2.4: a circle's center or a point it goes through, and a point's coords or content, whose coordinates read one value`, `INTERACTION-2.4: a circle whose center and through point read one value, dragged by its center, writes the center first` | One value read by a circle's center and by the point it goes through, dragged by its center: the center is written first, as the test has it (decided by the maintainer (#3250, December 28)): the second case. In the first, one of them alone reads the value. | INTERACTION-1.4, internal |
| 167 | a rigid rectangle's vertex drag translates it (INTERACTION-1.4) | open: pending a decision | #3804, `INTERACTION-1.4: a rigid rectangle, however it is defined, is translated by its first corner, and with allowTranslation false stays` | A rigid rectangle, defined in three ways, is translated by a corner, by as far as the corner was dragged. The test drags the third corner; the case drags the first. | INTERACTION-1.4, internal |
| 191 | a preserveSimilarity rectangle's vertex drag scales it about its center (INTERACTION-1.4) | tag spec case | `rectangle.rigid: by its first corner, a rigid rectangle is translated and one with preserveSimilarity scaled`, `rectangle.rigid: with preserveSimilarity, a corner dropped off its diagonal goes to the nearest place on it` | With `preserveSimilarity`, dragged by its first corner to a place off its diagonal, it is scaled about its center by what takes the corner nearest to where it was dropped. The first case drags along the diagonal, the second off it. | INTERACTION-1.4, internal |
| 215 | a rigid rectangle that may not translate stays when its vertex is dragged (INTERACTION-1.4) | principle case | `INTERACTION-1.4: a rigid rectangle, however it is defined, is translated by its first corner, and with allowTranslation false stays` | With `allowTranslation="false"` too, no drag of a corner moves it. | INTERACTION-1.4, internal |
| 230 | a rigid rectangle whose writes disagree doesn't move, and one that isn't rigid deforms (INTERACTION-1.4) | principle case | `INTERACTION-1.4: a whole rectangle whose corners' writes disagree deforms, and a rigid one doesn't move` | A rectangle with corners at `$x` and `2$x`: a rigid one stays, and one that isn't deforms by its first corner's write. | INTERACTION-1.4, internal |
| 270 | a drag that changes how many vertices a rigid polygon has doesn't throw, and is refused (DIAGNOSTICS-2.5, INTERACTION-1.4) | principle case | `INTERACTION-1.4: a rigid polygon one of whose vertices reads how many vertices it has doesn't move` | The first vertex reads the count of a repeat that makes the others: the drag, which would add a vertex, is refused. The test also checks that nothing is logged as an error; the case, that a point still drags after it (DIAGNOSTICS-2.5). | DIAGNOSTICS-2.5, INTERACTION-1.4, internal |
| 308 | a shape of one vertex that keeps its shape is moved by its vertex (INTERACTION-1.4) | open: unstated, checkable now | `INTERACTION-1.4` | A polyline or polygon of one vertex, with `rigid` or `preserveSimilarity`, is moved by its vertex, and with `allowTranslation="false"` stays. No spec says what a shape of one vertex dragged by it does. | INTERACTION-1.4, internal |
| 340 | a whole segment or polygon whose writes disagree through the math deforms, with no follow-up shift (INTERACTION-1.4) | principle case | `INTERACTION-1.4: a shape reading a point itself and through a math of the point deforms where the writes disagree and moves rigidly where they agree` | `$P.x` and `2$m.x`, with `m` a math of the point `P`: the segment or polygon deforms by the first point's write. | INTERACTION-1.4, internal |
| 379 | a disagreement through the math is seen when the math writes a fraction or a negative number (INTERACTION-1.4) | principle case | `INTERACTION-1.4: a shape reading a point itself and through a math of the point deforms where the writes disagree and moves rigidly where they agree` | The same with drags by a half, up and down, where the value written is a fraction or negative. | INTERACTION-1.4, internal |
| 416 | a whole polygon whose writes through the math agree moves rigidly (INTERACTION-1.4) | principle case | `INTERACTION-1.4: a shape reading a point itself and through a math of the point deforms where the writes disagree and moves rigidly where they agree` | `$P` and `$m.x+1` write the same `x`: the polygon moves rigidly, `P` with it. | INTERACTION-1.4, internal |
| 444 | two writes of NaN to one place agree (INTERACTION-1.4) | JavaScript internals |  | It calls the core's comparison of two writes with `NaN` and infinities. | INTERACTION-1.4, internal |
