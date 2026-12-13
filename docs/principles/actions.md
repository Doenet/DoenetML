# Actions

`<updateValue>`, `<callAction>` and `<triggerSet>`, and the triggers that run them: when an action
acts, and what it changes.

Part of the [DoenetML principles](README.md). `ACTIONS-1.n` are Tier 1, author guarantees;
`ACTIONS-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case in [cases/actions.json](cases/actions.json), run on the JavaScript core
and the cells core. A result reads "shows" for what the rendered document shows, "box" for an
error box, and `＿` for a blank. A button shows nothing in a result. "Click `uv`" is a reader
clicking the button `uv`. A diagnostic is given by its level and the text it marks; its code is
today's (DIAGNOSTICS' Tier 3 note).

---

### ACTIONS-1.1: an action acts when clicked or triggered, unless it is disabled or not shown

**Rule.** An `<updateValue>`, a `<callAction>` and a `<triggerSet>` act when a reader clicks them,
or when one of their triggers fires:
- `triggerWhen` fires each time its condition changes from false to true, never at load;
- `triggerWith="$a"` fires after the action `a` acts;
- `triggerWhenObjectsClicked` and `triggerWhenObjectsFocused` fire when a reader clicks or focuses
  one of the objects named.

A `disabled` action, whether `disabled` is written on it or inherited from a container, doesn't
act, by a click or by any trigger, and nothing chained to it acts. An action in content that isn't
shown (a case not shown, an iteration a shorter repeat withholds) doesn't act either, and a
reference to it is not a click target; it acts again once shown. An action whose target isn't
shown does nothing, with an info at the action.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">1</number><updateValue name="uv" target="$n" newValue="$n+1"/>` | shows `1`; click `uv`: `2`; again: `3` |
| the same, with `disabled` on the `<updateValue>` | click `uv`: still `1` |
| the same `<number>` and `<updateValue>`, inside `<section disabled>` | click `uv`: still `1` |
| `<booleanInput name="b"/><number name="n">1</number><updateValue triggerWhen="$b" target="$n" newValue="$n+1"/>` | `1`. Check `b`: `2`; uncheck: `2`; check: `3` |
| the same, with `prefill="true"` on `b` | `1`: true at load is not a change |
| `<number name="n">1</number><number name="m">1</number><updateValue name="a" target="$n" newValue="$n+1"/><updateValue triggerWith="$a" target="$m" newValue="$m+10"/>` | click `a`: `2 11` |
| the same, with `disabled` on `a` | click `a`: `1 1` |
| `<graph><point name="P">(1,2)</point></graph><number name="n">0</number><updateValue triggerWhenObjectsClicked="$P" target="$n" newValue="$n+1"/>` | click `P`: `n` shows `1` |
| `<booleanInput name="show" prefill="true"/><number name="n">1</number><updateValue name="a" target="$n" newValue="$n+1"/><conditionalContent><case condition="$show"><updateValue triggerWith="$a" target="$n" newValue="$n+10"/></case></conditionalContent>` | click `a`: `12`. Uncheck `show`, click `a`: `13`. Check `show`, click `a`: `24` |
| `<booleanInput name="show" prefill="true"/><conditionalContent><case condition="$show"><number name="n">1</number></case></conditionalContent><updateValue name="uv" target="$n" newValue="$n+1"/>` | click `uv`: `2`. Uncheck `show`, click `uv`: nothing changes, an info at the `<updateValue>` (today `i0060`). Check `show`: `2` |

**Exceptions.** What a withheld component keeps while it isn't shown: SAVING-1.1. The order in
which actions run: ACTIONS-2.1. A copy of an action and its triggers: ACTIONS-2.2.

**Related.** ACTIONS-2.1, ACTIONS-2.2, SAVING-1.1, INTERACTION-1.5.

**Status.** Holds.

### ACTIONS-1.2: `newValue` is evaluated when the action runs, and changes its target as an input would

