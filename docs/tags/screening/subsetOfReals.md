# Screening: the `<subsetOfReals>` tests

Where each of the JavaScript core's `<subsetOfReals>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in the tag spec,
[`subsetOfReals.md`](../subsetOfReals.md), or under a principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`subsetofreals.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/subsetofreals.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

Many of the tests go through a table: nine pairs of ends, each with four kinds of brackets or
inequalities, or 36 unions and intersections. A case has some of each kind.

## [`subsetofreals.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/subsetofreals.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 152 | single intervals | tag spec case | `subsetOfReals.intervals: intervals, open and closed`, `subsetOfReals.intervals: intervals to infinity, whichever the bracket`, `subsetOfReals.intervals: numbers, R and the empty set, and what is a blank` | Intervals with each kind of bracket, in order, reversed, with equal ends, infinite ends or letters. The case has a sample of them. |  |
| 302 | single intervals, display as inequality | tag spec case | `subsetOfReals.display-mode: intervals as inequalities`, `subsetOfReals.one-point: a set of one point as an inequality` | The same intervals shown as inequalities. The case has a sample of them. |  |
| 350 | single intervals, display as inequality, change variable | tag spec case | `subsetOfReals.display-mode: as inequalities in the variable it names` | The same in the variable `v`. The case has a sample of them. |  |
| 398 | single inequality | tag spec case | `subsetOfReals.inequalities: inequalities and equations` | Inequalities with one end or two, and `!=`. The case has a sample of them. |  |
| 466 | single inequality, change variable | tag spec case | `subsetOfReals.inequalities: in another variable, which it has to be written in` | The same in the variable `q`. The case has a sample of them. |  |
| 534 | single inequality, in set notation | tag spec case | `subsetOfReals.inequalities: in set notation, by its own variable` | The same in set notation, whose variable is `q` with no `variable` written. The case has a sample of them. |  |
| 602 | single equality | tag spec case | `subsetOfReals.inequalities: inequalities and equations` | `x` equal to a number, to an infinity or to a letter. |  |
| 687 | union and intersections of intervals and singletons | tag spec case | `subsetOfReals.operations: unions and intersections, simplified` | Unions and intersections in text. The case has a sample of them. |  |
| 733 | union and intersections of intervals and singletons, latex format | tag spec case | `subsetOfReals.operations: unions and intersections in LaTeX` | The same in LaTeX. The case has a sample of them. |  |
| 779 | x element of union and intersections of intervals and singletons | tag spec case | `subsetOfReals.inequalities: as the set the variable is in, or isn't in` | The same after `x elementof`. The case has a sample of them. |  |
| 825 | union and intersections of intervals and singletons contains element x | tag spec case | `subsetOfReals.inequalities: as the set the variable is in, or isn't in` | The same before `containselement x`. The case has a sample of them. |  |
| 871 | x in union and intersections of intervals and singletons, latex format | tag spec case | `subsetOfReals.inequalities: as the set the variable is in, in LaTeX` | The same after `x \in` in LaTeX. The case has a sample of them. |  |
| 917 | union and intersections of intervals and singletons ni x, latex format | tag spec case | `subsetOfReals.inequalities: as the set the variable is in, in LaTeX` | The same before `\ni x` in LaTeX. The case has a sample of them. |  |
| 963 | ands and ors with inequalities | tag spec case | `subsetOfReals.inequalities: and and or` | Inequalities joined by `and` and `or`. The case has a sample of them. |  |
| 1058 | complements of intervals and singletons | tag spec case | `subsetOfReals.operations: complements` | Complements, by `c` and by `C`, of intervals, a set of a number and a union. |  |
| 1108 | dynamic subsets | tag spec case | `subsetOfReals.display-mode: the variable, the subset and the display mode from inputs` | The variable, the subset and the display mode from inputs. |  |
| 1230 | modifying copies of subsets | tag spec case | `subsetOfReals.change: a subset typed in any form, for it, an extend of it, of its value, or one written from it` | Nine subsets, extending or written from each other, and an input bound to each, each typed into in turn. The case has four, one of each kind. The test also types an end `π`, which every input then has as `3.141592654`: whether an end keeps its exact form is stated nowhere, so the case has 3. |  |
| 1363 | union of subset with numbers | tag spec case | `subsetOfReals.operations: one made from numbers and another subset by reference` | A subset with ends from numbers, and its union with those numbers. |  |
| 1389 | point and interval properties | tag spec case | `subsetOfReals.properties: the points and intervals of the empty set, an interval, one with an isolated point, one with a gap, and R` | `points`, `pointsClosed`, `intervals` and `isolatedPoints` of five subsets. |  |
| 1518 | subsetOfRealsInput propagates its variable to an extending subsetOfReals | tag spec case | `subsetOfReals.from-input: the subset and the variable of an input` | The variable of the input, which the inequality shows. |  |
| 1548 | bindValueTo of a subsetOfRealsInput, or of its subsetValue, edits it, and an unnamed extend of it renders (#2429) | tag spec case | `subsetOfReals.from-input: a subset typed for the input, or for its subsetValue` | Subsets typed for the input and for its `subsetValue`, and extends of it. |  |
