# Actions

`<updateValue>`, `<callAction>` and `<triggerSet>`, and the triggers that run them: when an action
acts, and what it changes.

Part of the [DoenetML principles](README.md). `ACTIONS-1.n` are Tier 1, author guarantees;
`ACTIONS-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case under its principle, in its **Cases.**, run on the JavaScript core
and the cells core. A result reads "shows" for what the rendered document shows, and `＿` for a
blank. A button shows nothing in a result. "Click `uv`" is a reader
clicking the button `uv`. A diagnostic is given by its level and the text it marks; its code is
today's (DIAGNOSTICS' Tier 3 note).

---

### ACTIONS-1.1: an action acts when clicked or triggered, unless it is disabled or not shown

**Rule.** An `<updateValue>`, a `<callAction>` and a `<triggerSet>` act when a reader clicks them,
or when one of their triggers fires:
- `triggerWhen` fires each time its condition changes from false to true, never at load;
- `triggerWith="$a"` fires after the action `a` acts; `triggerWith="$i"` naming an input fires each
  time the reader enters a value in it (an edit typed and not entered doesn't fire), after the entry,
  so the action reads the value entered, and setting an input to the value it already has fires
  nothing (#3619);
- `triggerWhenObjectsClicked` and `triggerWhenObjectsFocused` fire when a reader clicks or focuses
  one of the objects named.

A `triggerWhen` overrides a `triggerWith` or `triggerWhenObjectsClicked` written beside it: the
action acts only when `triggerWhen` fires, and each overridden attribute is a warning at it
(DIAGNOSTICS-2.8). An action fired by something other than a click (written with `triggerWhen`,
`triggerWith`, `triggerWhenObjectsClicked` or `triggerWhenObjectsFocused`) is drawn with no button,
its label included; an action with none of them is a button showing its label (INHERITANCE-1.9).

A `disabled` action, whether `disabled` is written on it or inherited from a container, doesn't
act, by a click or by any trigger, and nothing chained to it acts. An action in content that isn't
shown (a case not shown, an iteration a shorter repeat withholds) doesn't act either, and a
reference to it is not a click target; it acts again once shown. An action whose target isn't
shown does nothing, with an info at the action. When the DoenetML shows its target is never shown
(the `<conditionalContent>` or a component named in it, whose one case's `condition` is written
`false`), the action can never act: an error at load, at the action, with an error box in its
place (ACTIONS-1.2).

An action clicked or triggered while it can act (shown, not `disabled`) counts as having acted even
when its target gives it nothing to do, so what is chained to it with `triggerWith` runs
(DIAGNOSTICS-2.5). This covers a target a value hides (the info above) and a target a value picks
that lacks the named action (ACTIONS-1.5). A `disabled` action, or one in content that isn't shown, doesn't act,
and nothing chained to it acts.

The two don't conflict. A target a value hides can be shown again, so the action that does nothing
now changes it then, and the info lasts only while the value hides it (DIAGNOSTICS-2.2). A case
whose `condition` is written `false` is never chosen: what is named in it is a blank wherever it is
referenced (CHOICES-1.5), and since an action whose target isn't shown changes nothing, nothing the
action does could ever show. That is an action the DoenetML proves can never act, as one whose
target is `fixed` (ACTIONS-1.2): it is an error, with no button, and nothing is chained to it.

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
| `<textInput name="ti"/><number name="n">0</number><updateValue triggerWith="$ti" target="$n" newValue="$n+1"/>` | edit `ti` to `a`: `[a] 0`; enter it: `[a] 1`; enter `a` again: `[a] 1`; enter `b`: `[b] 2` |
| `<booleanInput name="bi"/><number name="n">0</number><updateValue triggerWith="$bi" target="$n" newValue="$n+1"/>` | check `bi`: `[true] 1`; check it again: `[true] 1`; uncheck it: `[false] 2` |
| `<graph><point name="P">(1,2)</point></graph><number name="n">0</number><updateValue triggerWhenObjectsClicked="$P" target="$n" newValue="$n+1"/>` | click `P`: `n` shows `1` |
| `<booleanInput name="b"/><number name="n">1</number><number name="m">1</number><updateValue name="a" target="$n" newValue="$n+1"/><updateValue triggerWith="$a" triggerWhen="$b" target="$m" newValue="$m+10"/>` | no button for the second `<updateValue>`; a warning at `triggerWith="$a"`. Click `a`: `2 1`; check `b`: `2 11` |
| `<booleanInput name="show" prefill="true"/><number name="n">1</number><updateValue name="a" target="$n" newValue="$n+1"/><conditionalContent><case condition="$show"><updateValue triggerWith="$a" target="$n" newValue="$n+10"/></case></conditionalContent>` | click `a`: `12`. Uncheck `show`, click `a`: `13`. Check `show`, click `a`: `24` |
| `<booleanInput name="show" prefill="true"/><conditionalContent><case condition="$show"><number name="n">1</number></case></conditionalContent><updateValue name="uv" target="$n" newValue="$n+1"/>` | click `uv`: `2`. Uncheck `show`, click `uv`: nothing changes, an info at the `<updateValue>` (today `i0060`). Check `show`: `2` |
| `<number name="k">2</number><p><repeatForSequence name="r" length="$k"><number name="n">5</number></repeatForSequence></p><number name="m">0</number><updateValue name="shrink" target="$k" newValue="1"/><updateValue name="uv" target="$r[2].n" newValue="$r[2].n+1"/><updateValue triggerWith="$uv" target="$m" newValue="$m+1"/>` | click `uv`: `5, 6` and `1`. Click `shrink`, click `uv`: `5` and `2`, an info at `uv` |

**Exceptions.** What a withheld component keeps while it isn't shown: SAVING-1.1. The order in
which actions run: ACTIONS-2.1. A copy of an action and its triggers: ACTIONS-2.2.

**Related.** ACTIONS-1.5, ACTIONS-2.1, ACTIONS-2.2, DIAGNOSTICS-2.5, SAVING-1.1, INTERACTION-1.5,
INTERACTION-1.8.

**Status.** Known violations: #4114 (neither core warns at a `triggerWith` or
`triggerWhenObjectsClicked` that a `triggerWhen` beside it overrides); #3014 (the cells core fires on an edit not entered, and more than once
for an entry); #3632 (the JavaScript core fires when a boolean input is set to
the value it has); #3726 (both cores fire when a choice input is given the choice it has);
#3940 (the JavaScript core doesn't run what is chained to an action
whose target isn't shown); #3942 (the JavaScript core fires an action in a repeat iteration that isn't
shown, and what is chained to it); #3941 (the cells core warns, instead of the
info, at an action whose target isn't shown); #4120 (the JavaScript core: an action whose target
the DoenetML never shows is a button, not an error at load); #4017 (the cells core: a name
declared in a case is an unknown reference outside it).

**Cases.**

```yaml case
name: a click acts
doenetML: <number name="n">1</number><updateValue name="uv" target="$n" newValue="$n+1"/>
expect: { shows: "1" }
steps:
    - do: click
      name: uv
      expect: { shows: "2" }
    - do: click
      name: uv
      expect: { shows: "3" }
```

```yaml case
name: a disabled action doesn't act
doenetML: <number name="n">1</number><updateValue name="uv" target="$n" newValue="$n+1" disabled/><number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect: { shows: "1 0" }
steps:
    - do: click
      name: uv
      expect: { shows: "1 0" }
    - do: click
      name: freeClick
      expect:
          showsOf:
              - { name: free, shows: "1" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "disabled on an <updateValue> is an unsupported attribute: an error box, and the click acts"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<updateValue name=\"uv\" target=\"$n\" newValue=\"$n+1\" disabled/>"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): unexpected error cells-unsupported-attribute at "<updateValue name=\"uv\" target=\"$n\" newValue=\"$n+1\" disabled/>"'
            - 'after step 2 (click): unexpected error cells-unsupported-attribute at "<updateValue name=\"uv\" target=\"$n\" newValue=\"$n+1\" disabled/>"'
```

```yaml case
name: triggerWith naming a text input fires each time a value is entered, not as it is typed
doenetML: <textInput name="ti"/><number name="n">0</number><updateValue triggerWith="$ti" target="$n" newValue="$n+1" type="number"/>
expect: { shows: "[] 0" }
steps:
    - do: editText
      name: ti
      value: a
      expect: { shows: "[a] 0" }
    - do: typeText
      name: ti
      value: a
      expect: { shows: "[a] 1" }
    - do: typeText
      name: ti
      value: a
      expect: { shows: "[a] 1" }
    - do: typeText
      name: ti
      value: b
      expect: { shows: "[b] 2" }
expectedFailures:
    cells:
        ref: "#3014"
        reason: "it fires on the edit not entered, and several times for one entry"
        fails:
            - "after step 1 (editText): shows"
            - "after step 2 (typeText): shows"
            - "after step 3 (typeText): shows"
            - "after step 4 (typeText): shows"
```

```yaml case
name: an action triggered by an entry in a text input reads the value entered
doenetML: <textInput name="ti"/><text name="h">hello</text><updateValue triggerWith="$ti" target="$h" newValue="$h$ti" type="text"/>
expect: { shows: "[] hello" }
steps:
    - do: editText
      name: ti
      value: " bye"
      expect: { shows: "[ bye] hello" }
    - do: typeText
      name: ti
      value: " there"
      expect:
          shows: "[ there] hello there"
          references:
              - { ref: $h, value: hello there }
    - do: typeText
      name: ti
      value: "!"
      expect:
          shows: "[!] hello there!"
          references:
              - { ref: $h, value: hello there! }
expectedFailures:
    cells:
        ref: "#3014"
        reason: "it fires several times for one entry: the text is added again each time"
        fails:
            - "after step 3 (typeText): shows"
            - "after step 3 (typeText): $h is"
```

```yaml case
name: triggerWith naming a boolean input fires each time it changes, not when set to the value it has
doenetML: <booleanInput name="bi"/><number name="n">0</number><updateValue triggerWith="$bi" target="$n" newValue="$n+1" type="number"/>
expect: { shows: "[false] 0" }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "[true] 1" }
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "[true] 1" }
    - do: setBoolean
      name: bi
      value: false
      expect: { shows: "[false] 2" }
expectedFailures:
    js:
        ref: "#3632"
        reason: "setting the input to the value it has fires the trigger"
        fails:
            - "after step 2 (setBoolean): shows"
            - "after step 3 (setBoolean): shows"
```

```yaml case
name: an inherited disabled stops it too
doenetML: <section disabled><number name="n">1</number><updateValue name="uv" target="$n" newValue="$n+1"/></section><number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect: { shows: "1 0" }
steps:
    - do: click
      name: uv
      expect: { shows: "1 0" }
    - do: click
      name: freeClick
      expect:
          showsOf:
              - { name: free, shows: "1" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "disabled on a <section> is an unsupported attribute: an error box, and the click acts"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<section disabled><number name=\"n\">1</number><updateValue name=\"uv\" target=\"$n\" newValue=\"$n+1\"/></section>"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): unexpected error cells-unsupported-attribute at "<section disabled><number name=\"n\">1</number><updateValue name=\"uv\" target=\"$n\" newValue=\"$n+1\"/></section>"'
            - 'after step 2 (click): unexpected error cells-unsupported-attribute at "<section disabled><number name=\"n\">1</number><updateValue name=\"uv\" target=\"$n\" newValue=\"$n+1\"/></section>"'