**Rule.** `newValue` is computed at the moment the action acts, from the values then, and written
to the target as a reader typing that value into an input bound to it would write it
(INTERACTION-1.1): a formula runs backward (INTERACTION-1.3), and the change is saved. A target
that the DoenetML shows can never take a change (a value computed by an operator that can't run
backward, a `fixed` component, a property that never takes a change, a `<sort>`) is a warning at
load, at the `<updateValue>`; clicking it changes nothing.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">1</number><updateValue name="uv" target="$n" newValue="$n+1"/>` | click `uv` twice: `3`; a reload: `3` |
| `<number name="n">2</number><number name="m">$n+1</number><updateValue name="uv" target="$m" newValue="10"/>` | shows `2 3`; click `uv`: `9 10` |
| `<number name="a">1</number><number name="b">2</number><number name="m">$a+$b</number><updateValue name="uv" target="$m" newValue="10"/>` | a warning at the `<updateValue>`; click `uv`: still `1 2 3` |
| `<number name="n" fixed>1</number><updateValue name="uv" target="$n" newValue="5"/>` | a warning at the `<updateValue>`; click `uv`: still `1` |

**Exceptions.** How a formula runs backward, and where it can't: INTERACTION-1.3, INTERACTION-2.2.
A write that some values of the target can't take (a list of another count): ACTIONS-1.4.

**Related.** INTERACTION-1.1, INTERACTION-1.3, INTERACTION-1.5, ACTIONS-1.3, SAVING-2.1.

**Status.** Known violations: #3178 (a target that can never take a change is silent; the cells
core warns only on a click, and writes through a sum of two values).

### ACTIONS-1.3: `newValue` is read as the target's type

**Rule.** An `<updateValue>` sets its target to `newValue`, read as the target's type. The type is
decided at load, as for any reference (TYPES-1.1): a bare `$b` is `b`'s tag, an input is what it
holds, and a property has its type. Authors don't write `type`.
- A `newValue` of a related type converts as REFERENCES-2.2 allows: a math written into a text
  target writes its text.
- **A `newValue` the target can't hold is refused:** `true` or a blank for a `<number>`, a
  non-integer for an `<integer>`, a math that doesn't parse for a `<math>`. There is a warning at the
  `<updateValue>`, at load when the DoenetML settles it (a literal `newValue`), otherwise when it is
  clicked, and nothing changes.
- A target that may be of more than one type (a `<conditionalContent>` holding a `<number>` in one
  case and a `<boolean>` in another) is an error at load: `newValue` is one value, read one way,
  and nothing changes.
- A target whose type the DoenetML doesn't decide is TYPES-2.3's error at load, at the `target`.
- A written `type` that agrees with the target is allowed but unneeded. One that disagrees is an
  error at load, naming the target's type, and is ignored.
- A `<choiceInput>` target stands for the text of its choice (REFERENCES-1.3): `newValue` is read
  as a text and selects the choice with that text, as a reader clicking it would. A text that
  matches no choice is a warning naming the choices, and nothing changes. With `selectMultiple`,
  `newValue` is a list of texts.
- An update that can't be applied is reported, never silent, and never stops the document.

**Examples.**
| Written | Result |
|---|---|
| `<boolean name="b">false</boolean><updateValue name="uv" target="$b" newValue="true"/>` | click `uv`: `true` |
| `<textInput name="ti" prefill="hi"/><updateValue name="uv" target="$ti" newValue="bye now"/>` | click `uv`: the input holds `bye now` |
| `<math name="m">x+1</math><text name="t">a</text><updateValue name="uv" target="$t" newValue="$m"/>` | click `uv`: `t` shows `x + 1` |
| `<number name="n">1</number><updateValue name="uv" target="$n" newValue="true"/>` | shows `1`, a warning at the `<updateValue>` (today `w0203`); click `uv`: `1` |
| `<booleanInput name="bi"/><conditionalContent name="cc"><case condition="$bi"><number name="n">1</number></case><else><boolean name="b">false</boolean></else></conditionalContent><updateValue name="uv" target="$cc" newValue="true"/>` | an error at the `<updateValue>` (today `e0097`), a box after it; click `uv`: nothing changes |
| `<number name="n">1</number><updateValue name="uv" target="$n" newValue="2" type="text"/>` | an error at `type="text"` (today `e0096`), a box after the tag; click `uv`: `2` |
| the same, with `type="number"` | no diagnostic; click `uv`: `2` |
| `<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><p>$ci</p><updateValue name="uv" target="$ci" newValue="b"/><updateValue name="uv2" target="$ci" newValue="c"/>` | click `uv`: `b` is selected, and the `<p>` shows `b`. Click `uv2`: nothing changes, a warning at `uv2` |

