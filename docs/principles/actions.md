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

A `disabled` action, whether `disabled` is written on it or inherited from a container, doesn't
act, by a click or by any trigger, and nothing chained to it acts. An action in content that isn't
shown (a case not shown, an iteration a shorter repeat withholds) doesn't act either, and a
reference to it is not a click target; it acts again once shown. An action whose target isn't
shown does nothing, with an info at the action.

An action clicked or triggered while it can act (shown, not `disabled`) counts as having acted even
when its target gives it nothing to do, so what is chained to it with `triggerWith` runs
(DIAGNOSTICS-2.5). This covers a target that lacks the named action (ACTIONS-1.5) and a target that
isn't shown (the info above). A `disabled` action, or one in content that isn't shown, doesn't act,
and nothing chained to it acts.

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
| `<booleanInput name="show" prefill="true"/><number name="n">1</number><updateValue name="a" target="$n" newValue="$n+1"/><conditionalContent><case condition="$show"><updateValue triggerWith="$a" target="$n" newValue="$n+10"/></case></conditionalContent>` | click `a`: `12`. Uncheck `show`, click `a`: `13`. Check `show`, click `a`: `24` |
| `<booleanInput name="show" prefill="true"/><conditionalContent><case condition="$show"><number name="n">1</number></case></conditionalContent><updateValue name="uv" target="$n" newValue="$n+1"/>` | click `uv`: `2`. Uncheck `show`, click `uv`: nothing changes, an info at the `<updateValue>` (today `i0060`). Check `show`: `2` |
| `<number name="k">2</number><p><repeatForSequence name="r" length="$k"><number name="n">5</number></repeatForSequence></p><number name="m">0</number><updateValue name="shrink" target="$k" newValue="1"/><updateValue name="uv" target="$r[2].n" newValue="$r[2].n+1"/><updateValue triggerWith="$uv" target="$m" newValue="$m+1"/>` | click `uv`: `5, 6` and `1`. Click `shrink`, click `uv`: `5` and `2`, an info at `uv` |

**Exceptions.** What a withheld component keeps while it isn't shown: SAVING-1.1. The order in
which actions run: ACTIONS-2.1. A copy of an action and its triggers: ACTIONS-2.2.

**Related.** ACTIONS-1.5, ACTIONS-2.1, ACTIONS-2.2, DIAGNOSTICS-2.5, SAVING-1.1, INTERACTION-1.5,
INTERACTION-1.8.

**Status.** Known violations: #3014 (the cells core fires on an edit not entered, and more than once
for an entry); #3632 (the JavaScript core fires when a boolean input is set to
the value it has); #3726 (both cores fire when a choice input is given the choice it has);
#3940 (the JavaScript core doesn't run what is chained to an action
whose target isn't shown); #3942 (the JavaScript core fires an action in a repeat iteration that isn't
shown, and what is chained to it); #3941 (the cells core warns, instead of the
info, at an action whose target isn't shown).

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
name: a target that can never take a change is a warning at load
doenetML: <number name="a">1</number><number name="b">2</number><number name="m">$a+$b</number><updateValue name="uv" target="$m" newValue="10"/><number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect:
    shows: "1 2 3 0"
    diagnostics:
        - { level: warning, marks: <updateValue name="uv" target="$m" newValue="10"/> }
steps:
    - do: click
      name: uv
      expect:
          shows: "1 2 3 0"
          diagnostics:
              - { level: warning, marks: <updateValue name="uv" target="$m" newValue="10"/> }
    - do: click
      name: freeClick
      expect:
          showsOf:
              - { name: free, shows: "1" }
          diagnostics:
              - { level: warning, marks: '<updateValue name="uv" target="$m" newValue="10"/>' }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning: the click silently changes nothing"
        fails:
            - 'after the load: no warning at "<updateValue name=\"uv\" target=\"$m\" newValue=\"10\"/>"'
            - 'after step 1 (click): no warning at "<updateValue name=\"uv\" target=\"$m\" newValue=\"10\"/>"'
            - 'after step 2 (click): no warning at "<updateValue name=\"uv\" target=\"$m\" newValue=\"10\"/>"'
    cells:
        ref: "#3178"
        reason: "no warning, and the click writes a: shows 8 2 10"
        fails:
            - 'after the load: no warning at "<updateValue name=\"uv\" target=\"$m\" newValue=\"10\"/>"'
            - "after step 1 (click): shows"
            - 'after step 1 (click): no warning at "<updateValue name=\"uv\" target=\"$m\" newValue=\"10\"/>"'
            - 'after step 2 (click): no warning at "<updateValue name=\"uv\" target=\"$m\" newValue=\"10\"/>"'