```

```yaml case
name: triggerWhen fires on each change from false to true
doenetML: <booleanInput name="b"/><number name="n">1</number><updateValue triggerWhen="$b" target="$n" newValue="$n+1"/>
expect: { shows: "[false] 1" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 2" }
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[false] 2" }
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 3" }
```

```yaml case
name: triggerWhen true at load doesn't fire
doenetML: <booleanInput name="b" prefill="true"/><number name="n">1</number><updateValue triggerWhen="$b" target="$n" newValue="$n+1"/>
expect: { shows: "[true] 1" }
```

```yaml case
name: triggerWith follows another action
doenetML: <number name="n">1</number><number name="m">1</number><updateValue name="a" target="$n" newValue="$n+1"/><updateValue triggerWith="$a" target="$m" newValue="$m+10"/>
expect: { shows: 1 1 }
steps:
    - do: click
      name: a
      expect: { shows: 2 11 }
```

```yaml case
name: disabled stops what is chained to the action
doenetML: <number name="n">1</number><number name="m">1</number><updateValue name="a" target="$n" newValue="$n+1" disabled/><updateValue triggerWith="$a" target="$m" newValue="$m+10"/><number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect: { shows: "1 1 0" }
steps:
    - do: click
      name: a
      expect: { shows: "1 1 0" }
    - do: click
      name: freeClick
      expect:
          showsOf:
              - { name: free, shows: "1" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "disabled on an <updateValue> is an unsupported attribute: an error box, and both act"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<updateValue name=\"a\" target=\"$n\" newValue=\"$n+1\" disabled/>"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): unexpected error cells-unsupported-attribute at "<updateValue name=\"a\" target=\"$n\" newValue=\"$n+1\" disabled/>"'
            - 'after step 2 (click): unexpected error cells-unsupported-attribute at "<updateValue name=\"a\" target=\"$n\" newValue=\"$n+1\" disabled/>"'
```

```yaml case
name: triggerWhenObjectsClicked fires when the object is clicked
doenetML: <graph><point name="P">(1,2)</point></graph><number name="n">0</number><updateValue triggerWhenObjectsClicked="$P" target="$n" newValue="$n+1"/>
expect: { shows: "[graph] 0" }
steps:
    - do: click
      name: P
      expect: { shows: "[graph] 1" }
    - { do: drag, name: P, to: [5, 9], expect: { shows: "[graph] 1" } }
    - { do: click, name: P, expect: { shows: "[graph] 2" } }
```

```yaml case
name: an action in a case not shown doesn't act, and acts again once shown
doenetML: <booleanInput name="show" prefill="true"/><number name="n">1</number><updateValue name="a" target="$n" newValue="$n+1"/><conditionalContent><case condition="$show"><updateValue triggerWith="$a" target="$n" newValue="$n+10"/></case></conditionalContent>
expect: { shows: "[true] 1" }
steps:
    - do: click
      name: a
      expect: { shows: "[true] 12" }
    - do: setBoolean
      name: show
      value: false
      expect: { shows: "[false] 12" }
    - do: click
      name: a
      expect: { shows: "[false] 13" }
    - do: setBoolean
      name: show
      value: true
      expect: { shows: "[true] 13" }
    - do: click
      name: a
      expect: { shows: "[true] 24" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "the action in the case not shown still fires: 23, not 13"
        fails:
            - "after step 3 (click): shows"
            - "after step 4 (setBoolean): shows"
            - "after step 5 (click): shows"
```

```yaml case
name: an action on content not shown does nothing, with an info
doenetML: <booleanInput name="show" prefill="true"/><conditionalContent><case condition="$show"><number name="n">1</number></case></conditionalContent><updateValue name="uv" target="$n" newValue="$n+1"/>
expect: { shows: "[true] 1" }
steps:
    - do: click
      name: uv
      expect: { shows: "[true] 2" }
    - do: setBoolean
      name: show
      value: false
      expect: { shows: "[false]" }
    - do: click
      name: uv
      expect:
          shows: "[false]"
          diagnostics:
              - level: info
                marks: <updateValue name="uv" target="$n" newValue="$n+1"/>
                code: doenet-i0060
    - do: setBoolean
      name: show
      value: true
      expect:
          shows: "[true] 2"
          diagnostics:
              - level: info
                marks: <updateValue name="uv" target="$n" newValue="$n+1"/>
                code: doenet-i0060
expectedFailures:
    cells:
        ref: "#3163"
        reason: "$n, named in the one case, is an unknown reference outside it: error boxes, and the click changes nothing, with a warning (w0223) that the target can't take the value"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-w0104 at "$n"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): unexpected error doenet-w0104 at "$n"'
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\" target=\"$n\"'
            - "after step 2 (setBoolean): shows"
            - 'after step 2 (setBoolean): unexpected error doenet-w0104 at "$n"'
            - 'after step 2 (setBoolean): unexpected warning doenet-w0223 at "<updateValue name=\"uv\" target=\"$n\"'
            - "after step 3 (click): shows"
            - 'after step 3 (click): no info at "<updateValue name=\"uv\" target=\"$n\"'
            - 'after step 3 (click): unexpected error doenet-w0104 at "$n"'
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\" target=\"$n\"'
            - "after step 4 (setBoolean): shows"
            - 'after step 4 (setBoolean): no info at "<updateValue name=\"uv\" target=\"$n\"'
            - 'after step 4 (setBoolean): unexpected error doenet-w0104 at "$n"'
            - 'after step 4 (setBoolean): unexpected warning doenet-w0223 at "<updateValue name=\"uv\" target=\"$n\"'
```

```yaml case
name: what is chained to an action runs though the action's target isn't shown
doenetML: <number name="k">2</number><p name="p"><repeatForSequence name="r" length="$k"><number name="n">5</number></repeatForSequence></p><number name="m">0</number><updateValue name="shrink" target="$k" newValue="1"/><updateValue name="uv" target="$r[2].n" newValue="$r[2].n+1"/><updateValue triggerWith="$uv" target="$m" newValue="$m+1"/>
expect:
    showsOf:
        - { name: p, shows: "5, 5" }
        - { name: m, shows: "0" }
steps:
    - do: click
      name: uv
      expect:
          showsOf:
              - { name: p, shows: "5, 6" }
              - { name: m, shows: "1" }
    - do: click
      name: shrink
      expect:
          showsOf:
              - { name: p, shows: "5" }
              - { name: m, shows: "1" }
    - do: click
      name: uv
      expect:
          showsOf:
              - { name: p, shows: "5" }
              - { name: m, shows: "2" }
          diagnostics:
              - level: info
                marks: <updateValue name="uv" target="$r[2].n" newValue="$r[2].n+1"/>
                code: doenet-i0060
expectedFailures:
    js:
        ref: "#3940"
        reason: "what is chained to the action doesn't run when its target isn't shown: m stays 1"
        fails:
            - "after step 3 (click): m shows"
    cells:
        ref: "#3941"
        reason: "a warning (w0223) that the target can't take the value, not the info"
        fails:
            - 'after step 3 (click): no info at "<updateValue name=\"uv\" target=\"$r[2].n\" newValue=\"$r[2].n+1\"/>"'
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\" target=\"$r[2].n\" newValue=\"$r[2].n+1\"/>"'
```

```yaml case
name: an action whose target the DoenetML never shows is an error at load, an error box in its place
# The cells core gives every <conditionalContent> target an error box (#4096), so its pass doesn't
# show it reads the written condition; the info while a target a value decides isn't shown is
# the case above.
doenetML: <conditionalContent name="cc"><case condition="false"><number>1</number></case></conditionalContent><updateValue name="uc" target="$cc" newValue="5"/><number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect:
    shows: "⟦⟧ 0"
    diagnostics:
        - { level: error, marks: '<updateValue name="uc" target="$cc" newValue="5"/>' }
steps:
    - do: click
      name: freeClick
      expect:
          shows: "⟦⟧ 1"
          diagnostics:
              - { level: error, marks: '<updateValue name="uc" target="$cc" newValue="5"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "no error at load: the updateValue is a button whose click changes nothing, with a warning (w0043) that it can't find its target"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uc\" target=\"$cc\" newValue=\"5\"/>"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"uc\" target=\"$cc\" newValue=\"5\"/>"'
```

```yaml case
name: an action whose target is a component named in a case the DoenetML never shows is an error at load, an error box in its place
# The component is made and named (CHOICES-1.5: $n is a blank while no case is shown), but an action
# whose target isn't shown changes nothing, so nothing this one does could ever show.
doenetML: <conditionalContent><case condition="false"><number name="n">1</number></case></conditionalContent><updateValue name="uc" target="$n" newValue="5"/><number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect:
    shows: "⟦⟧ 0"
    diagnostics:
        - { level: error, marks: '<updateValue name="uc" target="$n" newValue="5"/>' }
steps:
    - do: click
      name: freeClick
      expect:
          shows: "⟦⟧ 1"
          diagnostics:
              - { level: error, marks: '<updateValue name="uc" target="$n" newValue="5"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "no error at load: the updateValue is a button whose click changes nothing, with a warning (w0043) that it can't find its target"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uc\" target=\"$n\" newValue=\"5\"/>"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"uc\" target=\"$n\" newValue=\"5\"/>"'
    cells:
        ref: "#4017, #4120"
        reason: "$n, named in the one case, is an unknown reference (an error box at it), and the updateValue stays a button"
        fails:
            - 'after the load: no error at "<updateValue name=\"uc\" target=\"$n\" newValue=\"5\"/>"'
            - 'after the load: unexpected error doenet-w0104 at "$n"'
            - 'after step 1 (click): no error at "<updateValue name=\"uc\" target=\"$n\" newValue=\"5\"/>"'
            - 'after step 1 (click): unexpected error doenet-w0104 at "$n"'
```

```yaml case
name: an action in an iteration that isn't shown doesn't act, and nothing chained to it acts
doenetML: |
    <number name="k">2</number>
    <booleanInput name="go"/>
    <p name="pn">$n</p>
    <p name="pm">$m</p>
    <setup><number name="n">0</number><number name="m">0</number></setup>
    <updateValue name="shrink" target="$k" newValue="1"/>
    <repeatForSequence name="r" length="$k" valueName="v"><updateValue name="a" triggerWhen="$go" target="$n" newValue="$n+10^$v"/></repeatForSequence>
    <updateValue triggerWith="$r[2].a" target="$m" newValue="$m+1"/>
expect: { shows: "2 [false] 0 0" }
steps:
    - { do: click, name: shrink, expect: { shows: "1 [false] 0 0" } }
    - { do: setBoolean, name: go, value: true, expect: { shows: "1 [true] 10 0" } }
expectedFailures:
    js:
        ref: "#3942"
        reason: "the withheld second iteration's action fires on triggerWhen, and what is chained to it runs"
        fails:
            - "after step 2 (setBoolean): shows"
```

```yaml case
name: triggerWith naming a choice input fires each time the reader chooses, not when the choice it has is chosen again
doenetML: |
    <choiceInput name="ci"><choice>red</choice><choice>orange</choice><choice>blue</choice></choiceInput>
    <text name="t"></text>
    <updateValue triggerWith="$ci" target="$t" newValue="$t $ci" type="text"/>
expect: { shows: "[]" }
steps:
    - do: choose
      name: ci
      text: orange
      expect: { shows: "[orange] orange" }
    - do: choose
      name: ci
      text: red
      expect: { shows: "[red] orange red" }
    - do: choose
      name: ci
      text: red
      expect: { shows: "[red] orange red" }
expectedFailures:
    js:
        ref: "#3726"
        reason: "choosing the choice it has fires the trigger"
        fails:
            - "after step 3 (choose): shows"
    cells:
        ref: "#3726"
        reason: "choosing the choice it has fires the trigger"
        fails:
            - "after step 3 (choose): shows"
```

```yaml case
name: triggerWhenObjectsClicked fires when a shape is clicked
doenetML: |
    <graph>
      <polygon name="pg" vertices="(0,0) (3,0) (1,2)"/>
      <rectangle name="r"/>
      <triangle name="t"/>
      <lineSegment name="s"/>
      <polyline name="c" vertices="(0,0) (3,0) (1,2)"/>
    </graph>
    <number name="n">0</number>
    <updateValue triggerWhenObjectsClicked="$pg $r $t $s $c" target="$n" newValue="$n+1"/>
expect: { shows: "[graph: polygon, rectangle, triangle, lineSegment, polyline] 0" }
steps:
    - do: click
      name: pg
      expect: { shows: "[graph: polygon, rectangle, triangle, lineSegment, polyline] 1" }
    - do: click
      name: r
      expect: { shows: "[graph: polygon, rectangle, triangle, lineSegment, polyline] 2" }
    - do: click
      name: t
      expect: { shows: "[graph: polygon, rectangle, triangle, lineSegment, polyline] 3" }
    - do: click
      name: s
      expect: { shows: "[graph: polygon, rectangle, triangle, lineSegment, polyline] 4" }
    - do: click
      name: c
      expect: { shows: "[graph: polygon, rectangle, triangle, lineSegment, polyline] 5" }
expectedFailures:
    cells:
        ref: "#3346"
        reason: "a click on a shape isn't an action of the cells core: the click step throws"
        fails:
            - "after step 1 (click): Error: the cells bridge has no renderer action polygon.polygonClicked"
```

```yaml case
name: triggerWhenObjectsClicked fires only for the shape named
doenetML: |
    <graph>
      <lineSegment name="s"/>
      <polygon name="pg" vertices="(0,0) (3,0) (1,2)"/>
    </graph>
    <number name="n">0</number>
    <updateValue triggerWhenObjectsClicked="$s" target="$n" newValue="$n+1"/>
expect: { shows: "[graph: lineSegment, polygon] 0" }
steps:
    - do: click
      name: pg
      expect: { shows: "[graph: lineSegment, polygon] 0" }
    - do: click
      name: s
      expect: { shows: "[graph: lineSegment, polygon] 1" }
expectedFailures:
    cells:
        ref: "#3346"
        reason: "a click on a shape isn't an action of the cells core: the click step throws"
        fails:
            - "after step 1 (click): Error: the cells bridge has no renderer action polygon.polygonClicked"
```

```yaml case
name: triggerWhenObjectsClicked fires when a line is clicked, and only for the line named
doenetML: |
    <graph>
      <line name="l" through="(0,0) (1,1)"/>
      <line name="k">y = 2x + 1</line>
    </graph>
    <number name="n">0</number>
    <updateValue triggerWhenObjectsClicked="$l" target="$n" newValue="$n+1"/>
expect: { shows: "[graph: line, line] 0" }
steps:
    - do: click
      name: k
      expect: { shows: "[graph: line, line] 0" }
    - do: click
      name: l
      expect: { shows: "[graph: line, line] 1" }
expectedFailures:
    cells:
        ref: "#3346"
        reason: "a click on a line isn't an action of the cells core: the click step throws"
        fails:
            - "after step 1 (click): Error: the cells bridge has no renderer action line.lineClicked"
```

```yaml case
name: a disabled action doesn't act by a click or by any trigger, and acts once enabled
doenetML: |
    <graph><point name="P">(1,2)</point></graph>
    <booleanInput name="dis" prefill="true"/>
    <booleanInput name="b"/>
    <p name="pn">$n1 $n2 $n3 $n4 $n5</p>
    <setup><number name="n1">0</number><number name="n2">0</number><number name="n3">0</number><number name="n4">0</number><number name="n5">0</number></setup>
    <updateValue name="uv1" target="$n1" newValue="$n1+1" disabled="$dis"/>
    <updateValue target="$n2" newValue="$n2+1" triggerWhen="$b" disabled="$dis"/>
    <updateValue target="$n3" newValue="$n3+1" triggerWhenObjectsClicked="$P" disabled="$dis"/>
    <updateValue target="$n4" newValue="$n4+1" triggerWith="$b" disabled="$dis"/>
    <updateValue target="$n5" newValue="$n5+1" triggerWith="$uv1"/>
expect: { showsOf: [ { name: pn, shows: "0 0 0 0 0" } ] }
steps:
    - { do: click, name: uv1, expect: { showsOf: [ { name: pn, shows: "0 0 0 0 0" } ] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [ { name: pn, shows: "0 0 0 0 0" } ] } }
    - { do: click, name: P, expect: { showsOf: [ { name: pn, shows: "0 0 0 0 0" } ] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [ { name: pn, shows: "0 0 0 0 0" } ] } }
    - { do: setBoolean, name: dis, value: false, expect: { showsOf: [ { name: pn, shows: "0 0 0 0 0" } ] } }
    - { do: click, name: uv1, expect: { showsOf: [ { name: pn, shows: "1 0 0 0 1" } ] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [ { name: pn, shows: "1 1 0 1 1" } ] } }
    - { do: click, name: P, expect: { showsOf: [ { name: pn, shows: "1 1 1 1 1" } ] } }
expectedFailures:
    cells:
        ref: "#2982"
        reason: "disabled is an unsupported attribute on an updateValue: each acts while it should be disabled"
        fails:
            - "after the load: unexpected error cells-unsupported-attribute"
            - "after step 1 (click): pn shows"
            - "after step 1 (click): unexpected error cells-unsupported-attribute"
            - "after step 2 (setBoolean): pn shows"
            - "after step 2 (setBoolean): unexpected error cells-unsupported-attribute"
            - "after step 3 (click): pn shows"
            - "after step 3 (click): unexpected error cells-unsupported-attribute"
            - "after step 4 (setBoolean): pn shows"
            - "after step 4 (setBoolean): unexpected error cells-unsupported-attribute"
            - "after step 5 (setBoolean): pn shows"
            - "after step 5 (setBoolean): unexpected error cells-unsupported-attribute"
            - "after step 6 (click): pn shows"
            - "after step 6 (click): unexpected error cells-unsupported-attribute"
            - "after step 7 (setBoolean): pn shows"
            - "after step 7 (setBoolean): unexpected error cells-unsupported-attribute"
            - "after step 8 (click): pn shows"
            - "after step 8 (click): unexpected error cells-unsupported-attribute"
```

```yaml case
name: triggerWith naming two actions fires after each
doenetML: <p name="p"><number name="n">1</number> <number name="k">1</number> <number name="m">1</number></p><updateValue name="a" target="$n" newValue="$n+1"/><updateValue name="b" target="$k" newValue="$k+1"/><updateValue target="$m" newValue="$m+10" triggerWith="$a $b"/>
expect: { showsOf: [ { name: p, shows: "1 1 1" } ] }
steps:
    - { do: click, name: a, expect: { showsOf: [ { name: p, shows: "2 1 11" } ] } }
    - { do: click, name: b, expect: { showsOf: [ { name: p, shows: "2 2 21" } ] } }
```

```yaml case
principle: SAVING-2.1
name: triggerWhen true at a reload doesn't fire, and its next change from false to true does
doenetML: <booleanInput name="b"/><number name="n">1</number><updateValue name="uv" target="$n" newValue="$n+1"/><updateValue target="$n" newValue="$n+10" triggerWhen="$b"/>
expect: { shows: "[false]1" }
steps:
    - { do: click, name: uv, expect: { shows: "[false]2" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true]12" } }
    - { do: reload, expect: { shows: "[true]12" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false]12" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true]22" } }
```

```yaml case
name: a callAction's and a triggerSet's triggerWhen fire on each change to true, as a point is dragged in and out of a quadrant, and what is chained to the callAction follows it
doenetML: |
    <graph><point name="P">(-1,2)</point></graph>
    <p name="v"><number name="n">0</number> <math name="x">x</math> <number name="k">0</number></p>
    <setup><updateValue name="uv" target="$n" newValue="$n+1"/></setup>
    <callAction name="ca" target="$uv" actionName="updateValue" triggerWhen="$P.x > 0 and $P.y > 0"/>
    <updateValue target="$k" newValue="$k+1" triggerWith="$ca"/>
    <triggerSet triggerWhen="$P.x > 0 and $P.y > 0"><updateValue target="$x" newValue="3$x" simplify/></triggerSet>
expect:
    showsOf:
        - { name: v, shows: "0 x 0" }
steps:
    - { do: drag, name: P, to: [3, -4], expect: { showsOf: [{ name: v, shows: "0 x 0" }] } }
    - { do: drag, name: P, to: [1, 7], expect: { showsOf: [{ name: v, shows: "1 3 x 1" }] } }
    - { do: drag, name: P, to: [5, 9], expect: { showsOf: [{ name: v, shows: "1 3 x 1" }] } }
    - { do: drag, name: P, to: [-3, 4], expect: { showsOf: [{ name: v, shows: "1 3 x 1" }] } }
    - { do: drag, name: P, to: [4, 2], expect: { showsOf: [{ name: v, shows: "2 9 x 2" }] } }
```

```yaml case
principle: ACTIONS-2.1
name: an updateValue's triggerWhen fires each time a dragged point enters a quadrant, not while it stays there, and what is chained to it follows it, reading what it left
doenetML: |
    <graph><point name="P">(-1,2)</point></graph>
    <p name="v"><math name="x">x</math> <math name="y">y</math> <math name="z">z</math></p>
    <updateValue name="trip" target="$x" newValue="3$x" simplify triggerWhen="$P.x > 0 and $P.y > 0"/>
    <updateValue target="$y" newValue="4$y" simplify triggerWith="$trip"/>
    <updateValue name="tripZ" target="$z" newValue="3$z" simplify triggerWhen="$P.x > 0 and $P.y > 0"/>
    <updateValue target="$z" newValue="4$z" simplify triggerWith="$tripZ"/>
expect:
    shows: "[graph: point] x y z"
steps:
    - { do: drag, name: P, to: [-1, -7], expect: { shows: "[graph: point] x y z" } }
    - { do: drag, name: P, to: [3, -4], expect: { shows: "[graph: point] x y z" } }
    - { do: drag, name: P, to: [1, 7], expect: { shows: "[graph: point] 3 x 4 y 12 z" } }
    - { do: drag, name: P, to: [5, 9], expect: { shows: "[graph: point] 3 x 4 y 12 z" } }
    - { do: drag, name: P, to: [-3, 4], expect: { shows: "[graph: point] 3 x 4 y 12 z" } }
    - { do: drag, name: P, to: [-6, 5], expect: { shows: "[graph: point] 3 x 4 y 12 z" } }
    - { do: drag, name: P, to: [4, 2], expect: { shows: "[graph: point] 9 x 16 y 144 z" } }
    - { do: drag, name: P, to: [9, 7], expect: { shows: "[graph: point] 9 x 16 y 144 z" } }
```

```yaml case
name: a click on a point fires a callAction and a triggerSet that name it, and a drag of it doesn't
doenetML: |
    <graph><point name="P">(-1,2)</point></graph>
    <p name="v"><number name="n">0</number> <math name="y">y</math></p>
    <setup><updateValue name="uv" target="$n" newValue="$n+1"/></setup>
    <callAction target="$uv" actionName="updateValue" triggerWhenObjectsClicked="$P"/>
    <triggerSet triggerWhenObjectsClicked="$P"><updateValue target="$y" newValue="4$y" simplify/></triggerSet>
expect:
    showsOf:
        - { name: v, shows: "0 y" }
steps:
    - do: drag
      name: P
      to: [3, -4]
      expect:
          showsOf:
              - { name: v, shows: "0 y" }
    - do: click
      name: P
      expect:
          showsOf:
              - { name: v, shows: "1 4 y" }
    - do: drag
      name: P
      to: [5, 9]
      expect:
          showsOf:
              - { name: v, shows: "1 4 y" }
    - do: click
      name: P
      expect:
          showsOf:
              - { name: v, shows: "2 16 y" }
```

```yaml case
name: a click on a point in an iteration of a repeat fires that iteration's callAction only
doenetML: |
    <repeat name="r" for="1 2">
      <graph><point name="P">(-1,2)</point></graph>
      <number name="n">0</number>
      <updateValue name="uv" target="$n" newValue="$n+1"/>
      <callAction target="$uv" actionName="updateValue" triggerWhenObjectsClicked="$P"/>
    </repeat>
expect: { shows: "[graph: point] 0 [graph: point] 0" }
steps:
    - { do: click, name: "r[1].P", expect: { shows: "[graph: point] 1 [graph: point] 0" } }
    - { do: click, name: "r[2].P", expect: { shows: "[graph: point] 1 [graph: point] 1" } }
    - { do: click, name: "r[2].P", expect: { shows: "[graph: point] 1 [graph: point] 2" } }
```

```yaml case
name: a disabled callAction acts by no click or trigger, nor does what is chained to it, until enabled
doenetML: |
    <graph><point name="P">(1,2)</point></graph>
    <booleanInput name="dis" prefill="true"/>
    <booleanInput name="b"/>
    <p name="ns"><number name="n1">0</number> <number name="n2">0</number> <number name="n3">0</number> <number name="n4">0</number> <number name="n5">0</number></p>
    <setup>
      <updateValue name="uv1" target="$n1" newValue="$n1+1"/>
      <updateValue name="uv2" target="$n2" newValue="$n2+1"/>
      <updateValue name="uv3" target="$n3" newValue="$n3+1"/>
      <updateValue name="uv4" target="$n4" newValue="$n4+1"/>
    </setup>
    <callAction name="ca" target="$uv1" actionName="updateValue" disabled="$dis"/>
    <callAction target="$uv2" actionName="updateValue" triggerWhen="$b" disabled="$dis"/>
    <callAction target="$uv3" actionName="updateValue" triggerWhenObjectsClicked="$P" disabled="$dis"/>
    <callAction target="$uv4" actionName="updateValue" triggerWith="$b" disabled="$dis"/>
    <updateValue target="$n5" newValue="$n5+1" triggerWith="$ca"/>
expect:
    showsOf:
        - { name: ns, shows: "0 0 0 0 0" }
steps:
    - do: click
      name: ca
      expect:
          showsOf:
              - { name: ns, shows: "0 0 0 0 0" }
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf:
              - { name: ns, shows: "0 0 0 0 0" }
    - do: setBoolean
      name: b
      value: false
      expect:
          showsOf:
              - { name: ns, shows: "0 0 0 0 0" }
    - do: click
      name: P
      expect:
          showsOf:
              - { name: ns, shows: "0 0 0 0 0" }
    - do: setBoolean
      name: dis
      value: false
      expect:
          showsOf:
              - { name: ns, shows: "0 0 0 0 0" }
    - do: click
      name: ca
      expect:
          showsOf:
              - { name: ns, shows: "1 0 0 0 1" }
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf:
              - { name: ns, shows: "1 1 0 1 1" }
    - do: setBoolean
      name: b
      value: false
      expect:
          showsOf:
              - { name: ns, shows: "1 1 0 2 1" }
    - do: click
      name: P
      expect:
          showsOf:
              - { name: ns, shows: "1 1 1 2 1" }
expectedFailures:
    cells:
        ref: "#2982"
        reason: "disabled is an unsupported attribute on a callAction: an error box at each, and every trigger acts"
        fails:
            - 'after the load: unexpected error cells-unsupported-attribute at "<callAction name=\"ca\"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<callAction target=\"$uv2\"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<callAction target=\"$uv3\"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - "after step 1 (click): ns shows"
            - 'after step 1 (click): unexpected error cells-unsupported-attribute at "<callAction name=\"ca\"'
            - 'after step 1 (click): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv2\"'
            - 'after step 1 (click): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv3\"'
            - 'after step 1 (click): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - "after step 2 (setBoolean): ns shows"
            - 'after step 2 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction name=\"ca\"'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv2\"'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv3\"'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - "after step 3 (setBoolean): ns shows"
            - 'after step 3 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction name=\"ca\"'
            - 'after step 3 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv2\"'
            - 'after step 3 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv3\"'
            - 'after step 3 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - "after step 4 (click): ns shows"
            - 'after step 4 (click): unexpected error cells-unsupported-attribute at "<callAction name=\"ca\"'
            - 'after step 4 (click): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv2\"'
            - 'after step 4 (click): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv3\"'
            - 'after step 4 (click): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - "after step 5 (setBoolean): ns shows"
            - 'after step 5 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction name=\"ca\"'
            - 'after step 5 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv2\"'
            - 'after step 5 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv3\"'
            - 'after step 5 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - "after step 6 (click): ns shows"
            - 'after step 6 (click): unexpected error cells-unsupported-attribute at "<callAction name=\"ca\"'
            - 'after step 6 (click): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv2\"'
            - 'after step 6 (click): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv3\"'
            - 'after step 6 (click): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - "after step 7 (setBoolean): ns shows"
            - 'after step 7 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction name=\"ca\"'
            - 'after step 7 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv2\"'
            - 'after step 7 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv3\"'
            - 'after step 7 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - "after step 8 (setBoolean): ns shows"
            - 'after step 8 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction name=\"ca\"'
            - 'after step 8 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv2\"'
            - 'after step 8 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv3\"'
            - 'after step 8 (setBoolean): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
            - "after step 9 (click): ns shows"
            - 'after step 9 (click): unexpected error cells-unsupported-attribute at "<callAction name=\"ca\"'
            - 'after step 9 (click): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv2\"'
            - 'after step 9 (click): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv3\"'
            - 'after step 9 (click): unexpected error cells-unsupported-attribute at "<callAction target=\"$uv4\"'
```

```yaml case
name: an updateValue with a trigger is not drawn, and acts when triggered
doenetML: |
    <booleanInput name="b"/>
    <graph><point name="P">(1,2)</point></graph>
    <p name="pn"><number name="n">0</number></p>
    <updateValue name="plain" target="$n" newValue="$n+1"><label>Plain</label></updateValue>
    <updateValue target="$n" newValue="$n+10" triggerWhen="$b"><label>When</label></updateValue>
    <updateValue target="$n" newValue="$n+100" triggerWith="$plain"><label>With</label></updateValue>
    <updateValue target="$n" newValue="$n+1000" triggerWhenObjectsClicked="$P"><label>Clicked</label></updateValue>
    <updateValue target="$n" newValue="$n+10000" triggerWhenObjectsFocused="$P"><label>Focused</label></updateValue>
expect: { shows: "[false] [graph: point] 0 Plain" }
steps:
    - { do: click, name: plain, expect: { shows: "[false] [graph: point] 101 Plain" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] [graph: point] 111 Plain" } }
    - { do: click, name: P, expect: { shows: "[true] [graph: point] 1111 Plain" } }
```

```yaml case
principle: DIAGNOSTICS-2.8
name: with triggerWhen, triggerWith and triggerWhenObjectsClicked are ignored, each with a warning
# Pinning: triggerWhen, not the triggers beside it, decides when the action acts; no principle decides which wins, and both cores agree.
doenetML: |
    <booleanInput name="b"/>
    <graph><point name="P">(1,2)</point></graph>
    <p name="pn"><number name="n">1</number> <number name="m">1</number></p>
    <updateValue name="a" target="$n" newValue="$n+1"/>
    <updateValue target="$m" newValue="$m+10" triggerWith="$a" triggerWhenObjectsClicked="$P" triggerWhen="$b"/>
expect:
    showsOf: [ { name: pn, shows: "1 1" } ]
    diagnostics:
        - { level: warning, marks: triggerWith="$a" }
        - { level: warning, marks: triggerWhenObjectsClicked="$P" }
steps:
    - do: click
      name: a
      expect:
          showsOf: [ { name: pn, shows: "2 1" } ]
          diagnostics:
              - { level: warning, marks: triggerWith="$a" }
              - { level: warning, marks: triggerWhenObjectsClicked="$P" }
    - do: click
      name: P
      expect:
          showsOf: [ { name: pn, shows: "2 1" } ]
          diagnostics:
              - { level: warning, marks: triggerWith="$a" }
              - { level: warning, marks: triggerWhenObjectsClicked="$P" }
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf: [ { name: pn, shows: "2 11" } ]
          diagnostics:
              - { level: warning, marks: triggerWith="$a" }
              - { level: warning, marks: triggerWhenObjectsClicked="$P" }
expectedFailures:
    js:
        ref: "#4114"
        reason: "the ignored triggers are silent: no warning"
        fails:
            - 'no warning at "triggerWith=\"$a\""'
            - 'no warning at "triggerWhenObjectsClicked=\"$P\""'
    cells:
        ref: "#4114"
        reason: "the ignored triggers are silent: no warning"
        fails:
            - 'no warning at "triggerWith=\"$a\""'
            - 'no warning at "triggerWhenObjectsClicked=\"$P\""'
```

```yaml case
name: an action with triggerWhen fires on it alone, not on the triggerWith written beside it
doenetML: |
    <booleanInput name="b"/>
    <p name="v"><number name="n">0</number> <number name="m1">0</number> <number name="m2">0</number> <number name="m3">0</number></p>
    <updateValue name="a" target="$n" newValue="$n+1"/>
    <setup><updateValue name="uv2" target="$m2" newValue="$m2+1"/></setup>
    <updateValue target="$m1" newValue="$m1+1" triggerWith="$a" triggerWhen="$b"/>
    <callAction target="$uv2" actionName="updateValue" triggerWith="$a" triggerWhen="$b"/>
    <triggerSet triggerWith="$a" triggerWhen="$b"><updateValue target="$m3" newValue="$m3+1"/></triggerSet>
expect:
    showsOf:
        - { name: v, shows: "0 0 0 0" }
    diagnostics: &w
        - { level: warning, marks: 'triggerWith="$a"' }
        - { level: warning, marks: 'triggerWith="$a"' }
        - { level: warning, marks: 'triggerWith="$a"' }
steps:
    - do: click
      name: a
      expect:
          showsOf:
              - { name: v, shows: "1 0 0 0" }
          diagnostics: *w
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf:
              - { name: v, shows: "1 1 1 1" }
          diagnostics: *w
    - do: click
      name: a
      expect:
          showsOf:
              - { name: v, shows: "2 1 1 1" }
          diagnostics: *w
expectedFailures:
    js:
        ref: "#4114"
        reason: "the ignored triggers are silent: no warning"
        fails:
            - 'after the load: no warning at "triggerWith=\"$a\""'
            - 'after step 1 (click): no warning at "triggerWith=\"$a\""'
            - 'after step 2 (setBoolean): no warning at "triggerWith=\"$a\""'
            - 'after step 3 (click): no warning at "triggerWith=\"$a\""'
    cells:
        ref: "#4114"
        reason: "the ignored triggers are silent: no warning"
        fails:
            - 'after the load: no warning at "triggerWith=\"$a\""'
            - 'after step 1 (click): no warning at "triggerWith=\"$a\""'
            - 'after step 2 (setBoolean): no warning at "triggerWith=\"$a\""'
            - 'after step 3 (click): no warning at "triggerWith=\"$a\""'
```

```yaml case
name: a button that something else triggers is not drawn, nor is an action in a triggerSet
doenetML: |
    <graph><point name="P">(1,2)</point></graph>
    <booleanInput name="b"/>
    <number name="n">0</number>
    <updateValue name="uv" target="$n" newValue="$n+1"><label>U</label></updateValue>
    <callAction name="c0" target="$uv" actionName="updateValue"><label>C0</label></callAction>
    <callAction target="$uv" actionName="updateValue" triggerWhen="$b"><label>C1</label></callAction>
    <callAction target="$uv" actionName="updateValue" triggerWith="$c0"><label>C2</label></callAction>
    <callAction target="$uv" actionName="updateValue" triggerWhenObjectsClicked="$P"><label>C3</label></callAction>
    <callAction target="$uv" actionName="updateValue" triggerWhenObjectsFocused="$P"><label>C4</label></callAction>
    <triggerSet><label>T0</label><updateValue target="$n" newValue="$n+1"><label>U5</label></updateValue><callAction target="$uv" actionName="updateValue"><label>C5</label></callAction></triggerSet>
    <triggerSet triggerWhen="$b"><label>T1</label><updateValue target="$n" newValue="$n+1"/></triggerSet>
    <updateValue target="$n" newValue="$n+1" triggerWhen="$b"><label>U1</label></updateValue>
expect:
    shows: "[graph: point] [false] 0 U C0 T0"
```

```yaml case
name: triggerWhenObjectsClicked on a circle counts its clicks, and not another circle's
doenetML: |
    <number name="n">0</number>
    <graph>
      <circle name="c" radius="1"/>
      <circle name="d" center="(3,3)" radius="1"/>
    </graph>
    <updateValue target="$n" newValue="$n+1" type="number" triggerWhenObjectsClicked="$c"/>
expect:
    shows: "0 [graph: circle, circle]"
steps:
    - do: click
      name: d
      expect: { shows: "0 [graph: circle, circle]" }
    - do: click
      name: c
      expect: { shows: "1 [graph: circle, circle]" }
expectedFailures:
    cells:
        ref: "#3346"
        reason: "a click on a circle isn't an action the core API translates"
        fails:
            - "after step 1 (click): Error: the cells bridge has no renderer action circle.circleClicked that the core API's adapter translates"
```

### ACTIONS-1.2: `newValue` is evaluated when the action runs, and changes its target as an input would

**Rule.** `newValue` is computed at the moment the action acts, from the values then, and written
to the target as a reader typing that value into an input bound to it would write it
(INTERACTION-1.1): a formula runs backward (INTERACTION-1.3), and the change is saved. A target
that the DoenetML shows can never take a change (a value computed by an operator that can't run
backward, a `fixed` component, a property that never takes a change, a tag with no value) makes an
action that can never act: an error at load, at the `<updateValue>`, with an error box in its
place. Only what the DoenetML decides counts: a target `fixed` by a value that can change
(`fixed="$b"`) refuses a click while it is fixed, with an info when clicked (DIAGNOSTICS-2.2), and
takes it once it isn't. A list target that takes no write (a `<sort>`, a `<sequence>`, a `fixed`
list) is ACTIONS-1.4's: an error at load too.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">1</number><updateValue name="uv" target="$n" newValue="$n+1"/>` | click `uv` twice: `3`; a reload: `3` |
| `<number name="n">2</number><number name="m">$n+1</number><updateValue name="uv" target="$m" newValue="10"/>` | shows `2 3`; click `uv`: `9 10` |
| `<number name="a">1</number><number name="b">2</number><number name="m">$a+$b</number><updateValue name="uv" target="$m" newValue="10"/>` | an error at the `<updateValue>`, an error box in its place: `1 2 3` |
| `<number name="n" fixed>1</number><updateValue name="uv" target="$n" newValue="5"/>` | an error at the `<updateValue>`, an error box in its place: `1` |
| `<booleanInput name="bi" prefill="true"/><number name="m" fixed="$bi">2</number><updateValue name="uv" target="$m" newValue="5"/>` | click `uv`: still `2`, an info at the `<updateValue>`; uncheck `bi`, click `uv`: `5` |

**Exceptions.** An input bound to such a target isn't an error but a warning at the binding
(INTERACTION-1.1): the input still shows the value, so it does something, while an action that can
never act does nothing. How a formula runs backward, and where it can't: INTERACTION-1.3,
INTERACTION-2.2. A write that some values of the target can't take (a list of another count):
ACTIONS-1.4.

**Related.** INTERACTION-1.1, INTERACTION-1.3, INTERACTION-1.5, ACTIONS-1.3, DIAGNOSTICS-2.2,
SAVING-2.1.

**Status.** Known violations: #4120 (an `<updateValue>` whose target can never take a change is
a button, not an error at load: the JavaScript core's click changes nothing, and the cells core
warns, `w0223`, at load), #4139 (the JavaScript core gives no info when a `fixed` a value
decides refuses a click), #4101 (the cells core's is a warning, not an info).

**Cases.**

```yaml case
name: newValue is evaluated when the action runs, and the change is saved
doenetML: <number name="n">1</number><updateValue name="uv" target="$n" newValue="$n+1"/>
expect: { shows: "1" }
steps:
    - do: click
      name: uv
      expect: { shows: "2" }
    - do: click
      name: uv
      expect: { shows: "3" }
    - do: reload
      expect: { shows: "3" }
```

```yaml case
name: a change to a formula runs backward, as an input's would
doenetML: <number name="n">2</number><number name="m">$n+1</number><updateValue name="uv" target="$m" newValue="10"/>
expect: { shows: 2 3 }
steps:
    - do: click
      name: uv
      expect: { shows: 9 10 }
```

```yaml case
name: a target computed by an operator that can't run backward is an error at load, an error box in place of the action
doenetML: <number name="a">1</number><number name="b">2</number><number name="m">$a+$b</number><updateValue name="uv" target="$m" newValue="10"/><number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect:
    shows: "1 2 3 ⟦⟧ 0"
    diagnostics:
        - { level: error, marks: '<updateValue name="uv" target="$m" newValue="10"/>' }
steps:
    - do: click
      name: freeClick
      expect:
          shows: "1 2 3 ⟦⟧ 1"
          diagnostics:
              - { level: error, marks: '<updateValue name="uv" target="$m" newValue="10"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "no error at load: the updateValue is a button whose click silently changes nothing"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"uv\"'
    cells:
        ref: "#4120"
        reason: "no error at load: the updateValue is a button"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"uv\"'
```

```yaml case
name: a fixed target is an error at load; a target fixed by a value that can change is an info when clicked
doenetML: <number name="n" fixed>1</number><updateValue name="uv" target="$n" newValue="5"/><booleanInput name="bi" prefill="true"/><number name="m" fixed="$bi">2</number><updateValue name="um" target="$m" newValue="5"/>
expect:
    shows: "1 ⟦⟧ [true] 2"
    diagnostics:
        - { level: error, marks: '<updateValue name="uv" target="$n" newValue="5"/>' }
steps:
    - do: click
      name: um
      expect:
          shows: "1 ⟦⟧ [true] 2"
          diagnostics:
              - { level: error, marks: '<updateValue name="uv" target="$n" newValue="5"/>' }
              - { level: info, marks: '<updateValue name="um" target="$m" newValue="5"/>' }
    - do: setBoolean
      name: bi
      value: false
      expect: { shows: "1 ⟦⟧ [false] 2" }
    - do: click
      name: um
      expect: { shows: "1 ⟦⟧ [false] 5" }
expectedFailures:
    js:
        ref: "#4120, #4139"
        reason: "no error at load: uv is a button whose click silently changes nothing; the click refused while bi is checked gives no info"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"uv\"'
            - 'after step 1 (click): no info at "<updateValue name=\"um\"'
            - "after step 2 (setBoolean): shows"
            - "after step 3 (click): shows"
    cells:
        ref: "#4120, #4101"
        reason: "no error at load: uv is a button, with a warning (w0223); the click refused while bi is checked is a warning, not an info"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv\"'
            - 'unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"uv\"'
            - 'after step 1 (click): no info at "<updateValue name=\"um\"'
            - 'unexpected warning doenet-w0223 at "<updateValue name=\"um\"'
            - "after step 2 (setBoolean): shows"
            - "after step 3 (click): shows"
```

```yaml case
name: a comparison target, a comparison of constants included, is an error at load
doenetML: <mathInput name="n" prefill="5"/><boolean name="c">$n > 3</boolean><updateValue name="uc" target="$c" newValue="false"/><boolean name="k">x > 1</boolean><updateValue name="uk" target="$k" newValue="true"/><number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect:
    shows: "[5] true ⟦⟧ false ⟦⟧ 0"
    diagnostics:
        - { level: error, marks: '<updateValue name="uc" target="$c" newValue="false"/>' }
        - { level: error, marks: '<updateValue name="uk" target="$k" newValue="true"/>' }
steps:
    - do: click
      name: freeClick
      expect:
          shows: "[5] true ⟦⟧ false ⟦⟧ 1"
          diagnostics:
              - { level: error, marks: '<updateValue name="uc" target="$c" newValue="false"/>' }
              - { level: error, marks: '<updateValue name="uk" target="$k" newValue="true"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "no error at load: uc and uk are buttons"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uc\"'
            - 'after the load: no error at "<updateValue name=\"uk\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"uc\"'
            - 'after step 1 (click): no error at "<updateValue name=\"uk\"'
    cells:
        ref: "#4120"
        reason: "no error at load: uc and uk are buttons, each with a warning (w0223)"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uc\"'
            - 'after the load: no error at "<updateValue name=\"uk\"'
            - 'unexpected warning doenet-w0223 at "<updateValue name=\"uc\"'
            - 'unexpected warning doenet-w0223 at "<updateValue name=\"uk\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"uc\"'
            - 'after step 1 (click): no error at "<updateValue name=\"uk\"'
```

```yaml case
name: a property, and a property of a property, is a target, and the change passes back to its source
doenetML: |
    <line through="$P $Q" name="l"/>
    <point name="P">(1,2)</point>
    <point name="Q">(3,4)</point>
    <updateValue name="uv0" target="$P.x" newValue="2$P.x"/>
    <updateValue name="uv1" target="$l.point1.x" newValue="2$P.x"/>
    <updateValue name="uv2" target="$l.points[1].x" newValue="2$P.x"/>
    <updateValue name="uv3" target="$l.points[1]" newValue="(3,7)"/>
expect: { references: [ { ref: $P, value: "(1,2)" }, { ref: $Q, value: "(3,4)" } ] }
steps:
    - { do: click, name: uv0, expect: { references: [ { ref: $P, value: "(2,2)" } ] } }
    - { do: click, name: uv1, expect: { references: [ { ref: $P, value: "(4,2)" } ] } }
    - { do: click, name: uv2, expect: { references: [ { ref: $P, value: "(8,2)" } ] } }
    - { do: click, name: uv3, expect: { references: [ { ref: $P, value: "(3,7)" }, { ref: $Q, value: "(3,4)" } ] } }
    - { do: click, name: uv1, expect: { references: [ { ref: $P, value: "(6,7)" } ] } }
    - { do: click, name: uv2, expect: { references: [ { ref: $P, value: "(12,7)" }, { ref: $Q, value: "(3,4)" } ] } }
```

```yaml case
name: what reads the target follows the change, a repeat's length included
doenetML: |
    <number name="count">2</number>
    <p name="p"><repeatForSequence length="$count" valueName="v"><number>$v^2</number></repeatForSequence></p>
    <updateValue name="uv" target="$count" newValue="2$count"/>
expect: { showsOf: [ { name: p, shows: "1, 4" } ] }
steps:
    - { do: click, name: uv, expect: { showsOf: [ { name: p, shows: "1, 4, 9, 16" } ] } }
    - { do: click, name: uv, expect: { showsOf: [ { name: p, shows: "1, 4, 9, 16, 25, 36, 49, 64" } ] } }
```

```yaml case
name: a target with no value, a paragraph, is an error at load, an error box in place of the action
doenetML: <p name="p">1</p><updateValue name="uv" target="$p" newValue="5"/><number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect:
    shows: "1⟦⟧0"
    diagnostics: [ { level: error, marks: '<updateValue name="uv" target="$p" newValue="5"/>' } ]
steps:
    - do: click
      name: freeClick
      expect:
          shows: "1⟦⟧1"
          diagnostics: [ { level: error, marks: '<updateValue name="uv" target="$p" newValue="5"/>' } ]
expectedFailures:
    js:
        ref: "#4120"
        reason: "no error at load: the updateValue is a button, whose click gives a warning (w0044) that the paragraph has no value"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"uv\"'
```

### ACTIONS-1.3: `newValue` is read as the target's type

**Rule.** An `<updateValue>` sets its target to `newValue`, read as the target's type. The type is
decided at load, as for any reference (TYPES-1.1): a bare `$b` is `b`'s tag, an input is what it
holds, and a property has its type. Authors don't write `type`.
- A `newValue` of a related type converts as REFERENCES-2.2 allows: a math written into a text
  target writes its text.
- **A `newValue` the target can't hold is refused:** `true` or a blank for a `<number>`, a math
  that doesn't parse for a `<math>`. When the DoenetML settles it, the action can never act: an
  error at load, at the `<updateValue>`, with an error box in its place (ACTIONS-1.2). It settles
  a literal `newValue`, and one reference of a type the target can't hold, whatever its value: to
  a boolean (`$b`, or `$bi` of a `<booleanInput>`) for a `<number>` or `<math>`, or to a number, a
  math or a text for a `<boolean>` (REFERENCES-2.2). A comparison, `newValue="$n != 0"`, sets a
  boolean from a number. When a value that can change decides it, there is an info at the
  `<updateValue>` when it is clicked (DIAGNOSTICS-2.2), and nothing changes.
- An `<integer>` refuses only what a `<number>` refuses: a number that isn't an integer sets it to
  that number rounded to the nearest integer, as it rounds its content, with no diagnostic, as a
  reader's entry is (INTERACTION-1.1).
- A target that may be of more than one type (a `<conditionalContent>` holding a `<number>` in one
  case and a `<boolean>` in another) is an error at load: `newValue` is one value, read one way,
  and nothing changes.
- A target whose type the DoenetML doesn't decide is TYPES-2.3's error at load, at the `target`.
- A written `type` that agrees with the target is allowed but unneeded. One that disagrees is an
  error at load, naming the target's type, and is ignored.
- A `<choiceInput>` target stands for the text of its choice (REFERENCES-1.3): `newValue` is read
  as a text and selects the choice with that text, as a reader clicking it would. A text that
  matches no choice is refused, and nothing changes. When the DoenetML fixes the choices (each
  choice's text written, none from a value that can change, none in a composite whose choice can
  change) and `newValue` is written, the action can never act: an error at load, at the
  `<updateValue>`, naming the choices, with an error box in its place (ACTIONS-1.2). When the
  choices, a choice's text or `newValue` can change, it is an info when clicked, naming the choices
  (DIAGNOSTICS-2.2). With `selectMultiple`, `newValue` is a list of texts.
- An update that can't be applied is reported, never silent, and never stops the document.

**Examples.**
| Written | Result |
|---|---|
| `<boolean name="b">false</boolean><updateValue name="uv" target="$b" newValue="true"/>` | click `uv`: `true` |
| `<textInput name="ti" prefill="hi"/><updateValue name="uv" target="$ti" newValue="bye now"/>` | click `uv`: the input holds `bye now` |
| `<math name="m">x+1</math><text name="t">a</text><updateValue name="uv" target="$t" newValue="$m"/>` | click `uv`: `t` shows `x + 1` |
| `<number name="n">1</number><updateValue name="uv" target="$n" newValue="true"/>` | an error at the `<updateValue>`, an error box in its place: `1` |
| `<booleanInput name="bi"/><number name="n">1</number><updateValue name="uv" target="$n" newValue="$bi"/>` | an error at the `<updateValue>`, an error box in its place: `[false] 1` |
| `<number name="n">1</number><boolean name="b">false</boolean><updateValue name="uv" target="$b" newValue="$n"/>` | an error at the `<updateValue>`, an error box in its place: `1 false` |
| `<integer name="j">5</integer><updateValue name="uv" target="$j" newValue="2.5"/>` | shows `5`, no diagnostic; click `uv`: `3` |
| `<booleanInput name="bi"/><conditionalContent name="cc"><case condition="$bi"><number name="n">1</number></case><else><boolean name="b">false</boolean></else></conditionalContent><updateValue name="uv" target="$cc" newValue="true"/>` | an error at the `<updateValue>` (today `e0097`), an error box after it; click `uv`: nothing changes |
| `<number name="n">1</number><updateValue name="uv" target="$n" newValue="2" type="text"/>` | an error at `type="text"` (today `e0096`), an error box after the tag; click `uv`: `2` |
| the same, with `type="number"` | no diagnostic; click `uv`: `2` |
| `<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><p>$ci</p><updateValue name="uv" target="$ci" newValue="b"/><updateValue name="uv2" target="$ci" newValue="c"/>` | an error at `uv2`, whose `c` names no choice, an error box in its place; click `uv`: `b` is chosen, and the `<p>` shows `b` |
| `<textInput name="t" prefill="x"/><choiceInput name="ci"><choice>a</choice><choice>$t</choice></choiceInput><updateValue name="uv" target="$ci" newValue="c"/>` | click `uv`: nothing is chosen, an info at `uv`; type `c` in `t`, click `uv`: `c` is chosen |
| `<textInput name="t" prefill="hello"/><number name="n">1</number><updateValue name="uv" target="$n" newValue="$t"/>` | click `uv`: `1`, an info at `uv`; type `5` in `t`, click `uv`: `5` |

**Exceptions.** A list target: ACTIONS-1.4. Which types are related: REFERENCES-2.2.

**Why.** A value takes only what it can hold, whoever writes it: an `<updateValue>` is refused as a
reader's entry is (INTERACTION-1.1).

**Related.** TYPES-1.1, TYPES-2.3, REFERENCES-1.3, REFERENCES-2.2, ACTIONS-1.4, INTERACTION-1.1,
DIAGNOSTICS-1.2.

**Status.** Known violations: #2706 (a `<choiceInput>` target is ignored, and the targets the load
doesn't read yet: a `<collect>`, a `<sequence>`, a wrapper made by `extend` or `copy`), #2825 (the
errors show no error box), #4120 (a literal `newValue` the target can't hold is a warning at load,
`w0203`, not an error, and the `<updateValue>` a button; one reference of a type the target can't
hold is the same on the JavaScript core, and on the cells core has no diagnostic, and sets a
`<boolean>` from a number or a text; a literal `newValue` naming no choice of written choices is no
error), #3190 (the JavaScript core: a `newValue` from a value that can change
that the target can't hold isn't refused: a `<number>` shows `NaN`), #4147 (the cells core writes
a wrong number for such a text), #3770 (the cells core: a `<choiceInput>` target chooses nothing,
and gives no info for a text naming no choice).

