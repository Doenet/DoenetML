# Screening: the `<legend>` tests

Where each of the JavaScript core's `<legend>` tests went, by the line it starts on, sorted into
the categories of the [README](../README.md#the-categories): a case in the tag spec,
[`legend.md`](../legend.md), or under a principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`legend.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/legend.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

Most of these tests read a legend's entries through `legendElements`, which the schema doesn't
list but which is sent to the renderer; the cases read the same entries as the legend is drawn (`renders`: each entry's swatch, label and style).

## [`legend.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/legend.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 116 | legend includes unique styles, points separate, closed path not separate | tag spec case | `legend.entries: a function, a circle and a vector are paired as lines, and a label showing points is typeset`, `legend.entries: points are paired apart from lines, even in one style`, `legend.entries: a label holding math is typeset`, `legend.unpaired-labels: labels past the objects aren't drawn, with a warning at each`, `legend.position: upper right and not boxed by default` | A function and a circle of one style share a line entry, a vector's style is the next line entry, and the points of a style are their own marker entry, whose label shows two points typeset (`$P1 and $P2`), as the first case checks with the test's objects; a label holding an `<m>` is typeset, the label past the styles isn't drawn (the case's warning at it the test doesn't check), and the legend is upper right, as the other cases check. | internal |
| 165 | displayClosedSwatches separates closed path | tag spec case | `legend.closed-swatches: a closed shape in a line's style is paired apart with displayClosedSwatches`, `legend.entries: a function, a circle and a vector are paired as lines, and a label showing points is typeset`, `legend.entries: a label holding math is typeset`, `legend.unpaired-labels: labels past the objects aren't drawn, with a warning at each`, `legend.position: upper right and not boxed by default` | The objects of the test at line 116 with `displayClosedSwatches`: the circle, in the function's style, is paired apart as a rectangle swatch, and the vector is the next line entry, as the first case checks; the points' typeset label, the `<m>` label, the unused label and the corner are the other cases'. | internal |
| 212 | legend with dynamical functions | tag spec case | `legend.unpaired-labels: entries follow the styles of objects that come and go, and a label mixing text and math is typeset`, `legend.position: a corner from a reference follows it`, `legend.unpaired-labels: a label with no object to pair with yet is an info, which stays, and is drawn once it pairs`, `legend.position: a corner from an empty input is read as not written, with an info, which stays once it has a value` | Functions from a repeat over a math input, two to a style: the entries drawn follow the number of styles up, not when a new function takes a style already there, and down again (n from 2 to 3, 4, 8 and 1), and a label mixing text and math is typeset, as the first case checks; a position from a reference follows it, the second's. The position comes from a text input left empty at the load, which the test reads as upper right: a blank reference is read as not written, the upper right, with an info at `position`, from the load (`legend.position`, as `line.label-position` has it), which the empty-input case checks (an expected failure on both cores, #4210: the JavaScript core's info is at the whole legend, and the cells core gives none). | internal |
| 369 | legend with forObject | tag spec case | `legend.for-object: a label whose forObject has an index past the end the DoenetML fixes isn't drawn, with an error at the reference, and the labels without one pair as before`, `legend.for-object: forObject chooses the object`, `legend.closed-swatches: a filled circle, with and without displayClosedSwatches`, `legend.entries: objects of one style share one entry` | Labels with `forObject` among labels without it, in styles from style definitions, with `displayClosedSwatches`. A label whose `forObject` names nothing (`$gp[$five]`, past the end) isn't drawn, with an error the test doesn't have, and the others pair as if it weren't there: the first case. | internal |
| 518 | legend elements carry both themes' colors | tag spec case | `legend.entries: a swatch carries its style's colors in both themes` | Each swatch carries the colors of its object's style in the light and the dark theme, from a style definition (INHERITANCE-1.11): a function's line, a point's marker, and a filled circle's line and fill as a rectangle swatch, as the case checks through `renders`, which compares both themes' colors. Which of the two a swatch is drawn in is the renderer's. | internal |
| 587 | legend defaults to layer 1 and an unboxed background | tag spec case | `legend.position: a legend is on layer 1 unless layer is written`, `legend.position: upper right and not boxed by default`, `legend.position: a corner and a box written` | A legend is on layer 1 and not boxed unless `layer` and `boxed` are written. |  |
| 624 | legend with forObject, use names of shadow sources | tag spec case | `legend.for-object: forObject naming an object shown again in another graph is for it there`, `legend.for-object: forObject chooses the object` | Labels whose `forObject` names points drawn again in a second graph (`$p $Q`) are for the points there, in the order the labels are written. The first case was added for this test. | internal |