```

```yaml case
name: a fixed target is a warning at load
doenetML: <number name="n" fixed>1</number><updateValue name="uv" target="$n" newValue="5"/><number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect:
    shows: "1 0"
    diagnostics:
        - { level: warning, marks: <updateValue name="uv" target="$n" newValue="5"/> }
steps:
    - do: click
      name: uv
      expect:
          shows: "1 0"
          diagnostics:
              - { level: warning, marks: <updateValue name="uv" target="$n" newValue="5"/> }
    - do: click
      name: freeClick
      expect:
          showsOf:
              - { name: free, shows: "1" }
          diagnostics:
              - { level: warning, marks: '<updateValue name="uv" target="$n" newValue="5"/>' }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning: the click silently changes nothing"
        fails:
            - 'after the load: no warning at "<updateValue name=\"uv\" target=\"$n\" newValue=\"5\"/>"'
            - 'after step 1 (click): no warning at "<updateValue name=\"uv\" target=\"$n\" newValue=\"5\"/>"'
            - 'after step 2 (click): no warning at "<updateValue name=\"uv\" target=\"$n\" newValue=\"5\"/>"'
```

```yaml case
name: a comparison target can never take a change, a comparison of constants included
doenetML: <mathInput name="n" prefill="5"/><boolean name="c">$n > 3</boolean><updateValue name="uc" target="$c" newValue="false"/><boolean name="k">x > 1</boolean><updateValue name="uk" target="$k" newValue="true"/><number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect:
    shows: "[5] true false 0"
    diagnostics:
        - { level: warning, marks: <updateValue name="uc" target="$c" newValue="false"/> }
        - { level: warning, marks: <updateValue name="uk" target="$k" newValue="true"/> }
steps:
    - do: click
      name: uc
      expect:
          shows: "[5] true false 0"
          diagnostics:
              - { level: warning, marks: <updateValue name="uc" target="$c" newValue="false"/> }
              - { level: warning, marks: <updateValue name="uk" target="$k" newValue="true"/> }
    - do: click
      name: uk
      expect:
          shows: "[5] true false 0"
          diagnostics:
              - { level: warning, marks: <updateValue name="uc" target="$c" newValue="false"/> }
              - { level: warning, marks: <updateValue name="uk" target="$k" newValue="true"/> }
    - do: click
      name: freeClick
      expect:
          showsOf:
              - { name: free, shows: "1" }
          diagnostics:
              - { level: warning, marks: '<updateValue name="uc" target="$c" newValue="false"/>' }
              - { level: warning, marks: '<updateValue name="uk" target="$k" newValue="true"/>' }
expectedFailures:
    js:
        ref: "#3178, #3538"
        reason: "no warning; clicking uk sets the comparison of constants to true"
        fails:
            - 'no warning at "<updateValue name=\"uc\" target=\"$c\" newValue=\"false\"/>"'
            - 'no warning at "<updateValue name=\"uk\" target=\"$k\" newValue=\"true\"/>"'
            - "after step 2 (click): shows"