**Cases.**

```yaml case
name: newValue is read as a boolean for a boolean target
doenetML: <boolean name="b">false</boolean><updateValue name="uv" target="$b" newValue="true"/><updateValue name="setFalse" target="$b" newValue="false" type="boolean"/><updateValue name="flip" target="$b" newValue="not $b" type="boolean"/>
expect: { shows: "false" }
steps:
    - do: click
      name: uv
      expect: { shows: "true" }
    - { do: click, name: uv, expect: { shows: "true" } }
    - { do: click, name: setFalse, expect: { shows: "false" } }
    - { do: click, name: setFalse, expect: { shows: "false" } }
    - { do: click, name: flip, expect: { shows: "true" } }
    - { do: click, name: flip, expect: { shows: "false" } }
```

```yaml case
name: an input target takes newValue as what it holds
doenetML: <textInput name="ti" prefill="hi"/><updateValue name="uv" target="$ti" newValue="bye now"/>
expect: { shows: "[hi]" }
steps:
    - do: click
      name: uv
      expect: { shows: "[bye now]" }
expectedFailures:
    cells:
        ref: "#3592"
        reason: "newValue isn't read as a text: the text input is left empty, []"
        fails:
            - "after step 1 (click): shows"
```

```yaml case
name: a math written into a text target writes its text
doenetML: <math name="m">x+1</math><text name="t">a</text><updateValue name="uv" target="$t" newValue="$m"/>
expect: { shows: x + 1 a }
steps:
    - do: click
      name: uv
      expect: { shows: x + 1 x + 1 }
expectedFailures:
    cells:
        ref: "#3592"
        reason: "a math newValue isn't written as its text: the text becomes empty"
        fails:
            - "after step 1 (click): shows"
```

```yaml case
name: "true for a number target is an error at load, an error box in place of the action"
doenetML: <number name="n">1</number><updateValue name="uv" target="$n" newValue="true"/><number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect:
    shows: "1 ⟦⟧ 0"
    diagnostics:
        - { level: error, marks: '<updateValue name="uv" target="$n" newValue="true"/>' }
steps:
    - do: click
      name: freeClick
      expect:
          shows: "1 ⟦⟧ 1"
          diagnostics:
              - { level: error, marks: '<updateValue name="uv" target="$n" newValue="true"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "a warning at load (w0203), not an error: the updateValue is a button"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv\"'
            - 'unexpected warning doenet-w0203 at "<updateValue name=\"uv\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"uv\"'
    cells:
        ref: "#4120"
        reason: "a warning at load (w0203), not an error: the updateValue is a button"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv\"'
            - 'unexpected warning doenet-w0203 at "<updateValue name=\"uv\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"uv\"'
```

```yaml case
principle: REFERENCES-2.2
name: a newValue that is one reference to a boolean is an error at load for a number or math target, an error box in place of the action
doenetML: |
    <boolean name="b">true</boolean><booleanInput name="bi"/>
    <p name="pv"><number name="n">1</number> <math name="m">x</math></p>
    <p name="p1"><updateValue name="un" target="$n" newValue="$b"/></p>
    <p name="p2"><updateValue name="um" target="$m" newValue="$b"/></p>
    <p name="p3"><updateValue name="ui" target="$n" newValue="$bi"/></p>
    <number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect:
    showsOf:
        - { name: pv, shows: "1 x" }
        - { name: p1, shows: "⟦⟧" }
        - { name: p2, shows: "⟦⟧" }
        - { name: p3, shows: "⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="un" target="$n" newValue="$b"/>' }
        - { level: error, marks: '<updateValue name="um" target="$m" newValue="$b"/>' }
        - { level: error, marks: '<updateValue name="ui" target="$n" newValue="$bi"/>' }
steps:
    - do: click
      name: freeClick
      expect:
          showsOf:
              - { name: pv, shows: "1 x" }
              - { name: free, shows: "1" }
          diagnostics:
              - { level: error, marks: '<updateValue name="un" target="$n" newValue="$b"/>' }
              - { level: error, marks: '<updateValue name="um" target="$m" newValue="$b"/>' }
              - { level: error, marks: '<updateValue name="ui" target="$n" newValue="$bi"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "a warning at the reference (w0203), not an error: each updateValue is a button"
        fails:
            - 'after the load: p1 shows'
            - 'after the load: p2 shows'
            - 'after the load: p3 shows'
            - 'after the load: no error at "<updateValue name=\"un\"'
            - 'after the load: no error at "<updateValue name=\"um\"'
            - 'after the load: no error at "<updateValue name=\"ui\"'
            - 'after the load: unexpected warning doenet-w0203 at "$b"'
            - 'after the load: unexpected warning doenet-w0203 at "$bi"'
            - 'after step 1 (click): no error at "<updateValue name=\"un\"'
            - 'after step 1 (click): no error at "<updateValue name=\"um\"'
            - 'after step 1 (click): no error at "<updateValue name=\"ui\"'
            - 'after step 1 (click): unexpected warning doenet-w0203 at "$b"'
            - 'after step 1 (click): unexpected warning doenet-w0203 at "$bi"'
    cells:
        ref: "#4120"
        reason: "no diagnostic at load: each updateValue is a button"
        fails:
            - 'after the load: p1 shows'
            - 'after the load: p2 shows'
            - 'after the load: p3 shows'
            - 'after the load: no error at "<updateValue name=\"un\"'
            - 'after the load: no error at "<updateValue name=\"um\"'
            - 'after the load: no error at "<updateValue name=\"ui\"'
            - 'after step 1 (click): no error at "<updateValue name=\"un\"'
            - 'after step 1 (click): no error at "<updateValue name=\"um\"'
            - 'after step 1 (click): no error at "<updateValue name=\"ui\"'
```

```yaml case
principle: REFERENCES-2.2
name: a newValue that is one reference to a number, a math or a text is an error at load for a boolean target, an error box in place of the action
doenetML: |
    <number name="n">1</number><text name="t">true</text><textInput name="ti" prefill="true"/><math name="m">x</math>
    <p name="pv"><boolean name="b">false</boolean></p>
    <p name="p1"><updateValue name="un" target="$b" newValue="$n"/></p>
    <p name="p2"><updateValue name="ut" target="$b" newValue="$t"/></p>
    <p name="p3"><updateValue name="ui" target="$b" newValue="$ti"/></p>
    <p name="p4"><updateValue name="um" target="$b" newValue="$m"/></p>
    <updateValue name="ok" target="$b" newValue="$t = true"/>
expect:
    showsOf:
        - { name: pv, shows: "false" }
        - { name: p1, shows: "⟦⟧" }
        - { name: p2, shows: "⟦⟧" }
        - { name: p3, shows: "⟦⟧" }
        - { name: p4, shows: "⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="un" target="$b" newValue="$n"/>' }
        - { level: error, marks: '<updateValue name="ut" target="$b" newValue="$t"/>' }
        - { level: error, marks: '<updateValue name="ui" target="$b" newValue="$ti"/>' }
        - { level: error, marks: '<updateValue name="um" target="$b" newValue="$m"/>' }
steps:
    - do: click
      name: ok
      expect:
          showsOf:
              - { name: pv, shows: "true" }
          diagnostics:
              - { level: error, marks: '<updateValue name="un" target="$b" newValue="$n"/>' }
              - { level: error, marks: '<updateValue name="ut" target="$b" newValue="$t"/>' }
              - { level: error, marks: '<updateValue name="ui" target="$b" newValue="$ti"/>' }
              - { level: error, marks: '<updateValue name="um" target="$b" newValue="$m"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "a warning at newValue (w0203), not an error: each updateValue is a button"
        fails:
            - 'after the load: p1 shows'
            - 'after the load: p2 shows'
            - 'after the load: p3 shows'
            - 'after the load: p4 shows'
            - 'after the load: no error at "<updateValue name=\"un\"'
            - 'after the load: no error at "<updateValue name=\"ut\"'
            - 'after the load: no error at "<updateValue name=\"ui\"'
            - 'after the load: no error at "<updateValue name=\"um\"'
            - 'after the load: unexpected warning doenet-w0203 at "newValue=\"$n\""'
            - 'after the load: unexpected warning doenet-w0203 at "newValue=\"$t\""'
            - 'after the load: unexpected warning doenet-w0203 at "newValue=\"$ti\""'
            - 'after the load: unexpected warning doenet-w0203 at "newValue=\"$m\""'
            - 'after step 1 (click): no error at "<updateValue name=\"un\"'
            - 'after step 1 (click): no error at "<updateValue name=\"ut\"'
            - 'after step 1 (click): no error at "<updateValue name=\"ui\"'
            - 'after step 1 (click): no error at "<updateValue name=\"um\"'
            - 'after step 1 (click): unexpected warning doenet-w0203 at "newValue=\"$n\""'
            - 'after step 1 (click): unexpected warning doenet-w0203 at "newValue=\"$t\""'
            - 'after step 1 (click): unexpected warning doenet-w0203 at "newValue=\"$ti\""'
            - 'after step 1 (click): unexpected warning doenet-w0203 at "newValue=\"$m\""'
    cells:
        ref: "#4120"
        reason: "no diagnostic at load: each updateValue is a button, whose click sets the boolean"
        fails:
            - 'after the load: p1 shows'
            - 'after the load: p2 shows'
            - 'after the load: p3 shows'
            - 'after the load: p4 shows'
            - 'after the load: no error at "<updateValue name=\"un\"'
            - 'after the load: no error at "<updateValue name=\"ut\"'
            - 'after the load: no error at "<updateValue name=\"ui\"'
            - 'after the load: no error at "<updateValue name=\"um\"'
            - 'after step 1 (click): no error at "<updateValue name=\"un\"'
            - 'after step 1 (click): no error at "<updateValue name=\"ut\"'
            - 'after step 1 (click): no error at "<updateValue name=\"ui\"'
            - 'after step 1 (click): no error at "<updateValue name=\"um\"'
```

```yaml case
name: "a non-integer newValue sets an integer target rounded, with no diagnostic"
doenetML: <integer name="j">5</integer><updateValue name="uv" target="$j" newValue="2.5"/><number name="k">5</number><updateValue name="uvk" target="$k" newValue="2.5"/><integer name="m">5</integer><updateValue name="uvm" target="$m" newValue="-6.5"/>
expect: { shows: "5 5 5" }
steps:
    - do: click
      name: uvk
      expect: { shows: "5 2.5 5" }
    - do: click
      name: uv
      expect: { shows: "3 2.5 5" }
    - do: click
      name: uvm
      expect: { shows: "3 2.5 -6" }
```

```yaml case
name: targets of more than one type are an error at load, and nothing changes
doenetML: <booleanInput name="bi"/><conditionalContent name="cc"><case condition="$bi"><number name="n">1</number></case><else><boolean name="b">false</boolean></else></conditionalContent><updateValue name="uv" target="$cc" newValue="true"/><number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect:
    shows: "[false] false ⟦e0097⟧ 0"
    diagnostics:
        - level: error
          marks: <updateValue name="uv" target="$cc" newValue="true"/>
          code: doenet-e0097
steps:
    - do: click
      name: uv
      expect:
          shows: "[false] false ⟦e0097⟧ 0"
          diagnostics:
              - level: error
                marks: <updateValue name="uv" target="$cc" newValue="true"/>
                code: doenet-e0097
    - do: click
      name: freeClick
      expect:
          showsOf:
              - { name: free, shows: "1" }
          diagnostics:
              - { level: error, marks: '<updateValue name="uv" target="$cc" newValue="true"/>', code: doenet-e0097 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "the error shows no box"
        fails:
            - "after the load: shows"
            - "after step 1 (click): shows"
    cells:
        ref: "#3163"
        reason: "the reference to the conditionalContent is refused as having no value (cells-no-default-prop)"
        fails:
            - "after step 1 (click): Error: no click for a <_error>"
```

```yaml case
name: targets of more than one type change nothing, even a value the one shown would take
doenetML: <booleanInput name="bi" prefill="true"/><conditionalContent name="cc"><case condition="$bi"><number name="n">1</number></case><else><boolean name="b">false</boolean></else></conditionalContent><updateValue name="uv" target="$cc" newValue="5"/>
expect:
    shows: "[true] 1 ⟦e0097⟧"
    diagnostics:
        - { level: error, marks: <updateValue name="uv" target="$cc" newValue="5"/>, code: doenet-e0097 }
steps:
    - do: click
      name: uv
      expect:
          shows: "[true] 1 ⟦e0097⟧"
          diagnostics:
              - { level: error, marks: <updateValue name="uv" target="$cc" newValue="5"/>, code: doenet-e0097 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "the error shows no box"
        fails:
            - "after the load: shows"
            - "after step 1 (click): shows"
    cells:
        ref: "#4096"
        reason: "a conditionalContent as a target is refused as having no value: the updateValue is an error box, which can't be clicked"
        fails:
            - "after step 1 (click): Error: no click for a <_error>"
```

```yaml case
name: a written type that disagrees with the target is an error, and is ignored
doenetML: <number name="n">1</number><updateValue name="uv" target="$n" newValue="2" type="text"/>
expect:
    shows: 1 ⟦e0096⟧
    diagnostics:
        - { level: error, marks: type="text", code: doenet-e0096 }
steps:
    - do: click
      name: uv
      expect:
          shows: 2 ⟦e0096⟧
          diagnostics:
              - { level: error, marks: type="text", code: doenet-e0096 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "the error shows no box"
        fails:
            - "after the load: shows"
            - "after step 1 (click): shows"
    cells:
        ref: "#3163"
        reason: "no error, and the click makes the number 10"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "type=\"text\""'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "type=\"text\""'
```

```yaml case
name: a written type that agrees is allowed
doenetML: <number name="n">1</number><updateValue name="uv" target="$n" newValue="1+1" type="number"/>
expect: { shows: "1" }
steps:
    - do: click
      name: uv
      expect: { shows: "2" }
```

```yaml case
name: a choice input target chooses the choice with that text
doenetML: <choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><p>$ci</p><updateValue name="uv" target="$ci" newValue="b"/>
expect: { shows: "[] ＿" }
steps:
    - do: click
      name: uv
      expect: { shows: "[b] b" }
expectedFailures:
    js:
        ref: "#2706"
        reason: "a choice input target is ignored, with a warning that it has no value (w0044)"
        fails:
            - "after step 1 (click): shows"
            - 'unexpected warning doenet-w0044 at "<updateValue name=\"uv\" target=\"$ci\" newValue=\"b\"/>"'
    cells:
        ref: "#3770"
        reason: "the click chooses nothing; with nothing chosen $ci is an empty text (#3722)"
        fails:
            - "after the load: shows"
            - "after step 1 (click): shows"
```

```yaml case
name: a literal newValue naming no choice of written choices is an error at load, an error box in place of the action
doenetML: <choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><p>$ci</p><updateValue name="uv2" target="$ci" newValue="c"/><updateValue name="uv" target="$ci" newValue="b"/>
expect:
    shows: "[] ＿ ⟦⟧"
    diagnostics:
        - { level: error, marks: <updateValue name="uv2" target="$ci" newValue="c"/> }
steps:
    - do: choose
      name: ci
      text: a
      expect:
          shows: "[a] a ⟦⟧"
          diagnostics:
              - { level: error, marks: <updateValue name="uv2" target="$ci" newValue="c"/> }
    - do: click
      name: uv
      expect:
          shows: "[b] b ⟦⟧"
          diagnostics:
              - { level: error, marks: <updateValue name="uv2" target="$ci" newValue="c"/> }
expectedFailures:
    js:
        ref: "#4120"
        reason: "no error at load: uv2 is a button; a choice input target is ignored, with a warning that it has no value (w0044, #2706)"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv2\" target=\"$ci\" newValue=\"c\"/>"'
            - "after step 1 (choose): shows"
            - 'after step 1 (choose): no error at "<updateValue name=\"uv2\" target=\"$ci\" newValue=\"c\"/>"'
            - "after step 2 (click): shows"
            - 'after step 2 (click): no error at "<updateValue name=\"uv2\" target=\"$ci\" newValue=\"c\"/>"'
            - 'after step 2 (click): unexpected warning doenet-w0044 at "<updateValue name=\"uv\" target=\"$ci\" newValue=\"b\"/>"'
    cells:
        ref: "#4120"
        reason: "no error at load: uv2 is a button; the click of uv chooses nothing, with a warning (#3770); with nothing chosen $ci is an empty text (#3722)"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv2\" target=\"$ci\" newValue=\"c\"/>"'
            - "after step 1 (choose): shows"
            - 'after step 1 (choose): no error at "<updateValue name=\"uv2\" target=\"$ci\" newValue=\"c\"/>"'
            - "after step 2 (click): shows"
            - 'after step 2 (click): no error at "<updateValue name=\"uv2\" target=\"$ci\" newValue=\"c\"/>"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\" target=\"$ci\" newValue=\"b\"/>"'
```

```yaml case
name: a newValue from a value that can change that the target can't hold is an info when clicked, and nothing changes
doenetML: <textInput name="t" prefill="hello"/><number name="n">1</number><updateValue name="uv" target="$n" newValue="$t"/>
expect: { shows: "[hello] 1" }
steps:
    - do: click
      name: uv
      expect:
          shows: "[hello] 1"
          diagnostics:
              - { level: info, marks: <updateValue name="uv" target="$n" newValue="$t"/> }
    - do: typeText
      name: t
      value: "5"
      expect: { shows: "[5] 1" }
    - do: click
      name: uv
      expect: { shows: "[5] 5" }
expectedFailures:
    js:
        ref: "#3190"
        reason: "the click isn't refused: the number shows NaN, with no info"
        fails:
            - "after step 1 (click): shows"
            - 'after step 1 (click): no info at "<updateValue name=\"uv\" target=\"$n\" newValue=\"$t\"/>"'
            - "after step 2 (typeText): shows"
    cells:
        ref: "#4147"
        reason: "the click writes a wrong number (6 for hello, then 15 for 5 over the 6), with no info"
        fails:
            - "after step 1 (click): shows"
            - 'after step 1 (click): no info at "<updateValue name=\"uv\" target=\"$n\" newValue=\"$t\"/>"'
            - "after step 2 (typeText): shows"
            - "after step 3 (click): shows"
```

```yaml case
name: "1 for a boolean target is an error at load, an error box in place of the action"
doenetML: <boolean name="b">true</boolean><updateValue name="uv" target="$b" newValue="1"/><boolean name="free">false</boolean><updateValue name="freeClick" target="$free" newValue="not $free"/>
expect:
    shows: "true ⟦⟧ false"
    diagnostics:
        - { level: error, marks: '<updateValue name="uv" target="$b" newValue="1"/>' }
steps:
    - do: click
      name: freeClick
      expect:
          shows: "true ⟦⟧ true"
          diagnostics:
              - { level: error, marks: '<updateValue name="uv" target="$b" newValue="1"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "a warning at load (w0203) at newValue, not an error at the updateValue: the updateValue is a button"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv\"'
            - 'unexpected warning doenet-w0203 at "newValue=\"1\""'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"uv\"'
    cells:
        ref: "#4120"
        reason: "no error at load: the updateValue is a button"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"uv\"'
```

```yaml case
name: a boolean input, its value, and a boolean bound to one take newValue as a boolean
doenetML: |
    <booleanInput name="bi1" prefill="true"/> <booleanInput name="bi2" prefill="true"/> <booleanInput name="bi3" prefill="true"/> <boolean name="b">$bi3</boolean>
    <updateValue name="u1" target="$bi1" newValue="false"/>
    <updateValue name="u2" target="$bi2.value" newValue="false"/>
    <updateValue name="u3" target="$b" newValue="false"/>
expect: { shows: "[true] [true] [true] true" }
steps:
    - { do: click, name: u1, expect: { shows: "[false] [true] [true] true" } }
    - { do: click, name: u2, expect: { shows: "[false] [false] [true] true" } }
    - { do: click, name: u3, expect: { shows: "[false] [false] [false] false" } }
```

```yaml case
principle: INTERACTION-1.8
name: a text input's value and immediateValue, and a code editor, take newValue as a text; the immediateValue isn't entered
doenetML: |
    <textInput name="ti" prefill="hi"/> <textInput name="ti2" prefill="hi"/> <codeEditor name="ce" prefill="hi"/>
    <updateValue name="u1" target="$ti.immediateValue" newValue="bye now"/>
    <updateValue name="u2" target="$ti2.value" newValue="so long"/>
    <updateValue name="u3" target="$ce" newValue="see you"/>
expect:
    references:
        - { ref: $ti, value: hi }
        - { ref: $ce, value: hi }
steps:
    - do: click
      name: u1
      expect:
          references:
              - { ref: $ti.immediateValue, value: bye now }
              - { ref: $ti, value: hi }
    - do: click
      name: u2
      expect:
          references:
              - { ref: $ti2, value: so long }
    - do: click
      name: u3
      expect:
          references:
              - { ref: $ce, value: see you }
expectedFailures:
    cells:
        ref: "#3592"
        reason: "newValue isn't read as a text: each text target is emptied"
        fails:
            - "after step 1 (click): $ti.immediateValue is"
            - "after step 1 (click): $ti is"
            - "after step 2 (click): $ti2 is"
            - "after step 3 (click): $ce is"
```

```yaml case
principle: INHERITANCE-1.9
name: a label, and a point's label, take newValue as a text
doenetML: |
    <label name="l">Hello</label> <point name="P"><label>A</label></point>
    <updateValue name="u1" target="$l" newValue="Bye now"/>
    <updateValue name="u2" target="$P.label" newValue="B c"/>
expect:
    references:
        - { ref: $l, value: Hello }
        - { ref: $P.label, value: A }
steps:
    - { do: click, name: u1, expect: { references: [ { ref: $l, value: Bye now } ] } }
    - { do: click, name: u2, expect: { references: [ { ref: $P.label, value: B c } ] } }
expectedFailures:
    cells:
        ref: "#2984"
        reason: "a label is no value an updateValue can write: each is emptied"
        fails:
            - "after step 1 (click): $l is"
            - "after step 2 (click): $P.label is"
```

