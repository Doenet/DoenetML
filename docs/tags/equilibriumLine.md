# `<equilibriumLine>`

What an `<equilibriumLine>` does: a line of equilibria of a dynamical system, drawn solid when it is
stable and dashed when it isn't, which a click may switch. This is a tag spec
([README](README.md)): each statement has an id from what it says, `equilibriumLine.stable`, and under it
the cases that check it, run on the JavaScript core and the cells core. In everything else it is a
[`<line>`](line.md): how it is written and dragged is stated there, and what every graphical
object shares by the principles.

A result reads as the principle cases do: `renders` is what it is drawn as in a graph, a line with
the `lineStyle` of its `style`. A `click` step on it is a reader's click.

### equilibriumLine.stable: it is drawn solid when it is stable and dashed when it isn't

**Statement.** `stable` says whether the equilibria are stable, `true` unless written: a stable
line is drawn in its style's line, solid unless the style says otherwise, and an unstable one dashed
whatever its style. `stable` is a property too. It may be a comparison or a reference to a boolean,
a `<booleanInput>` among them, and the line follows it.

```yaml case
name: stable by default, and not stable as written
doenetML: |
    <graph>
      <equilibriumLine name="A" through="(0,0) (1,1)"/>
      <equilibriumLine name="B" stable="false" through="(0,3) (1,5)"/>
    </graph>
    <p name="p">$A.stable $B.stable</p>
expect:
    shows: "[graph: line, line] true false"
    renders:
        A: { kind: line, style: { lineStyle: solid } }
        B: { kind: line, style: { lineStyle: dashed } }
```

```yaml case
name: in a style whose lines are dotted, a stable one is dotted and an unstable one dashed
doenetML: |
    <setup><styleDefinition styleNumber="1" lineStyle="dotted"/></setup>
    <graph>
      <equilibriumLine name="A" through="(0,0) (1,1)"/>
      <equilibriumLine name="B" stable="false" through="(0,3) (1,5)"/>
    </graph>
expect:
    renders:
        A: { style: { lineStyle: dotted } }
        B: { style: { lineStyle: dashed } }
```

```yaml case
principle: ATTRIBUTES-1.2
name: stable from a boolean input, and from a comparison, follows it
doenetML: |
    <booleanInput name="b"/><mathInput name="n" prefill="1"/>
    <graph>
      <equilibriumLine name="A" stable="$b" through="(0,0) (1,1)"/>
      <equilibriumLine name="B" stable="$n > 2" through="(0,3) (1,5)"/>
    </graph>
expect:
    renders:
        A: { style: { lineStyle: dashed } }
        B: { style: { lineStyle: dashed } }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          renders: { A: { style: { lineStyle: solid } }, B: { style: { lineStyle: dashed } } }
    - do: typeMath
      name: n
      value: "3"
      expect:
          renders: { A: { style: { lineStyle: solid } }, B: { style: { lineStyle: solid } } }
```

### equilibriumLine.switchable: with `switchable` a click switches whether it is stable

**Statement.** With `switchable`, off unless written, a reader's click on the line switches
`stable`, back and forth, as an equilibrium point's does (equilibriumPoint.switchable): the change
goes to the boolean input `stable` is written from, is kept by a reload, and is shared with an
extend. A click on one that isn't `switchable`, or that is `fixed`, or whose `stable` is a
comparison of numbers, leaves it as it was.

