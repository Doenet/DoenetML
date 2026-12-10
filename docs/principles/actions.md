# Actions

`<updateValue>`, `<callAction>` and triggers: when an action acts, and what it changes.

Part of the [DoenetML principles](README.md). `ACTIONS-1.n` are Tier 1, author guarantees;
`ACTIONS-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Paths: `T/` is `packages/doenetml-worker-javascript/src/test/` and `W/` is
`packages/doenetml-worker-javascript/src/`.

---

### ACTIONS-1.1: an action acts when clicked or triggered, unless it is disabled
`<updateValue>`, `<callAction>` and `<triggerSet>` act when clicked, or when triggered in one of
these ways:
- `triggerWhen`, which fires on a false→true *change* only, never at load;
- `triggerWith="$other"`, which follows another action;
- `triggerWhenObjectsClicked` or `triggerWhenObjectsFocused`.

`disabled`, including an inherited one, stops all of these and stops anything chained to them
(#2315).

**An action withheld from what is shown does not act** (#2529, closing #2120): one in a case not
shown, or in a repeat iteration that was removed, doesn't fire through `triggerWith`,
`triggerWhenObjectsClicked` or `triggerWhenObjectsFocused`, and a reference to it is not a click
target. It fires again once shown. This is SAVING-1.1's "withheld content acts as missing" (D40).

Evidence:
- `T/tagSpecific/updatevalue.test.ts:1223-3817`;
- `callAction.test.ts:839-2694`;
- `triggerset.test.ts:380-1912`.

### ACTIONS-1.2: `newValue` is evaluated when the action runs, and changes its target as an input would
The same rules as INTERACTION-1.3 apply. `<updateValue target="$m" newValue="25"/>`, where `m` is `$n^2`,
silently does nothing. A counter `newValue="$n+1"` clicked twice and then reloaded shows 3
(**[probe]**).

Evidence: `T/tagSpecific/updatevalue.test.ts:272-400`, `:3404`, `:3455`, `:3512`.

### ACTIONS-1.3: `newValue` is read as the target's type
An `<updateValue>` sets its target to `newValue`, read as the target's type. The type is decided at
load, as for any reference (TYPES-1.1): a bare `$b` is b's tag, an input is what it holds, and a
property has its type. Authors don't write `type`.

```xml
<boolean name="b">false</boolean>
<updateValue target="$b" newValue="true"/>       <!-- b becomes true -->
<textInput name="ti" prefill="hi"/>
<updateValue target="$ti" newValue="bye now"/>   <!-- ti becomes "bye now" -->
```

- A `newValue` of a related type converts as REFERENCES-2.2 allows (a math into a text target writes its
  text). Booleans and numbers stay apart (D47): `newValue="true"` on a number target is a type
  mix, with a warning.
- Targets of more than one type are an error at load: `newValue` is one value, read one way.
- A written `type` that agrees with the target is allowed but unneeded. One that disagrees is an
  error at load naming the target's type.
- An update that can't be applied is reported, never silent, and never throws.

**Done by #2703** (closing #2607): the target's type is decided at load and written as the
`type` the sugar reads; a disagreeing `type` is **`doenet-e0096`** (ignored), targets of more than
one type **`doenet-e0097`** (nothing changes), and `newValue="true"` on a number or math target is
the boolean–number mix `w0203`, a blank. **Left** (#2706): a target the pass doesn't read (a
`<collect>`, a `<sequence>`, a wrapper made by `extend`/`copy`) still reads `newValue` as a math
or the written `type`; a `<choiceInput>` target is ignored (`w0044`). **Decided** (December 2026,
#2706 item 2): an input stands for what it holds (REFERENCES-1.3), so `newValue` is read as a text and
selects the choice with that text, as a reader clicking it would; a text matching no choice is a
warning naming the choices, and nothing changes; with `selectMultiple`, `newValue` is a list of
texts (D85). A `fixed` target is still refused silently (#2693).

**A list target** (decided December 2026, D85, #2689): a list is one target, set as a whole, with
`newValue` read as a list of its entry type (`newValue="$l 4"` appends 4). The number of entries
can change when they are the list's own (literal pieces, or none). When entries come from
elsewhere (`<list>$a $b</list>`, `$P.xs`, a mix), the same count writes each entry through its
reference and another count is refused with a warning (also for components written in it, and a
`<sort>` or `<shuffle>` takes no write); a list whose whole content is one list, or an extend of
one, passes the write to that list, whose rule decides (D85 item 7); past `maxNumber` an edit
snaps back (item 8); to append there, write a list of its own
as an entry (`<list name="l">$a $b <list name="l2"/></list>`) and target `$l2`. A bound
`<mathInput list>` writes the same way, snapping back where the action would warn (INTERACTION-1.1).
**Today** a list target is as many targets as it has entries, the D41 reading D59 reverted
(LISTS-2.3): `newValue` is written to each entry, so an empty `<numberList>` gives only `w0043` and
no list can change its count. **A list's own actions** (decided December 2026, #2690; lower priority): `append` and `prepend`
(each taking a list of the entry type), `removeFirst`, `removeLast` and `clear` (taking none),
run with `<callAction>`. Each is defined as the `<updateValue>` write it stands for (`append` of
`$x` is `newValue="$l $x"`, `prepend` is `"$x $l"`, `clear` is `""`, the removals what a slice
would give), so all follow D85, `w0223` included: on entries from elsewhere they are refused,
naming the nested list to add to. They exist for convenience (an author's intent read directly,
and no `$l$x` spacing pitfall, D40) and to make one set of list actions. An entry read in the same
`<triggerSet>` before a removal gives the one removed (ACTIONS-2.1).

**`<callAction>` passes a value with one attribute, `value`** (decided December 2026, #2690),
read as the type the action declares (as ACTIONS-1.3 reads `newValue`), decided at load from the
target's tag and `actionName`: `<callAction target="$g" actionName="deleteChildren" value="2"/>`.
A value given to an action that takes none, or missing where one is needed, is an error at load;
an unrelated type is REFERENCES-2.2's error. `number` and `numbers`, the ad hoc attributes used only by
`deleteChildren`, are retired; the converter (#2457) rewrites them.

### ACTIONS-2.1: actions run one after another, each seeing the result of the one before
- A `<triggerSet>` doing `$n+10`, then `$n+100`, from n=3 gives 113.
- A chain in which `a` doubles n, then `b` and `c` (both `triggerWith="$a"`) do `n+1` and `10n`,
  gives 1 → 2 → 3 → 30 (**[probe]**).

The order of chained actions is the order in which they were registered, which is effectively
document order. No test pins the order of chained actions that hit the same target.

`T/baseComponent/blockerOrder.test.ts` is **not** this guarantee. It tests an internal
scheduling structure.

**Decided** (December 2026, #2692): what is chained to an action (`triggerWith`,
`triggerWhenObjectsClicked`) is read when the action starts, so the chained actions run after it
even when the action removed its own trigger, whether its case is deleted or withheld. **Today** they are dropped when the trigger was in
one of several cases (deleted), but run when it was in a single case (withheld): the same
DoenetML acts differently, with no message.

### ACTIONS-2.2: `$uv` is the same button; an `extend` or `copy` is a new button with no triggers
Here `uv` is an action, such as `<updateValue name="uv">`.

Evidence:
- `T/tagSpecific/updatevalue.test.ts:1127` "chained updates, copies don't copy triggers", `:1693`;
- `callAction.test.ts:1243`;
- one click on overlapping objects runs the action once (`updatevalue.test.ts:1464`, `:1550`,
  #2311).