```yaml case
name: math and number agree with each other, and a type's letter case doesn't matter
doenetML: |
    <number name="n">1</number> <math name="m">1</math> <text name="t">a</text>
    <updateValue name="u1" target="$n" newValue="1+1" type="math"/>
    <updateValue name="u2" target="$m" newValue="x+y" type="number"/>
    <updateValue name="u3" target="$t" newValue="b c" type="Text"/>
expect: { shows: "1 1 a" }
steps:
    - { do: click, name: u1, expect: { shows: "2 1 a" } }
    - { do: click, name: u2, expect: { shows: "2 x + y a" } }
    - { do: click, name: u3, expect: { shows: "2 x + y b c" } }
expectedFailures:
    cells:
        ref: "#4099"
        reason: "newValue is read as the written type number, not as the math target: the math becomes a blank"
        fails:
            - "after step 2 (click): shows"
            - "after step 3 (click): shows"
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a type that names no type is an error at type, and is ignored
doenetML: <text name="t">a</text><updateValue name="uv" target="$t" newValue="f g" type="banana"/>
expect:
    shows: "a⟦⟧"
    diagnostics: [ { level: error, marks: type="banana" } ]
steps:
    - do: click
      name: uv
      expect:
          shows: "f g⟦⟧"
          diagnostics: [ { level: error, marks: type="banana" } ]
expectedFailures:
    js:
        ref: "#2825"
        reason: "the error shows no box"
        fails:
            - "after the load: shows"
            - "after step 1 (click): shows"
    cells:
        ref: "#4099"
        reason: "the type is unsupported: the whole updateValue is an error box (cells-unsupported)"
        fails:
            - 'after the load: no error at "type=\"banana\""'
            - "after the load: unexpected error cells-unsupported"
            - "after step 1 (click): Error: no click for a <_error>"
```

```yaml case
name: "true for a math target is an error at load, an error box in place of the action"
doenetML: <math name="m">1</math> <point name="P">(1,2)</point><updateValue name="u1" target="$m" newValue=" TRUE "/><updateValue name="u2" target="$P.x" newValue="false"/><number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect:
    shows: "1 (1, 2) ⟦⟧ ⟦⟧ 0"
    references: [ { ref: $m, value: 1 }, { ref: $P.x, value: 1 } ]
    diagnostics:
        - { level: error, marks: '<updateValue name="u1" target="$m" newValue=" TRUE "/>' }
        - { level: error, marks: '<updateValue name="u2" target="$P.x" newValue="false"/>' }
steps:
    - do: click
      name: freeClick
      expect:
          shows: "1 (1, 2) ⟦⟧ ⟦⟧ 1"
          diagnostics:
              - { level: error, marks: '<updateValue name="u1" target="$m" newValue=" TRUE "/>' }
              - { level: error, marks: '<updateValue name="u2" target="$P.x" newValue="false"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "a warning at load (w0203), not an error: each updateValue is a button"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"u1\"'
            - 'after the load: no error at "<updateValue name=\"u2\"'
            - 'unexpected warning doenet-w0203 at "<updateValue name=\"u1\"'
            - 'unexpected warning doenet-w0203 at "<updateValue name=\"u2\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"u1\"'
            - 'after step 1 (click): no error at "<updateValue name=\"u2\"'
    cells:
        ref: "#4120"
        reason: "no error at load: each updateValue is a button, with a warning (w0203) for the coordinate only"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"u1\"'
            - 'after the load: no error at "<updateValue name=\"u2\"'
            - 'unexpected warning doenet-w0203 at "<updateValue name=\"u2\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"u1\"'
            - 'after step 1 (click): no error at "<updateValue name=\"u2\"'
```

```yaml case
name: cases that all hold one type, and a select of one option, decide the type
doenetML: |
    <booleanInput name="bi" prefill="true"/>
    <p name="pc"><conditionalContent name="cc"><case condition="$bi"><boolean name="b">false</boolean></case><else><boolean name="c">false</boolean></else></conditionalContent></p>
    <p name="ps"><select name="s"><option><text name="t">a</text></option></select></p>
    <updateValue name="u1" target="$cc" newValue="true"/>
    <updateValue name="u2" target="$s" newValue="b c"/>
expect:
    showsOf:
        - { name: pc, shows: "false" }
        - { name: ps, shows: "a" }
steps:
    - { do: click, name: u1, expect: { showsOf: [ { name: pc, shows: "true" } ] } }
    - { do: click, name: u2, expect: { showsOf: [ { name: ps, shows: "b c" } ] } }
expectedFailures:
    cells:
        ref: "#4096"
        reason: "a conditionalContent or a select as a target is refused as having no value (cells-no-default-prop): an error box"
        fails:
            - "after the load: unexpected error cells-no-default-prop"
            - "after step 1 (click): Error: no click for a <_error>"
```

```yaml case
name: newValue is read as the type of what a group of one, an iteration or a list entry stands for
doenetML: |
    <p name="p1"><group name="g"><boolean name="b1">false</boolean></group></p>
    <p name="p2"><repeat name="r" for="1 2" valueName="v"><boolean name="b">false</boolean></repeat></p>
    <p name="p3"><list name="bl" type="boolean">false false</list></p>
    <p name="p4"><list name="tl" type="text">a b</list></p>
    <updateValue name="u2" target="$r[1]" newValue="true"/>
    <updateValue name="u3" target="$r[2].b" newValue="true"/>
    <updateValue name="u4" target="$bl" newValue="true"/>
    <updateValue name="u5" target="$tl[2]" newValue="c d"/>
    <updateValue name="u1" target="$g" newValue="true"/>
expect:
    showsOf:
        - { name: p1, shows: "false" }
        - { name: p2, shows: "false, false" }
        - { name: p3, shows: "false, false" }
        - { name: p4, shows: "a, b" }
steps:
    - { do: click, name: u2, expect: { showsOf: [ { name: p2, shows: "true, false" } ] } }
    - { do: click, name: u3, expect: { showsOf: [ { name: p2, shows: "true, true" } ] } }
    - { do: click, name: u4, expect: { showsOf: [ { name: p3, shows: "true" } ] } }
    - { do: click, name: u5, expect: { showsOf: [ { name: p4, shows: "a, c d" } ] } }
    - { do: click, name: u1, expect: { showsOf: [ { name: p1, shows: "true" } ] } }
expectedFailures:
    cells:
        ref: "#4096, #4107, #3592"
        reason: "a group of one as a target is an error box, a boolean list refuses true, and a text list's entry is emptied"
        fails:
            - 'unexpected error cells-no-default-prop at "<updateValue name=\"u1\"'
            - "after step 3 (click): p3 shows"
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"u4\"'
            - "after step 4 (click): p4 shows"
            - 'after step 4 (click): unexpected warning doenet-w0223 at "<updateValue name=\"u4\"'
            - "after step 5 (click): Error: no click for a <_error>"
```

```yaml case
name: an item of a collect is read as the collect's componentType
doenetML: |
    <p name="p"><math name="m">1</math> <text name="t">a</text></p>
    <collect name="cm" from="$p" componentType="math"/>
    <collect name="ct" from="$p" componentType="text"/>
    <updateValue name="u1" target="$cm[1]" newValue="x+1"/>
    <updateValue name="u2" target="$ct[1]" newValue="b c"/>
expect: { showsOf: [ { name: p, shows: "1 a" } ] }
steps:
    - { do: click, name: u1, expect: { showsOf: [ { name: p, shows: "x + 1 a" } ] } }
    - { do: click, name: u2, expect: { showsOf: [ { name: p, shows: "x + 1 b c" } ] } }
expectedFailures:
    cells:
        ref: "#4100"
        reason: "the math item doesn't change, and the text item is emptied"
        fails:
            - "after step 1 (click): p shows"
            - "after step 2 (click): p shows"
```

```yaml case
name: an empty newValue empties a text target
doenetML: <text name="t">something</text><updateValue name="uv" target="$t" newValue=""/>
expect: { shows: "something" }
steps:
    - { do: click, name: uv, expect: { shows: "" } }
```

```yaml case
principle: INTERACTION-1.6
name: a point's newValue adding tuples of another dimension, or of one coordinate, is an error at load
doenetML: |
    <point name="P">(1,2)</point>
    <p name="b"><updateValue name="u" target="$P" newValue="$P+(1,1,1)"/><updateValue name="u2" target="$P" newValue="(1,1,1)-$P"/><updateValue name="u3" target="$P" newValue="7"/></p>
    <updateValue name="ok" target="$P" newValue="2$P+(1,1)"/>
expect:
    shows: "(1, 2) ⟦⟧ ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: '<updateValue name="u" target="$P" newValue="$P+(1,1,1)"/>' }
        - { level: error, marks: '<updateValue name="u2" target="$P" newValue="(1,1,1)-$P"/>' }
        - { level: error, marks: '<updateValue name="u3" target="$P" newValue="7"/>' }
steps:
    - do: click
      name: ok
      expect:
          shows: "(3, 5) ⟦⟧ ⟦⟧ ⟦⟧"
          diagnostics:
              - { level: error, marks: '<updateValue name="u" target="$P" newValue="$P+(1,1,1)"/>' }
              - { level: error, marks: '<updateValue name="u2" target="$P" newValue="(1,1,1)-$P"/>' }
              - { level: error, marks: '<updateValue name="u3" target="$P" newValue="7"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "no error at load: each click is refused with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"u\" target=\"$P\" newValue=\"$P+(1,1,1)\"/>"'
            - 'after the load: no error at "<updateValue name=\"u2\" target=\"$P\" newValue=\"(1,1,1)-$P\"/>"'
            - 'after the load: no error at "<updateValue name=\"u3\" target=\"$P\" newValue=\"7\"/>"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"u\" target=\"$P\" newValue=\"$P+(1,1,1)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"u2\" target=\"$P\" newValue=\"(1,1,1)-$P\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"u3\" target=\"$P\" newValue=\"7\"/>"'
    cells:
        ref: "#4098, #4120"
        reason: 'a point read in a math newValue is cells-bad-math, an error at load; the newValue 7 is no error at load'
        fails:
            - 'after the load: no error at "<updateValue name=\"u3\" target=\"$P\" newValue=\"7\"/>"'
            - 'after the load: unexpected error cells-bad-math at "<updateValue name=\"ok\" target=\"$P\" newValue=\"2$P+(1,1)\"/>"'
            - "after step 1 (click): Error: no click for a <_error>"
```

```yaml case
principle: LISTS-1.7
name: a list of points as a point's newValue is a blank, a warning at the reference and an error at load
doenetML: |
    <point name="P">(1,2)</point>
    <list name="Qs" type="point">(1,2,3) (4,5,6)</list>
    <p name="b"><updateValue name="u" target="$P" newValue="$Qs"/></p>
expect:
    shows: "(1, 2) (1, 2, 3), (4, 5, 6) ⟦⟧"
    diagnostics:
        - { level: warning, marks: $Qs }
        - { level: error, marks: '<updateValue name="u" target="$P" newValue="$Qs"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "no error at load: the click is refused with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"u\" target=\"$P\" newValue=\"$Qs\"/>"'
    cells:
        ref: "#2989, #4120"
        reason: 'a point of three coordinates is an error, so the list is in error and is no warning at the reference; the action is no error at load'
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "$Qs"'
            - 'after the load: no error at "<updateValue name=\"u\" target=\"$P\" newValue=\"$Qs\"/>"'
            - 'after the load: unexpected error cells-bad-math at "<list name=\"Qs\" type=\"point\">(1,2,3) (4,5,6)</list>"'
```

```yaml case
name: a label holding a text takes newValue in that text
principle: INHERITANCE-1.9
doenetML: <textInput name="ti"><label><text name="t">Hello</text></label></textInput><updateValue name="uv" target="$ti.label" newValue="Bye" type="text"/><p name="p">$ti.label|$t</p>
expect: { showsOf: [{ name: p, shows: "Hello|Hello" }] }
steps:
    - { do: click, name: uv, expect: { showsOf: [{ name: p, shows: "Bye|Bye" }] } }
expectedFailures:
    cells:
        ref: "#2984"
        reason: "an input's label isn't a property to change"
        fails:
            - 'after the load: unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
            - "after step 1 (click): p shows"
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
```

### ACTIONS-1.4: a list target is set as a whole

**Rule.** A list named as a target is one target, set as a whole: `newValue` is read as a list of
the list's entry type, split as the list's own content is (`newValue="$l 4"` appends 4).
- **A list of its own entries** (literal pieces, or none) takes any number of entries, kept
  through a reload.
- **A list whose entries come from elsewhere** (`<list>$a $b</list>`, `$P.xs`, a mix of the two,
  or components written in it): a value with the same number of entries writes each entry through
  to where it comes from. Another number can't be applied, and nothing changes. When the DoenetML
  fixes both counts (a literal `newValue`, or one reading references whose count is fixed, as
  `$refs, 3` of a list of two references), the action can never act: an error at load, at the
  action, with an error box in its place, naming the references and how to add entries. When a
  value decides either count, it is an info when clicked (DIAGNOSTICS-2.2). To add to such a list,
  write a list of its own in it, `<list name="l">$a $b <list name="l2"/></list>`, and set that
  one, `$l2`.
- **A list whose whole content is one list** (`<list>$l</list>`, an extend of `l`, or a wrapper
  showing one list) passes the write to that list, whose own rule decides.
- **A `<sequence>`, `<collect>`, `<sort>`, `<shuffle>` or `fixed` list** takes no write: its
  entries are computed or fixed. So does a list with an entry from one of them, or from a
  component the DoenetML fixes (`fixed`, or `fixLocation` for a point), since the write is refused
  whole. An action writing one can never act: an error at load, at the action, with an error box
  in its place. Where a value decides `fixed` (`fixed="$b"`), the refusal is an info when clicked
  (DIAGNOSTICS-2.2).
- **Past `maxNumber`**, the write is refused rather than kept in part. A write past a literal
  `maxNumber`, of a count the DoenetML fixes, can never act: an error at load, at the action, with
  an error box in its place. Where a value decides the count (`newValue="$l 4"`), it is an info
  when clicked (DIAGNOSTICS-2.2).
- **One entry is one target:** `target="$l[2]"` sets entry 2. A target is named as any reference
  is: a name after a repeat or another collection names nothing, an error at load that suggests an
  index, with an error box after the action's tag (LISTS-2.3, DIAGNOSTICS-2.7), so `target="$r.n"`
  changes nothing and `target="$r[1].n"` sets the `n` of iteration 1.

**Examples.**
| Written | Result |
|---|---|
| `<list name="l">1 2 3</list><updateValue name="uv" target="$l" newValue="$l 4"/>` | click `uv`: `1, 2, 3, 4`; a reload: the same |
| `<list name="l">1 2 3</list><updateValue name="uv" target="$l" newValue=""/>` | click `uv`: the list is empty |
| `<list name="l" type="number"/><updateValue name="uv" target="$l" newValue="$l 4"/>` | click `uv`: `4`; again: `4, 4` |
| `<number name="a">1</number><number name="b">2</number><list name="l">$a $b</list><updateValue name="uv" target="$l" newValue="5 6"/><updateValue name="uv3" target="$l" newValue="5 6 7"/>` | an error at `uv3` quoting `$l`, an error box in its place. Click `uv`: `5 6 5, 6` |
| `<number name="a">1</number><number name="b">2</number><list name="l">$a $b</list><list name="own" type="number">5 6 7</list><updateValue name="uv" target="$l" newValue="$own"/>` | click `uv`: nothing changes, an info at `uv` (a value decides the count) |
| `<number name="a">1</number><list name="l">$a <list name="l2"/></list><updateValue name="uv" target="$l2" newValue="$l2 4"/>` | click `uv`: `l` shows `1, 4`; again: `1, 4, 4` |
| `<list name="l">1 2 3</list><updateValue name="uv" target="$l[2]" newValue="7"/>` | click `uv`: `1, 7, 3` |
| `<list name="l">1 2</list><list name="l3">$l</list><updateValue name="uv" target="$l3" newValue="7 8 9"/>` | click `uv`: both show `7, 8, 9` |
| `<repeatForSequence name="r" from="1" to="2"><number name="n">1</number></repeatForSequence><updateValue name="uv" target="$r.n" newValue="3"/> | <updateValue name="uv2" target="$r[1].n" newValue="3"/>` | an error at `$r.n`, a box after `uv`; click `uv`: still `1, 1`; click `uv2`: `3, 1` |
| `<list name="l" maxNumber="3">1 2 3</list><updateValue name="uv" target="$l" newValue="$l 4"/>` | click `uv`: still `1, 2, 3`, an info at the `<updateValue>` |
| `<list name="m" maxNumber="2">5 6</list><updateValue name="uv" target="$m" newValue="7 8 9"/>` | an error at the `<updateValue>`, an error box in its place: `5, 6` |
| `<sort name="s">3 1 2</sort><updateValue name="uv" target="$s" newValue="5 6 7"/>` | an error at the `<updateValue>`, an error box in its place: `1, 2, 3` |

**Exceptions.** An input bound to a list writes the same way, snapping back where an action's
write would be refused (INTERACTION-1.7). Where the DoenetML shows the list can never take an
entry, the binding is a warning (INTERACTION-1.1), not an error, since the input still shows the
list. A point's or vector's dimension: INTERACTION-1.6. A list's own actions: ACTIONS-1.5.

**Related.** ACTIONS-1.2, ACTIONS-1.3, ACTIONS-1.5, LISTS-1.2, LISTS-1.6, LISTS-2.3, LISTS-2.5,
SAVING-2.1.

**Status.** Known violations: #4120 (a `<sort>`, `<sequence>` or fixed target is a warning, not an
error: the JavaScript core's only when clicked; the cells core's at load for a sort or a sequence,
and for a shuffle or a fixed list only when clicked, #4108), #4112 (on both cores, a count or a
`maxNumber` the DoenetML fixes is a warning when clicked, not an error at load), #2674 (a name after a
collection in a target is a warning, `w0200`, with no error box).

**Cases.**

```yaml case
name: a list target is set as a whole, and can grow
doenetML: <list name="l">1 2 3</list><updateValue name="uv" target="$l" newValue="$l 4"/>
expect: { shows: "1, 2, 3" }
steps:
    - do: click
      name: uv
      expect: { shows: "1, 2, 3, 4" }
    - do: reload
      expect: { shows: "1, 2, 3, 4" }
```

```yaml case
name: a list emptied as a whole
doenetML: <list name="l">1 2 3</list><updateValue name="uv" target="$l" newValue=""/>
expect: { shows: "1, 2, 3" }
steps:
    - do: click
      name: uv
      expect: { shows: "" }
expectedFailures:
    cells:
        ref: "#3461"
        reason: "the emptied list saves as the text of a blank, and reloads as one blank item"
        fails:
            - "after a save and reload: <document>"
            - "after a save and reload: it saves"
```

```yaml case
name: an empty list of its own grows
doenetML: <list name="l" type="number"/><updateValue name="uv" target="$l" newValue="$l 4"/>
expect: { shows: "" }
steps:
    - do: click
      name: uv
      expect: { shows: "4" }
    - do: click
      name: uv
      expect: { shows: "4, 4" }
```

```yaml case
name: an empty list appended to with a comma or a space gains one entry each, and a reload keeps them
doenetML: <list name="l" type="number"/><updateValue name="addComma" target="$l" newValue="$l, 3"/><updateValue name="addSpace" target="$l" newValue="$l 4"/>
expect: { shows: "", references: [{ ref: $l.numItems, value: 0 }] }
steps:
    - { do: click, name: addComma, expect: { shows: "3", references: [{ ref: $l.numItems, value: 1 }] } }
    - { do: click, name: addSpace, expect: { shows: "3, 4", references: [{ ref: $l.numItems, value: 2 }] } }
    - { do: reload, expect: { shows: "3, 4", references: [{ ref: $l.numItems, value: 2 }] } }
expectedFailures:
    cells:
        ref: "#4105"
        reason: "$l, 3 is read as one math for the list's first entries: NaN, 3"
        fails:
            - "after step 1 (click): shows"
            - "after step 1 (click): $l.numItems is"
            - "after step 2 (click): shows"
            - "after step 2 (click): $l.numItems is"
            - "after step 3 (reload): shows"
            - "after step 3 (reload): $l.numItems is"
```

```yaml case
name: "entries from elsewhere: the same count writes each through; another count the DoenetML fixes is an error at load"
doenetML: <number name="a">1</number><number name="b">2</number><list name="l">$a $b</list><updateValue name="uv" target="$l" newValue="5 6"/><updateValue name="uv3" target="$l" newValue="5 6 7"/>
expect:
    shows: "1 2 1, 2 ⟦⟧"
    diagnostics:
        - { level: error, marks: '<updateValue name="uv3" target="$l" newValue="5 6 7"/>', quotes: [$l] }
steps:
    - do: click
      name: uv
      expect:
          shows: "5 6 5, 6 ⟦⟧"
          diagnostics:
              - { level: error, marks: '<updateValue name="uv3" target="$l" newValue="5 6 7"/>', quotes: [$l] }
    - do: reload
      expect:
          shows: "5 6 5, 6 ⟦⟧"
          diagnostics:
              - { level: error, marks: '<updateValue name="uv3" target="$l" newValue="5 6 7"/>', quotes: [$l] }
expectedFailures:
    js:
        ref: "#4112"
        reason: "no error at load: uv3 is a button, and its click is refused with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv3\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"uv3\"'
            - "after step 2 (reload): shows"
            - 'after step 2 (reload): no error at "<updateValue name=\"uv3\"'
    cells:
        ref: "#4112"
        reason: "no error at load: uv3 is a button, and its click is refused with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv3\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"uv3\"'
            - "after step 2 (reload): shows"
            - 'after step 2 (reload): no error at "<updateValue name=\"uv3\"'
```

```yaml case
name: a newValue reading a list of references has the count the DoenetML fixes, so another count is an error at load
doenetML: <math name="a">1</math><math name="b">2</math><list name="refs">$a $b</list><updateValue name="refsMore" target="$refs" newValue="$refs, 3"/><updateValue name="swap" target="$refs" newValue="$b $a"/>
expect:
    shows: "1 2 1, 2 ⟦⟧"
    diagnostics:
        - { level: error, marks: '<updateValue name="refsMore" target="$refs" newValue="$refs, 3"/>', quotes: [$refs] }
steps:
    - do: click
      name: swap
      expect:
          shows: "2 1 2, 1 ⟦⟧"
          diagnostics:
              - { level: error, marks: '<updateValue name="refsMore" target="$refs" newValue="$refs, 3"/>', quotes: [$refs] }
expectedFailures:
    js:
        ref: "#4112"
        reason: "no error at load: refsMore is a button whose click is refused with an info"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"refsMore\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"refsMore\"'
    cells:
        ref: "#4112, #4106"
        reason: "an arity error at load that doesn't quote $refs, and the list of references can never take a change: a warning at swap, and nothing is written"
        fails:
            - 'after the load: no error at "<updateValue name=\"refsMore\"'
            - 'after the load: unexpected error cells-arity-mismatch at "<updateValue name=\"refsMore\"'
            - 'after the load: unexpected warning doenet-w0223 at "<updateValue name=\"swap\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"refsMore\"'
            - 'after step 1 (click): unexpected error cells-arity-mismatch at "<updateValue name=\"refsMore\"'
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"swap\"'
```

```yaml case
principle: DIAGNOSTICS-2.2
name: another count a value decides is an info when clicked, and the same count is written through
doenetML: <number name="a">1</number><number name="b">2</number><list name="l">$a $b</list> <list name="own" type="number">5 6 7</list><updateValue name="uv" target="$l" newValue="$own"/><updateValue name="drop" target="$own" newValue="8 9"/>
expect: { shows: "1 2 1, 2 5, 6, 7" }
steps:
    - do: click
      name: uv
      expect:
          shows: "1 2 1, 2 5, 6, 7"
          diagnostics:
              - { level: info, marks: '<updateValue name="uv" target="$l" newValue="$own"/>' }
    - do: click
      name: drop
      expect:
          shows: "1 2 1, 2 8, 9"
          diagnostics:
              - { level: info, marks: '<updateValue name="uv" target="$l" newValue="$own"/>' }
    - do: click
      name: uv
      expect:
          shows: "8 9 8, 9 8, 9"
          diagnostics:
              - { level: info, marks: '<updateValue name="uv" target="$l" newValue="$own"/>' }
expectedFailures:
    cells:
        ref: "#4101, #4106"
        reason: "the refusal is a warning, not an info, and the list of references refuses the same count too"
        fails:
            - 'after step 1 (click): no info at "<updateValue name=\"uv\"'
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
            - 'after step 2 (click): no info at "<updateValue name=\"uv\"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
            - "after step 3 (click): shows"
            - 'after step 3 (click): no info at "<updateValue name=\"uv\"'
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
```

```yaml case
name: to add to entries from elsewhere, set a list of its own written in it
doenetML: <number name="a">1</number><list name="l">$a <list name="l2"/></list><updateValue name="uv" target="$l2" newValue="$l2 4"/>
expect: { shows: 1 1 }
steps:
    - do: click
      name: uv
      expect: { shows: "1 1, 4" }
    - do: click
      name: uv
      expect: { shows: "1 1, 4, 4" }
    - do: reload
      expect: { shows: "1 1, 4, 4" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "an empty list written in a list is drawn as an entry: the separator before it shows, `1, `"
        fails:
            - "after the load: shows"
```

```yaml case
name: a list of texts of its own written in a list of texts takes texts, and a reload keeps them
doenetML: |
    <text name="a">x</text> <text name="b">y</text>
    <p name="t"><list name="m" type="text">$a $b <list name="m2" type="text"/></list></p>
    <updateValue name="addT" target="$m2" newValue="$m2 z"/>
expect: { references: [{ ref: $m.numItems, value: 2 }] }
steps:
    - { do: click, name: addT, expect: { showsOf: [{ name: t, shows: "x, y, z" }] } }
    - { do: click, name: addT, expect: { showsOf: [{ name: t, shows: "x, y, z, z" }] } }
    - { do: reload, expect: { showsOf: [{ name: t, shows: "x, y, z, z" }] } }
expectedFailures:
    cells:
        ref: "#4107"
        reason: "a text list can never take a change: a warning at load, and nothing is written"
        fails:
            - 'after the load: unexpected warning doenet-w0223 at "<updateValue name=\"addT\"'
            - "after step 1 (click): t shows"
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"addT\"'
            - "after step 2 (click): t shows"
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"addT\"'
            - "after step 3 (reload): t shows"
            - 'after step 3 (reload): unexpected warning doenet-w0223 at "<updateValue name=\"addT\"'
```

```yaml case
principle: LISTS-1.8
name: an empty list written in an untyped list of texts takes texts, and a reload keeps them
doenetML: |
    <text name="a">x</text> <text name="b">y</text>
    <p name="u"><list name="l">$a $b <list name="l2"/></list></p>
    <updateValue name="addU" target="$l2" newValue="$l2 z"/>
expect: { references: [{ ref: $l.numItems, value: 2 }] }
steps:
    - { do: click, name: addU, expect: { showsOf: [{ name: u, shows: "x, y, z" }] } }
    - { do: click, name: addU, expect: { showsOf: [{ name: u, shows: "x, y, z, z" }] } }
    - { do: reload, expect: { showsOf: [{ name: u, shows: "x, y, z, z" }] } }
expectedFailures:
    cells:
        ref: "#4332"
        reason: "the list is a list of two types, an error at load, so the updateValue is an error box"
        fails:
            - "after the load: $l.numItems is"
            - 'after the load: unexpected error doenet-e0076 at "<list name=\"l\"'
            - 'after the load: unexpected error cells-boxed-referent at "<updateValue name=\"addU\"'
            - "after step 1 (click): Error: no click for a <_error>"
```

```yaml case
name: one entry is one target
doenetML: <list name="l">1 2 3</list><updateValue name="uv" target="$l[2]" newValue="7"/>
expect: { shows: "1, 2, 3" }
steps:
    - do: click
      name: uv
      expect: { shows: "1, 7, 3" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "the entry is refused, with a warning (w0223)"
        fails:
            - "after step 1 (click): shows"
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
```

```yaml case
name: a list that is one list again passes the write to it
doenetML: <list name="l">1 2</list><list name="l3">$l</list><updateValue name="uv" target="$l3" newValue="7 8 9"/>
expect: { shows: "1, 2 1, 2" }
steps:
    - do: click
      name: uv
      expect: { shows: "7, 8, 9 7, 8, 9" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "the write is refused, with a warning (w0223)"
        fails:
            - "after step 1 (click): shows"
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
```