```

### ACTIONS-1.3: `newValue` is read as the target's type

**Rule.** An `<updateValue>` sets its target to `newValue`, read as the target's type. The type is
decided at load, as for any reference (TYPES-1.1): a bare `$b` is `b`'s tag, an input is what it
holds, and a property has its type. Authors don't write `type`.
- A `newValue` of a related type converts as REFERENCES-2.2 allows: a math written into a text
  target writes its text.
- **A `newValue` the target can't hold is refused:** `true` or a blank for a `<number>`, a math
  that doesn't parse for a `<math>`. There is a warning at the `<updateValue>`, at load when the
  DoenetML settles it (a literal `newValue`), otherwise when it is clicked, and nothing changes.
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
| `<integer name="j">5</integer><updateValue name="uv" target="$j" newValue="2.5"/>` | shows `5`, no diagnostic; click `uv`: `3` |
| `<booleanInput name="bi"/><conditionalContent name="cc"><case condition="$bi"><number name="n">1</number></case><else><boolean name="b">false</boolean></else></conditionalContent><updateValue name="uv" target="$cc" newValue="true"/>` | an error at the `<updateValue>` (today `e0097`), an error box after it; click `uv`: nothing changes |
| `<number name="n">1</number><updateValue name="uv" target="$n" newValue="2" type="text"/>` | an error at `type="text"` (today `e0096`), an error box after the tag; click `uv`: `2` |
| the same, with `type="number"` | no diagnostic; click `uv`: `2` |
| `<choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><p>$ci</p><updateValue name="uv" target="$ci" newValue="b"/><updateValue name="uv2" target="$ci" newValue="c"/>` | a warning at `uv2`, whose `c` names no choice; click `uv`: `b` is chosen, and the `<p>` shows `b`. Click `uv2`: nothing changes |

**Exceptions.** A list target: ACTIONS-1.4. Which types are related: REFERENCES-2.2.

**Why.** A value takes only what it can hold, whoever writes it: an `<updateValue>` is refused as a
reader's entry is (INTERACTION-1.1).

**Related.** TYPES-1.1, TYPES-2.3, REFERENCES-1.3, REFERENCES-2.2, ACTIONS-1.4, INTERACTION-1.1,
DIAGNOSTICS-1.2.

**Status.** Known violations: #2706 (a `<choiceInput>` target is ignored, and the targets the load
doesn't read yet: a `<collect>`, a `<sequence>`, a wrapper made by `extend` or `copy`), #2825 (the
errors show no error box), #3190 (a `newValue` the target can't hold isn't refused: a `<number>` shows `NaN`).

**Cases.**

```yaml case
name: newValue is read as a boolean for a boolean target
doenetML: <boolean name="b">false</boolean><updateValue name="uv" target="$b" newValue="true"/>
expect: { shows: "false" }
steps:
    - do: click
      name: uv
      expect: { shows: "true" }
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
name: "true for a number target is refused: a warning, and nothing changes"
doenetML: <number name="n">1</number><updateValue name="uv" target="$n" newValue="true"/><number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect:
    shows: "1 0"
    diagnostics:
        - level: warning
          marks: <updateValue name="uv" target="$n" newValue="true"/>
          code: doenet-w0203
steps:
    - do: click
      name: uv
      expect:
          shows: "1 0"
          diagnostics:
              - level: warning
                marks: <updateValue name="uv" target="$n" newValue="true"/>
                code: doenet-w0203
    - do: click
      name: freeClick
      expect:
          showsOf:
              - { name: free, shows: "1" }
          diagnostics:
              - { level: warning, marks: '<updateValue name="uv" target="$n" newValue="true"/>', code: doenet-w0203 }
expectedFailures:
    js:
        ref: "#3190"
        reason: "the update isn't refused: the number shows NaN"
        fails:
            - "after step 1 (click): shows"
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
doenetML: <number name="n">1</number><updateValue name="uv" target="$n" newValue="2" type="number"/>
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
name: a literal newValue naming no choice of a choice input target is a warning at load, and the click changes nothing
doenetML: <choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput><p>$ci</p><updateValue name="uv2" target="$ci" newValue="c"/>
expect:
    shows: "[] ＿"
    diagnostics:
        - { level: warning, marks: <updateValue name="uv2" target="$ci" newValue="c"/> }
