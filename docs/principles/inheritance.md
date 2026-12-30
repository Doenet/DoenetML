# Inheritance: `fixed`, `fixLocation`, `draggable`, `disabled`, `hide`, style, formatting, labels

What these attributes mean, how they reach content inside a container, and how they travel through
references and copies.

Part of the [DoenetML principles](README.md). `INHERITANCE-1.n` are Tier 1, author guarantees;
`INHERITANCE-2.n` are Tier 2, consistency invariants. Tier 3 behavior has no id.

Every example is a case under its principle, in its **Cases.**, run on the JavaScript
core and the cells core. A result reads "shows" for what the rendered document shows, and `＿` for a
blank; an input shows its value in brackets, `[x]`, a graph shows as `[graph]` and an answer as
`[answer]`. "Type `x` in `mi`" is a reader entering `x` in the input `mi`; "drag `P` to (3, 4)" is
a reader dragging `P` and letting go there; "click `uv`" is a reader clicking the button `uv`, or
the point `P`; "submit `a`" is a reader clicking the answer's check-work button.

Each attribute combines up to three inputs: what the component writes itself, the container it sits
in, and, for a reference, its source. One rule combines them for every attribute here
(INHERITANCE-1.5): a value written on the component decides; otherwise it takes its container's, at
every level; and a reference takes what its source writes, ahead of the container the reference
sits in. Two exceptions, marked *, each have a reason: a reference also takes the `fixed` and
`fixLocation` its source inherits, since a write through it is refused at the source anyway
(INHERITANCE-1.6); and `hide="false"` can't unhide inside a hidden container, since a visible thing
in an invisible box makes no sense.

| Attribute | Written on the component | From its container | Through a reference |
|---|---|---|---|
| `fixed`, `fixLocation`* | decides, `false` included, except that it can't unfix a fixed source (INHERITANCE-1.6) | yes | the source's, its container's included (INHERITANCE-1.6) |
| `disabled` | decides, `false` included; only on what takes input or acts, and containers (INHERITANCE-1.4) | yes | the source's own (INHERITANCE-2.4) |
| `hide`* | can only add: `false` can't unhide inside a hidden container; every component takes it (INHERITANCE-1.12) | yes | the source's own (INHERITANCE-2.4) |
| `styleNumber` | decides | yes, the nearest setting | the source's own (INHERITANCE-2.4) |
| display settings | decide | yes (#3214) | the source's own, through a property too (INHERITANCE-1.8) |
| `draggable` | decides | yes (#3214) | the source's own |
| `maxNumAttempts`, `disableAfterCorrect` | decides, on an answer (ANSWERS-1.4) | yes, to every answer inside (#3221) | the source's own |

---

## What each attribute means

### INHERITANCE-1.1: `fixed`: it follows what defines it, and nothing can push a change into it

**Rule.** A fixed component still changes whenever what defines it changes: its children and its
attributes. What `fixed` refuses is every change pushed into it from outside:
- a change passed back from something that reads it: an input bound to it, a dragged object
  defined from it, a dragged reference to it;
- an `<updateValue>` aimed at it (an error at load, ACTIONS-1.2, when the DoenetML writes the
  `fixed`);
- the reader dragging it, or typing into it;
- a click or a focus that would trigger an action from it (`triggerWhenObjectsClicked`,
  `triggerWhenObjectsFocused`).

A change that would pass *through* a fixed component to what it is defined from stops there.
`fixed` itself is not fixed: a change to it, by the reader or an action, goes through, and from
then on the component takes changes. The word suggests a constant, which is not what it means:
"fixed" is a component nothing outside can change.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">1</number><number name="m" fixed>$n+1</number><mathInput name="mi">$n</mathInput>` | shows `1 2 [1]`. Type `3` in `mi`: `3 4 [3]` |
| `<graph><point name="P" fixed>(1,2)</point></graph>` | draws `P` at (1, 2), as one the reader can't drag. Drag `P` to (3, 4): the same |
| `<graph><point name="P">(1,2)</point><point name="Q" fixed>$P</point></graph><p>$P $Q</p>` | shows `[graph] (1, 2) (1, 2)`. Drag `Q` to (3, 4): the same. Drag `P` to (5, 6): `[graph] (5, 6) (5, 6)` |
| `<graph><point name="P" fixed>(1,2)</point></graph><booleanInput name="b">$P.fixed</booleanInput><p>$P</p>` | shows `[graph] [true] (1, 2)`. Uncheck `b`: `[graph] [false] (1, 2)`. Drag `P` to (3, 4): `[graph] [false] (3, 4)` |
| `<graph><point name="P" fixed>(1,2)</point></graph><number name="n">0</number><updateValue triggerWhenObjectsClicked="$P" target="$n" newValue="$n+1"/>` | shows `[graph] 0`. Click `P`: the same |
| the same, with `triggerWhenObjectsFocused` | focus `P`: the same |

**Exceptions.** Position only: INHERITANCE-1.2. The reader's drag only: INHERITANCE-1.3. Inputs and
buttons: INHERITANCE-1.4. Where `fixed` comes from: INHERITANCE-1.5, INHERITANCE-1.6,
INHERITANCE-2.3. Where a change to `fixed` itself lands: ATTRIBUTES-2.4. A binding to a fixed
value is a warning: INTERACTION-1.1.

**Why.** "Can the reader or the page change this?" is the question an author asks; what defines a
component is the author's own, so it always applies.

**Related.** INHERITANCE-1.2, INHERITANCE-1.3, INHERITANCE-1.6, INTERACTION-1.5, ACTIONS-1.2,
ATTRIBUTES-2.4.

**Status.** Known violations: #3204 (a write through a `<math>` extend written `fixed="false"`
reaches its fixed source), #5903 (the cells core: no focus fires a `triggerWhenObjectsFocused`, so
none on an object that isn't fixed).

**Cases.**

```yaml case
name: a fixed number follows what defines it
doenetML: <number name="n">1</number><number name="m" fixed>$n+1</number><mathInput name="mi">$n</mathInput>
expect: { shows: "1 2 [1]" }
steps:
    - do: typeMath
      name: mi
      value: "3"
      expect: { shows: "3 4 [3]" }
```

```yaml case
name: a fixed point can't be dragged, and is drawn as not movable
doenetML: <graph><point name="P" fixed>(1,2)</point><point name="free">(5,5)</point></graph>
expect:
    shows: "[graph: point, point]"
    renders:
        P: { coords: [1, 2], movable: false }
steps:
    - do: drag
      name: P
      to: [3, 4]
      expect:
          renders:
              P: { coords: [1, 2], movable: false }
    - do: drag
      name: free
      to: [6, 7]
      expect:
          renders:
              free: { coords: [6, 7] }
```

```yaml case
name: a change through a fixed point stops there, and the point follows its source
doenetML: <graph><point name="P">(1,2)</point><point name="Q" fixed>$P</point></graph><p>$P $Q</p>
expect: { shows: "[graph] (1,2) (1,2)" }
steps:
    - do: drag
      name: Q
      to: [3, 4]
      expect: { shows: "[graph] (1,2) (1,2)" }
    - do: drag
      name: P
      to: [5, 6]
      expect: { shows: "[graph] (5,6) (5,6)" }
```

```yaml case
name: fixed itself takes a change, and then the point drags
doenetML: <graph><point name="P" fixed>(1,2)</point></graph><booleanInput name="b">$P.fixed</booleanInput><p>$P</p>
expect: { shows: "[graph] [true] (1,2)" }
steps:
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[graph] [false] (1,2)" }
    - do: drag
      name: P
      to: [3, 4]
      expect: { shows: "[graph] [false] (3,4)" }
```

```yaml case
name: draggable, fixLocation and fixed changed by inputs bound to them hold a point, and while it is fixed the other two take no change
principle: [INHERITANCE-1.2, INHERITANCE-1.3]
doenetML: |
    <graph><point name="P">(0,0)</point></graph><mathInput name="mi" bindValueTo="$P"/>
    <booleanInput name="bd" bindValueTo="$P.draggable"/><booleanInput name="bl" bindValueTo="$P.fixLocation"/><booleanInput name="bf" bindValueTo="$P.fixed"/>
expect: { renders: { P: { coords: [0, 0] } }, references: [{ ref: $P.draggable, value: true }, { ref: $P.fixLocation, value: false }, { ref: $P.fixed, value: false }] }
steps:
    - { do: drag, name: P, to: [3, 5], expect: { renders: { P: { coords: [3, 5] } }, references: [{ ref: $P.draggable, value: true }, { ref: $P.fixLocation, value: false }, { ref: $P.fixed, value: false }] } }
    - { do: setBoolean, name: bd, value: false, expect: { renders: { P: { coords: [3, 5] } }, references: [{ ref: $P.draggable, value: false }, { ref: $P.fixLocation, value: false }, { ref: $P.fixed, value: false }] } }
    - { do: drag, name: P, to: [9, 0], expect: { renders: { P: { coords: [3, 5] } }, references: [{ ref: $P.draggable, value: false }, { ref: $P.fixLocation, value: false }, { ref: $P.fixed, value: false }] } }
    - { do: typeMath, name: mi, value: "(8,7)", expect: { renders: { P: { coords: [8, 7] } }, references: [{ ref: $P.draggable, value: false }, { ref: $P.fixLocation, value: false }, { ref: $P.fixed, value: false }] } }
    - { do: setBoolean, name: bl, value: true, expect: { renders: { P: { coords: [8, 7] } }, references: [{ ref: $P.draggable, value: false }, { ref: $P.fixLocation, value: true }, { ref: $P.fixed, value: false }] } }
    - { do: setBoolean, name: bd, value: true, expect: { renders: { P: { coords: [8, 7] } }, references: [{ ref: $P.draggable, value: true }, { ref: $P.fixLocation, value: true }, { ref: $P.fixed, value: false }] } }
    - { do: drag, name: P, to: [-4, 10], expect: { renders: { P: { coords: [8, 7] } }, references: [{ ref: $P.draggable, value: true }, { ref: $P.fixLocation, value: true }, { ref: $P.fixed, value: false }] } }
    - { do: typeMath, name: mi, value: "(-5,-9)", expect: { renders: { P: { coords: [8, 7] } }, references: [{ ref: $P.draggable, value: true }, { ref: $P.fixLocation, value: true }, { ref: $P.fixed, value: false }] } }
    - { do: setBoolean, name: bf, value: true, expect: { renders: { P: { coords: [8, 7] } }, references: [{ ref: $P.draggable, value: true }, { ref: $P.fixLocation, value: true }, { ref: $P.fixed, value: true }] } }
    - { do: setBoolean, name: bl, value: false, expect: { renders: { P: { coords: [8, 7] } }, references: [{ ref: $P.draggable, value: true }, { ref: $P.fixLocation, value: true }, { ref: $P.fixed, value: true }] } }
    - { do: setBoolean, name: bd, value: false, expect: { renders: { P: { coords: [8, 7] } }, references: [{ ref: $P.draggable, value: true }, { ref: $P.fixLocation, value: true }, { ref: $P.fixed, value: true }] } }
    - { do: setBoolean, name: bf, value: false, expect: { renders: { P: { coords: [8, 7] } }, references: [{ ref: $P.draggable, value: true }, { ref: $P.fixLocation, value: true }, { ref: $P.fixed, value: false }] } }
```

```yaml case
name: a click on a fixed point triggers nothing
doenetML: <graph><point name="P" fixed>(1,2)</point><point name="free">(3,4)</point></graph><number name="n">0</number><updateValue triggerWhenObjectsClicked="$P" target="$n" newValue="$n+1"/><number name="m">0</number><updateValue triggerWhenObjectsClicked="$free" target="$m" newValue="$m+1"/>
expect: { shows: "[graph] 0 0" }
steps:
    - do: click
      name: P
      expect: { shows: "[graph] 0 0" }
    - do: click
      name: free
      expect: { shows: "[graph] 0 1" }
```

```yaml case
name: a focus on a fixed point, segment or text in a graph triggers nothing, and one on a point with fixLocation or draggable="false" does, as on a point no longer fixed
doenetML: |
    <booleanInput name="fx" prefill="true"/>
    <graph>
      <point name="P" fixed="$fx">(1,2)</point><lineSegment name="s" fixed/><text name="t" fixed anchor="(4,4)">a</text>
      <point name="L" fixLocation>(3,4)</point><point name="D" draggable="false">(5,6)</point>
    </graph>
    <p name="p"><number name="n">0</number></p><updateValue triggerWhenObjectsFocused="$P $s $t $L $D" target="$n" newValue="$n+1"/>
expect: { showsOf: [{ name: p, shows: "0" }] }
steps:
    - { do: focus, name: P, expect: { showsOf: [{ name: p, shows: "0" }] } }
    - { do: focus, name: s, expect: { showsOf: [{ name: p, shows: "0" }] } }
    - { do: focus, name: t, expect: { showsOf: [{ name: p, shows: "0" }] } }
    - { do: focus, name: L, expect: { showsOf: [{ name: p, shows: "1" }] } }
    - { do: focus, name: D, expect: { showsOf: [{ name: p, shows: "2" }] } }
    - { do: setBoolean, name: fx, value: false, expect: { showsOf: [{ name: p, shows: "2" }] } }
    - { do: focus, name: P, expect: { showsOf: [{ name: p, shows: "3" }] } }
expectedFailures:
    cells:
        ref: "#5903"
        reason: "a focus isn't translated: the action throws"
        fails:
            - "after step 1 (focus): Error: the cells bridge has no renderer action point.pointFocused"
```

```yaml case
name: a click on a point with fixLocation or draggable="false" triggers what names it, as one on a point no longer fixed does
doenetML: |
    <booleanInput name="fx" prefill="true"/>
    <graph><point name="P" fixed="$fx">(1,2)</point><point name="L" fixLocation>(3,4)</point><point name="D" draggable="false">(5,6)</point></graph>
    <p name="p"><number name="n">0</number></p><updateValue triggerWhenObjectsClicked="$P $L $D" target="$n" newValue="$n+1"/>
expect: { showsOf: [{ name: p, shows: "0" }] }
steps:
    - { do: click, name: P, expect: { showsOf: [{ name: p, shows: "0" }] } }
    - { do: click, name: L, expect: { showsOf: [{ name: p, shows: "1" }] } }
    - { do: click, name: D, expect: { showsOf: [{ name: p, shows: "2" }] } }
    - { do: setBoolean, name: fx, value: false, expect: { showsOf: [{ name: p, shows: "2" }] } }
    - { do: click, name: P, expect: { showsOf: [{ name: p, shows: "3" }] } }
```

```yaml case
name: a fixed text isn't drawn as one to click
doenetML: <text name="t" fixed>a</text> <text name="u">b</text><number name="n">0</number><updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$t $u"/>
expect: { renders: { t: { clickable: false }, u: { clickable: true } } }
```

```yaml case
name: a fixed vector can't be dragged by its arrow, its head or its tail, and is drawn with no part movable
doenetML: |
    <graph>
      <vector name="v" fixed tail="(1,2)" head="(3,4)"/>
      <vector name="free" tail="(1,2)" head="(3,4)"/>
    </graph>
expect:
    renders:
        v: { tail: [1, 2], head: [3, 4], movable: false, headMovable: false, tailMovable: false }
        free: { movable: true, headMovable: true, tailMovable: true }
steps:
    - do: drag
      name: v
      part: whole
      to: [[2, 2], [4, 4]]
      expect:
          renders:
              v: { tail: [1, 2], head: [3, 4] }
    - do: drag
      name: v
      part: head
      to: [5, 5]
      expect:
          renders:
              v: { tail: [1, 2], head: [3, 4] }
    - do: drag
      name: v
      part: tail
      to: [0, 0]
      expect:
          renders:
              v: { tail: [1, 2], head: [3, 4] }
    - do: drag
      name: free
      part: whole
      to: [[2, 2], [4, 4]]
      expect:
          renders:
              free: { tail: [2, 2], head: [4, 4] }
```

```yaml case
name: a fixed ray and a fixed circle are drawn as not movable, and the circle can't be dragged
doenetML: |
    <graph>
      <ray name="r" fixed endpoint="(1,2)" through="(3,5)"/>
      <circle name="c" fixed center="(1,2)" radius="3"/>
      <circle name="free" center="(0,0)" radius="1"/>
    </graph>
expect:
    shows: "[graph: ray, circle, circle]"
    renders:
        r: { endpoint: [1, 2], through: [3, 5], movable: false }
        c: { center: [1, 2], radius: 3, movable: false }
        free: { center: [0, 0], radius: 1, movable: true }
steps:
    - do: drag
      name: c
      to: [5, 5]
      expect:
          renders:
              c: { center: [1, 2], radius: 3 }
    - do: drag
      name: free
      to: [4, 4]
      expect:
          renders:
              free: { center: [4, 4], radius: 1 }
```

```yaml case
name: a fixed polygon, polyline and rectangle can't be dragged, whole or by a vertex, and are drawn with no part movable
doenetML: |
    <graph>
      <polygon name="pg" fixed vertices="(0,0) (3,0) (1,2)"/>
      <polyline name="c" fixed vertices="(0,0) (3,0) (1,2)"/>
      <rectangle name="r" fixed/>
      <polygon name="free" vertices="(0,0) (3,0) (1,2)"/>
    </graph>
expect:
    renders:
        pg: { movable: false, verticesMovable: [false, false, false] }
        c: { movable: false, verticesMovable: [false, false, false] }
        r: { movable: false, verticesMovable: [false, false, false, false] }
        free: { movable: true, verticesMovable: [true, true, true] }
    references:
        - { ref: $pg.fixed, value: true }
        - { ref: $c.fixed, value: true }
        - { ref: $free.fixed, value: false }
steps:
    - do: drag
      name: pg
      to: [[1, 1], [4, 1], [2, 3]]
      expect:
          renders:
              pg: { vertices: [[0, 0], [3, 0], [1, 2]] }
    - do: drag
      name: pg
      part: 2
      to: [5, 5]
      expect:
          renders:
              pg: { vertices: [[0, 0], [3, 0], [1, 2]] }
    - do: drag
      name: c
      to: [[1, 1], [4, 1], [2, 3]]
      expect:
          renders:
              c: { vertices: [[0, 0], [3, 0], [1, 2]] }
    - do: drag
      name: c
      part: 1
      to: [5, 5]
      expect:
          renders:
              c: { vertices: [[0, 0], [3, 0], [1, 2]] }
    - do: drag
      name: r
      to: [[1, 1], [2, 1], [2, 2], [1, 2]]
      expect:
          renders:
              r: { vertices: [[0, 0], [1, 0], [1, 1], [0, 1]] }
    - do: drag
      name: r
      part: 3
      to: [4, 5]
      expect:
          renders:
              r: { vertices: [[0, 0], [1, 0], [1, 1], [0, 1]] }
    - do: drag
      name: free
      to: [[1, 1], [4, 1], [2, 3]]
      expect:
          renders:
              free: { vertices: [[1, 1], [4, 1], [2, 3]] }
    - do: drag
      name: free
      part: 2
      to: [5, 5]
      expect:
          renders:
              free: { vertices: [[1, 1], [5, 5], [2, 3]] }
```

```yaml case
name: a fixed line segment can't be dragged, whole or by an endpoint, and is drawn with no part movable
doenetML: |
    <graph>
      <lineSegment name="s" fixed endpoints="(0,0) (3,1)"/>
      <lineSegment name="free" endpoints="(0,0) (3,1)"/>
    </graph>
expect:
    renders:
        s: { movable: false, endpointsMovable: false }
        free: { movable: true, endpointsMovable: true }
steps:
    - do: drag
      name: s
      to: [[1, 1], [4, 2]]
      expect:
          renders:
              s: { endpoints: [[0, 0], [3, 1]] }
    - do: drag
      name: s
      part: 2
      to: [5, 5]
      expect:
          renders:
              s: { endpoints: [[0, 0], [3, 1]] }
    - do: drag
      name: free
      to: [[1, 1], [4, 2]]
      expect:
          renders:
              free: { endpoints: [[1, 1], [4, 2]] }
    - do: drag
      name: free
      part: 2
      to: [5, 5]
      expect:
          renders:
              free: { endpoints: [[1, 1], [5, 5]] }
```

```yaml case
principle: ACTIONS-1.1
name: a click on a fixed shape triggers nothing
doenetML: |
    <graph>
      <polygon name="pg" fixed vertices="(0,0) (3,0) (1,2)"/>
      <lineSegment name="s" fixed/>
      <polyline name="c" fixed vertices="(0,0) (3,0) (1,2)"/>
      <lineSegment name="free" endpoints="(0,1) (1,1)"/>
    </graph>
    <number name="n">0</number><number name="m">0</number>
    <updateValue triggerWhenObjectsClicked="$pg $s $c" target="$n" newValue="$n+1"/>
    <updateValue triggerWhenObjectsClicked="$free" target="$m" newValue="$m+1"/>
expect: { shows: "[graph: polygon, lineSegment, polyline, lineSegment] 0 0" }
steps:
    - do: click
      name: pg
      expect: { shows: "[graph: polygon, lineSegment, polyline, lineSegment] 0 0" }
    - do: click
      name: s
      expect: { shows: "[graph: polygon, lineSegment, polyline, lineSegment] 0 0" }
    - do: click
      name: c
      expect: { shows: "[graph: polygon, lineSegment, polyline, lineSegment] 0 0" }
    - do: click
      name: free
      expect: { shows: "[graph: polygon, lineSegment, polyline, lineSegment] 0 1" }
```

```yaml case
name: a fixed cell refuses a change written to its math
principle: PROPERTIES-1.2
doenetML: |
    <tabular><row><cell name="c" fixed>5</cell><cell name="d">6</cell></row></tabular>
    <mathInput name="mi" bindValueTo="$c.math"/><mathInput name="free" bindValueTo="$d.math"/>
expect: { shows: "5 6 [5] [6]", diagnostics: [{ level: warning, marks: '<mathInput name="mi" bindValueTo="$c.math"/>' }] }
steps:
    - { do: typeMath, name: mi, value: "4", expect: { shows: "5 6 [5] [6]" } }
    - { do: typeMath, name: free, value: "7", expect: { shows: "5 7 [5] [7]" } }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the binding"
        fails:
            - 'no warning at "<mathInput name=\"mi\" bindValueTo=\"$c.math\"/>"'
```

```yaml case
name: a click on an extend of a point in a fixed group fires nothing, and one on an extend in another group fires what it triggers
principle: [INHERITANCE-1.6, ACTIONS-1.1]
doenetML: |
    <graph><point name="P">(1,2)</point></graph>
    <graph><group fixed><point extend="$P" name="A"/></group><group><point extend="$P" name="B"/></group></graph>
    <p name="p"><number name="n">0</number></p>
    <updateValue target="$n" newValue="$n+1" triggerWhenObjectsClicked="$A $B"/>
expect: { showsOf: [{ name: p, shows: "0" }] }
steps:
    - { do: click, name: A, expect: { showsOf: [{ name: p, shows: "0" }] } }
    - { do: click, name: B, expect: { showsOf: [{ name: p, shows: "1" }] } }
```

### INHERITANCE-1.2: `fixLocation`: it can't move, by a drag or by any other change

**Rule.** `fixLocation` is `fixed` for an object's location only (INHERITANCE-2.1): no drag and no
other change moves it, and everything else about it still takes a change.

**Examples.**
| Written | Result |
|---|---|
| `<graph><point name="P" fixLocation>(1,2)</point></graph>` | draws `P` at (1, 2), as one the reader can't drag. Drag `P` to (3, 4): the same |
| `<graph><vector name="v" fixLocation>(1,2)</vector></graph><p>$v</p>` | shows `[graph] (1, 2)`. Drag `v` to (3, 4): the same |

**Exceptions.** What counts as a location: INHERITANCE-2.1.

**Related.** INHERITANCE-1.1, INHERITANCE-2.1, INHERITANCE-1.3.

**Status.** Holds.

**Cases.**

```yaml case
name: a point with fixLocation can't be dragged, and is drawn as not movable
doenetML: <graph><point name="P" fixLocation>(1,2)</point><point name="free">(5,5)</point></graph>
expect:
    shows: "[graph: point, point]"
    renders:
        P: { coords: [1, 2], movable: false }
steps:
    - do: drag
      name: P
      to: [3, 4]
      expect:
          renders:
              P: { coords: [1, 2], movable: false }
    - do: drag
      name: free
      to: [6, 7]
      expect:
          renders:
              free: { coords: [6, 7] }
```

```yaml case
name: a vector with fixLocation can't be dragged by any part, and is drawn with no part movable
doenetML: |
    <graph>
      <vector name="v" fixLocation tail="(1,2)" head="(3,4)"/>
      <vector name="free" tail="(1,2)" head="(3,4)"/>
    </graph>
expect:
    renders:
        v: { tail: [1, 2], head: [3, 4], movable: false, headMovable: false, tailMovable: false }
steps:
    - do: drag
      name: v
      part: whole
      to: [[2, 2], [4, 4]]
      expect:
          renders:
              v: { tail: [1, 2], head: [3, 4] }
    - do: drag
      name: v
      part: head
      to: [5, 5]
      expect:
          renders:
              v: { tail: [1, 2], head: [3, 4] }
    - do: drag
      name: v
      part: tail
      to: [0, 0]
      expect:
          renders:
              v: { tail: [1, 2], head: [3, 4] }
    - do: drag
      name: free
      part: head
      to: [5, 5]
      expect:
          renders:
              free: { tail: [1, 2], head: [5, 5] }
```

```yaml case
name: an input with fixLocation, and an extend of it, still take what is typed
doenetML: <mathInput name="mi" fixLocation/><mathInput extend="$mi" name="mi2"/><p>$mi</p>
expect: { shows: "[] [] ＿" }
steps:
    - do: typeMath
      name: mi2
      value: "7"
      expect: { shows: "[7] [7] 7" }
    - do: typeMath
      name: mi
      value: "8"
      expect: { shows: "[8] [8] 8" }
```

```yaml case
name: a graph with fixLocation holds an iteration's point against a drag and a bound input
doenetML: |
    <list name="ns">1 2 3</list>
    <graph fixLocation><repeatForSequence name="r" from="1" to="3" indexName="i"><point name="P">($ns[$i], 1)</point></repeatForSequence></graph>
    <mathInput name="mi" bindValueTo="$r[2]" />
    <graph><point name="free">(0, 0)</point></graph>
expect:
    shows: "1, 2, 3 [graph] [(2, 1)] [graph]"
    diagnostics:
        - { level: warning, marks: '<mathInput name="mi" bindValueTo="$r[2]" />' }
    renders:
        r[1].P: { coords: [1, 1], movable: false }
steps:
    - do: drag
      name: r[1].P
      to: [-1, -2]
      expect:
          shows: "1, 2, 3 [graph] [(2, 1)] [graph]"
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi" bindValueTo="$r[2]" />' }
          renders:
              r[1].P: { coords: [1, 1] }
    - do: typeMath
      name: mi
      value: "(9,9)"
      expect:
          shows: "1, 2, 3 [graph] [(2, 1)] [graph]"
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi" bindValueTo="$r[2]" />' }
    - do: drag
      name: free
      to: [5, 6]
      expect:
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi" bindValueTo="$r[2]" />' }
          renders:
              free: { coords: [5, 6] }
expectedFailures:
    js:
        ref: "#3809, #3178"
        reason: "the repeat is built as a list, and the headless adapter can't resolve a path into it; no warning at the binding"
        fails:
            - "after the load: renders r[1].P: it does not resolve"
            - 'after step 1 (drag): Error: "r[1].P" does not resolve'
            - 'after the load: no warning at "<mathInput name=\"mi\" bindValueTo=\"$r[2]\" />"'
```

```yaml case
name: a line with fixLocation can't be dragged; it and a polyline with fixLocation are drawn with no part movable
doenetML: |
    <graph>
      <line name="l" fixLocation through="(1,2) (3,5)"/>
      <polyline name="pl" fixLocation vertices="(0,0) (3,0) (1,2)"/>
      <line name="free" through="(0,0) (1,1)"/>
    </graph>
expect:
    shows: "[graph: line, polyline, line]"
    renders:
        l: { points: [[1, 2], [3, 5]], movable: false }
        pl: { vertices: [[0, 0], [3, 0], [1, 2]], movable: false, verticesMovable: [false, false, false] }
        free: { movable: true }
steps:
    - do: drag
      name: l
      to: [[2, 2], [4, 5]]
      expect:
          renders:
              l: { points: [[1, 2], [3, 5]] }
    - do: drag
      name: free
      to: [[1, 0], [2, 1]]
      expect:
          renders:
              free: { points: [[1, 0], [2, 1]] }
```

```yaml case
name: a polygon, polyline and rectangle with fixLocation can't be dragged, whole or by a vertex
doenetML: |
    <graph>
      <polygon name="pg" fixLocation vertices="(0,0) (3,0) (1,2)"/>
      <polyline name="c" fixLocation vertices="(0,0) (3,0) (1,2)"/>
      <rectangle name="r" fixLocation/>
      <rectangle name="free"/>
    </graph>
expect:
    renders:
        pg: { movable: false, verticesMovable: [false, false, false] }
        r: { movable: false, verticesMovable: [false, false, false, false] }
steps:
    - do: drag
      name: pg
      to: [[1, 1], [4, 1], [2, 3]]
      expect:
          renders:
              pg: { vertices: [[0, 0], [3, 0], [1, 2]] }
    - do: drag
      name: pg
      part: 3
      to: [5, 5]
      expect:
          renders:
              pg: { vertices: [[0, 0], [3, 0], [1, 2]] }
    - do: drag
      name: c
      part: 2
      to: [5, 5]
      expect:
          renders:
              c: { vertices: [[0, 0], [3, 0], [1, 2]] }
    - do: drag
      name: r
      part: 3
      to: [4, 5]
      expect:
          renders:
              r: { vertices: [[0, 0], [1, 0], [1, 1], [0, 1]] }
    - do: drag
      name: free
      part: 3
      to: [4, 5]
      expect:
          renders:
              free: { vertices: [[0, 0], [4, 0], [4, 5], [0, 5]] }
```

```yaml case
name: a line segment with fixLocation can't be dragged, whole or by an endpoint
doenetML: |
    <graph>
      <lineSegment name="s" fixLocation endpoints="(0,0) (3,1)"/>
      <lineSegment name="free" endpoints="(0,0) (3,1)"/>
    </graph>
expect:
    renders:
        s: { movable: false, endpointsMovable: false }
steps:
    - do: drag
      name: s
      to: [[1, 1], [4, 2]]
      expect:
          renders:
              s: { endpoints: [[0, 0], [3, 1]] }
    - do: drag
      name: s
      part: 1
      to: [5, 5]
      expect:
          renders:
              s: { endpoints: [[0, 0], [3, 1]] }
    - do: drag
      name: free
      part: 1
      to: [5, 5]
      expect:
          renders:
              free: { endpoints: [[5, 5], [3, 1]] }
```

### INHERITANCE-2.1: what counts as a component's location

**Rule.** An object's location is where it is drawn: a point's coordinates, a vector's, a circle's
center and radius, and what they are defined from. A label, a style or `hide` is not, and a value
that isn't drawn (a `<math>`'s, an input's) has no location: `fixLocation` on it refuses nothing.

**Examples.**
| Written | Result |
|---|---|
| `<graph><point name="P" fixLocation><label>A</label>(1,2)</point></graph><textInput name="ti">$P.label</textInput>` | shows `[graph] [A]`. Type `B` in `ti`: `[graph] [B]` |
| `<graph><circle name="c" fixLocation radius="1"/></graph><mathInput name="mi">$c.radius</mathInput>` | shows `[graph] [1]`, a warning at the `<mathInput>` (INTERACTION-1.1). Type `2` in `mi`: `[graph] [1]` |
| `<math name="m" fixLocation>1</math><mathInput name="mi">$m</mathInput>` | shows `1 [1]`. Type `2` in `mi`: `2 [2]` |

**Related.** INHERITANCE-1.2, INTERACTION-1.1.

**Status.** Known violations: #3178 (the warning at a binding that can never write isn't given).

**Cases.**

```yaml case
name: "fixLocation: a label still takes a change"
doenetML: <graph><point name="P" fixLocation><label>A</label>(1,2)</point></graph><textInput name="ti">$P.label</textInput>
expect: { shows: "[graph] [A]" }
steps:
    - do: typeText
      name: ti
      value: B
      expect: { shows: "[graph] [B]" }
```

```yaml case
name: "fixLocation: a circle's radius is its location"
doenetML: <graph><circle name="c" fixLocation radius="1"/></graph><mathInput name="mi">$c.radius</mathInput><mathInput name="free"/>
expect:
    shows: "[graph] [1] []"
    diagnostics:
        - { level: warning, marks: <mathInput name="mi">$c.radius</mathInput> }
steps:
    - do: typeMath
      name: mi
      value: "2"
      expect:
          shows: "[graph] [1] []"
          diagnostics:
              - { level: warning, marks: <mathInput name="mi">$c.radius</mathInput> }
    - do: typeMath
      name: free
      value: "1"
      expect:
          showsOf:
              - { name: free, shows: "[1]" }
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi">$c.radius</mathInput>' }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the binding; typing snaps back"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\">$c.radius</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\">$c.radius</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\">$c.radius</mathInput>"'
```

```yaml case
name: "fixLocation: a math's value is not a location"
doenetML: <math name="m" fixLocation>1</math><mathInput name="mi">$m</mathInput>
expect: { shows: "1 [1]" }
steps:
    - do: typeMath
      name: mi
      value: "2"
      expect: { shows: "2 [2]" }
```

```yaml case
name: fixLocation holds a math in a graph where it is drawn, and its value still changes through an input bound to an extend
principle: [INHERITANCE-1.2, REFERENCES-1.5]
doenetML: |
    <graph><math name="m" fixLocation anchor="(1,2)" draggable>x</math><math name="free" anchor="(3,3)">f</math></graph>
    <math name="m2" extend="$m"/>
    <mathInput name="mi" bindValueTo="$m2"/>
expect:
    shows: "[graph: math, math] x [x]"
    renders:
        m: { anchor: [1, 2], text: x, movable: false }
        free: { movable: true }
steps:
    - do: drag
      name: m
      to: [5, 6]
      expect:
          renders:
              m: { anchor: [1, 2] }
    - do: drag
      name: free
      to: [5, 6]
      expect:
          renders:
              free: { anchor: [5, 6] }
    - do: typeMath
      name: mi
      value: "y"
      expect:
          shows: "[graph: math, math] y [y]"
          renders:
              m: { anchor: [1, 2], text: y }
```

```yaml case
name: fixLocation holds a point's coordinates and a line's equation against an entry through a math reading the whole object
principle: INHERITANCE-1.2
doenetML: |
    <graph><point name="P" fixLocation>(1,2)</point><line name="l" fixLocation>y=2x+1</line><line name="k">y=2x+1</line></graph>
    <p><math name="hP">$P</math> <mathInput name="iP">$hP</mathInput></p> <p><math name="hx">$P.x</math> <mathInput name="ix">$hx</mathInput></p>
    <p><math name="hl">$l</math> <mathInput name="il">$hl</mathInput></p> <p><math name="hk">$k</math> <mathInput name="ik">$hk</mathInput></p>
expect:
    showsOf: [{ name: hP, shows: "(1,2)" }, { name: hx, shows: "1" }, { name: hl, shows: "y=2x+1" }]
    diagnostics: &d
        - { level: warning, marks: '<mathInput name="iP">$hP</mathInput>' }
        - { level: warning, marks: '<mathInput name="ix">$hx</mathInput>' }
        - { level: warning, marks: '<mathInput name="il">$hl</mathInput>' }
steps:
    - { do: typeMath, name: iP, value: "(7,8)", expect: { showsOf: [{ name: hP, shows: "(1,2)" }], renders: { P: { coords: [1, 2] } }, diagnostics: *d } }
    - { do: typeMath, name: ix, value: "7", expect: { showsOf: [{ name: hx, shows: "1" }], renders: { P: { coords: [1, 2] } }, diagnostics: *d } }
    - { do: typeMath, name: il, value: "y=3x+5", expect: { showsOf: [{ name: hl, shows: "y=2x+1" }], diagnostics: *d } }
    - { do: typeMath, name: ik, value: "y=3x+5", expect: { showsOf: [{ name: hk, shows: "y=3x+5" }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at a binding that can never write"
        fails:
            - 'after the load: no warning at "<mathInput name=\"iP\">$hP</mathInput>"'
            - 'after the load: no warning at "<mathInput name=\"ix\">$hx</mathInput>"'
            - 'after the load: no warning at "<mathInput name=\"il\">$hl</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"iP\">$hP</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"ix\">$hx</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"il\">$hl</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"iP\">$hP</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"ix\">$hx</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"il\">$hl</mathInput>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"iP\">$hP</mathInput>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"ix\">$hx</mathInput>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"il\">$hl</mathInput>"'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"iP\">$hP</mathInput>"'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"ix\">$hx</mathInput>"'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"il\">$hl</mathInput>"'
```

```yaml case
name: fixLocation holds where a text or an m is drawn, not what it says, so an entry through a math reading it changes it, as it does without fixLocation
principle: INHERITANCE-1.2
doenetML: |
    <graph><text name="t" fixLocation>a</text><m name="m" fixLocation>x</m><text name="t2">a</text><m name="m2">x</m></graph>
    <p><math name="ht">$t</math> <mathInput name="it">$ht</mathInput></p> <p><math name="hm">$m</math> <mathInput name="im">$hm</mathInput></p>
    <p><math name="ht2">$t2</math> <mathInput name="it2">$ht2</mathInput></p> <p><math name="hm2">$m2</math> <mathInput name="im2">$hm2</mathInput></p>
expect:
    showsOf: [{ name: ht, shows: "a" }, { name: hm, shows: "x" }, { name: ht2, shows: "a" }, { name: hm2, shows: "x" }]
    renders: { t: { text: a, movable: false } }
steps:
    - { do: typeMath, name: it, value: b, expect: { showsOf: [{ name: ht, shows: "b" }], renders: { t: { text: b } } } }
    - { do: typeMath, name: im, value: y, expect: { showsOf: [{ name: hm, shows: "y" }], renders: { m: { text: y } } } }
    - { do: typeMath, name: it2, value: b, expect: { showsOf: [{ name: ht2, shows: "b" }], renders: { t2: { text: b } } } }
    - { do: typeMath, name: im2, value: y, expect: { showsOf: [{ name: hm2, shows: "y" }], renders: { m2: { text: y } } } }
```

### INHERITANCE-1.3: `draggable="false"`: the reader can't drag it

**Rule.** `draggable="false"` refuses only the reader's direct drag of that object; every other
change still moves it (INHERITANCE-2.2). It passes down from a container as every attribute here
does (INHERITANCE-1.5): `<graph draggable="false">`, or a `<group>` in a graph, makes the objects
inside it not draggable, and an object that writes `draggable="true"` is draggable. The parts of an
object that have a `draggable` of their own (`verticesDraggable`, `endpointsDraggable`, a
vector's `headDraggable` and `tailDraggable`) default to the object's.

**Examples.**
| Written | Result |
|---|---|
| `<graph><point name="P" draggable="false">(1,2)</point></graph>` | draws `P` at (1, 2), as one the reader can't drag. Drag `P` to (3, 4): the same |
| `<graph draggable="false"><point name="P">(1,2)</point><point name="Q" draggable="true">(3,4)</point></graph><p>$P $Q</p>` | shows `[graph] (1, 2) (3, 4)`. Drag `P` to (5, 6): the same. Drag `Q` to (7, 8): `[graph] (1, 2) (7, 8)` |

**Exceptions.** Refusing every change: INHERITANCE-1.1. Position only, by any change:
INHERITANCE-1.2.

**Why.** It answers a different question from `fixed`: "can the reader grab this?", not "can
anything change it?".

**Related.** INHERITANCE-1.1, INHERITANCE-1.5, INHERITANCE-2.2, INTERACTION-1.4.

**Status.** Known violations: #3214 (the JavaScript core: a container doesn't pass `draggable`
down: on a `<graph>` it is an attribute the tag doesn't have).

**Cases.**

```yaml case
name: draggable="false" refuses a drag, and the point is drawn as not movable
doenetML: <graph><point name="P" draggable="false">(1,2)</point><point name="free">(5,5)</point></graph>
expect:
    shows: "[graph: point, point]"
    renders:
        P: { coords: [1, 2], movable: false }
steps:
    - do: drag
      name: P
      to: [3, 4]
      expect:
          renders:
              P: { coords: [1, 2], movable: false }
    - do: drag
      name: free
      to: [6, 7]
      expect:
          renders:
              free: { coords: [6, 7] }
```

```yaml case
principle: INHERITANCE-1.5
name: a graph's draggable passes to its points; a point opts in
doenetML: <graph draggable="false"><point name="P">(1,2)</point><point name="Q" draggable="true">(3,4)</point></graph><p>$P $Q</p>
expect: { shows: "[graph] (1, 2) (3, 4)" }
steps:
    - do: drag
      name: P
      to: [5, 6]
      expect: { shows: "[graph] (1, 2) (3, 4)" }
    - do: drag
      name: Q
      to: [7, 8]
      expect: { shows: "[graph] (1, 2) (7, 8)" }
expectedFailures:
    js:
        ref: "#3214"
        reason: "draggable on a <graph> is an invalid attribute, and P drags"
        fails:
            - 'after the load: unexpected error doenet-e0004 at "draggable=\"false\""'
            - "after step 1 (drag): shows"
            - 'after step 1 (drag): unexpected error doenet-e0004 at "draggable=\"false\""'
            - "after step 2 (drag): shows"
            - 'after step 2 (drag): unexpected error doenet-e0004 at "draggable=\"false\""'
```

```yaml case
name: draggable="false" on a line segment and a polygon holds the whole and, by default, its endpoints and vertices
doenetML: |
    <graph>
      <lineSegment name="s" draggable="false" endpoints="(1,2) (3,5)"/>
      <polygon name="p" draggable="false" vertices="(0,0) (3,0) (1,2)"/>
      <polygon name="q" draggable="false" verticesDraggable="true" vertices="(0,0) (3,0) (1,2)"/>
      <lineSegment name="free" endpoints="(0,0) (1,1)"/>
    </graph>
expect:
    shows: "[graph: lineSegment, polygon, polygon, lineSegment]"
    renders:
        s: { endpoints: [[1, 2], [3, 5]], movable: false, endpointsMovable: false }
        p: { vertices: [[0, 0], [3, 0], [1, 2]], movable: false, verticesMovable: [false, false, false] }
        q: { movable: false, verticesMovable: [true, true, true] }
        free: { movable: true, endpointsMovable: true }
steps:
    - do: drag
      name: s
      to: [[2, 2], [4, 5]]
      expect:
          renders:
              s: { endpoints: [[1, 2], [3, 5]] }
    - do: drag
      name: free
      to: [[1, 0], [2, 1]]
      expect:
          renders:
              free: { endpoints: [[1, 0], [2, 1]] }
```

```yaml case
name: draggable="false" holds a line
doenetML: |
    <graph>
      <line name="l" draggable="false" through="(1,2) (3,5)"/>
      <line name="free" through="(0,0) (1,1)"/>
    </graph>
expect:
    shows: "[graph: line, line]"
    renders:
        l: { points: [[1, 2], [3, 5]], movable: false }
        free: { movable: true }
steps:
    - do: drag
      name: l
      to: [[2, 2], [4, 5]]
      expect:
          renders:
              l: { points: [[1, 2], [3, 5]] }
    - do: drag
      name: free
      to: [[1, 0], [2, 1]]
      expect:
          renders:
              free: { points: [[1, 0], [2, 1]] }
```

```yaml case
name: draggable holds a polygon, polyline or rectangle whole, and verticesDraggable each vertex alone
doenetML: |
    <graph>
      <polygon name="a" draggable="false" vertices="(0,0) (3,0) (1,2)"/>
      <polygon name="b" verticesDraggable="false" vertices="(0,0) (3,0) (1,2)"/>
      <polygon name="c" draggable="false" verticesDraggable vertices="(0,0) (3,0) (1,2)"/>
      <polyline name="d" verticesDraggable="false" vertices="(0,0) (3,0) (1,2)"/>
      <polyline name="e" draggable="false" verticesDraggable vertices="(0,0) (3,0) (1,2)"/>
      <rectangle name="f" verticesDraggable="false"/>
      <rectangle name="g" draggable="false" verticesDraggable/>
    </graph>
expect:
    renders:
        a: { movable: false, verticesMovable: [false, false, false] }
        b: { movable: true, verticesMovable: [false, false, false] }
        c: { movable: false, verticesMovable: [true, true, true] }
        d: { movable: true, verticesMovable: [false, false, false] }
        e: { movable: false, verticesMovable: [true, true, true] }
        f: { movable: true, verticesMovable: [false, false, false, false] }
        g: { movable: false, verticesMovable: [true, true, true, true] }
steps:
    - do: drag
      name: a
      to: [[1, 1], [4, 1], [2, 3]]
      expect:
          renders:
              a: { vertices: [[0, 0], [3, 0], [1, 2]] }
    - do: drag
      name: a
      part: 2
      to: [5, 5]
      expect:
          renders:
              a: { vertices: [[0, 0], [3, 0], [1, 2]] }
    - do: drag
      name: b
      part: 2
      to: [5, 5]
      expect:
          renders:
              b: { vertices: [[0, 0], [3, 0], [1, 2]] }
    - do: drag
      name: b
      to: [[1, 1], [4, 1], [2, 3]]
      expect:
          renders:
              b: { vertices: [[1, 1], [4, 1], [2, 3]] }
    - do: drag
      name: c
      to: [[1, 1], [4, 1], [2, 3]]
      expect:
          renders:
              c: { vertices: [[0, 0], [3, 0], [1, 2]] }
    - do: drag
      name: c
      part: 2
      to: [5, 5]
      expect:
          renders:
              c: { vertices: [[0, 0], [5, 5], [1, 2]] }
    - do: drag
      name: d
      part: 2
      to: [5, 5]
      expect:
          renders:
              d: { vertices: [[0, 0], [3, 0], [1, 2]] }
    - do: drag
      name: d
      to: [[1, 1], [4, 1], [2, 3]]
      expect:
          renders:
              d: { vertices: [[1, 1], [4, 1], [2, 3]] }
    - do: drag
      name: e
      to: [[1, 1], [4, 1], [2, 3]]
      expect:
          renders:
              e: { vertices: [[0, 0], [3, 0], [1, 2]] }
    - do: drag
      name: e
      part: 3
      to: [5, 5]
      expect:
          renders:
              e: { vertices: [[0, 0], [3, 0], [5, 5]] }
    - do: drag
      name: f
      part: 3
      to: [4, 5]
      expect:
          renders:
              f: { vertices: [[0, 0], [1, 0], [1, 1], [0, 1]] }
    - do: drag
      name: f
      to: [[1, 1], [2, 1], [2, 2], [1, 2]]
      expect:
          renders:
              f: { vertices: [[1, 1], [2, 1], [2, 2], [1, 2]] }
    - do: drag
      name: g
      to: [[1, 1], [2, 1], [2, 2], [1, 2]]
      expect:
          renders:
              g: { vertices: [[0, 0], [1, 0], [1, 1], [0, 1]] }
    - do: drag
      name: g
      part: 3
      to: [4, 5]
      expect:
          renders:
              g: { vertices: [[0, 0], [4, 0], [4, 5], [0, 5]] }
```

```yaml case
principle: ATTRIBUTES-1.2
name: a polygon's draggable from a boolean input follows it
doenetML: |
    <booleanInput name="bi"/>
    <graph><polygon name="pg" draggable="$bi" vertices="(0,0) (3,0) (1,2)"/></graph>
expect:
    shows: "[false] [graph: polygon]"
    renders:
        pg: { movable: false }
steps:
    - do: drag
      name: pg
      to: [[1, 1], [4, 1], [2, 3]]
      expect:
          renders:
              pg: { vertices: [[0, 0], [3, 0], [1, 2]] }
    - do: setBoolean
      name: bi
      value: true
      expect:
          renders:
              pg: { movable: true }
    - do: drag
      name: pg
      to: [[1, 1], [4, 1], [2, 3]]
      expect:
          renders:
              pg: { vertices: [[1, 1], [4, 1], [2, 3]] }
```

```yaml case
principle: ATTRIBUTES-1.2
name: a polyline's and a rectangle's draggable and verticesDraggable from boolean inputs follow them
doenetML: |
    <booleanInput name="d"/><booleanInput name="vd"/>
    <booleanInput name="rd"/><booleanInput name="rvd"/>
    <graph>
      <polyline name="p" draggable="$d" verticesDraggable="$vd" vertices="(1,3) (5,7) (-2,6)"/>
      <rectangle name="q" draggable="$rd" verticesDraggable="$rvd" vertices="(1,3) (5,7)"/>
    </graph>
expect:
    renders:
        p: { movable: false, verticesMovable: [false, false, false] }
        q: { movable: false, verticesMovable: [false, false, false, false] }
    references:
        - { ref: $p.draggable, value: false }
        - { ref: $p.verticesDraggable, value: false }
        - { ref: $q.draggable, value: false }
        - { ref: $q.verticesDraggable, value: false }
steps:
    - do: drag
      name: p
      part: 1
      to: [4, 7]
      expect:
          renders:
              p: { vertices: [[1, 3], [5, 7], [-2, 6]] }
    - do: drag
      name: p
      to: [[4, 7], [8, 11], [1, 10]]
      expect:
          renders:
              p: { vertices: [[1, 3], [5, 7], [-2, 6]] }
    - do: drag
      name: q
      part: 1
      to: [4, 7]
      expect:
          renders:
              q: { vertices: [[1, 3], [5, 3], [5, 7], [1, 7]] }
    - do: drag
      name: q
      to: [[2, 4], [6, 4], [6, 8], [2, 8]]
      expect:
          renders:
              q: { vertices: [[1, 3], [5, 3], [5, 7], [1, 7]] }
    - do: setBoolean
      name: vd
      value: true
      expect:
          renders:
              p: { movable: false, verticesMovable: [true, true, true] }
          references:
              - { ref: $p.draggable, value: false }
              - { ref: $p.verticesDraggable, value: true }
    - do: drag
      name: p
      part: 1
      to: [4, 7]
      expect:
          renders:
              p: { vertices: [[4, 7], [5, 7], [-2, 6]] }
    - do: drag
      name: p
      to: [[5, 8], [6, 8], [-1, 7]]
      expect:
          renders:
              p: { vertices: [[4, 7], [5, 7], [-2, 6]] }
    - do: setBoolean
      name: rvd
      value: true
      expect:
          renders:
              q: { movable: false, verticesMovable: [true, true, true, true] }
          references:
              - { ref: $q.draggable, value: false }
              - { ref: $q.verticesDraggable, value: true }
    - do: drag
      name: q
      part: 2
      to: [6, 2]
      expect:
          renders:
              q: { vertices: [[1, 2], [6, 2], [6, 7], [1, 7]] }
    - do: drag
      name: q
      to: [[2, 3], [7, 3], [7, 8], [2, 8]]
      expect:
          renders:
              q: { vertices: [[1, 2], [6, 2], [6, 7], [1, 7]] }
    - do: setBoolean
      name: d
      value: true
      expect:
          renders:
              p: { movable: true, verticesMovable: [true, true, true] }
          references:
              - { ref: $p.draggable, value: true }
              - { ref: $p.verticesDraggable, value: true }
    - do: drag
      name: p
      part: 2
      to: [-3, 2]
      expect:
          renders:
              p: { vertices: [[4, 7], [-3, 2], [-2, 6]] }
    - do: drag
      name: p
      to: [[3, 8], [-4, 3], [-3, 7]]
      expect:
          renders:
              p: { vertices: [[3, 8], [-4, 3], [-3, 7]] }
    - do: setBoolean
      name: rd
      value: true
      expect:
          renders:
              q: { movable: true, verticesMovable: [true, true, true, true] }
          references:
              - { ref: $q.draggable, value: true }
              - { ref: $q.verticesDraggable, value: true }
    - do: drag
      name: q
      part: 3
      to: [6, 8]
      expect:
          renders:
              q: { vertices: [[1, 2], [6, 2], [6, 8], [1, 8]] }
    - do: drag
      name: q
      to: [[2, 3], [7, 3], [7, 9], [2, 9]]
      expect:
          renders:
              q: { vertices: [[2, 3], [7, 3], [7, 9], [2, 9]] }
    - do: setBoolean
      name: vd
      value: false
      expect:
          renders:
              p: { movable: true, verticesMovable: [false, false, false] }
          references:
              - { ref: $p.draggable, value: true }
              - { ref: $p.verticesDraggable, value: false }
    - do: drag
      name: p
      part: 3
      to: [9, 3]
      expect:
          renders:
              p: { vertices: [[3, 8], [-4, 3], [-3, 7]] }
    - do: drag
      name: p
      to: [[-4, 1], [-11, -4], [-10, 0]]
      expect:
          renders:
              p: { vertices: [[-4, 1], [-11, -4], [-10, 0]] }
    - do: setBoolean
      name: rvd
      value: false
      expect:
          renders:
              q: { movable: true, verticesMovable: [false, false, false, false] }
          references:
              - { ref: $q.draggable, value: true }
              - { ref: $q.verticesDraggable, value: false }
    - do: drag
      name: q
      part: 3
      to: [9, 3]
      expect:
          renders:
              q: { vertices: [[2, 3], [7, 3], [7, 9], [2, 9]] }
    - do: drag
      name: q
      to: [[-4, 1], [1, 1], [1, 7], [-4, 7]]
      expect:
          renders:
              q: { vertices: [[-4, 1], [1, 1], [1, 7], [-4, 7]] }
```

```yaml case
principle: ATTRIBUTES-1.2
name: a polygon's verticesDraggable from a boolean input follows it, apart from its draggable, and both read back as properties
doenetML: |
    <booleanInput name="bi"/>
    <booleanInput name="vi"/>
    <graph><polygon name="pg" draggable="$bi" verticesDraggable="$vi" vertices="(0,0) (3,0) (1,2)"/></graph>
expect:
    shows: "[false] [false] [graph: polygon]"
    renders:
        pg: { movable: false, verticesMovable: [false, false, false] }
    references:
        - { ref: $pg.draggable, value: false }
        - { ref: $pg.verticesDraggable, value: false }
steps:
    - do: drag
      name: pg
      part: 1
      to: [5, 5]
      expect:
          renders:
              pg: { vertices: [[0, 0], [3, 0], [1, 2]] }
    - do: setBoolean
      name: vi
      value: true
      expect:
          renders:
              pg: { movable: false, verticesMovable: [true, true, true] }
          references:
              - { ref: $pg.draggable, value: false }
              - { ref: $pg.verticesDraggable, value: true }
    - do: drag
      name: pg
      part: 1
      to: [4, 4]
      expect:
          renders:
              pg: { vertices: [[4, 4], [3, 0], [1, 2]] }
    - do: drag
      name: pg
      to: [[5, 5], [4, 1], [2, 3]]
      expect:
          renders:
              pg: { vertices: [[4, 4], [3, 0], [1, 2]] }
    - do: setBoolean
      name: bi
      value: true
      expect:
          renders:
              pg: { movable: true, verticesMovable: [true, true, true] }
          references:
              - { ref: $pg.draggable, value: true }
    - do: drag
      name: pg
      part: 2
      to: [6, 1]
      expect:
          renders:
              pg: { vertices: [[4, 4], [6, 1], [1, 2]] }
    - do: drag
      name: pg
      to: [[5, 5], [7, 2], [2, 3]]
      expect:
          renders:
              pg: { vertices: [[5, 5], [7, 2], [2, 3]] }
    - do: setBoolean
      name: vi
      value: false
      expect:
          renders:
              pg: { movable: true, verticesMovable: [false, false, false] }
          references:
              - { ref: $pg.verticesDraggable, value: false }
    - do: drag
      name: pg
      part: 3
      to: [9, 3]
      expect:
          renders:
              pg: { vertices: [[5, 5], [7, 2], [2, 3]] }
    - do: drag
      name: pg
      to: [[4, 6], [6, 3], [1, 4]]
      expect:
          renders:
              pg: { vertices: [[4, 6], [6, 3], [1, 4]] }
```

```yaml case
name: endpointsDraggable holds a line segment's endpoints alone, and draggable the whole segment
doenetML: |
    <graph>
      <lineSegment name="a" endpointsDraggable="false" endpoints="(0,0) (3,1)"/>
      <lineSegment name="b" draggable="false" endpointsDraggable endpoints="(0,0) (3,1)"/>
    </graph>
expect:
    renders:
        a: { movable: true, endpointsMovable: false }
        b: { movable: false, endpointsMovable: true }
steps:
    - do: drag
      name: a
      part: 2
      to: [5, 5]
      expect:
          renders:
              a: { endpoints: [[0, 0], [3, 1]] }
    - do: drag
      name: a
      to: [[1, 1], [4, 2]]
      expect:
          renders:
              a: { endpoints: [[1, 1], [4, 2]] }
    - do: drag
      name: b
      to: [[1, 1], [4, 2]]
      expect:
          renders:
              b: { endpoints: [[0, 0], [3, 1]] }
    - do: drag
      name: b
      part: 2
      to: [5, 5]
      expect:
          renders:
              b: { endpoints: [[0, 0], [5, 5]] }
```

```yaml case
name: draggable="false" holds a circle
doenetML: |
    <graph>
      <circle name="c" draggable="false" center="(1,2)" radius="1"/>
      <circle name="d" draggable="false" through="(0,0) (2,0)"/>
      <circle name="free" radius="1"/>
    </graph>
expect:
    renders:
        c: { center: [1, 2], movable: false }
        d: { center: [1, 0], movable: false }
steps:
    - do: drag
      name: c
      to: [3, 3]
      expect:
          renders:
              c: { center: [1, 2] }
    - do: drag
      name: d
      to: [3, 3]
      expect:
          renders:
              d: { center: [1, 0] }
    - do: drag
      name: free
      to: [3, 3]
      expect:
          renders:
              free: { center: [3, 3] }
expectedFailures:
    js:
        ref: "#4162"
        reason: "a circle is drawn as not movable, but a drag of its center still moves it"
        fails:
            - "after step 1 (drag): renders c: center"
            - "after step 2 (drag): renders d: center"
```

### INHERITANCE-2.2: other changes still move a component that isn't draggable

**Rule.** An object with `draggable="false"` takes every change but the reader's drag of it: an
input bound to it, an action, a drag of something it is defined from.

**Examples.**
| Written | Result |
|---|---|
| `<graph><point name="P" draggable="false">(1,2)</point></graph><mathInput name="mi">$P</mathInput>` | shows `[graph] [(1, 2)]`. Type `(3,4)` in `mi`: `[graph] [(3, 4)]` |

**Related.** INHERITANCE-1.3.

**Status.** Holds.

**Cases.**

```yaml case
name: a point that isn't draggable moves by a bound input
doenetML: <graph><point name="P" draggable="false">(1,2)</point></graph><mathInput name="mi">$P</mathInput>
expect: { shows: "[graph] [(1,2)]" }
steps:
    - do: typeMath
      name: mi
      value: (3,4)
      expect: { shows: "[graph] [(3,4)]" }
```

### INHERITANCE-1.4: `disabled`: an input, button or answer takes no input and does not act

**Rule.** A disabled input takes nothing the reader enters; a disabled button (`<updateValue>`,
`<callAction>`, `<triggerSet>`) does nothing when clicked, ignores its triggers and passes no chain
on; a disabled answer takes no submission. A disabled input's value can still change from
elsewhere, and it shows that value.

A fixed input (INHERITANCE-1.1) takes nothing the reader enters either, and is drawn as disabled. A
fixed button still acts when clicked: `fixed` protects a value, and a button has none; on a button,
`fixed` only stops it being dragged when it sits in a graph. So inside `<section fixed>`, inputs take
nothing and buttons still work; `disabled` is what stops a button.

A document a host shows read-only (the `readOnly` flag) takes no change from the reader: every input
and button is as if disabled. A reader can still open and close a hint, a solution, an aside, a proof
and a collapsible section, and an action that does only that, such as a `<callAction>` whose `revealHint` a hint's opening triggers, still
acts. A reader can also turn a `<paginator>`'s pages, with its controls or by an action that runs its
`setPage`: it changes what the reader sees, not their work. Every other change is refused, whether a
reader makes it or an action would.

`disabled` is an attribute only of what a reader works with, and of what holds it:
- inputs; buttons and actions (`<updateValue>`, `<callAction>`, `<triggerSet>`, …); answers;
- the other interactive widgets: `<ref>` links, `<solution>` toggles, the paginator, the
  spreadsheet, and Parsons, matching and card-sort widgets;
- containers: any tag whose content can hold an input or a button (`<div>`, `<p>`, `<span>`,
  `<li>`, `<section>`, `<problem>`, `<group>`, and `<m>`, `<me>` and `<md>`, which hold inputs,
  `m.inputs`, …), which pass it to what is inside them (INHERITANCE-1.5): an `<md>`'s to the inputs
  in its rows.

On any other tag, a graphical object included, it is an attribute the tag doesn't have: an error
at the attribute (DIAGNOSTICS-2.8). `fixed`, `fixLocation` and `draggable` are what hold a
graphical object still.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n">1</number><mathInput name="mi" disabled>$n</mathInput><mathInput name="mi2">$n</mathInput>` | shows `1 [1] [1]`. Type `5` in `mi`: the same. Type `7` in `mi2`: `7 [7] [7]` |
| `<textInput name="ti" disabled prefill="a"/>` | shows `[a]`. Type `b` in `ti`: the same |
| `<booleanInput name="bi" disabled/>` | shows `[false]`. Check `bi`: the same |
| `<number name="n">1</number><updateValue name="uv" target="$n" newValue="$n+1" disabled/>` | shows `1`. Click `uv`: the same |
| `<answer name="a" disabled><mathInput name="mi"/><award><when>$mi = x</when></award></answer><p>$a.creditAchieved</p>` | shows `[answer] 0`. Type `x` in `mi`, submit `a`: the same |
| `<graph><point name="P" disabled>(1,2)</point></graph>` | shows `[graph] ⟦e0004⟧`; an error at `disabled` |
| `<number name="n">1</number><mathInput name="mi" fixed>$n</mathInput>` | shows `1 [1]`. Type `5` in `mi`: the same |
| `<number name="n">1</number><updateValue name="uv" target="$n" newValue="$n+1" fixed/>` | shows `1`. Click `uv`: `2` |
| `<number name="n">1</number><section fixed><mathInput name="mi">$n</mathInput><updateValue name="uv" target="$n" newValue="$n+1"/></section>` | shows `1 [1]`. Type `5` in `mi`: the same. Click `uv`: `2 [2]` |
| `<hint name="h1"><p>One</p></hint><hint name="h2"><p>Two</p></hint><callAction target="$h2" actionName="revealHint" triggerWhen="$h1.open"/><textInput name="ti"/>`, read-only | Open `h1`: both hints open. Type `a` in `ti`: the same |

**Exceptions.** Where `disabled` comes from: INHERITANCE-1.5; through a reference:
INHERITANCE-2.4. An answer that stops taking
submissions: INHERITANCE-1.10. What an input shows while disabled: SAVING-2.4. Holding a
graphical object still: INHERITANCE-1.1, INHERITANCE-1.2, INHERITANCE-1.3.

**Related.** INHERITANCE-1.5, INHERITANCE-1.10, ACTIONS-1.1, DIAGNOSTICS-2.8.

**Status.** Known violations: #3212 (every tag takes `disabled`, with no diagnostic, and a graphical
object ignores it; a fixed input is drawn as if it took input), #5548 (the cells core: a changed
`disabled` doesn't reach an extend when its container writes one), #5504 (the cells core: a click on a
button that only turns a paginator's page is refused in a read-only document).

**Cases.**

```yaml case
name: a disabled input takes no typing; its value still changes from elsewhere
doenetML: <number name="n">1</number><mathInput name="mi" disabled>$n</mathInput><mathInput name="mi2">$n</mathInput>
expect: { shows: "1 [1] [1]" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "1 [1] [1]" }
    - do: typeMath
      name: mi2
      value: "7"
      expect: { shows: "7 [7] [7]" }
```

```yaml case
name: read-only, a reader opens hints and a solution, and an action that only opens a hint acts; nothing else changes
flags: { readOnly: true }
doenetML: |
    <hint name="h1"><p>One</p></hint>
    <hint name="h2"><p>Two</p></hint>
    <hint name="h3"><p>Three</p></hint>
    <callAction target="$h2" actionName="revealHint" triggerWhen="$h1.open"/>
    <triggerSet triggerWhen="$h1.open"><callAction target="$h3" actionName="revealHint"/></triggerSet>
    <number name="n">1</number><updateValue target="$n" newValue="$n+1" triggerWhen="$h1.open"/>
    <textInput name="ti" prefill="a"/>
    <solution name="sol"><p>Sol</p></solution>
expect:
    shows: "1 [a]"
    renders:
        h1: { open: false }
        h2: { open: false }
        h3: { open: false }
        sol: { open: false }
    references:
        - { ref: $ti.disabled, value: true }
steps:
    - do: open
      name: h1
      expect:
          shows: "One Two Three 1 [a]"
          renders:
              h1: { open: true }
              h2: { open: true }
              h3: { open: true }
    - do: typeText
      name: ti
      value: b
      expect: { shows: "One Two Three 1 [a]" }
    - do: close
      name: h1
      expect:
          shows: "Two Three 1 [a]"
          renders:
              h1: { open: false }
    - do: open
      name: sol
      expect:
          shows: "Two Three 1 [a] Sol"
          renders:
              sol: { open: true }
```

```yaml case
name: read-only, a reader opens and closes an aside, a proof and a collapsible section, and a text input takes nothing
flags: { readOnly: true }
doenetML: <aside name="a"><title>T</title><p>hi</p></aside><proof name="b"><title>U</title><p>ho</p></proof><section name="c" collapsible><title>V</title><p>ha</p></section><textInput name="ti"/>
expect: { shows: "T U V ha []" }
steps:
    - { do: open, name: a, expect: { shows: "T hi U V ha []" } }
    - { do: close, name: a, expect: { shows: "T U V ha []" } }
    - { do: open, name: b, expect: { shows: "T U ho V ha []" } }
    - { do: close, name: c, expect: { shows: "T U ho V []" } }
    - { do: typeText, name: ti, value: x, expect: { shows: "T U ho V []" } }
```

```yaml case
name: read-only, a reader turns a paginator's pages, with its controls, a button or an action that something triggers, and a reload keeps the page
principle: paginator.set-page
flags: { readOnly: true }
doenetML: |
    <paginator name="p"><p>a</p><p>b</p><p>c</p></paginator><paginatorControls paginator="$p"/>
    <hint name="h"><p>k</p></hint><callAction target="$p" actionName="setPage" number="3" triggerWhen="$h.open"/><callAction name="go" target="$p" actionName="setPage" number="1"><label>go</label></callAction>
    <textInput name="ti"/><p name="n">$p.currentPage</p>
expect: { showsOf: [{ name: p, shows: a }, { name: n, shows: "1" }] }
steps:
    - { do: turnPage, name: p, to: 2, expect: { showsOf: [{ name: p, shows: b }, { name: n, shows: "2" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: b }, { name: n, shows: "2" }] } }
    - { do: open, name: h, expect: { showsOf: [{ name: p, shows: c }, { name: n, shows: "3" }] } }
    - { do: typeText, name: ti, value: x, expect: { references: [{ ref: $ti, value: "" }] } }
    - { do: click, name: go, expect: { showsOf: [{ name: p, shows: a }, { name: n, shows: "1" }] } }
expectedFailures:
    cells:
        ref: "#5504"
        reason: "a click on the button is refused"
        fails:
            - 'after step 5 (click): Error: The document is read only.'
```

```yaml case
name: a disabled text input takes no typing
doenetML: <textInput name="ti" disabled prefill="a"/><textInput name="free"/>
expect: { shows: "[a] []" }
steps:
    - do: typeText
      name: ti
      value: b
      expect: { shows: "[a] []" }
    - do: typeText
      name: free
      value: a
      expect:
          showsOf:
              - { name: free, shows: "[a]" }
```

```yaml case
name: a disabled boolean input can't be checked
doenetML: <booleanInput name="bi" disabled/><booleanInput name="free"/>
expect: { shows: "[false] [false]" }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect: { shows: "[false] [false]" }
    - do: setBoolean
      name: free
      value: true
      expect:
          showsOf:
              - { name: free, shows: "[true]" }
```

```yaml case
name: a disabled updateValue does nothing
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
```

```yaml case
name: a disabled answer takes no submission
doenetML: <answer name="a" disabled><mathInput name="mi"/><award><when>$mi = x</when></award></answer><p>$a.creditAchieved</p><answer name="b"><mathInput name="free"/><award><when>$free = x</when></award></answer><p>$b.creditAchieved</p>
expect: { shows: "[answer] 0 [answer] 0" }
steps:
    - do: typeMath
      name: mi
      value: x
      expect: { shows: "[answer] 0 [answer] 0" }
    - do: submit
      name: a
      expect: { shows: "[answer] 0 [answer] 0" }
    - do: typeMath
      name: free
      value: x
      expect: { shows: "[answer] 0 [answer] 0" }
    - do: submit
      name: b
      expect: { shows: "[answer] 0 [answer] 1" }
```

```yaml case
name: an input in a disabled m, me or md takes no typing
principle: INHERITANCE-1.5
doenetML: <m disabled>x = <mathInput name="mi"/></m><me disabled>y = <mathInput name="mie"/></me><md disabled><mrow>z &= <mathInput name="mr"/></mrow></md><m>w = <mathInput name="free"/></m>
expect: { shows: "x = ＿y = ＿\\notag z & = ＿w = ＿" }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { shows: "x = ＿y = ＿\\notag z & = ＿w = ＿" } }
    - { do: typeMath, name: mie, value: "5", expect: { shows: "x = ＿y = ＿\\notag z & = ＿w = ＿" } }
    - { do: typeMath, name: mr, value: "5", expect: { shows: "x = ＿y = ＿\\notag z & = ＿w = ＿" } }
    - { do: typeMath, name: free, value: "5", expect: { shows: "x = ＿y = ＿\\notag z & = ＿w = 5" } }
```

```yaml case
principle: DIAGNOSTICS-2.8
name: disabled on a graphical object is an attribute it doesn't have
doenetML: <graph><point name="P" disabled>(1,2)</point></graph>
expect:
    shows: "[graph] ⟦e0004⟧"
    diagnostics:
        - { level: error, marks: disabled, code: doenet-e0004 }
expectedFailures:
    js:
        ref: "#3212"
        reason: "a point takes disabled: no error, and no box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "disabled"'
```

```yaml case
principle: INHERITANCE-1.1
name: a fixed input takes nothing the reader enters
doenetML: <number name="n">1</number><mathInput name="mi" fixed>$n</mathInput><mathInput name="free"/>
expect: { shows: "1 [1] []" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "1 [1] []" }
    - do: typeMath
      name: free
      value: "1"
      expect:
          showsOf:
              - { name: free, shows: "[1]" }
```

```yaml case
name: a fixed button still acts
doenetML: <number name="n">1</number><updateValue name="uv" target="$n" newValue="$n+1" fixed/>
expect: { shows: "1" }
steps:
    - do: click
      name: uv
      expect: { shows: "2" }
```

```yaml case
principle: INHERITANCE-1.5
name: in a fixed section an input takes nothing and a button still acts
doenetML: <number name="n">1</number><section fixed><mathInput name="mi">$n</mathInput><updateValue name="uv" target="$n" newValue="$n+1"/></section>
expect: { shows: "1 [1]" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "1 [1]" }
    - do: click
      name: uv
      expect: { shows: "2 [2]" }
```

```yaml case
name: a disabled or fixed choice input takes no choice
doenetML: |
    <choiceInput name="d" disabled><choice>a</choice><choice>b</choice></choiceInput>
    <choiceInput name="f" fixed><choice>a</choice><choice>b</choice></choiceInput>
    <choiceInput name="free"><choice>a</choice><choice>b</choice></choiceInput>
expect: { shows: "[] [] []" }
steps:
    - do: choose
      name: d
      text: b
      expect: { shows: "[] [] []" }
    - do: choose
      name: f
      text: b
      expect: { shows: "[] [] []" }
    - do: choose
      name: free
      text: b
      expect: { shows: "[] [] [b]" }
```

```yaml case
name: a reader's change to disabled is the input's own, beats its container's either way, and reaches the extends that don't write their own
principle: [INHERITANCE-1.5, ATTRIBUTES-2.4]
doenetML: |
    <section name="s"><title>T</title><textInput name="t1" prefill="a"/><textInput name="t2" prefill="b" disabled/><textInput name="t3" prefill="c" disabled="false"/></section>
    <textInput name="e1" extend="$t1"/><textInput name="e2" extend="$t2"/><textInput name="f1" extend="$t1" disabled="false"/>
    <booleanInput name="bs" bindValueTo="$s.disabled"/><booleanInput name="b1" bindValueTo="$t1.disabled"/><booleanInput name="b2" bindValueTo="$t2.disabled"/><booleanInput name="b3" bindValueTo="$t3.disabled"/>
    <p name="p">$s.disabled|$t1.disabled $t2.disabled $t3.disabled|$t1 $t2 $t3</p>
expect: { showsOf: [{ name: p, shows: "false|false true false|a b c" }] }
steps:
    - { do: typeText, name: t1, value: d, expect: { showsOf: [{ name: p, shows: "false|false true false|d b c" }] } }
    - { do: setBoolean, name: bs, value: true, expect: { showsOf: [{ name: p, shows: "true|true true false|d b c" }] } }
    - { do: typeText, name: t1, value: x, expect: { showsOf: [{ name: p, shows: "true|true true false|d b c" }] } }
    - { do: typeText, name: t3, value: f, expect: { showsOf: [{ name: p, shows: "true|true true false|d b f" }] } }
    - { do: setBoolean, name: b1, value: false, expect: { showsOf: [{ name: p, shows: "true|false true false|d b f" }] } }
    - { do: setBoolean, name: b2, value: false, expect: { showsOf: [{ name: p, shows: "true|false false false|d b f" }] } }
    - { do: setBoolean, name: b3, value: true, expect: { showsOf: [{ name: p, shows: "true|false false true|d b f" }] } }
    - { do: setBoolean, name: bs, value: false, expect: { showsOf: [{ name: p, shows: "false|false false true|d b f" }] } }
    - { do: typeText, name: e2, value: g, expect: { showsOf: [{ name: p, shows: "false|false false true|d g f" }] } }
    - { do: setBoolean, name: b2, value: true, expect: { showsOf: [{ name: p, shows: "false|false true true|d g f" }] } }
    - { do: typeText, name: e2, value: h, expect: { showsOf: [{ name: p, shows: "false|false true true|d g f" }] } }
```

```yaml case
name: a change to the disabled of an input whose section writes one reaches its extend
principle: REFERENCES-1.5
doenetML: <section disabled="false"><title>T</title><textInput name="t" prefill="a"/></section><textInput name="e" extend="$t"/><booleanInput name="b" bindValueTo="$t.disabled"/><p name="p">$t.disabled $e.disabled</p>
expect: { showsOf: [{ name: p, shows: false false }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: true true }] } }
    - { do: typeText, name: e, value: z, expect: { references: [{ ref: $e, value: a }] } }
expectedFailures:
    cells:
        ref: "#5548"
        reason: "the extend keeps its own disabled"
        fails:
            - 'after step 1 (setBoolean): p shows'
            - 'after step 2 (typeText): $e'
```

### INHERITANCE-1.12: `hide`: the component isn't drawn, and nothing else about it changes

**Rule.** A hidden component isn't drawn, and neither is anything inside it (INHERITANCE-1.5).
Nothing else about it changes:
- **Every component takes `hide`**, and `hide="false"`, the default: a value, an element drawn as
  math, an input, a button, a graphical object, a container, a `<repeat>`, a `<select>`, a
  `<conditionalContent>`, and a component that draws nothing of its own, such as a `<group>`, since
  a reference to it, or a container around it, can draw it. Written as `true`, as `false`, or bound
  to a boolean that changes, `hide` itself is never a diagnostic.
- **An error box at its place is still drawn**, where the document would draw it (DIAGNOSTICS-1.2).
- **It is still computed.** Its values and properties can be read and referenced (PROPERTIES-1.1),
  and a hidden child or referent read inside a value takes part in it (VALUES-2.2). What a
  reference to it shows: INHERITANCE-2.4. A hidden entry of a list: LISTS-1.5, LISTS-2.7.
- **Its `text` is the text it would draw if it were shown.** The `text` of a hidden `<text>`,
  `<math>` or `<number>` is its text. A container's `text` leaves out a child hidden by its own
  `hide`, and ignores the container's own `hide` and what is hidden only by inheriting it: a value
  includes a hidden child, while a container only draws, and a hidden child isn't part of what it
  draws (VALUES-2.2).
- **A reader's work in it survives** its being hidden and shown again (SAVING-1.1), and a selection
  in it isn't made again (CHOICES-1.1). An edit not yet entered in an input is entered when the input
  is hidden (SAVING-2.4).

**Examples.**
| Written | Result |
|---|---|
| `<math name="m" hide>x+1</math><math hide="false">y</math><p>$m.value</p>` | shows `y x + 1` |
| `<interval name="i" hide>(1,2)</interval><interval>[3,4]</interval><p>$i.value</p>` | shows `[3, 4] (1, 2)` |
| `<mathInput name="mi" hide prefill="2"/><mathInput prefill="3"/><p>$mi.value</p>` | shows `[3] 2` |
| `<graph><point name="P" hide>(1,2)</point><point>(3,4)</point></graph><p>$P.coords</p>` | shows `[graph: point] (1, 2)` |
| `<p hide>a <math name="x">x</math></p><p>b</p><p>$x</p>` | shows `b x` |
| `<text name="t" hide>a</text><text>c</text><p>$t.text</p>` | shows `c a` |
| `<p name="p">a<text hide>b</text><text>c</text></p><p>$p.text</p>` | shows `ac ac` |
| `<p name="p" hide>a<text>b</text></p><p>c</p><p>$p.text</p>` | shows `c ab` |
| `<p>r: <repeat name="r" hide for="1 2" valueName="v"><number name="y">$v</number></repeat></p><p>$r[2].y</p>` | shows `r: 2` |
| `<booleanInput name="b"/><section hide="$b"><mathInput name="mi"/></section>` | type `x` in `mi`: `[false] [x]`. Check `b`: `[true]`. Uncheck `b`: `[false] [x]` |
| `<booleanInput name="b"/><p><selectFromSequence from="1" to="1000" hide="$b"/></p>` | shows `[false] «a»`. Check `b`: `[true]`. Uncheck `b`: `[false] «a»` |

**Exceptions.** `hide="false"` inside a hidden container: INHERITANCE-1.5. Through a reference:
INHERITANCE-2.4. Read inside a value: VALUES-2.2. A list's entries: LISTS-1.5, LISTS-2.7. A
`hide` that reads a value: ATTRIBUTES-1.2, ATTRIBUTES-1.3. A reader's change to `hide`:
ATTRIBUTES-2.1 to ATTRIBUTES-2.4. A hidden section or table keeps its number, but a hidden `<li>`
takes none: an item's marker is only its place among the items drawn, so the items after it are
numbered as if it weren't there (`ol.marker`).

**Why.** An author hides something to keep it off the page, not to change what it is: a hidden
value still feeds what reads it, and hiding a part of an activity for a while shouldn't cost the
reader what they did there or redraw what was chosen. One meaning for every component means an
author never has to ask which tags can be hidden.

**Related.** INHERITANCE-1.5, INHERITANCE-2.4, VALUES-2.2, PROPERTIES-1.1, LISTS-1.5, LISTS-2.7,
SAVING-1.1, SAVING-2.4, CHOICES-1.1, DIAGNOSTICS-1.2.

**Status.** Known violations: #3947 (on the JavaScript core, a hidden container's `text` leaves out
what is hidden only through it), #4771 (the cells core: a button that changes `hidden` is an error).

**Cases.**

```yaml case
name: a hidden value isn't drawn, one with hide="false" is, and its value is still read
doenetML: |
    <math name="m" hide>x+1</math><number name="n" hide>3</number><text name="t" hide>a</text>
    <math hide="false">y</math><number hide="false">4</number><text hide="false">c</text>
    <p>$m.value $n.value $t.value</p>
expect: { shows: "y 4 c x + 1 3 a" }
```

```yaml case
name: a hidden boolean isn't drawn, and its value is still read
doenetML: <boolean name="b" hide>true</boolean><boolean hide="false">false</boolean><p>$b.value</p>
expect: { shows: "false true" }
```

```yaml case
name: a hidden interval or function isn't drawn, and its value is still read
doenetML: |
    <interval name="i" hide>(1,2)</interval><function name="f" hide>x^2</function>
    <interval hide="false">[3,4]</interval><function hide="false">x^3</function>
    <p>$i.value $f.formula $$f(3)</p>
expect: { shows: "[3, 4] x^{3} (1, 2) x^{2} 9" }
```

```yaml case
name: a hidden input isn't drawn, and its value is still read
doenetML: |
    <mathInput name="mi" hide prefill="2"/><textInput name="ti" hide prefill="a"/><booleanInput name="bi" hide prefill="true"/>
    <mathInput hide="false" prefill="3"/><textInput hide="false" prefill="b"/><booleanInput hide="false"/>
    <p>$mi.value $ti.value $bi</p>
expect: { shows: "[3] [b] [false] 2 a true" }
```

```yaml case
name: a hidden point isn't drawn in its graph, and its coordinates are still read
doenetML: <graph><point name="P" hide>(1,2)</point><point name="Q" hide="false">(3,4)</point></graph><p>$P.coords</p>
expect:
    shows: "[graph: point] (1, 2)"
    renders:
        Q: { kind: point, coords: [3, 4] }
```

```yaml case
name: other hidden graphical objects aren't drawn, and their values are still read
doenetML: |
    <graph><circle name="c" hide center="(1,2)"/><vector name="v" hide head="(3,4)"/><lineSegment hide/><polygon hide vertices="(0,0) (1,0) (0,1)"/>
    <circle name="c2" hide="false"/><vector name="v2" hide="false"/><lineSegment name="s2" hide="false"/><polygon name="pg2" hide="false" vertices="(0,0) (2,0) (0,2)"/><point/></graph>
    <p>$c.center $v.head</p>
expect:
    shows: "[graph: circle, vector, lineSegment, polygon, point] (1, 2) (3, 4)"
    renders:
        c2: { kind: circle }
        v2: { kind: vector }
        s2: { kind: lineSegment }
        pg2: { kind: polygon }
```

```yaml case
name: a hidden container isn't drawn, nor what is in it, which is still computed
doenetML: |
    <p hide>a <math name="x">x</math></p><section hide><p>b</p></section><div hide><p>c</p></div>
    <p>d <span hide>e</span></p><p hide="false">f</p><section hide="false"><p>g</p></section>
    <div hide="false"><p>h</p></div><p><span hide="false">i</span></p><p>$x</p>
expect: { shows: "d f g h i x" }
```

```yaml case
name: what is in a hidden list is hidden, and still computed
doenetML: <ol hide><li><p name="p">a</p></li></ol><p>b $p.hidden</p>
expect: { shows: "b true" }
```

```yaml case
name: the text of a hidden text, math or number is its text
doenetML: |
    <text name="t" hide>a</text><math name="m" hide>x+1</math><number name="n" hide>3</number>
    <text hide="false">c</text><math hide="false">y</math><number hide="false">4</number>
    <p>$t.text, $m.text, $n.text</p>
expect: { shows: "c y 4 a, x + 1, 3" }
```

```yaml case
name: a container's text leaves out a child hidden by its own hide, and keeps a visible one
doenetML: <p name="p">a<text hide>b</text><text>c</text></p><p>$p.text</p>
expect: { shows: "ac ac" }
```

```yaml case
name: a hidden container's text is what it would draw if shown
doenetML: <p name="p" hide>a<text>b</text><text hide>x</text></p><p>c</p><p>$p.text</p>
expect: { shows: "c ab" }
expectedFailures:
    js:
        ref: "#3947"
        reason: "the <text> hidden only through the hidden <p> is left out of its text"
        fails:
            - "after the load: shows"
```

```yaml case
name: a hidden group isn't drawn, nor what is in it, which is still computed
doenetML: <p><group hide><text name="a">a</text></group><group hide="false"><text>b</text></group> c</p><p>$a.value</p>
expect: { shows: "b c a" }
```

```yaml case
name: a hidden repeat, select or conditional content isn't drawn, and what it makes is still read
doenetML: |
    <p>r: <repeat name="r" hide for="1 2" valueName="v"><number name="y">$v</number></repeat> <repeat hide="false" for="3 4" valueName="v">$v</repeat></p>
    <p>s: <select name="s" hide><option><number name="x">5</number></option></select> <select hide="false"><option><number>6</number></option></select></p>
    <p>c: <conditionalContent name="cc" hide><case condition="true"><number name="z">7</number></case><else><number name="z">0</number></else></conditionalContent> <conditionalContent hide="false"><case condition="true">8</case><else>9</else></conditionalContent></p>
    <p>$r[2].y $s.x $cc.z</p>
expect: { shows: "r: 3, 4 s: 6 c: 8 2 5 7" }
```

```yaml case
name: a button written hide="false", beside a hidden one, is drawn and acts
doenetML: <number name="n">1</number><updateValue name="uv" hide target="$n" newValue="$n+1"/><updateValue name="uv2" hide="false" target="$n" newValue="$n+10"/>
expect:
    shows: "1"
    showsOf:
        - { name: uv2, shows: "" }
steps:
    - do: click
      name: uv2
      expect: { shows: "11" }
```

```yaml case
principle: SAVING-1.1
name: what the reader did in a hidden container is kept, and back when it is shown
doenetML: <booleanInput name="b"/><section hide="$b"><mathInput name="mi"/><choiceInput name="ci"><choice>a</choice><choice>b</choice></choiceInput></section><p>$mi</p>
expect: { shows: "[false] [] [] ＿" }
steps:
    - { do: typeMath, name: mi, value: x, expect: { shows: "[false] [x] [] x" } }
    - { do: choose, name: ci, text: b, expect: { shows: "[false] [x] [b] x" } }
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] x" } }
    - { do: reload, expect: { shows: "[true] x" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] [x] [b] x" } }
```

```yaml case
principle: CHOICES-1.1
name: a selection hidden and shown again, with a reload between, is not made again
doenetML: <booleanInput name="b"/><p><selectFromSequence from="1" to="1000" numToSelect="3" hide="$b"/></p><p>c</p>
expect: { shows: "[false] «a» c" }
steps:
    - { do: setBoolean, name: b, value: true, expect: { shows: "[true] c" } }
    - { do: reload, expect: { shows: "[true] c" } }
    - { do: setBoolean, name: b, value: false, expect: { shows: "[false] «a» c" } }
```

```yaml case
name: hide on a row hides its cells, and on a cell hides the cell
doenetML: |
    <tabular><row hide><cell>a</cell></row><row><cell hide>b</cell><cell>c</cell></row></tabular>
expect: { shows: "c" }
```

```yaml case
name: a point's label is read while the point or its section is hidden, and is the label of a copy and an extend that are shown
doenetML: |
    <booleanInput name="h" prefill="true"/><section hide="$h"><graph><point name="P"><label>A</label>(1,2)</point></graph></section>
    <graph><point name="Q" hide="$h"><label>B</label>(3,4)</point><point name="Qc" copy="$Q" hide="false"/><point name="Qe" extend="$Q" hide="false"/></graph><p name="p">$P.label $Q.label</p>
expect: { showsOf: [{ name: p, shows: A B }], renders: { Qc: { label: B }, Qe: { label: B } } }
steps:
    - { do: setBoolean, name: h, value: false, expect: { showsOf: [{ name: p, shows: A B }], renders: { P: { label: A }, Q: { label: B }, Qc: { label: B }, Qe: { label: B } } } }
    - { do: setBoolean, name: h, value: true, expect: { showsOf: [{ name: p, shows: A B }], renders: { Qc: { label: B }, Qe: { label: B } } } }
```

```yaml case
principle: [INHERITANCE-1.12, INHERITANCE-2.4, PROPERTIES-1.1]
name: the label of a hidden point leaves out only what is hidden by its own hide, a hidden text or a reference to a hidden point, and a hidden label is no label, its text still read
doenetML: |
    <setup><label name="lh" hide>Ho <text>there</text></label></setup>
    <graph><point name="P" hide><label><text>A</text> and <m>x^2</m><text hide>gone</text></label>(1,2)</point><point name="Pc" copy="$P" hide="false"/><point name="K">(1,2)</point><point name="H" hide>(3,4)</point><point name="R" hide><label>a $K b $H c</label>(5,6)</point><point name="U"><label hide>A</label>(1,2)</point><point name="V" hide><label hide>B</label>(3,4)</point><point name="Vc" copy="$V" hide="false"/></graph>
    <p name="p">$P.label|$R.label|[$U.label][$V.label]|$lh.text</p>
expect: { showsOf: [{ name: p, shows: "A and x^2|a (1, 2) b c|[][]|Ho there" }], renders: { Pc: { label: 'A and \(x^2\)' }, U: { label: "" }, Vc: { label: "" } } }
```

---

```yaml case
name: a hidden polyline and a hidden rectangle aren't drawn, and their values are still read
doenetML: |
    <graph>
      <polyline name="c" hide vertices="(0,0) (1,0) (0,1)"/>
      <rectangle name="r" hide width="3"/>
      <point name="P">(1,1)</point>
    </graph>
    <p>$c.numVertices $r.width</p>
expect:
    shows: "[graph: point] 3 3"
```

```yaml case
name: a button that changes an input's hidden hides it and shows it again, the entry kept, through a reload
principle: [INTERACTION-1.2, SAVING-2.1]
doenetML: |
    <p name="p"><textInput name="ti" prefill="a"/></p>
    <updateValue name="h" type="boolean" target="$ti.hidden" newValue="true"><label>hide</label></updateValue><updateValue name="s" type="boolean" target="$ti.hidden" newValue="false"><label>show</label></updateValue>
    <p name="r">$ti.hidden|$ti</p>
expect: { showsOf: [{ name: p, shows: "[a]" }, { name: r, shows: false|a }] }
steps:
    - { do: typeText, name: ti, value: b, expect: { showsOf: [{ name: r, shows: false|b }] } }
    - { do: click, name: h, expect: { showsOf: [{ name: p, shows: "" }, { name: r, shows: true|b }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "" }, { name: r, shows: true|b }] } }
    - { do: click, name: s, expect: { showsOf: [{ name: p, shows: "[b]" }, { name: r, shows: false|b }] } }
    - { do: typeText, name: ti, value: c, expect: { showsOf: [{ name: p, shows: "[c]" }, { name: r, shows: false|c }] } }
expectedFailures:
    cells:
        ref: "#4771"
        reason: "the button \"can never act\", an error"
        fails:
            - 'unexpected error cells-action-never-acts at "<updateValue name=\"h\" type=\"boolean\" target=\"$ti.hidden\" newValue=\"true\"><label>hide</label></updateValue>"'
            - 'unexpected error cells-action-never-acts at "<updateValue name=\"s\" type=\"boolean\" target=\"$ti.hidden\" newValue=\"false\"><label>show</label></updateValue>"'
            - 'after step 2 (click): p shows'
            - 'after step 2 (click): r shows'
            - 'after step 3 (reload): p shows'
            - 'after step 3 (reload): r shows'
```

## How they are inherited

### INHERITANCE-1.5: an attribute on a container applies to everything inside it; a reference takes what its source writes

**Rule.** An attribute written on a container applies to everything inside it, at every level; an
item that writes its own value decides for itself. A reference takes the attribute its source
*writes*, not what the source gets from its own container; a value written on the reference
decides.

This holds for `fixed`, `fixLocation`, `disabled`, `hide`, `styleNumber`, the display settings
(`displayDigits`, `displayDecimals`, `padZeros`, …; a container's replace only the usual default,
INHERITANCE-1.8), `draggable`, and `maxNumAttempts` and
`disableAfterCorrect`, which pass to every answer inside (ANSWERS-1.4, #3221); a section's
`maxNumAttempts` also still limits its section-wide check work. A container is any tag whose
content can hold what the attribute acts on: for `disabled`, any tag that can hold an input or a
button (`<div>`, `<p>`, `<span>`, `<li>`, `<section>`, `<problem>`, `<group>`, …); a `<group>` or
`<repeat>` counts too. For a reference, the order is: written on the reference, then written on its
source, then the container the reference sits in. For the display settings of an entry of a list,
what is written on the list comes between the reference and its source: written on the entry, then
written on the list, then what its source brings (its written setting, or a tag's own digits),
then the container around the list (LISTS-1.5). So
in
`<text name="t" styleNumber="2">a</text><group styleNumber="3"><text extend="$t"/></group>` the
extend has style 2, and with no `styleNumber` on `t` it has style 3.

Two exceptions, each for a reason:
- **`fixed` and `fixLocation`:** a reference also takes what its source inherits, and `false`
  written on the reference can't undo it (INHERITANCE-1.6): a write through the reference is
  refused at the source anyway.
- **`hide`:** `hide="false"` can't unhide anything inside a hidden container: a visible thing in an
  invisible box makes no sense.

What follows from the rule for each attribute:
- A change to an item's `fixed` or `styleNumber`, by an input bound to it or by an action, is the
  item's own from then on, also where the item took it from its container: the container, and what
  else is in it, stay as they were.
- A change to a container's own `fixed` or `styleNumber` reaches everything inside that takes it from
  the container, as what is written there does.
- **`styleNumber`:** with no setting written on the item or around it, the component's own default,
  by its tag wherever it is: style 1 for what draws in a style's colors (graphical objects, a
  `<function>` among them, charts and buttons), and style 0, the page's text, for everything else.
  `styleNumber="0"` returns a component inside a styled container to the page's text. An author
  can't redefine style 0: `<styleDefinition styleNumber="0">` is an error. Style 0 draws no
  graphics, so what draws in a style's colors doesn't inherit it (a 0 around it stops there, and it
  takes style 1), and `styleNumber="0"` written on it is an error. A 0 that an action or an input
  writes to its `styleNumber` changes nothing: an action with the 0 written in it can never act, an
  error at it (ACTIONS-1.2), and one that writes what a reader enters has an info, at load
  (DIAGNOSTICS-2.9). A 0 that reaches it through a reference is judged as
  the document runs (DIAGNOSTICS-2.8): while it is 0, `styleNumber` is read as if it weren't
  written, with an info at it, at load, where a reader could make it 0 (DIAGNOSTICS-2.9), or a
  warning when the DoenetML decides the 0 (DIAGNOSTICS-2.2). A label takes its object's style,
  written or default; its own wins. In a graph, an object and its label are in the object's style.
  Outside a graph, an object drawn as text (a point's coordinates, a vector, a line's equation, an
  angle, a function's formula) is in the text color of its container's style, as a `<text>` there
  would be; its own `styleNumber`, written or default, doesn't color that text. Its `styleNumber`,
  `textColor`, `textStyleDescription` and other style properties report its own style wherever it is
  drawn: `<p><point name="P"/></p>` is drawn in the page's text color and `$P.textColor` is style
  1's. A `styleNumber` written on the object where it is drawn as text is an info, which says to
  wrap the object in `<text styleNumber="…">` to color it; a reference such as `$P` that carries its
  source's `styleNumber` is not.
- Through a reference, attribute by attribute: INHERITANCE-2.4.

A list's own attributes act on its entries as a container's do: they fill in what an entry's source
doesn't set, and never override or clear it. The display settings are the exception: for them,
what is written closest to where the value is shown wins, so what a list writes decides over what an
entry's value brings (its source's written setting, or a tag's own digits), and what is written on
the entry itself decides over the list (LISTS-1.5 item 5). To set an attribute on many components at once, write
a reference to each with the attribute on it, as a `<repeat>` of extends; a shorter form waits until
authors ask for one.

**Examples.**
| Written | Result |
|---|---|
| `<graph fixed><point name="P">(1,2)</point><point name="Q" fixed="false">(3,4)</point></graph><p>$P $Q</p>` | shows `[graph] (1, 2) (3, 4)`. Drag `P` to (5, 6): the same. Drag `Q` to (7, 8): `[graph] (1, 2) (7, 8)` |
| `<graph><group fixed><point name="P">(1,2)</point></group></graph><p>$P</p>` | shows `[graph] (1, 2)`. Drag `P` to (5, 6): the same |
| `<graph fixLocation><point name="P">(1,2)</point></graph><p>$P</p>` | shows `[graph] (1, 2)`. Drag `P` to (5, 6): the same |
| `<graph fixed><point name="P">(1,2)</point></graph><booleanInput name="b">$P.fixed</booleanInput><p>$P</p>` | shows `[graph] [true] (1, 2)`. Uncheck `b`: `[graph] [false] (1, 2)`. Drag `P` to (3, 4): `[graph] [false] (3, 4)` |
| `<div disabled><mathInput name="mi"/><mathInput name="mi2" disabled="false"/></div>` | shows `[] []`. Type `5` in `mi`: the same. Type `6` in `mi2`: `[] [6]` |
| `<section disabled><mathInput name="mi"/></section><mathInput name="mi2" extend="$mi"/>` | shows `[] []`. Type `5` in `mi2`: `[5] [5]` |
| `<text name="t" styleNumber="2">a</text><group styleNumber="3"><text name="u" extend="$t"/></group><p>$u.styleNumber</p>` | shows `a a 2` |
| `<text name="t">a</text><group styleNumber="3"><text name="u" extend="$t"/></group><p>$u.styleNumber</p>` | shows `a a 3` |
| `<p hide><text hide="false">a</text></p><p>b</p>` | shows `b` |
| `<group styleNumber="3"><text name="t">a</text><group styleNumber="4"><text name="u">b</text></group><text name="v" styleNumber="2">c</text></group><p>$t.styleNumber $u.styleNumber $v.styleNumber</p>` | shows `a b c 3 4 2` |
| `<text name="t">a</text><graph><point name="P"/></graph><p>$t.styleNumber $P.styleNumber</p>` | shows `a [graph] 0 1` |
| `<graph><point name="P" styleNumber="2"><label name="l">A</label></point><point><label name="m">B</label></point></graph><p>$l.styleNumber $m.styleNumber</p>` | shows `[graph] 2 1` |
| `<section styleNumber="0"><graph><point name="P">(1,2)<label>A</label></point></graph></section>` | draws `P` in style 1: a blue marker, and its label `A` in style 1's blue text color |
| `<graph><point name="P">(1,2)<label styleNumber="0">A</label></point></graph>` | draws `P` with a blue marker and its label `A` in the page's text color |
| `<group name="g"><text name="a" styleNumber="3">x</text><text name="b">y</text></group><collect name="c" componentType="text" from="$g" styleNumber="2"/><p>$c[1].styleNumber $c[2].styleNumber</p>` | shows `x y x, y 3 2` |
| `<list hide="false"><math hide>1</math><math>2</math></list>` | shows `2` |
| `<graph name="g"><point name="A" styleNumber="3">(1,2)</point></graph><collect name="c" componentType="point" from="$g"/><graph><repeat name="r" for="$c" valueName="P"><point name="Q" extend="$P" styleNumber="2"/></repeat></graph><p>$r[1].Q.styleNumber $A.styleNumber</p>` | shows `[graph] (1, 2) [graph] 2 3` |
| `<setup><styleDefinition styleNumber="2" textColor="green"/><styleDefinition styleNumber="3" textColor="red" backgroundColor="blue"/></setup><mathInput name="sn" prefill="1"/><p><math name="a">x</math> <math name="b" styleNumber="$sn">y</math></p>` | `$a.textColor` is `black`, `$a.backgroundColor` is `none`, and `$b.textStyleDescription` is style 1's, `blue`, until `2` is typed in `sn`: `green`; and with `3`, `red with a blue background`, `$b.backgroundColor` `blue` |

**Exceptions.** `fixed` and `fixLocation` through a reference: INHERITANCE-1.6. Each attribute
through a reference: INHERITANCE-2.4. What a style draws: INHERITANCE-1.11, and in words, INHERITANCE-1.13. Display settings and a value: INHERITANCE-1.8. Values that are
fixed unless set otherwise: INHERITANCE-2.3. Which entries of a list are drawn: LISTS-1.5.

**Why.** An author who fixes a graph, disables a section or styles a group means everything in it,
and an author who writes something on one item means that item; neither should need to know which
tags are containers inside. A reference shows its source as its author wrote it, in the
surroundings where the reference sits. One rule, with as few exceptions as possible, keeps DoenetML
easy to reason about.

**Related.** INHERITANCE-1.1, INHERITANCE-1.3, INHERITANCE-1.4, INHERITANCE-1.6, INHERITANCE-1.8,
INHERITANCE-1.11, INHERITANCE-2.4, ANSWERS-1.4, LISTS-1.5, REFERENCES-1.5.

**Status.** Known violations: #911 (a container's style doesn't color its own words:
INHERITANCE-1.13), #3214 (a container doesn't pass display settings or `draggable` down: on a
`<section>` or `<graph>` they are attributes the tag doesn't have), #3218 (in the JavaScript core, a
reference or copy of a component with no `styleNumber` written takes the source's default style, not
the container it sits in), #3221 (the JavaScript core: `maxNumAttempts` and `disableAfterCorrect`
don't pass from a container to the answers inside), #3313 (in the JavaScript core, a copy whose
`styleNumber` becomes 0 through a reference takes style 1, not its source's, and is drawn in it),
#4819 (the JavaScript core: a write to a `styleNumber` taken from the graph goes to the graph, and a
0 is taken), #2825 (no error box after a tag with an attribute in error), #5780 (the cells core: a
graphical object in a container of style 0 takes the style around that container).

**Cases.**

```yaml case
name: a fixed graph fixes its points; a point opts out
doenetML: <graph fixed><point name="P">(1,2)</point><point name="Q" fixed="false">(3,4)</point></graph><p>$P $Q</p>
expect: { shows: "[graph] (1,2) (3,4)" }
steps:
    - do: drag
      name: P
      to: [5, 6]
      expect: { shows: "[graph] (1,2) (3,4)" }
    - do: drag
      name: Q
      to: [7, 8]
      expect: { shows: "[graph] (1,2) (7,8)" }
```

```yaml case
name: a group is a container for fixed
doenetML: <graph><group fixed><point name="P">(1,2)</point></group></graph><p>$P</p><graph><point name="free">(0,0)</point></graph>
expect: { shows: "[graph] (1,2) [graph]" }
steps:
    - do: drag
      name: P
      to: [5, 6]
      expect: { shows: "[graph] (1,2) [graph]" }
    - do: drag
      name: free
      to: [1, 1]
      expect:
          renders:
              free: { coords: [1, 1] }
```

```yaml case
name: fixLocation from a graph
doenetML: <graph fixLocation><point name="P">(1,2)</point></graph><p>$P</p><graph><point name="free">(0,0)</point></graph>
expect: { shows: "[graph] (1,2) [graph]" }
steps:
    - do: drag
      name: P
      to: [5, 6]
      expect: { shows: "[graph] (1,2) [graph]" }
    - do: drag
      name: free
      to: [1, 1]
      expect:
          renders:
              free: { coords: [1, 1] }
```

```yaml case
name: a reader's change to fixed is the item's own, and beats its container
doenetML: <graph fixed><point name="P">(1,2)</point></graph><booleanInput name="b">$P.fixed</booleanInput><p>$P</p>
expect: { shows: "[graph] [true] (1,2)" }
steps:
    - do: setBoolean
      name: b
      value: false
      expect: { shows: "[graph] [false] (1,2)" }
    - do: drag
      name: P
      to: [3, 4]
      expect: { shows: "[graph] [false] (3,4)" }
```

```yaml case
name: a disabled container disables its inputs; an input opts out
doenetML: <div disabled><mathInput name="mi"/><mathInput name="mi2" disabled="false"/></div>
expect: { shows: "[] []" }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect: { shows: "[] []" }
    - do: typeMath
      name: mi2
      value: "6"
      expect: { shows: "[] [6]" }
```

```yaml case
name: a style written on a reference's source beats the container the reference sits in
doenetML: <text name="t" styleNumber="2">a</text><group styleNumber="3"><text name="u" extend="$t"/></group><p>$u.styleNumber</p>
expect: { shows: a a 2 }
```

```yaml case
name: with no style on its source, a reference takes the container it sits in
doenetML: <text name="t">a</text><group styleNumber="3"><text name="u" extend="$t"/></group><p>$u.styleNumber</p>
expect: { shows: a a 3 }
expectedFailures:
    js:
        ref: "#3218"
        reason: "the extend takes its source's default style 0, not the 3 of the group it sits in"
        fails:
            - "after the load: shows"
```

```yaml case
name: content of a hidden container can't unhide itself
doenetML: <p hide><text hide="false">a</text></p><p>b</p>
expect: { shows: b }
```

```yaml case
name: the nearest styleNumber wins
doenetML: <group styleNumber="3"><text name="t">a</text><group styleNumber="4"><text name="u">b</text></group><text name="v" styleNumber="2">c</text></group><p>$t.styleNumber $u.styleNumber $v.styleNumber</p>
expect: { shows: a b c 3 4 2 }
```

```yaml case
name: in a graph, a group's styleNumber passes through a nested group that writes none
doenetML: |
    <graph styleNumber="2"><shortDescription>g</shortDescription>
      <group styleNumber="4"><group><point name="R">(2,2)</point></group></group>
    </graph>
expect:
    renders:
        R: { style: { markerColor: "#644CD6" } }
```

```yaml case
name: with no styleNumber, text is style 0 and a graphical object style 1
doenetML: <text name="t">a</text><graph><point name="P"/></graph><p>$t.styleNumber $P.styleNumber</p>
expect: { shows: "a [graph] 0 1" }
```

```yaml case
name: a legend is style 0 by default, and takes a styleNumber written on it or on its graph
doenetML: |
    <graph><function name="f">x^2</function><legend name="g" boxed><label forObject="$f">a</label></legend><legend name="h" styleNumber="2"><label forObject="$f">a</label></legend></graph>
    <graph styleNumber="3"><function name="k">x^2</function><legend name="i"><label forObject="$k">a</label></legend></graph><p name="p">$g.styleNumber $h.styleNumber $i.styleNumber</p>
expect: { showsOf: [{ name: p, shows: "0 2 3" }] }
expectedFailures:
    cells:
        ref: "#5477"
        reason: "a legend with no styleNumber is style 1"
        fails:
            - "after the load: p shows"
```

```yaml case
name: styleNumber="0" returns text in a styled container to the page's text
doenetML: <group styleNumber="2"><text name="t" styleNumber="0">a</text></group><p>$t.styleNumber $t.textColor</p>
expect: { shows: "a 0 black" }
```

```yaml case
name: an author can't redefine style 0, the page's text
doenetML: <setup><styleDefinition styleNumber="0" textColor="red"/></setup><text name="t">a</text><p>$t.textColor</p>
expect:
    shows: "⟦⟧ a black"
    diagnostics:
        - { level: error, marks: styleNumber="0", code: doenet-e0107 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
    cells:
        ref: "#2825"
        reason: "no error box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
```

```yaml case
name: unstyled text is the page's text, in prose and in a graph
doenetML: <text name="t">a</text><graph><text name="u">b</text></graph><p>$t.styleNumber $t.textColor $u.styleNumber $u.textColor</p>
expect: { shows: "a [graph] 0 black 0 black" }
```

```yaml case
name: a label on an unstyled point takes the point's style and that style's text color
doenetML: <graph><point name="P"><label name="l">A</label></point></graph><p>$l.styleNumber $l.textColor</p>
expect: { shows: "[graph] 1 blue" }
```

```yaml case
name: a label's own styleNumber wins over its object's
doenetML: <graph><point name="P" styleNumber="2"><label name="l" styleNumber="4">A</label></point><point><label name="m" styleNumber="2">B</label></point></graph><p>$l.styleNumber $l.textColor $m.styleNumber $m.textColor</p>
expect: { shows: "[graph] 4 purple 2 red" }
```

```yaml case
name: a graphical object's default is style 1, in a graph or in prose
doenetML: <p><point name="P"/> <vector name="v"/> <line name="l"/></p><p>$P.styleNumber $v.styleNumber $l.styleNumber</p>
expect: { shows: "(0, 0) (1, 0) 0 = -y 1 1 1" }
```

```yaml case
name: a styleNumber written on an object drawn as text doesn't color it, and says so
doenetML: <p><point name="P" styleNumber="3">(1,2)</point></p><p>$P.styleNumber</p>
expect:
    shows: "(1, 2) 3"
    diagnostics:
        - { level: info, marks: styleNumber="3", code: doenet-i0067 }
```

```yaml case
name: a reference in prose to a styled object in a graph says nothing
doenetML: <graph><point name="P" styleNumber="2">(1,2)</point></graph><p>$P</p>
expect:
    shows: "[graph] (1, 2)"
    diagnostics: []
```

```yaml case
name: styleNumber="0" on a graphical object is an error, and it is drawn in style 1
doenetML: <graph><point name="P" styleNumber="0"/><circle name="c" styleNumber="0"/></graph><p>$P.styleNumber $c.styleNumber</p>
expect:
    shows: "[graph] ⟦⟧ ⟦⟧ 1 1"
    renders:
        c: { style: { lineColor: "#1f5dff", lineColorDarkMode: "#648FFF" } }
    diagnostics:
        - { level: error, marks: styleNumber="0", code: doenet-e0108 }
        - { level: error, marks: styleNumber="0", code: doenet-e0108 }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
    cells:
        ref: "#2825"
        reason: "no error box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
```

```yaml case
name: an inherited style 0 stops at a graphical object
doenetML: <section styleNumber="0"><graph><point name="P"/><text name="u" anchor="(1,1)">b</text></graph><text name="t">a</text><group styleNumber="0"><point name="Q"/></group></section><p>$P.styleNumber $t.styleNumber $u.styleNumber $Q.styleNumber</p>
expect: { shows: "[graph] a (0, 0) 1 0 0 1" }
```

```yaml case
name: a style 0 from an input is read as no styleNumber on a graphical object, with an info at load, which stays
doenetML: <mathInput name="n" prefill="0"/><graph><point name="P" styleNumber="$n"/></graph><group styleNumber="$n"><graph><point name="Q"/></graph></group><p>$P.styleNumber $Q.styleNumber</p>
expect:
    shows: "[0] [graph] [graph] 1 1"
    diagnostics:
        - { level: info, marks: styleNumber="$n", code: doenet-i0048 }
        - { level: info, marks: styleNumber="$n", code: doenet-i0048 }
steps:
    - do: typeMath
      name: n
      value: "2"
      expect:
          shows: "[2] [graph] [graph] 2 2"
    - do: typeMath
      name: n
      value: "0"
      expect:
          shows: "[0] [graph] [graph] 1 1"
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "styleNumber=\"$n\""'
    cells:
        ref: "#2983"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "styleNumber=\"$n\""'
```

```yaml case
name: a style 0 the DoenetML decides through a reference is a warning on a graphical object
doenetML: <number name="n">0</number><graph fixed><point name="P" styleNumber="$n"/></graph><number name="m">1</number><updateValue name="uv" target="$m" newValue="2" styleNumber="$n"/><p>$P.styleNumber $uv.styleNumber</p>
expect:
    shows: "0 [graph] 1 1 1"
    diagnostics:
        - { level: warning, marks: styleNumber="$n", code: doenet-i0048 }
        - { level: warning, marks: styleNumber="$n", code: doenet-i0048 }
```

```yaml case
name: a style 0 from an input falls back to the style around a graphical object, or its default, and a text takes it
doenetML: |
    <mathInput name="n" prefill="0"/>
    <graph styleNumber="3"><point name="P" styleNumber="$n">(1,2)</point></graph>
    <graph><circle name="c" styleNumber="$n"/></graph>
    <p><text name="t" styleNumber="$n">a</text></p>
    <p>$P.styleNumber $c.styleNumber $t.styleNumber</p>
expect:
    shows: "[0] [graph] [graph] a 3 1 0"
    renders:
        P: { style: { markerColor: "#a6510c" } }
        c: { style: { lineColor: "#1f5dff" } }
        t: { textColor: black }
    diagnostics:
        - { level: info, marks: styleNumber="$n" }
        - { level: info, marks: styleNumber="$n" }
        - { level: info, marks: styleNumber="$n" }
steps:
    - do: typeMath
      name: n
      value: "2"
      expect:
          shows: "[2] [graph] [graph] a 2 2 2"
          renders:
              P: { style: { markerColor: "#D4042D" } }
              c: { style: { lineColor: "#D4042D" } }
              t: { textColor: "#D4042D" }
    - do: typeMath
      name: n
      value: "0"
      expect:
          shows: "[0] [graph] [graph] a 3 1 0"
          renders:
              P: { style: { markerColor: "#a6510c" } }
              c: { style: { lineColor: "#1f5dff" } }
              t: { textColor: black }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "styleNumber=\"$n\""'
    cells:
        ref: "#2983"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "styleNumber=\"$n\""'
```

```yaml case
name: a copy whose style number becomes 0 at run time keeps its source's style
doenetML: <mathInput name="mi" prefill="0"/><graph><point name="S" styleNumber="4"/><point name="C" extend="$S" styleNumber="$mi"/></graph><p>$C.styleNumber</p>
expect:
    shows: "[0] [graph] 4"
    diagnostics:
        - { level: info, marks: styleNumber="$mi", code: doenet-i0048 }
expectedFailures:
    js:
        ref: "#3313"
        reason: "the copy takes style 1, the tag's default, not its source's 4"
        fails:
            - "after the load: shows"
    cells:
        ref: "#2983"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "styleNumber=\"$mi\""'
```

```yaml case
name: a graphical object drawn as text reports its own style's text color
doenetML: <p><point name="P"/></p><p>$P.styleNumber $P.textColor</p>
expect: { shows: "(0, 0) 1 blue" }
```

```yaml case
name: a graphical object drawn as text reports its own style, written on it or from its paragraph
doenetML: |
    <p styleNumber="4"><point name="P" styleNumber="2">(1,2)</point> <point name="Q">(3,4)</point></p>
    <p><point name="R">(5,6)</point></p>
expect:
    references:
        - { ref: $P.styleNumber, value: 2 }
        - { ref: $P.textColor, value: red }
        - { ref: $P.textStyleDescription, value: red }
        - { ref: $Q.styleNumber, value: 4 }
        - { ref: $Q.textColor, value: purple }
        - { ref: $Q.textStyleDescription, value: purple }
        - { ref: $R.styleNumber, value: 1 }
        - { ref: $R.textColor, value: blue }
        - { ref: $R.textStyleDescription, value: blue }
    diagnostics:
        - { level: info, marks: styleNumber="2" }
```

```yaml case
name: a function drawn as text is in its paragraph's text color, and its curve in a graph in its own style
doenetML: |
    <graph><function name="f">x^2</function><function name="g" styleNumber="3">x</function></graph>
    <p><function name="a">x^2</function> <function name="fr" extend="$f"/> <derivative name="d">$f</derivative> <piecewiseFunction name="pw"><function domain="(-inf,0)">x</function></piecewiseFunction> <clampFunction name="cl">$f</clampFunction></p>
    <p styleNumber="4"><function name="b">x^2</function> <function name="gr" extend="$g"/></p>
    <p><function name="e" styleNumber="2">x</function></p>
expect:
    renders:
        f: { style: { lineColor: "#1f5dff" } }
        g: { style: { lineColor: "#a6510c" } }
        a: { textColor: black }
        fr: { textColor: black }
        d: { textColor: black }
        pw: { textColor: black }
        cl: { textColor: black }
        b: { textColor: "#644CD6" }
        gr: { textColor: "#644CD6" }
        e: { textColor: black }
    references:
        - { ref: $f.styleNumber, value: 1 }
        - { ref: $g.styleNumber, value: 3 }
    diagnostics:
        - { level: info, marks: styleNumber="2" }
```

```yaml case
name: what is drawn when a style 0 around a point stops at it
doenetML: <section styleNumber="0"><graph><point name="P">(1,2)<label>A</label></point></graph></section>
expect:
    renders:
        P:
            style:
                markerColor: "#1f5dff"
                markerColorDarkMode: "#648FFF"
                labelColor: "#2963FF"
                labelColorDarkMode: "#92B4FF"
```

```yaml case
name: what is drawn for styleNumber="0" written on a point
doenetML: <graph><point name="P" styleNumber="0">(1,2)</point></graph>
expect:
    renders:
        P: { style: { markerColor: "#1f5dff", markerColorDarkMode: "#648FFF" } }
    diagnostics:
        - { level: error, marks: styleNumber="0", code: doenet-e0108 }
```

```yaml case
name: what is drawn while a style 0 from an input reaches a point, and after it changes
doenetML: <mathInput name="n" prefill="0"/><graph><point name="P" styleNumber="$n">(1,2)<label>A</label></point></graph>
expect:
    renders:
        P:
            style:
                markerColor: "#1f5dff"
                markerColorDarkMode: "#648FFF"
                labelColor: "#2963FF"
                labelColorDarkMode: "#92B4FF"
    diagnostics:
        - { level: info, marks: styleNumber="$n", code: doenet-i0048 }
steps:
    - do: typeMath
      name: n
      value: "2"
      expect:
          renders:
              P:
                  style:
                      markerColor: "#D4042D"
                      markerColorDarkMode: "#F1466A"
                      labelColor: "#D4042D"
                      labelColorDarkMode: "#FF7A7A"
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'after step 1 (typeMath): no info at "styleNumber=\"$n\""'
    cells:
        ref: "#2983"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "styleNumber=\"$n\""'
```

```yaml case
name: a point's label is drawn in the text color of the point's style
doenetML: <graph><point name="P" styleNumber="3">(1,2)<label>A</label></point></graph>
expect:
    renders:
        P:
            style:
                markerColor: "#a6510c"
                labelColor: "#BE5A0E"
                labelColorDarkMode: "#FFA94D"
```

```yaml case
name: a label with a styleNumber of its own is drawn in that style's text color, and a name used as a label in its object's
doenetML: |
    <graph>
      <point name="R">(3,4)<label styleNumber="3">C</label></point>
      <point name="S" labelIsName>(5,6)</point>
      <point name="T" styleNumber="2" labelIsName>(7,8)</point>
    </graph>
expect:
    renders:
        R: { style: { markerColor: "#1f5dff", labelColor: "#BE5A0E", labelColorDarkMode: "#FFA94D" } }
        S: { style: { labelColor: "#2963FF", labelColorDarkMode: "#92B4FF" } }
        T: { style: { labelColor: "#D4042D", labelColorDarkMode: "#FF7A7A" } }
```

```yaml case
name: a label's own styleNumber="0" draws it in the page's text color, beside a marker in style 1
doenetML: <graph><point name="P">(1,2)<label styleNumber="0">A</label></point></graph>
expect:
    renders:
        P:
            style:
                markerColor: "#1f5dff"
                labelColor: black
                labelColorDarkMode: white
```

```yaml case
name: what is drawn for a copy whose style number becomes 0 at run time
doenetML: <mathInput name="mi" prefill="0"/><graph><point name="S" styleNumber="4">(1,2)</point><point name="C" extend="$S" styleNumber="$mi"/></graph>
expect:
    renders:
        C: { style: { markerColor: "#644CD6", markerColorDarkMode: "#9F8FE8", markerStyle: diamond } }
    diagnostics:
        - { level: info, marks: styleNumber="$mi", code: doenet-i0048 }
expectedFailures:
    js:
        ref: "#3313"
        reason: "the copy is drawn in style 1, the tag's default, not its source's 4"
        fails:
            - "after the load: renders C: style.markerColor"
            - "after the load: renders C: style.markerColorDarkMode"
            - "after the load: renders C: style.markerStyle"
    cells:
        ref: "#2983"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "styleNumber=\"$mi\""'
```

```yaml case
name: a label takes its object's style
doenetML: <graph><point name="P" styleNumber="2"><label name="l">A</label></point><point><label name="m">B</label></point></graph><p>$l.styleNumber $m.styleNumber</p>
expect: { shows: "[graph] 2 1" }
```

```yaml case
name: a list's styleNumber fills in what an entry's source doesn't set
doenetML: <group name="g"><text name="a" styleNumber="3">x</text><text name="b">y</text></group><collect name="c" componentType="text" from="$g" styleNumber="2"/><p>$c[1].styleNumber $c[2].styleNumber</p>
expect: { shows: "x y x, y 3 2" }
```

```yaml case
name: a list's hide="false" doesn't unhide an entry
doenetML: <list hide="false"><math hide>1</math><math>2</math></list>
expect: { shows: "2" }
```

```yaml case
name: a repeat of extends sets an attribute on many components
doenetML: <graph name="g"><point name="A" styleNumber="3">(1,2)</point></graph><collect name="c" componentType="point" from="$g"/><graph><repeat name="r" for="$c" valueName="P"><point name="Q" extend="$P" styleNumber="2"/></repeat></graph><p>$r[1].Q.styleNumber $A.styleNumber</p>
expect: { shows: "[graph] (1,2) [graph] 2 3" }
```

```yaml case
name: a point drawn as text reports the text and background colors of a style defined in setup, and of a styleNumber that changes
doenetML: |
    <setup><styleDefinition styleNumber="3" textColor="red" backgroundColor="blue"/></setup>
    <mathInput name="sn" prefill="1"/>
    <p><point name="P" styleNumber="$sn">(2,2)</point></p>
expect:
    references:
        - { ref: $P.textColor, value: blue }
        - { ref: $P.backgroundColor, value: none }
        - { ref: $P.textStyleDescription, value: blue }
    diagnostics:
        - { level: info, marks: 'styleNumber="$sn"' }
steps:
    - do: typeMath
      name: sn
      value: "3"
      expect:
          references:
              - { ref: $P.textColor, value: red }
              - { ref: $P.backgroundColor, value: blue }
              - { ref: $P.textStyleDescription, value: red with a blue background }
          diagnostics:
              - { level: info, marks: 'styleNumber="$sn"' }
```

```yaml case
name: a vector drawn as text reports the text and background colors of its style, one defined in setup, and of a styleNumber that changes
doenetML: |
    <setup>
      <styleDefinition styleNumber="2" textColor="green"/>
      <styleDefinition styleNumber="3" textColor="red" backgroundColor="blue"/>
    </setup>
    <mathInput name="sn" prefill="1"/>
    <p><vector name="a">(1,1)</vector> <vector name="b" styleNumber="2">(1,-1)</vector> <vector name="c" styleNumber="$sn">(-1,1)</vector></p>
expect:
    references:
        - { ref: $a.textColor, value: blue }
        - { ref: $a.backgroundColor, value: none }
        - { ref: $a.textStyleDescription, value: blue }
        - { ref: $b.textColor, value: green }
        - { ref: $b.backgroundColor, value: none }
        - { ref: $b.textStyleDescription, value: green }
        - { ref: $c.textColor, value: blue }
        - { ref: $c.backgroundColor, value: none }
        - { ref: $c.textStyleDescription, value: blue }
    diagnostics:
        - { level: info, marks: 'styleNumber="2"' }
        - { level: info, marks: 'styleNumber="$sn"' }
steps:
    - do: typeMath
      name: sn
      value: "2"
      expect:
          references:
              - { ref: $c.textColor, value: green }
              - { ref: $c.backgroundColor, value: none }
              - { ref: $c.textStyleDescription, value: green }
          diagnostics:
              - { level: info, marks: 'styleNumber="2"' }
              - { level: info, marks: 'styleNumber="$sn"' }
    - do: typeMath
      name: sn
      value: "3"
      expect:
          references:
              - { ref: $c.textColor, value: red }
              - { ref: $c.backgroundColor, value: blue }
              - { ref: $c.textStyleDescription, value: red with a blue background }
          diagnostics:
              - { level: info, marks: 'styleNumber="2"' }
              - { level: info, marks: 'styleNumber="$sn"' }
```

```yaml case
name: a math reports the text color of its style, one defined in setup, and of a styleNumber that changes
doenetML: |
    <setup><styleDefinition styleNumber="2" textColor="green"/><styleDefinition styleNumber="3" textColor="red" backgroundColor="blue"/></setup>
    <mathInput name="sn" prefill="1"/>
    <p><math name="a">x</math>|<math name="b" styleNumber="$sn">y</math></p>
expect:
    shows: "[1] x|y"
    references:
        - { ref: $a.textColor, value: black }
        - { ref: $a.backgroundColor, value: none }
        - { ref: $b.textStyleDescription, value: blue }
    diagnostics:
        - { level: info, marks: 'styleNumber="$sn"' }
steps:
    - do: typeMath
      name: sn
      value: "2"
      expect:
          shows: "[2] x|y"
          references:
              - { ref: $a.textColor, value: black }
              - { ref: $b.textColor, value: green }
              - { ref: $b.textStyleDescription, value: green }
    - do: typeMath
      name: sn
      value: "3"
      expect:
          shows: "[3] x|y"
          references:
              - { ref: $b.textColor, value: red }
              - { ref: $b.backgroundColor, value: blue }
              - { ref: $b.textStyleDescription, value: red with a blue background }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "styleNumber=\"$sn\""'
    cells:
        ref: "#2983"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "styleNumber=\"$sn\""'
```

```yaml case
name: an m, an me and an md report the text color of their style, and of a styleNumber that changes
doenetML: |
    <setup><styleDefinition styleNumber="2" textColor="green"/><styleDefinition styleNumber="3" textColor="red" backgroundColor="blue"/></setup>
    <mathInput name="sn" prefill="1"/>
    <p><m name="a">x</m>|<m name="b" styleNumber="2">y</m>|<m name="c" styleNumber="$sn">z</m></p>
    <me name="e0">u</me><me name="e2" styleNumber="2">s</me><me name="e" styleNumber="$sn">v</me>
    <md name="d0"><mrow>w</mrow></md><md name="d2" styleNumber="2"><mrow>r</mrow></md><md name="d" styleNumber="$sn"><mrow>t</mrow></md>
expect:
    shows: "[1] x|y|z usv \\notag w\\notag r\\notag t"
    references:
        - { ref: $a.textColor, value: black }
        - { ref: $a.backgroundColor, value: none }
        - { ref: $a.textStyleDescription, value: black }
        - { ref: $b.textColor, value: green }
        - { ref: $b.textStyleDescription, value: green }
        - { ref: $c.textStyleDescription, value: blue }
        - { ref: $e0.textColor, value: black }
        - { ref: $e0.backgroundColor, value: none }
        - { ref: $e0.textStyleDescription, value: black }
        - { ref: $d0.textColor, value: black }
        - { ref: $d0.backgroundColor, value: none }
        - { ref: $d0.textStyleDescription, value: black }
        - { ref: $e2.textColor, value: green }
        - { ref: $e2.backgroundColor, value: none }
        - { ref: $e2.textStyleDescription, value: green }
        - { ref: $d2.textColor, value: green }
        - { ref: $d2.backgroundColor, value: none }
        - { ref: $d2.textStyleDescription, value: green }
        - { ref: $e.textColor, value: blue }
        - { ref: $e.backgroundColor, value: none }
        - { ref: $e.textStyleDescription, value: blue }
        - { ref: $d.textColor, value: blue }
        - { ref: $d.backgroundColor, value: none }
        - { ref: $d.textStyleDescription, value: blue }
    diagnostics:
        - { level: info, marks: 'styleNumber="$sn"' }
        - { level: info, marks: 'styleNumber="$sn"' }
        - { level: info, marks: 'styleNumber="$sn"' }
steps:
    - do: typeMath
      name: sn
      value: "2"
      expect:
          references:
              - { ref: $a.textColor, value: black }
              - { ref: $c.textColor, value: green }
              - { ref: $e0.textColor, value: black }
              - { ref: $e0.backgroundColor, value: none }
              - { ref: $e0.textStyleDescription, value: black }
              - { ref: $d0.textColor, value: black }
              - { ref: $d0.backgroundColor, value: none }
              - { ref: $d0.textStyleDescription, value: black }
              - { ref: $e2.textColor, value: green }
              - { ref: $e2.backgroundColor, value: none }
              - { ref: $e2.textStyleDescription, value: green }
              - { ref: $d2.textColor, value: green }
              - { ref: $d2.backgroundColor, value: none }
              - { ref: $d2.textStyleDescription, value: green }
              - { ref: $e.textColor, value: green }
              - { ref: $e.backgroundColor, value: none }
              - { ref: $e.textStyleDescription, value: green }
              - { ref: $d.textColor, value: green }
              - { ref: $d.backgroundColor, value: none }
              - { ref: $d.textStyleDescription, value: green }
    - do: typeMath
      name: sn
      value: "3"
      expect:
          references:
              - { ref: $c.textColor, value: red }
              - { ref: $c.backgroundColor, value: blue }
              - { ref: $c.textStyleDescription, value: red with a blue background }
              - { ref: $e0.textColor, value: black }
              - { ref: $e0.backgroundColor, value: none }
              - { ref: $e0.textStyleDescription, value: black }
              - { ref: $d0.textColor, value: black }
              - { ref: $d0.backgroundColor, value: none }
              - { ref: $d0.textStyleDescription, value: black }
              - { ref: $e2.textColor, value: green }
              - { ref: $e2.backgroundColor, value: none }
              - { ref: $e2.textStyleDescription, value: green }
              - { ref: $d2.textColor, value: green }
              - { ref: $d2.backgroundColor, value: none }
              - { ref: $d2.textStyleDescription, value: green }
              - { ref: $e.textColor, value: red }
              - { ref: $e.backgroundColor, value: blue }
              - { ref: $e.textStyleDescription, value: red with a blue background }
              - { ref: $d.textColor, value: red }
              - { ref: $d.backgroundColor, value: blue }
              - { ref: $d.textStyleDescription, value: red with a blue background }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "styleNumber=\"$sn\""'
    cells:
        ref: "#2983"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "styleNumber=\"$sn\""'
```

```yaml case
name: a text reports the text color of its style, one defined in setup, and of a styleNumber that changes
doenetML: |
    <setup><styleDefinition styleNumber="2" textColor="green"/><styleDefinition styleNumber="3" textColor="red" backgroundColor="blue"/></setup>
    <mathInput name="sn" prefill="1"/>
    <p><text name="a">One</text>|<text name="f" styleNumber="2">Two</text>|<text name="b" styleNumber="$sn">Three</text></p>
expect:
    shows: "[1] One|Two|Three"
    references:
        - { ref: $a.textColor, value: black }
        - { ref: $a.backgroundColor, value: none }
        - { ref: $a.textStyleDescription, value: black }
        - { ref: $f.textColor, value: green }
        - { ref: $f.backgroundColor, value: none }
        - { ref: $f.textStyleDescription, value: green }
        - { ref: $b.textColor, value: blue }
        - { ref: $b.backgroundColor, value: none }
        - { ref: $b.textStyleDescription, value: blue }
    diagnostics:
        - { level: info, marks: 'styleNumber="$sn"' }
steps:
    - do: typeMath
      name: sn
      value: "2"
      expect:
          references:
              - { ref: $a.textColor, value: black }
              - { ref: $a.backgroundColor, value: none }
              - { ref: $a.textStyleDescription, value: black }
              - { ref: $f.textColor, value: green }
              - { ref: $f.backgroundColor, value: none }
              - { ref: $f.textStyleDescription, value: green }
              - { ref: $b.textColor, value: green }
              - { ref: $b.backgroundColor, value: none }
              - { ref: $b.textStyleDescription, value: green }
    - do: typeMath
      name: sn
      value: "3"
      expect:
          references:
              - { ref: $a.textColor, value: black }
              - { ref: $a.backgroundColor, value: none }
              - { ref: $a.textStyleDescription, value: black }
              - { ref: $f.textColor, value: green }
              - { ref: $f.backgroundColor, value: none }
              - { ref: $f.textStyleDescription, value: green }
              - { ref: $b.textColor, value: red }
              - { ref: $b.backgroundColor, value: blue }
              - { ref: $b.textStyleDescription, value: red with a blue background }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "styleNumber=\"$sn\""'
    cells:
        ref: "#2983"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "styleNumber=\"$sn\""'
```

```yaml case
principle: REFERENCES-1.9
name: fixed written on a group's extend fixes what it shows; the source still moves it
doenetML: |
    <graph><group name="g"><point name="A">(1,2)</point></group></graph>
    <graph><group extend="$g" fixed name="g2"/></graph>
expect:
    shows: "[graph: point] [graph: point]"
    renders:
        A: { coords: [1, 2], movable: true }
        g2.A: { coords: [1, 2], movable: false }
    references:
        - { ref: $g.fixed, value: false }
        - { ref: $A.fixed, value: false }
        - { ref: $g2.fixed, value: true }
        - { ref: $g2.A.fixed, value: true }
steps:
    - do: drag
      name: g2.A
      to: [5, 6]
      expect:
          renders:
              A: { coords: [1, 2] }
              g2.A: { coords: [1, 2] }
    - do: drag
      name: A
      to: [3, 4]
      expect:
          renders:
              A: { coords: [3, 4] }
              g2.A: { coords: [3, 4] }
```

```yaml case
name: hide on a repeat hides every iteration, which still follow the for, and one hidden from the load shows them as they are then
doenetML: |
    <booleanInput name="h"/><booleanInput name="h2" prefill="true"/><mathInput name="n" prefill="2"/>
    <setup><sequence name="s" length="$n"/></setup>
    <p>r: <repeat hide="$h" for="$s" valueName="a">hi$a</repeat></p>
    <p>q: <repeat hide="$h2" for="$s" valueName="a">ho$a</repeat></p>
expect: { shows: "[false] [true] [2] r: hi1, hi2 q:", diagnostics: [{ level: info, marks: 'length="$n"' }] }
steps:
    - { do: setBoolean, name: h, value: true, expect: { shows: "[true] [true] [2] r: q:" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[true] [true] [3] r: q:" } }
    - { do: setBoolean, name: h, value: false, expect: { shows: "[false] [true] [3] r: hi1, hi2, hi3 q:" } }
    - { do: setBoolean, name: h2, value: false, expect: { shows: "[false] [false] [3] r: hi1, hi2, hi3 q: ho1, ho2, ho3" } }
    - { do: setBoolean, name: h2, value: true, expect: { shows: "[false] [true] [3] r: hi1, hi2, hi3 q:" } }
    - { do: typeMath, name: n, value: "1", expect: { shows: "[false] [true] [1] r: hi1 q:" } }
    - { do: setBoolean, name: h2, value: false, expect: { shows: "[false] [false] [1] r: hi1 q: ho1" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: fixed on a tabular, a row or a cell fixes the inputs inside
principle: INHERITANCE-1.1
doenetML: |
    <tabular fixed><row><cell><mathInput name="mi" prefill="1"/></cell></row></tabular>
    <tabular><row fixed><cell><mathInput name="mj" prefill="2"/></cell></row></tabular>
    <tabular><row><cell fixed><mathInput name="mk" prefill="3"/></cell></row></tabular>
    <mathInput name="free" prefill="4"/>
expect: { shows: "[1] [2] [3] [4]" }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { shows: "[1] [2] [3] [4]" } }
    - { do: typeMath, name: mj, value: "5", expect: { shows: "[1] [2] [3] [4]" } }
    - { do: typeMath, name: mk, value: "5", expect: { shows: "[1] [2] [3] [4]" } }
    - { do: typeMath, name: free, value: "5", expect: { shows: "[1] [2] [3] [5]" } }
```

```yaml case
name: disabled on a tabular, a row or a cell disables the inputs inside
principle: INHERITANCE-1.4
doenetML: |
    <tabular disabled><row><cell><mathInput name="mi" prefill="1"/></cell></row></tabular>
    <tabular><row disabled><cell><mathInput name="mj" prefill="2"/></cell></row></tabular>
    <tabular><row><cell disabled><mathInput name="mk" prefill="3"/></cell></row></tabular>
    <mathInput name="free" prefill="4"/>
expect: { shows: "[1] [2] [3] [4]" }
steps:
    - { do: typeMath, name: mi, value: "5", expect: { shows: "[1] [2] [3] [4]" } }
    - { do: typeMath, name: mj, value: "5", expect: { shows: "[1] [2] [3] [4]" } }
    - { do: typeMath, name: mk, value: "5", expect: { shows: "[1] [2] [3] [4]" } }
    - { do: typeMath, name: free, value: "5", expect: { shows: "[1] [2] [3] [5]" } }
```

```yaml case
name: fixed and fixLocation of a point are its extend's, and those of a tag made from its coordinate
doenetML: |
    <setup><point fixed fixLocation name="P">(1,2)</point><point fixed name="F">(1,2)</point><point fixLocation name="L">(1,2)</point></setup>
    <p><point extend="$P" name="P2"/> <math extend="$P.x" name="Px"/> <point extend="$F" name="F2"/> <math extend="$F.x" name="Fx"/> <point extend="$L" name="L2"/> <math extend="$L.x" name="Lx"/></p>
    <p name="q">$P.fixed $P2.fixed $Px.fixed|$P.fixLocation $P2.fixLocation $Px.fixLocation</p>
    <p name="f">$F.fixed $F2.fixed $Fx.fixed|$F.fixLocation $F2.fixLocation $Fx.fixLocation</p>
    <p name="l">$L.fixed $L2.fixed $Lx.fixed|$L.fixLocation $L2.fixLocation $Lx.fixLocation</p>
expect: { showsOf: [{ name: q, shows: "true true true|true true true" }, { name: f, shows: "true true true|false false false" }, { name: l, shows: "false false false|true true true" }] }
```

```yaml case
name: a math written fixed="false" in a fixed paragraph is not fixed in the paragraph's extend or copy either, and one beside it is
principle: INHERITANCE-1.7
doenetML: |
    <p name="p" fixed><math name="inner" fixed="false">y</math> <math name="other">z</math></p> <p extend="$p" name="q"/> <p copy="$p" name="r"/>
    <p name="v">$p.fixed $p.inner.fixed $p.other.fixed|$q.fixed $q.inner.fixed $q.other.fixed|$r.fixed $r.inner.fixed $r.other.fixed</p>
expect: { showsOf: [{ name: v, shows: "true false true|true false true|true false true" }] }
```

```yaml case
name: an action on the styleNumber a circle takes from its graph changes the circle alone, and one on the graph's changes what takes it from there
principle: ACTIONS-1.2
doenetML: |
    <graph name="g" styleNumber="3"><circle name="c"/><point name="P"/><point name="Q" styleNumber="5"/></graph>
    <p name="p">$g.styleNumber $c.styleNumber $P.styleNumber $Q.styleNumber</p>
    <updateValue name="uc" target="$c.styleNumber" newValue="2"/><updateValue name="ug" target="$g.styleNumber" newValue="4"/>
expect: { showsOf: [{ name: p, shows: "3 3 3 5" }] }
steps:
    - { do: click, name: uc, expect: { showsOf: [{ name: p, shows: "3 2 3 5" }] } }
    - { do: click, name: ug, expect: { showsOf: [{ name: p, shows: "4 2 4 5" }] } }
expectedFailures:
    js:
        ref: "#4819"
        reason: "a write to a styleNumber taken from the graph goes to the graph"
        fails:
            - "after step 1 (click): p shows"
            - "after step 2 (click): p shows"
```

```yaml case
name: an action that frees a fixed graph frees what takes its fixed from it
principle: ACTIONS-1.2
doenetML: |
    <graph name="g" fixed><point name="P">(1,2)</point><point name="Q" fixed>(3,4)</point></graph>
    <p name="p">$P.fixed $Q.fixed</p><updateValue name="u" target="$g.fixed" newValue="false"/>
expect: { showsOf: [{ name: p, shows: "true true" }] }
steps:
    - { do: drag, name: P, to: [5, 6], expect: { renders: { P: { coords: [1, 2] } } } }
    - { do: click, name: u, expect: { showsOf: [{ name: p, shows: "false true" }] } }
    - { do: drag, name: P, to: [5, 6], expect: { renders: { P: { coords: [5, 6] } } } }
    - { do: drag, name: Q, to: [5, 6], expect: { renders: { Q: { coords: [3, 4] } } } }
```

```yaml case
name: a 0 typed into an input bound to the styleNumber of a graphical object changes nothing
principle: INTERACTION-1.1
doenetML: |
    <graph><point name="P" styleNumber="3"/><point name="Q"/></graph><p name="p">$P.styleNumber $Q.styleNumber</p>
    <mathInput name="ip" bindValueTo="$P.styleNumber"/><mathInput name="iq" bindValueTo="$Q.styleNumber"/>
expect: { showsOf: [{ name: p, shows: "3 1" }] }
steps:
    - { do: typeMath, name: ip, value: "0", expect: { showsOf: [{ name: p, shows: "3 1" }, { name: ip, shows: "[3]" }] } }
    - { do: typeMath, name: iq, value: "0", expect: { showsOf: [{ name: p, shows: "3 1" }, { name: iq, shows: "[1]" }] } }
    - { do: typeMath, name: ip, value: "2", expect: { showsOf: [{ name: p, shows: "2 1" }] } }
expectedFailures:
    js:
        ref: "#4819"
        reason: "the 0 is taken, and gives the default or 0"
        fails:
            - "after step 1 (typeMath): p shows"
            - "after step 1 (typeMath): ip shows"
            - 'unexpected warning doenet-i0048 at "styleNumber=\"3\""'
            - "after step 2 (typeMath): p shows"
            - "after step 2 (typeMath): iq shows"
            - "after step 3 (typeMath): p shows"
```

```yaml case
name: a button that writes 0 to the styleNumber of a graphical object is an error at the button; one that writes what a reader enters has an info, and a 0 changes nothing
principle: [ACTIONS-1.2, DIAGNOSTICS-2.9]
doenetML: |
    <graph><point name="P" styleNumber="2">(1,2)</point></graph><text name="t" styleNumber="2">a</text><mathInput name="mi" prefill="3"/>
    <updateValue name="u" target="$P.styleNumber" newValue="0"/><updateValue name="v" target="$P.styleNumber" newValue="$mi"/><updateValue name="w" target="$t.styleNumber" newValue="0"/>
    <p name="p">$P.styleNumber $t.styleNumber</p>
expect:
    showsOf: [{ name: p, shows: "2 2" }]
    diagnostics:
        - { level: error, marks: <updateValue name="u" target="$P.styleNumber" newValue="0"/> }
        - { level: info, marks: <updateValue name="v" target="$P.styleNumber" newValue="$mi"/> }
steps:
    - { do: click, name: w, expect: { showsOf: [{ name: p, shows: "2 0" }] } }
    - { do: click, name: v, expect: { showsOf: [{ name: p, shows: "3 0" }] } }
    - { do: typeMath, name: mi, value: "0", expect: {} }
    - { do: click, name: v, expect: { showsOf: [{ name: p, shows: "3 0" }] } }
expectedFailures:
    js:
        ref: "#4120, #4819, #3949"
        reason: "no error at the button that writes 0, no info at the one a reader can make write it, and a 0 makes the style 1, with a warning, instead of changing nothing"
        fails:
            - 'no error at "<updateValue name=\"u\" target=\"$P.styleNumber\" newValue=\"0\"/>"'
            - 'no info at "<updateValue name=\"v\" target=\"$P.styleNumber\" newValue=\"$mi\"/>"'
            - 'after step 4 (click): p shows'
            - 'after step 4 (click): unexpected warning doenet-i0048 at "styleNumber=\"2\""'
    cells:
        ref: "#4120, #5179"
        reason: "no error at the button that writes 0, and no info at load at the one a reader can make write it"
        fails:
            - 'no error at "<updateValue name=\"u\" target=\"$P.styleNumber\" newValue=\"0\"/>"'
            - 'no info at "<updateValue name=\"v\" target=\"$P.styleNumber\" newValue=\"$mi\"/>"'
```

```yaml case
name: a change to a graph's fixed holds and frees the point that writes none, and a change to a point's own is kept whatever the graph's becomes
principle: INHERITANCE-1.1
doenetML: |
    <graph name="g"><point name="A">(1,2)</point><point name="B" fixed="false">(3,4)</point><point name="C" fixed>(5,6)</point></graph>
    <booleanInput name="bg" bindValueTo="$g.fixed"/><booleanInput name="ba" bindValueTo="$A.fixed"/><booleanInput name="bb" bindValueTo="$B.fixed"/>
    <p name="p">$g.fixed|$A.fixed $B.fixed $C.fixed|$A $B $C</p>
expect: { showsOf: [{ name: p, shows: "false|false false true|(1,2) (3,4) (5,6)" }] }
steps:
    - { do: drag, name: A, to: [2, 2], expect: { showsOf: [{ name: p, shows: "false|false false true|(2,2) (3,4) (5,6)" }] } }
    - { do: drag, name: C, to: [2, 2], expect: { showsOf: [{ name: p, shows: "false|false false true|(2,2) (3,4) (5,6)" }] } }
    - { do: setBoolean, name: bg, value: true, expect: { showsOf: [{ name: p, shows: "true|true false true|(2,2) (3,4) (5,6)" }] } }
    - { do: drag, name: A, to: [9, 9], expect: { showsOf: [{ name: p, shows: "true|true false true|(2,2) (3,4) (5,6)" }] } }
    - { do: drag, name: B, to: [8, 8], expect: { showsOf: [{ name: p, shows: "true|true false true|(2,2) (8,8) (5,6)" }] } }
    - { do: setBoolean, name: ba, value: false, expect: { showsOf: [{ name: p, shows: "true|false false true|(2,2) (8,8) (5,6)" }] } }
    - { do: setBoolean, name: bb, value: true, expect: { showsOf: [{ name: p, shows: "true|false true true|(2,2) (8,8) (5,6)" }] } }
    - { do: drag, name: A, to: [7, 7], expect: { showsOf: [{ name: p, shows: "true|false true true|(7,7) (8,8) (5,6)" }] } }
    - { do: drag, name: B, to: [1, 1], expect: { showsOf: [{ name: p, shows: "true|false true true|(7,7) (8,8) (5,6)" }] } }
    - { do: setBoolean, name: bg, value: false, expect: { showsOf: [{ name: p, shows: "false|false true true|(7,7) (8,8) (5,6)" }] } }
```

```yaml case
name: the title colors a cascade writes, or the section around it, are those of the boxed steps in it
principle: answer.hand-graded
doenetML: |
    <cascade notStartedColor="orange" inProgressColor="yellow" completedColor="blue"><section name="s" boxed><answer name="a">1</answer><answer name="b">2</answer></section><section name="t" boxed><answer>3</answer></section></cascade>
    <section notStartedColor="pink" inProgressColor="cyan" completedColor="gray"><cascade><section name="u" boxed><answer name="c">1</answer><answer name="d">2</answer></section></cascade></section>
expect: { renders: { s: { titleColor: orange }, t: { titleColor: orange }, u: { titleColor: pink } } }
steps:
    - { do: typeMath, name: a, value: "1", expect: {} }
    - { do: submit, name: a, expect: { renders: { s: { titleColor: yellow } } } }
    - { do: typeMath, name: b, value: "2", expect: {} }
    - { do: submit, name: b, expect: { renders: { s: { titleColor: blue }, t: { titleColor: orange } } } }
    - { do: typeMath, name: c, value: "1", expect: {} }
    - { do: submit, name: c, expect: { renders: { u: { titleColor: cyan } } } }
    - { do: typeMath, name: d, value: "2", expect: {} }
    - { do: submit, name: d, expect: { renders: { u: { titleColor: gray } } } }
expectedFailures:
    cells:
        ref: "#4217"
        reason: "the title keeps the default colors"
        fails:
            - "after the load: renders s: titleColor"
            - "after the load: renders t: titleColor"
            - "after the load: renders u: titleColor"
            - "after step 2 (submit): renders s: titleColor"
            - "after step 4 (submit): renders s: titleColor"
            - "after step 4 (submit): renders t: titleColor"
            - "after step 6 (submit): renders u: titleColor"
            - "after step 8 (submit): renders u: titleColor"
```

```yaml case
name: completedColorRequiresCredit on a cascade keeps a hand-graded step's title from its completed color, and holds back no step
principle: [answer.hand-graded, cascade.steps]
doenetML: |
    <cascade name="c" completedColorRequiresCredit><section name="s" boxed completedColor="blue" inProgressColor="cyan" notStartedColor="beige"><answer name="a">1</answer><answer name="z" weight="0">2</answer></section>
    <section name="t" boxed completedColor="blue" inProgressColor="cyan" notStartedColor="beige"><answer name="h" handGraded type="text"/></section><section><p name="q">next</p></section></cascade><p name="p">$c.numCompleted</p>
expect: { showsOf: [{ name: p, shows: "0" }], renders: { s: { titleColor: beige }, t: { titleColor: beige } } }
steps:
    - { do: typeMath, name: a, value: "1", expect: {} }
    - { do: submit, name: a, expect: { showsOf: [{ name: p, shows: "1" }], renders: { s: { titleColor: blue } } } }
    - { do: typeText, name: h, value: because, expect: {} }
    - { do: submit, name: h, expect: { showsOf: [{ name: p, shows: "3" }, { name: q, shows: next }], renders: { t: { titleColor: beige } } } }
```

```yaml case
name: a style 0 on a group, a graph or a paragraph inside a styled container stops at a graphical object, which takes style 1, not the style around the 0
doenetML: |
    <div styleNumber="2"><p><group styleNumber="0"><point name="P"/> <text name="t">a</text></group></p><graph styleNumber="0"><point name="Q"/></graph><p styleNumber="0"><point name="R"/></p><p><group><point name="S"/></group></p></div>
    <p name="p">$P.styleNumber $t.styleNumber $Q.styleNumber $R.styleNumber $S.styleNumber</p>
expect: { showsOf: [{ name: p, shows: "1 0 1 1 2" }] }
expectedFailures:
    cells:
        ref: "#5780"
        reason: "it takes the style around the 0"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a label that appears as its text is typed is drawn in its object's style, and one whose styleNumber follows an input is drawn again in the new style
doenetML: |
    <textInput name="ti"/><mathInput name="mi" prefill="3"/>
    <graph><point name="Q" styleNumber="2"><label>$ti</label></point><point name="R"><label styleNumber="$mi">R</label></point></graph>
expect:
    renders:
        Q: { label: "", style: { markerColor: "#D4042D" } }
        R: { style: { markerColor: "#1f5dff", labelColor: "#BE5A0E" } }
    diagnostics: [{ level: info, marks: 'styleNumber="$mi"' }]
steps:
    - { do: typeText, name: ti, value: hi, expect: { renders: { Q: { label: hi, style: { markerColor: "#D4042D", labelColor: "#D4042D", labelColorDarkMode: "#FF7A7A" } } } } }
    - { do: typeMath, name: mi, value: "2", expect: { renders: { R: { style: { markerColor: "#1f5dff", labelColor: "#D4042D" } } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something unusable, and nothing says so at load"
        fails:
            - 'no info at "styleNumber=\"$mi\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "styleNumber=\"$mi\""'
```

### INHERITANCE-1.11: a graphical object is drawn in its style; a style attribute written on it overrides the style's

**Rule.** A graphical object in a graph is drawn in its style, the one its `styleNumber` selects
(INHERITANCE-1.5: written on it or around it, style 1 by default): the colors, in the light and
the dark theme, the shapes, sizes, widths and opacity that style gives each part the object draws,
such as a point's marker or a line's stroke. Its label is drawn in the style's text color
(INHERITANCE-1.5), or, with `applyStyleToLabel`, in the color the object is drawn in. A
`<styleDefinition>` in a `<setup>` changes what a style draws, for every object in that style. A
style number no style is defined for is drawn in the default style, style 1's look in the `default`
palette; a style number that changes redraws the object in its new style. A `styleNumber` that isn't
whole is rounded to the nearest (ATTRIBUTES-1.1), and a negative one is an error at the attribute,
read as not written (DIAGNOSTICS-2.8). A style attribute written on the object (a point's
`markerStyle`, `markerSize`, `markerFilled`, a line's `lineWidth`, `lineStyle`) overrides its
style's, for that object alone. Colors, and the opacity of a line or a marker, are set by a style
only: written on an object, they are attributes it doesn't have (DIAGNOSTICS-2.8). Which parts an
object draws, and so which style attributes it has, is its own tag's.

**Examples.**
| Written | Result |
|---|---|
| `<graph><point name="P">(1,2)</point></graph>` | draws `P` in style 1: a filled blue circle, of size 5 |
| `<graph><point name="P" styleNumber="2">(1,2)<label>A</label></point></graph>` | draws `P` in style 2: a filled red square, its label `A` in style 2's text color |
| `<setup><styleDefinition styleNumber="5" markerColor="green" markerStyle="triangle" markerSize="9"/></setup><graph><point name="P" styleNumber="5">(1,2)</point><point name="Q" styleNumber="5" markerStyle="diamond" markerSize="8">(3,4)</point></graph>` | draws `P` as a green triangle of size 9, and `Q` as a green diamond of size 8 |
| `<graph><point name="P" styleNumber="2" applyStyleToLabel>(1,2)<label>A</label></point></graph>` | draws `P`'s label `A` in its marker's red |

**Exceptions.** Which style an object has, style 0 included, and how an object drawn as text is
colored: INHERITANCE-1.5.

**Related.** INHERITANCE-1.5, INHERITANCE-2.4.

**Status.** Known violations: #3314 (a negative `styleNumber` is no error, and the object is drawn
in the default style, not the one it would have with none written).

**Cases.**

```yaml case
name: a point is drawn in style 1 by default
principle: INHERITANCE-1.5
doenetML: <graph><point name="P">(1,2)</point></graph>
expect:
    renders:
        P:
            style:
                markerColor: "#1f5dff"
                markerColorDarkMode: "#648FFF"
                markerStyle: circle
                markerSize: 5
                filled: true
                markerOpacity: 0.7
```

```yaml case
name: a point with styleNumber="2" is drawn in style 2, its label in the style's text color
doenetML: <graph><point name="P" styleNumber="2">(1,2)<label>A</label></point></graph>
expect:
    renders:
        P:
            style:
                markerColor: "#D4042D"
                markerColorDarkMode: "#F1466A"
                markerStyle: square
                filled: true
                labelColor: "#D4042D"
                labelColorDarkMode: "#FF7A7A"
```

```yaml case
name: a style definition changes what a style draws, and an attribute written on the object overrides it
doenetML: |
    <setup><styleDefinition styleNumber="5" markerColor="green" markerStyle="triangle" markerSize="9"/></setup>
    <graph>
      <point name="P" styleNumber="5">(1,2)</point>
      <point name="Q" styleNumber="5" markerStyle="diamond" markerSize="8">(3,4)</point>
    </graph>
expect:
    renders:
        P: { style: { markerColor: green, markerStyle: triangle, markerSize: 9, filled: true } }
        Q: { style: { markerColor: green, markerStyle: diamond, markerSize: 8 } }
```

```yaml case
name: with applyStyleToLabel, the label is drawn in the marker's color
doenetML: <graph><point name="P" styleNumber="2" applyStyleToLabel>(1,2)<label>A</label></point></graph>
expect:
    renders:
        P:
            label: A
            style: { markerColor: "#D4042D", labelColor: "#D4042D", labelColorDarkMode: "#F1466A" }
```

```yaml case
name: a line, a circle and a polygon are drawn in their style; a fill only when filled
doenetML: |
    <setup><styleDefinition styleNumber="3" fillColor="green" fillColorDarkMode="lightgreen"/></setup>
    <graph>
      <line name="l" styleNumber="2" through="(1,2) (3,5)"><label>L</label></line>
      <circle name="c" styleNumber="3" filled center="(1,2)" radius="3"/>
      <polygon name="p" vertices="(0,0) (3,0) (1,2)"/>
    </graph>
expect:
    renders:
        l:
            style:
                lineColor: "#D4042D"
                lineColorDarkMode: "#F1466A"
                lineWidth: 2
                lineStyle: solid
                lineOpacity: 0.7
                labelColor: "#D4042D"
                labelColorDarkMode: "#FF7A7A"
        c:
            filled: true
            style: { lineColor: "#a6510c", fillColor: green, fillColorDarkMode: lightgreen, fillOpacity: 0.3 }
        p:
            filled: false
            style: { lineColor: "#1f5dff", lineWidth: 4 }
```

```yaml case
name: a style number no style is defined for is drawn in the default style
doenetML: <graph><point name="P" styleNumber="7">(1,2)</point><line name="l" styleNumber="12" through="(0,0) (1,1)"/></graph>
expect:
    renders:
        P:
            style: { markerColor: "#1f5dff", markerColorDarkMode: "#648FFF", markerStyle: circle, markerSize: 5, markerOpacity: 0.7 }
        l: { style: { lineColor: "#1f5dff", lineWidth: 4 } }
```

```yaml case
principle: ATTRIBUTES-1.1
name: a styleNumber that isn't whole is rounded to the nearest
doenetML: <graph><point name="P" styleNumber="2.6">(1,2)</point><point name="Q" styleNumber="2.4">(3,4)</point></graph>
expect:
    renders:
        P: { style: { markerColor: "#a6510c", markerStyle: triangle } }
        Q: { style: { markerColor: "#D4042D", markerStyle: square } }
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a negative styleNumber is an error, read as not written
doenetML: |
    <stylePalette palette="okabeIto"/>
    <graph><point name="P" styleNumber="-2">(1,2)</point><group styleNumber="3"><point name="Q" styleNumber="-1">(3,4)</point></group></graph>
expect:
    renders:
        P: { style: { markerColor: "#0072b2" } }
        Q: { style: { markerColor: "#009e73" } }
    diagnostics:
        - { level: error, marks: styleNumber="-2" }
        - { level: error, marks: styleNumber="-1" }
expectedFailures:
    js:
        ref: "#3314"
        reason: "no error, and the point is drawn in the default style, not the style it would have with none written"
        fails:
            - "after the load: renders P: style.markerColor"
            - "after the load: renders Q: style.markerColor"
            - 'after the load: no error at "styleNumber=\"-2\""'
            - 'after the load: no error at "styleNumber=\"-1\""'
```

```yaml case
name: an object is redrawn as its styleNumber changes
doenetML: |
    <mathInput name="sn" prefill="2"/>
    <graph><point name="P" styleNumber="$sn">(1,2)</point></graph>
expect:
    renders:
        P: { style: { markerColor: "#D4042D", markerStyle: square } }
    diagnostics:
        - { level: info, marks: 'styleNumber="$sn"' }
steps:
    - do: typeMath
      name: sn
      value: "3"
      expect:
          renders:
              P: { style: { markerColor: "#a6510c", markerStyle: triangle } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "styleNumber=\"$sn\""'
    cells:
        ref: "#2983"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "styleNumber=\"$sn\""'
```

```yaml case
principle: REPEATS-1.1
name: a repeat's value as the styleNumber of the object it repeats
doenetML: <graph><repeatForSequence name="r" from="1" to="3" valueName="v"><point name="P" styleNumber="$v">($v,0)</point></repeatForSequence></graph>
expect:
    renders:
        r[1].P: { style: { markerColor: "#1f5dff" } }
        r[2].P: { style: { markerColor: "#D4042D" } }
        r[3].P: { style: { markerColor: "#a6510c" } }
```

```yaml case
principle: INHERITANCE-1.5
name: a point is drawn in its graph's or group's style, the nearest winning, and in one that changes
doenetML: |
    <mathInput name="g" prefill="2"/>
    <graph styleNumber="2"><point name="A">(1,2)</point><group styleNumber="3"><point name="B">(1,2)</point><point name="C" styleNumber="4">(1,2)</point></group></graph>
    <graph><group styleNumber="$g"><point name="E">(1,2)</point></group></graph>
expect:
    renders:
        A: { style: { markerColor: "#D4042D" } }
        B: { style: { markerColor: "#a6510c" } }
        C: { style: { markerColor: "#644CD6" } }
        E: { style: { markerColor: "#D4042D" } }
    diagnostics:
        - { level: info, marks: 'styleNumber="$g"' }
steps:
    - do: typeMath
      name: g
      value: "3"
      expect:
          renders:
              E: { style: { markerColor: "#a6510c" } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "styleNumber=\"$g\""'
    cells:
        ref: "#2983"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "styleNumber=\"$g\""'
```

```yaml case
name: a style attribute written on a line, a circle or a polygon overrides its style's
doenetML: |
    <setup><styleDefinition styleNumber="3" lineWidth="5" lineStyle="dotted" fillOpacity="0.5"/></setup>
    <graph>
      <line name="l" styleNumber="3" lineWidth="1" lineStyle="dashed" through="(0,0) (1,1)"/>
      <line name="m" styleNumber="3" through="(0,1) (1,2)"/>
      <circle name="c" styleNumber="3" filled fillOpacity="0.2" center="(0,0)" radius="1"/>
      <polygon name="p" styleNumber="3" filled fillOpacity="0.8" vertices="(0,0) (3,0) (1,2)"/>
      <circle name="d" styleNumber="3" filled center="(4,0)" radius="1"/>
      <point name="P" styleNumber="3" markerStyle="square">(1,2)</point>
      <point name="Q" markerStyle="triangleUp">(3,4)</point>
      <point name="T" styleNumber="2" markerStyle="circle">(5,6)</point>
    </graph>
expect:
    renders:
        Q: { style: { markerStyle: triangle } }
        T: { style: { markerStyle: circle, markerColor: "#D4042D" } }
        l: { style: { lineWidth: 1, lineStyle: dashed, lineColor: "#a6510c" } }
        m: { style: { lineWidth: 5, lineStyle: dotted } }
        c: { style: { fillOpacity: 0.2, lineStyle: dotted } }
        p: { style: { fillOpacity: 0.8 } }
        d: { style: { fillOpacity: 0.5 } }
        P: { style: { markerStyle: square, markerColor: "#a6510c" } }
```

```yaml case
principle: DIAGNOSTICS-2.8
name: colors and line and marker opacities are a style's, not attributes of an object
doenetML: <graph><point name="P" markerColor="green" markerOpacity="0.2">(1,2)</point><line name="l" lineColor="green" lineOpacity="0.1" through="(0,0) (1,1)"/></graph>
expect:
    renders:
        P: { style: { markerColor: "#1f5dff", markerOpacity: 0.7 } }
        l: { style: { lineColor: "#1f5dff", lineOpacity: 0.7 } }
    diagnostics:
        - { level: error, marks: markerColor="green" }
        - { level: error, marks: markerOpacity="0.2" }
        - { level: error, marks: lineColor="green" }
        - { level: error, marks: lineOpacity="0.1" }
```

```yaml case
name: a polygon, a polyline and a rectangle are drawn as lines in their style
doenetML: |
    <graph>
      <polygon name="pg" vertices="(0,0) (3,0) (1,2)"/>
      <polyline name="c" styleNumber="2" vertices="(0,0) (3,0) (1,2)"/>
      <rectangle name="r" styleNumber="2"/>
    </graph>
expect:
    renders:
        pg:
            style:
                lineColor: "#1f5dff"
                lineColorDarkMode: "#648FFF"
                lineWidth: 4
                lineStyle: solid
                lineOpacity: 0.7
        c: { style: { lineColor: "#D4042D", lineColorDarkMode: "#F1466A", lineWidth: 2 } }
        r: { style: { lineColor: "#D4042D", lineColorDarkMode: "#F1466A", lineWidth: 2 } }
```

```yaml case
name: lineWidth and lineStyle written on a polygon, a polyline or a rectangle override its style's
doenetML: |
    <graph>
      <polygon name="pg" lineWidth="1" lineStyle="dashed" vertices="(0,0) (3,0) (1,2)"/>
      <polyline name="c" lineStyle="dotted" lineWidth="2" vertices="(0,0) (3,0) (1,2)"/>
      <rectangle name="r" lineStyle="dashed"/>
    </graph>
expect:
    renders:
        pg: { style: { lineWidth: 1, lineStyle: dashed } }
        c: { style: { lineWidth: 2, lineStyle: dotted } }
        r: { style: { lineWidth: 4, lineStyle: dashed } }
```

```yaml case
name: a style definition changes a polygon's line and fill, and a polyline's line
doenetML: |
    <setup><styleDefinition styleNumber="5" lineColor="green" fillColor="orange" lineWidth="3"/></setup>
    <graph>
      <polygon name="pg" styleNumber="5" filled vertices="(0,0) (3,0) (1,2)"/>
      <polyline name="c" styleNumber="5" vertices="(0,0) (3,0) (1,2)"/>
    </graph>
expect:
    renders:
        pg: { filled: true, style: { lineColor: green, lineWidth: 3, fillColor: orange } }
        c: { style: { lineColor: green, lineWidth: 3 } }
```

```yaml case
name: a polygon's and a polyline's labels in the style's text color, or with applyStyleToLabel the line's
doenetML: |
    <graph>
      <polygon name="pg" styleNumber="2" applyStyleToLabel vertices="(0,0) (3,0) (1,2)"><label>p</label></polygon>
      <polyline name="c" styleNumber="2" vertices="(0,0) (3,0) (1,2)"><label>c</label></polyline>
      <rectangle name="r"><label>r</label></rectangle>
    </graph>
expect:
    renders:
        pg: { style: { labelColor: "#D4042D", labelColorDarkMode: "#F1466A" } }
        c: { style: { labelColor: "#D4042D", labelColorDarkMode: "#FF7A7A" } }
        r: { style: { labelColor: "#2963FF", labelColorDarkMode: "#92B4FF" } }
```

```yaml case
name: a shape is filled with its style's pattern, or the one written on it, as opaque as written, and is described so
doenetML: |
    <setup><styleDefinition styleNumber="2" fillStyle="backDiagonal" fillPatternOpacity="0.5"/><function name="f">x</function><function name="h">x^2</function></setup>
    <graph><polygon name="P" vertices="(0,0) (1,0) (1,1)" filled fillStyle="horizontal" fillPatternOpacity="0.2"/><circle name="C" center="(3,0)" filled styleNumber="2"/><circle name="D" center="(6,0)" filled/><angle name="A" through="(0,0) (1,0) (1,1)" fillStyle="vertical"/><regionBetweenCurveXAxis name="R" function="$f" boundaryValues="0 1" fillStyle="dots"/><regionBetweenCurves name="B" boundaryValues="0 1" fillStyle="diamonds">$f $h</regionBetweenCurves></graph>
expect:
    renders:
        P: { fillPattern: horizontal, fillPatternOpacity: 0.2 }
        C: { fillPattern: backdiagonal, fillPatternOpacity: 0.5 }
        D: { fillPattern: solid, fillPatternOpacity: 1 }
        A: { fillPattern: vertical }
        R: { fillPattern: dots }
        B: { fillPattern: diamonds }
    references:
        - { ref: $P.styleDescription, value: filled blue with horizontal lines and thick border }
        - { ref: $C.styleDescription, value: filled red with reverse diagonal lines }
```

```yaml case
name: lineWidth and lineStyle written on a function or a parabola draw its curve so, and describe it so
doenetML: <graph><function name="f" lineWidth="1" lineStyle="dashed">x^2</function><parabola name="p" through="(0,0) (1,1) (2,0)" lineWidth="1" lineStyle="dashed"/></graph>
expect:
    renders:
        f: { kind: curve, style: { lineWidth: 1, lineStyle: dashed } }
        p: { kind: curve, style: { lineWidth: 1, lineStyle: dashed } }
    references:
        - { ref: $f.styleDescription, value: thin dashed blue }
        - { ref: $p.styleDescription, value: thin dashed blue }
```

```yaml case
name: a button is filled in its style's high-contrast color, style 1's with none written
doenetML: |
    <setup><styleDefinition styleNumber="3" highContrastColor="#006600"/></setup><number name="n">0</number>
    <p><updateValue name="a" target="$n" newValue="1"/><updateValue name="b" target="$n" newValue="3" styleNumber="2"/><triggerSet name="c" styleNumber="3"><updateValue target="$n" newValue="2"/></triggerSet></p>
expect:
    renders:
        a: { buttonColor: "#2963FF" }
        b: { buttonColor: "#D4042D" }
        c: { buttonColor: "#006600" }
```

```yaml case
principle: INHERITANCE-1.9
name: a line segment is drawn as a line in its style, labeled in the style's text color
doenetML: |
    <graph>
      <lineSegment name="a" endpoints="(0,0) (1,1)"><label>a</label></lineSegment>
      <lineSegment name="b" styleNumber="2" endpoints="(0,1) (1,2)"><label><m>b^2</m></label></lineSegment>
      <lineSegment name="c" styleNumber="2" applyStyleToLabel endpoints="(0,2) (1,3)" labelIsName/>
      <lineSegment name="d" lineWidth="1" lineStyle="dotted" endpoints="(0,3) (1,4)"/>
    </graph>
expect:
    renders:
        a:
            label: a
            labelHasLatex: false
            style:
                lineColor: "#1f5dff"
                lineColorDarkMode: "#648FFF"
                lineWidth: 4
                lineStyle: solid
                lineOpacity: 0.7
                labelColor: "#2963FF"
                labelColorDarkMode: "#92B4FF"
        b:
            label: '\(b^2\)'
            labelHasLatex: true
            style:
                lineColor: "#D4042D"
                lineColorDarkMode: "#F1466A"
                lineWidth: 2
                labelColor: "#D4042D"
                labelColorDarkMode: "#FF7A7A"
        c:
            label: c
            style: { labelColor: "#D4042D", labelColorDarkMode: "#F1466A" }
        d:
            style: { lineColor: "#1f5dff", lineWidth: 1, lineStyle: dotted }
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a line's width isn't an attribute of a point, nor a marker's style one of a line
doenetML: <graph><point name="P" lineWidth="3"/><line name="l" markerStyle="square"/></graph>
expect:
    renders: { P: { style: { markerStyle: circle } }, l: { style: { lineWidth: 4 } } }
    diagnostics:
        - { level: error, marks: lineWidth="3" }
        - { level: error, marks: markerStyle="square" }
```

### INHERITANCE-1.13: words are drawn in their style's text color, a container's own words included

**Rule.** Everything drawn as words is drawn in the text color of its style, the one INHERITANCE-1.5
gives it, in the light and the dark theme: a `<text>`, a `<math>`, a `<number>`, a `<boolean>`, and
a container's own words, a `<p>`'s, a division's and its heading's, a list item's, an `<alert>`'s,
an `<em>`'s, a `<span>`'s. So words inside a styled container are in its text color unless a nearer
`styleNumber` is written, on them or around them, and `styleNumber="0"` draws them in the page's.
Style 0 is the page's text color; every other style has its own, style 1's included, and a style a
`<styleDefinition>` adds has the text color `styleDefinition.new-style` gives it. A `<styleDefinition>`
that writes a text color or a background color changes it for everything drawn in that style. A
style's background color is drawn behind the words: a block container (a `<p>`, a `<div>`, a
division) fills its box with it, an inline one (a `<span>`, a `<text>`) only the space of its words.
Outside a graph, an object drawn as text (a point's coordinates, a function's formula) is in its
container's style (INHERITANCE-1.5). In a graph, a text, a math or a number is in the style written
on it or around it, else in the page's text color; a label is in its object's style
(INHERITANCE-1.11). A reference is in the style INHERITANCE-2.4 gives it. When a style number
changes, what is drawn in it is redrawn in the new style. A container reports its colors as a
`<text>` does, in its `textColor`, `backgroundColor` and `textStyleDescription` (INHERITANCE-1.14).

**Examples.**
| Written | Result |
|---|---|
| `<p styleNumber="2">hello <text>hmm</text></p>` | `hello` and `hmm` in style 2's red, `#D4042D` (`#FF7A7A` in the dark theme) |
| `<p><text styleNumber="1">a</text> <text>b</text></p>` | `a` in style 1's blue text color, `#2963FF`; `b` in the page's black (white in the dark theme) |
| `<p styleNumber="2">a <text styleNumber="0">b</text></p>` | `a` red, `b` in the page's color |
| `<setup><styleDefinition styleNumber="3" textColor="green" backgroundColor="yellow"/></setup><p styleNumber="3">w</p><p>x <span styleNumber="3">y</span></p>` | the first paragraph green on a yellow box; in the second, `y` green on yellow, `x` black on the page |
| `<p styleNumber="2"><function>x^2</function></p>` | the formula in red, the paragraph's, not its own style 1's blue |

**Exceptions.** Which style a component has: INHERITANCE-1.5. What a graphical object draws in a
graph, and its label: INHERITANCE-1.11.

**Why.** A style number is how an author colors something, and a reader sees words, not tags: a
paragraph whose `<text>` turns red while its other words stay black looks broken. One rule, every
component drawn in the style it has, means an author never needs to know which tags a renderer
happens to color.

**Related.** INHERITANCE-1.5, INHERITANCE-1.11, INHERITANCE-1.14, INHERITANCE-2.4.

**Status.** Known violations: #911 (the JavaScript core draws a container's own words in the page's
color), #4228 (the JavaScript core draws a `<boolean>` in the page's color), #4201 (a container has
no `textColor`, `backgroundColor` or `textStyleDescription` property), #4227 (the cells core sends
no text color or background for any words).

**Cases.** What a core draws each word in is read through `renders`' text colors (README,
`renders`).

```yaml case
name: words no style writes are drawn in the page's text color, in prose and in a graph
doenetML: |
    <p name="p">a <text name="t">b</text> <m name="m">x</m> <number name="n">3</number> <boolean name="b">true</boolean></p>
    <graph><shortDescription>g</shortDescription><text name="u" anchor="(1,1)">c</text><math name="v" anchor="(2,2)">y</math></graph>
expect:
    renders:
        p: { textColor: black, textColorDarkMode: white, backgroundColor: none }
        t: { textColor: black, textColorDarkMode: white, backgroundColor: none }
        m: { textColor: black, textColorDarkMode: white }
        n: { textColor: black, textColorDarkMode: white }
        b: { textColor: black, textColorDarkMode: white }
        u: { textColor: black, textColorDarkMode: white }
        v: { textColor: black, textColorDarkMode: white }
```

```yaml case
name: a style number draws a text, a math, a number and a boolean in its style's text color, in both themes
doenetML: <p><text name="t" styleNumber="2">a</text> <math name="m" styleNumber="2">x</math> <number name="n" styleNumber="3">3</number> <integer name="i" styleNumber="2">4</integer> <text name="u" styleNumber="1">b</text> <boolean name="b" styleNumber="2">true</boolean></p>
expect:
    renders:
        t: { textColor: "#D4042D", textColorDarkMode: "#FF7A7A" }
        m: { textColor: "#D4042D", textColorDarkMode: "#FF7A7A" }
        n: { textColor: "#BE5A0E", textColorDarkMode: "#FFA94D" }
        i: { textColor: "#D4042D" }
        u: { textColor: "#2963FF", textColorDarkMode: "#92B4FF" }
        b: { textColor: "#D4042D", textColorDarkMode: "#FF7A7A" }
expectedFailures:
    js:
        ref: "#4228"
        reason: "a <boolean> is sent no style: drawn in the page's color"
        fails:
            - "after the load: renders b: textColor"
            - "after the load: renders b: textColorDarkMode"
```

```yaml case
name: a paragraph's style colors its own words and everything drawn in it
doenetML: |
    <p name="p" styleNumber="2">hello <text name="t">a</text> <math name="m">x</math> <em name="e">w</em> <function name="f">x^2</function></p>
    <p><function name="g">x</function></p>
expect:
    renders:
        p: { textColor: "#D4042D", textColorDarkMode: "#FF7A7A" }
        t: { textColor: "#D4042D", textColorDarkMode: "#FF7A7A" }
        m: { textColor: "#D4042D" }
        e: { textColor: "#D4042D" }
        f: { textColor: "#D4042D" }
        g: { textColor: black }
expectedFailures:
    js:
        ref: "#911"
        reason: "a <p> and an <em> are sent no style: their own words are in the page's color"
        fails:
            - "after the load: renders p: textColor"
            - "after the load: renders p: textColorDarkMode"
            - "after the load: renders e: textColor"
```

```yaml case
name: a division's style colors its heading, its words, its paragraphs and its list items
doenetML: <section name="s" styleNumber="1"><title name="ti">T</title>words <p name="p">in p</p><ol><li name="li">item</li></ol></section>
expect:
    renders:
        s: { textColor: "#2963FF", textColorDarkMode: "#92B4FF" }
        s.ti: { textColor: "#2963FF" }
        s.p: { textColor: "#2963FF" }
        s.li: { textColor: "#2963FF" }
expectedFailures:
    js:
        ref: "#911"
        reason: "a section, its title, a <p> and an <li> are sent no style"
        fails:
            - "after the load: renders s: textColor"
            - "after the load: renders s: textColorDarkMode"
            - "after the load: renders s.ti: textColor"
            - "after the load: renders s.p: textColor"
            - "after the load: renders s.li: textColor"
```

```yaml case
name: an alert, an emphasis and a span take the style around them, or their own
doenetML: |
    <div name="d" styleNumber="3">dw <alert name="a">al</alert> <em name="e">em</em> <span name="sp">sp</span>
      <em name="e2" styleNumber="2">em2 <text name="t2">t</text></em></div>
    <alert name="a2" styleNumber="2">x</alert>
expect:
    renders:
        d: { textColor: "#BE5A0E" }
        a: { textColor: "#BE5A0E" }
        e: { textColor: "#BE5A0E" }
        sp: { textColor: "#BE5A0E" }
        e2: { textColor: "#D4042D" }
        t2: { textColor: "#D4042D" }
        a2: { textColor: "#D4042D" }
expectedFailures:
    js:
        ref: "#911"
        reason: "a <div>, an <alert>, an <em> and a <span> are sent no style"
        fails:
            - "after the load: renders d: textColor"
            - "after the load: renders a: textColor"
            - "after the load: renders e: textColor"
            - "after the load: renders sp: textColor"
            - "after the load: renders e2: textColor"
            - "after the load: renders a2: textColor"
```

```yaml case
name: styleNumber="0" in a styled paragraph draws a text in the page's text color
doenetML: <p name="p" styleNumber="2">a <text name="t" styleNumber="0">b</text> <text name="u">c</text></p>
expect:
    renders:
        t: { textColor: black, textColorDarkMode: white }
        u: { textColor: "#D4042D", textColorDarkMode: "#FF7A7A" }
```

```yaml case
name: a style definition's text and background colors are drawn on a text and on block and inline containers, in both themes
doenetML: |
    <setup><styleDefinition styleNumber="3" textColor="green" textColorDarkMode="lightgreen" backgroundColor="yellow" backgroundColorDarkMode="#333300"/></setup>
    <text name="x" styleNumber="3">a</text>
    <p name="p" styleNumber="3">w <text name="t">in</text></p>
    <p>x <span name="sp" styleNumber="3">y</span> <text name="u">z</text></p>
    <div name="d" styleNumber="3">dd</div>
expect:
    renders:
        x: { textColor: green, textColorDarkMode: lightgreen, backgroundColor: yellow, backgroundColorDarkMode: "#333300" }
        p: { textColor: green, textColorDarkMode: lightgreen, backgroundColor: yellow, backgroundColorDarkMode: "#333300" }
        t: { textColor: green }
        sp: { textColor: green, backgroundColor: yellow }
        u: { textColor: black, backgroundColor: none }
        d: { textColor: green, backgroundColor: yellow }
expectedFailures:
    js:
        ref: "#911"
        reason: "a <p>, a <span> and a <div> are sent no style: no color and no background"
        fails:
            - "after the load: renders p: textColor"
            - "after the load: renders p: textColorDarkMode"
            - "after the load: renders p: backgroundColor"
            - "after the load: renders p: backgroundColorDarkMode"
            - "after the load: renders sp: textColor"
            - "after the load: renders sp: backgroundColor"
            - "after the load: renders d: textColor"
            - "after the load: renders d: backgroundColor"
```

```yaml case
name: a style a definition adds with no text color draws its words in the page's text color
doenetML: |
    <setup><styleDefinition styleNumber="20" lineColor="red"/></setup>
    <p><text name="t" styleNumber="20">a</text> <text name="u" styleNumber="1">b</text></p>
    <graph><shortDescription>g</shortDescription><line name="l" styleNumber="20" through="(0,0) (1,1)"/></graph>
expect:
    renders:
        l: { style: { lineColor: red } }
        t: { textColor: black, textColorDarkMode: white }
        u: { textColor: "#2963FF", textColorDarkMode: "#92B4FF" }
```

```yaml case
name: in a graph, a text, a math or a number is drawn in the style written on it or around it, else the page's text color
doenetML: |
    <graph styleNumber="2"><shortDescription>g</shortDescription><text name="t" anchor="(1,1)">a</text><text name="u" styleNumber="0" anchor="(2,2)">b</text><math name="m" styleNumber="3" anchor="(3,3)">x</math></graph>
    <graph><shortDescription>h</shortDescription><text name="v" anchor="(1,1)">c</text><number name="n" styleNumber="1" anchor="(4,4)">5</number></graph>
expect:
    renders:
        t: { textColor: "#D4042D", textColorDarkMode: "#FF7A7A" }
        u: { textColor: black, textColorDarkMode: white }
        m: { textColor: "#BE5A0E" }
        v: { textColor: black }
        n: { textColor: "#2963FF" }
```

```yaml case
name: a graphical object in text is drawn in the text color around it, not its own style's
doenetML: |
    <graph><point name="P" styleNumber="2">(1,2)</point></graph><p><point name="A" styleNumber="2"/> <vector name="v" styleNumber="2"/> <line name="l" styleNumber="2"/> <point name="E" extend="$P"/></p>
    <p styleNumber="3"><point name="B"/> <point name="C" styleNumber="2"/> <point name="F" extend="$P"/></p><group styleNumber="4"><point name="D"/></group><p name="q" styleNumber="4"><list type="point"><point>(4,4)</point> (5,5)</list> $P</p>
expect:
    renders:
        A: { textColor: black, textColorDarkMode: white }
        v: { textColor: black }
        l: { textColor: black }
        E: { textColor: black }
        B: { textColor: "#BE5A0E" }
        C: { textColor: "#BE5A0E" }
        F: { textColor: "#BE5A0E" }
        D: { textColor: "#644CD6" }
        q: { values: [{ textColor: "#644CD6" }, { textColor: "#644CD6" }, { textColor: "#644CD6" }] }
    diagnostics:
        - { level: info, marks: styleNumber="2" }
        - { level: info, marks: styleNumber="2" }
        - { level: info, marks: styleNumber="2" }
        - { level: info, marks: styleNumber="2" }
expectedFailures:
    cells:
        ref: "#4227"
        reason: "no text color is sent for a point drawn as text"
        fails:
            - 'after the load: renders D: textColor'
```

```yaml case
name: words are redrawn when their style changes, written on them or around them
doenetML: |
    <mathInput name="sn" prefill="2"/>
    <p><text name="t" styleNumber="$sn">a</text> <group styleNumber="$sn"><function name="f">x^2</function></group></p>
    <group styleNumber="$sn"><point name="P" styleNumber="5">(1,2)</point></group>
expect:
    renders:
        t: { textColor: "#D4042D", textColorDarkMode: "#FF7A7A" }
        f: { textColor: "#D4042D" }
        P: { textColor: "#D4042D" }
    diagnostics:
        - { level: info, marks: styleNumber="5" }
        - { level: info, marks: 'styleNumber="$sn"' }
        - { level: info, marks: 'styleNumber="$sn"' }
        - { level: info, marks: 'styleNumber="$sn"' }
steps:
    - do: typeMath
      name: sn
      value: "3"
      expect:
        renders:
            t: { textColor: "#BE5A0E", textColorDarkMode: "#FFA94D" }
            f: { textColor: "#BE5A0E" }
            P: { textColor: "#BE5A0E" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "styleNumber=\"$sn\""'
    cells:
        ref: "#4227, #2983"
        reason: "no text color is sent for a <text>, or a <function> or a <point> drawn as text (#4227); no info at a styleNumber outside a graph (#2983)"
        fails:
            - 'after the load: renders P: textColor'
            - 'after step 1 (typeMath): renders P: textColor'
            - 'no info at "styleNumber=\"$sn\""'
```

```yaml case
principle: INHERITANCE-2.4
name: a reference to a text is drawn in the style its source writes, else in the style where it sits
doenetML: |
    <text name="t" styleNumber="2">a</text>
    <p><text name="u" extend="$t"/></p>
    <p styleNumber="2"><text name="s">c</text></p>
    <p styleNumber="3"><text name="w" extend="$t"/> <text name="x" copy="$t"/> <text name="y">b</text> <text name="z" extend="$s"/></p>
expect:
    renders:
        u: { textColor: "#D4042D" }
        w: { textColor: "#D4042D" }
        x: { textColor: "#D4042D" }
        y: { textColor: "#BE5A0E" }
        z: { textColor: "#BE5A0E" }
```

```yaml case
name: a container reports its style's text color, background and description
doenetML: |
    <setup><styleDefinition styleNumber="3" backgroundColor="yellow"/></setup>
    <p name="p" styleNumber="2">hi</p><section name="s" styleNumber="3"><p>x</p></section><alert name="a" styleNumber="2">w</alert>
    <p name="q">$p.textColor, $p.backgroundColor, $p.textStyleDescription; $s.textColor, $s.backgroundColor, $s.textStyleDescription; $a.textColor</p>
expect:
    showsOf:
        - { name: q, shows: "red, none, red; orange, yellow, orange with a yellow background; red" }
expectedFailures:
    js:
        ref: "#4201"
        reason: "a container has no textColor, backgroundColor or textStyleDescription property: each is error e0106"
        fails:
            - "after the load: q shows"
            - 'after the load: unexpected error doenet-e0106 at "$p.textColor"'
            - 'after the load: unexpected error doenet-e0106 at "$p.backgroundColor"'
            - 'after the load: unexpected error doenet-e0106 at "$p.textStyleDescription"'
            - 'after the load: unexpected error doenet-e0106 at "$s.textColor"'
            - 'after the load: unexpected error doenet-e0106 at "$s.backgroundColor"'
            - 'after the load: unexpected error doenet-e0106 at "$s.textStyleDescription"'
            - 'after the load: unexpected error doenet-e0106 at "$a.textColor"'
```


### INHERITANCE-1.14: a style is described in words, in the document's language

**Rule.** An object reports its style in words, for a reader who doesn't see it:
`styleDescription` (its color, and a line's width and dash: `thick dashed red`),
`styleDescriptionWithNoun` (with what it is: `blue point`, `red square`, `thick dashed red line`),
a closed shape's `borderStyleDescription` and `fillStyleDescription`, and for words their
`textColor`, `backgroundColor` and `textStyleDescription` (`black with a yellow background`). A
color written as a CSS color name is named by that name, read without case; any other color (a hex
code, `rgb(…)`) by the nearest basic color word (`red`, `blue`, `gray`, …). A
`<styleDefinition>`'s word attributes (`markerColorWord`, `textColorWord`, `lineWidthWord`, …)
give the word to use instead. A style attribute written on an object (`markerStyle`, `lineWidth`)
changes its description too, with the word made from the value written, in place of one the style
gave. The words are in the document's language (document.language), and agree with what they
describe as that language has it.

**Examples.**
| Written | Result |
|---|---|
| `<graph><point name="P" styleNumber="2"/></graph>` | `$P.styleDescription` is `red`, `$P.styleDescriptionWithNoun` `red square` |
| `<setup><styleDefinition styleNumber="3" markerColor="#c22047"/></setup><graph><point name="P" styleNumber="3"/></graph>` | `$P.styleDescription` is `red`, the nearest color word |
| `<setup><styleDefinition styleNumber="3" textColor="black" backgroundColor="yellow"/></setup><text name="t" styleNumber="3">a</text>` | `$t.textStyleDescription` is `black with a yellow background` |
| `<document lang="es"><graph><point name="P" styleNumber="2"/></graph></document>` | `$P.styleDescriptionWithNoun` is `cuadrado rojo` |

**Exceptions.** Which style an object has: INHERITANCE-1.5. Which values a style takes:
`<styleDefinition>`'s spec.

**Why.** A color is part of what a document says when it is how a reader tells two objects apart;
a reader who can't see it needs the same distinction in words, and in the language the document is
written in. A hex code says nothing to a reader; the nearest color word does.

**Related.** INHERITANCE-1.5, INHERITANCE-1.11, INHERITANCE-1.13.

**Status.** Known violation: #2983 (the cells core makes the descriptions in English, whatever the
document's language).

**Cases.**

```yaml case
name: a color is named by its CSS name, or by the nearest color word
doenetML: |
    <setup>
      <styleDefinition styleNumber="2" markerColor="green"/>
      <styleDefinition styleNumber="3" markerColor="#c22047"/>
      <styleDefinition styleNumber="4" markerColor="#808080"/>
      <styleDefinition styleNumber="5" markerColor="Teal"/>
      <styleDefinition styleNumber="6" markerColor="rgb(0,0,255)"/>
    </setup>
    <graph><point name="A" styleNumber="2"/><point name="B" styleNumber="3"/><point name="C" styleNumber="4"/><point name="D" styleNumber="5"/><point name="E" styleNumber="6"/></graph>
expect:
    references:
        - { ref: $A.styleDescription, value: green }
        - { ref: $B.styleDescription, value: red }
        - { ref: $C.styleDescription, value: gray }
        - { ref: $D.styleDescription, value: teal }
        - { ref: $E.styleDescription, value: blue }
```

```yaml case
name: the default styles are described in words, and text by its color
doenetML: |
    <graph><point name="P"/><point name="Q" styleNumber="2"/><line name="l" styleNumber="3" through="(0,0) (1,1)"/></graph>
    <text name="t">a</text><text name="u" styleNumber="2">b</text>
expect:
    references:
        - { ref: $P.styleDescription, value: blue }
        - { ref: $P.styleDescriptionWithNoun, value: blue point }
        - { ref: $Q.styleDescription, value: red }
        - { ref: $Q.styleDescriptionWithNoun, value: red square }
        - { ref: $l.styleDescriptionWithNoun, value: orange line }
        - { ref: $t.textColor, value: black }
        - { ref: $t.textStyleDescription, value: black }
        - { ref: $u.textColor, value: red }
```

```yaml case
name: a style's descriptions name its colors, width, dash, fill and marker shape
doenetML: |
    <setup>
      <styleDefinition styleNumber="1" lineColor="red" lineWidth="6" lineStyle="dashed" fillColor="blue" fillStyle="dots" markerColor="green" markerStyle="square"/>
    </setup>
    <graph>
      <line through="(0,0) (1,1)" name="l"/>
      <point name="p"/>
      <circle name="c" filled/><circle name="h" filled fillStyle="horizontal"/><circle name="v" filled fillStyle="vertical"/><circle name="u"/>
      <regularPolygon name="r" numSides="5"/>
    </graph>
expect:
    references:
        - { ref: $l.styleDescription, value: thick dashed red }
        - { ref: $l.styleDescriptionWithNoun, value: thick dashed red line }
        - { ref: $p.styleDescriptionWithNoun, value: green square }
        - { ref: $c.styleDescriptionWithNoun, value: filled blue circle with dots and a thick dashed red border }
        - { ref: $c.borderStyleDescription, value: thick dashed red }
        - { ref: $c.fillStyleDescription, value: blue dots }
        - { ref: $h.styleDescriptionWithNoun, value: filled blue circle with horizontal lines and a thick dashed red border }
        - { ref: $h.fillStyleDescription, value: blue horizontal lines }
        - { ref: $v.fillStyleDescription, value: blue vertical lines }
        - { ref: $u.fillStyleDescription, value: unfilled }
        - { ref: $r.styleDescriptionWithNoun, value: thick dashed red 5-sided regular polygon }
```

```yaml case
principle: stylePalette.palettes
name: a palette's colors are described in words
doenetML: |
    <section name="s"><stylePalette palette="okabeIto"/><graph><point name="P">(1,2)</point><point name="Q" styleNumber="2">(3,4)</point></graph></section>
    <graph><point name="B" styleNumber="2">(3,4)</point></graph>
expect:
    references:
        - { ref: $s.P.styleDescription, value: blue }
        - { ref: $s.Q.styleDescription, value: orange }
        - { ref: $B.styleDescription, value: red }
```

```yaml case
name: a text's description names its color and its background
doenetML: |
    <setup><styleDefinition styleNumber="3" textColor="black" backgroundColor="yellow"/></setup>
    <text name="t" styleNumber="3">hola</text><text name="u">a</text>
expect:
    references:
        - { ref: $t.textStyleDescription, value: black with a yellow background }
        - { ref: $t.textColor, value: black }
        - { ref: $t.backgroundColor, value: yellow }
        - { ref: $u.backgroundColor, value: none }
```

```yaml case
name: a word attribute names the color in the descriptions
doenetML: |
    <setup><styleDefinition styleNumber="2" markerColor="#c22047" markerColorWord="crimson" textColor="#123456" textColorWord="navy"/></setup>
    <graph><point name="A" styleNumber="2"/></graph><text name="t" styleNumber="2">x</text><text name="u" styleNumber="3">y</text>
expect:
    references:
        - { ref: $A.styleDescription, value: crimson }
        - { ref: $t.textColor, value: navy }
        - { ref: $t.textStyleDescription, value: navy }
        - { ref: $u.textColor, value: orange }
```

```yaml case
name: the descriptions are in the document's language
doenetML: <document lang="es"><graph><point name="P" styleNumber="2"/></graph><text name="t" styleNumber="2">b</text></document>
expect:
    references:
        - { ref: $P.styleDescription, value: rojo }
        - { ref: $P.styleDescriptionWithNoun, value: cuadrado rojo }
        - { ref: $t.textColor, value: rojo }
expectedFailures:
    cells:
        ref: "#2983"
        reason: "the descriptions are made in English: the host gives the core no words for them yet (cells_core::words; the bridge's to render, ADR 0126 decision 2)"
        fails:
            - "after the load: $P.styleDescription is"
            - "after the load: $P.styleDescriptionWithNoun is"
            - "after the load: $t.textColor is"
```

```yaml case
name: the descriptions are in the page's language, a region's or a script's in its language, and in English where there are no words for it; a document's own lang comes first
principle: document.language
locale: es
doenetML: <setup><styleDefinition styleNumber="1" lineColor="red" lineWidth="6" lineStyle="dashed" fillColor="blue" fillStyle="dots" markerColor="green" markerStyle="square"/></setup><graph><line through="(0,0) (1,1)" name="l"/><point name="p"/><circle name="c" filled/></graph>
expect: { references: [{ ref: $l.styleDescription, value: "discontinua gruesa roja" }, { ref: $l.styleDescriptionWithNoun, value: "línea discontinua gruesa roja" }, { ref: $p.styleDescriptionWithNoun, value: "cuadrado verde" }, { ref: $c.styleDescriptionWithNoun, value: "círculo azul relleno con puntos y un borde discontinuo grueso rojo" }, { ref: $c.borderStyleDescription, value: "discontinuo grueso rojo" }, { ref: $c.fillStyleDescription, value: "puntos de color azul" }] }
steps:
    - { do: load, doenetML: '<document lang="es-MX"><setup><styleDefinition styleNumber="1" lineColor="red" lineWidth="6" lineStyle="dashed" fillColor="blue" fillStyle="dots" markerColor="green" markerStyle="square"/></setup><graph><line through="(0,0) (1,1)" name="l"/><point name="p"/><circle name="c" filled/></graph></document>', expect: { references: [{ ref: $l.styleDescriptionWithNoun, value: "línea discontinua gruesa roja" }] } }
    - { do: load, doenetML: '<document lang="zh-TW"><setup><styleDefinition styleNumber="1" lineColor="red" lineWidth="6" lineStyle="dashed" fillColor="blue" fillStyle="dots" markerColor="green" markerStyle="square"/></setup><graph><line through="(0,0) (1,1)" name="l"/><point name="p"/><circle name="c" filled/></graph></document>', expect: { references: [{ ref: $l.styleDescriptionWithNoun, value: "紅色粗虛線直線" }] } }
    - { do: load, doenetML: '<document lang="qaa"><setup><styleDefinition styleNumber="1" lineColor="red" lineWidth="6" lineStyle="dashed" fillColor="blue" fillStyle="dots" markerColor="green" markerStyle="square"/></setup><graph><line through="(0,0) (1,1)" name="l"/><point name="p"/><circle name="c" filled/></graph></document>', expect: { references: [{ ref: $l.styleDescriptionWithNoun, value: "thick dashed red line" }] } }
expectedFailures:
    cells:
        ref: "#2983"
        reason: "the descriptions are made in English: the host gives the core no words for them yet"
        fails:
            - 'after the load: $l.styleDescription is'
            - 'after the load: $l.styleDescriptionWithNoun is'
            - 'after the load: $p.styleDescriptionWithNoun is'
            - 'after the load: $c.styleDescriptionWithNoun is'
            - 'after the load: $c.borderStyleDescription is'
            - 'after the load: $c.fillStyleDescription is'
            - 'after step 1 (load): $l.styleDescriptionWithNoun is'
            - 'after step 2 (load): $l.styleDescriptionWithNoun is'
```

```yaml case
name: a description's words agree with what they describe, and change with their place in it, as the language has it
doenetML: <document lang="mr"><setup><styleDefinition styleNumber="1" lineColor="black" lineWidth="6" fillColor="blue"/></setup><graph><circle name="c" filled/></graph></document>
expect: { references: [{ ref: $c.styleDescriptionWithNoun, value: "भरलेले निळे वर्तुळ जाड काळ्या किनारीसह" }, { ref: $c.borderStyleDescription, value: "जाड काळी" }] }
steps:
    - { do: load, doenetML: '<document lang="ka"><setup><styleDefinition styleNumber="1" textColor="red" backgroundColor="yellow"/></setup><text name="t" styleNumber="1">x</text></document>', expect: { references: [{ ref: $t.textColor, value: "წითელი" }, { ref: $t.backgroundColor, value: "ყვითელი" }, { ref: $t.textStyleDescription, value: "ყვითელ ფონზე წითელი" }] } }
    - { do: load, doenetML: '<document lang="de"><setup><styleDefinition styleNumber="1" textColor="red" backgroundColor="yellow"/></setup><text name="t" styleNumber="1">x</text></document>', expect: { references: [{ ref: $t.textColor, value: "roter" }, { ref: $t.backgroundColor, value: "gelber" }, { ref: $t.textStyleDescription, value: "rot auf gelbem Hintergrund" }] } }
    - { do: load, doenetML: '<document lang="sw"><setup><styleDefinition styleNumber="1" lineColor="red" lineWidth="6" lineStyle="dashed" fillColor="blue" fillStyle="dots" markerColor="green" markerStyle="square"/></setup><graph><line through="(0,0) (1,1)" name="l"/><point name="p"/><circle name="c" filled/></graph></document>', expect: { references: [{ ref: $l.styleDescription, value: "mnene mwekundu kwa vipande" }, { ref: $l.styleDescriptionWithNoun, value: "mstari mnene mwekundu kwa vipande" }, { ref: $p.styleDescriptionWithNoun, value: "mraba kijani" }, { ref: $c.styleDescriptionWithNoun, value: "duara lililojazwa buluu na vitone na mpaka mnene mwekundu kwa vipande" }, { ref: $c.borderStyleDescription, value: "mnene mwekundu kwa vipande" }, { ref: $c.fillStyleDescription, value: "vitone buluu" }] } }
expectedFailures:
    cells:
        ref: "#2983"
        reason: "the descriptions are made in English: the host gives the core no words for them yet"
        fails:
            - 'after the load: $c.styleDescriptionWithNoun is'
            - 'after the load: $c.borderStyleDescription is'
            - 'after step 1 (load): $t.textColor is'
            - 'after step 1 (load): $t.backgroundColor is'
            - 'after step 1 (load): $t.textStyleDescription is'
            - 'after step 2 (load): $t.textColor is'
            - 'after step 2 (load): $t.backgroundColor is'
            - 'after step 2 (load): $t.textStyleDescription is'
            - 'after step 3 (load): $l.styleDescription is'
            - 'after step 3 (load): $l.styleDescriptionWithNoun is'
            - 'after step 3 (load): $p.styleDescriptionWithNoun is'
            - 'after step 3 (load): $c.styleDescriptionWithNoun is'
            - 'after step 3 (load): $c.borderStyleDescription is'
            - 'after step 3 (load): $c.fillStyleDescription is'
```

```yaml case
name: a regular polygon is named by its number of sides, and a text by its color and its background, in the document's language too
doenetML: <setup><styleDefinition styleNumber="1" lineColor="red" lineWidth="6"/></setup><graph><regularPolygon name="r" numSides="5"/></graph>
expect: { references: [{ ref: $r.styleDescriptionWithNoun, value: "thick red 5-sided regular polygon" }] }
steps:
    - { do: load, doenetML: '<document lang="es"><setup><styleDefinition styleNumber="1" lineColor="red" lineWidth="6"/></setup><graph><regularPolygon name="r" numSides="5"/></graph></document>', expect: { references: [{ ref: $r.styleDescriptionWithNoun, value: "polígono regular grueso rojo de 5 lados" }] } }
    - { do: load, doenetML: '<document lang="en"><setup><styleDefinition styleNumber="1" textColor="red" backgroundColor="yellow"/></setup><text name="t" styleNumber="1">x</text></document>', expect: { references: [{ ref: $t.textStyleDescription, value: "red with a yellow background" }] } }
    - { do: load, doenetML: '<document lang="es"><setup><styleDefinition styleNumber="1" textColor="red" backgroundColor="yellow"/></setup><text name="t" styleNumber="1">x</text></document>', expect: { references: [{ ref: $t.textStyleDescription, value: "rojo con un fondo amarillo" }] } }
expectedFailures:
    cells:
        ref: "#2983"
        reason: "the descriptions are made in English: the host gives the core no words for them yet"
        fails:
            - 'after step 1 (load): $r.styleDescriptionWithNoun is'
            - 'after step 3 (load): $t.textStyleDescription is'
```

```yaml case
name: a style attribute written on an object changes its description, its word made from the value
doenetML: |
    <setup><styleDefinition styleNumber="7" lineWidth="10" lineWidthWord="hairline"/></setup>
    <graph>
      <point name="P" markerStyle="square"/><point name="Q" markerStyle="triangleUp"/>
      <point name="R" styleNumber="3" markerStyle="square"/><point name="S" styleNumber="3"/><point name="T" styleNumber="2" markerStyle="circle"/>
      <line name="l" lineWidth="1" through="(0,0) (1,1)"/><line name="m" lineStyle="dashed" through="(0,1) (1,2)"/>
      <line name="n" styleNumber="7" through="(0,2) (1,3)"/><line name="o" styleNumber="7" lineWidth="1" through="(0,3) (1,4)"/><line name="q" styleNumber="7" lineWidth="2" through="(0,4) (1,5)"/>
    </graph>
expect:
    references:
        - { ref: $P.styleDescriptionWithNoun, value: blue square }
        - { ref: $Q.styleDescriptionWithNoun, value: blue triangle }
        - { ref: $R.styleDescriptionWithNoun, value: orange square }
        - { ref: $S.styleDescriptionWithNoun, value: orange triangle }
        - { ref: $T.styleDescriptionWithNoun, value: red point }
        - { ref: $l.styleDescriptionWithNoun, value: thin blue line }
        - { ref: $m.styleDescription, value: thick dashed blue }
        - { ref: $n.styleDescription, value: hairline blue }
        - { ref: $o.styleDescription, value: thin blue }
        - { ref: $q.styleDescription, value: blue }
```

```yaml case
name: a label's colors and its description follow its styleNumber, from an input too, and a reference to it in a graph is drawn in its style
doenetML: |
    <setup><styleDefinition styleNumber="2" textColor="green"/><styleDefinition styleNumber="3" textColor="red" backgroundColor="blue"/></setup><mathInput name="sn" prefill="1"/>
    <setup><label name="a">one</label><label name="b" styleNumber="2">two: <m>x^3</m></label><label name="c" styleNumber="$sn">three</label></setup>
    <p name="p">$a.textColor $a.backgroundColor $a.textStyleDescription|$b.textColor|$b.textStyleDescription|$c.backgroundColor</p><p name="q">$c.textColor|$c.textStyleDescription</p><graph><label name="gb" extend="$b"/><label name="gc" extend="$c"/></graph>
expect: { showsOf: [{ name: p, shows: "black none black|green|green|none" }], renders: { gb: { textColor: green } }, diagnostics: [{ level: info, marks: styleNumber="$sn" }] }
steps:
    - { do: typeMath, name: sn, value: "3", expect: { showsOf: [{ name: p, shows: "black none black|green|green|blue" }, { name: q, shows: "red|red with a blue background" }], renders: { gc: { textColor: red } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave the style number unusable, and nothing says so at load"
        fails:
            - 'no info at "styleNumber=\"$sn\""'
    cells:
        ref: "#2983"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "styleNumber=\"$sn\""'
```

### INHERITANCE-2.3: generated values are fixed by default

**Rule.** Values a tag generates, rather than an author writing them, are fixed unless
`fixed="false"` is written on the generator or a container of it: the entries of a `<sequence>`,
the values a sampler or a `<select>` picks, and a repeat's value and index when they come from such
a list or from `<repeatForSequence>`. An authored list is not fixed, so a repeat's value from it is
that list's entry and takes a change.

**Examples.**
| Written | Result |
|---|---|
| `<sequence name="s" from="1" to="2"/><graph><point name="P">($s[1], 0)</point></graph><p>$P</p>` | shows `1, 2 [graph] (1, 0)`. Drag `P` to (3, 4): `1, 2 [graph] (1, 4)` |
| `<sequence name="s" from="1" to="2" fixed="false"/><graph><point name="P">($s[1], 0)</point></graph><p>$P</p>` | shows `1, 2 [graph] (1, 0)`. Drag `P` to (3, 4): `3, 2 [graph] (3, 4)` |
| `<list name="l">1 2</list><graph><point name="P">($l[1], 0)</point></graph><p>$P</p>` | shows `1, 2 [graph] (1, 0)`. Drag `P` to (3, 4): `3, 2 [graph] (3, 4)` |

**Exceptions.** A drag that some of an object's coordinates can't take: INTERACTION-1.4. A change to
a sequence entry's `fixed` through a reference is refused: ATTRIBUTES-2.4.

**Why.** A generated value has no place where the author wrote it, so a change to it would have
nowhere to go that the author chose.

**Related.** INHERITANCE-1.1, INHERITANCE-1.5, ATTRIBUTES-2.4, REPEATS-2.1.

**Status.** Holds.

**Cases.**

```yaml case
name: "a sequence's entry is fixed: a drag leaves it"
doenetML: <sequence name="s" from="1" to="2"/><graph><point name="P">($s[1], 0)</point></graph><p>$P</p>
expect: { shows: "1, 2 [graph] (1,0)" }
steps:
    - do: drag
      name: P
      to: [3, 4]
      expect: { shows: "1, 2 [graph] (1,4)" }
```

```yaml case
name: a sequence with fixed="false" takes a drag
doenetML: <sequence name="s" from="1" to="2" fixed="false"/><graph><point name="P">($s[1], 0)</point></graph><p>$P</p>
expect: { shows: "1, 2 [graph] (1,0)" }
steps:
    - do: drag
      name: P
      to: [3, 4]
      expect: { shows: "3, 2 [graph] (3,4)" }
```

```yaml case
principle: INTERACTION-1.1
name: an input bound to a sequence's entry snaps back, and follows the entry as the parameters change
doenetML: |
    <mathInput name="from" prefill="1"/><mathInput name="step" prefill="2"/>
    <p><sequence name="s" from="$from" step="$step" to="7"/></p>
    <mathInput name="a" bindValueTo="$s[1]"/><mathInput name="b" bindValueTo="$s[4]"/>
expect:
    shows: "[1] [2] 1, 3, 5, 7 [1] [7]"
    diagnostics:
        - { level: warning, marks: '<mathInput name="a" bindValueTo="$s[1]"/>' }
        - { level: warning, marks: '<mathInput name="b" bindValueTo="$s[4]"/>' }
        - { level: info, marks: '$s[1]' }
        - { level: info, marks: '$s[4]' }
        - { level: info, marks: 'from="$from"' }
        - { level: info, marks: 'step="$step"' }
steps:
    - do: typeMath
      name: a
      value: "21"
      expect:
          shows: "[1] [2] 1, 3, 5, 7 [1] [7]"
    - do: typeMath
      name: from
      value: "2"
      expect:
          shows: "[2] [2] 2, 4, 6 [2] []"
    - do: typeMath
      name: step
      value: "1"
      expect:
          shows: "[2] [1] 2, 3, 4, 5, 6, 7 [2] [5]"
    - do: typeMath
      name: a
      value: "8"
      expect:
          shows: "[2] [1] 2, 3, 4, 5, 6, 7 [2] [5]"
    - do: typeMath
      name: step
      value: "6"
      expect:
          shows: "[2] [6] 2 [2] []"
    - do: typeMath
      name: b
      value: "41"
      expect:
          shows: "[2] [6] 2 [2] []"
expectedFailures:
    js:
        ref: "#3178, #3949"
        reason: "no warning at a binding that can never write; no info at load where a reader could cause it"
        fails:
            - 'no warning at "<mathInput name=\"a\" bindValueTo=\"$s[1]\"/>"'
            - 'no warning at "<mathInput name=\"b\" bindValueTo=\"$s[4]\"/>"'
            - 'no info at "$s[1]"'
            - 'no info at "$s[4]"'
            - 'no info at "from=\"$from\""'
            - 'no info at "step=\"$step\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "from=\"$from\""'
            - 'no info at "step=\"$step\""'
```

```yaml case
name: an authored list is not fixed
doenetML: <list name="l">1 2</list><graph><point name="P">($l[1], 0)</point></graph><p>$P</p>
expect: { shows: "1, 2 [graph] (1,0)" }
steps:
    - do: drag
      name: P
      to: [3, 4]
      expect: { shows: "3, 2 [graph] (3,4)" }
```

```yaml case
principle: ACTIONS-1.2
name: a repeatForSequence's value is fixed against an input, a warning at the binding, and against an updateValue, an error at load
doenetML: |
    <mathInput name="free"/>
    <repeatForSequence from="5" to="6" valueName="v" name="r"><mathInput name="mv" bindValueTo="$v"/></repeatForSequence>
    <updateValue name="uv" target="$r[2].v" newValue="100"/>
expect:
    shows: "[] [5], [6] ⟦⟧"
    diagnostics:
        - { level: error, marks: '<updateValue name="uv" target="$r[2].v" newValue="100"/>' }
        - { level: warning, marks: '<mathInput name="mv" bindValueTo="$v"/>' }
steps:
    - do: typeMath
      name: r[1].mv
      value: "9"
      expect:
          shows: "[] [5], [6] ⟦⟧"
          diagnostics:
              - { level: error, marks: '<updateValue name="uv" target="$r[2].v" newValue="100"/>' }
              - { level: warning, marks: '<mathInput name="mv" bindValueTo="$v"/>' }
    - do: typeMath
      name: free
      value: "9"
      expect:
          shows: "[9] [5], [6] ⟦⟧"
          diagnostics:
              - { level: error, marks: '<updateValue name="uv" target="$r[2].v" newValue="100"/>' }
              - { level: warning, marks: '<mathInput name="mv" bindValueTo="$v"/>' }
expectedFailures:
    js:
        ref: "#4120, #3178"
        reason: "no error at load: the updateValue is a button whose click silently changes nothing; and no warning at the binding"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<updateValue name=\"uv\"'
            - 'after the load: no warning at "<mathInput name=\"mv\" bindValueTo=\"$v\"/>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no error at "<updateValue name=\"uv\"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mv\" bindValueTo=\"$v\"/>"'
            - "after step 2 (typeMath): shows"
            - 'after step 2 (typeMath): no error at "<updateValue name=\"uv\"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mv\" bindValueTo=\"$v\"/>"'
```

```yaml case
principle: LISTS-1.2
name: a list operator's result is generated and takes no change
doenetML: |
    <cumulativeSum name="cum">1 2 3</cumulativeSum>
    <mathInput name="mi" bindValueTo="$cum[2]"/>
    <mathInput name="free" prefill="1"/>
    <p>$cum|$free</p>
expect: { shows: "1, 3, 6 [3] [1] 1, 3, 6|1" }
steps:
    - { do: typeMath, name: mi, value: "10", expect: { shows: "1, 3, 6 [3] [1] 1, 3, 6|1" } }
    - { do: typeMath, name: free, value: "2", expect: { shows: "1, 3, 6 [3] [2] 1, 3, 6|2" } }
```

```yaml case
name: 'a repeatForSequence''s value and index take a drag with fixed="false" on it, and what is computed from them follows'
doenetML: |
    <setup><function name="f" variables="t">t^2/2</function></setup>
    <graph>
      <repeatForSequence name="r1" from="1" to="3" valueName="v" fixed="false"><point name="P">($v,1)</point></repeatForSequence>
      <repeatForSequence name="r2" from="1" to="3" valueName="v" fixed="false"><point name="P">($v,$$f($v))</point></repeatForSequence>
      <repeatForSequence name="r3" from="1" to="3" valueName="v" fixed="false"><point name="P">($v,$v^2/2)</point></repeatForSequence>
      <repeatForSequence name="r4" from="1" to="3" valueName="v" fixed="false"><point name="P">($v+1,1)</point></repeatForSequence>
      <repeatForSequence name="r5" from="1" to="3" indexName="i" fixed="false"><point name="P">($i,1)</point></repeatForSequence>
      <repeatForSequence name="r6" from="1" to="3" valueName="v" indexName="i" fixed="false"><point name="P">($v,$i)</point></repeatForSequence>
    </graph>
    <p>$r1[1].P $r1[2].P $r1[3].P $r2[1].P $r2[2].P $r2[3].P $r3[1].P $r3[2].P $r3[3].P $r4[1].P $r4[2].P $r4[3].P $r5[1].P $r5[2].P $r5[3].P $r6[1].P $r6[2].P $r6[3].P</p>
expect:
    renders:
        r1[1].P: { coords: [1, 1] }
        r1[2].P: { coords: [2, 1] }
        r1[3].P: { coords: [3, 1] }
        r2[1].P: { coords: [1, 0.5] }
        r2[2].P: { coords: [2, 2] }
        r2[3].P: { coords: [3, 4.5] }
        r3[1].P: { coords: [1, 0.5] }
        r3[2].P: { coords: [2, 2] }
        r3[3].P: { coords: [3, 4.5] }
        r4[1].P: { coords: [2, 1] }
        r4[2].P: { coords: [3, 1] }
        r4[3].P: { coords: [4, 1] }
        r5[1].P: { coords: [1, 1] }
        r5[2].P: { coords: [2, 1] }
        r5[3].P: { coords: [3, 1] }
        r6[1].P: { coords: [1, 1] }
        r6[2].P: { coords: [2, 2] }
        r6[3].P: { coords: [3, 3] }
steps:
    - do: drag
      name: r1[2].P
      to: [7, 8]
      expect:
          renders:
              r1[1].P: { coords: [1, 1] }
              r1[2].P: { coords: [7, 8] }
              r1[3].P: { coords: [3, 1] }
    - do: drag
      name: r2[2].P
      to: [7, 8]
      expect:
          renders:
              r2[1].P: { coords: [1, 0.5] }
              r2[2].P: { coords: [7, 24.5] }
              r2[3].P: { coords: [3, 4.5] }
    - do: drag
      name: r3[2].P
      to: [7, 8]
      expect:
          renders:
              r3[1].P: { coords: [1, 0.5] }
              r3[2].P: { coords: [7, 24.5] }
              r3[3].P: { coords: [3, 4.5] }
    - do: drag
      name: r4[2].P
      to: [7, 8]
      expect:
          renders:
              r4[1].P: { coords: [2, 1] }
              r4[2].P: { coords: [7, 8] }
              r4[3].P: { coords: [4, 1] }
    - do: drag
      name: r5[2].P
      to: [7, 8]
      expect:
          renders:
              r5[1].P: { coords: [1, 1] }
              r5[2].P: { coords: [7, 8] }
              r5[3].P: { coords: [3, 1] }
    - do: drag
      name: r6[2].P
      to: [7, 8]
      expect:
          renders:
              r6[1].P: { coords: [1, 1] }
              r6[2].P: { coords: [7, 8] }
              r6[3].P: { coords: [3, 3] }
```

```yaml case
name: 'a repeatForSequence''s value and index take a drag in a group with fixed="false"'
doenetML: |
    <setup><function name="f" variables="t">t^2/2</function></setup>
    <graph>
      <group fixed="false"><repeatForSequence name="r1" from="1" to="3" valueName="v"><point name="P">($v,1)</point></repeatForSequence></group>
      <group fixed="false"><repeatForSequence name="r2" from="1" to="3" valueName="v"><point name="P">($v,$$f($v))</point></repeatForSequence></group>
      <group fixed="false"><repeatForSequence name="r3" from="1" to="3" valueName="v"><point name="P">($v,$v^2/2)</point></repeatForSequence></group>
      <group fixed="false"><repeatForSequence name="r4" from="1" to="3" valueName="v"><point name="P">($v+1,1)</point></repeatForSequence></group>
      <group fixed="false"><repeatForSequence name="r5" from="1" to="3" indexName="i"><point name="P">($i,1)</point></repeatForSequence></group>
      <group fixed="false"><repeatForSequence name="r6" from="1" to="3" valueName="v" indexName="i"><point name="P">($v,$i)</point></repeatForSequence></group>
    </graph>
    <p>$r1[1].P $r1[2].P $r1[3].P $r2[1].P $r2[2].P $r2[3].P $r3[1].P $r3[2].P $r3[3].P $r4[1].P $r4[2].P $r4[3].P $r5[1].P $r5[2].P $r5[3].P $r6[1].P $r6[2].P $r6[3].P</p>
expect:
    renders:
        r1[1].P: { coords: [1, 1] }
        r1[2].P: { coords: [2, 1] }
        r1[3].P: { coords: [3, 1] }
        r2[1].P: { coords: [1, 0.5] }
        r2[2].P: { coords: [2, 2] }
        r2[3].P: { coords: [3, 4.5] }
        r3[1].P: { coords: [1, 0.5] }
        r3[2].P: { coords: [2, 2] }
        r3[3].P: { coords: [3, 4.5] }
        r4[1].P: { coords: [2, 1] }
        r4[2].P: { coords: [3, 1] }
        r4[3].P: { coords: [4, 1] }
        r5[1].P: { coords: [1, 1] }
        r5[2].P: { coords: [2, 1] }
        r5[3].P: { coords: [3, 1] }
        r6[1].P: { coords: [1, 1] }
        r6[2].P: { coords: [2, 2] }
        r6[3].P: { coords: [3, 3] }
steps:
    - do: drag
      name: r1[2].P
      to: [7, 8]
      expect:
          renders:
              r1[1].P: { coords: [1, 1] }
              r1[2].P: { coords: [7, 8] }
              r1[3].P: { coords: [3, 1] }
    - do: drag
      name: r2[2].P
      to: [7, 8]
      expect:
          renders:
              r2[1].P: { coords: [1, 0.5] }
              r2[2].P: { coords: [7, 24.5] }
              r2[3].P: { coords: [3, 4.5] }
    - do: drag
      name: r3[2].P
      to: [7, 8]
      expect:
          renders:
              r3[1].P: { coords: [1, 0.5] }
              r3[2].P: { coords: [7, 24.5] }
              r3[3].P: { coords: [3, 4.5] }
    - do: drag
      name: r4[2].P
      to: [7, 8]
      expect:
          renders:
              r4[1].P: { coords: [2, 1] }
              r4[2].P: { coords: [7, 8] }
              r4[3].P: { coords: [4, 1] }
    - do: drag
      name: r5[2].P
      to: [7, 8]
      expect:
          renders:
              r5[1].P: { coords: [1, 1] }
              r5[2].P: { coords: [7, 8] }
              r5[3].P: { coords: [3, 1] }
    - do: drag
      name: r6[2].P
      to: [7, 8]
      expect:
          renders:
              r6[1].P: { coords: [1, 1] }
              r6[2].P: { coords: [7, 8] }
              r6[3].P: { coords: [3, 3] }
```

```yaml case
name: 'a repeatForSequence''s value and index are fixed: a drag moves only the coordinates that don''t read them'
doenetML: |
    <setup><function name="f" variables="t">t^2/2</function></setup>
    <graph>
      <repeatForSequence name="r1" from="1" to="3" valueName="v"><point name="P">($v,1)</point></repeatForSequence>
      <repeatForSequence name="r2" from="1" to="3" indexName="i"><point name="P">($i,1)</point></repeatForSequence>
      <repeatForSequence name="r3" from="1" to="3" valueName="v"><point name="P">($v,$$f($v))</point></repeatForSequence>
    </graph>
    <p>$r1[1].P $r1[2].P $r1[3].P $r2[1].P $r2[2].P $r2[3].P $r3[1].P $r3[2].P $r3[3].P</p>
expect:
    renders:
        r1[1].P: { coords: [1, 1] }
        r1[2].P: { coords: [2, 1] }
        r1[3].P: { coords: [3, 1] }
        r2[1].P: { coords: [1, 1] }
        r2[2].P: { coords: [2, 1] }
        r2[3].P: { coords: [3, 1] }
        r3[1].P: { coords: [1, 0.5] }
        r3[2].P: { coords: [2, 2] }
        r3[3].P: { coords: [3, 4.5] }
steps:
    - do: drag
      name: r1[2].P
      to: [7, 8]
      expect:
          renders:
              r1[1].P: { coords: [1, 1] }
              r1[2].P: { coords: [2, 8] }
              r1[3].P: { coords: [3, 1] }
    - do: drag
      name: r2[2].P
      to: [7, 8]
      expect:
          renders:
              r2[1].P: { coords: [1, 1] }
              r2[2].P: { coords: [2, 8] }
              r2[3].P: { coords: [3, 1] }
    - do: drag
      name: r3[2].P
      to: [7, 8]
      expect:
          renders:
              r3[1].P: { coords: [1, 0.5] }
              r3[2].P: { coords: [2, 2] }
              r3[3].P: { coords: [3, 4.5] }
```

```yaml case
name: 'a repeat''s index takes a drag with fixed="false", and its value only where its for does'
doenetML: |
    <setup><sequence name="q" from="1" to="3"/><sequence name="w" from="1" to="3" fixed="false"/></setup>
    <graph>
      <repeat name="a" for="$q" valueName="v" indexName="i" fixed="false"><point name="P">($i,$v)</point></repeat>
      <group fixed="false"><repeat name="b" for="$q" valueName="v" indexName="i"><point name="P">($i,$v)</point></repeat></group>
      <repeat name="c" for="$w" valueName="v"><point name="P">($v,1)</point></repeat>
      <repeat name="d" for="$q" valueName="v" fixed="false"><point name="P">($v,1)</point></repeat>
      <group fixed="false"><repeat name="e" for="$q" valueName="v"><point name="P">($v,1)</point></repeat></group>
    </graph>
    <p name="p">$q; $w</p>
    <p>$a[1].P $a[2].P $a[3].P $b[1].P $b[2].P $b[3].P $c[1].P $c[2].P $c[3].P $d[1].P $d[2].P $d[3].P $e[1].P $e[2].P $e[3].P</p>
expect:
    showsOf:
        - { name: p, shows: "1, 2, 3; 1, 2, 3" }
steps:
    - do: drag
      name: a[2].P
      to: [7, 8]
      expect:
          showsOf:
              - { name: p, shows: "1, 2, 3; 1, 2, 3" }
          renders:
              a[2].P: { coords: [7, 2] }
    - do: drag
      name: b[2].P
      to: [7, 8]
      expect:
          showsOf:
              - { name: p, shows: "1, 2, 3; 1, 2, 3" }
          renders:
              b[2].P: { coords: [7, 2] }
    - do: drag
      name: c[2].P
      to: [7, 8]
      expect:
          showsOf:
              - { name: p, shows: "1, 2, 3; 1, 7, 3" }
          renders:
              c[2].P: { coords: [7, 8] }
    - do: drag
      name: d[2].P
      to: [7, 8]
      expect:
          showsOf:
              - { name: p, shows: "1, 2, 3; 1, 7, 3" }
          renders:
              d[2].P: { coords: [2, 8] }
    - do: drag
      name: e[2].P
      to: [7, 8]
      expect:
          showsOf:
              - { name: p, shows: "1, 2, 3; 1, 7, 3" }
          renders:
              e[2].P: { coords: [2, 8] }
expectedFailures:
    cells:
        ref: "#4847"
        reason: "fixed=\"false\" is ignored: the value or index takes no change"
        fails:
            - 'after step 1 (drag): renders a[2].P: coords is'
            - 'after step 2 (drag): renders b[2].P: coords is'
```

```yaml case
name: 'a number, math or letters value takes what is typed into an input with fixed="false"'
doenetML: |
    <p name="p1"><repeatForSequence name="r1" from="1" to="3" valueName="v" fixed="false"><math>$v+1</math></repeatForSequence></p>
    <p name="p2"><group fixed="false"><repeatForSequence name="r2" from="1" to="3" valueName="v"><math>$v+1</math></repeatForSequence></group></p>
    <p name="p3"><repeatForSequence name="r3" type="math" from="x" step="y" length="3" valueName="v" fixed="false"><math>$v</math></repeatForSequence></p>
    <p name="p4"><group fixed="false"><repeatForSequence name="r4" type="math" from="x" step="y" length="3" valueName="v"><math>$v</math></repeatForSequence></group></p>
    <p name="p5"><repeatForSequence name="r5" type="letters" from="a" to="c" valueName="v" fixed="false"><text>$v</text></repeatForSequence></p>
    <p name="p6"><group fixed="false"><repeatForSequence name="r6" type="letters" from="a" to="c" valueName="v"><text>$v</text></repeatForSequence></group></p>
    <mathInput name="i1" bindValueTo="$r1[2]"/><mathInput name="i2" bindValueTo="$r2[2]"/><mathInput name="i3" bindValueTo="$r3[2]"/><mathInput name="i4" bindValueTo="$r4[2]"/><textInput name="i5" bindValueTo="$r5[2]"/><textInput name="i6" bindValueTo="$r6[2]"/>
expect:
    showsOf:
        - { name: p1, shows: "1 + 1, 2 + 1, 3 + 1" }
        - { name: p2, shows: "1 + 1, 2 + 1, 3 + 1" }
        - { name: p3, shows: "x, x + y, x + 2 y" }
        - { name: p4, shows: "x, x + y, x + 2 y" }
        - { name: p5, shows: "a, b, c" }
        - { name: p6, shows: "a, b, c" }
steps:
    - do: typeMath
      name: i1
      value: "8"
      expect:
          showsOf:
              - { name: p1, shows: "1 + 1, 7 + 1, 3 + 1" }
    - do: typeMath
      name: i2
      value: "8"
      expect:
          showsOf:
              - { name: p2, shows: "1 + 1, 7 + 1, 3 + 1" }
    - do: typeMath
      name: i3
      value: z
      expect:
          showsOf:
              - { name: p3, shows: "x, z, x + 2 y" }
    - do: typeMath
      name: i4
      value: z
      expect:
          showsOf:
              - { name: p4, shows: "x, z, x + 2 y" }
    - do: typeText
      name: i5
      value: zz
      expect:
          showsOf:
              - { name: p5, shows: "a, zz, c" }
    - do: typeText
      name: i6
      value: zz
      expect:
          showsOf:
              - { name: p6, shows: "a, zz, c" }
```

```yaml case
name: 'fixed="false" on what a repeatForSequence repeats doesn''t unfix its value'
doenetML: |
    <graph>
      <repeatForSequence name="r1" from="1" to="3" valueName="v"><point name="P" fixed="false">($v,1)</point></repeatForSequence>
      <group fixed="false"><repeatForSequence name="r2" from="1" to="3" valueName="v"><point name="P" fixed="true">($v,1)</point></repeatForSequence></group>
      <group fixed="false"><repeatForSequence name="r3" from="1" to="3" valueName="v"><point name="P">($v,1)</point></repeatForSequence></group>
    </graph>
    <p name="p"><repeatForSequence name="r4" from="1" to="3" valueName="v"><math fixed="false">$v+1</math></repeatForSequence></p>
    <mathInput name="mi" bindValueTo="$r4[2]"/>
    <p>$r1[1].P $r1[2].P $r1[3].P $r2[1].P $r2[2].P $r2[3].P $r3[1].P $r3[2].P $r3[3].P</p>
expect:
    showsOf:
        - { name: p, shows: "1 + 1, 2 + 1, 3 + 1" }
    diagnostics: [{ level: warning, marks: '<mathInput name="mi" bindValueTo="$r4[2]"/>' }]
steps:
    - do: drag
      name: r1[2].P
      to: [7, 8]
      expect:
          showsOf:
              - { name: p, shows: "1 + 1, 2 + 1, 3 + 1" }
          renders:
              r1[1].P: { coords: [1, 1] }
              r1[2].P: { coords: [2, 8] }
              r1[3].P: { coords: [3, 1] }
    - do: drag
      name: r2[2].P
      to: [7, 8]
      expect:
          showsOf:
              - { name: p, shows: "1 + 1, 2 + 1, 3 + 1" }
          renders:
              r2[1].P: { coords: [1, 1] }
              r2[2].P: { coords: [2, 1] }
              r2[3].P: { coords: [3, 1] }
    - do: drag
      name: r3[2].P
      to: [7, 8]
      expect:
          showsOf:
              - { name: p, shows: "1 + 1, 2 + 1, 3 + 1" }
          renders:
              r3[1].P: { coords: [1, 1] }
              r3[2].P: { coords: [7, 8] }
              r3[3].P: { coords: [3, 1] }
    - do: typeMath
      name: mi
      value: "8"
      expect:
          showsOf:
              - { name: p, shows: "1 + 1, 2 + 1, 3 + 1" }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the binding"
        fails:
            - 'no warning at "<mathInput name=\"mi\" bindValueTo=\"$r4[2]\"/>"'
```

```yaml case
name: 'the numbers a selectRandomNumbers, sampleRandomNumbers, selectPrimeNumbers or samplePrimeNumbers picks take a drag with fixed="false"'
doenetML: |
    <p><selectRandomNumbers name="a1" fixed="false"/>
      <selectRandomNumbers name="a2" type="gaussian" fixed="false"/>
      <selectRandomNumbers name="a3" from="0" to="10" numToSelect="2" fixed="false"/>
      <sampleRandomNumbers name="a4" from="0" to="10" fixed="false"/>
      <sampleRandomNumbers name="a5" from="0" to="10" numSamples="2" fixed="false"/>
      <selectPrimeNumbers name="a6" to="20" fixed="false"/>
      <samplePrimeNumbers name="a7" to="20" fixed="false"/></p>
    <graph>
      <point name="P1">($a1,2)</point>
      <point name="P2">($a2,2)</point>
      <point name="P3">($a3)</point>
      <point name="P4">($a4,2)</point>
      <point name="P5">($a5)</point>
      <point name="P6">($a6,2)</point>
      <point name="P7">($a7,2)</point>
      <point name="free">(0,0)</point>
    </graph>
expect:
    renders:
        free: { coords: [0, 0] }
steps:
    - do: drag
      name: P1
      to: [7, 8]
      expect:
          renders:
              P1: { coords: [7, 8] }
    - do: drag
      name: P2
      to: [7, 8]
      expect:
          renders:
              P2: { coords: [7, 8] }
    - do: drag
      name: P3
      to: [7, 8]
      expect:
          renders:
              P3: { coords: [7, 8] }
    - do: drag
      name: P4
      to: [7, 8]
      expect:
          renders:
              P4: { coords: [7, 8] }
    - do: drag
      name: P5
      to: [7, 8]
      expect:
          renders:
              P5: { coords: [7, 8] }
    - do: drag
      name: P6
      to: [7, 8]
      expect:
          renders:
              P6: { coords: [7, 8] }
    - do: drag
      name: P7
      to: [7, 8]
      expect:
          renders:
              P7: { coords: [7, 8] }
```

```yaml case
name: 'what a selectFromSequence or a select picks, and a sequence''s entries, take a drag with fixed="false"'
doenetML: |
    <p><selectFromSequence name="a1" from="1" to="10" fixed="false"/>
      <selectFromSequence name="a2" from="1" to="10" numToSelect="2" fixed="false"/>
      <selectFromSequence name="a3" from="1" to="10" numToSelect="2" fixed="false"/>
      <select name="a4" fixed="false">1 2 3</select>
      <select name="a5" type="number" fixed="false">1 2 3</select>
      <sequence name="a6" from="1" to="3" fixed="false"/>
      <sequence name="a7" from="1" to="2" fixed="false"/></p>
    <graph>
      <point name="P1">($a1,2)</point>
      <point name="P2">($a2[1],$a2[2])</point>
      <point name="P3">($a3)</point>
      <point name="P4">($a4,2)</point>
      <point name="P5">($a5,2)</point>
      <point name="P6">($a6[2],2)</point>
      <point name="P7">($a7)</point>
      <point name="free">(0,0)</point>
    </graph>
expect:
    renders:
        free: { coords: [0, 0] }
steps:
    - do: drag
      name: P1
      to: [7, 8]
      expect:
          renders:
              P1: { coords: [7, 8] }
    - do: drag
      name: P2
      to: [7, 8]
      expect:
          renders:
              P2: { coords: [7, 8] }
    - do: drag
      name: P3
      to: [7, 8]
      expect:
          renders:
              P3: { coords: [7, 8] }
    - do: drag
      name: P4
      to: [7, 8]
      expect:
          renders:
              P4: { coords: [7, 8] }
    - do: drag
      name: P5
      to: [7, 8]
      expect:
          renders:
              P5: { coords: [7, 8] }
    - do: drag
      name: P6
      to: [7, 8]
      expect:
          renders:
              P6: { coords: [7, 8] }
    - do: drag
      name: P7
      to: [7, 8]
      expect:
          renders:
              P7: { coords: [7, 8] }
expectedFailures:
    cells:
        ref: "#4849, #3892, #3799"
        reason: "a point written as `($a)` of two picks is an arity error; fixed=\"false\" is ignored"
        fails:
            - "after the load: unexpected error cells-arity-mismatch at \"<point name=\\\"P3\\\">($a3)</point>\": prop 'x' of <point> expects 1 cell(s) but the reference supplies 2"
            - "after step 1 (drag): unexpected error cells-arity-mismatch at \"<point name=\\\"P3\\\">($a3)</point>\": prop 'x' of <point> expects 1 cell(s) but the reference supplies 2"
            - "after step 2 (drag): unexpected error cells-arity-mismatch at \"<point name=\\\"P3\\\">($a3)</point>\": prop 'x' of <point> expects 1 cell(s) but the reference supplies 2"
            - 'after step 3 (drag): Error: no drag for a <_error>'
```

```yaml case
name: 'a sampler with fixed="false" in each iteration of a repeat takes a drag there alone'
doenetML: |
    <graph><repeatForSequence name="r" from="1" to="3" valueName="v"><selectRandomNumbers name="a" from="1" to="1" fixed="false"/><point name="P">($a,$v)</point></repeatForSequence></graph>
    <p name="p">$r[1].P $r[2].P $r[3].P</p>
expect:
    showsOf:
        - { name: p, shows: "(1, 1) (1, 2) (1, 3)" }
steps:
    - do: drag
      name: r[2].P
      to: [7, 8]
      expect:
          showsOf:
              - { name: p, shows: "(1, 1) (7, 2) (1, 3)" }
```

```yaml case
name: an extend of a sequence's entry or a repeat's value is fixed, a copy of it or of that extend isn't, nor an extend of an entry of a sequence written fixed="false"
principle: [COPIES-1.5, INHERITANCE-1.6]
doenetML: |
    <setup><sequence name="s" length="2"/><sequence name="sf" length="2" fixed="false"/></setup>
    <p><number extend="$s[1]" name="e"/> <number copy="$s[1]" name="c"/> <number copy="$e" name="ce"/> <number extend="$sf[1]" name="ef"/></p>
    <p><repeatForSequence name="r" length="1" valueName="i"><number extend="$i" name="ei"/> <number copy="$i" name="ci"/></repeatForSequence></p>
    <p name="p">$e.fixed $c.fixed $ef.fixed|$r[1].ci.fixed</p>
    <p name="q">$ce.fixed</p>
    <p name="t">$r[1].ei.fixed</p>
expect: { showsOf: [{ name: p, shows: "true false false|false" }, { name: q, shows: "false" }, { name: t, shows: "true" }] }
expectedFailures:
    cells:
        ref: "#4999, #3803"
        reason: "an extend of a repeat's value isn't fixed"
        fails:
            - 'after the load: t shows'
```

```yaml case
name: 'what a selection or a sample picks, given to a copy of a module, is fixed there, and takes a drag through the module with fixed="false"'
doenetML: |
    <setup><module name="m"><moduleAttributes><list type="number" name="values">1 2</list></moduleAttributes><graph><point name="P">($values[1],0)</point><point name="Q">($values[2],0)</point></graph></module></setup>
    <p name="p"><selectRandomNumbers name="a" type="discreteUniform" from="4" to="4" numToSelect="2"/>|<selectRandomNumbers name="b" type="discreteUniform" from="5" to="5" numToSelect="2" fixed="false"/>|<sampleRandomNumbers name="c" type="discreteUniform" from="6" to="6" numSamples="2" fixed="false"/></p>
    <module name="ma" copy="$m" values="$a"/><module name="mb" copy="$m" values="$b"/><module name="mc" copy="$m" values="$c"/>
expect:
    showsOf: [{ name: p, shows: "4, 4|5, 5|6, 6" }]
steps:
    - { do: drag, name: ma.P, to: [9, 0], expect: { showsOf: [{ name: p, shows: "4, 4|5, 5|6, 6" }] } }
    - { do: drag, name: mb.P, to: [9, 0], expect: { showsOf: [{ name: p, shows: "4, 4|9, 5|6, 6" }] } }
    - { do: drag, name: mb.Q, to: [-3, 0], expect: { showsOf: [{ name: p, shows: "4, 4|9, -3|6, 6" }] } }
    - { do: drag, name: mc.Q, to: [-2, 0], expect: { showsOf: [{ name: p, shows: "4, 4|9, -3|6, -2" }] } }
```

### INHERITANCE-1.15: a reader's style overrides win over the author's palette and style definitions, and a change to them shows at once

**Rule.** A reader can ask, through the page that shows the document, for styles they tell apart
better: a palette, by name, that the whole document is drawn in, and values for a style number (a
marker color, a line color, a text color). These win over the author's `<stylePalette>` and
`<styleDefinition>`s, in every section. A reader's palette replaces the document's styles: an
authored `<stylePalette>` and every `<styleDefinition>` are set aside, and a style number past the
palette's last style cycles back onto it; a palette name that isn't one is ignored, and so is a value for
a key that isn't a style's. A reader's value
replaces that one value of its style, on top of the reader's palette or, without one, of the
author's styles; the values the reader doesn't give stay as they were, except that a color given for
the light theme without its `…DarkMode` partner gives the dark theme one made from it, as an
author's does (`styleDefinition.dark-mode`). A style attribute written on one object, such as a
point's `markerStyle` or a line's `lineWidth`, wins over the reader's value for that key; the
reader's values for the keys the object doesn't write still apply. An object's style description is
made from what it is drawn in, the reader's colors included. A reader's palette, like any palette,
restyles styles 1 and up, and a reader's values for style 0 are ignored: a label in style 0, the
page's text, keeps the page's text color. When the reader changes their overrides, or clears them,
the document is drawn in the new styles at once, or in the author's again.

**Examples.** Each is drawn with the reader's overrides given.
| Written | Overrides | Result |
|---|---|---|
| `<setup><styleDefinition styleNumber="1" markerColor="green"/></setup><graph><point name="P">(1,2)</point></graph><p>The $P.styleDescription point.</p>` | style 1: `markerColor` purple | draws `P` purple, and shows `[graph] The purple point.` |
| `<setup><stylePalette palette="okabeIto"/></setup><graph><line name="l" through="(0,0) (1,1)"/><line name="m" styleNumber="6" through="(0,1) (1,2)"/></graph>` | palette `grayscale` | draws `l` in the gray palette's style 1, black, and `m`, past its four styles, in its style 2 |
| `<graph><point name="P">(1,2)<label styleNumber="0">A</label></point></graph>` | palette `grayscale` | draws `A` in the page's text color, black |
| `<p><text name="t">a</text> <text name="u" styleNumber="1">b</text></p>` | palette `okabeIto` | draws `a` in the page's text color, black, and `b` in the palette's style 1, `#0072b2` |
| `<graph><point name="P" markerStyle="diamond">(1,2)</point><point name="Q">(3,4)</point></graph>` | style 1: `markerStyle` triangle, `markerColor` purple | draws `P` a purple diamond and `Q` a purple triangle |
| `<graph><point name="P">(1,2)<label styleNumber="0">A</label></point></graph>` | style 0: `textColor` red | draws `A` in the page's text color, black |

**Exceptions.** Which style an object has: INHERITANCE-1.5. What a style draws: INHERITANCE-1.11.

**Why.** A reader who can't tell the author's colors apart needs to change them for the whole
document at once: every object of a style changes together, so the distinctions the author drew
survive in colors the reader can see, as far as the palette has styles for them. Cycling has a cost:
under a palette of four styles, styles 1 and 5 are drawn the same, so a document that uses both
loses that distinction. An author's styles were chosen against other colors, so a
reader's palette sets them aside. The page's text is not one of the distinctions, so a reader's
values for style 0 have nothing to change. A style attribute written on one object is an author's
per-component override; such overrides are for appearance, not meaning, and the non-color ones
don't follow a reader's remapping, so the distinctions a reader needs stay in the style numbers.

**Related.** INHERITANCE-1.5, INHERITANCE-1.11, INHERITANCE-1.13, INHERITANCE-1.14.

**Status.** Holds. Decided in #3250: a style attribute written on one object wins over the reader's
value for that key, and a reader's values for style 0 are ignored.

**Cases.**

```yaml case
name: a reader's value for a style wins over the author's style definitions, in a section too, and the description names it
doenetML: |
    <setup><styleDefinition styleNumber="1" markerColor="green"/></setup>
    <graph><point name="P">(1,2)</point><point name="Q" styleNumber="2">(3,4)</point></graph>
    <p name="p">The $P.styleDescription point.</p>
    <section name="s">
      <setup><styleDefinition styleNumber="1" markerColor="orange"/></setup>
      <graph><point name="R">(1,2)</point></graph>
    </section>
styleOverrides: { styles: { 1: { markerColor: purple } } }
expect:
    renders:
        P: { style: { markerColor: purple } }
        Q: { style: { markerColor: "#D4042D" } }
        s.R: { style: { markerColor: purple } }
    showsOf:
        - { name: p, shows: The purple point. }
```

```yaml case
name: a description is made from the reader's color, not from a word given with it
doenetML: |
    <graph><point name="P">(1,2)</point></graph>
    <p name="p">The $P.styleDescription point.</p>
styleOverrides: { styles: { 1: { markerColor: purple, markerColorWord: green } } }
expect:
    renders:
        P: { style: { markerColor: purple } }
    showsOf:
        - { name: p, shows: The purple point. }
```

```yaml case
name: a reader's palette sets aside the author's palette and definitions, and a style past its last cycles onto it
doenetML: |
    <setup><stylePalette palette="okabeIto"/><styleDefinition styleNumber="1" lineColor="orange"/></setup>
    <graph>
      <line name="l" through="(0,0) (1,1)"/>
      <line name="m" styleNumber="6" through="(0,1) (1,2)"/>
      <point name="P">(1,2)</point>
    </graph>
    <p name="p">The $P.styleDescription point.</p>
styleOverrides: { palette: grayscale }
expect:
    renders:
        l: { style: { lineColor: "#000000" } }
        m: { style: { lineColor: "#323232" } }
        P: { style: { markerColor: "#000000" } }
    showsOf:
        - { name: p, shows: The black point. }
```

```yaml case
name: a reader's values apply on top of the reader's palette, which replaces a section's own palette too
doenetML: |
    <graph><point name="P">(1,2)</point><line name="l" through="(0,0) (1,1)"/></graph>
    <section name="s">
      <setup><stylePalette palette="okabeIto"/></setup>
      <graph><point name="Q">(1,2)</point><line name="m" through="(0,0) (1,1)"/></graph>
    </section>
styleOverrides: { palette: grayscale, styles: { 1: { markerColor: purple } } }
expect:
    renders:
        P: { style: { markerColor: purple } }
        l: { style: { lineColor: "#000000" } }
        s.Q: { style: { markerColor: purple } }
        s.m: { style: { lineColor: "#000000" } }
```

```yaml case
name: a reader's values apply on top of an author's palette
doenetML: |
    <setup><stylePalette palette="okabeIto"/></setup>
    <graph><point name="P">(1,2)</point><line name="l" through="(0,0) (1,1)"/></graph>
styleOverrides: { styles: { 1: { markerColor: purple } } }
expect:
    renders:
        P: { style: { markerColor: purple } }
        l: { style: { lineColor: "#0072b2" } }
```

```yaml case
name: a palette name that isn't one is ignored, and the reader's values still apply
doenetML: <graph><line name="l" through="(0,0) (1,1)"/><point name="P">(1,2)</point></graph>
styleOverrides: { palette: sepia, styles: { 1: { markerColor: purple } } }
expect:
    renders:
        l: { style: { lineColor: "#1f5dff" } }
        P: { style: { markerColor: purple } }
```

```yaml case
name: a label in style 0 keeps the page's text color under a reader's palette and values for style 1
doenetML: |
    <graph>
      <point name="P">(1,2)<label styleNumber="0">A</label></point>
      <point name="Q">(3,4)<label>B</label></point>
    </graph>
styleOverrides: { palette: grayscale, styles: { 1: { textColor: purple } } }
expect:
    renders:
        P: { style: { labelColor: black, labelColorDarkMode: white } }
        Q: { style: { labelColor: purple } }
```

```yaml case
name: a text in style 0 keeps the page's text color under a reader's palette, and texts in a style take the reader's text colors
doenetML: <p><text name="t">a</text> <text name="one" styleNumber="1">b</text> <text name="two" styleNumber="2">c</text></p>
styleOverrides: { palette: okabeIto, styles: { 2: { textColor: purple } } }
expect:
    renders:
        t: { textColor: black, textColorDarkMode: white }
        one: { textColor: "#0072b2" }
        two: { textColor: purple }
```

```yaml case
name: a style attribute written on an object wins over the reader's value for that key, and the reader's other values still apply
doenetML: |
    <graph>
      <point name="P" markerStyle="diamond">(1,2)</point>
      <point name="Q">(3,4)</point>
      <line name="l" lineWidth="5" through="(0,0) (1,1)"/>
      <line name="m" through="(0,1) (1,2)"/>
    </graph>
styleOverrides:
    { styles: { 1: { markerStyle: triangle, markerColor: purple, lineWidth: 1, lineColor: orange } } }
expect:
    renders:
        P: { style: { markerStyle: diamond, markerColor: purple } }
        Q: { style: { markerStyle: triangle, markerColor: purple } }
        l: { style: { lineWidth: 5, lineColor: orange } }
        m: { style: { lineWidth: 1, lineColor: orange } }
```

```yaml case
name: a reader's values for style 0 are ignored, and a label in style 0 keeps the page's text color
doenetML: |
    <graph>
      <point name="P">(1,2)<label styleNumber="0">A</label></point>
      <point name="Q">(3,4)<label>B</label></point>
    </graph>
styleOverrides:
    { styles: { 0: { textColor: red, textColorDarkMode: red }, 1: { textColor: purple } } }
expect:
    renders:
        P: { style: { labelColor: black, labelColorDarkMode: white } }
        Q: { style: { labelColor: purple } }
```

```yaml case
name: a reader's change to their overrides is drawn at once, and clearing them draws the author's styles again
doenetML: |
    <setup><styleDefinition styleNumber="1" markerColor="green"/></setup>
    <graph>
      <point name="P">(1,2)</point>
      <line name="l" through="(0,0) (1,1)"/>
      <line name="m" styleNumber="6" through="(0,1) (1,2)"/>
    </graph>
expect:
    renders:
        P: { style: { markerColor: green } }
        l: { style: { lineColor: "#1f5dff" } }
        m: { style: { lineColor: "#636363" } }
steps:
    - do: setStyleOverrides
      styleOverrides: { styles: { 1: { markerColor: purple } } }
      expect:
          renders:
              P: { style: { markerColor: purple } }
              l: { style: { lineColor: "#1f5dff" } }
    - do: setStyleOverrides
      styleOverrides: { palette: grayscale }
      expect:
          renders:
              P: { style: { markerColor: "#000000" } }
              l: { style: { lineColor: "#000000" } }
              m: { style: { lineColor: "#323232" } }
    - do: setStyleOverrides
      styleOverrides: null
      expect:
          renders:
              P: { style: { markerColor: green } }
              l: { style: { lineColor: "#1f5dff" } }
              m: { style: { lineColor: "#636363" } }
```

---

```yaml case
# Pinning: no statement decides the exact dark-mode color made from a light one. Both cores agree.
name: a reader's color with no dark-mode partner gives the dark theme one made from it, and a key that isn't a style's changes nothing
doenetML: |
    <graph><point name="P">(1,2)</point></graph><p name="p">The $P.styleDescription point.</p>
styleOverrides: { styles: { 1: { markerColor: "#ff0000", sparkle: 3 } } }
expect:
    renders: { P: { style: { markerColor: "#ff0000", markerColorDarkMode: "#ff3333", markerSize: 5 } } }
    showsOf: [{ name: p, shows: The red point. }]
```

## Through references and copies

### INHERITANCE-1.6: a reference is fixed when its source is fixed, or when where it sits is fixed and it doesn't write `false`

**Rule.** A reference (`$x`, an `extend`, `$x.prop`, `$l[i]`) is fixed when its source is, for
whatever reason the source is: written on it, from its container, or generated. A point fixed only
by its graph makes every reference to it fixed, wherever the reference sits. A reference is also
fixed when where it sits is, unless `false` is written on it, as on any component
(INHERITANCE-1.5). `fixed="false"` written on a reference can't unfix a fixed source: the
reference then reports `true`, and a change through it is refused at the source. The same holds
for `fixLocation`.

**Examples.**
| Written | Result |
|---|---|
| `<graph fixed><point name="P">(1,2)</point></graph><graph><point name="Q" extend="$P"/></graph><p>$P $Q.fixed</p>` | shows `[graph] [graph] (1, 2) true`. Drag `Q` to (3, 4): the same |
| `<graph fixLocation><point name="P">(1,2)</point></graph><graph><point name="Q" extend="$P"/></graph><p>$P $Q.fixLocation</p>` | shows `[graph] [graph] (1, 2) true`. Drag `Q` to (3, 4): the same |
| `<graph fixed><point name="P">(1,2)</point></graph><graph><point name="Q" extend="$P" fixed="false"/></graph><p>$P $Q.fixed</p>` | shows `[graph] [graph] (1, 2) true`. Drag `Q` to (3, 4): the same |
| `<math name="m" fixed>1</math><math name="r" extend="$m" fixed="false"/><mathInput name="mi">$r</mathInput>` | shows `1 1 [1]`, a warning at the `<mathInput>` (INTERACTION-1.1). Type `5` in `mi`: the same |
| `<sequence name="s" from="1" to="2"/><math name="m" extend="$s[1]"/><p>$m.fixed</p>` | shows `1, 2 1 true` |
| `<math name="m" fixed>1</math><math name="r" extend="$m.value"/><p>$r.fixed</p>` | shows `1 1 true` |
| `<graph><point name="Q">(1,2)</point></graph><group fixLocation><graph><point name="GX" extend="$Q" fixLocation="false"/><point name="GR" extend="$Q"/></graph></group>` | `GX` can be dragged, and a drag of it moves `Q`; `GR` can't |

**Exceptions.** A `copy` is a new component: INHERITANCE-1.7. Where a change to a reference's
`fixed` lands: ATTRIBUTES-2.4. Every other attribute through a reference: INHERITANCE-1.5,
INHERITANCE-2.4.

**Why.** This is one of the two exceptions to INHERITANCE-1.5's rule for references. A change
through a reference lands on its source, and is refused there when the source is fixed; reading the
source's `fixed` is what makes the reference say so truthfully.

**Related.** INHERITANCE-1.1, INHERITANCE-1.5, INHERITANCE-2.4, ATTRIBUTES-2.4, PROPERTIES-1.1.

**Status.** Known violations: #3204 (`fixed="false"` on a linked reference reports `false`, and on a
`<math>`, `<number>` or `<text>` lets a write reach the fixed source), #3178 (the warning at a
binding that can never write isn't given).

**Cases.**

```yaml case
name: an extend of a point fixed by its graph is fixed elsewhere
doenetML: <graph fixed><point name="P">(1,2)</point></graph><graph><point name="Q" extend="$P"/></graph><p>$P $Q.fixed</p><graph><point name="free">(0,0)</point></graph>
expect: { shows: "[graph] [graph] (1,2) true [graph]" }
steps:
    - do: drag
      name: Q
      to: [3, 4]
      expect: { shows: "[graph] [graph] (1,2) true [graph]" }
    - do: drag
      name: free
      to: [1, 1]
      expect:
          renders:
              free: { coords: [1, 1] }
```

```yaml case
name: fixLocation through an extend
doenetML: <graph fixLocation><point name="P">(1,2)</point></graph><graph><point name="Q" extend="$P"/></graph><p>$P $Q.fixLocation</p><graph><point name="free">(0,0)</point></graph>
expect: { shows: "[graph] [graph] (1,2) true [graph]" }
steps:
    - do: drag
      name: Q
      to: [3, 4]
      expect: { shows: "[graph] [graph] (1,2) true [graph]" }
    - do: drag
      name: free
      to: [1, 1]
      expect:
          renders:
              free: { coords: [1, 1] }
```

```yaml case
name: fixed="false" on an extend can't unfix its source, and it reports true
doenetML: <graph fixed><point name="P">(1,2)</point></graph><graph><point name="Q" extend="$P" fixed="false"/></graph><p>$P $Q.fixed</p><graph><point name="free">(0,0)</point></graph>
expect: { shows: "[graph] [graph] (1,2) true [graph]" }
steps:
    - do: drag
      name: Q
      to: [3, 4]
      expect: { shows: "[graph] [graph] (1,2) true [graph]" }
    - do: drag
      name: free
      to: [1, 1]
      expect:
          renders:
              free: { coords: [1, 1] }
expectedFailures:
    js:
        ref: "#3204"
        reason: "$Q.fixed reports false; the drag is refused"
        fails:
            - "after the load: shows"
            - "after step 1 (drag): shows"
```

```yaml case
name: fixed="false" on a math's extend lets no write reach the fixed source
doenetML: <math name="m" fixed>1</math><math name="r" extend="$m" fixed="false"/><mathInput name="mi">$r</mathInput><mathInput name="free"/>
expect:
    shows: "1 1 [1] []"
    diagnostics:
        - { level: warning, marks: <mathInput name="mi">$r</mathInput> }
steps:
    - do: typeMath
      name: mi
      value: "5"
      expect:
          shows: "1 1 [1] []"
          diagnostics:
              - { level: warning, marks: <mathInput name="mi">$r</mathInput> }
    - do: typeMath
      name: free
      value: "1"
      expect:
          showsOf:
              - { name: free, shows: "[1]" }
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi">$r</mathInput>' }
expectedFailures:
    js:
        ref: "#3204"
        reason: "typing 5 changes m and r, with no warning"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\">$r</mathInput>"'
            - "after step 1 (typeMath): shows"
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\">$r</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\">$r</mathInput>"'
```

```yaml case
name: an extend of a sequence's entry is fixed
doenetML: <sequence name="s" from="1" to="2"/><math name="m" extend="$s[1]"/><p>$m.fixed</p>
expect: { shows: "1, 2 1 true" }
```

```yaml case
name: an extend of a property of a fixed math is fixed
doenetML: <math name="m" fixed>1</math><math name="r" extend="$m.value"/><p>$r.fixed</p>
expect: { shows: 1 1 true }
```

```yaml case
name: fixLocation="false" on an extend unfixes it inside a location-fixed group; an extend with none stays fixed
principle: [INHERITANCE-1.5, INHERITANCE-1.7]
doenetML: |
    <graph>
      <point name="Q">(1,2)</point>
    </graph>
    <group fixLocation>
      <graph>
        <point name="GC" copy="$Q" fixLocation="false" />
        <point name="GX" extend="$Q" fixLocation="false" />
        <point name="GR" extend="$Q" />
        <point name="GP" copy="$Q" />
        <point name="GD" fixLocation="false">(3,4)</point>
      </graph>
    </group>
expect:
    shows: "[graph: point] [graph: point, point, point, point, point]"
    renders:
        Q: { coords: [1, 2], movable: true }
        GC: { coords: [1, 2], movable: true }
        GX: { coords: [1, 2], movable: true }
        GR: { coords: [1, 2], movable: false }
        GP: { coords: [1, 2], movable: false }
        GD: { coords: [3, 4], movable: true }
    references:
        - { ref: $GC.fixLocation, value: false }
        - { ref: $GX.fixLocation, value: false }
        - { ref: $GR.fixLocation, value: true }
        - { ref: $GP.fixLocation, value: true }
steps:
    - do: drag
      name: GC
      to: [5, 6]
      expect:
          renders:
              Q: { coords: [1, 2] }
              GC: { coords: [5, 6] }
    - do: drag
      name: GX
      to: [7, 8]
      expect:
          renders:
              Q: { coords: [7, 8] }
              GX: { coords: [7, 8] }
              GR: { coords: [7, 8] }
              GP: { coords: [1, 2] }
    - do: drag
      name: GR
      to: [9, 9]
      expect:
          renders:
              Q: { coords: [7, 8] }
              GX: { coords: [7, 8] }
              GR: { coords: [7, 8] }
    - do: drag
      name: GP
      to: [9, 9]
      expect:
          renders:
              GP: { coords: [1, 2] }
```

```yaml case
name: fixed="false" on an extend of a fixed group's extend can't unfix what it shows
doenetML: |
    <graph><group name="g"><point name="A">(1,2)</point></group></graph>
    <graph><group extend="$g" fixed name="g2"/></graph>
    <graph><group extend="$g2" fixed="false" name="g3"/></graph>
expect:
    renders:
        g3.A: { coords: [1, 2], movable: false }
    references:
        - { ref: $g3.A.fixed, value: true }
        - { ref: $g3.fixed, value: true }
steps:
    - do: drag
      name: g3.A
      to: [7, 8]
      expect:
          renders:
              A: { coords: [1, 2] }
              g3.A: { coords: [1, 2] }
    - do: drag
      name: A
      to: [3, 4]
      expect:
          renders:
              A: { coords: [3, 4] }
              g3.A: { coords: [3, 4] }
expectedFailures:
    js:
        ref: "#3204"
        reason: "the point in g3 reports fixed false, is drawn movable, and a drag of it moves the source"
        fails:
            - "after the load: renders g3.A: movable"
            - "after the load: $g3.A.fixed is"
            - "after the load: $g3.fixed is"
            - "after step 1 (drag): renders A: coords"
            - "after step 1 (drag): renders g3.A: coords"
```

```yaml case
name: a reference to a repeat's index stays fixed, even written fixed false
doenetML: |
    <repeatForSequence name="r" length="2" indexName="i"><number extend="$i" name="ind" fixed="false" /><mathInput name="mi">$ind</mathInput></repeatForSequence>
    <mathInput name="free"/>
expect:
    shows: "1 [1], 2 [2] []"
    diagnostics:
        - { level: warning, marks: <mathInput name="mi">$ind</mathInput> }
steps:
    - do: typeMath
      name: r[2].mi
      value: "7"
      expect:
          shows: "1 [1], 2 [2] []"
          diagnostics:
              - { level: warning, marks: <mathInput name="mi">$ind</mathInput> }
    - do: typeMath
      name: free
      value: "7"
      expect:
          shows: "1 [1], 2 [2] [7]"
          diagnostics:
              - { level: warning, marks: <mathInput name="mi">$ind</mathInput> }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at a binding that can never write"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\">$ind</mathInput>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\">$ind</mathInput>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\">$ind</mathInput>"'
```

```yaml case
name: a tag made from a property is fixed by its source or by where it sits, a paragraph or a group, and fixed="false" on it undoes only where it sits
principle: INHERITANCE-1.5
doenetML: |
    <setup><point name="P">(1,2)</point><point name="Q" fixed>(3,4)</point><point name="R" fixed="false">(5,6)</point>
    <math name="m">y</math><math name="mf" fixed>y</math><math name="mu" fixed="false">y</math></setup>
    <p fixed><math extend="$P.x" name="a"/><math extend="$R.x" name="c"/><math extend="$m.value" name="d"/><math extend="$mf.value" name="e"/><math extend="$mu.value" name="f"/><math extend="$m.value" name="o" fixed="false"/><math extend="$P.x" name="op" fixed="false"/><math name="z">x</math></p>
    <group fixed><math extend="$P.x" name="ga"/><math extend="$Q.x" name="gb"/><math extend="$R.x" name="gc"/><math extend="$m.value" name="gd"/><math extend="$mf.value" name="ge"/><math extend="$P.x" name="go" fixed="false"/></group>
    <math extend="$P.x" name="na"/><math extend="$Q.x" name="nb"/><math extend="$m.value" name="nd"/><math extend="$mf.value" name="ne"/><math extend="$mu.value" name="nf"/>
    <p name="p1">$z.fixed $a.fixed $c.fixed $d.fixed $e.fixed $f.fixed|$o.fixed $op.fixed</p>
    <p name="p2">$ga.fixed $gb.fixed $gc.fixed $gd.fixed $ge.fixed|$go.fixed</p>
    <p name="p3">$na.fixed $nb.fixed $nd.fixed $ne.fixed $nf.fixed</p>
expect: { showsOf: [{ name: p1, shows: "true true true true true true|false false" }, { name: p2, shows: "true true true true true|false" }, { name: p3, shows: "false true false true false" }] }
```

```yaml case
name: a change to an attribute of an extend written fixed="false" is refused by its fixed source, a hide or a graph's bound
principle: ATTRIBUTES-2.4
doenetML: |
    <p name="p"><text name="t" fixed hide="false">a</text><text extend="$t" name="c" fixed="false"/></p>
    <graph name="g" fixed xMin="-4"/><graph extend="$g" name="h" fixed="false"/><p name="q">c<text name="free" hide="false">b</text></p>
    <booleanInput name="u1" bindValueTo="$c.hide"/><mathInput name="u2" bindValueTo="$h.xMin"/><booleanInput name="u3" bindValueTo="$free.hide"/>
expect:
    showsOf: [{ name: p, shows: aa }]
    renders: { g: { xMin: -4 }, h: { xMin: -4 } }
    diagnostics: &d
        - { level: warning, marks: '<booleanInput name="u1" bindValueTo="$c.hide"/>' }
        - { level: warning, marks: '<mathInput name="u2" bindValueTo="$h.xMin"/>' }
steps:
    - { do: setBoolean, name: u1, value: true, expect: { showsOf: [{ name: p, shows: aa }, { name: u1, shows: "[false]" }], diagnostics: *d } }
    - { do: typeMath, name: u2, value: "-8", expect: { showsOf: [{ name: u2, shows: "[-4]" }], renders: { g: { xMin: -4 }, h: { xMin: -4 } }, diagnostics: *d } }
    - { do: setBoolean, name: u3, value: true, expect: { showsOf: [{ name: q, shows: c }], diagnostics: *d } }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at a binding that can never write"
        fails:
            - 'after the load: no warning at "<booleanInput name=\"u1\" bindValueTo=\"$c.hide\"/>"'
            - 'after the load: no warning at "<mathInput name=\"u2\" bindValueTo=\"$h.xMin\"/>"'
            - 'after step 1 (setBoolean): no warning at "<booleanInput name=\"u1\" bindValueTo=\"$c.hide\"/>"'
            - 'after step 1 (setBoolean): no warning at "<mathInput name=\"u2\" bindValueTo=\"$h.xMin\"/>"'
            - 'after step 2 (typeMath): no warning at "<booleanInput name=\"u1\" bindValueTo=\"$c.hide\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"u2\" bindValueTo=\"$h.xMin\"/>"'
            - 'after step 3 (setBoolean): no warning at "<booleanInput name=\"u1\" bindValueTo=\"$c.hide\"/>"'
            - 'after step 3 (setBoolean): no warning at "<mathInput name=\"u2\" bindValueTo=\"$h.xMin\"/>"'
```

```yaml case
principle: INHERITANCE-1.7
name: an extend of a list is fixed when the list is or where it sits is; a copy has the fixed written on the list, decided over where it sits, in a repeat and in an extend or a copy of a group too
doenetML: |
    <booleanInput name="bi"/>
    <setup>
        <list name="nl" type="number" fixed="$bi" fixLocation="$bi">1 2</list>
        <list name="nf" type="number" fixed="false">1 2</list>
        <list name="ml" type="math" fixed displayDigits="5">1.23456789 2</list>
    </setup>
    <p name="pe"><list extend="$nl" name="e"/></p>
    <p fixed><list extend="$nf" name="ep"/></p>
    <group fixLocation><list extend="$nf" name="eg"/></group>
    <p><list copy="$nl" name="cn"/></p>
    <p fixed><list copy="$nl" name="cp"/></p>
    <p name="pc"><list copy="$ml" name="c1"/></p>
    <p fixed="false"><list copy="$ml" name="c2"/></p>
    <repeat for="1 2" name="r"><list copy="$ml" name="c"/></repeat>
    <group name="g"><p fixed="false"><list copy="$ml" name="c"/></p></group>
    <group extend="$g" name="g2"/><group extend="$g2" name="g4"/><group copy="$g" name="g3"/>
    <p name="v">$e.fixed $e.fixLocation|$ep.fixed $ep.fixLocation|$eg.fixed $eg.fixLocation|$cn.fixed $cn.fixLocation|$cp.fixed $cp.fixLocation|$c1.fixed $c2.fixed|$r[1].c.fixed $r[2].c.fixed $g.c.fixed $g2.c.fixed $g4.c.fixed $g3.c.fixed</p>
expect:
    showsOf:
        - { name: pc, shows: "1.2346, 2" }
        - { name: v, shows: "false false|true false|false true|false false|false false|true true|true true true true true true" }
steps:
    - do: setBoolean
      name: bi
      value: true
      expect:
          showsOf:
              - { name: v, shows: "true true|true false|false true|true true|true true|true true|true true true true true true" }
```

```yaml case
name: "an extend of a math, a number, a text, a boolean, a point, a list or an input has the fixed of its source, or of the paragraph, group or graph it sits in"
doenetML: |
    <setup><math name="m">y</math><math name="mf" fixed>y</math><math name="mu" fixed="false">y</math><number name="n">2</number><number name="nf" fixed>2</number><number name="nu" fixed="false">2</number><text name="t">hi</text><text name="tf" fixed>hi</text><text name="tu" fixed="false">hi</text><boolean name="b">true</boolean><boolean name="bf" fixed>true</boolean><boolean name="bu" fixed="false">true</boolean><point name="P">(1,2)</point><point name="Pf" fixed>(1,2)</point><point name="Pu" fixed="false">(1,2)</point><list type="math" name="ml">a b</list><list type="math" name="mlf" fixed>a b</list><list type="math" name="mlu" fixed="false">a b</list><mathInput name="mi"/><mathInput name="mif" fixed/><mathInput name="miu" fixed="false"/></setup>
    <math extend="$m" name="no0"/><number extend="$n" name="no1"/><text extend="$t" name="no2"/><boolean extend="$b" name="no3"/><point extend="$P" name="no4"/><list extend="$ml" name="no5"/><mathInput extend="$mi" name="no6"/><math extend="$mf" name="nf0"/><number extend="$nf" name="nf1"/><text extend="$tf" name="nf2"/><boolean extend="$bf" name="nf3"/><point extend="$Pf" name="nf4"/><list extend="$mlf" name="nf5"/><mathInput extend="$mif" name="nf6"/><math extend="$mu" name="nu0"/><number extend="$nu" name="nu1"/><text extend="$tu" name="nu2"/><boolean extend="$bu" name="nu3"/><point extend="$Pu" name="nu4"/><list extend="$mlu" name="nu5"/><mathInput extend="$miu" name="nu6"/>
    <p fixed><math extend="$m" name="po0"/><number extend="$n" name="po1"/><text extend="$t" name="po2"/><boolean extend="$b" name="po3"/><point extend="$P" name="po4"/><list extend="$ml" name="po5"/><mathInput extend="$mi" name="po6"/><math extend="$mf" name="pf0"/><number extend="$nf" name="pf1"/><text extend="$tf" name="pf2"/><boolean extend="$bf" name="pf3"/><point extend="$Pf" name="pf4"/><list extend="$mlf" name="pf5"/><mathInput extend="$mif" name="pf6"/><math extend="$mu" name="pu0"/><number extend="$nu" name="pu1"/><text extend="$tu" name="pu2"/><boolean extend="$bu" name="pu3"/><point extend="$Pu" name="pu4"/><list extend="$mlu" name="pu5"/><mathInput extend="$miu" name="pu6"/></p>
    <p fixed="false"><math extend="$m" name="uo0"/><number extend="$n" name="uo1"/><text extend="$t" name="uo2"/><boolean extend="$b" name="uo3"/><point extend="$P" name="uo4"/><list extend="$ml" name="uo5"/><mathInput extend="$mi" name="uo6"/><math extend="$mf" name="uf0"/><number extend="$nf" name="uf1"/><text extend="$tf" name="uf2"/><boolean extend="$bf" name="uf3"/><point extend="$Pf" name="uf4"/><list extend="$mlf" name="uf5"/><mathInput extend="$mif" name="uf6"/><math extend="$mu" name="uu0"/><number extend="$nu" name="uu1"/><text extend="$tu" name="uu2"/><boolean extend="$bu" name="uu3"/><point extend="$Pu" name="uu4"/><list extend="$mlu" name="uu5"/><mathInput extend="$miu" name="uu6"/></p>
    <group fixed><math extend="$m" name="go0"/><number extend="$n" name="go1"/><text extend="$t" name="go2"/><boolean extend="$b" name="go3"/><point extend="$P" name="go4"/><list extend="$ml" name="go5"/><mathInput extend="$mi" name="go6"/><math extend="$mf" name="gf0"/><number extend="$nf" name="gf1"/><text extend="$tf" name="gf2"/><boolean extend="$bf" name="gf3"/><point extend="$Pf" name="gf4"/><list extend="$mlf" name="gf5"/><mathInput extend="$mif" name="gf6"/><math extend="$mu" name="gu0"/><number extend="$nu" name="gu1"/><text extend="$tu" name="gu2"/><boolean extend="$bu" name="gu3"/><point extend="$Pu" name="gu4"/><list extend="$mlu" name="gu5"/><mathInput extend="$miu" name="gu6"/></group>
    <graph fixed><math extend="$m" name="ho0"/><number extend="$n" name="ho1"/><text extend="$t" name="ho2"/><point extend="$P" name="ho4"/><math extend="$mf" name="hf0"/><number extend="$nf" name="hf1"/><text extend="$tf" name="hf2"/><point extend="$Pf" name="hf4"/><math extend="$mu" name="hu0"/><number extend="$nu" name="hu1"/><text extend="$tu" name="hu2"/><point extend="$Pu" name="hu4"/></graph>
    <p name="vn">$no0.fixed $no1.fixed $no2.fixed $no3.fixed $no4.fixed $no5.fixed $no6.fixed|$nf0.fixed $nf1.fixed $nf2.fixed $nf3.fixed $nf4.fixed $nf5.fixed $nf6.fixed|$nu0.fixed $nu1.fixed $nu2.fixed $nu3.fixed $nu4.fixed $nu5.fixed $nu6.fixed</p>
    <p name="vp">$po0.fixed $po1.fixed $po2.fixed $po3.fixed $po4.fixed $po5.fixed $po6.fixed|$pf0.fixed $pf1.fixed $pf2.fixed $pf3.fixed $pf4.fixed $pf5.fixed $pf6.fixed|$pu0.fixed $pu1.fixed $pu2.fixed $pu3.fixed $pu4.fixed $pu5.fixed $pu6.fixed</p>
    <p name="vu">$uo0.fixed $uo1.fixed $uo2.fixed $uo3.fixed $uo4.fixed $uo5.fixed $uo6.fixed|$uf0.fixed $uf1.fixed $uf2.fixed $uf3.fixed $uf4.fixed $uf5.fixed $uf6.fixed|$uu0.fixed $uu1.fixed $uu2.fixed $uu3.fixed $uu4.fixed $uu5.fixed $uu6.fixed</p>
    <p name="vg">$go0.fixed $go1.fixed $go2.fixed $go3.fixed $go4.fixed $go5.fixed $go6.fixed|$gf0.fixed $gf1.fixed $gf2.fixed $gf3.fixed $gf4.fixed $gf5.fixed $gf6.fixed|$gu0.fixed $gu1.fixed $gu2.fixed $gu3.fixed $gu4.fixed $gu5.fixed $gu6.fixed</p>
    <p name="vh">$ho0.fixed $ho1.fixed $ho2.fixed $ho4.fixed|$hf0.fixed $hf1.fixed $hf2.fixed $hf4.fixed|$hu0.fixed $hu1.fixed $hu2.fixed $hu4.fixed</p>
expect:
    showsOf:
        - { name: vn, shows: "false false false false false false false|true true true true true true true|false false false false false false false" }
        - { name: vp, shows: "true true true true true true true|true true true true true true true|true true true true true true true" }
        - { name: vu, shows: "false false false false false false false|true true true true true true true|false false false false false false false" }
        - { name: vg, shows: "true true true true true true true|true true true true true true true|true true true true true true true" }
        - { name: vh, shows: "true true true true|true true true true|true true true true" }
```

```yaml case
name: "an extend of a property, a list entry or an input's value has the fixed of its source, or of the paragraph, group or graph it sits in"
doenetML: |
    <setup><math name="m">y</math><math name="mf" fixed>y</math><math name="mu" fixed="false">y</math><number name="n">2</number><number name="nf" fixed>2</number><number name="nu" fixed="false">2</number><text name="t">hi</text><text name="tf" fixed>hi</text><text name="tu" fixed="false">hi</text><boolean name="b">true</boolean><boolean name="bf" fixed>true</boolean><boolean name="bu" fixed="false">true</boolean><point name="P">(1,2)</point><point name="Pf" fixed>(1,2)</point><point name="Pu" fixed="false">(1,2)</point><list type="math" name="ml">a b</list><list type="math" name="mlf" fixed>a b</list><list type="math" name="mlu" fixed="false">a b</list><list type="point" name="pl">(1,2) (3,4)</list><list type="point" name="plf" fixed>(1,2) (3,4)</list><list type="point" name="plu" fixed="false">(1,2) (3,4)</list><mathInput name="mi"/><mathInput name="mif" fixed/><mathInput name="miu" fixed="false"/></setup>
    <math extend="$m.value" name="no0"/><number extend="$n.value" name="no1"/><text extend="$t.value" name="no2"/><boolean extend="$b.value" name="no3"/><math extend="$P.x" name="no4"/><math extend="$ml[1]" name="no5"/><point extend="$pl[1]" name="no6"/><math extend="$mi" name="no7"/><math extend="$mf.value" name="nf0"/><number extend="$nf.value" name="nf1"/><text extend="$tf.value" name="nf2"/><boolean extend="$bf.value" name="nf3"/><math extend="$Pf.x" name="nf4"/><math extend="$mlf[1]" name="nf5"/><point extend="$plf[1]" name="nf6"/><math extend="$mif" name="nf7"/><math extend="$mu.value" name="nu0"/><number extend="$nu.value" name="nu1"/><text extend="$tu.value" name="nu2"/><boolean extend="$bu.value" name="nu3"/><math extend="$Pu.x" name="nu4"/><math extend="$mlu[1]" name="nu5"/><point extend="$plu[1]" name="nu6"/><math extend="$miu" name="nu7"/>
    <p fixed><math extend="$m.value" name="po0"/><number extend="$n.value" name="po1"/><text extend="$t.value" name="po2"/><boolean extend="$b.value" name="po3"/><math extend="$P.x" name="po4"/><math extend="$ml[1]" name="po5"/><point extend="$pl[1]" name="po6"/><math extend="$mi" name="po7"/><math extend="$mf.value" name="pf0"/><number extend="$nf.value" name="pf1"/><text extend="$tf.value" name="pf2"/><boolean extend="$bf.value" name="pf3"/><math extend="$Pf.x" name="pf4"/><math extend="$mlf[1]" name="pf5"/><point extend="$plf[1]" name="pf6"/><math extend="$mif" name="pf7"/><math extend="$mu.value" name="pu0"/><number extend="$nu.value" name="pu1"/><text extend="$tu.value" name="pu2"/><boolean extend="$bu.value" name="pu3"/><math extend="$Pu.x" name="pu4"/><math extend="$mlu[1]" name="pu5"/><point extend="$plu[1]" name="pu6"/><math extend="$miu" name="pu7"/></p>
    <p fixed="false"><math extend="$m.value" name="uo0"/><number extend="$n.value" name="uo1"/><text extend="$t.value" name="uo2"/><boolean extend="$b.value" name="uo3"/><math extend="$P.x" name="uo4"/><math extend="$ml[1]" name="uo5"/><point extend="$pl[1]" name="uo6"/><math extend="$mi" name="uo7"/><math extend="$mf.value" name="uf0"/><number extend="$nf.value" name="uf1"/><text extend="$tf.value" name="uf2"/><boolean extend="$bf.value" name="uf3"/><math extend="$Pf.x" name="uf4"/><math extend="$mlf[1]" name="uf5"/><point extend="$plf[1]" name="uf6"/><math extend="$mif" name="uf7"/><math extend="$mu.value" name="uu0"/><number extend="$nu.value" name="uu1"/><text extend="$tu.value" name="uu2"/><boolean extend="$bu.value" name="uu3"/><math extend="$Pu.x" name="uu4"/><math extend="$mlu[1]" name="uu5"/><point extend="$plu[1]" name="uu6"/><math extend="$miu" name="uu7"/></p>
    <group fixed><math extend="$m.value" name="go0"/><number extend="$n.value" name="go1"/><text extend="$t.value" name="go2"/><boolean extend="$b.value" name="go3"/><math extend="$P.x" name="go4"/><math extend="$ml[1]" name="go5"/><point extend="$pl[1]" name="go6"/><math extend="$mi" name="go7"/><math extend="$mf.value" name="gf0"/><number extend="$nf.value" name="gf1"/><text extend="$tf.value" name="gf2"/><boolean extend="$bf.value" name="gf3"/><math extend="$Pf.x" name="gf4"/><math extend="$mlf[1]" name="gf5"/><point extend="$plf[1]" name="gf6"/><math extend="$mif" name="gf7"/><math extend="$mu.value" name="gu0"/><number extend="$nu.value" name="gu1"/><text extend="$tu.value" name="gu2"/><boolean extend="$bu.value" name="gu3"/><math extend="$Pu.x" name="gu4"/><math extend="$mlu[1]" name="gu5"/><point extend="$plu[1]" name="gu6"/><math extend="$miu" name="gu7"/></group>
    <graph fixed><math extend="$m.value" name="ho0"/><number extend="$n.value" name="ho1"/><text extend="$t.value" name="ho2"/><math extend="$P.x" name="ho4"/><math extend="$ml[1]" name="ho5"/><point extend="$pl[1]" name="ho6"/><math extend="$mi" name="ho7"/><math extend="$mf.value" name="hf0"/><number extend="$nf.value" name="hf1"/><text extend="$tf.value" name="hf2"/><math extend="$Pf.x" name="hf4"/><math extend="$mlf[1]" name="hf5"/><point extend="$plf[1]" name="hf6"/><math extend="$mif" name="hf7"/><math extend="$mu.value" name="hu0"/><number extend="$nu.value" name="hu1"/><text extend="$tu.value" name="hu2"/><math extend="$Pu.x" name="hu4"/><math extend="$mlu[1]" name="hu5"/><point extend="$plu[1]" name="hu6"/><math extend="$miu" name="hu7"/></graph>
    <p name="vn">$no0.fixed $no1.fixed $no2.fixed $no3.fixed $no4.fixed $no5.fixed $no6.fixed $no7.fixed|$nf0.fixed $nf1.fixed $nf2.fixed $nf3.fixed $nf4.fixed $nf5.fixed $nf6.fixed $nf7.fixed|$nu0.fixed $nu1.fixed $nu2.fixed $nu3.fixed $nu4.fixed $nu5.fixed $nu6.fixed $nu7.fixed</p>
    <p name="vp">$po0.fixed $po1.fixed $po2.fixed $po3.fixed $po4.fixed $po5.fixed $po6.fixed $po7.fixed|$pf0.fixed $pf1.fixed $pf2.fixed $pf3.fixed $pf4.fixed $pf5.fixed $pf6.fixed $pf7.fixed|$pu0.fixed $pu1.fixed $pu2.fixed $pu3.fixed $pu4.fixed $pu5.fixed $pu6.fixed $pu7.fixed</p>
    <p name="vu">$uo0.fixed $uo1.fixed $uo2.fixed $uo3.fixed $uo4.fixed $uo5.fixed $uo6.fixed $uo7.fixed|$uf0.fixed $uf1.fixed $uf2.fixed $uf3.fixed $uf4.fixed $uf5.fixed $uf6.fixed $uf7.fixed|$uu0.fixed $uu1.fixed $uu2.fixed $uu3.fixed $uu4.fixed $uu5.fixed $uu6.fixed $uu7.fixed</p>
    <p name="vg">$go0.fixed $go1.fixed $go2.fixed $go3.fixed $go4.fixed $go5.fixed $go6.fixed $go7.fixed|$gf0.fixed $gf1.fixed $gf2.fixed $gf3.fixed $gf4.fixed $gf5.fixed $gf6.fixed $gf7.fixed|$gu0.fixed $gu1.fixed $gu2.fixed $gu3.fixed $gu4.fixed $gu5.fixed $gu6.fixed $gu7.fixed</p>
    <p name="vh">$ho0.fixed $ho1.fixed $ho2.fixed $ho4.fixed $ho5.fixed $ho6.fixed $ho7.fixed|$hf0.fixed $hf1.fixed $hf2.fixed $hf4.fixed $hf5.fixed $hf6.fixed $hf7.fixed|$hu0.fixed $hu1.fixed $hu2.fixed $hu4.fixed $hu5.fixed $hu6.fixed $hu7.fixed</p>
expect:
    showsOf:
        - { name: vn, shows: "false false false false false false false false|true true true true true true true true|false false false false false false false false" }
        - { name: vp, shows: "true true true true true true true true|true true true true true true true true|true true true true true true true true" }
        - { name: vu, shows: "false false false false false false false false|true true true true true true true true|false false false false false false false false" }
        - { name: vg, shows: "true true true true true true true true|true true true true true true true true|true true true true true true true true" }
        - { name: vh, shows: "true true true true true true true|true true true true true true true|true true true true true true true" }
```

```yaml case
name: "an extend made as another type has the fixed of its source, or of the paragraph, group or graph it sits in"
doenetML: |
    <setup><math name="m">y</math><math name="mf" fixed>y</math><math name="mu" fixed="false">y</math><number name="n">2</number><number name="nf" fixed>2</number><number name="nu" fixed="false">2</number><point name="P">(1,2)</point><point name="Pf" fixed>(1,2)</point><point name="Pu" fixed="false">(1,2)</point><list type="math" name="ml">a b</list><list type="math" name="mlf" fixed>a b</list><list type="math" name="mlu" fixed="false">a b</list></setup>
    <text extend="$m" name="no0"/><math extend="$n" name="no1"/><text extend="$m.value" name="no2"/><text extend="$P.x" name="no3"/><text extend="$ml[1]" name="no4"/><text extend="$mf" name="nf0"/><math extend="$nf" name="nf1"/><text extend="$mf.value" name="nf2"/><text extend="$Pf.x" name="nf3"/><text extend="$mlf[1]" name="nf4"/><text extend="$mu" name="nu0"/><math extend="$nu" name="nu1"/><text extend="$mu.value" name="nu2"/><text extend="$Pu.x" name="nu3"/><text extend="$mlu[1]" name="nu4"/>
    <p fixed><text extend="$m" name="po0"/><math extend="$n" name="po1"/><text extend="$m.value" name="po2"/><text extend="$P.x" name="po3"/><text extend="$ml[1]" name="po4"/><text extend="$mf" name="pf0"/><math extend="$nf" name="pf1"/><text extend="$mf.value" name="pf2"/><text extend="$Pf.x" name="pf3"/><text extend="$mlf[1]" name="pf4"/><text extend="$mu" name="pu0"/><math extend="$nu" name="pu1"/><text extend="$mu.value" name="pu2"/><text extend="$Pu.x" name="pu3"/><text extend="$mlu[1]" name="pu4"/></p>
    <p fixed="false"><text extend="$m" name="uo0"/><math extend="$n" name="uo1"/><text extend="$m.value" name="uo2"/><text extend="$P.x" name="uo3"/><text extend="$ml[1]" name="uo4"/><text extend="$mf" name="uf0"/><math extend="$nf" name="uf1"/><text extend="$mf.value" name="uf2"/><text extend="$Pf.x" name="uf3"/><text extend="$mlf[1]" name="uf4"/><text extend="$mu" name="uu0"/><math extend="$nu" name="uu1"/><text extend="$mu.value" name="uu2"/><text extend="$Pu.x" name="uu3"/><text extend="$mlu[1]" name="uu4"/></p>
    <group fixed><text extend="$m" name="go0"/><math extend="$n" name="go1"/><text extend="$m.value" name="go2"/><text extend="$P.x" name="go3"/><text extend="$ml[1]" name="go4"/><text extend="$mf" name="gf0"/><math extend="$nf" name="gf1"/><text extend="$mf.value" name="gf2"/><text extend="$Pf.x" name="gf3"/><text extend="$mlf[1]" name="gf4"/><text extend="$mu" name="gu0"/><math extend="$nu" name="gu1"/><text extend="$mu.value" name="gu2"/><text extend="$Pu.x" name="gu3"/><text extend="$mlu[1]" name="gu4"/></group>
    <graph fixed><text extend="$m" name="ho0"/><math extend="$n" name="ho1"/><text extend="$m.value" name="ho2"/><text extend="$P.x" name="ho3"/><text extend="$ml[1]" name="ho4"/><text extend="$mf" name="hf0"/><math extend="$nf" name="hf1"/><text extend="$mf.value" name="hf2"/><text extend="$Pf.x" name="hf3"/><text extend="$mlf[1]" name="hf4"/><text extend="$mu" name="hu0"/><math extend="$nu" name="hu1"/><text extend="$mu.value" name="hu2"/><text extend="$Pu.x" name="hu3"/><text extend="$mlu[1]" name="hu4"/></graph>
    <p name="vn">$no0.fixed $no1.fixed $no2.fixed $no3.fixed $no4.fixed|$nf0.fixed $nf1.fixed $nf2.fixed $nf3.fixed $nf4.fixed|$nu0.fixed $nu1.fixed $nu2.fixed $nu3.fixed $nu4.fixed</p>
    <p name="vp">$po0.fixed $po1.fixed $po2.fixed $po3.fixed $po4.fixed|$pf0.fixed $pf1.fixed $pf2.fixed $pf3.fixed $pf4.fixed|$pu0.fixed $pu1.fixed $pu2.fixed $pu3.fixed $pu4.fixed</p>
    <p name="vu">$uo0.fixed $uo1.fixed $uo2.fixed $uo3.fixed $uo4.fixed|$uf0.fixed $uf1.fixed $uf2.fixed $uf3.fixed $uf4.fixed|$uu0.fixed $uu1.fixed $uu2.fixed $uu3.fixed $uu4.fixed</p>
    <p name="vg">$go0.fixed $go1.fixed $go2.fixed $go3.fixed $go4.fixed|$gf0.fixed $gf1.fixed $gf2.fixed $gf3.fixed $gf4.fixed|$gu0.fixed $gu1.fixed $gu2.fixed $gu3.fixed $gu4.fixed</p>
    <p name="vh">$ho0.fixed $ho1.fixed $ho2.fixed $ho3.fixed $ho4.fixed|$hf0.fixed $hf1.fixed $hf2.fixed $hf3.fixed $hf4.fixed|$hu0.fixed $hu1.fixed $hu2.fixed $hu3.fixed $hu4.fixed</p>
expect:
    showsOf:
        - { name: vn, shows: "false false false false false|true true true true true|false false false false false" }
        - { name: vp, shows: "true true true true true|true true true true true|true true true true true" }
        - { name: vu, shows: "false false false false false|true true true true true|false false false false false" }
        - { name: vg, shows: "true true true true true|true true true true true|true true true true true" }
        - { name: vh, shows: "true true true true true|true true true true true|true true true true true" }
```

```yaml case
name: "an extend of a math, a number, a text, a boolean, a point, a list or an input has the fixLocation of its source, or of the paragraph, group or graph it sits in"
doenetML: |
    <setup><math name="m">y</math><math name="mf" fixLocation>y</math><math name="mu" fixLocation="false">y</math><number name="n">2</number><number name="nf" fixLocation>2</number><number name="nu" fixLocation="false">2</number><text name="t">hi</text><text name="tf" fixLocation>hi</text><text name="tu" fixLocation="false">hi</text><boolean name="b">true</boolean><boolean name="bf" fixLocation>true</boolean><boolean name="bu" fixLocation="false">true</boolean><point name="P">(1,2)</point><point name="Pf" fixLocation>(1,2)</point><point name="Pu" fixLocation="false">(1,2)</point><list type="math" name="ml">a b</list><list type="math" name="mlf" fixLocation>a b</list><list type="math" name="mlu" fixLocation="false">a b</list><mathInput name="mi"/><mathInput name="mif" fixLocation/><mathInput name="miu" fixLocation="false"/></setup>
    <math extend="$m" name="no0"/><number extend="$n" name="no1"/><text extend="$t" name="no2"/><boolean extend="$b" name="no3"/><point extend="$P" name="no4"/><list extend="$ml" name="no5"/><mathInput extend="$mi" name="no6"/><math extend="$mf" name="nf0"/><number extend="$nf" name="nf1"/><text extend="$tf" name="nf2"/><boolean extend="$bf" name="nf3"/><point extend="$Pf" name="nf4"/><list extend="$mlf" name="nf5"/><mathInput extend="$mif" name="nf6"/><math extend="$mu" name="nu0"/><number extend="$nu" name="nu1"/><text extend="$tu" name="nu2"/><boolean extend="$bu" name="nu3"/><point extend="$Pu" name="nu4"/><list extend="$mlu" name="nu5"/><mathInput extend="$miu" name="nu6"/>
    <p fixLocation><math extend="$m" name="po0"/><number extend="$n" name="po1"/><text extend="$t" name="po2"/><boolean extend="$b" name="po3"/><point extend="$P" name="po4"/><list extend="$ml" name="po5"/><mathInput extend="$mi" name="po6"/><math extend="$mf" name="pf0"/><number extend="$nf" name="pf1"/><text extend="$tf" name="pf2"/><boolean extend="$bf" name="pf3"/><point extend="$Pf" name="pf4"/><list extend="$mlf" name="pf5"/><mathInput extend="$mif" name="pf6"/><math extend="$mu" name="pu0"/><number extend="$nu" name="pu1"/><text extend="$tu" name="pu2"/><boolean extend="$bu" name="pu3"/><point extend="$Pu" name="pu4"/><list extend="$mlu" name="pu5"/><mathInput extend="$miu" name="pu6"/></p>
    <p fixLocation="false"><math extend="$m" name="uo0"/><number extend="$n" name="uo1"/><text extend="$t" name="uo2"/><boolean extend="$b" name="uo3"/><point extend="$P" name="uo4"/><list extend="$ml" name="uo5"/><mathInput extend="$mi" name="uo6"/><math extend="$mf" name="uf0"/><number extend="$nf" name="uf1"/><text extend="$tf" name="uf2"/><boolean extend="$bf" name="uf3"/><point extend="$Pf" name="uf4"/><list extend="$mlf" name="uf5"/><mathInput extend="$mif" name="uf6"/><math extend="$mu" name="uu0"/><number extend="$nu" name="uu1"/><text extend="$tu" name="uu2"/><boolean extend="$bu" name="uu3"/><point extend="$Pu" name="uu4"/><list extend="$mlu" name="uu5"/><mathInput extend="$miu" name="uu6"/></p>
    <group fixLocation><math extend="$m" name="go0"/><number extend="$n" name="go1"/><text extend="$t" name="go2"/><boolean extend="$b" name="go3"/><point extend="$P" name="go4"/><list extend="$ml" name="go5"/><mathInput extend="$mi" name="go6"/><math extend="$mf" name="gf0"/><number extend="$nf" name="gf1"/><text extend="$tf" name="gf2"/><boolean extend="$bf" name="gf3"/><point extend="$Pf" name="gf4"/><list extend="$mlf" name="gf5"/><mathInput extend="$mif" name="gf6"/><math extend="$mu" name="gu0"/><number extend="$nu" name="gu1"/><text extend="$tu" name="gu2"/><boolean extend="$bu" name="gu3"/><point extend="$Pu" name="gu4"/><list extend="$mlu" name="gu5"/><mathInput extend="$miu" name="gu6"/></group>
    <graph fixLocation><math extend="$m" name="ho0"/><number extend="$n" name="ho1"/><text extend="$t" name="ho2"/><point extend="$P" name="ho4"/><math extend="$mf" name="hf0"/><number extend="$nf" name="hf1"/><text extend="$tf" name="hf2"/><point extend="$Pf" name="hf4"/><math extend="$mu" name="hu0"/><number extend="$nu" name="hu1"/><text extend="$tu" name="hu2"/><point extend="$Pu" name="hu4"/></graph>
    <p name="vn">$no0.fixLocation $no1.fixLocation $no2.fixLocation $no3.fixLocation $no4.fixLocation $no5.fixLocation $no6.fixLocation|$nf0.fixLocation $nf1.fixLocation $nf2.fixLocation $nf3.fixLocation $nf4.fixLocation $nf5.fixLocation $nf6.fixLocation|$nu0.fixLocation $nu1.fixLocation $nu2.fixLocation $nu3.fixLocation $nu4.fixLocation $nu5.fixLocation $nu6.fixLocation</p>
    <p name="vp">$po0.fixLocation $po1.fixLocation $po2.fixLocation $po3.fixLocation $po4.fixLocation $po5.fixLocation $po6.fixLocation|$pf0.fixLocation $pf1.fixLocation $pf2.fixLocation $pf3.fixLocation $pf4.fixLocation $pf5.fixLocation $pf6.fixLocation|$pu0.fixLocation $pu1.fixLocation $pu2.fixLocation $pu3.fixLocation $pu4.fixLocation $pu5.fixLocation $pu6.fixLocation</p>
    <p name="vu">$uo0.fixLocation $uo1.fixLocation $uo2.fixLocation $uo3.fixLocation $uo4.fixLocation $uo5.fixLocation $uo6.fixLocation|$uf0.fixLocation $uf1.fixLocation $uf2.fixLocation $uf3.fixLocation $uf4.fixLocation $uf5.fixLocation $uf6.fixLocation|$uu0.fixLocation $uu1.fixLocation $uu2.fixLocation $uu3.fixLocation $uu4.fixLocation $uu5.fixLocation $uu6.fixLocation</p>
    <p name="vg">$go0.fixLocation $go1.fixLocation $go2.fixLocation $go3.fixLocation $go4.fixLocation $go5.fixLocation $go6.fixLocation|$gf0.fixLocation $gf1.fixLocation $gf2.fixLocation $gf3.fixLocation $gf4.fixLocation $gf5.fixLocation $gf6.fixLocation|$gu0.fixLocation $gu1.fixLocation $gu2.fixLocation $gu3.fixLocation $gu4.fixLocation $gu5.fixLocation $gu6.fixLocation</p>
    <p name="vh">$ho0.fixLocation $ho1.fixLocation $ho2.fixLocation $ho4.fixLocation|$hf0.fixLocation $hf1.fixLocation $hf2.fixLocation $hf4.fixLocation|$hu0.fixLocation $hu1.fixLocation $hu2.fixLocation $hu4.fixLocation</p>
expect:
    showsOf:
        - { name: vn, shows: "false false false false false false false|true true true true true true true|false false false false false false false" }
        - { name: vp, shows: "true true true true true true true|true true true true true true true|true true true true true true true" }
        - { name: vu, shows: "false false false false false false false|true true true true true true true|false false false false false false false" }
        - { name: vg, shows: "true true true true true true true|true true true true true true true|true true true true true true true" }
        - { name: vh, shows: "true true true true|true true true true|true true true true" }
```

```yaml case
name: "an extend of a property, a list entry or an input's value has the fixLocation of its source, or of the paragraph, group or graph it sits in"
doenetML: |
    <setup><math name="m">y</math><math name="mf" fixLocation>y</math><math name="mu" fixLocation="false">y</math><number name="n">2</number><number name="nf" fixLocation>2</number><number name="nu" fixLocation="false">2</number><text name="t">hi</text><text name="tf" fixLocation>hi</text><text name="tu" fixLocation="false">hi</text><boolean name="b">true</boolean><boolean name="bf" fixLocation>true</boolean><boolean name="bu" fixLocation="false">true</boolean><point name="P">(1,2)</point><point name="Pf" fixLocation>(1,2)</point><point name="Pu" fixLocation="false">(1,2)</point><list type="math" name="ml">a b</list><list type="math" name="mlf" fixLocation>a b</list><list type="math" name="mlu" fixLocation="false">a b</list><list type="point" name="pl">(1,2) (3,4)</list><list type="point" name="plf" fixLocation>(1,2) (3,4)</list><list type="point" name="plu" fixLocation="false">(1,2) (3,4)</list><mathInput name="mi"/><mathInput name="mif" fixLocation/><mathInput name="miu" fixLocation="false"/></setup>
    <math extend="$m.value" name="no0"/><number extend="$n.value" name="no1"/><text extend="$t.value" name="no2"/><boolean extend="$b.value" name="no3"/><math extend="$P.x" name="no4"/><math extend="$ml[1]" name="no5"/><point extend="$pl[1]" name="no6"/><math extend="$mi" name="no7"/><math extend="$mf.value" name="nf0"/><number extend="$nf.value" name="nf1"/><text extend="$tf.value" name="nf2"/><boolean extend="$bf.value" name="nf3"/><math extend="$Pf.x" name="nf4"/><math extend="$mlf[1]" name="nf5"/><point extend="$plf[1]" name="nf6"/><math extend="$mif" name="nf7"/><math extend="$mu.value" name="nu0"/><number extend="$nu.value" name="nu1"/><text extend="$tu.value" name="nu2"/><boolean extend="$bu.value" name="nu3"/><math extend="$Pu.x" name="nu4"/><math extend="$mlu[1]" name="nu5"/><point extend="$plu[1]" name="nu6"/><math extend="$miu" name="nu7"/>
    <p fixLocation><math extend="$m.value" name="po0"/><number extend="$n.value" name="po1"/><text extend="$t.value" name="po2"/><boolean extend="$b.value" name="po3"/><math extend="$P.x" name="po4"/><math extend="$ml[1]" name="po5"/><point extend="$pl[1]" name="po6"/><math extend="$mi" name="po7"/><math extend="$mf.value" name="pf0"/><number extend="$nf.value" name="pf1"/><text extend="$tf.value" name="pf2"/><boolean extend="$bf.value" name="pf3"/><math extend="$Pf.x" name="pf4"/><math extend="$mlf[1]" name="pf5"/><point extend="$plf[1]" name="pf6"/><math extend="$mif" name="pf7"/><math extend="$mu.value" name="pu0"/><number extend="$nu.value" name="pu1"/><text extend="$tu.value" name="pu2"/><boolean extend="$bu.value" name="pu3"/><math extend="$Pu.x" name="pu4"/><math extend="$mlu[1]" name="pu5"/><point extend="$plu[1]" name="pu6"/><math extend="$miu" name="pu7"/></p>
    <p fixLocation="false"><math extend="$m.value" name="uo0"/><number extend="$n.value" name="uo1"/><text extend="$t.value" name="uo2"/><boolean extend="$b.value" name="uo3"/><math extend="$P.x" name="uo4"/><math extend="$ml[1]" name="uo5"/><point extend="$pl[1]" name="uo6"/><math extend="$mi" name="uo7"/><math extend="$mf.value" name="uf0"/><number extend="$nf.value" name="uf1"/><text extend="$tf.value" name="uf2"/><boolean extend="$bf.value" name="uf3"/><math extend="$Pf.x" name="uf4"/><math extend="$mlf[1]" name="uf5"/><point extend="$plf[1]" name="uf6"/><math extend="$mif" name="uf7"/><math extend="$mu.value" name="uu0"/><number extend="$nu.value" name="uu1"/><text extend="$tu.value" name="uu2"/><boolean extend="$bu.value" name="uu3"/><math extend="$Pu.x" name="uu4"/><math extend="$mlu[1]" name="uu5"/><point extend="$plu[1]" name="uu6"/><math extend="$miu" name="uu7"/></p>
    <group fixLocation><math extend="$m.value" name="go0"/><number extend="$n.value" name="go1"/><text extend="$t.value" name="go2"/><boolean extend="$b.value" name="go3"/><math extend="$P.x" name="go4"/><math extend="$ml[1]" name="go5"/><point extend="$pl[1]" name="go6"/><math extend="$mi" name="go7"/><math extend="$mf.value" name="gf0"/><number extend="$nf.value" name="gf1"/><text extend="$tf.value" name="gf2"/><boolean extend="$bf.value" name="gf3"/><math extend="$Pf.x" name="gf4"/><math extend="$mlf[1]" name="gf5"/><point extend="$plf[1]" name="gf6"/><math extend="$mif" name="gf7"/><math extend="$mu.value" name="gu0"/><number extend="$nu.value" name="gu1"/><text extend="$tu.value" name="gu2"/><boolean extend="$bu.value" name="gu3"/><math extend="$Pu.x" name="gu4"/><math extend="$mlu[1]" name="gu5"/><point extend="$plu[1]" name="gu6"/><math extend="$miu" name="gu7"/></group>
    <graph fixLocation><math extend="$m.value" name="ho0"/><number extend="$n.value" name="ho1"/><text extend="$t.value" name="ho2"/><math extend="$P.x" name="ho4"/><math extend="$ml[1]" name="ho5"/><point extend="$pl[1]" name="ho6"/><math extend="$mi" name="ho7"/><math extend="$mf.value" name="hf0"/><number extend="$nf.value" name="hf1"/><text extend="$tf.value" name="hf2"/><math extend="$Pf.x" name="hf4"/><math extend="$mlf[1]" name="hf5"/><point extend="$plf[1]" name="hf6"/><math extend="$mif" name="hf7"/><math extend="$mu.value" name="hu0"/><number extend="$nu.value" name="hu1"/><text extend="$tu.value" name="hu2"/><math extend="$Pu.x" name="hu4"/><math extend="$mlu[1]" name="hu5"/><point extend="$plu[1]" name="hu6"/><math extend="$miu" name="hu7"/></graph>
    <p name="vn">$no0.fixLocation $no1.fixLocation $no2.fixLocation $no3.fixLocation $no4.fixLocation $no5.fixLocation $no6.fixLocation $no7.fixLocation|$nf0.fixLocation $nf1.fixLocation $nf2.fixLocation $nf3.fixLocation $nf4.fixLocation $nf5.fixLocation $nf6.fixLocation $nf7.fixLocation|$nu0.fixLocation $nu1.fixLocation $nu2.fixLocation $nu3.fixLocation $nu4.fixLocation $nu5.fixLocation $nu6.fixLocation $nu7.fixLocation</p>
    <p name="vp">$po0.fixLocation $po1.fixLocation $po2.fixLocation $po3.fixLocation $po4.fixLocation $po5.fixLocation $po6.fixLocation $po7.fixLocation|$pf0.fixLocation $pf1.fixLocation $pf2.fixLocation $pf3.fixLocation $pf4.fixLocation $pf5.fixLocation $pf6.fixLocation $pf7.fixLocation|$pu0.fixLocation $pu1.fixLocation $pu2.fixLocation $pu3.fixLocation $pu4.fixLocation $pu5.fixLocation $pu6.fixLocation $pu7.fixLocation</p>
    <p name="vu">$uo0.fixLocation $uo1.fixLocation $uo2.fixLocation $uo3.fixLocation $uo4.fixLocation $uo5.fixLocation $uo6.fixLocation $uo7.fixLocation|$uf0.fixLocation $uf1.fixLocation $uf2.fixLocation $uf3.fixLocation $uf4.fixLocation $uf5.fixLocation $uf6.fixLocation $uf7.fixLocation|$uu0.fixLocation $uu1.fixLocation $uu2.fixLocation $uu3.fixLocation $uu4.fixLocation $uu5.fixLocation $uu6.fixLocation $uu7.fixLocation</p>
    <p name="vg">$go0.fixLocation $go1.fixLocation $go2.fixLocation $go3.fixLocation $go4.fixLocation $go5.fixLocation $go6.fixLocation $go7.fixLocation|$gf0.fixLocation $gf1.fixLocation $gf2.fixLocation $gf3.fixLocation $gf4.fixLocation $gf5.fixLocation $gf6.fixLocation $gf7.fixLocation|$gu0.fixLocation $gu1.fixLocation $gu2.fixLocation $gu3.fixLocation $gu4.fixLocation $gu5.fixLocation $gu6.fixLocation $gu7.fixLocation</p>
    <p name="vh">$ho0.fixLocation $ho1.fixLocation $ho2.fixLocation $ho4.fixLocation $ho5.fixLocation $ho6.fixLocation $ho7.fixLocation|$hf0.fixLocation $hf1.fixLocation $hf2.fixLocation $hf4.fixLocation $hf5.fixLocation $hf6.fixLocation $hf7.fixLocation|$hu0.fixLocation $hu1.fixLocation $hu2.fixLocation $hu4.fixLocation $hu5.fixLocation $hu6.fixLocation $hu7.fixLocation</p>
expect:
    showsOf:
        - { name: vn, shows: "false false false false false false false false|true true true true true true true true|false false false false false false false false" }
        - { name: vp, shows: "true true true true true true true true|true true true true true true true true|true true true true true true true true" }
        - { name: vu, shows: "false false false false false false false false|true true true true true true true true|false false false false false false false false" }
        - { name: vg, shows: "true true true true true true true true|true true true true true true true true|true true true true true true true true" }
        - { name: vh, shows: "true true true true true true true|true true true true true true true|true true true true true true true" }
```

```yaml case
name: "an extend made as another type has the fixLocation of its source, or of the paragraph, group or graph it sits in"
doenetML: |
    <setup><math name="m">y</math><math name="mf" fixLocation>y</math><math name="mu" fixLocation="false">y</math><number name="n">2</number><number name="nf" fixLocation>2</number><number name="nu" fixLocation="false">2</number><point name="P">(1,2)</point><point name="Pf" fixLocation>(1,2)</point><point name="Pu" fixLocation="false">(1,2)</point><list type="math" name="ml">a b</list><list type="math" name="mlf" fixLocation>a b</list><list type="math" name="mlu" fixLocation="false">a b</list></setup>
    <text extend="$m" name="no0"/><math extend="$n" name="no1"/><text extend="$m.value" name="no2"/><text extend="$P.x" name="no3"/><text extend="$ml[1]" name="no4"/><text extend="$mf" name="nf0"/><math extend="$nf" name="nf1"/><text extend="$mf.value" name="nf2"/><text extend="$Pf.x" name="nf3"/><text extend="$mlf[1]" name="nf4"/><text extend="$mu" name="nu0"/><math extend="$nu" name="nu1"/><text extend="$mu.value" name="nu2"/><text extend="$Pu.x" name="nu3"/><text extend="$mlu[1]" name="nu4"/>
    <p fixLocation><text extend="$m" name="po0"/><math extend="$n" name="po1"/><text extend="$m.value" name="po2"/><text extend="$P.x" name="po3"/><text extend="$ml[1]" name="po4"/><text extend="$mf" name="pf0"/><math extend="$nf" name="pf1"/><text extend="$mf.value" name="pf2"/><text extend="$Pf.x" name="pf3"/><text extend="$mlf[1]" name="pf4"/><text extend="$mu" name="pu0"/><math extend="$nu" name="pu1"/><text extend="$mu.value" name="pu2"/><text extend="$Pu.x" name="pu3"/><text extend="$mlu[1]" name="pu4"/></p>
    <p fixLocation="false"><text extend="$m" name="uo0"/><math extend="$n" name="uo1"/><text extend="$m.value" name="uo2"/><text extend="$P.x" name="uo3"/><text extend="$ml[1]" name="uo4"/><text extend="$mf" name="uf0"/><math extend="$nf" name="uf1"/><text extend="$mf.value" name="uf2"/><text extend="$Pf.x" name="uf3"/><text extend="$mlf[1]" name="uf4"/><text extend="$mu" name="uu0"/><math extend="$nu" name="uu1"/><text extend="$mu.value" name="uu2"/><text extend="$Pu.x" name="uu3"/><text extend="$mlu[1]" name="uu4"/></p>
    <group fixLocation><text extend="$m" name="go0"/><math extend="$n" name="go1"/><text extend="$m.value" name="go2"/><text extend="$P.x" name="go3"/><text extend="$ml[1]" name="go4"/><text extend="$mf" name="gf0"/><math extend="$nf" name="gf1"/><text extend="$mf.value" name="gf2"/><text extend="$Pf.x" name="gf3"/><text extend="$mlf[1]" name="gf4"/><text extend="$mu" name="gu0"/><math extend="$nu" name="gu1"/><text extend="$mu.value" name="gu2"/><text extend="$Pu.x" name="gu3"/><text extend="$mlu[1]" name="gu4"/></group>
    <graph fixLocation><text extend="$m" name="ho0"/><math extend="$n" name="ho1"/><text extend="$m.value" name="ho2"/><text extend="$P.x" name="ho3"/><text extend="$ml[1]" name="ho4"/><text extend="$mf" name="hf0"/><math extend="$nf" name="hf1"/><text extend="$mf.value" name="hf2"/><text extend="$Pf.x" name="hf3"/><text extend="$mlf[1]" name="hf4"/><text extend="$mu" name="hu0"/><math extend="$nu" name="hu1"/><text extend="$mu.value" name="hu2"/><text extend="$Pu.x" name="hu3"/><text extend="$mlu[1]" name="hu4"/></graph>
    <p name="vn">$no0.fixLocation $no1.fixLocation $no2.fixLocation $no3.fixLocation $no4.fixLocation|$nf0.fixLocation $nf1.fixLocation $nf2.fixLocation $nf3.fixLocation $nf4.fixLocation|$nu0.fixLocation $nu1.fixLocation $nu2.fixLocation $nu3.fixLocation $nu4.fixLocation</p>
    <p name="vp">$po0.fixLocation $po1.fixLocation $po2.fixLocation $po3.fixLocation $po4.fixLocation|$pf0.fixLocation $pf1.fixLocation $pf2.fixLocation $pf3.fixLocation $pf4.fixLocation|$pu0.fixLocation $pu1.fixLocation $pu2.fixLocation $pu3.fixLocation $pu4.fixLocation</p>
    <p name="vu">$uo0.fixLocation $uo1.fixLocation $uo2.fixLocation $uo3.fixLocation $uo4.fixLocation|$uf0.fixLocation $uf1.fixLocation $uf2.fixLocation $uf3.fixLocation $uf4.fixLocation|$uu0.fixLocation $uu1.fixLocation $uu2.fixLocation $uu3.fixLocation $uu4.fixLocation</p>
    <p name="vg">$go0.fixLocation $go1.fixLocation $go2.fixLocation $go3.fixLocation $go4.fixLocation|$gf0.fixLocation $gf1.fixLocation $gf2.fixLocation $gf3.fixLocation $gf4.fixLocation|$gu0.fixLocation $gu1.fixLocation $gu2.fixLocation $gu3.fixLocation $gu4.fixLocation</p>
    <p name="vh">$ho0.fixLocation $ho1.fixLocation $ho2.fixLocation $ho3.fixLocation $ho4.fixLocation|$hf0.fixLocation $hf1.fixLocation $hf2.fixLocation $hf3.fixLocation $hf4.fixLocation|$hu0.fixLocation $hu1.fixLocation $hu2.fixLocation $hu3.fixLocation $hu4.fixLocation</p>
expect:
    showsOf:
        - { name: vn, shows: "false false false false false|true true true true true|false false false false false" }
        - { name: vp, shows: "true true true true true|true true true true true|true true true true true" }
        - { name: vu, shows: "false false false false false|true true true true true|false false false false false" }
        - { name: vg, shows: "true true true true true|true true true true true|true true true true true" }
        - { name: vh, shows: "true true true true true|true true true true true|true true true true true" }
```

```yaml case
name: a vector, a math, a text of a coordinate and a text of that math, made by extend from a point fixed by its graph, are fixed
doenetML: |
    <graph fixed><point name="P">(1,2)</point></graph>
    <p><vector extend="$P" name="v"/> <math extend="$P" name="m"/> <text extend="$P.x" name="t"/> <text extend="$m" name="u"/></p>
    <p name="p">$v.fixed $m.fixed $t.fixed $u.fixed</p>
expect: { showsOf: [{ name: p, shows: "true true true true" }] }
```

```yaml case
name: fixed written on an extend, or on a copy, decides over the paragraph it sits in, and an extend of a math that isn't fixed can write it
principle: [INHERITANCE-1.5, INHERITANCE-1.7]
doenetML: |
    <setup><math name="m">y</math><math name="mf" fixed>y</math></setup>
    <p fixed><math extend="$m" fixed="false" name="a"/> <math extend="$m.value" fixed="false" name="b"/> <math copy="$mf" fixed="false" name="c"/> <math extend="$m" name="z"/></p>
    <math extend="$m" fixed name="e"/>
    <p name="p">$a.fixed $b.fixed $c.fixed|$z.fixed $e.fixed $m.fixed</p>
expect: { showsOf: [{ name: p, shows: "false false false|true true false" }] }
```

```yaml case
name: an extend of a fixed math written fixed="false", and extends of that extend, in a fixed paragraph or not, are all fixed
doenetML: |
    <setup><math name="m" fixed>y</math></setup>
    <math extend="$m" fixed="false" name="c"/> <p fixed><math extend="$c" name="d"/></p> <math extend="$c" name="e"/>
    <p name="p">$c.fixed $d.fixed $e.fixed</p>
expect: { showsOf: [{ name: p, shows: "true true true" }] }
expectedFailures:
    js:
        ref: "#3204"
        reason: "the extend that writes false, and the extend of it, report false"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: in a section, its extend or its copy, whatever fixed each writes, an extend of a fixed math is fixed, and one of a math that isn't is fixed only by its section
principle: INHERITANCE-1.5
doenetML: |
    <setup><math name="mf" fixed>y</math><math name="m">y</math></setup>
    <section name="s"><math extend="$mf" name="i"/><math extend="$m" name="j"/></section>
    <section extend="$s" fixed="false" name="s2"/>
    <section copy="$s" fixed="false" name="s3"/>
    <section extend="$s" fixed name="s4"/>
    <p name="p">$s.i.fixed $s2.i.fixed $s4.i.fixed|$s.j.fixed $s2.j.fixed $s3.j.fixed $s4.j.fixed</p>
    <p name="p3">$s3.i.fixed</p>
expect: { showsOf: [{ name: p, shows: "true true true|false false false true" }, { name: p3, shows: "true" }] }
```

```yaml case
name: fixed="false" on a graph doesn't unfix an extend in it of a point fixed by its own graph, and unfixes a copy
principle: [INHERITANCE-1.7]
doenetML: |
    <graph fixed><point name="P">(1,2)</point></graph>
    <graph fixed="false"><point extend="$P" name="Q"/><point copy="$P" name="R"/></graph>
    <p name="p">$Q.fixed $R.fixed|$P $R</p>
expect: { showsOf: [{ name: p, shows: "true false|(1,2) (1,2)" }] }
steps:
    - { do: drag, name: Q, to: [5, 6], expect: { showsOf: [{ name: p, shows: "true false|(1,2) (1,2)" }] } }
    - { do: drag, name: R, to: [5, 6], expect: { showsOf: [{ name: p, shows: "true false|(1,2) (5,6)" }] } }
```

```yaml case
name: an extend of a point in a fixed group can't be dragged, and the point can, taking the extend along
principle: INHERITANCE-1.5
doenetML: |
    <graph><point name="P">(1,2)</point><group fixed><point extend="$P" name="Q"/></group></graph>
    <p name="p">$P $Q $Q.fixed $P.fixed</p>
expect: { showsOf: [{ name: p, shows: "(1, 2) (1, 2) true false" }] }
steps:
    - { do: drag, name: Q, to: [5, 6], expect: { showsOf: [{ name: p, shows: "(1, 2) (1, 2) true false" }] } }
    - { do: drag, name: P, to: [3, 4], expect: { showsOf: [{ name: p, shows: "(3, 4) (3, 4) true false" }] } }
```

```yaml case
name: a point fixed and freed as the document runs holds and frees its extend, one written fixed="false" too, and an extend of an input a group fixes takes no typing
principle: INHERITANCE-1.1
doenetML: |
    <graph><point name="A"/><point name="C" fixed>(3,4)</point></graph><graph><point extend="$A" name="A2"/><point extend="$C" name="C2"/><point extend="$A" name="A3" fixed="false"/><point extend="$C" name="C3" fixed="false"/></graph>
    <booleanInput name="ba" bindValueTo="$A.fixed"/><booleanInput name="bc" bindValueTo="$C.fixed"/><group fixed><mathInput name="mi" prefill="x"/></group><mathInput name="mj" extend="$mi"/>
    <p name="p">$A.fixed $C.fixed $A2.fixed $C2.fixed|$A $C|$mi $mj.fixed</p>
expect: { showsOf: [{ name: p, shows: "false true false true|(0,0) (3,4)|x true" }] }
steps:
    - { do: drag, name: A2, to: [1, 2], expect: { showsOf: [{ name: p, shows: "false true false true|(1,2) (3,4)|x true" }] } }
    - { do: drag, name: A3, to: [2, 2], expect: { showsOf: [{ name: p, shows: "false true false true|(2,2) (3,4)|x true" }] } }
    - { do: drag, name: C2, to: [5, 6], expect: { showsOf: [{ name: p, shows: "false true false true|(2,2) (3,4)|x true" }] } }
    - { do: drag, name: C3, to: [5, 6], expect: { showsOf: [{ name: p, shows: "false true false true|(2,2) (3,4)|x true" }] } }
    - { do: typeMath, name: mj, value: y, expect: { showsOf: [{ name: p, shows: "false true false true|(2,2) (3,4)|x true" }] } }
    - { do: setBoolean, name: ba, value: true, expect: { showsOf: [{ name: p, shows: "true true true true|(2,2) (3,4)|x true" }] } }
    - { do: setBoolean, name: bc, value: false, expect: { showsOf: [{ name: p, shows: "true false true false|(2,2) (3,4)|x true" }] } }
    - { do: drag, name: A2, to: [7, 7], expect: { showsOf: [{ name: p, shows: "true false true false|(2,2) (3,4)|x true" }] } }
    - { do: drag, name: A3, to: [7, 7], expect: { showsOf: [{ name: p, shows: "true false true false|(2,2) (3,4)|x true" }] } }
    - { do: drag, name: C2, to: [8, 8], expect: { showsOf: [{ name: p, shows: "true false true false|(2,2) (8,8)|x true" }] } }
    - { do: drag, name: C3, to: [9, 9], expect: { showsOf: [{ name: p, shows: "true false true false|(2,2) (9,9)|x true" }] } }
```

### INHERITANCE-2.4: a reference takes its source's own attributes, and the rest from where it sits

**Rule.** This follows from INHERITANCE-1.5. A reference takes its source's *own* `hide`,
`disabled`, `styleNumber`, display settings and `draggable`, and not what the source gets from the
container it sits in: that comes from where the reference sits. So:
- a component's own `hide` carries to every reference to it, of every kind of component, a group,
  list, repeat or select included, unless the reference writes its own `hide`;
- hiding from a container of the source, or a `<setup>`, doesn't carry;
- a reference to a part or a property of a hidden component is shown, as is a bare reference to a
  hidden input or answer, which is its value (REFERENCES-1.3); an extend of the input is the input
  again, and hidden with it;
- an extend of a disabled input is disabled, and with `disabled="false"` written on it, it takes
  what the reader enters, which reaches the source; an extend of an input disabled only by its
  container takes entries. A bare `$mi` is the input's value and takes no input (REFERENCES-1.3).

**Examples.**
| Written | Result |
|---|---|
| `<section hide><text name="t">a</text></section><text extend="$t"/>` | shows `a` |
| `<text name="t" hide>a</text><p>$t</p><text extend="$t"/><p>b</p>` | shows `b` |
| `<text name="t" hide>a</text><text extend="$t" hide="false"/>` | shows `a` |
| `<group name="g" hide><text>a</text></group><p>$g</p><p>b</p>` | shows `b` |
| `<list name="l" hide>1 2</list><p>$l</p><p>b</p>` | shows `b` |
| `<text name="t" hide>a</text><p>$t.value</p>` | shows `a` |
| `<mathInput name="mi" hide prefill="2"/><p>$mi</p><mathInput extend="$mi"/>` | shows `2` |
| `<graph styleNumber="5"><point name="P">(1,2)</point></graph><graph><point name="Q" extend="$P"/></graph><p>$P.styleNumber $Q.styleNumber</p>` | shows `[graph] [graph] 5 1` |
| `<mathInput name="mi" disabled/><mathInput name="mi2" extend="$mi"/>` | shows `[] []`. Type `5` in `mi2`: the same |
| `<mathInput name="mi" disabled/><mathInput name="mi2" extend="$mi" disabled="false"/>` | shows `[] []`. Type `5` in `mi2`: `[5] [5]` |
| `<section disabled><mathInput name="mi"/></section><mathInput name="mi2" extend="$mi"/>` | shows `[] []`. Type `5` in `mi2`: `[5] [5]` |

**Exceptions.** `fixed` and `fixLocation` follow the source wherever it sits: INHERITANCE-1.6.
Display settings: INHERITANCE-1.8. A hidden entry inside a list: LISTS-1.5.

**Why.** `fixed` is refused at the source, so a reference takes it whatever its source's reason;
nothing at the source refuses a write past `disabled`, so the reference's own setting can decide.
Hiding and style are about presentation, which follows where the reference is drawn. Content meant
to be shown only elsewhere is defined in a `<setup>`.

**Related.** INHERITANCE-1.4, INHERITANCE-1.5, INHERITANCE-1.6, REFERENCES-1.2, REFERENCES-1.3,
PROPERTIES-1.1, LISTS-1.5.

**Status.** Known violations: #5781 (the cells core: a label an extend takes loses its own
`styleNumber`), #5783 (both cores: an extend of a list's entry takes the style of the graph the list is
in).

**Cases.**

```yaml case
name: an extend of a text in a hidden section is shown
doenetML: <section hide><text name="t">a</text></section><text extend="$t"/>
expect: { shows: a }
```

```yaml case
name: a reference to a hidden text is hidden
doenetML: <text name="t" hide>a</text><p>$t</p><text extend="$t"/><p>b</p>
expect: { shows: b }
```

```yaml case
name: a reference with its own hide="false" is shown
doenetML: <text name="t" hide>a</text><text extend="$t" hide="false"/>
expect: { shows: a }
```

```yaml case
name: a reference to a hidden group is hidden
doenetML: <group name="g" hide><text>a</text></group><p>$g</p><p>b</p>
expect: { shows: b }
```

```yaml case
name: a reference to a hidden list is hidden
doenetML: <list name="l" hide>1 2</list><p>$l</p><p>b</p>
expect: { shows: b }
```

```yaml case
name: a text made from a conditional is hidden with it, as the conditional's hide changes
doenetML: |
    <booleanInput name="h" />
    <booleanInput name="h2" prefill="true" />
    <mathInput name="n" />
    <p>a: <conditionalContent hide="$h" name="cc">
        <case condition="$n < 0"><text>dog</text></case>
        <else><text>mouse</text></else>
    </conditionalContent></p>
    <p>a1: <text extend="$cc" /></p>
    <p>b: <conditionalContent hide="$h2" name="cc2">
        <case condition="$n < 0"><text>dog</text></case>
        <else><text>mouse</text></else>
    </conditionalContent></p>
    <p>b1: <text extend="$cc2" /></p>
expect: { shows: "[false] [true] [] a: mouse a1: mouse b: b1:" }
steps:
    - do: setBoolean
      name: h
      value: true
      expect: { shows: "[true] [true] [] a: a1: b: b1:" }
    - do: setBoolean
      name: h2
      value: false
      expect: { shows: "[true] [false] [] a: a1: b: mouse b1: mouse" }
    - do: typeMath
      name: n
      value: "-3"
      expect: { shows: "[true] [false] [-3] a: a1: b: dog b1: dog" }
    - do: setBoolean
      name: h
      value: false
      expect: { shows: "[false] [false] [-3] a: dog a1: dog b: dog b1: dog" }
    - do: setBoolean
      name: h2
      value: true
      expect: { shows: "[false] [true] [-3] a: dog a1: dog b: b1:" }
```

```yaml case
name: a property of a hidden component is shown
doenetML: <text name="t" hide>a</text><p>$t.value</p>
expect: { shows: a }
```

```yaml case
name: a bare reference to a hidden input is its value, shown; an extend of it is hidden
doenetML: <mathInput name="mi" hide prefill="2"/><p>$mi</p><mathInput extend="$mi"/>
expect: { shows: "2" }
```

```yaml case
name: an extend takes its style from where it sits, not the source's container
doenetML: <graph styleNumber="5"><point name="P">(1,2)</point></graph><graph><point name="Q" extend="$P"/></graph><p>$P.styleNumber $Q.styleNumber</p>
expect: { shows: "[graph] [graph] 5 1" }
```

```yaml case
principle: INHERITANCE-1.5
name: an extend of a disabled input is disabled
doenetML: <mathInput name="mi" disabled/><mathInput name="mi2" extend="$mi"/><mathInput name="free"/>
expect: { shows: "[] [] []" }
steps:
    - do: typeMath
      name: mi2
      value: "5"
      expect: { shows: "[] [] []" }
    - do: typeMath
      name: free
      value: "1"
      expect:
          showsOf:
              - { name: free, shows: "[1]" }
```

```yaml case
name: an input disabled as the document runs disables its extend, not one written disabled="false"
principle: INHERITANCE-1.4
doenetML: |
    <textInput name="t" prefill="a"/><textInput name="e" extend="$t"/><textInput name="f" extend="$t" disabled="false"/><booleanInput name="b" bindValueTo="$t.disabled"/>
    <p name="p">$t.disabled $e.disabled $f.disabled|$t</p>
expect: { showsOf: [{ name: p, shows: "false false false|a" }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "true true false|a" }] } }
    - { do: typeText, name: e, value: x, expect: { showsOf: [{ name: p, shows: "true true false|a" }] } }
    - { do: typeText, name: f, value: k, expect: { showsOf: [{ name: p, shows: "true true false|k" }] } }
    - { do: setBoolean, name: b, value: false, expect: { showsOf: [{ name: p, shows: "false false false|k" }] } }
    - { do: typeText, name: e, value: y, expect: { showsOf: [{ name: p, shows: "false false false|y" }] } }
```

```yaml case
principle: INHERITANCE-1.5
name: disabled="false" on an extend of a disabled input decides
doenetML: <mathInput name="mi" disabled/><mathInput name="mi2" extend="$mi" disabled="false"/>
expect: { shows: "[] []" }
steps:
    - do: typeMath
      name: mi2
      value: "5"
      expect: { shows: "[5] [5]" }
```

```yaml case
principle: INHERITANCE-1.5
name: an extend of an input disabled by its section is enabled
doenetML: <section disabled><mathInput name="mi"/></section><mathInput name="mi2" extend="$mi"/>
expect: { shows: "[] []" }
steps:
    - do: typeMath
      name: mi2
      value: "5"
      expect: { shows: "[5] [5]" }
```

```yaml case
name: a reference to a hidden selection is hidden, unless it writes hide false, and follows a hide that changes
doenetML: |
    <booleanInput name="h"/>
    <p><selectFromSequence name="c" from="5" to="5" hide="$h"/> <selectFromSequence name="d" from="6" to="6" hide/></p>
    <p>$c $d <number extend="$d" hide="false"/></p>
expect: { shows: "[false] 5 5 6" }
steps:
    - do: setBoolean
      name: h
      value: true
      expect: { shows: "[true] 6" }
    - do: setBoolean
      name: h
      value: false
      expect: { shows: "[false] 5 5 6" }
```

```yaml case
principle: [INHERITANCE-1.5, INHERITANCE-1.7]
name: disabled written on a group's extend; disabled="false" on an extend of that, or on a copy of it, decides
doenetML: |
    <group name="g"><textInput name="ti" prefill="hello"/><text extend="$ti.value"/></group>
    <group extend="$g" disabled name="g2"/>
    <group extend="$g2" disabled="false" name="g3"/>
    <group copy="$g2" disabled="false" name="g4"/>
expect:
    shows: "[hello] hello [hello] hello [hello] hello [hello] hello"
    references:
        - { ref: $g.disabled, value: false }
        - { ref: $g.ti.disabled, value: false }
        - { ref: $g2.disabled, value: true }
        - { ref: $g2.ti.disabled, value: true }
        - { ref: $g3.disabled, value: false }
        - { ref: $g3.ti.disabled, value: false }
        - { ref: $g4.disabled, value: false }
        - { ref: $g4.ti.disabled, value: false }
steps:
    - do: typeText
      name: g2.ti
      value: nope
      expect: { shows: "[hello] hello [hello] hello [hello] hello [hello] hello" }
    - do: typeText
      name: g.ti
      value: bye
      expect: { shows: "[bye] bye [bye] bye [bye] bye [hello] hello" }
    - do: typeText
      name: g3.ti
      value: this
      expect: { shows: "[this] this [this] this [this] this [hello] hello" }
    - do: typeText
      name: g4.ti
      value: that
      expect: { shows: "[this] this [this] this [this] this [that] that" }
```

```yaml case
name: a reference to a hidden select is hidden
variants: [1, 2]
doenetML: |
    <p><select name="s1"><option><text>a</text></option><option><text>b</text></option></select>, <select name="s2" hide><option><text>c</text></option><option><text>d</text></option></select></p>
    <p>$s1, $s2</p>
expect: { shows: "«a», «a»," }
```

```yaml case
name: a reference to a name inside a hidden select is shown, unless it writes its own hide
variants: [1, 2]
doenetML: |
    <p><select name="s1"><option><text name="t1">a</text><text name="t2">b</text></option><option><text name="t1">c</text><text name="t2">d</text></option></select>|<select name="s2" hide><option><text name="t1">e</text><text name="t2">f</text></option><option><text name="t1">g</text><text name="t2">h</text></option></select></p>
    <p>$s1.t1, <text extend="$s1.t2" hide/>, <text extend="$s2.t1" hide="false"/>, $s2.t2</p>
expect: { shows: "«a»«b»| «a», , «c», «d»" }
```

```yaml case
name: a reference to a select is hidden and shown with it as its hide changes
variants: [1, 2]
doenetML: |
    <booleanInput name="h1"/><booleanInput name="h2" prefill="true"/>
    <p><select name="c" hide="$h1"><option><text>a</text></option><option><text>b</text></option></select>, <select name="d" hide="$h2"><option><text>c</text></option><option><text>d</text></option></select></p>
    <p>$c, $d</p>
expect: { shows: "[false] [true] «c», «c»," }
steps:
    - { do: setBoolean, name: h1, value: true, expect: { shows: "[true] [true] , ," } }
    - { do: setBoolean, name: h2, value: false, expect: { shows: "[true] [false] , «d» , «d»" } }
    - { do: setBoolean, name: h1, value: false, expect: { shows: "[false] [false] «c», «d» «c», «d»" } }
```

```yaml case
name: a prime selection's hide may follow a value, and a reference to it is hidden with it
doenetML: |
    <booleanInput name="h"/><booleanInput name="h2" prefill="true"/>
    <p><selectPrimeNumbers name="c" from="5" to="5" hide="$h"/> <selectPrimeNumbers name="d" from="7" to="7" hide="$h2"/></p>
    <p>$c $d</p>
expect: { shows: "[false] [true] 5 5" }
steps:
    - { do: setBoolean, name: h, value: true, expect: { shows: "[true] [true]" } }
    - { do: setBoolean, name: h2, value: false, expect: { shows: "[true] [false] 7 7" } }
    - { do: setBoolean, name: h, value: false, expect: { shows: "[false] [false] 5 7 5 7" } }
```

```yaml case
name: "a reference to a hidden component is hidden, whatever its kind: a value, a group, a selection, a repeat, a conditional, a sequence, and tags made from them"
doenetML: |
    <p><math name="m" hide>x</math><text name="t" hide>hi</text><group name="grp" hide><text>g1</text></group><select name="sel" hide><option><text>s1</text></option></select><repeatForSequence name="rep" length="2" valueName="v" hide><text>r$v</text></repeatForSequence><conditionalContent name="cc" condition="true" hide><text>c1</text></conditionalContent><selectFromSequence name="sfs" from="7" to="7" hide/><sequence name="seq" to="2" hide/>a</p>
    <p>[$m] [$t] [$grp] [$sel] [$rep] [$cc] [$sfs] [$seq]</p>
    <p>[<group extend="$grp"/>] [<group copy="$grp"/>] [<text extend="$sel"/>] [<text copy="$sel"/>]</p>
expect: { shows: "a [] [] [] [] [] [] [] [] [] [] [] []" }
```

```yaml case
name: a reference to a hidden list, list operator or collect is hidden, and so is a tag made from one
doenetML: |
    <setup><line name="l1">y=x</line><line name="l2">y=1-x</line></setup>
    <p><list name="nl" hide>1 2</list><list type="point" name="pl" hide>(1,2) (3,4)</list><cumulativeSum name="cs" hide>1 2</cumulativeSum><sort name="srt" hide>2 1</sort><shuffle name="shf" hide>9</shuffle><intersection name="int" hide>$l1 $l2</intersection><substitute name="sub" match="x" replacement="y" hide>x^2</substitute><samplePrimeNumbers name="spn" hide/>a</p>
    <section name="sec"><number>11</number><number>12</number></section>
    <p><collect name="col" componentType="number" from="$sec" hide/>b</p>
    <p>[$nl] [$pl] [$cs] [$srt] [$shf] [$col] [$int] [$sub] [$spn]</p>
    <p>[<list extend="$nl"/>] [<sort extend="$srt"/>]</p>
expect: { shows: "a 11 12 b [] [] [] [] [] [] [] [] [] [] []" }
```

```yaml case
name: hiding from a container or a setup does not carry to a reference, and hide written on the reference decides, for a group, a list and a select
doenetML: |
    <p hide><math name="mp">y</math><group name="gp"><text>gp1</text></group><list name="nlp">3 4</list><select name="sp"><option><text>sp1</text></option></select></p>
    <setup><group name="gs"><text>gs1</text></group></setup>
    <group name="grp" hide><text>g1</text></group>
    <list name="nl" hide>1 2</list>
    <select name="sel" hide><option><text>s1</text></option></select>
    <group name="inner"><group hide><text>a</text></group><text>b</text></group>
    <group name="holdsRef">$grp</group>
    <group name="ext" extend="$grp"/>
    <p>[$mp] [$gp] [$nlp] [$sp] [$gs]</p>
    <p>[<group extend="$grp" hide="false"/>] [<list extend="$nl" hide="false"/>] [<text extend="$sel" hide="false"/>] [<text copy="$sel" hide="false"/>]</p>
    <p>[$inner] [$holdsRef] [$ext]</p>
expect: { shows: "b [y] [gp1] [3, 4] [sp1] [gs1] [g1] [1, 2] [s1] [s1] [b] [] []" }
```

```yaml case
principle: PROPERTIES-1.1
name: a reference to a part, an entry or a property of a hidden group, select, repeat, list or sort is shown
doenetML: |
    <select name="sel" hide><option><text name="t1">a</text><text name="t2">b</text></option></select>
    <repeatForSequence name="rep" length="2" valueName="v" hide><text>r$v</text></repeatForSequence>
    <list name="nl" hide>1 2</list>
    <sort name="srt" hide>2 1</sort>
    <group name="grp" hide><point name="P">(1,2)</point></group>
    <p>[$sel.t1] [$sel.t2] [$rep[1]] [$rep[2].v] [$nl[1]] [$srt[1]]</p>
    <p>[$grp.P] [$P.x] [$nl.numItems]</p>
expect: { shows: "[a] [b] [r1] [2] [1] [1] [( 1, 2 )] [1] [2]" }
```

```yaml case
name: a reference to a named reference is hidden as that reference is, and follows its source as its hide changes
doenetML: |
    <booleanInput name="h" prefill="true"/>
    <select name="selh" hide="$h"><option><text name="tin">s1</text></option></select>
    <select name="sel"><option><text>s2</text></option></select>
    <group name="x2" extend="$selh"/>
    <text name="e9" extend="$selh"/>
    <text name="e2" extend="$sel" hide/>
    <text name="e10" extend="$e9"/>
    <text name="e3" extend="$selh" hide="false"/>
    <group name="G" hide><text name="u">u</text></group>
    <group name="E" extend="$G"><text name="w">w</text></group>
    <group name="gh" hide><text name="t">t</text></group>
    <p>[$x2] [$e9] [$e2] [$e10] [<text extend="$e9"/>]</p>
    <p>[$e3] [$w] [$t] [$x2.tin]</p>
expect: { shows: "[true] s2 s1 [] [] [] [] [] [s1] [w] [t] [s1]" }
steps:
    - do: setBoolean
      name: h
      value: false
      expect: { shows: "[false] s1 s2 s1 s1 s1 s1 [s1] [s1] [] [s1] [s1] [s1] [w] [t] [s1]" }
```

```yaml case
principle: REFERENCES-1.3
name: a bare reference to a hidden answer is its submitted response, shown
doenetML: <answer name="a" hide><mathInput prefill="y"/><award>y</award></answer><p>[$a]</p>
expect: { shows: "[＿]" }
steps:
    - do: submit
      name: a
      expect: { shows: "[y]" }
```

```yaml case
name: a reference to a group or a list is hidden and shown with it as its hide changes
doenetML: |
    <booleanInput name="h" prefill="true"/>
    <group name="grp" hide="$h"><text>g1</text></group>
    <list name="nl" hide="$h">1 2</list>
    <p>[$grp] [$nl]</p>
expect: { shows: "[true] [] []" }
steps:
    - do: setBoolean
      name: h
      value: false
      expect: { shows: "[false] g1 1, 2 [g1] [1, 2]" }
    - do: setBoolean
      name: h
      value: true
      expect: { shows: "[true] [] []" }
```

```yaml case
name: in a repeat's template, a reference to a hidden group is hidden, and so is a reference to the iteration holding it
doenetML: |
    <booleanInput name="h" prefill="true"/>
    <group name="outer" hide><text>o</text></group>
    <p><repeat for="1 2" valueName="v" name="r"><group name="g" hide><text>a$v</text></group>[$g][$outer]</repeat></p>
    <p>[$r[1].g] [$r[1]]</p>
expect: { shows: "[true] [] [], [] [] [] [[] []]" }
steps:
    - do: setBoolean
      name: h
      value: false
      expect: { shows: "[false] [] [], [] [] [] [[] []]" }
```

```yaml case
principle: INHERITANCE-1.12
name: a reference to a hidden text is left out of a choice's text and of a list item, and comes back as the text is shown
doenetML: |
    <booleanInput name="h" prefill="true"/>
    <text name="t" hide="$h">hi</text>
    <choiceInput name="ci"><choice name="c">a $t b</choice></choiceInput>
    <ol><li>$t more</li></ol>
expect:
    shows: "[true] [] more"
    references:
        - { ref: $c.text, value: a  b }
steps:
    - do: setBoolean
      name: h
      value: false
      expect:
          shows: "[false] hi [] hi more"
          references:
              - { ref: $c.text, value: a hi b }
```

```yaml case
principle: LISTS-1.5
name: a reference to a sort or shuffle inside a hidden group or case is shown, as inside a hidden paragraph, section or setup, and so are its entries
doenetML: |
    <group hide><sort name="n1"><number>1</number><math>2</math></sort></group><p name="w1">1: $n1</p><p name="e1"><sort>$n1[1] $n1[2]</sort></p>
    <conditionalContent hide><case condition="true"><sort name="n2"><number>1</number><math>2</math></sort></case></conditionalContent><p name="w2">2: $n2</p><p name="e2"><sort>$n2[1] $n2[2]</sort></p>
    <p hide><sort name="n3"><number>1</number><math>2</math></sort></p><p name="w3">3: $n3</p><p name="e3"><sort>$n3[1] $n3[2]</sort></p>
    <section hide><sort name="n4"><number>1</number><math>2</math></sort></section><p name="w4">4: $n4</p><p name="e4"><sort>$n4[1] $n4[2]</sort></p>
    <setup><sort name="n5"><number>1</number><math>2</math></sort></setup><p name="w5">5: $n5</p><p name="e5"><sort>$n5[1] $n5[2]</sort></p>
    <group hide><shuffle name="n6"><number>1</number><math>2</math></shuffle></group><p name="w6">6: <sort>$n6</sort></p><p name="e6"><sort>$n6[1] $n6[2]</sort></p>
expect:
    showsOf:
        - { name: w1, shows: "1: 1, 2" }
        - { name: e1, shows: "1, 2" }
        - { name: w2, shows: "2: 1, 2" }
        - { name: e2, shows: "1, 2" }
        - { name: w3, shows: "3: 1, 2" }
        - { name: e3, shows: "1, 2" }
        - { name: w4, shows: "4: 1, 2" }
        - { name: e4, shows: "1, 2" }
        - { name: w5, shows: "5: 1, 2" }
        - { name: e5, shows: "1, 2" }
        - { name: w6, shows: "6: 1, 2" }
        - { name: e6, shows: "1, 2" }
expectedFailures:
    js:
        ref: "#4500"
        reason: "a reference to a sort or shuffle inside a hidden group or case is hidden"
        fails:
            - "after the load: w1 shows"
            - "after the load: w2 shows"
            - "after the load: w6 shows"
```

```yaml case
name: a hidden text stays hidden read through extends of the paragraph it is in, one of them with hide="false", until the tag reading it writes hide="false"
doenetML: |
    <p name="a">A: <text name="t" hide>secret</text></p>
    <p name="b" extend="$a"/>
    <p name="c" extend="$a" hide="false"/>
    <p name="q">[$a.t][$b.t][$c.t]</p>
    <p name="r">[<text extend="$a.t"/>][<text extend="$b.t"/>][<text extend="$c.t"/>]</p>
    <p name="s">[<text extend="$a.t" hide="false"/>][<text extend="$b.t" hide="false"/>][<text extend="$c.t" hide="false"/>]</p>
expect: { showsOf: [{ name: a, shows: "A:" }, { name: b, shows: "A:" }, { name: c, shows: "A:" }, { name: q, shows: "[][][]" }, { name: r, shows: "[][][]" }, { name: s, shows: "[secret][secret][secret]" }] }
```

```yaml case
name: a hide written on an extend, reading an input, hides that extend alone as the input changes
doenetML: |
    <text name="t">hello</text><booleanInput name="h1"/><booleanInput name="h2" prefill="true"/>
    <p name="p">[<text extend="$t" hide="$h1"/>][<text extend="$t" hide="$h2"/>][$t]</p>
expect: { showsOf: [{ name: p, shows: "[hello][][hello]" }] }
steps:
    - { do: setBoolean, name: h1, value: true, expect: { showsOf: [{ name: p, shows: "[][][hello]" }] } }
    - { do: setBoolean, name: h2, value: false, expect: { showsOf: [{ name: p, shows: "[][hello][hello]" }] } }
    - { do: setBoolean, name: h1, value: false, expect: { showsOf: [{ name: p, shows: "[hello][hello][hello]" }] } }
    - { do: setBoolean, name: h2, value: true, expect: { showsOf: [{ name: p, shows: "[hello][][hello]" }] } }
```

```yaml case
name: a label shows nothing for a hidden point it reads, and a text shows the point's value all the same
principle: VALUES-2.2
doenetML: |
    <booleanInput name="h"/><graph><point name="P" hide="$h">(1,2)</point><point name="Q">(3,4)<label>a $P b</label></point></graph><text name="t">$P</text>
expect: { renders: { Q: { label: "a \\(\\left( 1, 2 \\right)\\) b" } }, showsOf: [{ name: t, shows: "(1,2)" }] }
steps:
    - { do: setBoolean, name: h, value: true, expect: { renders: { Q: { label: "a  b" } }, showsOf: [{ name: t, shows: "(1,2)" }] } }
    - { do: setBoolean, name: h, value: false, expect: { renders: { Q: { label: "a \\(\\left( 1, 2 \\right)\\) b" } } } }
```

```yaml case
name: a label an extend or a copy takes from its source keeps the styleNumber written on the label, and one that writes none is in the style of the object it labels
doenetML: |
    <graph>
      <point name="P" styleNumber="2">(1,2)<label styleNumber="3">A</label></point><point name="E" extend="$P"/><point name="C" copy="$P"/>
      <point name="Q" styleNumber="2">(3,4)<label>B</label></point><point name="F" extend="$Q" styleNumber="4"/><point name="G" extend="$P"><label>D</label></point>
    </graph>
expect:
    renders:
        E: { label: A, style: { markerColor: "#D4042D", labelColor: "#BE5A0E" } }
        C: { label: A, style: { markerColor: "#D4042D", labelColor: "#BE5A0E" } }
        F: { label: B, style: { markerColor: "#644CD6", labelColor: "#644CD6" } }
        G: { label: D, style: { markerColor: "#D4042D", labelColor: "#D4042D" } }
expectedFailures:
    cells:
        ref: "#5781"
        reason: "an extend's label is in its object's style"
        fails:
            - "after the load: renders E: style.labelColor"
```

```yaml case
name: an extend of a graph or a section that writes its own styleNumber restyles what in it writes none, and not what is in a group or a graph with its own; a repeat's reaches what it makes
doenetML: |
    <graph name="g" styleNumber="5"><point name="A">(3,5)</point><group styleNumber="4"><point name="B">(-1,1)</point></group></graph><graph name="h" extend="$g" styleNumber="2"/>
    <section name="s" styleNumber="5"><graph><point name="C">(3,5)</point></graph><graph styleNumber="4"><point name="D">(-1,1)</point></graph></section><section name="t" extend="$s" styleNumber="2"/>
    <graph><repeat name="r" for="1 2" valueName="v" styleNumber="4"><point name="P">($v,0)</point></repeat></graph>
    <p name="p">$g.A.styleNumber $g.B.styleNumber $h.A.styleNumber $h.B.styleNumber</p>
    <p name="q">$s.C.styleNumber $s.D.styleNumber $t.C.styleNumber $t.D.styleNumber</p>
    <p name="w">$r[1].P.styleNumber $r[2].P.styleNumber</p>
expect: { showsOf: [{ name: p, shows: "5 4 2 4" }, { name: q, shows: "5 4 2 4" }, { name: w, shows: "4 4" }] }
```

### INHERITANCE-1.7: a copy takes the attributes written on its source, not those where the source sits

**Rule.** `copy="$x"` takes exactly the attributes written on `x`, with references in them still
live, and nothing from `x`'s container: it is a new component, written again where the copy is
(COPIES-1.1). A copy written as another type (`<text copy="$m"/>` of a `<math fixed>`) takes them
too. An attribute written on the copy decides.

A copy follows INHERITANCE-1.5 with no `fixed` exception: a write to a copy doesn't reach its
source, so nothing there refuses it. `fixed` written on `P` makes a copy of `P` fixed, and
`fixed="false"` written on the copy undoes it; a point fixed only by its graph gives a copy that
drags.

**Examples.**
| Written | Result |
|---|---|
| `<graph fixed><point name="P">(1,2)</point></graph><graph><point name="Q" copy="$P"/></graph><p>$P $Q</p>` | shows `[graph] [graph] (1, 2) (1, 2)`. Drag `Q` to (3, 4): `[graph] [graph] (1, 2) (3, 4)` |
| `<graph><point name="P" fixed>(1,2)</point><point name="Q" copy="$P"/></graph><p>$Q</p>` | shows `[graph] (1, 2)`. Drag `Q` to (3, 4): the same |
| `<graph><point name="P" fixed>(1,2)</point><point name="Q" copy="$P" fixed="false"/></graph><p>$Q</p>` | shows `[graph] (1, 2)`. Drag `Q` to (3, 4): `[graph] (3, 4)` |
| `<math name="m" fixed>1</math><text name="t" copy="$m"/><p>$t.fixed</p>` | shows `1 1 true` |
| `<section hide><text name="t">a</text></section><text copy="$t"/>` | shows `a` |
| `<text name="t">a</text><group styleNumber="3"><text name="u" copy="$t"/></group><p>$u.styleNumber</p>` | shows `a a 3` |

**Exceptions.** Which of the reader's changes to the source a copy starts from: COPIES-1.2. A
`copyWithState`: COPIES-1.1. `labelIsName`: INHERITANCE-1.9.

**Related.** COPIES-1.1, COPIES-1.2, INHERITANCE-1.5, INHERITANCE-1.6, ATTRIBUTES-2.4.

**Status.** Known violations: #3218 (in the JavaScript core, a copy of a component with no
`styleNumber` written takes the source's default style, not the container the copy sits in).

**Cases.**

```yaml case
name: a copy takes nothing from where its source sits
doenetML: <graph fixed><point name="P">(1,2)</point></graph><graph><point name="Q" copy="$P"/></graph><p>$P $Q</p>
expect: { shows: "[graph] [graph] (1,2) (1,2)" }
steps:
    - do: drag
      name: Q
      to: [3, 4]
      expect: { shows: "[graph] [graph] (1,2) (3,4)" }
```

```yaml case
name: a copy takes fixed written on its source
doenetML: <graph><point name="P" fixed>(1,2)</point><point name="Q" copy="$P"/></graph><p>$Q</p><graph><point name="free">(0,0)</point></graph>
expect: { shows: "[graph] (1,2) [graph]" }
steps:
    - do: drag
      name: Q
      to: [3, 4]
      expect: { shows: "[graph] (1,2) [graph]" }
    - do: drag
      name: free
      to: [1, 1]
      expect:
          renders:
              free: { coords: [1, 1] }
```

```yaml case
name: an attribute written on a copy decides
doenetML: <graph><point name="P" fixed>(1,2)</point><point name="Q" copy="$P" fixed="false"/></graph><p>$Q</p>
expect: { shows: "[graph] (1,2)" }
steps:
    - do: drag
      name: Q
      to: [3, 4]
      expect: { shows: "[graph] (3,4)" }
```

```yaml case
name: a copy as another type takes its source's fixed
doenetML: <math name="m" fixed>1</math><text name="t" copy="$m"/><p>$t.fixed</p>
expect: { shows: 1 1 true }
```

```yaml case
name: a copy of a text in a hidden section is shown
doenetML: <section hide><text name="t">a</text></section><text copy="$t"/>
expect: { shows: a }
```

```yaml case
name: with no style on its source, a copy takes the container it sits in
doenetML: <text name="t">a</text><group styleNumber="3"><text name="u" copy="$t"/></group><p>$u.styleNumber</p>
expect: { shows: a a 3 }
expectedFailures:
    js:
        ref: "#3218"
        reason: "the copy takes its source's default style 0, not the 3 of the group it sits in"
        fails:
            - "after the load: shows"
```

```yaml case
name: fixLocation written on a copy decides; on an extend it can't unfix a location-fixed source
doenetML: |
    <graph>
      <point name="F" fixLocation>(5,6)</point>
      <point name="H">(1,1)</point>
    </graph>
    <graph>
      <point name="XF" extend="$F" fixLocation="false"/>
      <point name="CF" copy="$F" fixLocation="false"/>
      <point name="XH" extend="$H" fixLocation/>
      <point name="XF2" extend="$F"/>
      <point name="CF2" copy="$F"/>
    </graph>
expect:
    renders:
        F: { movable: false }
        H: { movable: true }
        XF: { movable: false }
        CF: { movable: true }
        XH: { movable: false }
        XF2: { movable: false }
        CF2: { movable: false }
    references:
        - { ref: $XF.fixLocation, value: "true" }
        - { ref: $CF.fixLocation, value: "false" }
steps:
    - do: drag
      name: CF
      to: [7, 8]
      expect:
          renders:
              F: { coords: [5, 6] }
              CF: { coords: [7, 8] }
    - do: drag
      name: H
      to: [2, 2]
      expect:
          renders:
              H: { coords: [2, 2] }
              XH: { coords: [2, 2] }
expectedFailures:
    js:
        ref: "#3204"
        reason: 'fixLocation="false" on an extend of a location-fixed point unfixes it, and it reports false'
        fails:
            - "after the load: renders XF: movable"
            - "after the load: $XF.fixLocation is"
```


```yaml case
principle: COPIES-2.1
name: a copy of a fixed group's extend is fixed, and unlinked; with fixed="false" written on it, it drags on its own
doenetML: |
    <graph><group name="g"><point name="A">(1,2)</point></group></graph>
    <graph><group extend="$g" fixed name="g2"/></graph>
    <graph><group copy="$g2" name="g3"/></graph>
    <graph><group copy="$g2" fixed="false" name="g4"/></graph>
expect:
    renders:
        g3.A: { coords: [1, 2], movable: false }
        g4.A: { coords: [1, 2], movable: true }
    references:
        - { ref: $g4.fixed, value: false }
        - { ref: $g4.A.fixed, value: false }
steps:
    - do: drag
      name: A
      to: [3, 4]
      expect:
          renders:
              A: { coords: [3, 4] }
              g2.A: { coords: [3, 4] }
              g3.A: { coords: [1, 2] }
              g4.A: { coords: [1, 2] }
    - do: drag
      name: g3.A
      to: [5, 6]
      expect:
          renders:
              A: { coords: [3, 4] }
              g3.A: { coords: [1, 2] }
    - do: drag
      name: g4.A
      to: [9, 0]
      expect:
          renders:
              A: { coords: [3, 4] }
              g2.A: { coords: [3, 4] }
              g3.A: { coords: [1, 2] }
              g4.A: { coords: [9, 0] }
```

```yaml case
principle: LISTS-1.4
name: "a copy of a component made from an entry takes what is written on the entry's source"
doenetML: |
  <booleanInput name="b" />
  <graph name="g">
    <point name="A" fixed="$b">(1,2)</point>
    <point name="F" fixLocation>(5,6)</point>
    <vector name="v" headDraggable="false">(1,2)</vector>
    <point name="K" fixed>(9,9)</point>
  </graph>
  <collect name="c" componentType="point" from="$g" />
  <collect name="cv" componentType="vector" from="$g" />
  <graph>
    <point name="E" extend="$c[1]" />
    <point name="U" copy="$E" />
    <point name="EF" extend="$c[2]" />
    <point name="UF" copy="$EF" />
    <vector name="EV" extend="$cv[1]" />
    <vector name="UV" copy="$EV" />
  </graph>
  <graph>
    <point name="EK" extend="$c[3]" />
    <point name="UK" copy="$EK" />
  </graph>
  <graph fixed><point name="UG" copy="$E" /></graph>
  <graph fixed="false" fixLocation="false">
    <point name="UH" copy="$E" />
    <point name="UHF" copy="$EF" />
    <point name="UHA" copy="$A" />
  </graph>
expect:
  renders:
    U: { movable: true }
    UF: { movable: false }
    UG: { movable: true }
    UHF: { movable: false }
    UK: { movable: false }
    UV: { movable: true, headMovable: false, tailMovable: true }
  references:
    - { ref: $U.fixed, value: false }
    - { ref: $UF.fixLocation, value: true }
    - { ref: $UG.fixed, value: false }
    - { ref: $UH.fixed, value: false }
    - { ref: $UHA.fixed, value: false }
    - { ref: $UHF.fixLocation, value: true }
    - { ref: $UK.fixed, value: true }
    - { ref: $E.fixed, value: false }
    - { ref: $EK.fixed, value: true }
steps:
  - do: setBoolean
    name: b
    value: true
    expect:
      renders:
        U: { movable: false }
        UG: { movable: false }
      references:
        - { ref: $U.fixed, value: true }
        - { ref: $UG.fixed, value: true }
        - { ref: $UH.fixed, value: true }
        - { ref: $UHA.fixed, value: true }
        - { ref: $E.fixed, value: true }
  - do: setBoolean
    name: b
    value: false
    expect: {}
  - do: drag
    name: U
    to: [7, 7]
    expect:
      references:
        - { ref: $U, value: "(7,7)" }
        - { ref: $A, value: "(1,2)" }
  - do: drag
    name: UF
    to: [0, 0]
    expect:
      references:
        - { ref: $UF, value: "(5,6)" }
  - do: drag
    name: UHF
    to: [0, 0]
    expect:
      references:
        - { ref: $UHF, value: "(5,6)" }
  - do: drag
    name: UK
    to: [3, 3]
    expect:
      references:
        - { ref: $UK, value: "(9,9)" }
        - { ref: $K, value: "(9,9)" }
expectedFailures:
    cells:
        ref: "#3844"
        reason: "a copy of a vector's entry doesn't take the headDraggable written on its source"
        fails:
            - "after the load: renders UV: headMovable"
```

```yaml case
principle: LISTS-1.4
name: "a copy of an entry of a list of points, or of one reached through another list, takes what is written on the entry's source"
doenetML: |
  <booleanInput name="b" />
  <graph>
    <list type="point" name="pl"><point fixed="$b">(1,2)</point><point fixLocation>(3,4)</point></list>
    <list extend="$pl" name="j" />
    <list type="point" name="o">$pl</list>
    <list type="point" name="o2">$pl[1] $pl[2]</list>
    <point copy="$pl[1]" name="plC1" /><point extend="$pl[1]" name="plE1" /><point copy="$pl[2]" name="plC2" />
    <point copy="$j[1]" name="jC1" /><point extend="$j[1]" name="jE1" /><point copy="$j[2]" name="jC2" />
    <point copy="$o[1]" name="oC1" /><point extend="$o[1]" name="oE1" /><point copy="$o[2]" name="oC2" />
    <point copy="$o2[1]" name="o2C1" /><point extend="$o2[1]" name="o2E1" /><point copy="$o2[2]" name="o2C2" />
  </graph>
expect:
  references:
    - { ref: $plC1.fixed, value: false }
    - { ref: $plE1.fixed, value: false }
    - { ref: $plC2.fixLocation, value: true }
    - { ref: $jC1.fixed, value: false }
    - { ref: $jE1.fixed, value: false }
    - { ref: $jC2.fixLocation, value: true }
    - { ref: $oC1.fixed, value: false }
    - { ref: $oE1.fixed, value: false }
    - { ref: $oC2.fixLocation, value: true }
    - { ref: $o2C1.fixed, value: false }
    - { ref: $o2E1.fixed, value: false }
    - { ref: $o2C2.fixLocation, value: true }
steps:
  - do: setBoolean
    name: b
    value: true
    expect:
      references:
        - { ref: $plC1.fixed, value: true }
        - { ref: $plE1.fixed, value: true }
        - { ref: $jC1.fixed, value: true }
        - { ref: $jE1.fixed, value: true }
        - { ref: $oC1.fixed, value: true }
        - { ref: $oE1.fixed, value: true }
        - { ref: $o2C1.fixed, value: true }
        - { ref: $o2E1.fixed, value: true }
```

```yaml case
name: "a copy of a math, a boolean, a point, a list or a list entry, as its own type or another, has the fixed written on its source, false too, and with none that of the paragraph, group or graph it sits in"
doenetML: |
    <setup><math name="m">y</math><math name="mf" fixed>y</math><math name="mu" fixed="false">y</math><boolean name="b">true</boolean><boolean name="bf" fixed>true</boolean><boolean name="bu" fixed="false">true</boolean><point name="P">(1,2)</point><point name="Pf" fixed>(1,2)</point><point name="Pu" fixed="false">(1,2)</point><list type="math" name="ml">a b</list><list type="math" name="mlf" fixed>a b</list><list type="math" name="mlu" fixed="false">a b</list><list type="point" name="pl">(1,2) (3,4)</list><list type="point" name="plf" fixed>(1,2) (3,4)</list><list type="point" name="plu" fixed="false">(1,2) (3,4)</list><number name="n">2</number><number name="nf" fixed>2</number><number name="nu" fixed="false">2</number></setup>
    <math copy="$m" name="no0"/><boolean copy="$b" name="no1"/><point copy="$P" name="no2"/><list copy="$ml" name="no3"/><math copy="$ml[1]" name="no4"/><point copy="$pl[1]" name="no5"/><text copy="$m" name="no6"/><math copy="$n" name="no7"/><text copy="$ml[1]" name="no8"/><math copy="$mf" name="nf0"/><boolean copy="$bf" name="nf1"/><point copy="$Pf" name="nf2"/><list copy="$mlf" name="nf3"/><math copy="$mlf[1]" name="nf4"/><point copy="$plf[1]" name="nf5"/><text copy="$mf" name="nf6"/><math copy="$nf" name="nf7"/><text copy="$mlf[1]" name="nf8"/><math copy="$mu" name="nu0"/><boolean copy="$bu" name="nu1"/><point copy="$Pu" name="nu2"/><list copy="$mlu" name="nu3"/><math copy="$mlu[1]" name="nu4"/><point copy="$plu[1]" name="nu5"/><text copy="$mu" name="nu6"/><math copy="$nu" name="nu7"/><text copy="$mlu[1]" name="nu8"/>
    <p fixed><math copy="$m" name="po0"/><boolean copy="$b" name="po1"/><point copy="$P" name="po2"/><list copy="$ml" name="po3"/><math copy="$ml[1]" name="po4"/><point copy="$pl[1]" name="po5"/><text copy="$m" name="po6"/><math copy="$n" name="po7"/><text copy="$ml[1]" name="po8"/><math copy="$mf" name="pf0"/><boolean copy="$bf" name="pf1"/><point copy="$Pf" name="pf2"/><list copy="$mlf" name="pf3"/><math copy="$mlf[1]" name="pf4"/><point copy="$plf[1]" name="pf5"/><text copy="$mf" name="pf6"/><math copy="$nf" name="pf7"/><text copy="$mlf[1]" name="pf8"/><math copy="$mu" name="pu0"/><boolean copy="$bu" name="pu1"/><point copy="$Pu" name="pu2"/><list copy="$mlu" name="pu3"/><math copy="$mlu[1]" name="pu4"/><point copy="$plu[1]" name="pu5"/><text copy="$mu" name="pu6"/><math copy="$nu" name="pu7"/><text copy="$mlu[1]" name="pu8"/></p>
    <p fixed="false"><math copy="$m" name="uo0"/><boolean copy="$b" name="uo1"/><point copy="$P" name="uo2"/><list copy="$ml" name="uo3"/><math copy="$ml[1]" name="uo4"/><point copy="$pl[1]" name="uo5"/><text copy="$m" name="uo6"/><math copy="$n" name="uo7"/><text copy="$ml[1]" name="uo8"/><math copy="$mf" name="uf0"/><boolean copy="$bf" name="uf1"/><point copy="$Pf" name="uf2"/><list copy="$mlf" name="uf3"/><math copy="$mlf[1]" name="uf4"/><point copy="$plf[1]" name="uf5"/><text copy="$mf" name="uf6"/><math copy="$nf" name="uf7"/><text copy="$mlf[1]" name="uf8"/><math copy="$mu" name="uu0"/><boolean copy="$bu" name="uu1"/><point copy="$Pu" name="uu2"/><list copy="$mlu" name="uu3"/><math copy="$mlu[1]" name="uu4"/><point copy="$plu[1]" name="uu5"/><text copy="$mu" name="uu6"/><math copy="$nu" name="uu7"/><text copy="$mlu[1]" name="uu8"/></p>
    <group fixed><math copy="$m" name="go0"/><boolean copy="$b" name="go1"/><point copy="$P" name="go2"/><list copy="$ml" name="go3"/><math copy="$ml[1]" name="go4"/><point copy="$pl[1]" name="go5"/><text copy="$m" name="go6"/><math copy="$n" name="go7"/><text copy="$ml[1]" name="go8"/><math copy="$mf" name="gf0"/><boolean copy="$bf" name="gf1"/><point copy="$Pf" name="gf2"/><list copy="$mlf" name="gf3"/><math copy="$mlf[1]" name="gf4"/><point copy="$plf[1]" name="gf5"/><text copy="$mf" name="gf6"/><math copy="$nf" name="gf7"/><text copy="$mlf[1]" name="gf8"/><math copy="$mu" name="gu0"/><boolean copy="$bu" name="gu1"/><point copy="$Pu" name="gu2"/><list copy="$mlu" name="gu3"/><math copy="$mlu[1]" name="gu4"/><point copy="$plu[1]" name="gu5"/><text copy="$mu" name="gu6"/><math copy="$nu" name="gu7"/><text copy="$mlu[1]" name="gu8"/></group>
    <graph fixed><math copy="$m" name="ho0"/><point copy="$P" name="ho2"/><math copy="$ml[1]" name="ho4"/><point copy="$pl[1]" name="ho5"/><text copy="$m" name="ho6"/><math copy="$n" name="ho7"/><text copy="$ml[1]" name="ho8"/><math copy="$mf" name="hf0"/><point copy="$Pf" name="hf2"/><math copy="$mlf[1]" name="hf4"/><point copy="$plf[1]" name="hf5"/><text copy="$mf" name="hf6"/><math copy="$nf" name="hf7"/><text copy="$mlf[1]" name="hf8"/><math copy="$mu" name="hu0"/><point copy="$Pu" name="hu2"/><math copy="$mlu[1]" name="hu4"/><point copy="$plu[1]" name="hu5"/><text copy="$mu" name="hu6"/><math copy="$nu" name="hu7"/><text copy="$mlu[1]" name="hu8"/></graph>
    <p name="vn">$no0.fixed $no1.fixed $no2.fixed $no3.fixed $no4.fixed $no5.fixed $no6.fixed $no7.fixed $no8.fixed|$nf0.fixed $nf1.fixed $nf2.fixed $nf3.fixed $nf4.fixed $nf5.fixed $nf6.fixed $nf7.fixed $nf8.fixed|$nu0.fixed $nu1.fixed $nu2.fixed $nu3.fixed $nu4.fixed $nu5.fixed $nu6.fixed $nu7.fixed $nu8.fixed</p>
    <p name="vpe">$po4.fixed $po5.fixed $po8.fixed</p>
    <p name="vp">$po0.fixed $po1.fixed $po2.fixed $po3.fixed $po6.fixed $po7.fixed|$pf0.fixed $pf1.fixed $pf2.fixed $pf3.fixed $pf4.fixed $pf5.fixed $pf6.fixed $pf7.fixed $pf8.fixed|$pu0.fixed $pu1.fixed $pu2.fixed $pu3.fixed $pu4.fixed $pu5.fixed $pu6.fixed $pu7.fixed $pu8.fixed</p>
    <p name="vu">$uo0.fixed $uo1.fixed $uo2.fixed $uo3.fixed $uo4.fixed $uo5.fixed $uo6.fixed $uo7.fixed $uo8.fixed|$uf0.fixed $uf1.fixed $uf2.fixed $uf3.fixed $uf4.fixed $uf5.fixed $uf6.fixed $uf7.fixed $uf8.fixed|$uu0.fixed $uu1.fixed $uu2.fixed $uu3.fixed $uu4.fixed $uu5.fixed $uu6.fixed $uu7.fixed $uu8.fixed</p>
    <p name="vge">$go4.fixed $go5.fixed $go8.fixed</p>
    <p name="vg">$go0.fixed $go1.fixed $go2.fixed $go3.fixed $go6.fixed $go7.fixed|$gf0.fixed $gf1.fixed $gf2.fixed $gf3.fixed $gf4.fixed $gf5.fixed $gf6.fixed $gf7.fixed $gf8.fixed|$gu0.fixed $gu1.fixed $gu2.fixed $gu3.fixed $gu4.fixed $gu5.fixed $gu6.fixed $gu7.fixed $gu8.fixed</p>
    <p name="vhe">$ho4.fixed $ho5.fixed $ho8.fixed</p>
    <p name="vh">$ho0.fixed $ho2.fixed $ho6.fixed $ho7.fixed|$hf0.fixed $hf2.fixed $hf4.fixed $hf5.fixed $hf6.fixed $hf7.fixed $hf8.fixed|$hu0.fixed $hu2.fixed $hu4.fixed $hu5.fixed $hu6.fixed $hu7.fixed $hu8.fixed</p>
expect:
    showsOf:
        - { name: vn, shows: "false false false false false false false false false|true true true true true true true true true|false false false false false false false false false" }
        - { name: vpe, shows: "true true true" }
        - { name: vp, shows: "true true true true true true|true true true true true true true true true|false false false false false false false false false" }
        - { name: vu, shows: "false false false false false false false false false|true true true true true true true true true|false false false false false false false false false" }
        - { name: vge, shows: "true true true" }
        - { name: vg, shows: "true true true true true true|true true true true true true true true true|false false false false false false false false false" }
        - { name: vhe, shows: "true true true" }
        - { name: vh, shows: "true true true true|true true true true true true true|false false false false false false false" }
```

```yaml case
name: "a copy of a point as a math or a vector has the fixed written on its source, false too, and with none that of the paragraph, group or graph it sits in"
doenetML: |
    <setup><point name="P">(1,2)</point><point name="Pf" fixed>(1,2)</point><point name="Pu" fixed="false">(1,2)</point></setup>
    <math copy="$P" name="no0"/><vector copy="$P" name="no1"/><math copy="$Pf" name="nf0"/><vector copy="$Pf" name="nf1"/><math copy="$Pu" name="nu0"/><vector copy="$Pu" name="nu1"/>
    <p fixed><math copy="$P" name="po0"/><vector copy="$P" name="po1"/><math copy="$Pf" name="pf0"/><vector copy="$Pf" name="pf1"/><math copy="$Pu" name="pu0"/><vector copy="$Pu" name="pu1"/></p>
    <p fixed="false"><math copy="$P" name="uo0"/><vector copy="$P" name="uo1"/><math copy="$Pf" name="uf0"/><vector copy="$Pf" name="uf1"/><math copy="$Pu" name="uu0"/><vector copy="$Pu" name="uu1"/></p>
    <group fixed><math copy="$P" name="go0"/><vector copy="$P" name="go1"/><math copy="$Pf" name="gf0"/><vector copy="$Pf" name="gf1"/><math copy="$Pu" name="gu0"/><vector copy="$Pu" name="gu1"/></group>
    <graph fixed><math copy="$P" name="ho0"/><vector copy="$P" name="ho1"/><math copy="$Pf" name="hf0"/><vector copy="$Pf" name="hf1"/><math copy="$Pu" name="hu0"/><vector copy="$Pu" name="hu1"/></graph>
    <p name="vn">$no0.fixed $no1.fixed|$nf0.fixed $nf1.fixed|$nu0.fixed $nu1.fixed</p>
    <p name="vp">$po0.fixed $po1.fixed|$pf0.fixed $pf1.fixed|$pu0.fixed $pu1.fixed</p>
    <p name="vu">$uo0.fixed $uo1.fixed|$uf0.fixed $uf1.fixed|$uu0.fixed $uu1.fixed</p>
    <p name="vg">$go0.fixed $go1.fixed|$gf0.fixed $gf1.fixed|$gu0.fixed $gu1.fixed</p>
    <p name="vh">$ho0.fixed $ho1.fixed|$hf0.fixed $hf1.fixed|$hu0.fixed $hu1.fixed</p>
expect:
    showsOf:
        - { name: vn, shows: "false false|true true|false false" }
        - { name: vp, shows: "true true|true true|false false" }
        - { name: vu, shows: "false false|true true|false false" }
        - { name: vg, shows: "true true|true true|false false" }
        - { name: vh, shows: "true true|true true|false false" }
```

```yaml case
name: "a copy of a property takes no fixed from its source, only that of the paragraph, group or graph it sits in"
doenetML: |
    <setup><math name="m">y</math><math name="mf" fixed>y</math><math name="mu" fixed="false">y</math><point name="P">(1,2)</point><point name="Pf" fixed>(1,2)</point><point name="Pu" fixed="false">(1,2)</point></setup>
    <math copy="$m.value" name="no0"/><math copy="$P.x" name="no1"/><text copy="$m.value" name="no2"/><math copy="$mf.value" name="nf0"/><math copy="$Pf.x" name="nf1"/><text copy="$mf.value" name="nf2"/><math copy="$mu.value" name="nu0"/><math copy="$Pu.x" name="nu1"/><text copy="$mu.value" name="nu2"/>
    <p fixed><math copy="$m.value" name="po0"/><math copy="$P.x" name="po1"/><text copy="$m.value" name="po2"/><math copy="$mf.value" name="pf0"/><math copy="$Pf.x" name="pf1"/><text copy="$mf.value" name="pf2"/><math copy="$mu.value" name="pu0"/><math copy="$Pu.x" name="pu1"/><text copy="$mu.value" name="pu2"/></p>
    <p fixed="false"><math copy="$m.value" name="uo0"/><math copy="$P.x" name="uo1"/><text copy="$m.value" name="uo2"/><math copy="$mf.value" name="uf0"/><math copy="$Pf.x" name="uf1"/><text copy="$mf.value" name="uf2"/><math copy="$mu.value" name="uu0"/><math copy="$Pu.x" name="uu1"/><text copy="$mu.value" name="uu2"/></p>
    <group fixed><math copy="$m.value" name="go0"/><math copy="$P.x" name="go1"/><text copy="$m.value" name="go2"/><math copy="$mf.value" name="gf0"/><math copy="$Pf.x" name="gf1"/><text copy="$mf.value" name="gf2"/><math copy="$mu.value" name="gu0"/><math copy="$Pu.x" name="gu1"/><text copy="$mu.value" name="gu2"/></group>
    <graph fixed><math copy="$m.value" name="ho0"/><math copy="$P.x" name="ho1"/><text copy="$m.value" name="ho2"/><math copy="$mf.value" name="hf0"/><math copy="$Pf.x" name="hf1"/><text copy="$mf.value" name="hf2"/><math copy="$mu.value" name="hu0"/><math copy="$Pu.x" name="hu1"/><text copy="$mu.value" name="hu2"/></graph>
    <p name="vn">$no0.fixed $no1.fixed $no2.fixed|$nu0.fixed $nu1.fixed $nu2.fixed</p>
    <p name="vn2">$nf0.fixed $nf1.fixed $nf2.fixed</p>
    <p name="vp">$po0.fixed $po1.fixed $po2.fixed|$pf0.fixed $pf1.fixed $pf2.fixed</p>
    <p name="vp2">$pu0.fixed $pu1.fixed $pu2.fixed</p>
    <p name="vu">$uo0.fixed $uo1.fixed $uo2.fixed|$uu0.fixed $uu1.fixed $uu2.fixed</p>
    <p name="vu2">$uf0.fixed $uf1.fixed $uf2.fixed</p>
    <p name="vg">$go0.fixed $go1.fixed $go2.fixed|$gf0.fixed $gf1.fixed $gf2.fixed</p>
    <p name="vg2">$gu0.fixed $gu1.fixed $gu2.fixed</p>
    <p name="vh">$ho0.fixed $ho1.fixed $ho2.fixed|$hf0.fixed $hf1.fixed $hf2.fixed</p>
    <p name="vh2">$hu0.fixed $hu1.fixed $hu2.fixed</p>
expect:
    showsOf:
        - { name: vn, shows: "false false false|false false false" }
        - { name: vn2, shows: "false false false" }
        - { name: vp, shows: "true true true|true true true" }
        - { name: vp2, shows: "true true true" }
        - { name: vu, shows: "false false false|false false false" }
        - { name: vu2, shows: "false false false" }
        - { name: vg, shows: "true true true|true true true" }
        - { name: vg2, shows: "true true true" }
        - { name: vh, shows: "true true true|true true true" }
        - { name: vh2, shows: "true true true" }
```

```yaml case
name: "a copy of a math, a boolean, a point, a list or a list entry, as its own type or another, has the fixLocation written on its source, false too, and with none that of the paragraph, group or graph it sits in"
doenetML: |
    <setup><math name="m">y</math><math name="mf" fixLocation>y</math><math name="mu" fixLocation="false">y</math><boolean name="b">true</boolean><boolean name="bf" fixLocation>true</boolean><boolean name="bu" fixLocation="false">true</boolean><point name="P">(1,2)</point><point name="Pf" fixLocation>(1,2)</point><point name="Pu" fixLocation="false">(1,2)</point><list type="math" name="ml">a b</list><list type="math" name="mlf" fixLocation>a b</list><list type="math" name="mlu" fixLocation="false">a b</list><list type="point" name="pl">(1,2) (3,4)</list><list type="point" name="plf" fixLocation>(1,2) (3,4)</list><list type="point" name="plu" fixLocation="false">(1,2) (3,4)</list><number name="n">2</number><number name="nf" fixLocation>2</number><number name="nu" fixLocation="false">2</number></setup>
    <math copy="$m" name="no0"/><boolean copy="$b" name="no1"/><point copy="$P" name="no2"/><list copy="$ml" name="no3"/><math copy="$ml[1]" name="no4"/><point copy="$pl[1]" name="no5"/><text copy="$m" name="no6"/><math copy="$n" name="no7"/><text copy="$ml[1]" name="no8"/><math copy="$mf" name="nf0"/><boolean copy="$bf" name="nf1"/><point copy="$Pf" name="nf2"/><list copy="$mlf" name="nf3"/><math copy="$mlf[1]" name="nf4"/><point copy="$plf[1]" name="nf5"/><text copy="$mf" name="nf6"/><math copy="$nf" name="nf7"/><text copy="$mlf[1]" name="nf8"/><math copy="$mu" name="nu0"/><boolean copy="$bu" name="nu1"/><point copy="$Pu" name="nu2"/><list copy="$mlu" name="nu3"/><math copy="$mlu[1]" name="nu4"/><point copy="$plu[1]" name="nu5"/><text copy="$mu" name="nu6"/><math copy="$nu" name="nu7"/><text copy="$mlu[1]" name="nu8"/>
    <p fixLocation><math copy="$m" name="po0"/><boolean copy="$b" name="po1"/><point copy="$P" name="po2"/><list copy="$ml" name="po3"/><math copy="$ml[1]" name="po4"/><point copy="$pl[1]" name="po5"/><text copy="$m" name="po6"/><math copy="$n" name="po7"/><text copy="$ml[1]" name="po8"/><math copy="$mf" name="pf0"/><boolean copy="$bf" name="pf1"/><point copy="$Pf" name="pf2"/><list copy="$mlf" name="pf3"/><math copy="$mlf[1]" name="pf4"/><point copy="$plf[1]" name="pf5"/><text copy="$mf" name="pf6"/><math copy="$nf" name="pf7"/><text copy="$mlf[1]" name="pf8"/><math copy="$mu" name="pu0"/><boolean copy="$bu" name="pu1"/><point copy="$Pu" name="pu2"/><list copy="$mlu" name="pu3"/><math copy="$mlu[1]" name="pu4"/><point copy="$plu[1]" name="pu5"/><text copy="$mu" name="pu6"/><math copy="$nu" name="pu7"/><text copy="$mlu[1]" name="pu8"/></p>
    <p fixLocation="false"><math copy="$m" name="uo0"/><boolean copy="$b" name="uo1"/><point copy="$P" name="uo2"/><list copy="$ml" name="uo3"/><math copy="$ml[1]" name="uo4"/><point copy="$pl[1]" name="uo5"/><text copy="$m" name="uo6"/><math copy="$n" name="uo7"/><text copy="$ml[1]" name="uo8"/><math copy="$mf" name="uf0"/><boolean copy="$bf" name="uf1"/><point copy="$Pf" name="uf2"/><list copy="$mlf" name="uf3"/><math copy="$mlf[1]" name="uf4"/><point copy="$plf[1]" name="uf5"/><text copy="$mf" name="uf6"/><math copy="$nf" name="uf7"/><text copy="$mlf[1]" name="uf8"/><math copy="$mu" name="uu0"/><boolean copy="$bu" name="uu1"/><point copy="$Pu" name="uu2"/><list copy="$mlu" name="uu3"/><math copy="$mlu[1]" name="uu4"/><point copy="$plu[1]" name="uu5"/><text copy="$mu" name="uu6"/><math copy="$nu" name="uu7"/><text copy="$mlu[1]" name="uu8"/></p>
    <group fixLocation><math copy="$m" name="go0"/><boolean copy="$b" name="go1"/><point copy="$P" name="go2"/><list copy="$ml" name="go3"/><math copy="$ml[1]" name="go4"/><point copy="$pl[1]" name="go5"/><text copy="$m" name="go6"/><math copy="$n" name="go7"/><text copy="$ml[1]" name="go8"/><math copy="$mf" name="gf0"/><boolean copy="$bf" name="gf1"/><point copy="$Pf" name="gf2"/><list copy="$mlf" name="gf3"/><math copy="$mlf[1]" name="gf4"/><point copy="$plf[1]" name="gf5"/><text copy="$mf" name="gf6"/><math copy="$nf" name="gf7"/><text copy="$mlf[1]" name="gf8"/><math copy="$mu" name="gu0"/><boolean copy="$bu" name="gu1"/><point copy="$Pu" name="gu2"/><list copy="$mlu" name="gu3"/><math copy="$mlu[1]" name="gu4"/><point copy="$plu[1]" name="gu5"/><text copy="$mu" name="gu6"/><math copy="$nu" name="gu7"/><text copy="$mlu[1]" name="gu8"/></group>
    <graph fixLocation><math copy="$m" name="ho0"/><point copy="$P" name="ho2"/><math copy="$ml[1]" name="ho4"/><point copy="$pl[1]" name="ho5"/><text copy="$m" name="ho6"/><math copy="$n" name="ho7"/><text copy="$ml[1]" name="ho8"/><math copy="$mf" name="hf0"/><point copy="$Pf" name="hf2"/><math copy="$mlf[1]" name="hf4"/><point copy="$plf[1]" name="hf5"/><text copy="$mf" name="hf6"/><math copy="$nf" name="hf7"/><text copy="$mlf[1]" name="hf8"/><math copy="$mu" name="hu0"/><point copy="$Pu" name="hu2"/><math copy="$mlu[1]" name="hu4"/><point copy="$plu[1]" name="hu5"/><text copy="$mu" name="hu6"/><math copy="$nu" name="hu7"/><text copy="$mlu[1]" name="hu8"/></graph>
    <p name="vn">$no0.fixLocation $no1.fixLocation $no2.fixLocation $no3.fixLocation $no4.fixLocation $no5.fixLocation $no6.fixLocation $no7.fixLocation $no8.fixLocation|$nf0.fixLocation $nf1.fixLocation $nf2.fixLocation $nf3.fixLocation $nf4.fixLocation $nf5.fixLocation $nf6.fixLocation $nf7.fixLocation $nf8.fixLocation|$nu0.fixLocation $nu1.fixLocation $nu2.fixLocation $nu3.fixLocation $nu4.fixLocation $nu5.fixLocation $nu6.fixLocation $nu7.fixLocation $nu8.fixLocation</p>
    <p name="vpe">$po4.fixLocation $po5.fixLocation $po8.fixLocation</p>
    <p name="vp">$po0.fixLocation $po1.fixLocation $po2.fixLocation $po3.fixLocation $po6.fixLocation $po7.fixLocation|$pf0.fixLocation $pf1.fixLocation $pf2.fixLocation $pf3.fixLocation $pf4.fixLocation $pf5.fixLocation $pf6.fixLocation $pf7.fixLocation $pf8.fixLocation|$pu0.fixLocation $pu1.fixLocation $pu2.fixLocation $pu3.fixLocation $pu4.fixLocation $pu5.fixLocation $pu6.fixLocation $pu7.fixLocation $pu8.fixLocation</p>
    <p name="vu">$uo0.fixLocation $uo1.fixLocation $uo2.fixLocation $uo3.fixLocation $uo4.fixLocation $uo5.fixLocation $uo6.fixLocation $uo7.fixLocation $uo8.fixLocation|$uf0.fixLocation $uf1.fixLocation $uf2.fixLocation $uf3.fixLocation $uf4.fixLocation $uf5.fixLocation $uf6.fixLocation $uf7.fixLocation $uf8.fixLocation|$uu0.fixLocation $uu1.fixLocation $uu2.fixLocation $uu3.fixLocation $uu4.fixLocation $uu5.fixLocation $uu6.fixLocation $uu7.fixLocation $uu8.fixLocation</p>
    <p name="vge">$go4.fixLocation $go5.fixLocation $go8.fixLocation</p>
    <p name="vg">$go0.fixLocation $go1.fixLocation $go2.fixLocation $go3.fixLocation $go6.fixLocation $go7.fixLocation|$gf0.fixLocation $gf1.fixLocation $gf2.fixLocation $gf3.fixLocation $gf4.fixLocation $gf5.fixLocation $gf6.fixLocation $gf7.fixLocation $gf8.fixLocation|$gu0.fixLocation $gu1.fixLocation $gu2.fixLocation $gu3.fixLocation $gu4.fixLocation $gu5.fixLocation $gu6.fixLocation $gu7.fixLocation $gu8.fixLocation</p>
    <p name="vhe">$ho4.fixLocation $ho5.fixLocation $ho8.fixLocation</p>
    <p name="vh">$ho0.fixLocation $ho2.fixLocation $ho6.fixLocation $ho7.fixLocation|$hf0.fixLocation $hf2.fixLocation $hf4.fixLocation $hf5.fixLocation $hf6.fixLocation $hf7.fixLocation $hf8.fixLocation|$hu0.fixLocation $hu2.fixLocation $hu4.fixLocation $hu5.fixLocation $hu6.fixLocation $hu7.fixLocation $hu8.fixLocation</p>
expect:
    showsOf:
        - { name: vn, shows: "false false false false false false false false false|true true true true true true true true true|false false false false false false false false false" }
        - { name: vpe, shows: "true true true" }
        - { name: vp, shows: "true true true true true true|true true true true true true true true true|false false false false false false false false false" }
        - { name: vu, shows: "false false false false false false false false false|true true true true true true true true true|false false false false false false false false false" }
        - { name: vge, shows: "true true true" }
        - { name: vg, shows: "true true true true true true|true true true true true true true true true|false false false false false false false false false" }
        - { name: vhe, shows: "true true true" }
        - { name: vh, shows: "true true true true|true true true true true true true|false false false false false false false" }
```

```yaml case
name: "a copy of a point as a math or a vector has the fixLocation written on its source, false too, and with none that of the paragraph, group or graph it sits in"
doenetML: |
    <setup><point name="P">(1,2)</point><point name="Pf" fixLocation>(1,2)</point><point name="Pu" fixLocation="false">(1,2)</point></setup>
    <math copy="$P" name="no0"/><vector copy="$P" name="no1"/><math copy="$Pf" name="nf0"/><vector copy="$Pf" name="nf1"/><math copy="$Pu" name="nu0"/><vector copy="$Pu" name="nu1"/>
    <p fixLocation><math copy="$P" name="po0"/><vector copy="$P" name="po1"/><math copy="$Pf" name="pf0"/><vector copy="$Pf" name="pf1"/><math copy="$Pu" name="pu0"/><vector copy="$Pu" name="pu1"/></p>
    <p fixLocation="false"><math copy="$P" name="uo0"/><vector copy="$P" name="uo1"/><math copy="$Pf" name="uf0"/><vector copy="$Pf" name="uf1"/><math copy="$Pu" name="uu0"/><vector copy="$Pu" name="uu1"/></p>
    <group fixLocation><math copy="$P" name="go0"/><vector copy="$P" name="go1"/><math copy="$Pf" name="gf0"/><vector copy="$Pf" name="gf1"/><math copy="$Pu" name="gu0"/><vector copy="$Pu" name="gu1"/></group>
    <graph fixLocation><math copy="$P" name="ho0"/><vector copy="$P" name="ho1"/><math copy="$Pf" name="hf0"/><vector copy="$Pf" name="hf1"/><math copy="$Pu" name="hu0"/><vector copy="$Pu" name="hu1"/></graph>
    <p name="vn">$no0.fixLocation $no1.fixLocation|$nf0.fixLocation $nf1.fixLocation|$nu0.fixLocation $nu1.fixLocation</p>
    <p name="vp">$po0.fixLocation $po1.fixLocation|$pf0.fixLocation $pf1.fixLocation|$pu0.fixLocation $pu1.fixLocation</p>
    <p name="vu">$uo0.fixLocation $uo1.fixLocation|$uf0.fixLocation $uf1.fixLocation|$uu0.fixLocation $uu1.fixLocation</p>
    <p name="vg">$go0.fixLocation $go1.fixLocation|$gf0.fixLocation $gf1.fixLocation|$gu0.fixLocation $gu1.fixLocation</p>
    <p name="vh">$ho0.fixLocation $ho1.fixLocation|$hf0.fixLocation $hf1.fixLocation|$hu0.fixLocation $hu1.fixLocation</p>
expect:
    showsOf:
        - { name: vn, shows: "false false|true true|false false" }
        - { name: vp, shows: "true true|true true|false false" }
        - { name: vu, shows: "false false|true true|false false" }
        - { name: vg, shows: "true true|true true|false false" }
        - { name: vh, shows: "true true|true true|false false" }
```

```yaml case
name: "a copy of a property takes no fixLocation from its source, only that of the paragraph, group or graph it sits in"
doenetML: |
    <setup><math name="m">y</math><math name="mf" fixLocation>y</math><math name="mu" fixLocation="false">y</math><point name="P">(1,2)</point><point name="Pf" fixLocation>(1,2)</point><point name="Pu" fixLocation="false">(1,2)</point></setup>
    <math copy="$m.value" name="no0"/><math copy="$P.x" name="no1"/><text copy="$m.value" name="no2"/><math copy="$mf.value" name="nf0"/><math copy="$Pf.x" name="nf1"/><text copy="$mf.value" name="nf2"/><math copy="$mu.value" name="nu0"/><math copy="$Pu.x" name="nu1"/><text copy="$mu.value" name="nu2"/>
    <p fixLocation><math copy="$m.value" name="po0"/><math copy="$P.x" name="po1"/><text copy="$m.value" name="po2"/><math copy="$mf.value" name="pf0"/><math copy="$Pf.x" name="pf1"/><text copy="$mf.value" name="pf2"/><math copy="$mu.value" name="pu0"/><math copy="$Pu.x" name="pu1"/><text copy="$mu.value" name="pu2"/></p>
    <p fixLocation="false"><math copy="$m.value" name="uo0"/><math copy="$P.x" name="uo1"/><text copy="$m.value" name="uo2"/><math copy="$mf.value" name="uf0"/><math copy="$Pf.x" name="uf1"/><text copy="$mf.value" name="uf2"/><math copy="$mu.value" name="uu0"/><math copy="$Pu.x" name="uu1"/><text copy="$mu.value" name="uu2"/></p>
    <group fixLocation><math copy="$m.value" name="go0"/><math copy="$P.x" name="go1"/><text copy="$m.value" name="go2"/><math copy="$mf.value" name="gf0"/><math copy="$Pf.x" name="gf1"/><text copy="$mf.value" name="gf2"/><math copy="$mu.value" name="gu0"/><math copy="$Pu.x" name="gu1"/><text copy="$mu.value" name="gu2"/></group>
    <graph fixLocation><math copy="$m.value" name="ho0"/><math copy="$P.x" name="ho1"/><text copy="$m.value" name="ho2"/><math copy="$mf.value" name="hf0"/><math copy="$Pf.x" name="hf1"/><text copy="$mf.value" name="hf2"/><math copy="$mu.value" name="hu0"/><math copy="$Pu.x" name="hu1"/><text copy="$mu.value" name="hu2"/></graph>
    <p name="vn">$no0.fixLocation $no1.fixLocation $no2.fixLocation|$nu0.fixLocation $nu1.fixLocation $nu2.fixLocation</p>
    <p name="vn2">$nf0.fixLocation $nf1.fixLocation $nf2.fixLocation</p>
    <p name="vp">$po0.fixLocation $po1.fixLocation $po2.fixLocation|$pf0.fixLocation $pf1.fixLocation $pf2.fixLocation</p>
    <p name="vp2">$pu0.fixLocation $pu1.fixLocation $pu2.fixLocation</p>
    <p name="vu">$uo0.fixLocation $uo1.fixLocation $uo2.fixLocation|$uu0.fixLocation $uu1.fixLocation $uu2.fixLocation</p>
    <p name="vu2">$uf0.fixLocation $uf1.fixLocation $uf2.fixLocation</p>
    <p name="vg">$go0.fixLocation $go1.fixLocation $go2.fixLocation|$gf0.fixLocation $gf1.fixLocation $gf2.fixLocation</p>
    <p name="vg2">$gu0.fixLocation $gu1.fixLocation $gu2.fixLocation</p>
    <p name="vh">$ho0.fixLocation $ho1.fixLocation $ho2.fixLocation|$hf0.fixLocation $hf1.fixLocation $hf2.fixLocation</p>
    <p name="vh2">$hu0.fixLocation $hu1.fixLocation $hu2.fixLocation</p>
expect:
    showsOf:
        - { name: vn, shows: "false false false|false false false" }
        - { name: vn2, shows: "false false false" }
        - { name: vp, shows: "true true true|true true true" }
        - { name: vp2, shows: "true true true" }
        - { name: vu, shows: "false false false|false false false" }
        - { name: vu2, shows: "false false false" }
        - { name: vg, shows: "true true true|true true true" }
        - { name: vg2, shows: "true true true" }
        - { name: vh, shows: "true true true|true true true" }
        - { name: vh2, shows: "true true true" }
```

```yaml case
name: a copy of a text or a math made by extend from a point fixed only by its graph has its value and isn't fixed, and one written fixed on the way is
principle: COPIES-2.1
doenetML: |
    <graph fixed><point name="P">(1,2)</point></graph>
    <p><math extend="$P" name="m"/> <text extend="$m" name="u"/> <text extend="$m" fixed name="f"/></p>
    <p name="v"><text copy="$u" name="w"/> <math copy="$m" name="x"/> <text copy="$f" name="g"/></p>
    <p name="p">$w.fixed $x.fixed $g.fixed</p>
expect: { showsOf: [{ name: v, shows: "( 1, 2 ) ( 1, 2 ) ( 1, 2 )" }, { name: p, shows: "false false true" }] }
expectedFailures:
    js:
        ref: "#5003"
        reason: "the copies are fixed, though only the source's graph is"
        fails:
            - 'after the load: p shows'
```

```yaml case
name: a copy follows the reference in its source's fixed, over its paragraph's, not a change to the source, nor what fixes the source from outside
principle: [COPIES-1.4, COPIES-2.1, ATTRIBUTES-2.4]
doenetML: |
    <booleanInput name="bi"/> <booleanInput name="bi2" prefill="true"/> <booleanInput name="bf" bindValueTo="$m5.fixed"/>
    <setup><math name="m" fixed="$bi" fixLocation="$bi">x</math><math name="m2" fixed="$bi2">x</math><math name="m4" fixed="false">x</math><math name="m5" fixed>x</math><math extend="$m5" name="r5"/></setup>
    <p fixed><math name="m3">x</math> <math copy="$m" name="d"/> <math copy="$m4" name="d4"/></p> <p fixed="false"><math copy="$m2" name="d2"/></p>
    <p><math copy="$m" name="c"/> <math copy="$m2" name="c2"/> <math copy="$m3" name="c3"/> <math copy="$r5" name="c5"/></p>
    <p name="p">$m.fixed $c.fixed $d.fixed|$m.fixLocation $c.fixLocation|$m2.fixed $c2.fixed $d2.fixed</p>
    <p name="q">$c3.fixed $d4.fixed|$m5.fixed $c5.fixed</p>
    <p name="r">$r5.fixed</p>
expect: { showsOf: [{ name: p, shows: "false false false|false false|true true true" }, { name: q, shows: "false false|true true" }, { name: r, shows: "true" }] }
steps:
    - { do: setBoolean, name: bi, value: true, expect: { showsOf: [{ name: p, shows: "true true true|true true|true true true" }] } }
    - { do: setBoolean, name: bi2, value: false, expect: { showsOf: [{ name: p, shows: "true true true|true true|false false false" }] } }
    - { do: setBoolean, name: bf, value: false, expect: { showsOf: [{ name: p, shows: "true true true|true true|false false false" }, { name: q, shows: "false false|false true" }, { name: r, shows: "false" }] } }
```

```yaml case
name: a copy of a property or a list's entry isn't fixed by the paragraph its source sits in, and one of an entry follows the fixed written on the list
principle: COPIES-1.5
doenetML: |
    <p fixed><math name="m">x</math> <point name="P">(1,2)</point> <list type="math" name="ml">a b</list> <sequence name="s" length="2"/></p>
    <booleanInput name="bi"/> <list type="math" name="l" fixed="$bi">a b</list>
    <p><math copy="$m.value" name="a"/> <math copy="$P.x" name="b"/> <math copy="$ml[1]" name="c"/> <number copy="$s[1]" name="d"/> <math copy="$l[1]" name="e"/></p>
    <p name="p">$a.fixed $b.fixed|$e.fixed</p>
    <p name="q">$c.fixed $d.fixed</p>
expect: { showsOf: [{ name: p, shows: "false false|false" }, { name: q, shows: "false false" }] }
steps:
    - { do: setBoolean, name: bi, value: true, expect: { showsOf: [{ name: p, shows: "false false|true" }, { name: q, shows: "false false" }] } }
```

```yaml case
name: a copy made after the reader changes its source's fixed or fixLocation doesn't take the change, through a reload
principle: COPIES-1.2
doenetML: |
    <booleanInput name="bf" bindValueTo="$m.fixed"/> <booleanInput name="bl" bindValueTo="$P.fixLocation"/> <booleanInput name="show"/>
    <math name="m">x</math> <graph><point name="P">(1,2)</point></graph>
    <section name="w"><conditionalContent condition="$show"><graph><point copy="$P" name="Q"/></graph><p><math copy="$m" name="c"/> $c.fixed $Q.fixLocation</p></conditionalContent></section>
    <section name="w2"><conditionalContent condition="$show"><p><math copyWithState="$m" name="cs"/> $cs.fixed</p></conditionalContent></section>
    <p name="p">$m.fixed $P.fixLocation</p>
expect: { showsOf: [{ name: p, shows: "false false" }] }
steps:
    - { do: setBoolean, name: bf, value: true, expect: { showsOf: [{ name: p, shows: "true false" }] } }
    - { do: setBoolean, name: bl, value: true, expect: { showsOf: [{ name: p, shows: "true true" }] } }
    - { do: setBoolean, name: show, value: true, expect: { showsOf: [{ name: p, shows: "true true" }, { name: w, shows: "[graph: point] x false false" }, { name: w2, shows: "x true" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "true true" }, { name: w, shows: "[graph: point] x false false" }, { name: w2, shows: "x true" }] } }
expectedFailures:
    js:
        ref: "#3243"
        reason: "the copyWithState doesn't have the reader's change to fixed"
        fails:
            - 'after step 3 (setBoolean): w2 shows'
            - 'after step 4 (reload): w2 shows'
```

---

## Formatting and labels

### INHERITANCE-1.8: display settings travel with the value, and pass down from containers

**Rule.** A value shown directly keeps its source's `displayDigits` and the other display settings:
`$n`, `<number>$n</number>`, an extend, and a property such as `$P.x`. An operand inside an
expression takes the settings of the component it is in. A container's display settings pass down
to every math and number inside it, at every level (INHERITANCE-1.5), but replace only the usual
default: what the value brings with it, its source's written setting or a tag's own digits (what a
`<round>` rounds to, a math input's 10 digits), comes first, so `<document displayDigits="4">` leaves
`<round numDigits="6">` and a math input's digits alone. Outside a list, a value's display settings
come from the first of these that applies: what is written on the component, an extend included;
what the value brings; what is written on a container around it; the usual default. In a list, what
the list writes comes after what is written on the item and before what the value brings
(LISTS-1.5 item 5). A `<math>`'s
`splitSymbols`, `functionSymbols` and `parseScientificNotation`, which say how it reads its text,
pass down the same way to a `<math>` written inside it; its `format` doesn't. Its `splitSymbols` and
`functionSymbols` also apply to a text read in it, and to a text read in a `<math>` they pass down
to (VALUES-2.7). A setting written on a component wins, and a reference keeps the setting its
source writes ahead of the container the reference sits in.

**Examples.**
| Written | Result |
|---|---|
| `<number name="n" displayDigits="2">3.14159</number><p>$n</p><number extend="$n"/><p>$n.value</p>` | shows `3.1 3.1 3.1 3.1` |
| `<number name="n" displayDigits="2">3.14159</number><number displayDigits="4">$n+1</number>` | shows `3.1 4.142` |
| `<section displayDigits="3"><number name="n">3.14159</number><number name="m" displayDigits="2">2.71828</number><p>$m</p></section>` | shows `3.14 2.7 2.7` |
| `<mathInput name="mi" prefill="3.14159265"/><section displayDigits="2"><p><round numDecimals="4">3.14159265</round> $mi <number>3.14159265</number></p></section>` | shows `[3.14159265] 3.1416 3.14159265 3.1` |
| `<math name="m" displayDigits="2">8.5203</math><p><math extend="$m"/> <math extend="$m.value"/> <math extend="$m.value" displayDigits="5"/> $m <math>$m</math></p>` | shows `8.5 8.5 8.5 8.5203 8.5 8.5` |
| `<number name="d" padZeros>8</number><p><number extend="$d.value"/> <number copy="$d.value"/> <number copy="$d.value" padZeros="false"/></p>` | shows `8.00 8.00 8.00 8`: the extend and the copy of the value keep `padZeros`, and one written there wins |
| `<math splitSymbols="false"><math>xyz</math></math><math splitSymbols="false"><math splitSymbols>xyz</math></math><math format="latex">2+<math>sqrt(4)</math></math>` | shows `xyz x y z 2 + √4`: the first `xyz` is one symbol |

**Exceptions.** What a property keeps: PROPERTIES-1.1. A component whose whole content is one value
takes that value's settings: VALUES-2.1.

**Related.** VALUES-2.1, VALUES-2.7, PROPERTIES-1.1, INHERITANCE-1.5, INHERITANCE-2.4.

**Status.** Known violations: #3214 (a container doesn't pass display settings down: on a
`<section>` they are attributes the tag doesn't have); #4049 (a math's `splitSymbols` and
`functionSymbols` don't apply to a text it reads); #4657 and #4658 (in a list, the usual default
digits win over what a value brings: a tag's own digits on both cores, and its source's written
setting on the cells core, LISTS-1.5); #4283 (the JavaScript core: an extend of a list overrides an
entry's own display settings, LISTS-1.5).

**Cases.**

```yaml case
name: display settings travel with the value
doenetML: <number name="n" displayDigits="2">3.14159</number><p>$n</p><number extend="$n"/><p>$n.value</p>
expect: { shows: 3.1 3.1 3.1 3.1 }
```

```yaml case
name: an operand takes the settings of the component it is in
doenetML: <number name="n" displayDigits="2">3.14159</number><number displayDigits="4">$n+1</number>
expect: { shows: 3.1 4.142 }
```

```yaml case
principle: INHERITANCE-1.5
name: a section's display settings pass to its numbers; an item's own and a reference's source's win
doenetML: <section displayDigits="3"><number name="n">3.14159</number><number name="m" displayDigits="2">2.71828</number><p>$m</p></section>
expect: { shows: 3.14 2.7 2.7 }
expectedFailures:
    js:
        ref: "#3214"
        reason: "displayDigits on a <section> is an invalid attribute"
        fails:
            - 'after the load: unexpected error doenet-e0004 at "displayDigits=\"3\""'
    cells:
        ref: "#3214"
        reason: "displayDigits on a <section> is refused, with an error: it doesn't pass down yet"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "displayDigits=\"3\""'
```

```yaml case
principle: INHERITANCE-1.5
name: a section's displayDigits doesn't change a round's or a math input's own digits, and passes to a number with none
doenetML: <mathInput name="mi" prefill="3.14159265"/><section displayDigits="2"><p name="a"><round numDecimals="4">3.14159265</round> $mi <number>3.14159265</number></p></section>
expect: { showsOf: [{ name: a, shows: "3.1416 3.14159265 3.1" }] }
expectedFailures:
    js:
        ref: "#3214"
        reason: "displayDigits on a <section> is an invalid attribute: the number shows 3.14"
        fails:
            - "after the load: a shows"
            - 'after the load: unexpected error doenet-e0004 at "displayDigits=\"2\""'
    cells:
        ref: "#3214"
        reason: "displayDigits on a <section> is refused, with an error, and doesn't reach the number: 3.14"
        fails:
            - "after the load: a shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "displayDigits=\"2\""'
```

```yaml case
name: a vector's display settings travel to its extends, its displacement and its ends
doenetML: |
    <p name="p1"><vector tail="(2.58106823,510.523950183)" head="(5.2164162,623.5234601)" name="v1"/></p>
    <p name="p1d"><vector extend="$v1.displacement"/></p>
    <p name="p1t"><point extend="$v1.tail"/></p>
    <p name="p1h"><point extend="$v1.head"/></p>
    <p name="p2"><vector extend="$v1" name="v2" displayDigits="6"/></p>
    <p name="p2d"><vector extend="$v2.displacement"/></p>
    <p name="p2t"><point extend="$v2.tail"/></p>
    <p name="p2h"><point extend="$v2.head"/></p>
    <p name="p3"><vector extend="$v1" name="v3" displayDecimals="0"/></p>
    <p name="p3d"><vector extend="$v3.displacement"/></p>
    <p name="p3t"><point extend="$v3.tail"/></p>
    <p name="p3h"><point extend="$v3.head"/></p>
expect:
    showsOf:
        - { name: p1, shows: "(2.64, 113)" }
        - { name: p1d, shows: "(2.64, 113)" }
        - { name: p1t, shows: "(2.58, 510.52)" }
        - { name: p1h, shows: "(5.22, 623.52)" }
        - { name: p2, shows: "(2.63535, 113)" }
        - { name: p2d, shows: "(2.63535, 113)" }
        - { name: p2t, shows: "(2.58107, 510.524)" }
        - { name: p2h, shows: "(5.21642, 623.523)" }
        - { name: p3, shows: "(3, 113)" }
        - { name: p3d, shows: "(3, 113)" }
        - { name: p3t, shows: "(3, 511)" }
        - { name: p3h, shows: "(5, 624)" }
```

```yaml case
name: a math's display settings follow an extend, its value and a reference
doenetML: |
    <math name="m" displayDigits="2">8.5203</math>
    <p><math extend="$m"/>|<math extend="$m.value"/>|<math extend="$m.value" displayDigits="5"/>|$m|<math>$m</math></p>
expect: { shows: "8.5 8.5|8.5|8.5203|8.5|8.5" }
```

```yaml case
name: a math's reading settings pass down to a math inside it, unless it writes its own; format doesn't
doenetML: |
    <p><math splitSymbols="false"><math>xyz</math></math>|<math splitSymbols="false"><math splitSymbols>xyz</math></math>|<math functionSymbols="h"><math>h(x)</math></math>|<math functionSymbols="h"><math functionSymbols="f">h(x)</math></math>|<math simplify parseScientificNotation><math>2E3</math>+3</math>|<math simplify parseScientificNotation><math parseScientificNotation="false">2E3</math>+3</math>|<math format="latex">2+<math>sqrt(4)</math></math></p>
expect: { shows: '\operatorname{xyz}|x y z|h(x)|h x|2003|2 \operatorname{E3} + 3|2 + \sqrt{4}' }
```

```yaml case
name: a number's display settings follow an extend or a copy of its value, and one written there wins
doenetML: |
    <p><number name="a" displayDigits="2">8.5203845251</number>|<number extend="$a.value"/>|<number extend="$a.value" displayDigits="5"/>|<number copy="$a.value"/>|<number name="b" displayDecimals="0">8.5203845251</number>|<number extend="$b.value"/>|<number copy="$b.value" displayDecimals="6"/>|<number name="c" displaySmallAsZero="false">0.000000000000000015382487</number>|<number extend="$c.value"/>|<number copy="$c.value" displaySmallAsZero/>|<number name="d" padZeros>8</number>|<number extend="$d.value"/>|<number copy="$d.value" padZeros="false"/></p>
expect: { shows: "8.5|8.5|8.5204|8.5|9|9|8.520385|1.54 * 10^(-17)|1.54 * 10^(-17)|0|8.00|8.00|8" }
```

```yaml case
name: a number holding a sampler's or a selectRandomNumbers' value keeps its display settings
doenetML: |
    <setup>
        <selectRandomNumbers name="a" type="discreteUniform" from="12.3456" to="12.3456" displayDigits="3"/>
        <selectRandomNumbers name="b" type="discreteUniform" from="12" to="12" displayDigits="3" padZeros/>
        <sampleRandomNumbers name="c" type="discreteUniform" from="12.3456" to="12.3456" displayDecimals="3"/>
        <selectRandomNumbers name="d" type="discreteUniform" from="12.34567891234" to="12.34567891234" displayDigits="10"/>
        <selectRandomNumbers name="e" type="discreteUniform" from="12.3456" to="12.3456" displayDecimals="3"/>
        <sampleRandomNumbers name="f" type="discreteUniform" from="12.3456" to="12.3456" displayDigits="3"/>
        <sampleRandomNumbers name="g" type="discreteUniform" from="12" to="12" displayDigits="3" padZeros/>
        <sampleRandomNumbers name="h" type="discreteUniform" from="12.34567891234" to="12.34567891234" displayDigits="10"/>
    </setup>
    <p><number>$a</number> <number>$b</number> <number>$c</number> <number>$d</number> <number>$e</number> <number>$f</number> <number>$g</number> <number>$h</number></p>
expect: { shows: "12.3 12.0 12.346 12.34567891 12.346 12.3 12.0 12.34567891" }
```

```yaml case
name: a math's displayDecimals and displaySmallAsZero follow an extend or a copy of its value, and one written there wins
principle: COPIES-1.5
doenetML: |
    <setup><math name="a" displayDigits="2">8.5203845251</math><math name="b" displayDecimals="4">8.5203845251</math><math name="z" displaySmallAsZero="false">0.000000000000000015382487</math></setup>
    <p><math extend="$b.value"/>|<math extend="$z.value"/></p>
    <p><math copy="$a.value"/>|<math copy="$a.value" displayDigits="5"/>|<math copy="$b.value"/>|<math copy="$z.value"/>|<math copy="$z.value" displaySmallAsZero="true"/></p>
expect: { shows: "8.5204|1.54 10^{-17} 8.5|8.5204|8.5204|1.54 10^{-17}|0" }
```

```yaml case
name: a setting written on an extend or a copy of a math's value wins over the source's
principle: REFERENCES-1.5
doenetML: |
    <setup><math name="b" displayDecimals="4">8.5203845251</math><math name="z" displaySmallAsZero="false">0.000000000000000015382487</math></setup>
    <p><math extend="$b.value" displayDecimals="6"/>|<math extend="$z.value" displaySmallAsZero="true"/></p><p><math copy="$b.value" displayDecimals="6"/></p>
expect: { shows: "8.520385|0 8.520385" }
```

```yaml case
principle: LISTS-2.3
name: a property of a list entry is shown with the entry's display settings, which follow an input
doenetML: |
    <mathInput name="dd" prefill="6"/>
    <setup><list name="ml" type="math"><math displayDigits="$dd">2.7182818</math> 3.14159</list>
    <list name="nl" type="number"><number displayDigits="$dd">2.7182818</number> 3.14159</list></setup>
    <p>$ml[1].number $ml[2].number $ml[1].displayDigits</p>
    <p>$nl[1].math $nl[2].math</p>
    <p><repeat for="$ml" valueName="ev">$ev.number</repeat></p>
    <p>$ml.number</p>
expect:
    shows: "[6] 2.71828 3.14 6 2.71828 3.14 2.71828, 3.14 ⟦⟧"
    diagnostics:
        - { level: error, marks: $ml.number, code: doenet-w0200 }
        - { level: info, marks: 'displayDigits="$dd"' }
        - { level: info, marks: 'displayDigits="$dd"' }
steps:
    - do: typeMath
      name: dd
      value: "2"
      expect:
          shows: "[2] 2.7 3.14 2 2.7 3.14 2.7, 3.14 ⟦⟧"
expectedFailures:
    js:
        ref: "#2674, #3949"
        reason: "the error shows no box: ＿ in its place; no info at load where a reader could cause it"
        fails:
            - 'after the load: shows'
            - 'after step 1 (typeMath): shows'
            - 'no info at "displayDigits=\"$dd\""'
    cells:
        ref: "#3494"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "displayDigits=\"$dd\""'
```

```yaml case
name: a value in a point's label is rounded by the point's display settings, in the label of an extend by the extend's, and in another point's label by the point's the label is of
doenetML: |
    <graph><point name="P" displayDecimals="1" padZeros>(1,2)<label>We have $P.x</label></point><point name="Q" displayDigits="3" extend="$P"><label>No: $Q.x</label></point><point name="R" displayDecimals="2"><label>$P.label and $R.x</label>(5,6)</point></graph><p name="p">$P.label|$Q.label|$R.label</p>
expect: { showsOf: [{ name: p, shows: "We have 1.0|No: 1.00|We have 1.0 and 5" }] }
steps:
    - { do: drag, name: P, to: [3.14159, 2.71828], expect: { showsOf: [{ name: p, shows: "We have 3.1|No: 3.14|We have 3.1 and 5" }] } }
    - { do: drag, name: R, to: [1.23456, 2], expect: { showsOf: [{ name: p, shows: "We have 3.1|No: 3.14|We have 3.1 and 1.23" }] } }
```

```yaml case
name: a circle's or a line's display settings round what is read from it, along a chain of extends, each writing its own
doenetML: |
    <graph>
      <circle name="c" center="(12.3456789,0.123456789)" radius="1234.56789"/><circle name="d" extend="$c" displayDigits="4" displayDecimals="1"/>
      <circle name="t" through="(1234.56789,0.123456789)"/><circle name="u" extend="$t" displayDigits="4" displayDecimals="1"/>
      <line name="k" equation="0 = 528.2340235234x + 2.235980242343224y + 0.0486234234"/><line name="l" displayDigits="4" extend="$k"/>
      <line name="m" displayDecimals="3" extend="$k"/><line name="n" displayDigits="5" extend="$l"/>
      <line name="f" equation="y = 0.000000000007x + 2000000000000000000000"/><line name="g" extend="$f" avoidScientificNotation/>
    </graph>
    <p name="p">$c.radius $c.diameter $c.center | $d.radius $d.diameter $d.center | $t.throughPoints[1] $u.throughPoints[1]</p>
    <p name="q">$k.equation | $l.equation | $m.equation | $n.equation</p>
    <p name="r">$f.equation | $g.equation</p>
expect:
    showsOf:
        - { name: p, shows: "1234.57 2469.14 (12.35, 0.123) | 1234.6 2469.1 (12.35, 0.1235) | (1234.57, 0.123) (1234.6, 0.1235)" }
        - { name: q, shows: "0 = 528.23 x + 2.24 y + 0.0486 | 0 = 528.2 x + 2.236 y + 0.04862 | 0 = 528.234 x + 2.236 y + 0.049 | 0 = 528.23 x + 2.236 y + 0.048623" }
        - { name: r, shows: "y = 7 10^{-12} x + 2 10^{21} | y = 0.000000000007 x + 2000000000000000000000" }
```

```yaml case
name: a graph's display settings round its bounds, along a chain of extends too, each writing its own
doenetML: |
    <graph name="g" xMin="-45.03232523423" xMax="8.2857234234"/><graph name="a" displayDigits="5" extend="$g"/><graph name="b" displayDecimals="5" extend="$g"/>
    <graph name="c" displayDigits="5" extend="$b"/><graph name="d" displayDecimals="5" extend="$a"/>
    <p name="p">$g.xMin $g.xMax|$a.xMin $a.xMax|$b.xMin $b.xMax|$c.xMin $c.xMax|$d.xMin $d.xMax</p>
expect: { showsOf: [{ name: p, shows: "-45.03 8.29|-45.032 8.2857|-45.03233 8.28572|-45.032 8.2857|-45.03233 8.28572" }] }
```

### INHERITANCE-1.9: an object's label, and the label of a reference to it

**Rule.** An object's label is the first of these that exists:
1. its `<label>` child;
2. a label the reader wrote;
3. its name, if `labelIsName`, split into words as camel case is: a word starts before a capital
   that follows a lowercase letter or a digit, and before the last capital of a run of capitals that
   a lowercase letter follows; `_` and `-` separate words and aren't shown; a letter and the digit
   after it are never split; letter case is kept, so `AnInput` is labeled `An Input`, `my_input`
   `my input`, `ABCdef` `AB Cdef` and `x2Go` `x2 Go` (#3621);
4. for a list entry, the label of the component it came from;
5. for a reference or a copy, its source's label.

A reference or a copy shows its source's label unless it writes its own; a copy shows the label its
source showed, its name included, and `labelIsName` written on the copy doesn't change it. A
property reference has no label. A `<label>` child comes first even when it is hidden, or holds only an
empty `<m>`: the object then shows no label, not its name. A `_` or a `^` in a label's text is shown
as written; only math is typeset. A reference to a label keeps its markup: `$l`, and `$P.label`, in a
`<p>` are the label with its `<em>` and math; in a `<text>`, a `<boolean>`, an input or a graph,
where a string is wanted, it is the label's text. `$l.value` is the label's text, its math kept as
math (PROPERTIES-1.1). A `<label>` child that is hidden labels nothing: while it is hidden, the
input's `label` is empty, and an extend of the input shows none either; shown again, it is the
label once more.

**Examples.**
| Written | Result |
|---|---|
| `<graph><point name="P"><label>A</label>(1,2)</point><point name="Q" extend="$P"/></graph><p>$Q.label</p>` | shows `[graph] A` |
| `<graph><point name="P"><label>A</label>(1,2)</point><point name="Q" extend="$P"><label>B</label></point></graph><p>$P.label $Q.label</p>` | shows `[graph] A B` |
| `<graph><point name="Pt" labelIsName/><point name="R" copy="$Pt" labelIsName="false"/></graph><text>$Pt.label</text> <text>$R.label</text>` | shows `[graph] Pt Pt` |
| `<graph><point name="Pt" labelIsName/></graph><p>$Pt.label</p>` | shows `[graph] Pt` |
| `<graph><point name="P" labelIsName/></graph><textInput name="ti">$P.label</textInput>` | shows `[graph] [P]`. Type `Q` in `ti`: `[graph] [Q]` |
| `<textInput name="ti"><label name="l">Hello <em>there</em></label></textInput><p>$l</p><text>$l</text>` | shows `[] Hello there Hello there` |
| `<booleanInput name="bi"><label name="l" hide="$h">On</label></booleanInput><booleanInput name="h"/>` | `bi` is labeled `On`. Check `h`: `bi` has no label |

**Exceptions.** A `<label for>` inside an extend: REFERENCES-1.8. A change to a label held in markup
with several children is refused: INTERACTION-2.2.

**Related.** PROPERTIES-1.1, REFERENCES-1.8, INHERITANCE-1.7, INTERACTION-2.2.

**Status.** Known violations: #2537 (a `<label for>` inside an extend labels the source's input);
#3636 (the JavaScript core splits before every capital, and changes the case of some words: `ABCdef`
is `A B Cdef`, `aBC` `a b c`, `x2Go` `x2 go`), #5789 (the cells
core: a button's and a slider's label is drawn with no markup), #5790 (the cells core: math in a label read in a
`<text>` is LaTeX), #5791 (the cells core: a change to a label held in markup is refused).

**Cases.**

```yaml case
name: a reference shows its source's label
doenetML: <graph><point name="P"><label>A</label>(1,2)</point><point name="Q" extend="$P"/></graph><p>$Q.label</p>
expect: { shows: "[graph] A" }
```

```yaml case
name: a reference's own label wins
doenetML: <graph><point name="P"><label>A</label>(1,2)</point><point name="Q" extend="$P"><label>B</label></point></graph><p>$P.label $Q.label</p>
expect: { shows: "[graph] A B" }
```

```yaml case
name: a copy shows the label its source showed, labelIsName included
doenetML: <graph><point name="Pt" labelIsName/><point name="R" copy="$Pt" labelIsName="false"/></graph><text>$Pt.label</text> <text>$R.label</text>
expect: { shows: "[graph] Pt Pt" }
```

```yaml case
name: a label from labelIsName in a p
doenetML: <graph><point name="Pt" labelIsName/></graph><p>$Pt.label</p>
expect: { shows: "[graph] Pt" }
```

```yaml case
name: a label the reader writes
doenetML: <graph><point name="P" labelIsName/></graph><textInput name="ti">$P.label</textInput>
expect: { shows: "[graph] [P]" }
steps:
    - do: typeText
      name: ti
      value: Q
      expect: { shows: "[graph] [Q]" }
```

```yaml case
name: a reference to a label keeps its markup in a p, and is its text in a text
doenetML: <textInput name="ti"><label name="l">Hello <em>there</em></label></textInput><p>$l</p><text>$l</text>
expect: { shows: "[] Hello there Hello there" }
```

```yaml case
name: an input's label is its label child, or its name with labelIsName, and an extend shows its source's
doenetML: <textInput name="ti"><label>Type something</label></textInput><textInput name="color" labelIsName/><booleanInput name="agree"><label>I agree</label></booleanInput><booleanInput name="again" extend="$agree"/>
expect:
    shows: "[] [] [false] [false]"
    references:
        - { ref: $ti.label, value: Type something }
        - { ref: $color.label, value: color }
        - { ref: $agree.label, value: I agree }
        - { ref: $again.label, value: I agree }
```

```yaml case
name: labelIsName splits a name into words as camel case is, and at an underscore
doenetML: <booleanInput name="AnInput" labelIsName/><booleanInput name="my_input" labelIsName/><booleanInput name="snake_Case_x" labelIsName/><booleanInput name="ABCdef" labelIsName/><booleanInput name="aBC" labelIsName/><booleanInput name="x2Go" labelIsName/>
expect:
    shows: "[false] [false] [false] [false] [false] [false]"
    references:
        - { ref: $AnInput.label, value: An Input }
        - { ref: $my_input.label, value: my input }
        - { ref: $snake_Case_x.label, value: snake Case x }
        - { ref: $ABCdef.label, value: AB Cdef }
        - { ref: $aBC.label, value: a BC }
        - { ref: $x2Go.label, value: x2 Go }
expectedFailures:
    js:
        ref: "#3636"
        reason: "split before every capital, some words lowercased: A B Cdef, a b c, x2 go"
        fails:
            - "after the load: $ABCdef.label is"
            - "after the load: $aBC.label is"
            - "after the load: $x2Go.label is"
```

```yaml case
name: a choice input's label is its label child, or its name with labelIsName, and an extend shows its source's
doenetML: |
    <choiceInput name="ci" inline><label>Select an option</label><choice>Yes</choice><choice>No</choice></choiceInput>
    <choiceInput name="cx" extend="$ci"/>
    <choiceInput name="cy"><choice>Yes</choice><choice>No</choice><label>Select another option</label></choiceInput>
    <choiceInput name="color" labelIsName><choice>red</choice><choice>blue</choice></choiceInput>
expect:
    references:
        - { ref: $ci.label, value: Select an option }
        - { ref: $cx.label, value: Select an option }
        - { ref: $cy.label, value: Select another option }
        - { ref: $color.label, value: color }
```

```yaml case
name: a hidden label child leaves the input's label empty while it is hidden
doenetML: |
    <p><booleanInput name="bi"><label name="l">It is <m>\int_a^b f(x)\,dx</m></label></booleanInput></p>
    <p><updateValue target="$l.hide" newValue="!$l.hide" type="boolean" name="toggleLabel"><label>Toggle label</label></updateValue></p>
expect:
    renders:
        bi: { label: 'It is \(\int_a^b f(x)\,dx\)', labelHasLatex: true }
steps:
    - do: click
      name: toggleLabel
      expect:
          renders:
              bi: { label: "" }
    - do: click
      name: toggleLabel
      expect:
          renders:
              bi: { label: 'It is \(\int_a^b f(x)\,dx\)', labelHasLatex: true }
```

```yaml case
name: a choice input's hidden label child leaves its label, and an extend's, empty while it is hidden
doenetML: |
    <p><choiceInput name="ci1" inline><label name="label1">Select an option</label><choice>Yes</choice><choice>No</choice></choiceInput>
      <choiceInput extend="$ci1" name="ci1a"/></p>
    <p><choiceInput name="ci2"><choice>Yes</choice><choice>No</choice><label name="label2">Select another option</label></choiceInput>
      <choiceInput extend="$ci2" name="ci2a"/></p>
    <p><updateValue target="$label1.hide" newValue="!$label1.hide" type="boolean" name="toggleLabels"><label>Toggle labels</label></updateValue>
    <updateValue triggerWith="$toggleLabels" target="$label2.hide" newValue="!$label2.hide" type="boolean"/></p>
expect:
    renders:
        ci1: { label: Select an option }
        ci1a: { label: Select an option }
        ci2: { label: Select another option }
        ci2a: { label: Select another option }
steps:
    - do: click
      name: toggleLabels
      expect:
          renders:
              ci1: { label: "" }
              ci1a: { label: "" }
              ci2: { label: "" }
              ci2a: { label: "" }
    - do: click
      name: toggleLabels
      expect:
          renders:
              ci1: { label: Select an option }
              ci1a: { label: Select an option }
              ci2: { label: Select another option }
              ci2a: { label: Select another option }
```

```yaml case
name: a polygon, a polyline and a rectangle labeled by a label child, with math, or by their name
doenetML: |
    <graph>
      <polygon name="pg" vertices="(0,0) (3,0) (1,2)"><label>tri</label></polygon>
      <rectangle name="r"><label><m>R</m></label></rectangle>
      <polyline name="c" labelIsName vertices="(0,0) (3,0) (1,2)"/>
    </graph>
    <p>$pg.label</p>
expect:
    shows: "[graph: polygon, rectangle, polyline] tri"
    renders:
        pg: { label: tri, labelHasLatex: false }
        r: { label: '\(R\)', labelHasLatex: true }
        c: { label: c }
```

```yaml case
name: a button with labelIsName shows its name in words, and one with no label shows no text
doenetML: <boolean name="b"/> <updateValue name="SwapIt" target="$b" newValue="not $b" labelIsName/> <updateValue name="uv" target="$b" newValue="not $b"/>
expect:
    shows: "false Swap It"
    showsOf:
        - { name: SwapIt, shows: "Swap It" }
        - { name: uv, shows: "" }
steps:
    - { do: click, name: uv, expect: { shows: "true Swap It" } }
```

```yaml case
principle: SAVING-2.1
name: a button's label is a property an updateValue can change, and a reload keeps the change
doenetML: <updateValue name="uv" target="$uv.label" newValue="Hello!"/>
expect: { shows: "" }
steps:
    - { do: click, name: uv, expect: { shows: "Hello!" } }
    - { do: reload, expect: { shows: "Hello!" } }
```

```yaml case
name: a button's label is its label child, or its name with labelIsName
doenetML: |
    <number name="n">0</number>
    <updateValue name="uv" target="$n" newValue="$n+1"><label>Add one</label></updateValue>
    <callAction name="roll_dice" target="$uv" actionName="updateValue" labelIsName/>
    <callAction name="ca" target="$uv" actionName="updateValue"><label>Hi <m>x^2</m></label></callAction>
    <triggerSet name="go_now" labelIsName><updateValue target="$n" newValue="$n+1"/></triggerSet>
expect:
    shows: "0 Add one roll dice Hi x^2 go now"
    references:
        - { ref: $uv.label, value: Add one }
        - { ref: $roll_dice.label, value: roll dice }
        - { ref: $go_now.label, value: go now }
```

```yaml case
name: math in a button's label is typeset, and a text isn't
doenetML: |
    <number name="n">0</number><updateValue name="a" target="$n" newValue="1"><label>Hi <m>x^2</m></label></updateValue><triggerSet name="b"><label>Hi <math>x/2</math> <text>y</text></label><updateValue target="$n" newValue="1"/></triggerSet>
expect: { renders: { a: { values: [inline] }, b: { values: [inline, text] } } }
```

```yaml case
name: an extend of an object labeled by its name shows the source's name, and so does a copy; labelIsName on an extend is its own name
principle: REFERENCES-1.5
doenetML: |
    <graph name="g"><point name="P" labelIsName/><point name="C" copy="$P"/></graph><graph><point name="Q" extend="$P"/><point name="R" extend="$P" labelIsName="false"/><point name="S" extend="$P" labelIsName/><point name="T" extend="$S"/></graph>
    <graph name="g2" extend="$g"/><graph name="g3" copy="$g"/>
expect:
    renders: { P: { label: P }, C: { label: P }, Q: { label: P }, R: { label: P }, S: { label: S }, T: { label: S }, g2.P: { label: P }, g3.P: { label: P }, g3.C: { label: P } }
```

```yaml case
name: an input bound to an extend's label changes the source's, and one with a label of its own changes alone
principle: INTERACTION-1.2
doenetML: |
    <graph><point name="A"><label>A</label></point><point name="B" extend="$A"/><point name="C" extend="$A" labelIsName/><point name="D" extend="$A"><label>D</label></point><point name="H" extend="$C"/></graph>
    <textInput name="tb">$B.label</textInput><textInput name="th">$H.label</textInput><textInput name="td">$D.label</textInput><p name="p">$A.label $B.label $C.label $D.label $H.label</p>
expect: { showsOf: [{ name: p, shows: "A A C D C" }] }
steps:
    - { do: typeText, name: tb, value: N, expect: { showsOf: [{ name: p, shows: "N N C D C" }], renders: { A: { label: N }, B: { label: N } } } }
    - { do: typeText, name: th, value: P, expect: { showsOf: [{ name: p, shows: "N N P D P" }], renders: { C: { label: P }, H: { label: P } } } }
    - { do: typeText, name: td, value: Q, expect: { showsOf: [{ name: p, shows: "N N P Q P" }], renders: { D: { label: Q } } } }
```

```yaml case
name: a label that is an extend of another is that label, and takes a change
principle: REFERENCES-1.5
doenetML: <setup><label name="l">A</label></setup><graph><point name="P"><label extend="$l"/></point></graph><textInput name="ti">$P.label</textInput><p name="p">$P.label $l</p>
expect: { showsOf: [{ name: p, shows: "A A" }], renders: { P: { label: A } } }
steps:
    - { do: typeText, name: ti, value: B, expect: { showsOf: [{ name: p, shows: "B B" }], renders: { P: { label: B } } } }
```

```yaml case
name: an extend's label keeps the markup of its source's and follows a value in it, unless it writes its own
doenetML: <textInput name="n" prefill="A"/><textInput name="ti"><label>T <q>$n</q></label></textInput><textInput name="t2" extend="$ti"/><textInput name="t4" extend="$ti"><label>Own</label></textInput><p name="p">$t2.label</p><p name="q">$t4.label</p>
expect: { showsOf: [{ name: p, shows: "T “A”" }, { name: q, shows: Own }] }
steps:
    - { do: typeText, name: n, value: C, expect: { showsOf: [{ name: p, shows: "T “C”" }, { name: q, shows: Own }] } }
```

```yaml case
name: labelIsName splits a name at a hyphen
doenetML: <graph><point name="the-FIFTH_one" labelIsName/></graph>
expect: { renders: { the-FIFTH_one: { label: the FIFTH one } } }
```

```yaml case
name: a copy of a property, and the entries of a property, have no label
principle: LISTS-1.4
doenetML: <graph><line name="l" labelIsName through="(0,0) (1,1)"/><point name="P" copy="$l.points[1]"/><list name="ps" extend="$l.points"/></graph><p name="p">[$P.label] [$ps[1].label]</p>
expect: { showsOf: [{ name: p, shows: "[] []" }], renders: { l: { label: l }, P: { label: "" } } }
expectedFailures:
    cells:
        ref: "#2984"
        reason: "a point's label isn't a property of an entry of a list"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a label child that is empty or hidden is the label, not the name, whatever labelIsName says
doenetML: <graph><point name="Pa" labelIsName><label><m></m></label></point><point name="Pb" labelIsName><label hide>H</label></point></graph><p name="p">[$Pa.label] [$Pb.label]</p>
expect: { showsOf: [{ name: p, shows: "[] []" }], renders: { Pa: { label: "" }, Pb: { label: "" } } }
```

```yaml case
name: an underscore and a caret in a label's text are shown as written
doenetML: <textInput name="i"><label>a_b^c</label></textInput><graph><point name="P"><label>a_b^c</label></point></graph><p name="p">$i.label $P.label</p>
expect: { showsOf: [{ name: p, shows: a_b^c a_b^c }] }
```

```yaml case
name: an input's label is empty while its label child is hidden, though it has labelIsName
doenetML: <booleanInput name="h"/><textInput name="ti" labelIsName><label hide="$h">T</label></textInput><p name="p">[$ti.label]</p>
expect: { showsOf: [{ name: p, shows: "[T]" }] }
steps:
    - { do: setBoolean, name: h, value: true, expect: { showsOf: [{ name: p, shows: "[]" }] } }
    - { do: setBoolean, name: h, value: false, expect: { showsOf: [{ name: p, shows: "[T]" }] } }
```

```yaml case
name: an input's label read through a reference keeps its math, and follows a value in it
doenetML: <mathInput name="n" prefill="1"/><textInput name="ti"><label>T $n <m>\frac{1}{2}</m></label></textInput><p name="p">$ti.label</p>
expect: { showsOf: [{ name: p, shows: "T 1 \\frac{1}{2}" }] }
steps:
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: "T 2 \\frac{1}{2}" }] } }
```

```yaml case
name: an updateValue's label child keeps its math
doenetML: <boolean name="b"/><updateValue name="uv" target="$b" newValue="not $b"><label>we have <m>\prod_{i=1}^3 y_i</m></label></updateValue>
expect:
    shows: 'false we have \prod_{i=1}^3 y_i'
    references:
        - { ref: $uv.label, value: 'we have \(\prod_{i=1}^3 y_i\)' }
```

```yaml case
name: along a chain of extends, the last label or labelIsName written is the label, whichever of the two each link wrote
principle: [REFERENCES-1.5, REFERENCES-1.7]
doenetML: |
    <graph><point name="A" labelIsName>(1,2)</point><point name="B" extend="$A"/><point name="C" extend="$B" labelIsName/><point name="D" extend="$C"/><point name="E" extend="$D"><label>x</label></point><point name="F" extend="$E"/><point name="G" extend="$F" labelIsName/><point name="H" extend="$G"/></graph>
    <graph><point name="K"><label>k</label>(1,2)</point><point name="L" extend="$K" labelIsName/><point name="M" extend="$L"/><point name="N" extend="$M"><label>n</label></point><point name="O" extend="$N" labelIsName/></graph>
expect:
    renders: { A: { label: A }, B: { label: A }, C: { label: C }, D: { label: C }, E: { label: x }, F: { label: x }, G: { label: G }, H: { label: G }, K: { label: k }, L: { label: L }, M: { label: L }, N: { label: n }, O: { label: O } }
```

```yaml case
name: along a chain of extends, a label written at a link takes the place of the one before it, and the links after it show it
principle: [REFERENCES-1.5, REFERENCES-1.7]
doenetML: |
    <graph><point name="A"><label>a</label>(1,2)</point><point name="B" extend="$A"/><point name="C" extend="$B"/><point name="D" extend="$C"><label>d</label></point><point name="E" extend="$D"><label>e</label></point><point name="F" extend="$E"/></graph>
expect: { renders: { A: { label: a }, B: { label: a }, C: { label: a }, D: { label: d }, E: { label: e }, F: { label: e } } }
```

```yaml case
name: the label of an input, a point, a button, a slider and an answer, and a label that extends one, keep their markup, and a slider and a button draw it
doenetML: |
    <boolean name="bo"/><textInput name="ti"><label>T <q>A</q></label></textInput><graph><point name="P"><label>P <q>Q</q></label></point></graph><p name="b"><updateValue name="bu" target="$bo" newValue="true"><label>B <q>C</q></label></updateValue></p><div name="s"><slider name="sl"><label>S <q>D</q></label></slider></div><answer name="ans"><label>Y <q>Z</q></label>x</answer>
    <p name="p">$ti.label|$P.label|$bu.label|$sl.label|$ans.label|<group>$ti.label</group>|<label extend="$ti.label"/></p>
expect: { showsOf: [{ name: b, shows: "B “C”" }, { name: s, shows: "S “D”" }, { name: p, shows: "T “A”|P “Q”|B “C”|S “D”|Y “Z”|T “A”|T “A”" }] }
expectedFailures:
    cells:
        ref: "#5789"
        reason: "the label of a button and of a slider is drawn as its text, with no markup"
        fails:
            - "after the load: b shows"
            - "after the load: s shows"
```

```yaml case
name: a label read in a text, a boolean, an input or a graph's label is its text, its value in a text too
doenetML: |
    <textInput name="ti"><label name="l">T <em>A</em> <m>x^2</m></label></textInput><textInput name="tj"><label><em>B C</em></label></textInput>
    <p name="p"><text>$ti.label</text>|<text>$l.value</text>|<text>$l</text></p><p name="q"><boolean>$tj.label = B C</boolean>|<text>$t2</text></p><textInput name="t2" bindValueTo="$tj.label"/><graph><label name="g" extend="$tj.label"/></graph>
expect: { showsOf: [{ name: p, shows: "T A x²|T A x²|T A x²" }, { name: q, shows: "true|B C" }], renders: { g: { text: B C } } }
expectedFailures:
    cells:
        ref: "#5790"
        reason: "the math in it is LaTeX with its delimiters"
        fails:
            - "after the load: p shows"
```

```yaml case
principle: [INHERITANCE-1.9, INTERACTION-1.2]
name: a change to a label that holds its text in markup lands in the markup, inside the quotes of a q
doenetML: |
    <textInput name="a"><label><em>Hello</em></label></textInput><textInput name="b"><label><q><em>Hi</em></q></label></textInput>
    <p name="p">$a.label|$b.label</p><updateValue name="ua" target="$a.label" newValue="Bye" type="text"/><updateValue name="ub" target="$b.label" newValue='"Ho"' type="text"/><textInput name="tb" bindValueTo="$a.label"/>
expect: { showsOf: [{ name: p, shows: "Hello|“Hi”" }] }
steps:
    - { do: click, name: ua, expect: { showsOf: [{ name: p, shows: "Bye|“Hi”" }], renders: { a: { label: Bye } } } }
    - { do: typeText, name: tb, value: Yes, expect: { showsOf: [{ name: p, shows: "Yes|“Hi”" }] } }
    - { do: click, name: ub, expect: { showsOf: [{ name: p, shows: "Yes|“Ho”" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "Yes|“Ho”" }] } }
expectedFailures:
    cells:
        ref: "#5791"
        reason: "the change is refused"
        fails:
            - 'unexpected warning doenet-w0223 at "<updateValue name=\"ub\" target=\"$b.label\" newValue=''\"Ho\"'' type=\"text\"/>"'
            - "after step 1 (click): p shows"
            - "after step 1 (click): renders a: label"
            - 'after step 1 (click): unexpected info doenet-w0223 at "<updateValue name=\"ua\" target=\"$a.label\" newValue=\"Bye\" type=\"text\"/>"'
            - "after step 2 (typeText): p shows"
            - 'after step 2 (typeText): unexpected info doenet-w0223 at "<updateValue name=\"ua\" target=\"$a.label\" newValue=\"Bye\" type=\"text\"/>"'
            - "after step 3 (click): p shows"
            - 'after step 3 (click): unexpected info doenet-w0223 at "<updateValue name=\"ua\" target=\"$a.label\" newValue=\"Bye\" type=\"text\"/>"'
            - "after step 4 (reload): p shows"
```

```yaml case
name: a reference to a label in a section's text, before or inside what it labels, is the label, with no diagnostic
doenetML: |
    <boolean name="flag"/><section name="s1">Click the $toggle.label button.<triggerSet name="toggle"><label>Toggle the flag</label><updateValue target="$flag" newValue="!$flag" type="boolean"/></triggerSet></section>
    <section name="s2">See $P.label.<p><mathInput name="P"><label>the input</label></mathInput></p></section>
expect: { showsOf: [{ name: s1, shows: "Click the Toggle the flag button.Toggle the flag" }, { name: s2, shows: "See the input.[]" }] }
```

```yaml case
name: labelIsName in a repeat labels each triangle, line segment, line, circle, vector and point by its name, in an extend of the graph too
doenetML: |
    <graph name="g"><repeat name="r" for="1 2" valueName="v"><triangle name="T" labelIsName vertices="($v,1)"/><lineSegment name="S" labelIsName endpoints="($v,1)"/><line name="L" labelIsName through="($v,1)"/><circle name="C" labelIsName center="($v,1)"/><vector name="V" labelIsName>($v,1)</vector><point name="P" labelIsName>($v,1)</point></repeat></graph>
    <graph name="gx" extend="$g"/>
expect: { renders: { "r[1].T": { label: T }, "r[2].S": { label: S }, "r[1].L": { label: L }, "r[2].C": { label: C }, "r[1].V": { label: V }, "r[2].P": { label: P }, "gx.r[1].T": { label: T }, "gx.r[2].S": { label: S } } }
```

```yaml case
name: an underscore and a caret in a point's label drawn in a graph are as written, beside math that is typeset
doenetML: <graph><point name="A"><label>x_1</label></point><point name="B"><label><m>x_1</m></label></point><point name="C"><label>x^1 or <m>x^2</m> or x_3</label></point></graph>
expect: { renders: { A: { label: x_1, labelHasLatex: false }, B: { label: '\(x_1\)', labelHasLatex: true }, C: { label: 'x^1 or \(x^2\) or x_3' } } }
```

### INHERITANCE-1.10: an answer that takes no more submissions disables the inputs in it

**Rule.** An answer that stops taking submissions (with `disableAfterCorrect`, after one with full
credit; with `maxNumAttempts`, when they are used up; written on the answer or passed from a
container, INHERITANCE-1.5 and ANSWERS-1.4) is disabled, and so is every
input written inside it (INHERITANCE-1.4). An input outside the answer that the answer grades stays
enabled: it belongs to no answer.

**Examples.**
| Written | Result |
|---|---|
| `<answer name="a" disableAfterCorrect><mathInput name="mi"/><award><when>$mi = x</when></award></answer><p>$mi.disabled</p>` | shows `[answer] false`. Type `x` in `mi`, submit `a`: `[answer] true`. Type `y` in `mi`: the same |
| `<answer name="a" maxNumAttempts="1"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><p>$mi.disabled</p>` | shows `[answer] false`. Type `y` in `mi`, submit `a`: `[answer] true` |
| `<mathInput name="mi"/><answer name="a" disableAfterCorrect><award><when>$mi = x</when></award></answer><p>$mi.disabled</p>` | shows `[] [answer] false`. Type `x` in `mi`, submit `a`: `[x] [answer] false`. Type `y` in `mi`: `[y] [answer] false` |

**Exceptions.** When an answer stops taking submissions: ANSWERS-1.4.

**Related.** ANSWERS-1.4, INHERITANCE-1.4, INHERITANCE-1.5.

**Status.** Holds.

**Cases.**

```yaml case
name: disableAfterCorrect disables the inputs inside after a correct submission
doenetML: <answer name="a" disableAfterCorrect><mathInput name="mi"/><award><when>$mi = x</when></award></answer><p>$mi.disabled $mi</p>
expect: { shows: "[answer] false ＿" }
steps:
    - do: typeMath
      name: mi
      value: x
      expect: { shows: "[answer] false x" }
    - do: submit
      name: a
      expect: { shows: "[answer] true x" }
    - do: typeMath
      name: mi
      value: y
      expect: { shows: "[answer] true x" }
```

```yaml case
name: maxNumAttempts used up disables the inputs inside
doenetML: <answer name="a" maxNumAttempts="1"><mathInput name="mi"/><award><when>$mi = x</when></award></answer><p>$mi.disabled</p>
expect: { shows: "[answer] false" }
steps:
    - do: typeMath
      name: mi
      value: y
      expect: { shows: "[answer] false" }
    - do: submit
      name: a
      expect: { shows: "[answer] true" }
```

```yaml case
name: an input outside the answer stays enabled
doenetML: <mathInput name="mi"/><answer name="a" disableAfterCorrect><award><when>$mi = x</when></award></answer><p>$mi.disabled</p>
expect: { shows: "[] [answer] false" }
steps:
    - do: typeMath
      name: mi
      value: x
      expect: { shows: "[x] [answer] false" }
    - do: submit
      name: a
      expect: { shows: "[x] [answer] false" }
    - do: typeMath
      name: mi
      value: y
      expect: { shows: "[y] [answer] false" }
```

---

## Tier 3

**How the JavaScript core computes these attributes.** Each is declared on every component
(`BaseComponent.createAttributesObject`). `hide` and `disabled` have definitions of their own in
`BaseComponent.js`; `fixed` and `fixLocation` are computed in `utils/contextAttribute.js`;
`styleNumber` in `core/StateVariableDefinitionFactory.ts`; display settings in
`utils/numberDisplay.js`; `draggable` per component. `fixed` and `fixLocation` are enforced in one
place, the writer (`core/EssentialValueWriter.ts`), before a change is run backward; `draggable` is
checked in each graphical class, and belongs in the writer beside `fixLocation` (the behavior would
not change); `disabled` is checked in each input's and button's action. Some internal routes count
as "the container": a component a `<repeat>`, `<select>` or `<group>` makes treats that tag as its
container, a value converted for its parent (a number shown as a math) treats the original as its
container, and, for `fixed` and `fixLocation`, a list entry treats the component it came from as
its container. `readOnly` mode makes every input and button disabled; hints and solutions still
open (INHERITANCE-1.4).

**One primitive for a rewrite.** Every row of the table at the top is one primitive,
INHERITANCE-1.5's rule: what is written on the component, then, for a reference, what its source
writes, then the nearest container's. Two settings mark its exceptions: whether a reference follows
its source's effective value rather than what the source writes (`fixed`, `fixLocation`), and
whether a container's value can be undone inside it (not for `hide`). `utils/contextAttribute.js`
alone is about 400 lines of special cases for two attributes; one primitive is simpler, and each
setting is something an author can be told.

**`modifyIndirectly` is gone.** It refused only changes passed back from what reads a component,
while still allowing the reader's direct drag. It is now dropped with deprecation warning
`doenet-w0177`, which says to put `fixed` on what uses the value, or `disabled` on an input.

**Styles beyond inheritance.** A palette restyles styles 1 and up; style 0, the page's text, is not
part of a palette, and the reader or host sets it in one place. A style that states no text color of
its own, such as one a `<styleDefinition>` adds beyond the palette with only a line color, shows the
page's text color. The entries of a list of points or vectors drawn as text are in the text color of
the list's container. A `<legend>` is style 0 by default: it draws text and a box, and its swatches
are in the styles of the objects it names.

**Tests of the JavaScript core's internals.** These pin how the core does it, not DoenetML:

| Test | Why |
|---|---|
| `baseComponentProperties.test.ts` "fixed=false on an extend reports false" | Pins today's report of `fixed="false"` on an extend of a fixed source (#3204). The value propagation in it is Tier 2 |
| `baseComponentProperties.test.ts` mirroring of `disabledPreliminary` | An implementation path |
| `context_attributes.test.ts` writes not mirrored into references made later | A consequence of the implementation |
| `fixedFalseDrags.test.ts` a written repeat value when the repeat shrinks, or its `from` or `step` changes | A policy choice |
| `fixedFalseDrags.test.ts` invertibility | Follows from how a formula runs backward, not from `fixed` |
| `baseComponentProperties.test.ts` `permid` | Documented as unused |

## Coverage gaps

- `fixLocation` on every graphical component except point and vector; a circle's radius counting as
  a location.
- `fixed` on triangle, rectangle, parabola and angle.
- That an object that isn't draggable still moves under other changes, for every graphical family.
- Inputs other than `<mathInput>` and `<slider>`, inside `<section fixed>`.
- A reference grid like `context_attributes.test.ts`'s for `fixed` and `fixLocation`, for `hide`,
  `disabled` and `styleNumber`: one shared grid would make INHERITANCE-1.6 and INHERITANCE-2.4
  explicit.
- Three levels of nesting, such as a copy of an extend of an extend inside a fixed group.
- What INHERITANCE-1.13 says of words `renders` can't reach: a point, a vector, a line or an angle
  drawn as text in prose on the JavaScript core (drawn by the math that stands for it, whose name isn't the
  object's), an entry of a list drawn in prose (drawn by a copy inside the list), the label of an input or a button, and words in a
  link; and whether a background fills a block container's box or only an inline one's words (the
  renderer's layout, which `renders` doesn't read). Reaching the first two needs the headless core
  to say which element is drawn for a component: neither its flat DAST nor its other calls link
  the math or the copy drawn to the component it stands for.
- What INHERITANCE-1.11 says is drawn, for every graphical object but a point: `renders` describes
  only a point so far, so its cases are on points.
- `disableAfterCorrect` with a `<choiceInput>`.
