# `<equilibriumPoint>`

What an `<equilibriumPoint>` does: a point that marks an equilibrium of a dynamical system, drawn
filled when it is stable and open when it isn't, which a click may switch. This is a tag spec
([README](README.md)): each statement has an id from what it says, `equilibriumPoint.stable`, and
under it the cases that check it, run on the JavaScript core and the cells core. In everything else
it is a [`<point>`](point.md): how it is written, constrained and dragged is stated there, and what
every graphical object shares by the principles.

A result reads as the principle cases do: `renders` is what it is drawn as in a graph, a point with
its `coords` and, in its `style`, whether it is `filled`. A `click` step on it is a reader's click.

### equilibriumPoint.stable: it is drawn filled when it is stable and open when it isn't

**Statement.** `stable` says whether the equilibrium is stable, `true` unless written: a stable one
is drawn as a filled point, an unstable one as an open point, and a style's `markerFilled` changes
neither. `stable` is a property too. It may be a comparison or a reference to a boolean, a
`<booleanInput>` among them, and the point follows it.

```yaml case
name: stable by default, and not stable as written
doenetML: |
    <graph>
      <equilibriumPoint name="A">(4,0)</equilibriumPoint>
      <equilibriumPoint name="B" stable="false">(7,0)</equilibriumPoint>
    </graph>
    <p name="p">$A.stable $B.stable</p>
expect:
    shows: "[graph: point, point] true false"
    renders:
        A: { kind: point, coords: [4, 0], movable: true, style: { filled: true } }
        B: { kind: point, coords: [7, 0], movable: true, style: { filled: false } }
```

```yaml case
name: a style that leaves its markers open, or fills them, changes neither
doenetML: |
    <setup><styleDefinition styleNumber="1" markerFilled="false"/><styleDefinition styleNumber="2" markerFilled="true"/></setup>
    <graph>
      <point name="P">(0,0)</point>
      <equilibriumPoint name="A">(4,0)</equilibriumPoint>
      <equilibriumPoint name="B" styleNumber="2" stable="false">(7,0)</equilibriumPoint>
    </graph>
expect:
    renders:
        P: { style: { filled: false } }
        A: { style: { filled: true } }
        B: { style: { filled: false } }
```

```yaml case
principle: ATTRIBUTES-1.2
name: stable from a boolean input, and from a comparison, follows it
doenetML: |
    <booleanInput name="b"/><mathInput name="n" prefill="1"/>
    <graph>
      <equilibriumPoint name="A" stable="$b">(4,0)</equilibriumPoint>
      <equilibriumPoint name="B" stable="$n > 2">(7,0)</equilibriumPoint>
    </graph>
expect:
    renders:
        A: { style: { filled: false } }
        B: { style: { filled: false } }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          renders: { A: { style: { filled: true } }, B: { style: { filled: false } } }
    - do: typeMath
      name: n
      value: "3"
      expect:
          renders: { A: { style: { filled: true } }, B: { style: { filled: true } } }
```

### equilibriumPoint.switchable: with `switchable` a click switches whether it is stable

**Statement.** With `switchable`, off unless written, a reader's click on the point switches
`stable`, back and forth, and the change goes to what `stable` reads: a boolean input it is written
from (ATTRIBUTES-2.2). It is kept by a reload, and an extend of the point, or of its graph, switches
with it, whichever is clicked (REFERENCES-1.4). A click on a point that isn't `switchable`, or that
is `fixed` (INHERITANCE-1.1), or whose `stable` is a comparison of numbers, which doesn't run
backward (INTERACTION-2.2), leaves it as it was. `switchable` may be a reference to a boolean, and
follows it.

