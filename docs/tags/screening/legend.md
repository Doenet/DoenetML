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

Most of these tests read a legend's entries through its private `legendElements`; the cases read
the same entries as the legend is drawn (`renders`: each entry's swatch, label and style).

## [`legend.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/legend.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 116 | legend includes unique styles, points separate, closed path not separate | tag spec case | `legend.entries: objects of one style share one entry`, `legend.entries: points are paired apart from lines, even in one style`, `legend.closed-swatches: a filled circle, with and without displayClosedSwatches`, `legend.entries: a label holding math is typeset`, `legend.entries: a label follows a reference in it`, `legend.unpaired-labels: labels past the objects aren't drawn, with a warning at each` | A function and a circle of one style share a line entry, points of a style are their own marker entry, a label showing two points and one holding math are typeset, and the label past the styles isn't drawn (the case's warning at it the test doesn't check). | internal |
| 165 | displayClosedSwatches separates closed path | tag spec case | `legend.closed-swatches: a filled circle, with and without displayClosedSwatches`, `legend.entries: points are paired apart from lines, even in one style` | The same objects with `displayClosedSwatches`: the circle is paired apart, with a rectangle swatch. | internal |
| 212 | legend with dynamical functions | tag spec case | `legend.unpaired-labels: a label with no object to pair with yet is an info, and is drawn once it pairs`, `legend.position: a corner from a reference follows it`, `legend.entries: a label holding math is typeset` | Functions from a repeat over a math input, two to a style, so that the entries drawn follow the number of styles up and down; the position from a text input, in any case; labels holding math. The cases check a label drawn once it pairs (and its info, which the test doesn't check), a position from a reference, and a typeset label. | internal |
| 369 | legend with forObject | open: unstated, checkable now | `legend.for-object`, `legend.for-object: forObject chooses the object`, `legend.closed-swatches: a filled circle, with and without displayClosedSwatches`, `legend.entries: objects of one style share one entry` | Labels with `forObject` among labels without it, in styles from style definitions, with `displayClosedSwatches` from a boolean input: the cases check forObject, the closed swatches and the pairing. A label whose `forObject` names nothing (`$gp[$five]`, past the one point of a hidden group) isn't drawn: no statement says what such a label gives. | internal |
| 518 | legend elements carry both themes' colors | open: needs a format feature | `theme`, `legend.entries` | Each swatch carries the dark theme's colors from a style definition beside the light theme's: which of the two it is drawn in depends on the theme. | internal |
| 587 | legend defaults to layer 1 and an unboxed background | open: unstated, checkable now | `legend.position: upper right and not boxed by default`, `legend.position: a corner and a box written` | A legend isn't boxed unless `boxed` is written, as the cases check, and is on layer 1 unless `layer` is written, above the objects on layer 0: a legend's layer is stated nowhere. |  |
| 624 | legend with forObject, use names of shadow sources | tag spec case | `legend.for-object: forObject naming an object shown again in another graph is for it there`, `legend.for-object: forObject chooses the object` | Labels whose `forObject` names points drawn again in a second graph (`$p $Q`) are for the points there, in the order the labels are written. The first case was added for this test. | internal |