```yaml case
principle: [REFERENCES-1.4, ATTRIBUTES-2.2, SAVING-2.1]
name: four lines and an extend of their graph, switched by inputs and by clicks on either
doenetML: |
    <graph name="g">
      <equilibriumLine name="A" switchable>y=4</equilibriumLine>
      <equilibriumLine name="B" stable="false">y=7</equilibriumLine>
      <equilibriumLine name="C" stable="$b1" styleNumber="2">y=-9</equilibriumLine>
      <equilibriumLine name="D" stable="$b2" styleNumber="2" switchable>y=-3</equilibriumLine>
    </graph>
    <booleanInput name="b1"/><booleanInput name="b2"/>
    <graph extend="$g" name="g2"/>
    <p name="p">$g.A.stable $g.B.stable $g.C.stable $g.D.stable</p>
    <p name="q">$g2.A.stable $g2.B.stable $g2.C.stable $g2.D.stable</p>
expect:
    showsOf: [{ name: p, shows: true false false false }, { name: q, shows: true false false false }]
    references:
        - { ref: $g.A.equation, value: "y=4" }
        - { ref: $g2.B.equation, value: "y=7" }
        - { ref: $g2.C.equation, value: "y=-9" }
        - { ref: $g2.D.equation, value: "y=-3" }
steps:
    - do: setBoolean
      name: b1
      value: true
      expect:
          showsOf: [{ name: p, shows: true false true false }, { name: q, shows: true false true false }]
    - do: setBoolean
      name: b2
      value: true
      expect:
          showsOf: [{ name: p, shows: true false true true }, { name: q, shows: true false true true }]
    - do: click
      name: g.A
      expect:
          showsOf: [{ name: p, shows: false false true true }, { name: q, shows: false false true true }]
          renders: { g.A: { style: { lineStyle: dashed } }, g2.A: { style: { lineStyle: dashed } } }
    - do: click
      name: g2.A
      expect:
          showsOf: [{ name: p, shows: true false true true }, { name: q, shows: true false true true }]
          renders: { g.A: { style: { lineStyle: solid } }, g2.A: { style: { lineStyle: solid } } }
    - do: click
      name: g.B
      expect:
          showsOf: [{ name: p, shows: true false true true }, { name: q, shows: true false true true }]
    - do: click
      name: g2.C
      expect:
          showsOf: [{ name: p, shows: true false true true }, { name: q, shows: true false true true }]
    - do: click
      name: g2.D
      expect:
          showsOf: [{ name: p, shows: true false true false }, { name: q, shows: true false true false }]
          references: [{ ref: $b2.value, value: false }]
    - do: reload
      expect:
          showsOf: [{ name: p, shows: true false true false }, { name: q, shows: true false true false }]
```

```yaml case
principle: [INHERITANCE-1.1, INTERACTION-2.2]
name: a click on a fixed one, or on one whose stable is a comparison, changes nothing
doenetML: |
    <mathInput name="n" prefill="3"/>
    <graph>
      <equilibriumLine name="A" switchable fixed through="(0,0) (1,1)"/>
      <equilibriumLine name="B" switchable stable="$n > 2" through="(0,3) (1,5)"/>
      <equilibriumLine name="free" switchable stable="false" through="(0,-3) (1,-5)"/>
    </graph>
    <p name="p">$A.stable $B.stable $free.stable</p>
expect:
    showsOf: [{ name: p, shows: true true false }]
steps:
    - { do: click, name: A, expect: { showsOf: [{ name: p, shows: true true false }] } }
    - { do: click, name: B, expect: { showsOf: [{ name: p, shows: true true false }] } }
    - { do: click, name: free, expect: { showsOf: [{ name: p, shows: true true true }] } }
```

```yaml case
principle: ATTRIBUTES-1.2
name: switchable from a boolean input follows it, and is a property
doenetML: |
    <booleanInput name="b"/>
    <graph><equilibriumLine name="A" switchable="$b" through="(0,0) (1,1)"/></graph>
    <p name="p">$A.switchable $A.stable</p>
expect:
    showsOf: [{ name: p, shows: false true }]
steps:
    - { do: click, name: A, expect: { showsOf: [{ name: p, shows: false true }] } }
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: true true }] } }
    - { do: click, name: A, expect: { showsOf: [{ name: p, shows: true false }] } }
expectedFailures:
    cells:
        ref: "#5536"
        reason: "a switchable from a value is not followed"
        fails:
            - "after step 3 (click): p shows"
```