**Exceptions.** A list target: ACTIONS-1.4. Which types are related: REFERENCES-2.2.

**Why.** A value takes only what it can hold, whoever writes it: an `<updateValue>` is refused as a
reader's entry is (INTERACTION-1.1).

**Related.** TYPES-1.1, TYPES-2.3, REFERENCES-1.3, REFERENCES-2.2, ACTIONS-1.4, INTERACTION-1.1,
DIAGNOSTICS-1.2.

**Status.** Known violations: #2706 (a `<choiceInput>` target is ignored, and the targets the load
doesn't read yet: a `<collect>`, a `<sequence>`, a wrapper made by `extend` or `copy`), #2825 (the
errors show no box), #3190 (a `newValue` the target can't hold isn't refused: a `<number>` shows `NaN`).

### ACTIONS-1.4: a list target is set as a whole

**Rule.** A list named as a target is one target, set as a whole: `newValue` is read as a list of
the list's entry type, split as the list's own content is (`newValue="$l 4"` appends 4).
- **A list of its own entries** (literal pieces, or none) takes any number of entries, kept
  through a reload.
- **A list whose entries come from elsewhere** (`<list>$a $b</list>`, `$P.xs`, a mix of the two,
  or components written in it): a value with the same number of entries writes each entry through
  to where it comes from. Another number can't be applied: a warning, when clicked, naming the
  references and how to add entries, and nothing changes. To add to such a list, write a list of
  its own in it, `<list name="l">$a $b <list name="l2"/></list>`, and set that one, `$l2`.
- **A list whose whole content is one list** (`<list>$l</list>`, an extend of `l`, or a wrapper
  showing one list) passes the write to that list, whose own rule decides.
- **A `<sequence>`, `<collect>`, `<sort>`, `<shuffle>` or `fixed` list** takes no write: its
  entries are computed (ACTIONS-1.2).
- **Past `maxNumber`**, the write is refused rather than kept in part. It is reported when
  clicked: a warning when the DoenetML decides it, an info when a value does (DIAGNOSTICS-2.2).
- **One entry is one target:** `target="$l[2]"` sets entry 2. A target is named as any reference
  is: a name after a repeat or another collection names nothing, with a warning suggesting an
  index (LISTS-2.3), so `target="$r.n"` changes nothing and `target="$r[1].n"` sets the `n` of
  iteration 1.

**Examples.**
| Written | Result |
|---|---|
| `<list name="l">1 2 3</list><updateValue name="uv" target="$l" newValue="$l 4"/>` | click `uv`: `1, 2, 3, 4`; a reload: the same |
| `<list name="l">1 2 3</list><updateValue name="uv" target="$l" newValue=""/>` | click `uv`: the list is empty |
| `<list name="l" type="number"/><updateValue name="uv" target="$l" newValue="$l 4"/>` | click `uv`: `4`; again: `4, 4` |
| `<number name="a">1</number><number name="b">2</number><list name="l">$a $b</list><updateValue name="uv" target="$l" newValue="5 6"/><updateValue name="uv3" target="$l" newValue="5 6 7"/>` | click `uv`: `5 6 5, 6`. Click `uv3`: nothing changes, a warning at `uv3` quoting `$l` (today `w0223`) |
| `<number name="a">1</number><list name="l">$a <list name="l2"/></list><updateValue name="uv" target="$l2" newValue="$l2 4"/>` | click `uv`: `l` shows `1, 4`; again: `1, 4, 4` |
| `<list name="l">1 2 3</list><updateValue name="uv" target="$l[2]" newValue="7"/>` | click `uv`: `1, 7, 3` |
| `<list name="l">1 2</list><list name="l3">$l</list><updateValue name="uv" target="$l3" newValue="7 8 9"/>` | click `uv`: both show `7, 8, 9` |
| `<repeatForSequence name="r" from="1" to="2"><number name="n">1</number></repeatForSequence><updateValue name="uv" target="$r.n" newValue="3"/><updateValue name="uv2" target="$r[1].n" newValue="3"/>` | a warning at `$r.n` (today `w0200`); click `uv`: still `1, 1`; click `uv2`: `3, 1` |
| `<list name="l" maxNumber="3">1 2 3</list><updateValue name="uv" target="$l" newValue="$l 4"/>` | click `uv`: still `1, 2, 3`, an info at the `<updateValue>` |
| `<sort name="s">3 1 2</sort><updateValue name="uv" target="$s" newValue="5 6 7"/>` | a warning at the `<updateValue>`; click `uv`: still `1, 2, 3` |

