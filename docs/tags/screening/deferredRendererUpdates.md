# Screening: when the JavaScript core sends its renderers what changed

Where each of the JavaScript core's tests in `deferredRendererUpdates.test.ts` went, by the line it starts
on, sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals; a
duplicate of another test; or open, with why. A test that checks several things is sorted by the part
least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`deferredRendererUpdates.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/deferredRendererUpdates.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

The tests check when each change is sent: what a reader is looking at first, what is off the
graph or scrolled away a moment later. Which goes first, and in how many batches, is how the
JavaScript core keeps a drag smooth; no spec states it, and a case can't tell, since it reads the
document once everything has been sent. What a reader relies on is that everything has
changed by then, which the cases named check.

## [`deferredRendererUpdates.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/deferredRendererUpdates.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 261 | a transient move sends its graph at once, and defers what is off it | JavaScript internals | `VALUES-1.1: points stacked by the rank of their x stack again as one is dragged, and the mean of them follows` | What is sent at each step of a drag, and what once it stops. That the points stack again and their mean follows is the case's. | internal |
| 317 | successive drag steps coalesce into one deferred batch | JavaScript internals | `VALUES-1.1: points stacked by the rank of their x stack again as one is dragged, and the mean of them follows` | Several steps of a drag send what is off the graph once. | internal |
| 355 | a second graph that is %s follows the drag accordingly | JavaScript internals | `VALUES-1.1: a drag reaches what reads the point, in another graph, in the graph around its own and in a paragraph` | When a second graph is sent, by whether it is in view. That its point follows is the case's. | internal |
| 412 | a visible document or paragraph does not pull its contents into the drag step | JavaScript internals | `VALUES-1.1: a drag reaches what reads the point, in another graph, in the graph around its own and in a paragraph` | The same for a paragraph in view. That it follows is the case's. | internal |
| 451 | a drag in a graph nested inside another sends the outer graph at once | JavaScript internals | `VALUES-1.1: a drag reaches what reads the point, in another graph, in the graph around its own and in a paragraph` | A graph around the one dragged in is sent at each step. That its point follows is the case's. | internal |
| 480 | a non-transient move sends everything at once | JavaScript internals |  | A move that is not part of a drag is sent at once. | internal |
| 501 | the commit ending a drag flushes what the drag deferred | JavaScript internals |  | The end of a drag sends what was held back. | internal |
| 538 | a deferred drag still leaves the renderer state correct | principle case | `VALUES-1.1: points stacked by the rank of their x stack again as one is dragged, and the mean of them follows` | Once a drag stops, every point is drawn where its value is: the test's document, with the point dragged below the others, as in the case. | internal |
| 581 | a drag that %s rendered components leaves the same tree as an undeferred move | principle case | `REPEATS-1.3: a point dragged in a graph changes how many iterations a repeat has, in the graph and below it, through a reload` | A drag that takes iterations of a repeat away or adds them, below the graph, leaves what a move all at once does: the test's document. | internal |
| 634 | a drag that %s rendered components on the graph lands with the drag step | principle case | `REPEATS-1.3: a point dragged in a graph changes how many iterations a repeat has, in the graph and below it, through a reload` | The same with the iterations in the graph: the test's document. That they are sent with the drag's step is internal. | internal |
| 710 | a core terminated mid-drag sends nothing more | JavaScript internals |  | A document closed during a drag is sent nothing more. | internal |
| 750 | a keystroke in a %s sends what reads it in the same batch | JavaScript internals | `INTERACTION-1.8: what reads immediateValue follows each keystroke`, `mathInput.value: what is typed and not entered is the immediate value, not the value` | What reads an input as it is typed into is sent with it. That it follows is the cases'. | internal |
| 820 | a keystroke sends what is on screen at once and the rest when idle | JavaScript internals | `INTERACTION-1.8: what reads immediateValue follows each keystroke` | What is scrolled away is sent once the core is idle. | internal |
| 869 | an offscreen paragraph inside a visible section waits too | JavaScript internals |  | The same for a paragraph scrolled away in a section in view. | internal |
| 899 | a block near the viewport counts as on screen | JavaScript internals |  | What is near the view counts as in view. | internal |
| 922 | what scrolls into view goes out before the rest of the idle lane | JavaScript internals |  | What scrolls into view is sent before the rest. | internal |
| 953 | the idle lane waits while core is busy | JavaScript internals |  | What is held back waits while the core works. | internal |
| 982 | a drag holds the idle lane until it settles | JavaScript internals |  | It waits for a drag to stop. | internal |
| 1010 | flushing pending renderers sends everything held back | JavaScript internals |  | All of it can be sent at once. | internal |
| 1039 | a save that includes renderer state sends what was held back first | open: another spec | `how a document reports its state to its host` | The state a host is sent, when it holds what is drawn, holds what was held back too, as at the last keystroke. That it goes to the renderer first is internal. | internal |
| 1077 | a report from a block that no longer exists forgets it | JavaScript internals |  | The core's record of what is in view, for a component that is gone. | internal |
| 1171 | the idle lane sends its next chunk only once the viewer has drawn the last | JavaScript internals |  | The next part is sent once the viewer has drawn the last. | internal |
| 1203 | the idle lane goes on without a viewer that never answers | JavaScript internals |  | It is sent, too, when the viewer never answers. | internal |
| 1228 | an update arriving while the idle lane waits for the viewer is sent at once | JavaScript internals |  | A keystroke is sent at once while the core waits for the viewer. | internal |
| 1265 | a core terminated with the idle lane pending sends nothing more | JavaScript internals |  | A document closed with something held back is sent nothing more. | internal |
| 1290 | a move that %s offscreen rendered components leaves the same tree as an undeferred move | principle case | `REPEATS-1.3: a point dragged in a graph changes how many iterations a repeat has, in the graph and below it, through a reload` | The same as at line 581, with the iterations scrolled away, and a move that is no drag. What is drawn at the end is the case's. | internal |