```yaml case
name: a list that is one list again passes a shorter write to it, and a reload keeps it
doenetML: <list name="ml" type="math">1 2</list> | <list name="inside">$ml</list><updateValue name="uv" target="$inside" newValue="6"/>
expect: { shows: "1, 2 | 1, 2" }
steps:
    - { do: click, name: uv, expect: { shows: "6 | 6" } }
    - { do: reload, expect: { shows: "6 | 6" } }
expectedFailures:
    cells:
        ref: "#4106"
        reason: "the write is refused, with a warning (w0223), and nothing is written"
        fails:
            - "after step 1 (click): shows"
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
            - "after step 2 (reload): shows"
```

```yaml case
name: a name after a repeat names nothing as a target, an error; an index reaches one iteration
doenetML: <repeatForSequence name="r" from="1" to="2"><number name="n">1</number></repeatForSequence><updateValue name="uv" target="$r.n" newValue="3"/> | <updateValue name="uv2" target="$r[1].n" newValue="3"/>
expect:
    shows: 1, 1 ⟦⟧ |
    diagnostics:
        - level: error
          marks: $r.n
          quotes: [$r.n]
          code: doenet-w0200
steps:
    - do: click
      name: uv
      expect:
          shows: 1, 1 ⟦⟧ |
          diagnostics:
              - level: error
                marks: $r.n
                quotes: [$r.n]
                code: doenet-w0200
    - do: click
      name: uv2
      expect:
          shows: 3, 1 ⟦⟧ |
          diagnostics:
              - level: error
                marks: $r.n
                quotes: [$r.n]
                code: doenet-w0200
expectedFailures:
    js:
        ref: "#2674"
        reason: "a name after a repeat is warning w0200, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$r.n"'
            - 'after the load: unexpected warning doenet-w0200 at "$r.n"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "$r.n"'
            - 'after step 1 (click): unexpected warning doenet-w0200 at "$r.n"'
            - "after step 2 (click): shows"
            - 'after step 2 (click): no error at "$r.n"'
            - 'after step 2 (click): unexpected warning doenet-w0200 at "$r.n"'
    cells:
        ref: "#3045, #3854"
        reason: "the error (cells-unknown-prop) doesn't quote $r.n, and a click of uv adds a warning (w0223)"
        fails:
            - 'after the load: no error at "$r.n" quoting'
            - 'after the load: unexpected error cells-unknown-prop at "$r.n"'
            - 'after step 1 (click): no error at "$r.n" quoting'
            - 'after step 1 (click): unexpected error cells-unknown-prop at "$r.n"'
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
            - 'after step 2 (click): no error at "$r.n" quoting'
            - 'after step 2 (click): unexpected error cells-unknown-prop at "$r.n"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
```

```yaml case
name: a property after a repeat names nothing as a target, an error
principle: LISTS-2.3
doenetML: <p name="pr"><repeat name="r" for="1 2" valueName="v"><number name="n">$v</number></repeat></p><updateValue name="uv" target="$r.value" newValue="7"/>
expect:
    shows: "1, 2 ⟦⟧"
    diagnostics:
        - { level: error, marks: $r.value, quotes: [$r.value] }
steps:
    - do: click
      name: uv
      expect:
          shows: "1, 2 ⟦⟧"
          diagnostics:
              - { level: error, marks: $r.value, quotes: [$r.value] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a property after a repeat is warning w0200, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$r.value"'
            - 'after the load: unexpected warning doenet-w0200 at "$r.value"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "$r.value"'
            - 'after step 1 (click): unexpected warning doenet-w0200 at "$r.value"'
    cells:
        ref: "#3045, #3854"
        reason: "the error (cells-unknown-prop) doesn't quote $r.value, and a click of uv adds a warning (w0223)"
        fails:
            - 'after the load: no error at "$r.value" quoting'
            - 'after the load: unexpected error cells-unknown-prop at "$r.value"'
            - 'after step 1 (click): no error at "$r.value" quoting'
            - 'after step 1 (click): unexpected error cells-unknown-prop at "$r.value"'
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
```

```yaml case
name: a name after a repeat, and a property after that name, name nothing as targets; an index reaches one iteration's input
principle: LISTS-2.3
doenetML: |
    <p name="pr"><repeat name="r" for="1 2 3" valueName="v"><mathInput name="mi" prefill="1"/><text>x</text></repeat></p>
    <updateValue name="uv1" target="$r.mi" newValue="7"/>
    <updateValue name="uv2" target="$r.mi.value" newValue="8"/>
    <updateValue name="uv3" target="$r[2].mi" newValue="7"/>
    <updateValue name="uv4" target="$r[3].mi.value" newValue="8"/>
expect:
    shows: "[1] x, [1] x, [1] x ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: $r.mi, quotes: [$r.mi] }
        - { level: error, marks: $r.mi.value, quotes: [$r.mi.value] }
steps:
    - { do: click, name: uv1, expect: { shows: "[1] x, [1] x, [1] x ⟦⟧ ⟦⟧" } }
    - { do: click, name: uv2, expect: { shows: "[1] x, [1] x, [1] x ⟦⟧ ⟦⟧" } }
    - { do: click, name: uv3, expect: { showsOf: [ { name: pr, shows: "[1] x, [7] x, [1] x" } ] } }
    - { do: click, name: uv4, expect: { showsOf: [ { name: pr, shows: "[1] x, [7] x, [8] x" } ] } }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a name after a repeat is warning w0200, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$r.mi"'
            - 'after the load: no error at "$r.mi.value"'
            - 'unexpected warning doenet-w0200 at "$r.mi"'
            - 'unexpected warning doenet-w0200 at "$r.mi.value"'
            - "after step 1 (click): shows"
            - "after step 2 (click): shows"
    cells:
        ref: "#3045, #3854"
        reason: "the error at $r.mi (cells-unknown-prop) doesn't quote it, and a click of uv1 or uv2 adds a warning (w0223) and an error at $r.mi.value (cells-path-too-deep)"
        fails:
            - 'after the load: no error at "$r.mi" quoting'
            - 'unexpected error cells-unknown-prop at "$r.mi"'
            - 'unexpected warning doenet-w0223 at "<updateValue name=\"uv1\"'
            - 'unexpected warning doenet-w0223 at "<updateValue name=\"uv2\"'
            - 'unexpected error cells-path-too-deep at "$r.mi.value"'
```

```yaml case
name: a name after a select of several names nothing as a target, an error; an index reaches one pick
principle: LISTS-2.3
doenetML: |
    <p name="ps"><select name="s" numToSelect="2"><option><number name="n">1</number></option><option><number name="n">1</number></option></select></p>
    <updateValue name="uv1" target="$s.n" newValue="7"/>
    <updateValue name="uv2" target="$s[2].n" newValue="7"/>
expect:
    shows: "1, 1 ⟦⟧"
    diagnostics:
        - { level: error, marks: $s.n, quotes: [$s.n] }
steps:
    - do: click
      name: uv2
      expect:
          shows: "1, 7 ⟦⟧"
          diagnostics:
              - { level: error, marks: $s.n, quotes: [$s.n] }
    - do: click
      name: uv1
      expect:
          shows: "1, 7 ⟦⟧"
          diagnostics:
              - { level: error, marks: $s.n, quotes: [$s.n] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a name after a select is warning w0200, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$s.n"'
            - 'after the load: unexpected warning doenet-w0200 at "$s.n"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "$s.n"'
            - 'after step 1 (click): unexpected warning doenet-w0200 at "$s.n"'
            - "after step 2 (click): shows"
            - 'after step 2 (click): no error at "$s.n"'
            - 'after step 2 (click): unexpected warning doenet-w0200 at "$s.n"'
    cells:
        ref: "#4333"
        reason: "$s.n makes the whole updateValue an error box (cells-banned), and $s[2].n is refused (w0223)"
        fails:
            - 'after the load: no error at "$s.n" quoting'
            - 'after the load: unexpected error cells-banned at "<updateValue name=\"uv1\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "$s.n" quoting'
            - 'after step 1 (click): unexpected error cells-banned at "<updateValue name=\"uv1\"'
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv2\"'
            - "after step 2 (click): Error: no click for a <_error>"
```

```yaml case
name: past maxNumber the write is refused, with an info since a value decides it
doenetML: <list name="l" maxNumber="3">1 2 3</list><updateValue name="uv" target="$l" newValue="$l 4"/><number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect: { shows: "1, 2, 3 0" }
steps:
    - do: click
      name: uv
      expect:
          shows: "1, 2, 3 0"
          diagnostics:
              - level: info
                marks: <updateValue name="uv" target="$l" newValue="$l 4"/>
                code: doenet-w0223
    - do: click
      name: freeClick
      expect:
          showsOf:
              - { name: free, shows: "1" }
          diagnostics:
              - { level: info, marks: '<updateValue name="uv" target="$l" newValue="$l 4"/>', code: doenet-w0223 }
expectedFailures:
    cells:
        ref: "#4101"
        reason: "the refusal is a warning (w0223), not an info: the core doesn't tell a refusal a value decides from one the DoenetML does"
        fails:
            - 'after step 1 (click): no info at "<updateValue name=\"uv\"'
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
            - 'after step 2 (click): no info at "<updateValue name=\"uv\"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
```

```yaml case
name: a sort takes no write, an error at load
doenetML: <sort name="s">3 1 2</sort><updateValue name="uv" target="$s" newValue="5 6 7"/>
expect:
    shows: "1, 2, 3 ⟦⟧"
    diagnostics:
        - { level: error, marks: '<updateValue name="uv" target="$s" newValue="5 6 7"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "no error: the click changes nothing, with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv\"'
    cells:
        ref: "#4120"
        reason: "a warning at load, not an error, and no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv\"'
            - 'after the load: unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
```

```yaml case
principle: LISTS-2.3
name: an index read from a value reaches one entry, or one iteration
doenetML: |
    <setup><sequence name="s" from="1" to="3"/><number name="i">2</number></setup>
    <p name="pl"><list name="l">5 6 7</list></p>
    <p name="pr"><repeat name="r" for="1 2" valueName="v"><boolean name="b">false</boolean></repeat></p>
    <updateValue name="uv" target="$l[$s[2]]" newValue="9"/>
    <updateValue name="uv2" target="$r[$i].b" newValue="true"/>
expect:
    showsOf:
        - { name: pl, shows: "5, 6, 7" }
        - { name: pr, shows: "false, false" }
steps:
    - { do: click, name: uv, expect: { showsOf: [ { name: pl, shows: "5, 9, 7" } ] } }
    - { do: click, name: uv2, expect: { showsOf: [ { name: pr, shows: "false, true" } ] } }
expectedFailures:
    cells:
        ref: "#4097"
        reason: "an entry of a list is refused as a target, with a warning (w0223)"
        fails:
            - "after step 1 (click): pl shows"
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
```

```yaml case
name: an entry of a sequence takes no write, an error at load
doenetML: <sequence name="s" from="1" to="3"/> <updateValue name="uv" target="$s[2]" newValue="7"/>
expect:
    shows: "1, 2, 3 ⟦⟧"
    diagnostics:
        - { level: error, marks: '<updateValue name="uv" target="$s[2]" newValue="7"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "no error: the click silently changes nothing"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv\"'
    cells:
        ref: "#4108"
        reason: "no error at load: the click changes nothing, with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv\"'
```

```yaml case
principle: LISTS-1.3
name: an entry of a point's coordinates is one target
doenetML: <point name="P">(1,2,3)</point><updateValue name="uv" target="$P.xs[2]" newValue="9"/><updateValue name="uv3" target="$P.xs[3]" newValue="8"/>
expect: { references: [ { ref: $P, value: "(1,2,3)" } ] }
steps:
    - { do: click, name: uv, expect: { references: [ { ref: $P, value: "(1,9,3)" } ] } }
    - { do: click, name: uv3, expect: { references: [ { ref: $P, value: "(1,9,8)" } ] } }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point of three coordinates is cells-bad-math, and a point has no xs property: each click changes nothing"
        fails:
            - "after the load: $P is"
            - 'after the load: unexpected error cells-bad-math at "<point name=\"P\"'
            - 'after the load: unexpected error cells-unknown-prop at "$P.xs[2]"'
            - 'after the load: unexpected error cells-unknown-prop at "$P.xs[3]"'
            - "after step 1 (click): $P is"
            - 'after step 1 (click): unexpected error cells-bad-math at "<point name=\"P\"'
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
            - 'after step 1 (click): unexpected error cells-unknown-prop at "$P.xs[2]"'
            - 'after step 1 (click): unexpected error cells-unknown-prop at "$P.xs[3]"'
            - "after step 2 (click): $P is"
            - 'after step 2 (click): unexpected error cells-bad-math at "<point name=\"P\"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
            - 'after step 2 (click): unexpected error cells-unknown-prop at "$P.xs[2]"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv3\"'
            - 'after step 2 (click): unexpected error cells-unknown-prop at "$P.xs[3]"'
```

```yaml case
name: a math list set to blank entries keeps them, through a reload
doenetML: <list name="ml">() 3 () x+1</list><updateValue name="uvOne" target="$ml[1]" newValue="5"/><updateValue name="uvReset" target="$ml" newValue="() () () ()"/><updateValue name="uvOneBlank" target="$ml" newValue="()"/>
expect: { shows: "＿, 3, ＿, x + 1" }
steps:
    - { do: click, name: uvOne, expect: { shows: "5, 3, ＿, x + 1" } }
    - { do: click, name: uvReset, expect: { shows: "＿, ＿, ＿, ＿" } }
    - { do: click, name: uvOneBlank, expect: { shows: "＿" } }
    - { do: reload, expect: { shows: "＿" } }
expectedFailures:
    cells:
        ref: "#3988, #4097"
        reason: "a newValue of empty tuples is refused at load, those updateValues are error boxes; and the entry is refused, with a warning (w0223)"
        fails:
            - "after the load: shows"
            - "after the load: unexpected error cells-unsupported"
            - "after step 1 (click): shows"
            - "after step 1 (click): unexpected error cells-unsupported"
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uvOne\"'
            - "after step 2 (click): Error: no click for a <_error>"
```

```yaml case
name: newValue is split at commas and at spaces, as the list's own content is, and a reload keeps what was set
doenetML: |
    <list name="l" type="number">5 6</list>
    <updateValue name="one" target="$l" newValue="1"/>
    <updateValue name="comma" target="$l" newValue="1,2"/>
    <updateValue name="space" target="$l" newValue="1 3"/>
    <updateValue name="addComma" target="$l" newValue="$l, 3"/>
    <updateValue name="addSpace" target="$l" newValue="$l 4"/>
expect: { shows: "5, 6" }
steps:
    - { do: click, name: addComma, expect: { shows: "5, 6, 3" } }
    - { do: click, name: one, expect: { shows: "1", references: [{ ref: $l.numItems, value: 1 }] } }
    - { do: click, name: comma, expect: { shows: "1, 2" } }
    - { do: click, name: space, expect: { shows: "1, 3" } }
    - { do: click, name: addComma, expect: { shows: "1, 3, 3" } }
    - { do: click, name: addSpace, expect: { shows: "1, 3, 3, 4", references: [{ ref: $l.numItems, value: 4 }] } }
    - { do: reload, expect: { shows: "1, 3, 3, 4", references: [{ ref: $l.numItems, value: 4 }] } }
    - { do: click, name: addSpace, expect: { shows: "1, 3, 3, 4, 4" } }
    - { do: click, name: one, expect: { shows: "1" } }
    - { do: reload, expect: { shows: "1", references: [{ ref: $l.numItems, value: 1 }] } }
expectedFailures:
    cells:
        ref: "#4105"
        reason: "$l, 3 is read as one math for the list's first entries: NaN, 3"
        fails:
            - "after step 1 (click): shows"
            - "after step 5 (click): shows"
            - "after step 6 (click): shows"
            - "after step 6 (click): $l.numItems is"
            - "after step 7 (reload): shows"
            - "after step 7 (reload): $l.numItems is"
            - "after step 8 (click): shows"
```

```yaml case
name: entries from a mix of literal pieces and references, or from components written in it, take a value of the same count through each, and refuse another
doenetML: |
    <math name="a">1</math>
    <list name="mix">1 $a</list>
    <list name="written"><math name="c">1</math><math>2</math></list>
    <updateValue name="mixSame" target="$mix" newValue="5, z"/>
    <updateValue name="mixFewer" target="$mix" newValue="5"/>
    <updateValue name="writtenSame" target="$written" newValue="8 9"/>
    <updateValue name="writtenMore" target="$written" newValue="8 9 10"/>
expect:
    shows: "1 1, 1 1, 2 ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: '<updateValue name="mixFewer" target="$mix" newValue="5"/>', quotes: [$mix] }
        - { level: error, marks: '<updateValue name="writtenMore" target="$written" newValue="8 9 10"/>', quotes: [$written] }
steps:
    - do: click
      name: mixSame
      expect:
          shows: "z 5, z 1, 2 ⟦⟧ ⟦⟧"
          diagnostics:
              - { level: error, marks: '<updateValue name="mixFewer" target="$mix" newValue="5"/>', quotes: [$mix] }
              - { level: error, marks: '<updateValue name="writtenMore" target="$written" newValue="8 9 10"/>', quotes: [$written] }
    - do: click
      name: writtenSame
      expect:
          shows: "z 5, z 8, 9 ⟦⟧ ⟦⟧"
          diagnostics:
              - { level: error, marks: '<updateValue name="mixFewer" target="$mix" newValue="5"/>', quotes: [$mix] }
              - { level: error, marks: '<updateValue name="writtenMore" target="$written" newValue="8 9 10"/>', quotes: [$written] }
    - do: reload
      expect:
          shows: "z 5, z 8, 9 ⟦⟧ ⟦⟧"
          diagnostics:
              - { level: error, marks: '<updateValue name="mixFewer" target="$mix" newValue="5"/>', quotes: [$mix] }
              - { level: error, marks: '<updateValue name="writtenMore" target="$written" newValue="8 9 10"/>', quotes: [$written] }
expectedFailures:
    js:
        ref: "#4112"
        reason: "no error at load: mixFewer and writtenMore are buttons, whose clicks are refused with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"mixFewer\"'
            - 'after the load: no error at "<updateValue name=\"writtenMore\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"mixFewer\"'
            - 'after step 1 (click): no error at "<updateValue name=\"writtenMore\"'
            - "after step 2 (click): shows"
            - 'after step 2 (click): no error at "<updateValue name=\"mixFewer\"'
            - 'after step 2 (click): no error at "<updateValue name=\"writtenMore\"'
            - "after step 3 (reload): shows"
            - 'after step 3 (reload): no error at "<updateValue name=\"mixFewer\"'
            - 'after step 3 (reload): no error at "<updateValue name=\"writtenMore\"'
    cells:
        ref: "#4112, #4106"
        reason: "no error at load; a list of components written in it can never take a change (a warning at load), and a mix refuses the same count"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"mixFewer\"'
            - 'after the load: no error at "<updateValue name=\"writtenMore\"'
            - 'after the load: unexpected warning doenet-w0223 at "<updateValue name=\"writtenSame\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"mixFewer\"'
            - 'after step 1 (click): no error at "<updateValue name=\"writtenMore\"'
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"mixSame\"'
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"writtenSame\"'
            - "after step 2 (click): shows"
            - 'after step 2 (click): no error at "<updateValue name=\"mixFewer\"'
            - 'after step 2 (click): no error at "<updateValue name=\"writtenMore\"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"mixSame\"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"writtenSame\"'
            - "after step 3 (reload): shows"
            - 'after step 3 (reload): no error at "<updateValue name=\"mixFewer\"'
            - 'after step 3 (reload): no error at "<updateValue name=\"writtenMore\"'
            - 'after step 3 (reload): unexpected warning doenet-w0223 at "<updateValue name=\"writtenSame\"'
```

```yaml case
name: a list of a point's coordinates takes the same count, written to the point, and refuses another
doenetML: |
    <graph><point name="P">(6,7)</point></graph>
    <list name="xs">$P.xs</list>
    <updateValue name="xsSame" target="$xs" newValue="3 4"/>
    <updateValue name="xsMore" target="$xs" newValue="3 4 5"/>
expect:
    shows: "[graph: point] 6, 7 ⟦⟧"
    renders:
        P: { coords: [6, 7] }
    diagnostics:
        - { level: error, marks: '<updateValue name="xsMore" target="$xs" newValue="3 4 5"/>', quotes: [$xs] }
steps:
    - do: click
      name: xsSame
      expect:
          shows: "[graph: point] 3, 4 ⟦⟧"
          renders:
              P: { coords: [3, 4] }
          diagnostics:
              - { level: error, marks: '<updateValue name="xsMore" target="$xs" newValue="3 4 5"/>', quotes: [$xs] }
    - do: reload
      expect:
          shows: "[graph: point] 3, 4 ⟦⟧"
          renders:
              P: { coords: [3, 4] }
          diagnostics:
              - { level: error, marks: '<updateValue name="xsMore" target="$xs" newValue="3 4 5"/>', quotes: [$xs] }
expectedFailures:
    js:
        ref: "#4112"
        reason: "no error at load: xsMore is a button, whose click is refused with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"xsMore\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"xsMore\"'
            - "after step 2 (reload): shows"
            - 'after step 2 (reload): no error at "<updateValue name=\"xsMore\"'
    cells:
        ref: "#2989, #4106, #4112"
        reason: "$P.xs is no property: the list is a blank with an error box, its target can never take a change, and xsMore is no error at load"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"xsMore\"'
            - 'after the load: unexpected error cells-unknown-prop at "$P.xs"'
            - 'after the load: unexpected warning doenet-w0223 at "<updateValue name=\"xsSame\"'
            - "after step 1 (click): shows"
            - "after step 1 (click): renders P: coords"
            - 'after step 1 (click): no error at "<updateValue name=\"xsMore\"'
            - 'after step 1 (click): unexpected error cells-unknown-prop at "$P.xs"'
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"xsSame\"'
            - "after step 2 (reload): shows"
            - "after step 2 (reload): renders P: coords"
            - 'after step 2 (reload): no error at "<updateValue name=\"xsMore\"'
            - 'after step 2 (reload): unexpected error cells-unknown-prop at "$P.xs"'
            - 'after step 2 (reload): unexpected warning doenet-w0223 at "<updateValue name=\"xsSame\"'
```

```yaml case
name: an extend of a list passes the write to the list, and a reload keeps it
doenetML: <list name="ml" type="math">1 2</list> | <list name="ext" extend="$ml"/><updateValue name="uv" target="$ext" newValue="3 4 5"/>
expect: { shows: "1, 2 | 1, 2" }
steps:
    - { do: click, name: uv, expect: { shows: "3, 4, 5 | 3, 4, 5" } }
    - { do: reload, expect: { shows: "3, 4, 5 | 3, 4, 5" } }
expectedFailures:
    cells:
        ref: "#4106"
        reason: "the extend can never take a change: a warning at load, and nothing is written"
        fails:
            - 'after the load: unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
            - "after step 2 (reload): shows"
            - 'after step 2 (reload): unexpected warning doenet-w0223 at "<updateValue name=\"uv\"'
```

```yaml case
name: a write to a sequence, a collect, a shuffle, a fixed list, a list of a sequence or a list of a fixed list is an error at load
doenetML: |
    <p name="v"><sequence name="s" length="2"/> | <group name="g"><math>1</math><math>2</math></group><collect name="c" componentType="math" from="$g"/> | <shuffle name="sh">5</shuffle> | <list name="f" type="math" fixed>3 4</list> | <list name="ls">$s</list> | <list name="inner" type="number" fixed>1 2</list><list name="outer" type="number">$inner</list></p>
    <p name="b"><updateValue name="us" target="$s" newValue="7 8"/><updateValue name="uc" target="$c" newValue="7 8"/><updateValue name="ush" target="$sh" newValue="7"/><updateValue name="uf" target="$f" newValue="7 8"/><updateValue name="uls" target="$ls" newValue="7 8 9"/><updateValue name="uo" target="$outer" newValue="8 9"/></p>
expect:
    showsOf:
        - { name: v, shows: "1, 2 | 12 1, 2 | 5 | 3, 4 | 1, 2 | 1, 2 1, 2" }
        - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="us" target="$s" newValue="7 8"/>' }
        - { level: error, marks: '<updateValue name="uc" target="$c" newValue="7 8"/>' }
        - { level: error, marks: '<updateValue name="ush" target="$sh" newValue="7"/>' }
        - { level: error, marks: '<updateValue name="uf" target="$f" newValue="7 8"/>' }
        - { level: error, marks: '<updateValue name="uls" target="$ls" newValue="7 8 9"/>' }
        - { level: error, marks: '<updateValue name="uo" target="$outer" newValue="8 9"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "no error at load: each is a button whose click is refused with a warning"
        fails:
            - "after the load: b shows"
            - 'after the load: no error at "<updateValue name=\"us\"'
            - 'after the load: no error at "<updateValue name=\"uc\"'
            - 'after the load: no error at "<updateValue name=\"ush\"'
            - 'after the load: no error at "<updateValue name=\"uf\"'
            - 'after the load: no error at "<updateValue name=\"uls\"'
            - 'after the load: no error at "<updateValue name=\"uo\"'
    cells:
        ref: "#4108"
        reason: "only the collect is an error box; the sequence and the list of a sequence warn at load, and the others warn only on the click"
        fails:
            - "after the load: b shows"
            - 'after the load: no error at "<updateValue name=\"us\"'
            - 'after the load: no error at "<updateValue name=\"ush\"'
            - 'after the load: no error at "<updateValue name=\"uf\"'
            - 'after the load: no error at "<updateValue name=\"uls\"'
            - 'after the load: no error at "<updateValue name=\"uo\"'
            - 'after the load: unexpected warning doenet-w0223 at "<updateValue name=\"us\"'
            - 'after the load: unexpected warning doenet-w0223 at "<updateValue name=\"uls\"'
```

```yaml case
name: a write past a literal maxNumber, of a count the DoenetML fixes, is an error at load, and a shorter one is taken
doenetML: <list name="m" type="number" maxNumber="2">5 6</list><updateValue name="three" target="$m" newValue="7 8 9"/><updateValue name="one" target="$m" newValue="7"/>
expect:
    shows: "5, 6 ⟦⟧"
    diagnostics:
        - { level: error, marks: '<updateValue name="three" target="$m" newValue="7 8 9"/>', quotes: [$m] }
steps:
    - do: click
      name: one
      expect:
          shows: "7 ⟦⟧"
          diagnostics:
              - { level: error, marks: '<updateValue name="three" target="$m" newValue="7 8 9"/>', quotes: [$m] }
expectedFailures:
    js:
        ref: "#4112"
        reason: "no error at load: three is a button whose click is refused with a warning"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"three\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"three\"'
    cells:
        ref: "#4112, #4109"
        reason: "no error at load, and a reload brings back the list's first written entry, 5, not 7"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"three\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"three\"'
            - "after a save and reload: <document>"
```