```yaml case
principle: [REFERENCES-1.4, ATTRIBUTES-2.2, SAVING-2.1]
name: four points and an extend of their graph, switched by inputs and by clicks on either
doenetML: |
    <graph name="g">
      <equilibriumPoint name="A" switchable>(4,0)</equilibriumPoint>
      <equilibriumPoint name="B" stable="false">(7,0)</equilibriumPoint>
      <equilibriumPoint name="C" stable="$b1" styleNumber="2">(-9,0)</equilibriumPoint>
      <equilibriumPoint name="D" stable="$b2" styleNumber="2" switchable>(-3,0)</equilibriumPoint>
    </graph>
    <booleanInput name="b1"/><booleanInput name="b2"/>
    <graph extend="$g" name="g2"/>
    <p name="p">$g.A.stable $g.B.stable $g.C.stable $g.D.stable</p>
    <p name="q">$g2.A.stable $g2.B.stable $g2.C.stable $g2.D.stable</p>
expect:
    showsOf: [{ name: p, shows: true false false false }, { name: q, shows: true false false false }]
    renders:
        g2.A: { coords: [4, 0], style: { filled: true } }
        g2.B: { coords: [7, 0], style: { filled: false } }
        g2.C: { coords: [-9, 0], style: { filled: false } }
        g2.D: { coords: [-3, 0], style: { filled: false } }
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
          renders: { g.A: { style: { filled: false } }, g2.A: { style: { filled: false } } }
    - do: click
      name: g2.A
      expect:
          showsOf: [{ name: p, shows: true false true true }, { name: q, shows: true false true true }]
          renders: { g.A: { style: { filled: true } }, g2.A: { style: { filled: true } } }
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
principle: REFERENCES-1.4
name: a point and an extend of it alone, each switched by a click on the other, and its coordinates in a math
doenetML: |
    <graph><equilibriumPoint name="A" switchable coords="(1,2)"/><equilibriumPoint name="B" extend="$A"/></graph>
    <p name="p">$A.stable $B.stable <math>$A</math></p>
expect:
    showsOf: [{ name: p, shows: "true true (1,2)" }]
steps:
    - { do: click, name: B, expect: { showsOf: [{ name: p, shows: "false false (1,2)" }] } }
    - { do: click, name: A, expect: { showsOf: [{ name: p, shows: "true true (1,2)" }] } }
```

```yaml case
principle: [INHERITANCE-1.1, INTERACTION-2.2]
name: a click on a fixed point, or on one whose stable is a comparison, changes nothing
doenetML: |
    <mathInput name="n" prefill="3"/>
    <graph>
      <equilibriumPoint name="A" switchable fixed>(1,0)</equilibriumPoint>
      <equilibriumPoint name="B" switchable stable="$n > 2">(2,0)</equilibriumPoint>
      <equilibriumPoint name="free" switchable stable="false">(3,0)</equilibriumPoint>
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
    <graph><equilibriumPoint name="A" switchable="$b">(1,0)</equilibriumPoint></graph>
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

```yaml case
principle: DIAGNOSTICS-2.8
name: a stable or a switchable that is no boolean is an error, read as not written
doenetML: |
    <graph>
      <equilibriumPoint name="A" stable="maybe">(4,0)</equilibriumPoint>
      <equilibriumPoint name="B" switchable="maybe">(7,0)</equilibriumPoint>
      <equilibriumPoint name="free" switchable>(9,0)</equilibriumPoint>
    </graph>
expect:
    renders: { A: { style: { filled: true } }, B: { style: { filled: true } } }
    diagnostics:
        - { level: error, marks: stable="maybe" }
        - { level: error, marks: switchable="maybe" }
steps:
    - { do: click, name: B, expect: { renders: { B: { style: { filled: true } } } } }
    - { do: click, name: free, expect: { renders: { free: { style: { filled: false } } } } }
expectedFailures:
    js:
        ref: "#3072"
        reason: "no error; maybe is read as false, so A is not stable"
        fails:
            - "after the load: renders A: style.filled"
            - 'no error at "stable=\"maybe\""'
            - 'no error at "switchable=\"maybe\""'
    cells:
        ref: "#5536"
        reason: "no error at switchable, and the click switches"
        fails:
            - 'no error at "switchable=\"maybe\""'
            - "after step 1 (click): renders B: style.filled"
