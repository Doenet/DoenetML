# Screening: the tests of drags of values made not fixed

Where each of the JavaScript core's tests in `fixedFalseDrags.test.ts` went, by the line it starts on,
sorted into the categories of the [README](../README.md#the-categories): a case under a principle
or in a tag spec; a principle or a tag statement with no case yet; the JavaScript core's internals;
a duplicate of another test; or open, with why. A test that checks several things is sorted by the
part least covered, and the cases that check the rest are named beside it.
`src/test/principles/screening.test.ts` checks the record against the tests and the spec files.

**Covers:**

- [`fixedFalseDrags.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/fixedFalseDrags.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here; tags written on a `describe` aren't read.

These tests are about INHERITANCE-2.3: a repeat's value and index, the numbers a sampler picks and a
sequence's entries are fixed, and `fixed="false"` on the tag, or on a group around it, lets a drag or
an entry change them. The tests run each document with a repeat made a list and left a
composite, two paths of the JavaScript core, and read which it is; the cases check what is
drawn and shown.

## [`fixedFalseDrags.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/fixedFalseDrags.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 142 | a repeatForSequence's value and index take a drag with fixed=false | principle case | `INHERITANCE-2.3: a repeatForSequence's value and index take a drag with fixed="false" on it, and what is computed from them follows`, `INHERITANCE-2.3: a repeatForSequence's value and index take a drag in a group with fixed="false"`, `INHERITANCE-2.3: a repeatForSequence's value and index are fixed: a drag moves only the coordinates that don't read them` | A `<repeatForSequence>`'s value and index, plain or through a formula or a function, take a drag with `fixed="false"` on the repeat or on a group around it, and don't without. | INHERITANCE-2.3, internal |
| 311 | a repeat's index takes a drag with fixed=false, and its value takes one as its for does | principle case | `INHERITANCE-2.3: a repeat's index takes a drag with fixed="false", and its value only where its for does` | A `<repeat>`'s index takes a drag with `fixed="false"`; its value takes one where what `for` names does. | INHERITANCE-2.3, internal |
| 362 | a written value or index stays with its iteration as the repeat changes | principle, no case yet | `REPEATS-1.3`, `REPEATS-1.3: a value or index an iteration was dragged to comes back with the iteration, through a reload`, `repeatForSequence.follows: a value the reader wrote doesn't come back when the sequence changes and changes back` | A value or index dragged stays with its iteration while the repeat shrinks and grows, which the case checks. The test also changes `from` and changes it back: the written value is dropped, then returns, and a written index stays. A value written doesn't come back once the sequence has changed, as an entry of a `<sequence>` doesn't: the second case, which reverses the test on purpose (decided by the maintainer (#3250, December 28); #5239). A written index stays with its position (REPEATS-1.3), and no case changes `from` under one. | internal |
| 458 | a written value or index is saved and read back | principle case | `SAVING-2.1: a value or index written by a drag is kept through a reload` | A value and an index dragged are kept through a reload, with `fixed="false"` on the repeat and on a group. | internal |
| 514 | a math of a repeat's value takes a value written to it with fixed=false | principle case | `INHERITANCE-2.3: a number, math or letters value takes what is typed into an input with fixed="false"` | A number typed into an input bound to a math `$v+1` in the repeat changes the value. | internal |
| 543 | a written value is dropped when the repeat's step or exclude changes, and comes back with it | principle, no case yet | `REPEATS-1.3`, `REPEATS-1.3: a value or index an iteration was dragged to comes back with the iteration, through a reload`, `repeatForSequence.follows: a value the reader wrote doesn't come back when the sequence changes and changes back` | A dragged value is dropped when the repeat's `step` or `exclude` changes, and returns when it changes back; a dragged index stays. As at 362, a value written doesn't come back once the sequence has changed, which reverses the test on purpose (decided by the maintainer (#3250, December 28); #5239), and no case changes `step` or `exclude` under a written index. | internal |
| 600 | a math or letters repeat's value takes a value written to it with fixed=false | principle case | `INHERITANCE-2.3: a number, math or letters value takes what is typed into an input with fixed="false"` | A repeat of type `math` or `letters`: what is typed into an input bound to the second iteration changes its value. |  |
| 643 | a template's own fixed does not reach the repeat's value | principle case | `INHERITANCE-2.3: fixed="false" on what a repeatForSequence repeats doesn't unfix its value` | `fixed="false"` on the point or math repeated doesn't unfix the repeat's value, and `fixed` on it holds it still in a group with `fixed="false"`. | internal |
| 707 | a coordinate reading the value and another value that takes a write takes no drag with fixed=false | principle case | `INTERACTION-1.3: a coordinate that adds a repeat's value to another number takes a drag only where the value is fixed`, `INTERACTION-1.3: a math that adds a repeat's value to another number takes what is typed only where the value is fixed` | `$v+$a` takes no drag and no entry where both could change (INTERACTION-1.3); where the repeat's value is fixed, `a` changes. | internal |
| 789 | a sampler's or sequence's value takes a drag with fixed=false | principle case | `INHERITANCE-2.3: the numbers a selectRandomNumbers, sampleRandomNumbers, selectPrimeNumbers or samplePrimeNumbers picks take a drag with fixed="false"`, `INHERITANCE-2.3: what a selectFromSequence or a select picks, and a sequence's entries, take a drag with fixed="false"`, `INHERITANCE-2.3: a sampler with fixed="false" in each iteration of a repeat takes a drag there alone` | The numbers each sampler, prime selector, `<selectFromSequence>`, `<select>` and `<sequence>` gives take a drag with `fixed="false"`, alone or two as a point's coordinates; one in a repeat changes in its iteration alone. | internal |