```yaml case
principle: INTERACTION-1.7
name: a write to a list with an entry from a fixed component, a sequence or a point fixed in place is an error at load, and an input bound to it snaps back; one from a sequence written fixed="false", or from a math fixed in place, takes it
doenetML: |
    <p name="v"><math name="a">1</math> <math name="b" fixed>2</math> <sequence name="s" from="5" to="5"/> <sequence name="sw" from="5" to="5" fixed="false"/> <math name="cc" fixLocation>3</math></p>
    <graph><point name="P">(1,2)</point><point name="Q" fixLocation>(3,4)</point></graph>
    <list name="lb">$a $b</list>
    <list name="ls">$a $s</list>
    <list name="lit">1 $b</list>
    <list name="pl" type="point">$P $Q</list>
    <list name="lsw">$a $sw</list>
    <list name="lc">$a $cc</list>
    <mathInput list name="mib" bindValueTo="$lb"/>
    <p name="btn"><updateValue name="ub" target="$lb" newValue="8 9"/><updateValue name="us" target="$ls" newValue="8 9"/><updateValue name="ulit" target="$lit" newValue="8 9"/><updateValue name="upl" target="$pl" newValue="(8, 8) (9, 9)"/></p>
    <updateValue name="usw" target="$lsw" newValue="8 9"/>
    <updateValue name="ulc" target="$lc" newValue="6 7"/>
expect:
    showsOf:
        - { name: v, shows: "1 2 5 5 3" }
        - { name: btn, shows: "⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧" }
    renders:
        P: { coords: [1, 2] }
        Q: { coords: [3, 4] }
    diagnostics:
        - { level: error, marks: '<updateValue name="ub" target="$lb" newValue="8 9"/>', quotes: [$lb] }
        - { level: error, marks: '<updateValue name="us" target="$ls" newValue="8 9"/>', quotes: [$ls] }
        - { level: error, marks: '<updateValue name="ulit" target="$lit" newValue="8 9"/>', quotes: [$lit] }
        - { level: error, marks: '<updateValue name="upl" target="$pl" newValue="(8, 8) (9, 9)"/>', quotes: [$pl] }
steps:
    - do: typeMath
      name: mib
      value: "11, 12"
      expect:
          showsOf:
              - { name: v, shows: "1 2 5 5 3" }
              - { name: mib, shows: "[1, 2]" }
          diagnostics:
              - { level: error, marks: '<updateValue name="ub" target="$lb" newValue="8 9"/>', quotes: [$lb] }
              - { level: error, marks: '<updateValue name="us" target="$ls" newValue="8 9"/>', quotes: [$ls] }
              - { level: error, marks: '<updateValue name="ulit" target="$lit" newValue="8 9"/>', quotes: [$lit] }
              - { level: error, marks: '<updateValue name="upl" target="$pl" newValue="(8, 8) (9, 9)"/>', quotes: [$pl] }
    - do: click
      name: usw
      expect:
          showsOf:
              - { name: v, shows: "8 2 5 9 3" }
          diagnostics:
              - { level: error, marks: '<updateValue name="ub" target="$lb" newValue="8 9"/>', quotes: [$lb] }
              - { level: error, marks: '<updateValue name="us" target="$ls" newValue="8 9"/>', quotes: [$ls] }
              - { level: error, marks: '<updateValue name="ulit" target="$lit" newValue="8 9"/>', quotes: [$lit] }
              - { level: error, marks: '<updateValue name="upl" target="$pl" newValue="(8, 8) (9, 9)"/>', quotes: [$pl] }
    - do: click
      name: ulc
      expect:
          showsOf:
              - { name: v, shows: "6 2 5 9 7" }
          diagnostics:
              - { level: error, marks: '<updateValue name="ub" target="$lb" newValue="8 9"/>', quotes: [$lb] }
              - { level: error, marks: '<updateValue name="us" target="$ls" newValue="8 9"/>', quotes: [$ls] }
              - { level: error, marks: '<updateValue name="ulit" target="$lit" newValue="8 9"/>', quotes: [$lit] }
              - { level: error, marks: '<updateValue name="upl" target="$pl" newValue="(8, 8) (9, 9)"/>', quotes: [$pl] }
expectedFailures:
    js:
        ref: "#4120"
        reason: "no error at load: each is a button whose click is refused with a warning"
        fails:
            - "after the load: btn shows"
            - 'after the load: no error at "<updateValue name=\"ub\"'
            - 'after the load: no error at "<updateValue name=\"us\"'
            - 'after the load: no error at "<updateValue name=\"ulit\"'
            - 'after the load: no error at "<updateValue name=\"upl\"'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"ub\"'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"us\"'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"ulit\"'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"upl\"'
            - 'after step 2 (click): no error at "<updateValue name=\"ub\"'
            - 'after step 2 (click): no error at "<updateValue name=\"us\"'
            - 'after step 2 (click): no error at "<updateValue name=\"ulit\"'
            - 'after step 2 (click): no error at "<updateValue name=\"upl\"'
            - 'after step 3 (click): no error at "<updateValue name=\"ub\"'
            - 'after step 3 (click): no error at "<updateValue name=\"us\"'
            - 'after step 3 (click): no error at "<updateValue name=\"ulit\"'
            - 'after step 3 (click): no error at "<updateValue name=\"upl\"'
    cells:
        ref: "#4106"
        reason: "warnings at load, not errors, none quoting the target, so nothing is written, and a list of points as a target is an arity error"
        fails:
            - "after the load: btn shows"
            - 'after the load: no error at "<updateValue name=\"ub\"'
            - 'after the load: no error at "<updateValue name=\"us\"'
            - 'after the load: no error at "<updateValue name=\"ulit\"'
            - 'after the load: no error at "<updateValue name=\"upl\"'
            - 'after the load: unexpected warning doenet-w0223 at "<updateValue name=\"ub\"'
            - 'after the load: unexpected warning doenet-w0223 at "<updateValue name=\"us\"'
            - 'after the load: unexpected error cells-arity-mismatch at "<updateValue name=\"upl\"'
            - 'after the load: unexpected warning doenet-w0223 at "<updateValue name=\"usw\"'
            - 'after the load: unexpected warning doenet-w0223 at "<updateValue name=\"ulc\"'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"ub\"'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"us\"'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"ulit\"'
            - 'after step 1 (typeMath): no error at "<updateValue name=\"upl\"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0223 at "<updateValue name=\"ub\"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0223 at "<updateValue name=\"us\"'
            - 'after step 1 (typeMath): unexpected error cells-arity-mismatch at "<updateValue name=\"upl\"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0223 at "<updateValue name=\"usw\"'
            - 'after step 1 (typeMath): unexpected warning doenet-w0223 at "<updateValue name=\"ulc\"'
            - "after step 2 (click): v shows"
            - 'after step 2 (click): no error at "<updateValue name=\"ub\"'
            - 'after step 2 (click): no error at "<updateValue name=\"us\"'
            - 'after step 2 (click): no error at "<updateValue name=\"ulit\"'
            - 'after step 2 (click): no error at "<updateValue name=\"upl\"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"ub\"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"us\"'
            - 'after step 2 (click): unexpected error cells-arity-mismatch at "<updateValue name=\"upl\"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"usw\"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"ulc\"'
            - "after step 3 (click): v shows"
            - 'after step 3 (click): no error at "<updateValue name=\"ub\"'
            - 'after step 3 (click): no error at "<updateValue name=\"us\"'
            - 'after step 3 (click): no error at "<updateValue name=\"ulit\"'
            - 'after step 3 (click): no error at "<updateValue name=\"upl\"'
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"ub\"'
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"us\"'
            - 'after step 3 (click): unexpected error cells-arity-mismatch at "<updateValue name=\"upl\"'
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"usw\"'
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"ulc\"'
```

```yaml case
name: each type of list reads newValue as a list of its entries, kept through a reload
doenetML: |
    <p name="v"><list name="ml" type="math"/> | <list name="tl" type="text"/> | <list name="bl" type="boolean"/> | <list name="pl" type="point"/></p>
    <p name="c">$tl.numItems $pl.numItems</p>
    <p name="w"><list name="lt" type="text"/></p>
    <updateValue name="uml" target="$ml" newValue="x+1, y"/>
    <updateValue name="utl" target="$tl" newValue="hello, there friend"/>
    <updateValue name="ubl" target="$bl" newValue="true false true"/>
    <updateValue name="upl" target="$pl" newValue="(1,2) (3,4)"/>
    <updateValue name="ult" target="$lt" newValue="a b"/>
expect:
    showsOf:
        - { name: v, shows: "| | |" }
steps:
    - { do: click, name: uml, expect: {} }
    - { do: click, name: utl, expect: {} }
    - { do: click, name: ubl, expect: {} }
    - do: click
      name: upl
      expect:
          showsOf:
              - { name: v, shows: "x + 1, y | hello, there friend | true, false, true | (1, 2), (3, 4)" }
              - { name: c, shows: "2 2" }
          references: [{ ref: "$pl[2].x", value: 3 }]
    - do: click
      name: ult
      expect:
          showsOf:
              - { name: w, shows: "a, b" }
          references: [{ ref: $lt.numItems, value: 2 }]
    - do: reload
      expect:
          showsOf:
              - { name: v, shows: "x + 1, y | hello, there friend | true, false, true | (1, 2), (3, 4)" }
              - { name: c, shows: "2 2" }
              - { name: w, shows: "a, b" }
          references: [{ ref: "$pl[2].x", value: 3 }, { ref: $lt.numItems, value: 2 }]
expectedFailures:
    cells:
        ref: "#4107, #4331"
        reason: "a text list can never take a change (a warning at load, and a list of texts refuses a b), a boolean list refuses three entries, and $pl[2].x past the end of the list as loaded is an unknown reference"
        fails:
            - 'after the load: unexpected warning doenet-w0223 at "<updateValue name=\"utl\"'
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"utl\"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"utl\"'
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"utl\"'
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"ubl\"'
            - "after step 4 (click): v shows"
            - "after step 4 (click): c shows"
            - "after step 4 (click): $pl[2].x is"
            - 'after step 4 (click): unexpected warning doenet-w0223 at "<updateValue name=\"utl\"'
            - 'after step 4 (click): unexpected warning doenet-w0223 at "<updateValue name=\"ubl\"'
            - "after step 5 (click): w shows"
            - "after step 5 (click): $lt.numItems is"
            - 'after step 5 (click): unexpected warning doenet-w0223 at "<updateValue name=\"utl\"'
            - 'after step 5 (click): unexpected warning doenet-w0223 at "<updateValue name=\"ubl\"'
            - 'after step 5 (click): unexpected warning doenet-w0223 at "<updateValue name=\"ult\"'
            - "after step 6 (reload): v shows"
            - "after step 6 (reload): c shows"
            - "after step 6 (reload): w shows"
            - "after step 6 (reload): $pl[2].x is"
            - "after step 6 (reload): $lt.numItems is"
            - 'after step 6 (reload): unexpected warning doenet-w0223 at "<updateValue name=\"utl\"'
```

```yaml case
principle: INTERACTION-1.7
name: a list input bound to a list shows what an updateValue sets it to, and what is typed in it is appended to
doenetML: <list name="l" type="number"/><mathInput list name="mi" bindValueTo="$l"/><updateValue name="set" target="$l" newValue="1 2 3"/><updateValue name="add" target="$l" newValue="$l 4"/>
expect: { shows: "[]" }
steps:
    - { do: click, name: set, expect: { shows: "1, 2, 3 [1, 2, 3]" } }
    - { do: typeMath, name: mi, value: "5, 6", expect: { shows: "5, 6 [5, 6]" } }
    - { do: click, name: add, expect: { shows: "5, 6, 4 [5, 6, 4]" } }
```

```yaml case
principle: LISTS-2.3
name: a property after an entry of a list is a target, and after the whole list names nothing
doenetML: <list name="pts" type="point">(1,2) (3,4)</list><updateValue name="ux" target="$pts[2].x" newValue="7"/><updateValue name="ub" target="$pts.x" newValue="7"/>
expect:
    shows: "(1, 2), (3, 4) ⟦⟧"
    diagnostics:
        - { level: error, marks: $pts.x, quotes: [$pts.x], code: doenet-w0200 }
steps:
    - do: click
      name: ub
      expect:
          shows: "(1, 2), (3, 4) ⟦⟧"
          diagnostics:
              - { level: error, marks: $pts.x, quotes: [$pts.x], code: doenet-w0200 }
    - do: click
      name: ux
      expect:
          shows: "(1, 2), (7, 4) ⟦⟧"
          diagnostics:
              - { level: error, marks: $pts.x, quotes: [$pts.x], code: doenet-w0200 }
expectedFailures:
    js:
        ref: "#2674"
        reason: "the error at $pts.x draws no error box"
        fails:
            - "after the load: shows"
            - "after step 1 (click): shows"
            - "after step 2 (click): shows"
    cells:
        ref: "#3045, #3854"
        reason: "the error (cells-unknown-prop) doesn't quote $pts.x, and a click of ub adds a warning (w0223)"
        fails:
            - 'after the load: no error at "$pts.x"'
            - 'after the load: unexpected error cells-unknown-prop at "$pts.x"'
            - 'after step 1 (click): no error at "$pts.x"'
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"ub\"'
            - 'after step 1 (click): unexpected error cells-unknown-prop at "$pts.x"'
            - 'after step 2 (click): no error at "$pts.x"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"ub\"'
            - 'after step 2 (click): unexpected error cells-unknown-prop at "$pts.x"'
```

```yaml case
principle: LISTS-2.3
name: an index on a property after a list or a collect names nothing as a target; after an index into the items it is that item's
doenetML: |
    <list name="pts" type="point">(1,2) (3,4)</list>
    <graph name="g"><point name="A">(1,2)</point><point name="B">(3,4)</point></graph>
    <setup><collect name="c" componentType="point" from="$g"/></setup>
    <updateValue name="uys" target="$pts.xs[2]" newValue="8"/>
    <updateValue name="ucys" target="$c.xs[2]" newValue="6"/>
    <updateValue name="ui" target="$pts[1].xs[2]" newValue="9"/>
    <updateValue name="uci" target="$c[1].xs[2]" newValue="6"/>
expect:
    shows: "(1, 2), (3, 4) [graph: point, point] ⟦⟧ ⟦⟧"
    references: [{ ref: $A, value: "(1,2)" }, { ref: $B, value: "(3,4)" }]
    diagnostics:
        - { level: error, marks: "$pts.xs[2]", quotes: ["$pts.xs[2]"] }
        - { level: error, marks: "$c.xs[2]", quotes: ["$c.xs[2]"] }
steps:
    - do: click
      name: uys
      expect:
          shows: "(1, 2), (3, 4) [graph: point, point] ⟦⟧ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$pts.xs[2]", quotes: ["$pts.xs[2]"] }
              - { level: error, marks: "$c.xs[2]", quotes: ["$c.xs[2]"] }
    - do: click
      name: ucys
      expect:
          references: [{ ref: $A, value: "(1,2)" }, { ref: $B, value: "(3,4)" }]
          diagnostics:
              - { level: error, marks: "$pts.xs[2]", quotes: ["$pts.xs[2]"] }
              - { level: error, marks: "$c.xs[2]", quotes: ["$c.xs[2]"] }
    - do: click
      name: ui
      expect:
          shows: "(1, 9), (3, 4) [graph: point, point] ⟦⟧ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$pts.xs[2]", quotes: ["$pts.xs[2]"] }
              - { level: error, marks: "$c.xs[2]", quotes: ["$c.xs[2]"] }
    - do: click
      name: uci
      expect:
          references: [{ ref: $A, value: "(1,6)" }, { ref: $B, value: "(3,4)" }]
          diagnostics:
              - { level: error, marks: "$pts.xs[2]", quotes: ["$pts.xs[2]"] }
              - { level: error, marks: "$c.xs[2]", quotes: ["$c.xs[2]"] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "no error box; after the collect, a warning (w0200), not an error"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$c.xs[2]"'
            - 'after the load: unexpected warning doenet-w0200 at "$c.xs[2]"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "$c.xs[2]"'
            - 'after step 1 (click): unexpected warning doenet-w0200 at "$c.xs[2]"'
            - 'after step 2 (click): no error at "$c.xs[2]"'
            - 'after step 2 (click): unexpected warning doenet-w0200 at "$c.xs[2]"'
            - "after step 3 (click): shows"
            - 'after step 3 (click): no error at "$c.xs[2]"'
            - 'after step 3 (click): unexpected warning doenet-w0200 at "$c.xs[2]"'
            - 'after step 4 (click): no error at "$c.xs[2]"'
            - 'after step 4 (click): unexpected warning doenet-w0200 at "$c.xs[2]"'
    cells:
        ref: "#2989, #3045, #3854"
        reason: "a point has no xs property: every target is an error that doesn't quote it, so no click changes anything, each adding a warning (w0223)"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$pts.xs[2]"'
            - 'after the load: no error at "$c.xs[2]"'
            - 'after the load: unexpected error cells-unknown-prop at "$pts.xs[2]"'
            - 'after the load: unexpected error cells-unknown-prop at "$c.xs[2]"'
            - 'after the load: unexpected error cells-unknown-prop at "$pts[1].xs[2]"'
            - 'after the load: unexpected error cells-unknown-prop at "$c[1].xs[2]"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "$pts.xs[2]"'
            - 'after step 1 (click): no error at "$c.xs[2]"'
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uys\"'
            - 'after step 1 (click): unexpected error cells-unknown-prop at "$pts.xs[2]"'
            - 'after step 1 (click): unexpected error cells-unknown-prop at "$c.xs[2]"'
            - 'after step 1 (click): unexpected error cells-unknown-prop at "$pts[1].xs[2]"'
            - 'after step 1 (click): unexpected error cells-unknown-prop at "$c[1].xs[2]"'
            - 'after step 2 (click): no error at "$pts.xs[2]"'
            - 'after step 2 (click): no error at "$c.xs[2]"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uys\"'
            - 'after step 2 (click): unexpected error cells-unknown-prop at "$pts.xs[2]"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"ucys\"'
            - 'after step 2 (click): unexpected error cells-unknown-prop at "$c.xs[2]"'
            - 'after step 2 (click): unexpected error cells-unknown-prop at "$pts[1].xs[2]"'
            - 'after step 2 (click): unexpected error cells-unknown-prop at "$c[1].xs[2]"'
            - "after step 3 (click): shows"
            - 'after step 3 (click): no error at "$pts.xs[2]"'
            - 'after step 3 (click): no error at "$c.xs[2]"'
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uys\"'
            - 'after step 3 (click): unexpected error cells-unknown-prop at "$pts.xs[2]"'
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"ucys\"'
            - 'after step 3 (click): unexpected error cells-unknown-prop at "$c.xs[2]"'
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"ui\"'
            - 'after step 3 (click): unexpected error cells-unknown-prop at "$pts[1].xs[2]"'
            - 'after step 3 (click): unexpected error cells-unknown-prop at "$c[1].xs[2]"'
            - "after step 4 (click): $A is"
            - 'after step 4 (click): no error at "$pts.xs[2]"'
            - 'after step 4 (click): no error at "$c.xs[2]"'
            - 'after step 4 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uys\"'
            - 'after step 4 (click): unexpected error cells-unknown-prop at "$pts.xs[2]"'
            - 'after step 4 (click): unexpected warning doenet-w0223 at "<updateValue name=\"ucys\"'
            - 'after step 4 (click): unexpected error cells-unknown-prop at "$c.xs[2]"'
            - 'after step 4 (click): unexpected warning doenet-w0223 at "<updateValue name=\"ui\"'
            - 'after step 4 (click): unexpected error cells-unknown-prop at "$pts[1].xs[2]"'
            - 'after step 4 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uci\"'
            - 'after step 4 (click): unexpected error cells-unknown-prop at "$c[1].xs[2]"'
```

```yaml case
principle: [ACTIONS-1.3, LISTS-2.10]
name: a list of points set to a list of maths takes its tuples as points
doenetML: |
    <list name="ml" type="math">(1,1) (2,2)</list>
    <p name="v"><list name="pl" type="point">(0,0) (0,0)</list></p>
    <p name="s"><list type="point">$ml</list></p>
    <updateValue name="u" target="$pl" newValue="$ml"/>
expect:
    showsOf:
        - { name: v, shows: "(0, 0), (0, 0)" }
        - { name: s, shows: "(1, 1), (2, 2)" }
steps:
    - do: click
      name: u
      expect:
          showsOf:
              - { name: v, shows: "(1, 1), (2, 2)" }
    - do: reload
      expect:
          showsOf:
              - { name: v, shows: "(1, 1), (2, 2)" }
expectedFailures:
    cells:
        ref: "#4389"
        reason: "a list of points from a list of maths is split wrongly"
        fails:
            - "after the load: s shows"
```

```yaml case
principle: [ACTIONS-1.3, LISTS-2.10]
name: a list of points set to a list of vectors, and a list of vectors set to a list of maths, writing its entry from elsewhere through
doenetML: |
    <list name="ml" type="math">(1,1) (2,2)</list>
    <list name="vl0" type="vector">(7,7) (8,8)</list>
    <vector name="V">(5,5)</vector>
    <p name="v"><list name="pl" type="point">(0,0) (0,0)</list> | <list name="vl" type="vector">$V (0,0)</list> | $V</p>
    <updateValue name="u1" target="$pl" newValue="$vl0"/>
    <updateValue name="u2" target="$vl" newValue="$ml"/>
expect:
    showsOf:
        - { name: v, shows: "(0, 0), (0, 0) | (5, 5), (0, 0) | (5, 5)" }
steps:
    - do: click
      name: u1
      expect:
          showsOf:
              - { name: v, shows: "(7, 7), (8, 8) | (5, 5), (0, 0) | (5, 5)" }
    - do: click
      name: u2
      expect:
          showsOf:
              - { name: v, shows: "(7, 7), (8, 8) | (1, 1), (2, 2) | (1, 1)" }
expectedFailures:
    cells:
        ref: "#3445"
        reason: 'unsupported: a <list type="vector">, so the point list set from one is blank and the other target is in error'
        fails:
            - "after the load: v shows"
            - 'after the load: unexpected error cells-unsupported at "<list name=\"vl0\" type=\"vector\">(7,7) (8,8)</list>"'
            - 'after the load: unexpected error cells-unsupported at "<list name=\"vl\" type=\"vector\">$V (0,0)</list>"'
            - 'after the load: unexpected error cells-boxed-referent at "<updateValue name=\"u2\" target=\"$vl\" newValue=\"$ml\"/>"'
            - "after step 1 (click): v shows"
            - 'after step 1 (click): unexpected error cells-unsupported at "<list name=\"vl0\" type=\"vector\">(7,7) (8,8)</list>"'
            - 'after step 1 (click): unexpected error cells-unsupported at "<list name=\"vl\" type=\"vector\">$V (0,0)</list>"'
            - 'after step 1 (click): unexpected error cells-boxed-referent at "<updateValue name=\"u2\" target=\"$vl\" newValue=\"$ml\"/>"'
            - "after step 2 (click): Error: no click for a <_error>"
```

```yaml case
name: an extend of a list of points from elsewhere writes each through, and another count the DoenetML fixes is an error at load
doenetML: |
    <point name="P">(1,2)</point><point name="Q">(3,4)</point>
    <p name="v"><list name="pl" type="point">$P</list> | <list name="ple" extend="$pl"/> | <list name="pl2" type="point">$P $Q (7,7)</list> | <list name="ple2" extend="$pl2"/> | <list name="ml" type="math">$P.x</list> | <list name="mle" extend="$ml"/></p>
    <updateValue name="u1" target="$ple" newValue="(5,6)"/>
    <updateValue name="u2" target="$ple2" newValue="(1,1) (2,2) (3,3)"/>
    <updateValue name="u3" target="$mle" newValue="9"/>
    <p name="b"><updateValue name="u4" target="$ple" newValue="(5,6) (7,8)"/></p>
expect:
    showsOf:
        - { name: v, shows: "(1, 2) | (1, 2) | (1, 2), (3, 4), (7, 7) | (1, 2), (3, 4), (7, 7) | 1 | 1" }
        - { name: b, shows: "⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="u4" target="$ple" newValue="(5,6) (7,8)"/>', quotes: [$P] }
steps:
    - do: click
      name: u1
      expect:
          showsOf:
              - { name: v, shows: "(5, 6) | (5, 6) | (5, 6), (3, 4), (7, 7) | (5, 6), (3, 4), (7, 7) | 5 | 5" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u4" target="$ple" newValue="(5,6) (7,8)"/>', quotes: [$P] }
    - do: click
      name: u2
      expect:
          showsOf:
              - { name: v, shows: "(1, 1) | (1, 1) | (1, 1), (2, 2), (3, 3) | (1, 1), (2, 2), (3, 3) | 1 | 1" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u4" target="$ple" newValue="(5,6) (7,8)"/>', quotes: [$P] }
    - do: click
      name: u3
      expect:
          showsOf:
              - { name: v, shows: "(9, 1) | (9, 1) | (9, 1), (2, 2), (3, 3) | (9, 1), (2, 2), (3, 3) | 9 | 9" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u4" target="$ple" newValue="(5,6) (7,8)"/>', quotes: [$P] }
expectedFailures:
    js:
        ref: "#4112"
        reason: "no error at load: u4 is a button, whose click is refused with a warning"
        fails:
            - "after the load: b shows"
            - 'after the load: no error at "<updateValue name=\"u4\"'
            - 'after step 1 (click): no error at "<updateValue name=\"u4\"'
            - 'after step 2 (click): no error at "<updateValue name=\"u4\"'
            - 'after step 3 (click): no error at "<updateValue name=\"u4\"'
    cells:
        ref: "#4106, #4112"
        reason: "a list of points from elsewhere as a target is an arity error, the extend of a list of maths can never take a change, and u4 is no error at load"
        fails:
            - 'after the load: no error at "<updateValue name=\"u4\"'
            - 'after the load: unexpected error cells-arity-mismatch at "<updateValue name=\"u1\" target=\"$ple\" newValue=\"(5,6)\"/>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<updateValue name=\"u2\" target=\"$ple2\" newValue=\"(1,1) (2,2) (3,3)\"/>"'
            - 'after the load: unexpected warning doenet-w0223 at "<updateValue name=\"u3\" target=\"$mle\" newValue=\"9\"/>"'
            - 'after the load: unexpected error cells-arity-mismatch at "<updateValue name=\"u4\" target=\"$ple\" newValue=\"(5,6) (7,8)\"/>"'
            - "after step 1 (click): Error: no click for a <_error>"
```

```yaml case
principle: INTERACTION-1.6
name: a write to one entry of a list of points or vectors keeps its dimension, an error at load when both are written
doenetML: |
    <p name="v"><list name="vl" type="vector">(1,2) (3,4,5)</list> | <list name="pl" type="point">(1,2) (3,4,5)</list></p>
    <point name="P">(1,1)</point>
    <p name="b"><updateValue name="u1" target="$vl[1].displacement" newValue="(5,6,7)"/><updateValue name="u2" target="$vl[2].displacement" newValue="(5,6)"/><updateValue name="u3" target="$pl[1].coords" newValue="(5,6,7)"/></p>
    <updateValue name="u4" target="$vl[1].displacement" newValue="(5,6)"/>
    <updateValue name="u5" target="$pl[2].coords" newValue="(5,6,7)"/>
    <updateValue name="u6" target="$vl[1].displacement" newValue="$P+(1,1)"/>
expect:
    showsOf:
        - { name: v, shows: "(1, 2), (3, 4, 5) | (1, 2), (3, 4, 5)" }
        - { name: b, shows: "⟦⟧ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="u1" target="$vl[1].displacement" newValue="(5,6,7)"/>' }
        - { level: error, marks: '<updateValue name="u2" target="$vl[2].displacement" newValue="(5,6)"/>' }
        - { level: error, marks: '<updateValue name="u3" target="$pl[1].coords" newValue="(5,6,7)"/>' }
steps:
    - do: click
      name: u4
      expect:
          showsOf:
              - { name: v, shows: "(5, 6), (3, 4, 5) | (1, 2), (3, 4, 5)" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1" target="$vl[1].displacement" newValue="(5,6,7)"/>' }
              - { level: error, marks: '<updateValue name="u2" target="$vl[2].displacement" newValue="(5,6)"/>' }
              - { level: error, marks: '<updateValue name="u3" target="$pl[1].coords" newValue="(5,6,7)"/>' }
    - do: click
      name: u5
      expect:
          showsOf:
              - { name: v, shows: "(5, 6), (3, 4, 5) | (1, 2), (5, 6, 7)" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1" target="$vl[1].displacement" newValue="(5,6,7)"/>' }
              - { level: error, marks: '<updateValue name="u2" target="$vl[2].displacement" newValue="(5,6)"/>' }
              - { level: error, marks: '<updateValue name="u3" target="$pl[1].coords" newValue="(5,6,7)"/>' }
    - do: click
      name: u6
      expect:
          showsOf:
              - { name: v, shows: "(2, 2), (3, 4, 5) | (1, 2), (5, 6, 7)" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u1" target="$vl[1].displacement" newValue="(5,6,7)"/>' }
              - { level: error, marks: '<updateValue name="u2" target="$vl[2].displacement" newValue="(5,6)"/>' }
              - { level: error, marks: '<updateValue name="u3" target="$pl[1].coords" newValue="(5,6,7)"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "no error at load: each click is refused with a warning"
        fails:
            - "after the load: b shows"
            - 'after the load: no error at "<updateValue name=\"u1\" target=\"$vl[1].displacement\" newValue=\"(5,6,7)\"/>"'
            - 'after the load: no error at "<updateValue name=\"u2\" target=\"$vl[2].displacement\" newValue=\"(5,6)\"/>"'
            - 'after the load: no error at "<updateValue name=\"u3\" target=\"$pl[1].coords\" newValue=\"(5,6,7)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"u1\" target=\"$vl[1].displacement\" newValue=\"(5,6,7)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"u2\" target=\"$vl[2].displacement\" newValue=\"(5,6)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"u3\" target=\"$pl[1].coords\" newValue=\"(5,6,7)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"u1\" target=\"$vl[1].displacement\" newValue=\"(5,6,7)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"u2\" target=\"$vl[2].displacement\" newValue=\"(5,6)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"u3\" target=\"$pl[1].coords\" newValue=\"(5,6,7)\"/>"'
            - 'after step 3 (click): no error at "<updateValue name=\"u1\" target=\"$vl[1].displacement\" newValue=\"(5,6,7)\"/>"'
            - 'after step 3 (click): no error at "<updateValue name=\"u2\" target=\"$vl[2].displacement\" newValue=\"(5,6)\"/>"'
            - 'after step 3 (click): no error at "<updateValue name=\"u3\" target=\"$pl[1].coords\" newValue=\"(5,6,7)\"/>"'
    cells:
        ref: "#3445, #2989, #4378, #4098"
        reason: 'unsupported: a <list type="vector">; a point of three coordinates is an error; a property after an index is too deep; and a point read in a math newValue is cells-bad-math'
        fails:
            - "after the load: v shows"
            - "after the load: b shows"
            - 'after the load: no error at "<updateValue name=\"u1\" target=\"$vl[1].displacement\" newValue=\"(5,6,7)\"/>"'
            - 'after the load: no error at "<updateValue name=\"u2\" target=\"$vl[2].displacement\" newValue=\"(5,6)\"/>"'
            - 'after the load: no error at "<updateValue name=\"u3\" target=\"$pl[1].coords\" newValue=\"(5,6,7)\"/>"'
            - 'after the load: unexpected error cells-unsupported at "<list name=\"vl\" type=\"vector\">(1,2) (3,4,5)</list>"'
            - 'after the load: unexpected error cells-bad-math at "<list name=\"pl\" type=\"point\">(1,2) (3,4,5)</list>"'
            - 'after the load: unexpected error cells-path-too-deep at "$vl[1].displacement"'
            - 'after the load: unexpected error cells-path-too-deep at "$vl[2].displacement"'
            - 'after the load: unexpected error cells-bad-math at "<updateValue name=\"u6\" target=\"$vl[1].displacement\" newValue=\"$P+(1,1)\"/>"'
            - "after step 1 (click): v shows"
            - 'after step 1 (click): no error at "<updateValue name=\"u1\" target=\"$vl[1].displacement\" newValue=\"(5,6,7)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"u2\" target=\"$vl[2].displacement\" newValue=\"(5,6)\"/>"'
            - 'after step 1 (click): no error at "<updateValue name=\"u3\" target=\"$pl[1].coords\" newValue=\"(5,6,7)\"/>"'
            - 'after step 1 (click): unexpected error cells-unsupported at "<list name=\"vl\" type=\"vector\">(1,2) (3,4,5)</list>"'
            - 'after step 1 (click): unexpected error cells-bad-math at "<list name=\"pl\" type=\"point\">(1,2) (3,4,5)</list>"'
            - 'after step 1 (click): unexpected error cells-path-too-deep at "$vl[1].displacement"'
            - 'after step 1 (click): unexpected error cells-path-too-deep at "$vl[2].displacement"'
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"u4\" target=\"$vl[1].displacement\" newValue=\"(5,6)\"/>"'
            - 'after step 1 (click): unexpected error cells-bad-math at "<updateValue name=\"u6\" target=\"$vl[1].displacement\" newValue=\"$P+(1,1)\"/>"'
            - "after step 2 (click): v shows"
            - 'after step 2 (click): no error at "<updateValue name=\"u1\" target=\"$vl[1].displacement\" newValue=\"(5,6,7)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"u2\" target=\"$vl[2].displacement\" newValue=\"(5,6)\"/>"'
            - 'after step 2 (click): no error at "<updateValue name=\"u3\" target=\"$pl[1].coords\" newValue=\"(5,6,7)\"/>"'
            - 'after step 2 (click): unexpected error cells-unsupported at "<list name=\"vl\" type=\"vector\">(1,2) (3,4,5)</list>"'
            - 'after step 2 (click): unexpected error cells-bad-math at "<list name=\"pl\" type=\"point\">(1,2) (3,4,5)</list>"'
            - 'after step 2 (click): unexpected error cells-path-too-deep at "$vl[1].displacement"'
            - 'after step 2 (click): unexpected error cells-path-too-deep at "$vl[2].displacement"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"u4\" target=\"$vl[1].displacement\" newValue=\"(5,6)\"/>"'
            - 'after step 2 (click): unexpected error cells-bad-math at "<updateValue name=\"u6\" target=\"$vl[1].displacement\" newValue=\"$P+(1,1)\"/>"'
            - "after step 3 (click): Error: no click for a <_error>"
```