steps:
    - do: choose
      name: ci
      text: a
      expect:
          shows: "[a] a"
          diagnostics:
              - { level: warning, marks: <updateValue name="uv2" target="$ci" newValue="c"/> }
    - do: click
      name: uv2
      expect:
          shows: "[a] a"
          diagnostics:
              - { level: warning, marks: <updateValue name="uv2" target="$ci" newValue="c"/> }
expectedFailures:
    js:
        ref: "#2706"
        reason: "no warning at load"
        fails:
            - 'no warning at "<updateValue name=\"uv2\" target=\"$ci\" newValue=\"c\"/>"'
    cells:
        ref: "#3770"
        reason: "no warning; with nothing chosen $ci is an empty text (#3722)"
        fails:
            - "after the load: shows"
            - 'no warning at "<updateValue name=\"uv2\" target=\"$ci\" newValue=\"c\"/>"'
```

```yaml case
name: "1 for a boolean target is refused: a warning, and nothing changes"
doenetML: <boolean name="b">true</boolean><updateValue name="uv" target="$b" newValue="1"/><boolean name="free">false</boolean><updateValue name="freeClick" target="$free" newValue="not $free"/>
expect:
    shows: "true false"
    diagnostics:
        - level: warning
          marks: <updateValue name="uv" target="$b" newValue="1"/>
          code: doenet-w0203
steps:
    - do: click
      name: uv
      expect:
          shows: "true false"
          diagnostics:
              - level: warning
                marks: <updateValue name="uv" target="$b" newValue="1"/>
                code: doenet-w0203
    - do: click
      name: freeClick
      expect:
          showsOf:
              - { name: free, shows: "true" }
          diagnostics:
              - { level: warning, marks: '<updateValue name="uv" target="$b" newValue="1"/>', code: doenet-w0203 }
expectedFailures:
    js:
        ref: "#3190"
        reason: "the warning marks newValue, and the click sets the boolean to false"
        fails:
            - 'no warning at "<updateValue name=\"uv\" target=\"$b\" newValue=\"1\"/>"'
            - 'unexpected warning doenet-w0203 at "newValue=\"1\""'
            - "after step 1 (click): shows"
    cells:
        ref: "#3190"
        reason: "no warning: the click silently changes nothing"
        fails:
            - 'no warning at "<updateValue name=\"uv\" target=\"$b\" newValue=\"1\"/>"'
```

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
  is: a name after a repeat or another collection names nothing, an error at load that suggests an
  index, with an error box after the action's tag (LISTS-2.3, DIAGNOSTICS-2.7), so `target="$r.n"`
  changes nothing and `target="$r[1].n"` sets the `n` of iteration 1.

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
| `<repeatForSequence name="r" from="1" to="2"><number name="n">1</number></repeatForSequence><updateValue name="uv" target="$r.n" newValue="3"/> | <updateValue name="uv2" target="$r[1].n" newValue="3"/>` | an error at `$r.n`, a box after `uv`; click `uv`: still `1, 1`; click `uv2`: `3, 1` |
| `<list name="l" maxNumber="3">1 2 3</list><updateValue name="uv" target="$l" newValue="$l 4"/>` | click `uv`: still `1, 2, 3`, an info at the `<updateValue>` |
| `<sort name="s">3 1 2</sort><updateValue name="uv" target="$s" newValue="5 6 7"/>` | a warning at the `<updateValue>`; click `uv`: still `1, 2, 3` |

**Exceptions.** An input bound to a list writes the same way, snapping back where an action warns:
INTERACTION-1.7. A point's or vector's dimension: INTERACTION-1.6. A list's own actions:
ACTIONS-1.5.

**Related.** ACTIONS-1.2, ACTIONS-1.3, ACTIONS-1.5, LISTS-1.2, LISTS-1.6, LISTS-2.3, LISTS-2.5,
SAVING-2.1.

**Status.** Known violations: #3178 (a `<sort>` target warns only when clicked), #2674 (a name after a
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
name: "entries from elsewhere: the same count writes each through, another count is a warning"
doenetML: <number name="a">1</number><number name="b">2</number><list name="l">$a $b</list><updateValue name="uv" target="$l" newValue="5 6"/><updateValue name="uv3" target="$l" newValue="5 6 7"/>
expect: { shows: "1 2 1, 2" }
steps:
    - do: click
      name: uv
      expect: { shows: "5 6 5, 6" }
    - do: click
      name: uv3
      expect:
          shows: 5 6 5, 6
          diagnostics:
              - level: warning
                marks: <updateValue name="uv3" target="$l" newValue="5 6 7"/>
                quotes: [$l]
                code: doenet-w0223
expectedFailures:
    cells:
        ref: "#3163"
        reason: "the warning doesn't quote the target, $l"
        fails:
            - 'after step 2 (click): no warning at "<updateValue name=\"uv3\"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv3\"'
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
expectedFailures:
    cells:
        ref: "#3163"
        reason: "an empty list written in a list is drawn as an entry: the separator before it shows, `1, `"
        fails:
            - "after the load: shows"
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
        ref: "#3163"
        reason: "the refusal is a warning (w0223), not an info: the core doesn't tell a refusal a value decides from one the DoenetML does"
        fails:
            - 'after step 1 (click): no info at "<updateValue name=\"uv\" target=\"$l\" newValue=\"$l 4\"/>"'
            - 'after step 1 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\" target=\"$l\" newValue=\"$l 4\"/>"'
            - 'after step 2 (click): no info at "<updateValue name=\"uv\" target=\"$l\" newValue=\"$l 4\"/>"'
            - 'after step 2 (click): unexpected warning doenet-w0223 at "<updateValue name=\"uv\" target=\"$l\" newValue=\"$l 4\"/>"'
```