**Exceptions.** An input bound to a list writes the same way, snapping back where an action warns:
INTERACTION-1.7. A point's or vector's dimension: INTERACTION-1.6. A list's own actions:
ACTIONS-1.5.

**Related.** ACTIONS-1.2, ACTIONS-1.3, ACTIONS-1.5, LISTS-1.2, LISTS-1.6, LISTS-2.3, LISTS-2.5,
SAVING-2.1.

**Status.** Known violations: #3178 (a `<sort>` target warns only when clicked).

### ACTIONS-1.5: a `<callAction>` runs its target's action, with one `value` read as that action declares

**Rule.** A `<callAction target="$x" actionName="…">` runs the named action of `x`, as clicking
or using `x` would. An action that takes a value is given it with one attribute, `value`, read as
the type the action declares, decided at load from the target's tag and `actionName` (as
ACTIONS-1.3 reads `newValue`): `<callAction target="$g" actionName="deleteChildren" value="2"/>`.
A `value` given to an action that takes none, or missing where one is needed, is an error at load;
a value of an unrelated type is REFERENCES-2.2's error.

A list has its own actions: `append` and `prepend`, each taking a list of the entry type, and
`removeFirst`, `removeLast` and `clear`, taking none. Each is the `<updateValue>` write it stands
for (`append` of `$x` is `newValue="$l $x"`, `prepend` is `"$x $l"`, `clear` is `""`, and a removal
the list without that entry), so each follows ACTIONS-1.4: on entries from elsewhere, one that
changes the count is refused, naming the list of its own to add to.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">1</number><updateValue name="uv" target="$n" newValue="$n+1"/><callAction name="ca" target="$uv" actionName="updateValue"/>` | click `ca`: `2` |
| `<list name="l">1 2 3</list><callAction name="ca" target="$l" actionName="append" value="4 5"/>` | click `ca`: `1, 2, 3, 4, 5` |

**Exceptions.** What a list write can and can't change: ACTIONS-1.4. An entry read in the same
`<triggerSet>` after a removal: ACTIONS-2.1. `addChildren` and `deleteChildren` on a `fixed`
container, and the checks on the children added: INTERACTION-1.5.

**Why.** A list's actions say what the author means directly, and avoid the spacing of
`newValue="$l$x"`, which reads as one entry.

**Related.** ACTIONS-1.3, ACTIONS-1.4, ACTIONS-2.1, REFERENCES-2.2, INTERACTION-1.5.

**Status.** Known violations: #2690 (no `value`, and no list actions: `deleteChildren` takes
`number` or `numbers`, which the converter, #2457, will rewrite).

### ACTIONS-1.6: an action's target names one component

**Rule.** `target` names one component to change. A wrapper of one component stands for it, at
any depth: `$g` of a `<group>` holding one `<number>`, `$r[1]` of an iteration holding one, a
pick, a shown case (LISTS-2.4). `target` written as one reference to a wrapper of several
components (a `<group>` of several, a `<repeat>`, a `<repeatForSequence>`) names nothing it can
change: a warning at load at the action, naming the target and what to write instead (`$g.a`,
`$r[1].x`), and a click changes nothing.