```yaml case
name: a list of points or vectors with a piece of one coordinate is a list of its own pieces, set as a whole
doenetML: |
    <p name="v"><list name="pl" type="point">(1,2) 2</list> | <list name="vl" type="vector">(1,2) 2</list></p>
    <updateValue name="u1" target="$pl" newValue="(1,2)"/>
    <updateValue name="u2" target="$vl" newValue="(1,2)"/>
expect:
    showsOf:
        - { name: v, shows: "(1, 2), 2 | (1, 2), 2" }
steps:
    - do: click
      name: u1
      expect:
          showsOf:
              - { name: v, shows: "(1, 2) | (1, 2), 2" }
    - do: click
      name: u2
      expect:
          showsOf:
              - { name: v, shows: "(1, 2) | (1, 2)" }
expectedFailures:
    cells:
        ref: "#3445, #2989"
        reason: 'unsupported: a <list type="vector">; a point has two coordinates, so the piece 2 is (2, ＿)'
        fails:
            - "after the load: v shows"
            - 'after the load: unexpected error cells-unsupported at "<list name=\"vl\" type=\"vector\">(1,2) 2</list>"'
            - 'after the load: unexpected error cells-boxed-referent at "<updateValue name=\"u2\" target=\"$vl\" newValue=\"(1,2)\"/>"'
            - "after step 1 (click): v shows"
            - 'after step 1 (click): unexpected error cells-unsupported at "<list name=\"vl\" type=\"vector\">(1,2) 2</list>"'
            - 'after step 1 (click): unexpected error cells-boxed-referent at "<updateValue name=\"u2\" target=\"$vl\" newValue=\"(1,2)\"/>"'
            - "after step 2 (click): Error: no click for a <_error>"
```

```yaml case
name: a list of points written as a symbol and a sum is two entries and takes a write of any count; one with a sum reading a reference can't take another count, an error at load
doenetML: |
    <math name="a">3</math>
    <p name="v"><list name="pl2" type="point">x (1,2)+(1,1)</list> | <list name="pla" type="point">(1,2) $a+1</list></p>
    <updateValue name="u3" target="$pl2" newValue="(5,6) (7,8) (9,9)"/>
    <p name="b"><updateValue name="u4" target="$pla" newValue="(1,2)"/></p>
expect:
    showsOf:
        - { name: v, shows: "x, (2, 3) | (1, 2), 4" }
        - { name: b, shows: "⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="u4" target="$pla" newValue="(1,2)"/>', quotes: [$a] }
steps:
    - do: click
      name: u3
      expect:
          showsOf:
              - { name: v, shows: "(5, 6), (7, 8), (9, 9) | (1, 2), 4" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u4" target="$pla" newValue="(1,2)"/>', quotes: [$a] }
    - do: reload
      expect:
          showsOf:
              - { name: v, shows: "(5, 6), (7, 8), (9, 9) | (1, 2), 4" }
          diagnostics:
              - { level: error, marks: '<updateValue name="u4" target="$pla" newValue="(1,2)"/>', quotes: [$a] }
expectedFailures:
    js:
        ref: "#4112"
        reason: "no error at load: u4 is a button, whose click is refused with a warning"
        fails:
            - "after the load: b shows"
            - 'after the load: no error at "<updateValue name=\"u4\" target=\"$pla\" newValue=\"(1,2)\"/>" quoting ["$a"]'
            - 'after step 1 (click): no error at "<updateValue name=\"u4\" target=\"$pla\" newValue=\"(1,2)\"/>" quoting ["$a"]'
            - 'after step 2 (reload): no error at "<updateValue name=\"u4\" target=\"$pla\" newValue=\"(1,2)\"/>" quoting ["$a"]'
    cells:
        ref: "#4389, #4112"
        reason: "the point list is split wrongly: x is (NaN, ＿), and $a+1 is cells-bad-math; u4 is no error at load"
        fails:
            - "after the load: v shows"
            - 'after the load: no error at "<updateValue name=\"u4\" target=\"$pla\" newValue=\"(1,2)\"/>" quoting ["$a"]'
            - 'after the load: unexpected error cells-bad-math at "<list name=\"pla\" type=\"point\">(1,2) $a+1</list>"'
            - 'after the load: unexpected error cells-boxed-referent at "<updateValue name=\"u4\" target=\"$pla\" newValue=\"(1,2)\"/>"'
            - "after step 1 (click): v shows"
            - 'after step 1 (click): no error at "<updateValue name=\"u4\" target=\"$pla\" newValue=\"(1,2)\"/>" quoting ["$a"]'
            - 'after step 1 (click): unexpected error cells-bad-math at "<list name=\"pla\" type=\"point\">(1,2) $a+1</list>"'
            - 'after step 1 (click): unexpected error cells-boxed-referent at "<updateValue name=\"u4\" target=\"$pla\" newValue=\"(1,2)\"/>"'
            - "after step 2 (reload): v shows"
            - 'after step 2 (reload): no error at "<updateValue name=\"u4\" target=\"$pla\" newValue=\"(1,2)\"/>" quoting ["$a"]'
            - 'after step 2 (reload): unexpected error cells-bad-math at "<list name=\"pla\" type=\"point\">(1,2) $a+1</list>"'
            - 'after step 2 (reload): unexpected error cells-boxed-referent at "<updateValue name=\"u4\" target=\"$pla\" newValue=\"(1,2)\"/>"'
```

### ACTIONS-1.5: a `<callAction>` runs its target's action, with one `value` read as that action declares

**Rule.** A `<callAction target="$x" actionName="…">` runs the named action of `x`, as clicking
or using `x` would. An action that takes a value is given it with one attribute, `value`, read as
the type the action declares, decided at load from the target's tag and `actionName` (as
ACTIONS-1.3 reads `newValue`): `<callAction target="$g" actionName="deleteChildren" value="2"/>`.
A `value` given to an action that takes none, or missing where one is needed, is an error at load;
a value of an unrelated type is REFERENCES-2.2's error.

An `actionName` naming an action the target's tag doesn't have is, where the DoenetML decides the
target's tag, an action that can never act (ACTIONS-1.2): an error at load, at `actionName`, with
an error box in place of the `<callAction>`. Nothing chained to it with `triggerWith` runs; the
other actions of a `<triggerSet>` it is in still run (DIAGNOSTICS-2.5). Where a value that can
change picks the target, it is an info instead (DIAGNOSTICS-2.2), given when the target picked
lacks the action, and the `<callAction>` then counts as having acted (ACTIONS-1.1).

An action the target has, but that the DoenetML shows it refuses whenever it runs, as
`reflectPolygon` on a polygon whose `allowReflection` is written `false` (polygon.reflect), can
never act either: an error at load, at the `<callAction>`, with an error box in its place, and
nothing chained to it runs. Where a value that can change decides the refusal
(`allowReflection="$b"`), a click while it refuses does nothing, with an info at the `<callAction>`
(DIAGNOSTICS-2.2).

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
| `<number name="n">1</number><callAction name="ca" target="$n" actionName="spin"/>` | an error at `actionName="spin"`, at load, an error box in place of `ca`: `1` |
| `<selectRandomNumbers name="s"/><callAction name="ca" target="$s" actionName="resample"/>` | an error at `actionName="resample"`, at load: a selection is made once, so it has no `resample` (`sampleRandomNumbers.select-no-resample`), an error box in place of `ca` |
| `<graph><polygon name="q" allowReflection="false" vertices="(0,0) (6,0) (0,6)"/></graph><callAction name="ca" target="$q" actionName="reflectPolygon"/>` | an error at the `<callAction>`, at load, an error box in its place: the polygon never flips |

**Exceptions.** What a list write can and can't change: ACTIONS-1.4. An entry read in the same
`<triggerSet>` after a removal: ACTIONS-2.1. `addChildren` and `deleteChildren` on a `fixed`
container, and the checks on the children added: INTERACTION-1.5.

**Why.** A list's actions say what the author means directly, and avoid the spacing of
`newValue="$l$x"`, which reads as one entry.

**Related.** ACTIONS-1.3, ACTIONS-1.4, ACTIONS-2.1, REFERENCES-2.2, INTERACTION-1.5,
DIAGNOSTICS-2.5, DIAGNOSTICS-2.8.

**Status.** Known violations: #2690 (no `value`, and no list actions: `deleteChildren` takes
`number` or `numbers`, which the converter, #2457, will rewrite); #3934 (an
action the target's tag doesn't have is a button with a warning, given at the click by the
JavaScript core and at load by the cells core, not an error at load, and what is chained to it
runs); #4120 (a `<callAction>` of an action its target refuses as written, as
`reflectPolygon` with `allowReflection="false"`, is a button whose click changes nothing).

**Cases.**

```yaml case
name: a callAction runs its target's action
doenetML: <number name="n">1</number><updateValue name="uv" target="$n" newValue="$n+1"/><callAction name="ca" target="$uv" actionName="updateValue"/>
expect: { shows: "1" }
steps:
    - do: click
      name: ca
      expect: { shows: "2" }
```

```yaml case
name: a list's append takes its value as a list of the entry type
doenetML: <list name="l">1 2 3</list><callAction name="ca" target="$l" actionName="append" value="4 5"/>
expect: { shows: "1, 2, 3" }
steps:
    - do: click
      name: ca
      expect: { shows: "1, 2, 3, 4, 5" }
expectedFailures:
    js:
        ref: "#2690"
        reason: "value is an invalid attribute, and a list has no append (w0102)"
        fails:
            - 'after the load: unexpected error doenet-e0004 at "value=\"4 5\""'
            - "after step 1 (click): shows"
            - 'after step 1 (click): unexpected error doenet-e0004 at "value=\"4 5\""'
            - 'after step 1 (click): unexpected warning doenet-w0102 at "<callAction name=\"ca\" target=\"$l\"'
    cells:
        ref: "#2690"
        reason: "value is an unsupported attribute, and a list has no append (w0102)"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<callAction name=\"ca\" target=\"$l\"'
            - 'after the load: unexpected warning doenet-w0102 at "<callAction name=\"ca\" target=\"$l\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): unexpected error cells-unsupported-attribute at "<callAction name=\"ca\" target=\"$l\"'
            - 'after step 1 (click): unexpected warning doenet-w0102 at "<callAction name=\"ca\" target=\"$l\"'
```

```yaml case
principle: DIAGNOSTICS-2.5
name: an action the target's tag doesn't have is an error at actionName, and an error box in place of the action
doenetML: |
    <p name="pn"><number name="n">1</number></p>
    <p name="pb"><callAction name="ca" target="$n" actionName="spin"/></p>
    <updateValue name="free" target="$n" newValue="$n+1"/>
expect:
    showsOf:
        - { name: pn, shows: "1" }
        - { name: pb, shows: "⟦⟧" }
    diagnostics:
        - { level: error, marks: actionName="spin" }
steps:
    - do: click
      name: free
      expect:
          showsOf:
              - { name: pn, shows: "2" }
              - { name: pb, shows: "⟦⟧" }
          diagnostics:
              - { level: error, marks: actionName="spin" }
expectedFailures:
    js:
        ref: "#3934"
        reason: "no error at load: the callAction is a button"
        fails:
            - 'after the load: pb shows'
            - 'after the load: no error at "actionName=\"spin\""'
            - 'after step 1 (click): pb shows'
            - 'after step 1 (click): no error at "actionName=\"spin\""'
    cells:
        ref: "#3934"
        reason: "a warning at the callAction, not an error at actionName: it is a button"
        fails:
            - 'after the load: pb shows'
            - 'after the load: no error at "actionName=\"spin\""'
            - 'after the load: unexpected warning doenet-w0102 at "<callAction name=\"ca\"'
            - 'after step 1 (click): pb shows'
            - 'after step 1 (click): no error at "actionName=\"spin\""'
            - 'after step 1 (click): unexpected warning doenet-w0102 at "<callAction name=\"ca\"'
```

```yaml case
principle: DIAGNOSTICS-2.5
name: in a triggerSet, the actions beside one the target's tag doesn't have still run, and nothing chained to that one does
doenetML: |
    <p name="pn"><number name="n">1</number></p>
    <p name="pm"><number name="m">1</number></p>
    <p name="pk"><number name="k">1</number></p>
    <triggerSet name="ts">
      <callAction name="ca" target="$n" actionName="spin"/>
      <updateValue name="uv" target="$m" newValue="$m+1"/>
    </triggerSet>
    <updateValue name="after" target="$k" newValue="$k+1" triggerWith="$ca"/>
expect:
    showsOf:
        - { name: pm, shows: "1" }
    diagnostics:
        - { level: error, marks: actionName="spin" }
steps:
    - do: click
      name: ts
      expect:
          showsOf:
              - { name: pn, shows: "1" }
              - { name: pm, shows: "2" }
              - { name: pk, shows: "1" }
          diagnostics:
              - { level: error, marks: actionName="spin" }
expectedFailures:
    js:
        ref: "#3934"
        reason: "a warning at the callAction, given at the click, not an error at actionName at load, and what is chained to it runs"
        fails:
            - 'after the load: no error at "actionName=\"spin\""'
            - 'after step 1 (click): pk shows'
            - 'after step 1 (click): no error at "actionName=\"spin\""'
            - 'after step 1 (click): unexpected warning doenet-w0102 at "<callAction name=\"ca\"'
    cells:
        ref: "#3934"
        reason: "a warning at the callAction, not an error at actionName, and what is chained to it runs"
        fails:
            - 'after the load: no error at "actionName=\"spin\""'
            - 'after the load: unexpected warning doenet-w0102 at "<callAction name=\"ca\"'
            - 'after step 1 (click): no error at "actionName=\"spin\""'
            - 'after step 1 (click): unexpected warning doenet-w0102 at "<callAction name=\"ca\"'
            - 'after step 1 (click): pk shows'
```

```yaml case
name: resample on a selectRandomNumbers is an error at actionName, an error box in place of the action; its values stay, and the actions beside it still run
doenetML: |
    <p name="ps"><selectRandomNumbers name="s" from="1" to="10" numToSelect="3"/></p>
    <p name="pb"><callAction name="again" target="$s" actionName="resample"><label>Resample</label></callAction></p>
    <p name="pi"><number name="inSet">1</number> <number name="chained">1</number></p>
    <triggerSet name="ts"><label>Go</label>
      <callAction name="again2" target="$s" actionName="resample"/>
      <updateValue name="alongside" target="$inSet" newValue="5"/>
    </triggerSet>
    <updateValue name="after" target="$chained" newValue="7" triggerWith="$again2"/>
expect:
    showsOf:
        - { name: ps, shows: "«a»" }
        - { name: pb, shows: "⟦⟧" }
        - { name: pi, shows: "1 1" }
    diagnostics:
        - { level: error, marks: actionName="resample" }
        - { level: error, marks: actionName="resample" }
steps:
    - do: click
      name: ts
      expect:
          showsOf:
              - { name: ps, shows: "«a»" }
              - { name: pi, shows: "5 1" }
          diagnostics:
              - { level: error, marks: actionName="resample" }
              - { level: error, marks: actionName="resample" }
expectedFailures:
    js:
        ref: "#3934"
        reason: "a warning at the callAction, given at the click, not an error at actionName at load: it is a button, and what is chained to it runs"
        fails:
            - 'after the load: pb shows'
            - 'after the load: no error at "actionName=\"resample\""'
            - 'after step 1 (click): no error at "actionName=\"resample\""'
            - 'after step 1 (click): pi shows'
            - 'after step 1 (click): unexpected warning doenet-w0102 at "<callAction name=\"again2\"'
    cells:
        ref: "#3934, #3011"
        reason: "no resample action at all: a warning at each callAction, not an error at actionName; each is a button, and what is chained to it runs"
        fails:
            - 'after the load: pb shows'
            - 'after the load: no error at "actionName=\"resample\""'
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction name=\"again\"'
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction name=\"again2\"'
            - 'after step 1 (click): no error at "actionName=\"resample\""'
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\"again\"'
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\"again2\"'
            - 'after step 1 (click): pi shows'
```

```yaml case
principle: DIAGNOSTICS-2.2
name: an action a target picked by a value that can change lacks is an info while that target is picked, and what is chained to it runs
doenetML: |
    <booleanInput name="b"/>
    <p name="pt"><conditionalContent>
      <case condition="$b"><sampleRandomNumbers name="t" numSamples="5"/></case>
      <else><selectRandomNumbers name="t" numToSelect="5"/></else>
    </conditionalContent></p>
    <callAction name="ca" target="$t" actionName="resample"/>
    <p name="pm"><number name="m">1</number></p>
    <updateValue name="after" target="$m" newValue="$m+1" triggerWith="$ca"/>
expect:
    showsOf:
        - { name: pt, shows: "«a»" }
    diagnostics:
        - { level: info, marks: actionName="resample" }
steps:
    - do: click
      name: ca
      expect:
          showsOf:
              - { name: pt, shows: "«a»" }
              - { name: pm, shows: "2" }
          diagnostics:
              - { level: info, marks: actionName="resample" }
    - do: setBoolean
      name: b
      value: true
      expect:
          showsOf:
              - { name: pt, shows: "«c»" }
    - do: click
      name: ca
      expect:
          showsOf:
              - { name: pt, shows: "«≠c»" }
              - { name: pm, shows: "3" }
expectedFailures:
    js:
        ref: "#3934"
        reason: "a warning at the callAction, given at the click and kept after the target picked has the action, not an info at actionName"
        fails:
            - 'after the load: no info at "actionName=\"resample\""'
            - 'after step 1 (click): no info at "actionName=\"resample\""'
            - 'after step 1 (click): unexpected warning doenet-w0102 at "<callAction name=\"ca\"'
            - 'after step 2 (setBoolean): unexpected warning doenet-w0102 at "<callAction name=\"ca\"'
            - 'after step 3 (click): unexpected warning doenet-w0102 at "<callAction name=\"ca\"'
    cells:
        ref: "#3840, #3011"
        reason: "$t, declared as different tags in the two cases, is an unknown reference, so the callAction has no target; and no resample action"
        fails:
            - 'after the load: no info at "actionName=\"resample\""'
            - 'after the load: unexpected error doenet-w0104 at "$t"'
            - 'after step 1 (click): no info at "actionName=\"resample\""'
            - 'after step 1 (click): unexpected error doenet-w0104 at "$t"'
            - 'after step 2 (setBoolean): unexpected error doenet-w0104 at "$t"'
            - "after step 3 (click): pt shows"
            - 'after step 3 (click): unexpected error doenet-w0104 at "$t"'
```

```yaml case
name: a callAction submits an answer as its check-work button does
doenetML: <answer name="ans">x</answer><callAction name="sub" target="$ans" actionName="submitAnswer"/><p name="c">$ans.creditAchieved</p>
expect:
    showsOf:
        - { name: c, shows: "0" }
steps:
    - do: typeMath
      name: ans
      value: x
      expect:
          showsOf:
              - { name: c, shows: "0" }
    - do: click
      name: sub
      expect:
          showsOf:
              - { name: c, shows: "1" }
```

### ACTIONS-1.6: an action's target names one component

**Rule.** `target` names one component to change. A wrapper of one component stands for it, at
any depth: `$g` of a `<group>` holding one `<number>`, `$r[1]` of an iteration holding one, a
pick, a shown case (LISTS-2.4). `target` written as one reference to a wrapper of several
components (a `<group>` of several, a `<repeat>`, a `<repeatForSequence>`) names nothing it can
change, so the action can never act: an error at load at the action, with an error box in its
place, naming the target and what to write instead (`$g.a`, `$r[1].x`). An `<updateValue>` with no
`target` can never act either: an error at load, at its tag, with an error box in its place. An
action that calls on a component, a `<callAction>`, needs a component as its target: a `target` that
names a property (`$p.x`, `$p.coords`) names none it can call on, so it too is an error at load at
the action, with an error box in its place, quoting the target and saying to remove the property;
like any diagnostic at load it is given once, not again when the button is clicked. An
`<updateValue target="$p.x">` is unaffected: a property's value is something it can change
(ACTIONS-1.2).

**Examples.**
| Written | Result |
|---|---|
| `<group name="g"><number name="a">1</number><number name="b">2</number></group><updateValue name="uv" target="$g" newValue="7"/>` | shows `1 2`, then an error box in place of the `<updateValue>`: an error at it quoting `$g` |
| `<number name="n">1</number><updateValue name="uv" newValue="5"/>` | shows `1`, then an error box: an error at the `<updateValue>` |
| `<group name="g"><number name="a">1</number><number name="b">2</number></group><updateValue name="uv" target="$g.a" newValue="7"/>` | click `uv`: `7 2` |
| `<group name="g"><number name="c">1</number></group><updateValue name="uv" target="$g" newValue="9"/>` | click `uv`: `9` |
| `<repeatForSequence name="r" from="1" to="2"><number name="x">3</number></repeatForSequence><updateValue name="uv" target="$r[1]" newValue="8"/>` | click `uv`: `8 3` |
| `<point name="p">(1,2)</point><callAction name="cx" target="$p.x" actionName="movePoint"/>` | an error box in place of the `<callAction>`: an error at it quoting `$p.x` |

**Exceptions.** A list named as a target is one target: ACTIONS-1.4. A name after a collection:
LISTS-2.3.

**Why.** A wrapper of several has no one value to set (LISTS-2.4); saying so at load points the
author to the component they meant.

**Related.** ACTIONS-1.2, ACTIONS-1.4, LISTS-2.3, LISTS-2.4, DIAGNOSTICS-2.1.

**Status.** Known violations: #4120 (the JavaScript core: a wrapper of several is a warning,
`w0195`, with no error box; neither core reports an `<updateValue>` with no `target`); #4096 (the
cells core refuses a wrapper of one as a target); #3045 (the cells core's error at a wrapper of
several doesn't quote the target); #4571 (the JavaScript core: a `<callAction>` target that names a
property is a warning, `w0211`, with no error box); #4573 (the cells core's error at it quotes an
empty `target`).

**Cases.**

```yaml case
name: a callAction's target that names a property is an error at load, an error box in its place, given once; an updateValue may target a property
doenetML: |
    <number name="n">0</number><updateValue name="uv" target="$n" newValue="$n+1"><label>U</label></updateValue>
    <point name="p">(1,2)</point>
    <p name="btn"><callAction name="cx" target="$p.x" actionName="movePoint"><label>X</label></callAction> <callAction name="cc" target="$p.coords" actionName="movePoint"><label>C</label></callAction> <callAction name="ca" target="$uv" actionName="updateValue"><label>A</label></callAction> <updateValue name="ux" target="$p.x" newValue="5"><label>V</label></updateValue></p>
expect:
    shows: "0 U (1, 2) ⟦⟧ ⟦⟧ A V"
    diagnostics:
        - { level: error, marks: '<callAction name="cx" target="$p.x" actionName="movePoint"><label>X</label></callAction>', quotes: [$p.x] }
        - { level: error, marks: '<callAction name="cc" target="$p.coords" actionName="movePoint"><label>C</label></callAction>', quotes: [$p.coords] }
steps:
    - do: click
      name: ca
      expect:
          shows: "1 U (1, 2) ⟦⟧ ⟦⟧ A V"
          diagnostics:
              - { level: error, marks: '<callAction name="cx" target="$p.x" actionName="movePoint"><label>X</label></callAction>', quotes: [$p.x] }
              - { level: error, marks: '<callAction name="cc" target="$p.coords" actionName="movePoint"><label>C</label></callAction>', quotes: [$p.coords] }
    - do: click
      name: ux
      expect:
          shows: "1 U (5, 2) ⟦⟧ ⟦⟧ A V"
          diagnostics:
              - { level: error, marks: '<callAction name="cx" target="$p.x" actionName="movePoint"><label>X</label></callAction>', quotes: [$p.x] }
              - { level: error, marks: '<callAction name="cc" target="$p.coords" actionName="movePoint"><label>C</label></callAction>', quotes: [$p.coords] }
expectedFailures:
    js:
        ref: "#4571"
        reason: "a warning (w0211) at load, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<callAction name=\"cx\" target=\"$p.x\"'
            - 'after the load: no error at "<callAction name=\"cc\" target=\"$p.coords\"'
            - 'after the load: unexpected warning doenet-w0211 at "<callAction name=\"cx\" target=\"$p.x\"'
            - 'after the load: unexpected warning doenet-w0211 at "<callAction name=\"cc\" target=\"$p.coords\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<callAction name=\"cx\" target=\"$p.x\"'
            - 'after step 1 (click): no error at "<callAction name=\"cc\" target=\"$p.coords\"'
            - 'after step 1 (click): unexpected warning doenet-w0211 at "<callAction name=\"cx\" target=\"$p.x\"'
            - 'after step 1 (click): unexpected warning doenet-w0211 at "<callAction name=\"cc\" target=\"$p.coords\"'
            - "after step 2 (click): shows"
            - 'after step 2 (click): no error at "<callAction name=\"cx\" target=\"$p.x\"'
            - 'after step 2 (click): no error at "<callAction name=\"cc\" target=\"$p.coords\"'
            - 'after step 2 (click): unexpected warning doenet-w0211 at "<callAction name=\"cx\" target=\"$p.x\"'
            - 'after step 2 (click): unexpected warning doenet-w0211 at "<callAction name=\"cc\" target=\"$p.coords\"'
    cells:
        ref: "#4573"
        reason: "an error box (cells-unsupported) whose message quotes an empty target"
        fails:
            - 'after the load: no error at "<callAction name=\"cx\" target=\"$p.x\"'
            - 'after the load: no error at "<callAction name=\"cc\" target=\"$p.coords\"'
            - 'after the load: unexpected error cells-unsupported at "<callAction name=\"cx\" target=\"$p.x\"'
            - 'after the load: unexpected error cells-unsupported at "<callAction name=\"cc\" target=\"$p.coords\"'
            - 'after step 1 (click): no error at "<callAction name=\"cx\" target=\"$p.x\"'
            - 'after step 1 (click): no error at "<callAction name=\"cc\" target=\"$p.coords\"'
            - 'after step 1 (click): unexpected error cells-unsupported at "<callAction name=\"cx\" target=\"$p.x\"'
            - 'after step 1 (click): unexpected error cells-unsupported at "<callAction name=\"cc\" target=\"$p.coords\"'
            - 'after step 2 (click): no error at "<callAction name=\"cx\" target=\"$p.x\"'
            - 'after step 2 (click): no error at "<callAction name=\"cc\" target=\"$p.coords\"'
            - 'after step 2 (click): unexpected error cells-unsupported at "<callAction name=\"cx\" target=\"$p.x\"'
            - 'after step 2 (click): unexpected error cells-unsupported at "<callAction name=\"cc\" target=\"$p.coords\"'
```

