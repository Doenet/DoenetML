# Screening: the tests of click targets, what a click triggers

Where each of the JavaScript core's tests in `clickTarget.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`clickTarget.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/clickTarget.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests click texts, a number, a label and an image that a `triggerWhenObjectsClicked` names, which
no step does yet, and read `clickTarget`, which the core sends the renderer so that it draws such a
component as one a reader can click, and which no `renders` field has. The cases click points and
shapes.

## [`clickTarget.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/clickTarget.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 17 | text referenced by triggerWhenObjectsClicked is a click target | open: needs a format feature | `a click on a text, or on a bare reference`, `a renders field`, `ACTIONS-1.1: triggerWhenObjectsClicked fires when the object is clicked`, `ACTIONS-1.1: triggerWhenObjectsClicked fires only for the shape named` | A click on a text that is named, and one on a text that isn't. The cases do it with a point and with shapes. | internal |
| 67 | click targets of callAction and triggerSet | open: needs a format feature | `a click on a text, or on a bare reference`, `a renders field`, `ACTIONS-1.1: a click on a point fires a callAction and a triggerSet that name it, and a drag of it doesn't` | A `<callAction>` and a `<triggerSet>` triggered by a click on a text. The case has a point. | internal |
| 124 | triggerWith does not make a click target | open: needs a format feature | `a renders field` | A text named by `triggerWith` isn't drawn as one to click. | internal |
| 147 | a click reference that is ignored does not make a click target | open: needs a format feature | `a click on a text, or on a bare reference`, `a renders field`, `ACTIONS-1.1: with triggerWhen, triggerWith and triggerWhenObjectsClicked are ignored, each with a warning`, `ACTIONS-1.1: a button that something else triggers is not drawn, nor is an action in a triggerSet`, `triggerSet.runs-its-actions: the triggers of an action in it are ignored, so it runs only with the set` | A click reference that is ignored, on an action in a `<triggerSet>` or beside a `triggerWhen`, fires nothing, and its text isn't drawn as one to click. | internal |
| 202 | a bare reference to a click target is a click target, but an extension is not | open: needs a format feature | `a click on a text, or on a bare reference`, `a renders field`, `REFERENCES-2.3: a click on an extend doesn't fire a trigger on its source` | A click on a bare reference to a text is a click on the text, and one on its extend isn't. The case has a point's extend. | REFERENCES-2.3, internal |
| 254 | number, label, and image can be click targets | open: needs a format feature | `a click on a text, or on a bare reference`, `a renders field`, `ACTIONS-1.1` | Clicks on a number, a label and an image. | internal |
| 300 | a fixed click target does not fire | open: needs a format feature | `a click on a text, or on a bare reference`, `a renders field`, `INHERITANCE-1.1: a click on a fixed point triggers nothing` | A click on a fixed text fires nothing. The case has a point. | internal |
| 332 | an action whose component is withheld or removed does not fire, and is not a click target (#2120) | open: needs a format feature | `a click on a text, or on a bare reference`, `a renders field`, `a step that focuses a point`, `ACTIONS-1.1: an action in a case that isn't shown, or in an iteration that is gone, is triggered by nothing, and one shown again acts once` | Actions in a case not shown, and in iterations that go and come back, by a click on a point, by a `triggerWith` and as many times as there are iterations: the case. A click on a text, a focus and whether the text is drawn as one to click wait on the format. | internal |
