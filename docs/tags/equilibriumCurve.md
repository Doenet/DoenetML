# `<equilibriumCurve>`

What an `<equilibriumCurve>` does: a curve of equilibria of a dynamical system, drawn solid when it is
stable and dashed when it isn't, which a click may switch. This is a tag spec
([README](README.md)): each statement has an id from what it says, `equilibriumCurve.stable`, and under it
the cases that check it, run on the JavaScript core and the cells core. In everything else it is a
[`<curve>`](curve.md): how it is written and dragged is stated there, and what every graphical
object shares by the principles.

A result reads as the principle cases do: `renders` is what it is drawn as in a graph, a curve with
the `lineStyle` of its `style`. A `click` step on it is a reader's click.

### equilibriumCurve.stable: it is drawn solid when it is stable and dashed when it isn't

**Statement.** `stable` says whether the equilibria are stable, `true` unless written: a stable
curve is drawn in its style's line, solid unless the style says otherwise, and an unstable one dashed
whatever its style. `stable` is a property too. It may be a comparison or a reference to a boolean,
a `<booleanInput>` among them, and the curve follows it.

```yaml case
name: stable by default, and not stable as written
doenetML: |
    <graph>
      <equilibriumCurve name="A" through="(1,2) (3,4)"/>
      <equilibriumCurve name="B" stable="false" through="(-1,2) (-3,4)"/>
    </graph>
    <p name="p">$A.stable $B.stable</p>
expect:
    shows: "[graph: curve, curve] true false"
    renders:
        A: { kind: curve, style: { lineStyle: solid } }
        B: { kind: curve, style: { lineStyle: dashed } }
```

```yaml case
name: in a style whose lines are dotted, a stable one is dotted and an unstable one dashed
doenetML: |
    <setup><styleDefinition styleNumber="1" lineStyle="dotted"/></setup>
    <graph>
      <equilibriumCurve name="A" through="(1,2) (3,4)"/>
      <equilibriumCurve name="B" stable="false" through="(-1,2) (-3,4)"/>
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
      <equilibriumCurve name="A" stable="$b" through="(1,2) (3,4)"/>
      <equilibriumCurve name="B" stable="$n > 2" through="(-1,2) (-3,4)"/>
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

### equilibriumCurve.switchable: with `switchable` a click switches whether it is stable

**Statement.** With `switchable`, off unless written, a reader's click on the curve switches
`stable`, back and forth, as an equilibrium point's does (equilibriumPoint.switchable): the change
goes to the boolean input `stable` is written from, is kept by a reload, and is shared with an
extend. A click on one that isn't `switchable`, or that is `fixed`, or whose `stable` is a
comparison of numbers, leaves it as it was.

```yaml case
principle: [REFERENCES-1.4, ATTRIBUTES-2.2, SAVING-2.1]
name: four curves and an extend of their graph, switched by inputs and by clicks on either
doenetML: |
    <graph name="g">
      <equilibriumCurve name="A" switchable through="(1,2) (3,4) (2,6)"/>
      <equilibriumCurve name="B" stable="false" through="(3,2) (5,4) (4,6)"/>
      <equilibriumCurve name="C" stable="$b1" styleNumber="2" through="(-3,2) (-5,4) (-4,6)"/>
      <equilibriumCurve name="D" stable="$b2" styleNumber="2" switchable through="(-1,2) (-3,4) (-2,6)"/>
    </graph>
    <booleanInput name="b1"/><booleanInput name="b2"/>
    <graph extend="$g" name="g2"/>
    <p name="p">$g.A.stable $g.B.stable $g.C.stable $g.D.stable</p>
    <p name="q">$g2.A.stable $g2.B.stable $g2.C.stable $g2.D.stable</p>
expect:
    showsOf: [{ name: p, shows: true false false false }, { name: q, shows: true false false false }]
    renders:
        g.A: { passesThrough: [[1, 2], [3, 4], [2, 6]] }
        g.B: { passesThrough: [[3, 2], [5, 4], [4, 6]] }
        g2.C: { passesThrough: [[-3, 2], [-5, 4], [-4, 6]] }
        g2.D: { passesThrough: [[-1, 2], [-3, 4], [-2, 6]] }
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
      <equilibriumCurve name="A" switchable fixed through="(1,2) (3,4)"/>
      <equilibriumCurve name="B" switchable stable="$n > 2" through="(-1,2) (-3,4)"/>
      <equilibriumCurve name="free" switchable stable="false" through="(1,-2) (3,-4)"/>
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
    <graph><equilibriumCurve name="A" switchable="$b" through="(1,2) (3,4)"/></graph>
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

### equilibriumCurve.curve: in everything else it is a curve

**Statement.** An `<equilibriumCurve>` takes what a `<curve>` does (`through`, a function, two
functions, `flipFunction`, a label) and has its properties. In words its style is described as a
curve's, `thick blue curve`, whether it is stable or not. It has no `lineStyle` of its own, since
`stable` decides it: written, it is an attribute the tag doesn't have (DIAGNOSTICS-2.8). It is
dragged by the points it goes through, as a curve is; no case checks a drag of one yet.

```yaml case
name: through points, the graph of a function, of a flipped one, and of two functions
doenetML: |
    <graph>
      <equilibriumCurve name="A" through="(1,2) (3,4) (2,6)"><label>a</label></equilibriumCurve>
      <equilibriumCurve name="B" stable="false"><function>x^2</function></equilibriumCurve>
      <equilibriumCurve name="C" stable="false" flipFunction><function>x^2</function></equilibriumCurve>
      <equilibriumCurve name="D" parMin="0" parMax="2"><function>x</function><function>3x</function></equilibriumCurve>
    </graph>
expect:
    renders:
        A: { passesThrough: [[1, 2], [3, 4], [2, 6]], label: a, style: { lineStyle: solid } }
        B: { passesThrough: [[2, 4], [-3, 9]], style: { lineStyle: dashed } }
        C: { passesThrough: [[4, 2], [9, -3]], style: { lineStyle: dashed } }
        D: { passesThrough: [[1, 3], [2, 6]], style: { lineStyle: solid } }
    references:
        - { ref: "$A.throughPoints[2]", value: "(3,4)" }
```

```yaml case
principle: INHERITANCE-1.14
name: its style in words is a curve's, stable or not
doenetML: |
    <graph>
      <equilibriumCurve name="A" through="(1,2) (3,4)"/>
      <equilibriumCurve name="B" stable="false" styleNumber="2" through="(1,2) (3,4)"/>
    </graph>
    <p name="p">$A.styleDescriptionWithNoun | $B.styleDescriptionWithNoun</p>
expect:
    showsOf: [{ name: p, shows: "thick blue curve | red curve" }]
```

```yaml case
principle: DIAGNOSTICS-2.1
name: one in a paragraph draws nothing, with a warning
doenetML: |
    <p><equilibriumCurve>x^2</equilibriumCurve></p>
expect:
    shows: ""
    diagnostics: [{ level: warning, marks: '<equilibriumCurve>x^2</equilibriumCurve>' }]
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the paragraph"
        fails:
            - 'after the load: no warning at "<equilibriumCurve>x^2</equilibriumCurve>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p><equilibriumCurve>x^2</equilibriumCurve></p>"'
    cells:
        ref: "#4061"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<equilibriumCurve>x^2</equilibriumCurve>"'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: lineStyle isn't an attribute of it
doenetML: <graph><equilibriumCurve name="A" lineStyle="dotted" through="(0,0) (1,1)"/></graph>
expect:
    shows: "[graph: curve] ⟦⟧"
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