```yaml case
name: a target that is a group of several, a repeat or a repeatForSequence is an error at load, an error box in place of the action
doenetML: |
    <group name="g"><number name="a">1</number><number name="b">2</number></group>
    <p name="pr"><repeat name="r" for="1 2" valueName="v"><number>$v</number></repeat> | <repeatForSequence name="rs" from="1" to="2" valueName="w"><number>$w</number></repeatForSequence></p>
    <p name="btn"><updateValue name="uv" target="$g" newValue="7"/><updateValue name="ur" target="$r" newValue="7"/><updateValue name="urs" target="$rs" newValue="7"/></p>
    <updateValue name="ua" target="$g.a" newValue="7"/>
expect:
    shows: "1 2 1, 2 | 1, 2 ⟦⟧ ⟦⟧ ⟦⟧"
    showsOf:
        - { name: btn, shows: "⟦⟧ ⟦⟧ ⟦⟧" }
    diagnostics:
        - { level: error, marks: '<updateValue name="uv" target="$g" newValue="7"/>', quotes: [$g] }
        - { level: error, marks: '<updateValue name="ur" target="$r" newValue="7"/>', quotes: [$r] }
        - { level: error, marks: '<updateValue name="urs" target="$rs" newValue="7"/>', quotes: [$rs] }
steps:
    - do: click
      name: ua
      expect:
          shows: "7 2 1, 2 | 1, 2 ⟦⟧ ⟦⟧ ⟦⟧"
          diagnostics:
              - { level: error, marks: '<updateValue name="uv" target="$g" newValue="7"/>', quotes: [$g] }
              - { level: error, marks: '<updateValue name="ur" target="$r" newValue="7"/>', quotes: [$r] }
              - { level: error, marks: '<updateValue name="urs" target="$rs" newValue="7"/>', quotes: [$rs] }
expectedFailures:
    js:
        ref: "#4120"
        reason: "a warning (w0195) at load, with no error box"
        fails:
            - "after the load: shows"
            - "after the load: btn shows"
            - 'after the load: no error at "<updateValue name=\"uv\"'
            - 'after the load: no error at "<updateValue name=\"ur\"'
            - 'after the load: no error at "<updateValue name=\"urs\"'
            - 'after the load: unexpected warning doenet-w0195 at "<updateValue name=\"uv\"'
            - 'after the load: unexpected warning doenet-w0195 at "<updateValue name=\"ur\"'
            - 'after the load: unexpected warning doenet-w0195 at "<updateValue name=\"urs\"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "<updateValue name=\"uv\"'
            - 'after step 1 (click): no error at "<updateValue name=\"ur\"'
            - 'after step 1 (click): no error at "<updateValue name=\"urs\"'
            - 'after step 1 (click): unexpected warning doenet-w0195 at "<updateValue name=\"uv\"'
            - 'after step 1 (click): unexpected warning doenet-w0195 at "<updateValue name=\"ur\"'
            - 'after step 1 (click): unexpected warning doenet-w0195 at "<updateValue name=\"urs\"'
    cells:
        ref: "#3045"
        reason: "an error box (cells-no-default-prop) whose message doesn't quote the target"
        fails:
            - 'after the load: no error at "<updateValue name=\"uv\"'
            - 'after the load: no error at "<updateValue name=\"ur\"'
            - 'after the load: no error at "<updateValue name=\"urs\"'
            - 'after the load: unexpected error cells-no-default-prop at "<updateValue name=\"uv\"'
            - 'after the load: unexpected error cells-no-default-prop at "<updateValue name=\"ur\"'
            - 'after the load: unexpected error cells-no-default-prop at "<updateValue name=\"urs\"'
            - 'after step 1 (click): no error at "<updateValue name=\"uv\"'
            - 'after step 1 (click): no error at "<updateValue name=\"ur\"'
            - 'after step 1 (click): no error at "<updateValue name=\"urs\"'
            - 'after step 1 (click): unexpected error cells-no-default-prop at "<updateValue name=\"uv\"'
            - 'after step 1 (click): unexpected error cells-no-default-prop at "<updateValue name=\"ur\"'
            - 'after step 1 (click): unexpected error cells-no-default-prop at "<updateValue name=\"urs\"'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: a target indexing into a group of several names nothing, an error at load, and its click changes nothing
doenetML: |
    <group name="grp"><point name="p">(3,2)</point> ignore me <point name="p2">(1,5)</point> ignore me too <point name="p3">(7,0)</point></group>
    <updateValue name="uv1" target="$grp[3].x" newValue="9"/><updateValue name="uv2" target="$grp[5].x" newValue="9"/>
    <updateValue name="free" target="$p2.x" newValue="9"/>
expect:
    shows: "(3, 2) ignore me (1, 5) ignore me too (7, 0) ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: "$grp[3].x", quotes: ["$grp[3].x"] }
        - { level: error, marks: "$grp[5].x", quotes: ["$grp[5].x"] }
steps:
    - do: click
      name: uv1
      expect:
          shows: "(3, 2) ignore me (1, 5) ignore me too (7, 0) ⟦⟧ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$grp[3].x", quotes: ["$grp[3].x"] }
              - { level: error, marks: "$grp[5].x", quotes: ["$grp[5].x"] }
    - do: click
      name: uv2
      expect:
          shows: "(3, 2) ignore me (1, 5) ignore me too (7, 0) ⟦⟧ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$grp[3].x", quotes: ["$grp[3].x"] }
              - { level: error, marks: "$grp[5].x", quotes: ["$grp[5].x"] }
    - do: click
      name: free
      expect:
          shows: "(3, 2) ignore me (9, 5) ignore me too (7, 0) ⟦⟧ ⟦⟧"
          diagnostics:
              - { level: error, marks: "$grp[3].x", quotes: ["$grp[3].x"] }
              - { level: error, marks: "$grp[5].x", quotes: ["$grp[5].x"] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "no error at load and no error box: each click warns (w0188, w0043)"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$grp[3].x"'
            - 'after the load: no error at "$grp[5].x"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "$grp[3].x"'
            - 'after step 1 (click): no error at "$grp[5].x"'
            - 'after step 1 (click): unexpected warning doenet-w0188 at "$grp[3].x"'
            - 'after step 1 (click): unexpected warning doenet-w0043 at "<updateValue name=\"uv1\"'
            - "after step 2 (click): shows"
            - 'after step 2 (click): no error at "$grp[3].x"'
            - 'after step 2 (click): no error at "$grp[5].x"'
            - 'after step 2 (click): unexpected warning doenet-w0188 at "$grp[3].x"'
            - 'after step 2 (click): unexpected warning doenet-w0043 at "<updateValue name=\"uv1\"'
            - 'after step 2 (click): unexpected warning doenet-w0188 at "$grp[5].x"'
            - 'after step 2 (click): unexpected warning doenet-w0043 at "<updateValue name=\"uv2\"'
            - "after step 3 (click): shows"
            - 'after step 3 (click): no error at "$grp[3].x"'
            - 'after step 3 (click): no error at "$grp[5].x"'
            - 'after step 3 (click): unexpected warning doenet-w0188 at "$grp[3].x"'
            - 'after step 3 (click): unexpected warning doenet-w0043 at "<updateValue name=\"uv1\"'
            - 'after step 3 (click): unexpected warning doenet-w0188 at "$grp[5].x"'
            - 'after step 3 (click): unexpected warning doenet-w0043 at "<updateValue name=\"uv2\"'
    cells:
        ref: "#3045, #3854"
        reason: "an error at load (cells-not-indexable) that doesn't quote the target, and each click adds a warning (w0223)"
        fails:
            - 'after the load: no error at "$grp[3].x"'
            - 'after the load: no error at "$grp[5].x"'
            - 'after the load: unexpected error cells-not-indexable at "$grp[3].x"'
            - 'after the load: unexpected error cells-not-indexable at "$grp[5].x"'
            - 'after step 1 (click): no error at "$grp[3].x"'
            - 'after step 1 (click): no error at "$grp[5].x"'
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv1\"'
            - 'after step 1 (click): unexpected error cells-not-indexable at "$grp[3].x"'
            - 'after step 1 (click): unexpected error cells-not-indexable at "$grp[5].x"'
            - 'after step 2 (click): no error at "$grp[3].x"'
            - 'after step 2 (click): no error at "$grp[5].x"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv1\"'
            - 'after step 2 (click): unexpected error cells-not-indexable at "$grp[3].x"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv2\"'
            - 'after step 2 (click): unexpected error cells-not-indexable at "$grp[5].x"'
            - 'after step 3 (click): no error at "$grp[3].x"'
            - 'after step 3 (click): no error at "$grp[5].x"'
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv1\"'
            - 'after step 3 (click): unexpected error cells-not-indexable at "$grp[3].x"'
            - 'after step 3 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv2\"'
            - 'after step 3 (click): unexpected error cells-not-indexable at "$grp[5].x"'
```

```yaml case
name: an updateValue with no target is an error at load, at the tag
doenetML: <number name="n">1</number> <updateValue name="uv" newValue="5"/>
expect:
    shows: "1 ⟦⟧"
    diagnostics:
        - { level: error, marks: '<updateValue name="uv" newValue="5"/>' }
expectedFailures:
    js:
        ref: "#4120"
        reason: "no diagnostic: a button that does nothing"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv\"'
    cells:
        ref: "#4120"
        reason: "no diagnostic: a button that does nothing"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv\"'
```

```yaml case
name: a name in the group is the one component
doenetML: <group name="g"><number name="a">1</number><number name="b">2</number></group><updateValue name="uv" target="$g.a" newValue="7"/>
expect: { shows: 1 2 }
steps:
    - do: click
      name: uv
      expect: { shows: 7 2 }
```

```yaml case
name: a group of one stands for its component
doenetML: <group name="g"><number name="c">1</number></group><updateValue name="uv" target="$g" newValue="9"/>
expect: { shows: "1" }
steps:
    - do: click
      name: uv
      expect: { shows: "9" }
expectedFailures:
    cells:
        ref: "#4096"
        reason: "a target of a group of one is refused as having no value (cells-no-default-prop): an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<updateValue name=\"uv\" target=\"$g\"'
            - "after step 1 (click): Error: no click for a <_error>"
```

```yaml case
name: an iteration of one stands for its component
doenetML: <repeatForSequence name="r" from="1" to="2"><number name="x">3</number></repeatForSequence><updateValue name="uv" target="$r[1]" newValue="8"/>
expect: { shows: "3, 3" }
steps:
    - do: click
      name: uv
      expect: { shows: "8, 3" }
```

```yaml case
name: an iteration of one of a repeat stands for its component, and a property or a name after its index is its component's
doenetML: |
    <p name="pr"><repeat name="r" for="1 2" valueName="v"><number name="n">$v</number></repeat></p>
    <p name="px"><repeat name="rx" for="1 2" valueName="v"><number name="x">3</number></repeat></p>
    <updateValue name="u3" target="$rx[1].x" newValue="9"/>
    <updateValue name="u2" target="$r[2].value" newValue="8"/>
    <updateValue name="u1" target="$r[1]" newValue="7"/>
expect:
    showsOf:
        - { name: pr, shows: "1, 2" }
        - { name: px, shows: "3, 3" }
steps:
    - { do: click, name: u3, expect: { showsOf: [ { name: px, shows: "9, 3" } ] } }
    - { do: click, name: u2, expect: { showsOf: [ { name: pr, shows: "1, 8" } ] } }
    - { do: click, name: u1, expect: { showsOf: [ { name: pr, shows: "7, 8" } ] } }
expectedFailures:
    cells:
        ref: "#3819, #3824"
        reason: "the value from literal text in for refuses the change (w0223), and the index before .value is dropped: an unknown reference"
        fails:
            - 'unexpected error doenet-w0104 at "$r[2].value"'
            - 'unexpected warning doenet-w0223 at "<updateValue name=\"u1\"'
            - 'unexpected warning doenet-w0223 at "<updateValue name=\"u2\"'
            - "after step 2 (click): pr shows"
            - "after step 3 (click): pr shows"
```

```yaml case
principle: LISTS-2.4
name: a group of one holding an input or a group of one, a pick of one and a shown case of one stand for their component
doenetML: |
    <p name="p1"><group name="g"><mathInput name="a" prefill="1"/></group></p>
    <p name="p2"><group name="g3"><group><number name="k">1</number></group></group></p>
    <p name="p3"><select name="s"><option><number name="sn">1</number></option></select></p>
    <booleanInput name="b" prefill="true"/>
    <p name="p4"><conditionalContent name="cc"><case condition="$b"><number name="cm">2</number></case></conditionalContent></p>
    <updateValue name="uv1" target="$g" newValue="7"/>
    <updateValue name="uv2" target="$g3" newValue="9"/>
    <updateValue name="uv3" target="$s" newValue="6"/>
    <updateValue name="uv4" target="$cc" newValue="5"/>
expect:
    showsOf:
        - { name: p1, shows: "[1]" }
        - { name: p2, shows: "1" }
        - { name: p3, shows: "1" }
        - { name: p4, shows: "2" }
steps:
    - { do: click, name: uv1, expect: { showsOf: [ { name: p1, shows: "[7]" } ] } }
    - { do: click, name: uv2, expect: { showsOf: [ { name: p2, shows: "9" } ] } }
    - { do: click, name: uv3, expect: { showsOf: [ { name: p3, shows: "6" } ] } }
    - { do: click, name: uv4, expect: { showsOf: [ { name: p4, shows: "5" } ] } }
expectedFailures:
    cells:
        ref: "#4096"
        reason: "a wrapper of one as a target is refused as having no value (cells-no-default-prop): each updateValue is an error box"
        fails:
            - "after the load: unexpected error cells-no-default-prop"
            - "after step 1 (click): Error: no click for a <_error>"
```

```yaml case
principle: LISTS-2.4
name: a property after a group of one is its component's; a setting of the group's own is the group's
doenetML: |
    <p name="p"><group name="g"><number name="n">1</number></group></p>
    <updateValue name="uv1" target="$g.value" newValue="8"/>
    <updateValue name="uv2" target="$g.hide" newValue="true"/>
expect: { showsOf: [ { name: p, shows: "1" } ] }
steps:
    - { do: click, name: uv1, expect: { showsOf: [ { name: p, shows: "8" } ] } }
    - { do: click, name: uv2, expect: { showsOf: [ { name: p, shows: "" } ], references: [ { ref: $n, value: 8 } ] } }
expectedFailures:
    cells:
        ref: "#4096"
        reason: "a group has no value or hide property: the targets are errors, and the clicks change nothing"
        fails:
            - "after the load: unexpected error cells-unknown-prop"
            - "after step 1 (click): p shows"
            - "after step 1 (click): unexpected error cells-unknown-prop"
            - "after step 1 (click): unexpected warning doenet-w0223"
            - "after step 2 (click): p shows"
            - "after step 2 (click): $n is"
            - "after step 2 (click): unexpected error cells-unknown-prop"
            - "after step 2 (click): unexpected warning doenet-w0223"
```

```yaml case
name: a property after a group of several, or after an iteration of several, names nothing as a target, an error
principle: LISTS-2.4
doenetML: |
    <p name="pg"><group name="g"><number name="a">1</number> <number name="b">2</number></group></p>
    <p name="pr"><repeat name="r" for="1 2" valueName="v"><number name="n">$v</number> <number name="m">0</number></repeat></p>
    <updateValue name="uv1" target="$g.value" newValue="7"/>
    <updateValue name="uv2" target="$r[1].value" newValue="7"/>
expect:
    shows: "1 2 1 0, 2 0 ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: $g.value }
        - { level: error, marks: "$r[1].value" }
steps:
    - do: click
      name: uv1
      expect:
          shows: "1 2 1 0, 2 0 ⟦⟧ ⟦⟧"
          diagnostics:
              - { level: error, marks: $g.value }
              - { level: error, marks: "$r[1].value" }
    - do: click
      name: uv2
      expect:
          shows: "1 2 1 0, 2 0 ⟦⟧ ⟦⟧"
          diagnostics:
              - { level: error, marks: $g.value }
              - { level: error, marks: "$r[1].value" }
expectedFailures:
    js:
        ref: "#2674"
        reason: "no error at load, but a warning at the click (w0044), and no error box"
        fails:
            - "after the load: shows"
            - "after step 1 (click): shows"
            - "after step 2 (click): shows"
            - 'no error at "$g.value"'
            - 'no error at "$r[1].value"'
            - 'unexpected warning doenet-w0044 at "<updateValue name=\"uv1\"'
            - 'unexpected warning doenet-w0044 at "<updateValue name=\"uv2\"'
    cells:
        ref: "#3854"
        reason: "a click of an updateValue whose target is an error adds a warning (w0223)"
        fails:
            - 'unexpected warning doenet-w0223 at "<updateValue name=\"uv1\"'
            - 'unexpected warning doenet-w0223 at "<updateValue name=\"uv2\"'
```

```yaml case
name: an animateFromSequence's target may be a group of one, or one iteration's component by index
doenetML: |
    <p name="pg"><group name="g"><number name="n">2.6</number></group></p>
    <p name="pr"><repeat name="r" for="1 2" valueName="v"><number name="m">0.4</number></repeat></p>
    <animateFromSequence name="a1" target="$g" from="1" to="5"/>
    <animateFromSequence name="a3" target="$r[2].m" from="1" to="5"/>
    <callAction name="s3" target="$a3" actionName="startAnimation"/>
    <callAction name="s1" target="$a1" actionName="startAnimation"/>
expect:
    showsOf:
        - { name: pg, shows: "2.6" }
        - { name: pr, shows: "0.4, 0.4" }
steps:
    - { do: click, name: s3, expect: { showsOf: [ { name: pr, shows: "0.4, 1" } ] } }
    - { do: click, name: s1, expect: { showsOf: [ { name: pg, shows: "3" } ] } }
expectedFailures:
    cells:
        ref: "#4096"
        reason: "a group of one as a target is refused as having no value: the animateFromSequence is an error box, and the callAction naming it one too"
        fails:
            - 'unexpected error cells-no-default-prop at "<animateFromSequence name=\"a1\"'
            - 'unexpected error cells-boxed-referent at "<callAction name=\"s1\"'
            - "after step 2 (click): Error: no click for a <_error>"
```

```yaml case
name: an animateFromSequence's target with a name after a repeat names nothing, an error
principle: LISTS-2.3
doenetML: |
    <p name="pr"><repeat name="r" for="1 2" valueName="v"><number name="m">0.4</number></repeat></p>
    <animateFromSequence name="a2" target="$r.m" from="1" to="5"/>
    <callAction name="s2" target="$a2" actionName="startAnimation"/>
expect:
    shows: "0.4, 0.4 ⟦⟧"
    diagnostics:
        - { level: error, marks: $r.m, quotes: [$r.m] }
steps:
    - do: click
      name: s2
      expect:
          shows: "0.4, 0.4 ⟦⟧"
          diagnostics:
              - { level: error, marks: $r.m, quotes: [$r.m] }
expectedFailures:
    js:
        ref: "#2674"
        reason: "a name after a repeat is warning w0200, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "$r.m"'
            - 'after the load: unexpected warning doenet-w0200 at "$r.m"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no error at "$r.m"'
            - 'after step 1 (click): unexpected warning doenet-w0200 at "$r.m"'
    cells:
        ref: "#3045"
        reason: "the error (cells-unknown-prop) doesn't quote $r.m"
        fails:
            - 'after the load: no error at "$r.m" quoting'
            - 'after the load: unexpected error cells-unknown-prop at "$r.m"'
            - 'after step 1 (click): no error at "$r.m" quoting'
            - 'after step 1 (click): unexpected error cells-unknown-prop at "$r.m"'
```

```yaml case
name: a path through a group and a paragraph names one component
doenetML: |
    <group name="grp">
      <p name="p1">Number <number name="n">1</number> and point <point name="P">(3,2)</point>.</p>
      <p name="p2">Text <text name="t">hello</text> and line <line name="l" through="(2,3) (1,2)"/>.</p>
    </group>
    <updateValue name="uv1" target="$grp.p1.n" newValue="3"/>
    <updateValue name="uv2" target="$grp.p1.P.y" newValue="5"/>
    <updateValue name="uv3" target="$grp.p2.t.value" newValue="bye"/>
    <updateValue name="uv4" target="$grp.p2.l.points[2].x" newValue="2"/>
expect:
    showsOf:
        - { name: grp.p1, shows: "Number 1 and point (3,2)." }
        - { name: grp.p2, shows: "Text hello and line 0 = x - y + 1." }
steps:
    - { do: click, name: uv1, expect: { showsOf: [ { name: grp.p1, shows: "Number 3 and point (3,2)." }, { name: grp.p2, shows: "Text hello and line 0 = x - y + 1." } ] } }
    - { do: click, name: uv2, expect: { showsOf: [ { name: grp.p1, shows: "Number 3 and point (3,5)." }, { name: grp.p2, shows: "Text hello and line 0 = x - y + 1." } ] } }
    - { do: click, name: uv3, expect: { showsOf: [ { name: grp.p1, shows: "Number 3 and point (3,5)." }, { name: grp.p2, shows: "Text bye and line 0 = x - y + 1." } ] } }
    - { do: click, name: uv4, expect: { showsOf: [ { name: grp.p1, shows: "Number 3 and point (3,5)." }, { name: grp.p2, shows: "Text bye and line 0 = x - 2." } ] } }
expectedFailures:
    cells:
        ref: "#3592"
        reason: "newValue isn't read as a text: the text is emptied"
        fails:
            - "after step 3 (click): grp.p2 shows"
            - "after step 4 (click): grp.p2 shows"
```

```yaml case
name: a group holding one list stands for the list
doenetML: <group name="g"><list name="l" type="number">1 2</list></group><updateValue name="uv" target="$g" newValue="1 2 3"/>
expect: { shows: "1, 2" }
steps:
    - { do: click, name: uv, expect: { shows: "1, 2, 3" } }
expectedFailures:
    cells:
        ref: "#4096"
        reason: "a target of a group is refused as having no value (cells-no-default-prop): an error box"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-no-default-prop at "<updateValue name=\"uv\"'
            - "after step 1 (click): Error: no click for a <_error>"
```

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

**Cases.**

```yaml case
name: a triggerSet's actions run in order, each seeing the one before
doenetML: <number name="n">3</number><triggerSet name="ts"><updateValue target="$n" newValue="$n+10"/><updateValue target="$n" newValue="$n+100"/></triggerSet>
expect: { shows: "3" }
steps:
    - do: click
      name: ts
      expect: { shows: "113" }
expectedFailures:
    cells:
        ref: "#3014"
        reason: "the second action reads n from before the first: 103"
        fails:
            - "after step 1 (click): shows"
```

```yaml case
name: chained actions run after the action, in document order
doenetML: <number name="n">1</number><updateValue name="a" target="$n" newValue="2$n"/><updateValue triggerWith="$a" target="$n" newValue="$n+1"/><updateValue triggerWith="$a" target="$n" newValue="10$n"/>
expect: { shows: "1" }
steps:
    - do: click
      name: a
      expect: { shows: "30" }
```

```yaml case
name: what is chained to an action runs though the action hid its own case
doenetML: <number name="n">0</number><number name="m">0</number><conditionalContent><case condition="$n=0"><updateValue name="a" target="$n" newValue="1"/></case><else><updateValue name="a" target="$n" newValue="0"/></else></conditionalContent><updateValue triggerWith="$a" target="$m" newValue="$m+1"/>
expect: { shows: 0 0 }
steps:
    - do: click
      name: a
      expect: { shows: 1 1 }
    - do: click
      name: a
      expect: { shows: 0 2 }
expectedFailures:
    js:
        ref: "#2692"
        reason: "the chained action is dropped: m stays 0"
        fails:
            - "after step 1 (click): shows"
            - "after step 2 (click): shows"
    cells:
        ref: "#3163"
        reason: "$a, named in every case, is an unknown reference outside: an error box, and m stays 0"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error doenet-w0104 at "$a"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): unexpected error doenet-w0104 at "$a"'
            - "after step 2 (click): shows"
            - 'after step 2 (click): unexpected error doenet-w0104 at "$a"'
```

```yaml case
name: what is chained to a triggerSet runs after all its actions, what is chained to that runs after it, and a triggerSet chained to two actions runs after each
doenetML: |
    <p name="v"><number name="n">1</number> <number name="m">1</number> <number name="h">1</number> <number name="k">1</number> <number name="j">1</number></p>
    <triggerSet name="ts"><label>Go</label><updateValue target="$n" newValue="$n+1"/><updateValue target="$n" newValue="10$n"/></triggerSet>
    <updateValue name="um" target="$m" newValue="$n" triggerWith="$ts"/>
    <updateValue target="$h" newValue="$m+1" triggerWith="$um"/>
    <triggerSet triggerWith="$ts $in"><label>K</label><updateValue target="$k" newValue="$k+1"/></triggerSet>
    <updateValue name="in" target="$j" newValue="$j+1"><label>In</label></updateValue>
expect:
    shows: "1 1 1 1 1 Go In"
steps:
    - { do: click, name: ts, expect: { showsOf: [{ name: v, shows: "20 20 21 2 1" }] } }
    - { do: click, name: in, expect: { showsOf: [{ name: v, shows: "20 20 21 3 2" }] } }
expectedFailures:
    cells:
        ref: "#3014"
        reason: "the second action of the set reads n from before the first: 10, not 20"
        fails:
            - "after step 1 (click): v shows"
            - "after step 2 (click): v shows"
```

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

**Cases.**

```yaml case
name: an extend of an action is a new button with no triggers
doenetML: <booleanInput name="b"/><number name="n">1</number><updateValue name="uv" triggerWhen="$b" target="$n" newValue="$n+1"/><updateValue name="uv2" extend="$uv"/>
expect: { shows: "[false] 1" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[true] 2" }
    - do: click
      name: uv2
      expect: { shows: "[true] 3" }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "the extend keeps triggerWhen: checking b adds 2"
        fails:
            - "after step 1 (setBoolean): shows"
            - "after step 2 (click): shows"
```

```yaml case
name: what is chained to an action doesn't follow its extend
doenetML: <number name="n">1</number><number name="m">0</number><updateValue name="a" target="$n" newValue="$n+1"/><updateValue name="a2" extend="$a"/><updateValue triggerWith="$a" target="$m" newValue="$m+1"/>
expect: { shows: 1 0 }
steps:
    - do: click
      name: a2
      expect: { shows: 2 0 }
    - do: click
      name: a
      expect: { shows: 3 1 }
```

```yaml case
name: nor its copy
doenetML: <number name="n">1</number><number name="m">0</number><updateValue name="a" target="$n" newValue="$n+1"/><updateValue name="a2" copy="$a"/><updateValue triggerWith="$a" target="$m" newValue="$m+1"/>
expect: { shows: 1 0 }
steps:
    - do: click
      name: a2
      expect: { shows: 2 0 }
```

---

## Tier 3

- **The order of chained actions that change the same target** follows the order in which they
  were registered, which is document order in practice. No principle pins it beyond ACTIONS-2.1.
- **How the JavaScript core schedules what an action changes** (`blockerOrder.test.ts`) is how it
  is built, not something an author can see.
