# Screening: the `<booleanInput>` tests

Where each of the JavaScript core's `<booleanInput>` tests went, by the line it starts on, sorted
into the categories of the [README](../README.md#the-categories): a case in the tag spec,
[`booleanInput.md`](../booleanInput.md), or under a principle; a principle or a tag statement with
no case yet; the JavaScript core's internals; a duplicate of another test; or open, with why. A test
that checks several things is sorted by the part least covered, and the cases that check the rest
are named beside it. `src/test/principles/screening.test.ts` checks the record against the tests
and the spec files.

**Covers:**

- [`booleaninput.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/booleaninput.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

What every input shares, its binding, `valueChanged`, its label and `disabled`, is stated by the
principles (INTERACTION-1.1, INTERACTION-1.8, INHERITANCE-1.9, INHERITANCE-1.4), and most of these
tests are sorted as their cases.

Not covered: [`booleanlist.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/booleanlist.test.ts)
is `<booleanList>`'s, and
[`boolean.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/boolean.test.ts)
`<boolean>`'s.

## [`booleaninput.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/booleaninput.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 21 | single boolean input | tag spec case | `booleanInput.value: a boolean input starts unchecked, or checked with prefill, and holds what the reader checks`, `INHERITANCE-1.9: an input's label is its label child, or its name with labelIsName, and an extend shows its source's` | A boolean input, unchecked at first, checked and unchecked, and booleans made from it by `extend`, which the first case checks with references to it; its label from a `<label>` child, which the second checks. |  |
| 81 | single boolean input, starts checked | tag spec case | `booleanInput.value: a boolean input starts unchecked, or checked with prefill, and holds what the reader checks` | A boolean input with `prefill="true"` starts checked, and is unchecked and checked again. |  |
| 126 | copied boolean input | tag spec case | `booleanInput.properties: the value is the boolean, the text its word, and prefill stays what was written`, `INTERACTION-1.1: a text input and a boolean input bound by a child or by bindValueTo, and an extend of each`, `INHERITANCE-1.9: an input's label is its label child, or its name with labelIsName, and an extend shows its source's` | A boolean input, an extend of it and a boolean made from it: checking either input changes all three, which the second case checks; the extend shows its source's label, which the third checks; and each one's `text` is its word, which the first checks. The test also reads each one's `componentType`, which isn't public. |  |
| 252 | downstream from booleanInput | principle case | `INTERACTION-1.1: a text input and a boolean input bound by a child or by bindValueTo, and an extend of each` | A boolean input bound to a boolean by `bindValueTo`: it shows the boolean, and checking it changes it and what is made from it. |  |
| 298 | downstream from booleanInput, prefill ignored | principle case | `INTERACTION-1.1: a bound text input's or boolean input's prefill isn't used` | A boolean input bound by `bindValueTo` shows the boolean, not its `prefill`. |  |
| 336 | downstream from booleanInput, values revert if not updatable | principle case | `INTERACTION-2.2: two changeable booleans under xor don't run backward: a warning, and the input snaps back`, `VALUES-1.4: a text in a boolean is a type mix; a comparison decides one` | A boolean input bound by `bindValueTo` to a boolean whose content is texts, `false`, snaps back when checked: a boolean that takes no change snaps back, which the first case checks with a condition. Texts in a boolean are a type mix, `false` with a warning (VALUES-1.4), and the binding can never write, a warning at the input (INTERACTION-1.1, #3178): the test reads neither. |  |
| 368 | downstream from booleanInput via child | principle case | `INTERACTION-1.1: a text input and a boolean input bound by a child or by bindValueTo, and an extend of each` | The test at line 252 with a reference child. |  |
| 414 | downstream from booleanInput via child, prefill ignored | principle case | `INTERACTION-1.1: a bound text input's or boolean input's prefill isn't used` | The test at line 298 with a reference child. |  |
| 452 | downstream from booleanInput via child, values revert if not updatable | principle case | `INTERACTION-2.2: two changeable booleans under xor don't run backward: a warning, and the input snaps back` | The test at line 336 with a reference child. |  |
| 484 | downstream from booleanInput via child, bindValueTo ignored | principle case | `INTERACTION-1.1: a reference child comes before bindValueTo on a text input and a boolean input` | A boolean input with a reference child and `bindValueTo`: it shows and changes the child's boolean, and the other stays. |  |
| 539 | chain update off booleanInput | principle case | `ACTIONS-1.1: triggerWith naming a boolean input fires each time it changes, not when set to the value it has` | An `<updateValue>` with `triggerWith` naming a boolean input acts each time it is checked or unchecked, as decided on #3619. |  |
| 574 | boolean input with math in label | open: unstated, checkable now | `INHERITANCE-1.9`, `booleanInput.label-position: the label is after the box unless labelPosition places it, in any letter case` | A label with a math in it, which the case checks as drawn, hidden and shown by an `<updateValue>` of its `hide`. That a hidden label leaves the input's `label` empty is stated nowhere; what the input `renders` can check it. |  |
| 609 | boolean input with labelIsName | principle case | `INHERITANCE-1.9: labelIsName splits a name into words as camel case is, and at an underscore` | `labelIsName` on an input named `AnInput` gives the label `An Input`: the name split into words, as decided on #3621. The cells core has no `label` property from `labelIsName` (#2984). |  |
| 624 | boolean input in graph | tag spec case | `graph.anchor: an input placed at an anchor is dragged by it, and follows the position given`, `graph.anchor: an anchor, a position and the settings that hold a text, from inputs, and an anchor and draggable changed by inputs bound to them`, `graph.anchor: a text held by fixLocation or fixed follows the input its anchor is written from, and refuses one bound to it`, `graph.anchor: an input's and a button's disabled may change where they are held by fixLocation, not by fixed` | A boolean input in a graph: its anchor, `positionFromAnchor` (set through a choice input), `draggable`, `disabled`, `fixed` and `fixLocation`, and a drag of it (`test_in_graph`). The settings from inputs are checked for a text, and `disabled` for a text input and a button; an input takes the same attributes. |  |
| 636 | valueChanged | principle case | `INTERACTION-1.8: only the input the reader entered a value in is marked changed, not one written back to, nor an updateValue's target`, `INTERACTION-1.8: valueChanged and immediateValueChanged say whether the reader entered or typed` | `valueChanged` of four boolean inputs, two bound to the others, as each is checked, and after a new load, which the cases check. The decision on #3617 went against the test: checking a bound input marks only that input, so the input it is bound to isn't marked (the test has `bi1` and `bi2` marked when `bi3` and `bi4` are checked). The cells core marks none (#3612). |  |
| 859 | accessibility diagnostics if no short description or label | principle case | `DIAGNOSTICS-1.3: an input with no short description and no label is reported; a short description, a label or labelIsName with a name names it` | A boolean input with neither a short description nor a label, or with `labelIsName` and no name, gets a level-1 accessibility diagnostic at `<booleanInput`; one with either, or `labelIsName` with a name, gets none. | |
| 894 | with description | JavaScript internals |  | The order its children are drawn in (`childIndicesToRender`) and its active children: private state. | internal |
| 924 | focused state variable | open: another spec | `focused` | `focused` follows the input's focus. No step focuses an input, and no principle states what focus does on every input yet. |  |