```

### equilibriumPoint.point: in everything else it is a point

**Statement.** An `<equilibriumPoint>` takes what a `<point>` does (`x`, `y`, `coords`, content, a
label, constraints), is dragged as one, and is its coordinates where a value is read. In words its
style is described as a point's, `blue point`, whether it is stable or not. It has no `markerFilled`
of its own, since `stable` says whether it is filled: written, it is an attribute the tag doesn't
have (DIAGNOSTICS-2.8).

```yaml case
principle: [REFERENCES-1.4, SAVING-2.1]
name: dragged, by itself and by its extend, constrained to a grid, and kept by a reload
doenetML: |
    <graph name="g">
      <equilibriumPoint name="A" x="4" y="0"><label>s</label></equilibriumPoint>
      <equilibriumPoint name="B" stable="false">(7,1)<constrainToGrid/></equilibriumPoint>
    </graph>
    <graph extend="$g" name="g2"/>
    <p name="p">$g.A | $g.B.x</p>
expect:
    showsOf: [{ name: p, shows: "(4,0) | 7" }]
    renders:
        g.A: { coords: [4, 0], label: s }
steps:
    - do: drag
      name: g2.A
      to: [1, 2]
      expect:
          showsOf: [{ name: p, shows: "(1,2) | 7" }]
          renders: { g.A: { coords: [1, 2], style: { filled: true } } }
    - do: drag
      name: g.B
      to: [2.4, 2.9]
      expect:
          renders: { g2.B: { coords: [2, 3], style: { filled: false } } }
    - do: reload
      expect:
          renders: { g.A: { coords: [1, 2] }, g.B: { coords: [2, 3] } }
```

```yaml case
name: with three coordinates
doenetML: |
    <graph><equilibriumPoint name="A">(1,2,3)</equilibriumPoint><equilibriumPoint name="B" x="1" y="2" z="3"/></graph>
    <p name="p">$A | $B</p>
expect:
    showsOf: [{ name: p, shows: "(1,2,3) | (1,2,3)" }]
expectedFailures:
    cells:
        ref: "#5563"
        reason: "a third coordinate is refused"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-bad-math at "<equilibriumPoint name=\"A\">'
            - 'after the load: unexpected error cells-unsupported-attribute at "z=\"3\""'
```

```yaml case
principle: SAVING-2.1
name: dragged along a function's curve, and kept there by a reload
doenetML: |
    <graph>
      <function name="f">-0.25x^3+1.5x+1</function>
      <equilibriumPoint name="P"><constrainTo>$f</constrainTo></equilibriumPoint>
    </graph>
    <p name="p"><round numDecimals="5">$P.x</round> <round numDecimals="5">$P.y</round></p>
expect:
    showsOf: [{ name: p, shows: "0 1" }]
steps:
    - do: drag
      name: P
      to: [1.7, -3]
      expect: { showsOf: [{ name: p, shows: "1.7 2.32175" }] }
    - do: reload
      expect: { showsOf: [{ name: p, shows: "1.7 2.32175" }] }
```

```yaml case
principle: INHERITANCE-1.14
name: its style in words is a point's, stable or not
doenetML: |
    <graph>
      <equilibriumPoint name="A">(4,0)</equilibriumPoint>
      <equilibriumPoint name="B" stable="false" styleNumber="2">(7,0)</equilibriumPoint>
    </graph>
    <p name="p">$A.styleDescriptionWithNoun | $B.styleDescriptionWithNoun</p>
expect:
    showsOf: [{ name: p, shows: "blue point | red square" }]
```

```yaml case
principle: DIAGNOSTICS-2.8
name: markerFilled isn't an attribute of it
doenetML: <graph><equilibriumPoint name="A" markerFilled="false">(4,0)</equilibriumPoint></graph>
expect:
    shows: "[graph: point] ⟦⟧"
    renders:
        A: { style: { filled: true } }
    diagnostics:
        - { level: error, marks: 'markerFilled="false"' }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
```

```yaml case
principle: ACTIONS-1.1
name: a click on it sets off a button that waits on it
doenetML: |
    <graph><equilibriumPoint name="A" switchable>(4,0)</equilibriumPoint></graph>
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
