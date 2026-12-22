# Screening: the `<triggerSet>` tests

Where each of the JavaScript core's `<triggerSet>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in the tag spec,
[`triggerSet.md`](../triggerSet.md), or under a principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`triggerset.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/triggerset.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

Much of what these tests check is what every action does, stated by ACTIONS (when an action acts,
the order a set's actions and what is chained to it run in) and INHERITANCE-1.9 (a button's label),
and those tests are sorted as their cases; `triggerSet.md` states what is the set's own: that its
actions run only with it, and which of them a `disabled` stops. A focus of a point has
no step yet: that test is open, naming the format feature. That
`triggerWhen` overrides the triggers beside it, with a warning at each (#4114), is ACTIONS-1.1's.

## [`triggerset.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/triggerset.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 174 | triggerSet | tag spec case | `triggerSet.runs-its-actions: a click runs every action in it, in the order written, and its actions are not buttons of their own`, `callAction.add-children: each click adds the callAction's children after the target's own, an extend of the target shows them, and a reload keeps them`, `sampleRandomNumbers.resample: a resample draws again from the same distribution, and only the sampler resampled (ten draws of each count distribution and five from a continuous range, compared together, so a repeat by chance is negligible)` | One click flips a boolean, adds to a text, adds to a number, resamples and adds a point, three times; the actions inside aren't buttons. | ACTIONS-2.1, internal |
| 210 | triggerSet and chain to updateValue and call action | principle case | `ACTIONS-2.1: what is chained to a triggerSet runs after all its actions, what is chained to that runs after it, and a triggerSet chained to two actions runs after each`, `callAction.add-children: each click adds the callAction's children after the target's own, an extend of the target shows them, and a reload keeps them` | An `updateValue` and an `addChildren` chained to a triggerSet run after it. | internal |
| 247 | triggerSet and chain to triggerSet | principle case | `ACTIONS-2.1: what is chained to a triggerSet runs after all its actions, what is chained to that runs after it, and a triggerSet chained to two actions runs after each`, `callAction.add-children: each click adds the callAction's children after the target's own, an extend of the target shows them, and a reload keeps them` | A triggerSet chained to a triggerSet runs its actions after it. | internal |
| 288 | triggerSet and chain multiple sources to triggerSet | principle case | `ACTIONS-2.1: what is chained to a triggerSet runs after all its actions, what is chained to that runs after it, and a triggerSet chained to two actions runs after each` | A triggerSet chained to a triggerSet and an updateValue runs after either, the other's values unchanged. | internal |
| 407 | triggerSet based on trigger | principle case | `ACTIONS-1.1: a callAction's and a triggerSet's triggerWhen fire on each change to true, as a point is dragged in and out of a quadrant, and what is chained to the callAction follows it` | A triggerSet's `triggerWhen` on a point's quadrant fires each time it becomes true. | ACTIONS-1.1 |
| 608 | triggerSet triggered when click | principle case | `ACTIONS-1.1: a click on a point fires a callAction and a triggerSet that name it, and a drag of it doesn't` | A click on the point runs the triggerSet; a drag doesn't. | ACTIONS-1.1 |
| 756 | triggerSet triggered when object focused | open: needs a format feature | `a step that focuses a point` | `triggerWhenObjectsFocused` on a triggerSet. | ACTIONS-1.1 |
| 904 | triggerWhen supersedes chaining for triggerSet | principle case | `ACTIONS-1.1: an action with triggerWhen fires on it alone, not on the triggerWith written beside it` | A triggerSet with both `triggerWith` and `triggerWhen` fires only on `triggerWhen` (ACTIONS-1.1). The case also checks the warning at the overridden `triggerWith` (DIAGNOSTICS-2.8), which neither core gives (#4114) and the test doesn't check. |  |
| 1133 | triggerSet supersedes triggerWhen for updateValue and callAction children | tag spec case | `triggerSet.runs-its-actions: the triggers of an action in it are ignored, so it runs only with the set`, `callAction.add-children: each click adds the callAction's children after the target's own, an extend of the target shows them, and a reload keeps them` | An action in a triggerSet ignores its own `triggerWhen` and runs only with the set. The test's `callAction`s inside are a `resample` and an `addChildren`; the case's run an `updateValue`, whose result needs no draw. | internal |
| 1483 | triggerSet supersedes chaining for updateValue children | tag spec case | `triggerSet.runs-its-actions: the triggers of an action in it are ignored, so it runs only with the set` | An action in a triggerSet, an `updateValue` or a `callAction`, ignores its own `triggerWith`. | internal |
| 1783 | triggerSet with math in label | principle case | `INHERITANCE-1.9: a button's label is its label child, or its name with labelIsName` | A label holding math, shown with it. The test reads the label's LaTeX (`\frac`); the case reads what the button shows. |  |
| 1806 | triggerSet with label is name | principle case | `INHERITANCE-1.9: a button's label is its label child, or its name with labelIsName` | `labelIsName` on `trigger-me` labels it `trigger me`; the case's `go_now` is split at `_` as `-` is. |  |
| 1824 | triggerSet in graph | tag spec case | `graph.anchor: a button placed at an anchor is dragged by it`, `graph.anchor: an anchor, a position and the settings that hold a text, from inputs, and an anchor and draggable changed by inputs bound to them`, `graph.anchor: a text held by fixLocation or fixed follows the input its anchor is written from, and refuses one bound to it`, `graph.anchor: an input's and a button's disabled may change where they are held by fixLocation, not by fixed` | A triggerSet in a graph: its anchor, `positionFromAnchor`, `draggable`, `disabled`, `fixed` and `fixLocation`, and a drag of it (`test_in_graph`). The settings from inputs are checked for a text, and `disabled` for a text input and a button; a button takes the same attributes. |  |
| 1849 | buttons can be styled | JavaScript internals |  | Reads `selectedStyle.fillColor`, a state variable the schema doesn't list. | internal |
| 1873 | a disabled triggerSet runs none of its children, and a disabled child is skipped | tag spec case | `triggerSet.disabled: a disabled set runs none of its actions by a click, any trigger or a callAction, and a disabled action in it is skipped` | Disabled, the set runs none of its actions on a click or `triggerWhen`, nor what is chained to it; enabled, a disabled action in it is skipped. | ACTIONS-1.1 |
| 1971 | a triggerSet decides which children are disabled before running any | tag spec case | `triggerSet.disabled: which actions are disabled is decided before any runs, so a click that disables the set or one of them still runs them all` | The same document and two clicks. |  |
| 2025 | a disabled triggerSet does not run when triggered by triggerWith, a click, a focus or a callAction | open: needs a format feature | `a step that focuses a point`, `triggerSet.disabled: a disabled set runs none of its actions by a click, any trigger or a callAction, and a disabled action in it is skipped` | Disabled, a triggerSet runs by no `triggerWith`, click on a point, focus of one or `<callAction actionName="triggerActions">`; enabled, by each: the case, but for the focus. | ACTIONS-1.1 |