### equilibriumLine.line: in everything else it is a line

**Statement.** An `<equilibriumLine>` takes what a `<line>` does (`through`, an equation, a `slope`, a
label), has its properties, is dragged as one, and is its equation where a value is read. In words
its style is described as a line's, `thick blue line`, whether it is stable or not. It has no
`lineStyle` of its own, since `stable` decides it: written, it is an attribute the tag doesn't have
(DIAGNOSTICS-2.8).

```yaml case
principle: [REFERENCES-1.4, SAVING-2.1]
name: by an equation, by its slope and through two points, dragged by its extend and kept by a reload
doenetML: |
    <graph name="g">
      <equilibriumLine name="A" stable="false">y=2x+1</equilibriumLine>
      <equilibriumLine name="B" slope="3" through="(1,1)"/>
      <equilibriumLine name="C" through="(0,1) (2,3)"><label>c</label></equilibriumLine>
    </graph>
    <graph extend="$g" name="g2"/>
    <p name="p">$g.A | $g.A.slope | $g.B.slope | $g.C.slope</p>
expect:
    showsOf: [{ name: p, shows: "y=2x+1 | 2 | 3 | 1" }]
    renders:
        g.C: { points: [[0, 1], [2, 3]], label: c, movable: true }
steps:
    - do: drag
      name: g2.C
      to: [[1, 3], [3, 5]]
      expect:
          renders: { g.C: { points: [[1, 3], [3, 5]], style: { lineStyle: solid } } }
    - do: reload
      expect:
          renders: { g2.C: { points: [[1, 3], [3, 5]] } }
```

```yaml case
principle: INHERITANCE-1.14
name: its style in words is a line's, stable or not
doenetML: |
    <graph>
      <equilibriumLine name="A">y=1</equilibriumLine>
      <equilibriumLine name="B" stable="false" styleNumber="2">y=2</equilibriumLine>
    </graph>
    <p name="p">$A.styleDescriptionWithNoun | $B.styleDescriptionWithNoun</p>
expect:
    showsOf: [{ name: p, shows: "thick blue line | red line" }]
```

```yaml case
principle: REFERENCES-2.2
name: a math made from one is its equation
doenetML: |
    <graph><equilibriumLine name="e">y=x</equilibriumLine></graph>
    <p name="p"><math>$e</math> <math extend="$e"/></p>
expect:
    showsOf: [{ name: p, shows: "y=x y=x" }]
expectedFailures:
    cells:
        ref: "#5565"
        reason: "a blank with a warning, and an error at the extend"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected warning doenet-w0203 at "$e"'
            - 'after the load: unexpected error doenet-e0065 at "<math extend=\"$e\"/>"'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: lineStyle isn't an attribute of it
doenetML: <graph><equilibriumLine name="A" lineStyle="dotted" through="(0,0) (1,1)"/></graph>
expect:
    shows: "[graph: line] ⟦⟧"
    renders:
        A: { style: { lineStyle: solid } }
    diagnostics:
        - { level: error, marks: 'lineStyle="dotted"' }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
    cells:
        ref: "#5536"
        reason: "the lineStyle it refuses is drawn"
        fails:
            - "after the load: renders A: style.lineStyle"
```

```yaml case
principle: ACTIONS-1.1
name: a click on it sets off a button that waits on it
doenetML: |
    <graph><equilibriumLine name="A" switchable through="(0,0) (1,1)"/></graph>
    <number name="n">0</number>
    <updateValue name="u" type="number" target="$n" newValue="$n+1" triggerWhenObjectsClicked="$A"/>
expect:
    showsOf: [{ name: n, shows: "0" }]
steps:
    - do: click
      name: A
      expect:
          showsOf: [{ name: n, shows: "1" }]
          references: [{ ref: $A.stable, value: false }]
expectedFailures:
    cells:
        ref: "#5536"
        reason: "a click on it sets nothing off"
        fails:
            - "after step 1 (click): n shows"
```
