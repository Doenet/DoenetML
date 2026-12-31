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

The tests click texts, a number, a label and an image that a `triggerWhenObjectsClicked` names, and
read `clickTarget`, which the core sends the renderer so that it draws such a component as one a reader
can click: the `click` step, and `renders`' `clickable`.

## [`clickTarget.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/clickTarget.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 17 | text referenced by triggerWhenObjectsClicked is a click target | principle case | `ACTIONS-1.1: a text an action names is drawn as one to click, and a click on it acts; one no action names isn't`, `ACTIONS-1.1: triggerWhenObjectsClicked fires when the object is clicked`, `ACTIONS-1.1: triggerWhenObjectsClicked fires only for the shape named` | A text an action names is drawn as one to click and acts when clicked, and one no action names isn't. | internal |
| 67 | click targets of callAction and triggerSet | principle case | `ACTIONS-1.1: a text an action names is drawn as one to click, and a click on it acts; one no action names isn't`, `ACTIONS-1.1: a click on a point fires a callAction and a triggerSet that name it, and a drag of it doesn't` | A `<triggerSet>` triggered by a click on a text: the case. A `<callAction>` is triggered by a click on a point in the other. | internal |
| 124 | triggerWith does not make a click target | principle case | `ACTIONS-1.1: a text that only a triggerWith names isn't drawn as one to click, and naming it there is an error, as it is no action or input` | A text named by `triggerWith` isn't drawn as one to click. The case also has an error at the `triggerWith`, which can't use a text (DIAGNOSTICS-2.8); neither core gives it (#5234). | internal |
| 147 | a click reference that is ignored does not make a click target | principle case | `ACTIONS-1.1: a text named only by a trigger that is ignored isn't drawn as one to click`, `ACTIONS-1.1: with triggerWhen, triggerWith and triggerWhenObjectsClicked are ignored, each with a warning`, `ACTIONS-1.1: a button that something else triggers is not drawn, nor is an action in a triggerSet`, `triggerSet.runs-its-actions: the triggers of an action in it are ignored, so it runs only with the set` | A click reference that is ignored, on an action in a `<triggerSet>` or beside a `triggerWhen`, fires nothing, and its text isn't drawn as one to click. | internal |
| 202 | a bare reference to a click target is a click target, but an extension is not | open: needs a format feature | `a click on a text, or on a bare reference`, `REFERENCES-2.3: a bare reference to a text an action names is drawn as one to click`, `REFERENCES-2.3: a text an action names is drawn as one to click, and an extend of it isn't`, `REFERENCES-2.3: a click on an extend doesn't fire a trigger on its source` | A bare reference to a text an action names is drawn as one to click, and an extend of the text isn't. A click on the reference is one on the text, which waits on the format: no step can name what it draws outside a graph. | REFERENCES-2.3, internal |
| 254 | number, label, and image can be click targets | principle case | `ACTIONS-1.1: a number and an image are drawn as ones to click too, the image when it has a short description`, `ACTIONS-1.1: a label an action names is drawn as one to click, with the warning that it labels nothing` | Clicks on a number, a label and an image, each drawn as one to click. | internal |
| 300 | a fixed click target does not fire | principle case | `INHERITANCE-1.1: a fixed text isn't drawn as one to click`, `INHERITANCE-1.1: a click on a fixed point triggers nothing` | A fixed text an action names isn't drawn as one to click; the test finds that a click on it fires nothing, which the other case checks with a point. | internal |
| 332 | an action whose component is withheld or removed does not fire, and is not a click target (#2120) | principle case | `ACTIONS-1.1: a text is drawn as one to click only while the action that names it is shown`, `ACTIONS-1.1: an action in a case that isn't shown, or in an iteration that is gone, is triggered by nothing, and one shown again acts once`, `ACTIONS-1.1: an action in a case that isn't shown is triggered by no focus, and one shown again acts once` | Actions in a case not shown, and in iterations that go and come back, by a click on a point, by a `triggerWith` and as many times as there are iterations: the second case. A text is drawn as one to click only while the action that names it is shown: the first. A focus of the point: the third. | internal |