**Examples.**
| Written | Result |
|---|---|
| `<group name="g"><number name="a">1</number><number name="b">2</number></group><updateValue name="uv" target="$g" newValue="7"/>` | shows `1 2`, a warning at the `<updateValue>` (today `w0195`); click `uv`: still `1 2` |
| `<group name="g"><number name="a">1</number><number name="b">2</number></group><updateValue name="uv" target="$g.a" newValue="7"/>` | click `uv`: `7 2` |
| `<group name="g"><number name="c">1</number></group><updateValue name="uv" target="$g" newValue="9"/>` | click `uv`: `9` |
| `<repeatForSequence name="r" from="1" to="2"><number name="x">3</number></repeatForSequence><updateValue name="uv" target="$r[1]" newValue="8"/>` | click `uv`: `8 3` |

**Exceptions.** A list named as a target is one target: ACTIONS-1.4. A name after a collection:
LISTS-2.3.

**Why.** A wrapper of several has no one value to set (LISTS-2.4); saying so at load points the
author to the component they meant.

**Related.** ACTIONS-1.2, ACTIONS-1.4, LISTS-2.3, LISTS-2.4, DIAGNOSTICS-2.1.

**Status.** Known violations: #3163 (the cells core refuses a group as a target, of one component
or several).

### ACTIONS-2.1: actions run one after another, each seeing the result of the one before

**Rule.** The actions of a `<triggerSet>` run in the order written, and actions chained to an
action (by `triggerWith` or a click on an object) run after it, in document order. Each reads the
values the one before left. What is chained to an action is read when it starts, so the chained
actions run even when the action hid its own case.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">3</number><triggerSet name="ts"><updateValue target="$n" newValue="$n+10"/><updateValue target="$n" newValue="$n+100"/></triggerSet>` | click `ts`: `113` |
| `<number name="n">1</number><updateValue name="a" target="$n" newValue="2$n"/><updateValue triggerWith="$a" target="$n" newValue="$n+1"/><updateValue triggerWith="$a" target="$n" newValue="10$n"/>` | click `a`: `30` (1, then 2, 3, 30) |
| `<number name="n">0</number><number name="m">0</number><conditionalContent><case condition="$n=0"><updateValue name="a" target="$n" newValue="1"/></case><else><updateValue name="a" target="$n" newValue="0"/></else></conditionalContent><updateValue triggerWith="$a" target="$m" newValue="$m+1"/>` | click `a`: `1 1`; again: `0 2` |

**Related.** ACTIONS-1.1, ACTIONS-1.5.

**Status.** Known violations: #2692 (the chained actions are dropped when the action hid its own
case, though not when it was the only case).

### ACTIONS-2.2: `$uv` is the same button; an `extend` or `copy` is a new button with no triggers

**Rule.** A bare reference to an action, `$uv`, shows the same button: clicking it is clicking
`uv`. An `extend` or `copy` of it is a new button that does what `uv` does when clicked, but has
none of its triggers, and what is chained to `uv` doesn't follow it. One click on objects that
overlap runs an action once.

**Examples.**
| Written | Result |
|---|---|
| `<booleanInput name="b"/><number name="n">1</number><updateValue name="uv" triggerWhen="$b" target="$n" newValue="$n+1"/><updateValue name="uv2" extend="$uv"/>` | check `b`: `2`; click `uv2`: `3` |
| `<number name="n">1</number><number name="m">0</number><updateValue name="a" target="$n" newValue="$n+1"/><updateValue name="a2" extend="$a"/><updateValue triggerWith="$a" target="$m" newValue="$m+1"/>` | click `a2`: `2 0`; click `a`: `3 1` |
| the same, with `copy="$a"` in place of `extend="$a"` | click `a2`: `2 0` |

**Related.** ACTIONS-1.1, REFERENCES-1.2, REFERENCES-2.3.

**Status.** Holds.

---

## Tier 3

- **The order of chained actions that change the same target** follows the order in which they
  were registered, which is document order in practice. No principle pins it beyond ACTIONS-2.1.
- **How the JavaScript core schedules what an action changes** (`blockerOrder.test.ts`) is how it
  is built, not something an author can see.
