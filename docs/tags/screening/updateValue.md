# Screening: the `<updateValue>` tests

Where each of the JavaScript core's `<updateValue>` tests went, by the line it starts on, sorted into the
categories of the [README](../README.md#the-categories): a case in the tag spec,
[`updateValue.md`](../updateValue.md), or under a principle; a principle or a tag statement with no case yet;
the JavaScript core's internals; a duplicate of another test; or open, with why. A test that checks
several things is sorted by the part least covered, and the cases that check the rest are named
beside it. `src/test/principles/screening.test.ts` checks the record against the tests and the spec
files.

**Covers:**

- [`updateValueList.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/updateValueList.test.ts)
- [`actionReplyRendererUpdate.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/actionReplyRendererUpdate.test.ts)

The last column is the tags each test carries: the id of each statement or principle it checks,
whatever it is sorted as, and `internal` for a test that reads private state
([AGENTS.md](../../../AGENTS.md), "Tagging tests by principle"). The suite is frozen, so a test's
tags don't follow its category here.

What `updateValueList.test.ts` checks, an `<updateValue>` on a list, is stated by the principles:
ACTIONS-1.4 (a list target set as a whole, one entry, what a list refuses), ACTIONS-1.6 (a group of
one), DIAGNOSTICS-2.2 (an info where a value decides), INTERACTION-1.7 (a list input) and LISTS-2.3
(a name after a list), so its tests are sorted as their cases. Two of its refusals wait on the level
of their diagnostic (#4112, #4113). `actionReplyRendererUpdate.test.ts` checks the JavaScript core's
reply to an action, between the core and its viewer, which no document shows: its tests are all
internals. `updatevalue.test.ts` is not screened here yet.

## [`updateValueList.test.ts`](../../../packages/doenetml-worker-javascript/src/test/tagSpecific/updateValueList.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 109 | every button on ${description}, live and after a reload | principle case | `ACTIONS-1.4: newValue is split at commas and at spaces, as the list's own content is, and a reload keeps what was set`, `ACTIONS-1.4: an empty list of its own grows`, `ACTIONS-1.4: a list target is set as a whole, and can grow` | One value, two entries written with a comma and with a space, and appends with `$l, 3` and `$l 4`, on an empty list, a list of written entries and an empty `<list>`, kept through a reload and taking another count after it. The test's typed list tags (`<numberList>`) are a deprecated spelling; the cases write `<list type="number">`. | ACTIONS-1.4 |
| 151 | the first click appending to an empty list gives one entry | principle case | `ACTIONS-1.4: an empty list of its own grows` | The same document and clicks: `4`, then `4, 4`. | ACTIONS-1.4 |
| 166 | entries from references: the same count writes back, another is refused with a warning | open: pending a decision | #4112, `ACTIONS-1.4: entries from elsewhere: the same count writes each through, another count is a warning`, `ACTIONS-1.4: entries from a mix of literal pieces and references, or from components written in it, take a value of the same count through each, and refuse another`, `ACTIONS-1.4: a list of a point's coordinates takes the same count, written to the point, and refuses another` | Lists of references, of a mix, of components written in them and of `$P.xs` take the same count through each and refuse another, kept through a reload: the cases named. The test also expects an info, not a warning, for the refusal of `newValue="$refs, 3"`, whose count the DoenetML fixes: questions.md Q4. The messages' wording is Tier 3; the cases check what DIAGNOSTICS-2.3 asks them to quote. | ACTIONS-1.4 |
| 241 | a list whose whole content is one list passes the write to it | principle case | `ACTIONS-1.4: a list that is one list again passes the write to it`, `ACTIONS-1.4: an extend of a list passes the write to the list, and a reload keeps it` | A list holding one list, and an extend of a list, pass the write on, kept through a reload. | ACTIONS-1.4 |
| 272 | a sequence, a collect, a sort, a shuffle and a fixed list take no write, with a warning | principle case | `ACTIONS-1.4: a sort takes no write: a warning at load`, `ACTIONS-1.4: a sequence, a collect, a shuffle, a fixed list, a list of a sequence and a list of a fixed list take no write` | Each refuses the write with a warning. The cases give the warning at load (ACTIONS-1.2), which the JavaScript core gives only on the click (#3178); the test reads it after the clicks. | ACTIONS-1.4 |
| 322 | more entries than maxNumber are refused, with a warning | principle case | `ACTIONS-1.4: past a maxNumber the DoenetML writes, a write is refused with a warning, and a shorter one is taken` | Three entries past `maxNumber="2"` are refused with a warning; one is taken. | ACTIONS-1.4 |
| 345 | an entry that can't be written refuses the whole write, never half of it, also from a bound mathInput list | principle case | `ACTIONS-1.4: an entry from a fixed component, a sequence or a point fixed in place refuses the whole write, from an input too; one from a sequence written fixed="false", or from a math fixed in place, takes it` | The same lists (a fixed math, a sequence, a literal with a fixed math, a point fixed in place), refused whole with a warning each, the bound list input snapping back with no new diagnostic (INTERACTION-1.7), and a `fixed="false"` sequence and a math with `fixLocation` taking the write. | INTERACTION-1.7, ACTIONS-1.4 |
| 414 | a list showing a fixed list says so, not that it is fixed itself | principle case | `ACTIONS-1.4: a sequence, a collect, a shuffle, a fixed list, a list of a sequence and a list of a fixed list take no write` | A list whose content is a fixed list refuses the write, with a warning. That the message says "its content is another list, which is fixed" is its wording, Tier 3. |  |
| 426 | the warning says entry, not entries, for one | principle case | `ACTIONS-1.4: past a maxNumber the DoenetML writes, a write is refused with a warning, and a shorter one is taken`, `ACTIONS-1.4: entries from a mix of literal pieces and references, or from components written in it, take a value of the same count through each, and refuse another` | A refusal past `maxNumber` and of another count of entries from elsewhere, each a warning quoting the target; "entry" for one is the message's wording, Tier 3, which no case checks. |  |
| 442 | each type of list reads newValue as a list of its entries | principle case | `ACTIONS-1.4: each type of list reads newValue as a list of its entries, kept through a reload`, `LISTS-2.3: an index then a name reaches into an item` | A math, text, boolean and point list each read `newValue` as entries of its type, counted, kept through a reload; the test's `$pl[2].x` of the point list is the reading LISTS-2.3's case checks. |  |
| 484 | to append to a list of references, target a list of its own written in it, untyped (ACTIONS-1.4's idiom) | principle case | `ACTIONS-1.4: to add to entries from elsewhere, set a list of its own written in it`, `ACTIONS-1.4: a list target is set as a whole, and can grow` | Appending through a list of its own written in a list of references, twice; the reload is the second case's. | ACTIONS-1.4 |
| 508 | to append to a list of references, target a list of its own written in it, with type | principle case | `ACTIONS-1.4: to add to entries from elsewhere, set a list of its own written in it`, `ACTIONS-1.4: a list target is set as a whole, and can grow` | The same, both lists typed `text`. | ACTIONS-1.4 |
| 530 | the examples of the reference page: append, clear, and append through a list of its own | principle case | `ACTIONS-1.4: an empty list of its own grows`, `ACTIONS-1.4: one entry is one target`, `ACTIONS-1.4: a list emptied as a whole`, `ACTIONS-1.4: to add to entries from elsewhere, set a list of its own written in it` | Append, set one entry, clear, and append through a list of its own: each a case. | ACTIONS-1.4 |
| 558 | an index past the end of what the target has now changes nothing, and says so | open: pending a decision | #4113, `DIAGNOSTICS-2.2: an updateValue on an entry past the end of a list that can grow changes nothing, with an info, and sets the entry once it is there` | `$scores[1]` of an empty list and `$two[3]` of a list of two, both of their own, are an info and set the entry once it is there: the case. The test also expects an info for `$P.xs[3]` of a two-dimensional point, whose dimension the DoenetML fixes (INTERACTION-1.6): questions.md Q5. | DIAGNOSTICS-2.2 |
| 594 | a refusal for a fixed that comes from a value is an info | principle case | `DIAGNOSTICS-2.2: a list write refused by a fixed a value decides is an info, and by a fixed the DoenetML writes a warning, whatever a value fixes around it` | A list fixed by a value, through a group, through its content or an entry (a math fixed, a point fixed in place, by a value): an info; one written `fixed`, inside a group fixed by a value too, a fixed list of points, or a list of a math written `fixed` beside one a false value would fix: a warning. The test's `<pointList>`s are the case's `<list type="point">`. | DIAGNOSTICS-2.2 |
| 645 | a bound mathInput list follows the update | principle case | `ACTIONS-1.4: a list input bound to a list shows what an updateValue sets it to, and what is typed in it is appended to` | The input shows what the update set, takes what is typed, and the append adds to that. The case binds with `bindValueTo` (the test writes the list as the input's content, the cells core's #3610). |  |
| 663 | a group holding one list stands for it | principle case | `ACTIONS-1.6: a group holding one list stands for the list` | A group of one list as the target sets the list. The case's `newValue` is literal: the test's `$l 3` reads the list by name. |  |
| 674 | a property after the whole list is the list's own, not each entry's | principle case | `ACTIONS-1.4: a property after an entry of a list is a target, and after the whole list names nothing` | `$pl.x` names nothing: an error at load, and the click changes nothing; `$pts[2].x` sets the entry. | LISTS-2.3 |
| 696 | a point list written as a whole keeps every coordinate, from a mathInput list too | principle case | `INTERACTION-1.7: a list of points of its own takes points of any dimension from a list input` | A list of points of its own takes `(1,2), (3,4,5)` from a list input, the third coordinate kept. |  |
| 707 | one entry is still one target | principle case | `ACTIONS-1.4: one entry is one target`, `ACTIONS-1.4: a property after an entry of a list is a target, and after the whole list names nothing` | `$myList[2]` sets the entry; `$pl[2].x` sets the entry's coordinate. | ACTIONS-1.4 |

## [`actionReplyRendererUpdate.test.ts`](../../../packages/doenetml-worker-javascript/src/test/utils/actionReplyRendererUpdate.test.ts)

| Line | Test | Sorted as | Where | Why | Tagged with |
| ---- | ---- | --------- | ----- | --- | ----------- |
| 39 | says so for a keystroke, whose batch carries its id | JavaScript internals |  | The JavaScript core's reply to an action (`rendererUpdateSent`) and its renderer batch, between the core and its viewer: nothing a document shows. | internal |
| 58 | says not for an action that sends no batch | JavaScript internals |  | The same reply, for an action that changes nothing drawn. | internal |
| 78 | says not for an action the component does not have | JavaScript internals |  | The same reply, for an unknown action. | internal |
| 90 | forgets the action once it has replied | JavaScript internals |  | The core's bookkeeping of the actions it has replied to. | internal |
| 106 | leaves a reply to an action sent without an id as it was | JavaScript internals |  | The reply to an action sent with no id. | internal |
