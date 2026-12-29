# Screening: the `<bestFitLine>` tests

Where each of the JavaScript core's `<bestFitLine>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in the tag spec,
[`bestFitLine.md`](../bestFitLine.md), or under a principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`bestfitline.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/bestfitline.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

## [`bestfitline.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/bestfitline.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 11 | fit line to 4 points | tag spec case | `bestFitLine.fit: four points, and the line as they are dragged`, `bestFitLine.fit: points written in data, with spaces or commas, and from a list and a collect` | Four points of a graph, collected, dragged one by one, and an extend of the equation. |  |
| 83 | no arguments | tag spec case | `bestFitLine.no-data: no data is an error at the tag, and the line is blank` | Nothing written: the equation is a blank. The case has an error at the tag too (DIAGNOSTICS-2.1, #5462). |  |
| 106 | fit line to 0 points | tag spec case | `bestFitLine.fit: points a button adds to a graph, collected`, `bestFitLine.no-data: a list with no points now gives a blank, and a line once a button gives it points` | A `<collect>` that finds no points: the equation is a blank. |  |
| 132 | fit line to 1 point | tag spec case | `bestFitLine.fit: one point, or points above each other, give the horizontal line at the mean of their heights` | One point, dragged. |  |
| 177 | data holds the coordinates of each point | tag spec case | `bestFitLine.properties: the equation, the slope, the intercepts, the coefficients and the data`, `bestFitLine.properties: its digits are those of its equation, its slope and its data` | `data` as the points written, with their coordinates. |  |
| 202 | fit line to 2 points, change variables | tag spec case | `bestFitLine.variables: the equation in the variables named, as its points are dragged, and in an extend's own`, `bestFitLine.fit: one point, or points above each other, give the horizontal line at the mean of their heights` | Two points with `variables="t z"`, dragged, once until one is above the other. |  |
| 268 | fit line to points of different dimensions | tag spec case | `bestFitLine.not-points: a third coordinate, a symbol too, is dropped, with a warning, as the point is dragged` | Points of two to five coordinates: the line is fitted to the first two. The case has a warning too (DIAGNOSTICS-2.1, #4072), and points of three coordinates at most: the cells core has no more (#2989). |  |
| 339 | fit line to 4 points, ignore non-numerical points | tag spec case | `bestFitLine.not-points: points with a symbol or a blank for a coordinate are left out, with a warning at data, as the others are dragged` | Points with a coordinate that is a symbol or a blank are left out, and the line is fitted to the rest as they are dragged: the case is the test's document and drags. The warning is the maintainer's (#3250, December 29); it settles #5463. |  |
| 414 | rounding | tag spec case | `bestFitLine.properties: its digits are those of its equation, its slope and its data` | The equation and the data with the default digits and with `displayDigits="5"`. |  |