```yaml case
name: "a sort takes no write: a warning at load"
doenetML: <sort name="s">3 1 2</sort><updateValue name="uv" target="$s" newValue="5 6 7"/><number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect:
    shows: "1, 2, 3 0"
    diagnostics:
        - level: warning
          marks: <updateValue name="uv" target="$s" newValue="5 6 7"/>
          code: doenet-w0223
steps:
    - do: click
      name: uv
      expect:
          shows: "1, 2, 3 0"
          diagnostics:
              - level: warning
                marks: <updateValue name="uv" target="$s" newValue="5 6 7"/>
                code: doenet-w0223
    - do: click
      name: freeClick
      expect:
          showsOf:
              - { name: free, shows: "1" }
          diagnostics:
              - { level: warning, marks: '<updateValue name="uv" target="$s" newValue="5 6 7"/>', code: doenet-w0223 }
expectedFailures:
    js:
        ref: "#3178"
        reason: "the warning comes only on the click"
        fails:
            - 'after the load: no warning at "<updateValue name=\"uv\" target=\"$s\"'
```

### ACTIONS-1.5: a `<callAction>` runs its target's action, with one `value` read as that action declares

**Rule.** A `<callAction target="$x" actionName="…">` runs the named action of `x`, as clicking
or using `x` would. An action that takes a value is given it with one attribute, `value`, read as
the type the action declares, decided at load from the target's tag and `actionName` (as
ACTIONS-1.3 reads `newValue`): `<callAction target="$g" actionName="deleteChildren" value="2"/>`.
A `value` given to an action that takes none, or missing where one is needed, is an error at load;
a value of an unrelated type is REFERENCES-2.2's error.

An `actionName` naming an action the target's tag doesn't have is, where the DoenetML decides the
target's tag, an error at load, at `actionName`, as an attribute the tag doesn't have is
(DIAGNOSTICS-2.8). That action does nothing when triggered; the rest of a `<triggerSet>` still runs
(DIAGNOSTICS-2.5), and, since it counts as having acted (ACTIONS-1.1), so does an action
`triggerWith` it. Where a
value that can change picks the target, it is an info instead (DIAGNOSTICS-2.2), given when the
target picked lacks the action.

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
| `<number name="n">1</number><callAction name="ca" target="$n" actionName="spin"/>` | an error at `actionName="spin"`, at load; clicking `ca` does nothing |
| `<selectRandomNumbers name="s"/><callAction name="ca" target="$s" actionName="resample"/>` | an error at `actionName="resample"`, at load: a selection is made once, so it has no `resample` (`sampleRandomNumbers.select-no-resample`); clicking `ca` keeps its value |

