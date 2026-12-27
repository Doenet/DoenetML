# Screening: the region between curves tests

Where each of the JavaScript core's tests of `<regionBetweenCurves>` and
`<regionBetweenCurveXAxis>` went, by the line it starts on, sorted into the categories of the
[README](../README.md#the-categories): a case in a tag spec or under a principle; a principle or a
tag statement with no case yet; the JavaScript core's internals; a duplicate of another test; or
open, with why. A test that checks several things is sorted by the part least covered, and the
cases that check the rest are named beside it. `src/test/principles/screening.test.ts` checks the
record against the tests and the spec files.

**Covers:**

- [`regionBetweenCurves.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/regionBetweenCurves.test.ts)

The last column is the tags each test carries; none of these carries any.

The tests are screened against the [`<regionBetweenCurves>`](../regionBetweenCurves.md) and
[`<regionBetweenCurveXAxis>`](../regionBetweenCurveXAxis.md) specs. The first two tests only load a
region, an extend of it and an extend of its graph, and check a text beside them: what is shaded
isn't checked ("Not sure what to test until can test jsxgraph output"), and has no `renders`
description yet.

## [`regionBetweenCurves.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/regionBetweenCurves.test.ts)

| Line | Test                                                                        | Sorted as          | Where                                                                                                                            | Why                                                                                                                                                                                                                                                                                                                                                                         | Tagged with |
| ---- | --------------------------------------------------------------------------- | ------------------ | -------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------- |
| 10   | region between two curves                                                   | tag spec case      | `regionBetweenCurves.region: the default interval, one written, flipFunctions, and an extend`                                    | A region between two functions, an extend of it and an extend of its graph load, and a text beside them shows its value: nothing about the region is checked. The case loads regions and an extend and checks their properties.                                                                                                                                             |             |
| 38   | region between two curves, flipped                                          | tag spec case      | `regionBetweenCurves.region: the default interval, one written, flipFunctions, and an extend`                                    | The test at 10 with `flipFunctions` and its functions drawn flipped as curves: again only the text. The case loads a region with `flipFunctions` and checks the property.                                                                                                                                                                                                   |             |
| 66   | constrain point to region between two curves                                | tag spec case      | `regionBetweenCurves.constraint: a point is held between sin and cos over an interval from inputs`                               | A point constrained to the region between `sin(πx/4)` and `cos(πx/4)` over an interval from math inputs, dragged around and inside it, and the interval changed: its `x` is put into the interval, then its `y` between the two functions there. The case checks the same document's drags, a change of the interval and a reload.                                          |             |
| 319  | constraining to a region leaves a point with a non-numeric coordinate alone | open: another spec | `<point>`, `regionBetweenCurveXAxis.constraint: points held between y = x - 2 and the x-axis, over an interval written backward` | A point with a blank or a symbolic coordinate constrained to a `<regionBetweenCurveXAxis>` stays where it is, and is constrained once the blank is a number. The case checks the blank; the point spec doesn't state a constraint on a coordinate that isn't a number (as for `<polygon>`'s and `<polyline>`'s tests), and the cells core gives `NaN` for the symbolic one. |             |
