# Screening: the tests of the properties every component has

Where each of the JavaScript core's tests in `baseComponentProperties.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`baseComponentProperties.test.ts`](../../../packages/doenetml-worker-javascript/src/test/baseComponent/baseComponentProperties.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests change `fixed`, `disabled` and `hidden` as the document runs, with a button or an input bound
to them.

## [`baseComponentProperties.test.ts`](../../../packages/doenetml-worker-javascript/src/test/baseComponent/baseComponentProperties.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 122 | change the fixed attribute even when fixed | principle case | `INHERITANCE-1.5: a change to a graph's fixed holds and frees the point that writes none, and a change to a point's own is kept whatever the graph's becomes`, `INHERITANCE-1.1: fixed itself takes a change, and then the point drags` | A point fixed and freed by buttons. The cases bind a boolean input. | INHERITANCE-1.1 |
| 141 | change the fixed attribute even when fixed, have attribute | principle case | `INHERITANCE-1.5: a change to a graph's fixed holds and frees the point that writes none, and a change to a point's own is kept whatever the graph's becomes` | The same with `fixed="false"` written on it: the case's `B`. | INHERITANCE-1.1 |
| 160 | change the fixed attribute even when fixed, start out fixed | principle case | `INHERITANCE-1.1: fixed itself takes a change, and then the point drags` | The same with `fixed` written on it. | INHERITANCE-1.1 |
| 179 | can override fixed of parent | principle case | `INHERITANCE-1.5: a change to a graph's fixed holds and frees the point that writes none, and a change to a point's own is kept whatever the graph's becomes` | The same graph and points, and most of the same changes. | INHERITANCE-1.5 |
| 387 | fixed propagates to shadow even if essential | principle case | `INHERITANCE-1.6: a point fixed and freed as the document runs holds and frees its extend, one written fixed="false" too, and an extend of an input a group fixes takes no typing`, `INHERITANCE-1.6: fixed="false" on an extend can't unfix its source, and it reports true` | Extends of points fixed and freed by inputs. The test has an extend written `fixed="false"` report `false` while its source is fixed; reversed on purpose: it reports `true`, as nothing can move it (#3204). |  |
| 689 | an extend of a component fixed by its graph or group is fixed, even where its own graph sets fixed false | principle case | `INHERITANCE-1.6: an extend of a point fixed by its graph is fixed elsewhere`, `INHERITANCE-1.6: fixed="false" on a graph doesn't unfix an extend in it of a point fixed by its own graph, and unfixes a copy`, `INHERITANCE-1.6: a point fixed and freed as the document runs holds and frees its extend, one written fixed="false" too, and an extend of an input a group fixes takes no typing` | An extend of a point fixed by its graph, in a graph with `fixed="false"` too, and of an input fixed by its group. | INHERITANCE-1.6 |
| 735 | change disabled, inverse direction | principle case | `INHERITANCE-1.4: a reader's change to disabled is the input's own, beats its container's either way, and reaches the extends that don't write their own` | An input disabled and enabled by buttons. The case binds a boolean input. | INHERITANCE-1.4 |
| 806 | can override disabled of parent | principle case | `INHERITANCE-1.4: a reader's change to disabled is the input's own, beats its container's either way, and reaches the extends that don't write their own` | The same section and inputs, and most of the same changes. | INHERITANCE-1.5 |
| 1029 | disabled propagates to shadow even if essential | principle case | `INHERITANCE-1.4: a reader's change to disabled is the input's own, beats its container's either way, and reaches the extends that don't write their own`, `INHERITANCE-2.4: disabled="false" on an extend of a disabled input decides`, `INHERITANCE-2.4: an input disabled as the document runs disables its extend, not one written disabled="false"` | The extends of inputs disabled and enabled as the document runs, and extends that write their own. |  |
| 1150 | change hidden, inverse direction | principle case | `INHERITANCE-1.12: a button that changes an input's hidden hides it and shows it again, the entry kept, through a reload` | The same buttons and entries. |  |
| 1208 | accept permid attribute | open: unstated, checkable now |  | `permid` is an attribute kept for compatibility, which does nothing and isn't in the schema; the test reads it back. inheritance.md lists the test in its Tier 3, as of the JavaScript core's internals. The cells core refuses it. The maintainer left it unspecified. |  |