**Exceptions.** What a list write can and can't change: ACTIONS-1.4. An entry read in the same
`<triggerSet>` after a removal: ACTIONS-2.1. `addChildren` and `deleteChildren` on a `fixed`
container, and the checks on the children added: INTERACTION-1.5.

**Why.** A list's actions say what the author means directly, and avoid the spacing of
`newValue="$l$x"`, which reads as one entry.

**Related.** ACTIONS-1.3, ACTIONS-1.4, ACTIONS-2.1, REFERENCES-2.2, INTERACTION-1.5,
DIAGNOSTICS-2.5, DIAGNOSTICS-2.8.

**Status.** Known violations: #2690 (no `value`, and no list actions: `deleteChildren` takes
`number` or `numbers`, which the converter, #2457, will rewrite); #3934 (an
action the target's tag doesn't have is a warning, given at the click by the JavaScript core and at
load by the cells core).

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
name: an action the target's tag doesn't have is an error at actionName, does nothing, and the rest of the trigger still runs
doenetML: |
    <p name="pn"><number name="n">1</number></p>
    <p name="pm"><number name="m">1</number></p>
    <triggerSet name="ts">
      <callAction name="ca" target="$n" actionName="spin"/>
      <updateValue name="uv" target="$m" newValue="$m+1"/>
    </triggerSet>
expect:
    showsOf:
        - { name: pn, shows: "1" }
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
          diagnostics:
              - { level: error, marks: actionName="spin" }
expectedFailures:
    js:
        ref: "#3934"
        reason: "a warning at the callAction, given at the click, not an error at actionName at load"
        fails:
            - 'after the load: no error at "actionName=\"spin\""'
            - 'after step 1 (click): no error at "actionName=\"spin\""'
            - 'after step 1 (click): unexpected warning doenet-w0102 at "<callAction name=\"ca\"'
    cells:
        ref: "#3934"
        reason: "a warning at the callAction, not an error at actionName"
        fails:
            - 'after the load: no error at "actionName=\"spin\""'
            - 'after the load: unexpected warning doenet-w0102 at "<callAction name=\"ca\"'
            - 'after step 1 (click): no error at "actionName=\"spin\""'
            - 'after step 1 (click): unexpected warning doenet-w0102 at "<callAction name=\"ca\"'
```

```yaml case
principle: DIAGNOSTICS-2.5
name: resample on a selectRandomNumbers is an error at actionName; clicking keeps its values, and the actions beside it still run
doenetML: |
    <p name="ps"><selectRandomNumbers name="s" from="1" to="10" numToSelect="3"/></p>
    <callAction name="again" target="$s" actionName="resample"><label>Resample</label></callAction>
    <p name="pn"><number name="n">1</number></p>
    <updateValue name="bump" target="$n" newValue="$n+1"><label>Bump</label></updateValue>
    <p name="pi"><number name="inSet">1</number> <number name="chained">1</number></p>
    <triggerSet name="ts"><label>Go</label>
      <callAction name="again2" target="$s" actionName="resample"/>
      <updateValue name="alongside" target="$inSet" newValue="5"/>
    </triggerSet>
    <updateValue name="after" target="$chained" newValue="7" triggerWith="$again2"/>
expect:
    showsOf:
        - { name: ps, shows: "«a»" }
        - { name: pn, shows: "1" }
        - { name: pi, shows: "1 1" }
    diagnostics:
        - { level: error, marks: actionName="resample" }
        - { level: error, marks: actionName="resample" }
steps:
    - do: click
      name: again
      expect:
          showsOf:
              - { name: ps, shows: "«a»" }
              - { name: pn, shows: "1" }
          diagnostics:
              - { level: error, marks: actionName="resample" }
              - { level: error, marks: actionName="resample" }
    - do: click
      name: bump
      expect:
          showsOf:
              - { name: ps, shows: "«a»" }
              - { name: pn, shows: "2" }
          diagnostics:
              - { level: error, marks: actionName="resample" }
              - { level: error, marks: actionName="resample" }
    - do: click
      name: ts
      expect:
          showsOf:
              - { name: ps, shows: "«a»" }
              - { name: pi, shows: "5 7" }
          diagnostics:
              - { level: error, marks: actionName="resample" }
              - { level: error, marks: actionName="resample" }
expectedFailures:
    js:
        ref: "#3934"
        reason: "a warning at the callAction, given at the click, not an error at actionName at load"
        fails:
            - 'after the load: no error at "actionName=\"resample\""'
            - 'after step 1 (click): no error at "actionName=\"resample\""'
            - 'after step 1 (click): unexpected warning doenet-w0102 at "<callAction name=\"again\"'
            - 'after step 2 (click): no error at "actionName=\"resample\""'
            - 'after step 2 (click): unexpected warning doenet-w0102 at "<callAction name=\"again\"'
            - 'after step 3 (click): no error at "actionName=\"resample\""'
            - 'after step 3 (click): unexpected warning doenet-w0102 at "<callAction name=\"again\"'
            - 'after step 3 (click): unexpected warning doenet-w0102 at "<callAction name=\"again2\"'
    cells:
        ref: "#3934, #3011"
        reason: "no resample action at all: a warning at each callAction, not an error at actionName"
        fails:
            - 'after the load: no error at "actionName=\"resample\""'
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction name=\"again\"'
            - 'after the load: unexpected warning cells-action-unsupported at "<callAction name=\"again2\"'
            - 'after step 1 (click): no error at "actionName=\"resample\""'
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\"again\"'
            - 'after step 1 (click): unexpected warning cells-action-unsupported at "<callAction name=\"again2\"'
            - 'after step 2 (click): no error at "actionName=\"resample\""'
            - 'after step 2 (click): unexpected warning cells-action-unsupported at "<callAction name=\"again\"'
            - 'after step 2 (click): unexpected warning cells-action-unsupported at "<callAction name=\"again2\"'
            - 'after step 3 (click): no error at "actionName=\"resample\""'
            - 'after step 3 (click): unexpected warning cells-action-unsupported at "<callAction name=\"again\"'
            - 'after step 3 (click): unexpected warning cells-action-unsupported at "<callAction name=\"again2\"'
```

```yaml case
principle: DIAGNOSTICS-2.2
name: an action a target picked by a value that can change lacks is an info while that target is picked
doenetML: |
    <booleanInput name="b"/>
    <p name="pt"><conditionalContent>
      <case condition="$b"><sampleRandomNumbers name="t" numSamples="5"/></case>
      <else><selectRandomNumbers name="t" numToSelect="5"/></else>
    </conditionalContent></p>
    <callAction name="ca" target="$t" actionName="resample"/>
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

**Cases.**

```yaml case
name: a target that is a group of several is a warning at load, and changes nothing
doenetML: <group name="g"><number name="a">1</number><number name="b">2</number></group><updateValue name="uv" target="$g" newValue="7"/><number name="free">0</number><updateValue name="freeClick" target="$free" newValue="$free+1"/>
expect:
    shows: "1 2 0"
    diagnostics:
        - level: warning
          marks: <updateValue name="uv" target="$g" newValue="7"/>
          code: doenet-w0195
steps:
    - do: click
      name: uv
      expect:
          shows: "1 2 0"
          diagnostics:
              - level: warning
                marks: <updateValue name="uv" target="$g" newValue="7"/>
                code: doenet-w0195
    - do: click
      name: freeClick
      expect:
          showsOf:
              - { name: free, shows: "1" }
          diagnostics:
              - { level: warning, marks: '<updateValue name="uv" target="$g" newValue="7"/>', code: doenet-w0195 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "a target of a group is refused as having no value (cells-no-default-prop): an error box, no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<updateValue name=\"uv\" target=\"$g\"'
            - 'after the load: unexpected error cells-no-default-prop at "<updateValue name=\"uv\" target=\"$g\"'
            - "after step 1 (click): Error: no click for a <_error>"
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
        ref: "#3163"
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
