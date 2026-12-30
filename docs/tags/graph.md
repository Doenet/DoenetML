# `<graph>`

What a `<graph>` does: the region of the plane it shows and how a reader pans and zooms it, what
it draws around its objects (axes, ticks, grid, border, navigation bar, axis labels), how large it
is drawn, what it holds, and what its properties give. This is a tag spec ([README](README.md)):
each statement has an id from what it says, `graph.bounds`, and under it the cases that check it,
run on the JavaScript core and the cells core. The statements are grouped under headings that
carry no id. What a graph shares with other tags (a reference to an attribute, a reader's change
kept on reload, `fixed`, an extend, a property with an attribute's name) is stated by the
principles; a statement here names the principle, and its cases check what is particular to a
graph. The axis labels are written as `<xLabel>` and `<yLabel>` ([xLabel](xLabel.md),
[yLabel](yLabel.md)), and the legend as `<legend>` ([legend](legend.md)).

A result reads as the principle cases do: `shows` is what the document shows, a graph the kinds it
draws, `[graph: point]` (or `[graph]`, when a case doesn't check them); `renders` is what the
graph is drawn as: its bounds, axes, ticks, grid, border, whether a reader can navigate it, its
width and its aspect ratio; a reference check is a reference's exact `value`, written at the end
of the document without changing it.

## Bounds

### graph.bounds: a graph shows x from `xMin` to `xMax` and y from `yMin` to `yMax`, −10 to 10 unless written

**Statement.** A graph shows the region of the plane from `xMin` to `xMax` across and from `yMin`
to `yMax` up, each −10 or 10 unless written. Writing some of them leaves the others at their
defaults. Each is a number, written as a math is (`-pi`, `2pi`), or from a reference or an
expression that a change to what it references changes (ATTRIBUTES-1.2, ATTRIBUTES-1.3). Text that
isn't a number is an error at the attribute, and the graph is drawn as if it weren't written
(ATTRIBUTES-1.1, DIAGNOSTICS-2.8); from a value that can change, it is an info at the attribute, at
load, and while the value isn't a number the bound is drawn as if it weren't written
(DIAGNOSTICS-2.9). Each bound is a property of the graph (PROPERTIES-2.1), and so are `xScale` and `yScale`, the width `xMax − xMin` and the height `yMax − yMin` of the region.

```yaml case
name: by default x and y run from −10 to 10
doenetML: <graph name="g"/>
expect:
    shows: "[graph]"
    renders:
        g: { kind: graph, xMin: -10, xMax: 10, yMin: -10, yMax: 10 }
    references:
        - { ref: $g.xMin, value: -10 }
        - { ref: $g.xMax, value: 10 }
        - { ref: $g.yMin, value: -10 }
        - { ref: $g.yMax, value: 10 }
        - { ref: $g.xScale, value: 20 }
        - { ref: $g.yScale, value: 20 }
```

```yaml case
name: the four bounds written
doenetML: <graph name="g" xMin="-5" xMax="5" yMin="-2" yMax="8"/>
expect:
    renders:
        g: { xMin: -5, xMax: 5, yMin: -2, yMax: 8 }
    references:
        - { ref: $g.xMin, value: -5 }
        - { ref: $g.xMax, value: 5 }
        - { ref: $g.yMin, value: -2 }
        - { ref: $g.yMax, value: 8 }
        - { ref: $g.xScale, value: 10 }
        - { ref: $g.yScale, value: 10 }
```

```yaml case
name: a bound not written keeps its default
doenetML: <graph name="g" xMin="5" yMax="3"/>
expect:
    renders:
        g: { xMin: 5, xMax: 10, yMin: -10, yMax: 3 }
    references:
        - { ref: $g.xScale, value: 5 }
        - { ref: $g.yScale, value: 13 }
```

```yaml case
name: bounds written as math, from references and expressions, follow what they reference
doenetML: |
    <mathInput name="n" prefill="-3"/>
    <graph name="g" xMin="$n" xMax="2-$n" yMin="-pi" yMax="2pi"/>
expect:
    renders:
        g: { xMin: -3, xMax: 5, yMin: -3.141592653589793, yMax: 6.283185307179586 }
    diagnostics:
        - { level: info, marks: 'xMin="$n"' }
        - { level: info, marks: 'xMax="2-$n"' }
        - { level: info, marks: '<graph name="g" xMin="$n" xMax="2-$n" yMin="-pi" yMax="2pi"/>' }
steps:
    - do: typeMath
      name: n
      value: "-4"
      expect:
          renders:
              g: { xMin: -4, xMax: 6, yMin: -3.141592653589793, yMax: 6.283185307179586 }
          references:
              - { ref: $g.xMin, value: -4 }
              - { ref: $g.xMax, value: 6 }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "xMin=\"$n\""'
            - 'no info at "xMax=\"2-$n\""'
            - 'no info at "<graph name=\"g\" xMin=\"$n\" xMax=\"2-$n\" yMin=\"-pi\" yMax=\"2pi\"/>"'
    cells:
        ref: "#5180, #4079"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "xMax=\"2-$n\""'
            - 'no info at "<graph name=\"g\" xMin=\"$n\" xMax=\"2-$n\" yMin=\"-pi\" yMax=\"2pi\"/>"'
```

```yaml case
name: a bound that isn't a number is an error at the attribute, and the graph keeps its default
doenetML: <graph name="g" xMin="abc"/>
expect:
    shows: "[graph] ⟦⟧"
    renders:
        g: { xMin: -10, xMax: 10 }
    references:
        - { ref: $g.xMin, value: -10 }
    diagnostics:
        - { level: error, marks: 'xMin="abc"' }
expectedFailures:
    js:
        ref: "#3072"
        reason: "the bound is NaN, silently, and no error box follows the graph"
        fails:
            - "after the load: shows"
            - "after the load: renders g: xMin"
            - "after the load: $g.xMin is"
            - 'after the load: no error at "xMin=\"abc\""'
```

```yaml case
name: a bound from an input is an info at load, and keeps its default while the input isn't a number
principle: DIAGNOSTICS-2.2
doenetML: |
    <mathInput name="n" prefill="-3"/>
    <graph name="g" xMin="$n"/>
expect:
    renders:
        g: { xMin: -3, xMax: 10 }
    diagnostics:
        - { level: info, marks: 'xMin="$n"' }
        - { level: info, marks: '<graph name="g" xMin="$n"/>' }
steps:
    - do: typeMath
      name: n
      value: x
      expect:
          renders:
              g: { xMin: -10, xMax: 10 }
          references:
              - { ref: $g.xMin, value: -10 }
    - do: typeMath
      name: n
      value: "2"
      expect:
          renders:
              g: { xMin: 2, xMax: 10 }
expectedFailures:
    js:
        ref: "#3072"
        reason: "the bound is NaN, with no info"
        fails:
            - 'after step 1 (typeMath): renders g: xMin'
            - 'after step 1 (typeMath): $g.xMin is'
            - 'no info at "xMin=\"$n\""'
            - 'no info at "<graph name=\"g\" xMin=\"$n\"/>"'
    cells:
        ref: "#4079"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<graph name=\"g\" xMin=\"$n\"/>"'
```

### graph.crossed-bounds: reversed bounds draw the axis reversed, with an info, and equal ones are an error

**Statement.** Bounds that are reversed, an `xMin` greater than `xMax` (or a `yMin` greater than
`yMax`), are kept as written, and the axis is drawn reversed, from the larger number to the smaller,
with an info at the graph, at load. A bound not written keeps its default, so `xMin="20"` alone,
which leaves `xMax` at 10, is reversed too. Bounds that are equal leave no range to draw: an error at
the graph, with an error box in its place (DIAGNOSTICS-2.1). Where a reader could make the bounds
reversed or equal by typing or choosing a value, there is an info at the graph, at load
(DIAGNOSTICS-2.9).

```yaml case
name: reversed bounds are kept as written, with an info at the graph
doenetML: |
    <graph name="g1" xMin="5" xMax="-5"/>
    <graph name="g2" yMin="3" yMax="-1"/>
expect:
    shows: "[graph] [graph]"
    renders:
        g1: { xMin: 5, xMax: -5, yMin: -10, yMax: 10 }
        g2: { xMin: -10, xMax: 10, yMin: 3, yMax: -1 }
    references:
        - { ref: $g1.xMin, value: 5 }
        - { ref: $g1.xMax, value: -5 }
        - { ref: $g2.yMax, value: -1 }
    diagnostics:
        - { level: info, marks: '<graph name="g1" xMin="5" xMax="-5"/>' }
        - { level: info, marks: '<graph name="g2" yMin="3" yMax="-1"/>' }
expectedFailures:
    js:
        ref: "#4079"
        reason: "no diagnostic"
        fails:
            - 'after the load: no info at "<graph name=\"g1\" xMin=\"5\" xMax=\"-5\"/>"'
            - 'after the load: no info at "<graph name=\"g2\" yMin=\"3\" yMax=\"-1\"/>"'
    cells:
        ref: "#4079"
        reason: "a warning, not an info"
        fails:
            - 'after the load: no info at "<graph name=\"g1\" xMin=\"5\" xMax=\"-5\"/>"'
            - 'after the load: no info at "<graph name=\"g2\" yMin=\"3\" yMax=\"-1\"/>"'
            - 'after the load: unexpected warning cells-graph-bounds-cross at "<graph name=\"g1\" xMin=\"5\" xMax=\"-5\"/>"'
            - 'after the load: unexpected warning cells-graph-bounds-cross at "<graph name=\"g2\" yMin=\"3\" yMax=\"-1\"/>"'
```

```yaml case
# Pinning: as decided on #3250, writing only xMin past xMax's default leaves xMax at its default
# (both cores agree); the info for the reversed bounds is what graph.crossed-bounds states.
name: an xMin written past xMax's default doesn't move xMax
doenetML: <graph name="g" xMin="20"/>
expect:
    renders:
        g: { xMin: 20, xMax: 10 }
    references:
        - { ref: $g.xMin, value: 20 }
        - { ref: $g.xMax, value: 10 }
    diagnostics:
        - { level: info, marks: '<graph name="g" xMin="20"/>' }
expectedFailures:
    js:
        ref: "#4079"
        reason: "no diagnostic"
        fails:
            - 'after the load: no info at "<graph name=\"g\" xMin=\"20\"/>"'
    cells:
        ref: "#4079"
        reason: "a warning, not an info"
        fails:
            - 'after the load: no info at "<graph name=\"g\" xMin=\"20\"/>"'
            - 'after the load: unexpected warning cells-graph-bounds-cross at "<graph name=\"g\" xMin=\"20\"/>"'
```

```yaml case
name: a bound from an input that may cross the other is an info at load
principle: DIAGNOSTICS-2.2
doenetML: |
    <mathInput name="n" prefill="0"/>
    <graph name="g" xMin="$n"/>
expect:
    renders:
        g: { xMin: 0, xMax: 10 }
    diagnostics:
        - { level: info, marks: '<graph name="g" xMin="$n"/>' }
        - { level: info, marks: 'xMin="$n"' }
steps:
    - do: typeMath
      name: n
      value: "20"
      expect:
          renders:
              g: { xMin: 20, xMax: 10 }
    - do: typeMath
      name: n
      value: "-3"
      expect:
          renders:
              g: { xMin: -3, xMax: 10 }
expectedFailures:
    js:
        ref: "#4079"
        reason: "no info"
        fails:
            - 'no info at "<graph name=\"g\" xMin=\"$n\"/>"'
            - 'no info at "xMin=\"$n\""'
    cells:
        ref: "#4079, #5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<graph name=\"g\" xMin=\"$n\"/>"'
```

```yaml case
name: equal bounds are an error at the graph, an error box in its place
doenetML: |
    <graph name="g" yMin="3" yMax="3"/><graph xMin="1" xMax="1"/><p>after</p>
expect:
    shows: ⟦⟧ ⟦⟧ after
    diagnostics:
        - { level: error, marks: '<graph name="g" yMin="3" yMax="3"/>' }
        - { level: error, marks: '<graph xMin="1" xMax="1"/>' }
expectedFailures:
    js:
        ref: "#4079"
        reason: "no diagnostic, and the graph is drawn"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<graph name=\"g\" yMin=\"3\" yMax=\"3\"/>"'
            - 'after the load: no error at "<graph xMin=\"1\" xMax=\"1\"/>"'
    cells:
        ref: "#4079"
        reason: "a warning, with no error box, and the graph is drawn"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<graph name=\"g\" yMin=\"3\" yMax=\"3\"/>"'
            - 'after the load: no error at "<graph xMin=\"1\" xMax=\"1\"/>"'
            - 'after the load: unexpected warning cells-graph-bounds-cross at "<graph name=\"g\" yMin=\"3\" yMax=\"3\"/>"'
            - 'after the load: unexpected warning cells-graph-bounds-cross at "<graph xMin=\"1\" xMax=\"1\"/>"'
```

## Navigation

### graph.navigate: a reader pans and zooms a graph, which changes its bounds, kept on reload

**Statement.** A reader pans and zooms a graph, which gives it new bounds: what it shows and its
`xMin`, `xMax`, `yMin` and `yMax` change together. The new bounds replace those written as plain
text, or not written, and are restored on reload (ATTRIBUTES-2.1, SAVING-2.1). A bound written as
one reference passes the change to what it references (ATTRIBUTES-2.2), and one written as an
expression back through it (ATTRIBUTES-2.3); a fixed value it references refuses the change to
that bound, and the others still change (INHERITANCE-1.1). An extend of a graph shows the same
region, and navigating either navigates both (REFERENCES-2.3).

```yaml case
name: a pan and a zoom change the bounds, and a reload keeps them
doenetML: <graph name="g"/>
expect:
    renders:
        g: { xMin: -10, xMax: 10, yMin: -10, yMax: 10, navigable: true }
steps:
    - do: navigate
      name: g
      to: [-5, 15, -8, 12]
      expect:
          renders:
              g: { xMin: -5, xMax: 15, yMin: -8, yMax: 12 }
          references:
              - { ref: $g.xMin, value: -5 }
              - { ref: $g.xMax, value: 15 }
              - { ref: $g.yMin, value: -8 }
              - { ref: $g.yMax, value: 12 }
    - do: navigate
      name: g
      to: [-20, 20, -20, 20]
      expect:
          renders:
              g: { xMin: -20, xMax: 20, yMin: -20, yMax: 20 }
          references:
              - { ref: $g.xScale, value: 40 }
    - do: reload
      expect:
          renders:
              g: { xMin: -20, xMax: 20, yMin: -20, yMax: 20 }
          references:
              - { ref: $g.xMin, value: -20 }
```

```yaml case
name: navigating replaces the bounds written, and a reload keeps them
doenetML: <graph name="g" xMin="-4" xMax="4" yMin="-3" yMax="3"/>
expect:
    renders:
        g: { xMin: -4, xMax: 4, yMin: -3, yMax: 3 }
steps:
    - do: navigate
      name: g
      to: [0, 8, -3, 3]
      expect:
          renders:
              g: { xMin: 0, xMax: 8, yMin: -3, yMax: 3 }
    - do: reload
      expect:
          renders:
              g: { xMin: 0, xMax: 8, yMin: -3, yMax: 3 }
          references:
              - { ref: $g.xMin, value: 0 }
              - { ref: $g.xMax, value: 8 }
```

```yaml case
name: a bound written as one reference passes the change to what it references
principle: ATTRIBUTES-2.2
doenetML: <number name="n">-4</number><graph name="g" xMin="$n"/>
expect:
    shows: "-4 [graph]"
steps:
    - do: navigate
      name: g
      to: [-2, 12, -10, 10]
      expect:
          shows: "-2 [graph]"
          renders:
              g: { xMin: -2, xMax: 12 }
    - do: reload
      expect:
          shows: "-2 [graph]"
          renders:
              g: { xMin: -2, xMax: 12 }
```

```yaml case
name: a bound written as an expression passes the change back through it
principle: ATTRIBUTES-2.3
doenetML: <number name="n">-4</number><graph name="g" xMin="$n+1"/>
expect:
    shows: "-4 [graph]"
    renders:
        g: { xMin: -3 }
steps:
    - do: navigate
      name: g
      to: [-2, 10, -10, 10]
      expect:
          shows: "-3 [graph]"
          renders:
              g: { xMin: -2, xMax: 10 }
```

```yaml case
name: a fixed value refuses its bound, and the other bounds still change
principle: INHERITANCE-1.1
doenetML: <number name="n" fixed>-4</number><graph name="g" xMin="$n"/>
expect:
    shows: "-4 [graph]"
    renders:
        g: { xMin: -4, xMax: 10, yMin: -10, yMax: 10 }
steps:
    - do: navigate
      name: g
      to: [-2, 12, -5, 5]
      expect:
          shows: "-4 [graph]"
          renders:
              g: { xMin: -4, xMax: 12, yMin: -5, yMax: 5 }
```

```yaml case
name: a graph and its extend show the same region, and navigating either navigates both
principle: REFERENCES-2.3
doenetML: <graph name="g" xMin="-4"/><graph name="g2" extend="$g"/>
expect:
    renders:
        g2: { xMin: -4, xMax: 10 }
steps:
    - do: navigate
      name: g2
      to: [-6, 6, -7, 7]
      expect:
          renders:
              g: { xMin: -6, xMax: 6, yMin: -7, yMax: 7 }
              g2: { xMin: -6, xMax: 6, yMin: -7, yMax: 7 }
    - do: navigate
      name: g
      to: [1, 2, 3, 4]
      expect:
          renders:
              g: { xMin: 1, xMax: 2, yMin: 3, yMax: 4 }
              g2: { xMin: 1, xMax: 2, yMin: 3, yMax: 4 }
```

### graph.fix-axes: `fixAxes` holds the bounds; `fixed` holds them and everything in the graph

**Statement.** A graph with `fixAxes` can't be panned or zoomed: a reader's navigation is refused,
and it is drawn with no navigation bar. `fixAxes` holds only the bounds: the objects in the graph
can still be dragged. A `fixed` graph refuses every change (INHERITANCE-1.1), so it has `fixAxes`
too, and the objects in it are fixed as well (INHERITANCE-1.5). `fixAxes` is a property of the graph
(PROPERTIES-2.1), true for a fixed graph: `fixAxes="false"` on a fixed graph is ignored, with a
warning at it (DIAGNOSTICS-2.8). An extend or a copy of a graph with `fixAxes` has it too
(REFERENCES-1.5, INHERITANCE-1.7). `fixAxes` refuses a change to a bound or a scale through an input
bound to it (`xMin`, `xMax`, `yMin`, `yMax`, `xScale`, `yScale`): the input snaps back. Such an
input can never write, so with `fixAxes` written it is a warning at the input (INTERACTION-1.1), as
decided on #3250; it isn't an error, and the input still shows the value. When `fixAxes` comes from
a value that can change, it is an info at the input, at load (DIAGNOSTICS-2.9). An input that is
itself `disabled` or `fixed`, written on it or inherited, gets neither (INTERACTION-1.1).

```yaml case
name: a graph with fixAxes refuses a pan, and a graph without it pans
doenetML: <graph name="g" fixAxes/><graph name="free"/>
expect:
    renders:
        g: { navigable: false, navigationBar: false }
        free: { navigable: true, navigationBar: true }
steps:
    - do: navigate
      name: g
      to: [-5, 15, -8, 12]
      expect:
          renders:
              g: { xMin: -10, xMax: 10, yMin: -10, yMax: 10 }
    - do: navigate
      name: free
      to: [-5, 15, -8, 12]
      expect:
          renders:
              g: { xMin: -10, xMax: 10, yMin: -10, yMax: 10 }
              free: { xMin: -5, xMax: 15, yMin: -8, yMax: 12 }
    - do: reload
      expect:
          renders:
              g: { xMin: -10, xMax: 10, yMin: -10, yMax: 10, navigable: false }
              free: { xMin: -5, xMax: 15, yMin: -8, yMax: 12 }
```

```yaml case
name: a fixed graph refuses a pan
principle: INHERITANCE-1.1
doenetML: <graph name="g" fixed/><graph name="free"/>
expect:
    renders:
        g: { navigable: false, navigationBar: false }
steps:
    - do: navigate
      name: g
      to: [0, 4, 0, 4]
      expect:
          renders:
              g: { xMin: -10, xMax: 10, yMin: -10, yMax: 10 }
    - do: navigate
      name: free
      to: [0, 4, 0, 4]
      expect:
          renders:
              free: { xMin: 0, xMax: 4, yMin: 0, yMax: 4 }
```

```yaml case
name: fixAxes holds the bounds, not the objects in the graph
doenetML: <graph name="g" fixAxes><point name="P">(1,2)</point></graph>
expect:
    renders:
        P: { coords: [1, 2], movable: true }
steps:
    - do: drag
      name: P
      to: [3, -4]
      expect:
          renders:
              P: { coords: [3, -4], movable: true }
              g: { navigable: false }
```

```yaml case
name: the objects in a fixed graph are fixed
principle: INHERITANCE-1.5
doenetML: |
    <graph name="g" fixed><point name="P">(1,2)</point></graph>
    <graph><point name="free">(1,2)</point></graph>
expect:
    renders:
        P: { movable: false }
steps:
    - do: drag
      name: P
      to: [3, -4]
      expect:
          renders:
              P: { coords: [1, 2] }
    - do: drag
      name: free
      to: [3, -4]
      expect:
          renders:
              free: { coords: [3, -4] }
```

```yaml case
name: fixAxes is a property, true for a fixed graph
principle: PROPERTIES-2.1
doenetML: <graph name="g1"/><graph name="g2" fixAxes/><graph name="g3" fixed/>
expect:
    references:
        - { ref: $g1.fixAxes, value: false }
        - { ref: $g2.fixAxes, value: true }
        - { ref: $g3.fixAxes, value: true }
        - { ref: $g3.fixed, value: true }
```

```yaml case
name: an extend of a graph with fixAxes has fixAxes
principle: REFERENCES-1.5
doenetML: <graph name="g" fixAxes/><graph name="g2" extend="$g"/><graph name="free"/>
expect:
    renders:
        g2: { navigable: false, navigationBar: false }
    references:
        - { ref: $g2.fixAxes, value: true }
steps:
    - do: navigate
      name: g2
      to: [0, 4, 0, 4]
      expect:
          renders:
              g2: { xMin: -10, xMax: 10, yMin: -10, yMax: 10 }
    - do: navigate
      name: free
      to: [0, 4, 0, 4]
      expect:
          renders:
              free: { xMin: 0, xMax: 4, yMin: 0, yMax: 4 }
```

```yaml case
name: a copy of a graph with fixAxes has fixAxes
principle: INHERITANCE-1.7
doenetML: <graph name="g" fixAxes/><graph name="g3" copy="$g"/><graph name="free"/>
expect:
    renders:
        g3: { navigable: false }
steps:
    - do: navigate
      name: g3
      to: [0, 4, 0, 4]
      expect:
          renders:
              g3: { xMin: -10, xMax: 10, yMin: -10, yMax: 10 }
    - do: navigate
      name: free
      to: [0, 4, 0, 4]
      expect:
          renders:
              free: { xMin: 0, xMax: 4, yMin: 0, yMax: 4 }
```

```yaml case
name: fixAxes="false" on a fixed graph is ignored, with a warning
principle: DIAGNOSTICS-2.8
doenetML: <graph name="g" fixed fixAxes="false"/><graph name="free"/>
expect:
    renders:
        g: { navigable: false, navigationBar: false }
    references:
        - { ref: $g.fixAxes, value: true }
    diagnostics:
        - { level: warning, marks: 'fixAxes="false"' }
steps:
    - do: navigate
      name: g
      to: [0, 4, 0, 4]
      expect:
          renders:
              g: { xMin: -10, xMax: 10, yMin: -10, yMax: 10 }
    - do: navigate
      name: free
      to: [0, 4, 0, 4]
      expect:
          renders:
              free: { xMin: 0, xMax: 4, yMin: 0, yMax: 4 }
expectedFailures:
    js:
        ref: "#4080"
        reason: "no warning"
        fails:
            - 'no warning at "fixAxes=\"false\""'
```

```yaml case
name: an input bound to a bound or a scale of a graph with fixAxes is refused, with a warning at it
principle: INTERACTION-1.1
doenetML: |
    <graph name="g" fixAxes/><graph name="free"/>
    <mathInput name="mi" bindValueTo="$g.yMin"/>
    <mathInput name="mx" bindValueTo="$g.xScale"/>
    <mathInput name="my" bindValueTo="$g.yScale"/>
    <mathInput name="mf" bindValueTo="$free.yMin"/>
expect:
    showsOf:
        - { name: mi, shows: "[-10]" }
        - { name: mx, shows: "[20]" }
        - { name: my, shows: "[20]" }
    diagnostics:
        - { level: warning, marks: '<mathInput name="mi" bindValueTo="$g.yMin"/>' }
        - { level: warning, marks: '<mathInput name="mx" bindValueTo="$g.xScale"/>' }
        - { level: warning, marks: '<mathInput name="my" bindValueTo="$g.yScale"/>' }
steps:
    - do: typeMath
      name: mi
      value: "-4"
      expect:
          showsOf:
              - { name: mi, shows: "[-10]" }
          renders:
              g: { xMin: -10, xMax: 10, yMin: -10, yMax: 10 }
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi" bindValueTo="$g.yMin"/>' }
              - { level: warning, marks: '<mathInput name="mx" bindValueTo="$g.xScale"/>' }
              - { level: warning, marks: '<mathInput name="my" bindValueTo="$g.yScale"/>' }
    - do: typeMath
      name: mx
      value: "10"
      expect:
          showsOf:
              - { name: mx, shows: "[20]" }
          renders:
              g: { xMin: -10, xMax: 10, yMin: -10, yMax: 10 }
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi" bindValueTo="$g.yMin"/>' }
              - { level: warning, marks: '<mathInput name="mx" bindValueTo="$g.xScale"/>' }
              - { level: warning, marks: '<mathInput name="my" bindValueTo="$g.yScale"/>' }
    - do: typeMath
      name: my
      value: "30"
      expect:
          showsOf:
              - { name: my, shows: "[20]" }
          renders:
              g: { xMin: -10, xMax: 10, yMin: -10, yMax: 10 }
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi" bindValueTo="$g.yMin"/>' }
              - { level: warning, marks: '<mathInput name="mx" bindValueTo="$g.xScale"/>' }
              - { level: warning, marks: '<mathInput name="my" bindValueTo="$g.yScale"/>' }
    - do: typeMath
      name: mf
      value: "-4"
      expect:
          renders:
              free: { yMin: -4, yMax: 10 }
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi" bindValueTo="$g.yMin"/>' }
              - { level: warning, marks: '<mathInput name="mx" bindValueTo="$g.xScale"/>' }
              - { level: warning, marks: '<mathInput name="my" bindValueTo="$g.yScale"/>' }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at a binding that can never write"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\" bindValueTo=\"$g.yMin\"/>"'
            - 'after the load: no warning at "<mathInput name=\"mx\" bindValueTo=\"$g.xScale\"/>"'
            - 'after the load: no warning at "<mathInput name=\"my\" bindValueTo=\"$g.yScale\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$g.yMin\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mx\" bindValueTo=\"$g.xScale\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"my\" bindValueTo=\"$g.yScale\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$g.yMin\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mx\" bindValueTo=\"$g.xScale\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"my\" bindValueTo=\"$g.yScale\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$g.yMin\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mx\" bindValueTo=\"$g.xScale\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"my\" bindValueTo=\"$g.yScale\"/>"'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$g.yMin\"/>"'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"mx\" bindValueTo=\"$g.xScale\"/>"'
            - 'after step 4 (typeMath): no warning at "<mathInput name=\"my\" bindValueTo=\"$g.yScale\"/>"'
```

```yaml case
name: with fixAxes from an input, an input bound to a bound or a scale is an info at load, whatever fixAxes is
principle: DIAGNOSTICS-2.2
doenetML: |
    <booleanInput name="b" prefill="true"/>
    <graph name="g" fixAxes="$b"/>
    <mathInput name="mi" bindValueTo="$g.xMin"/>
    <mathInput name="ms" bindValueTo="$g.yScale"/>
expect:
    renders:
        g: { navigable: false }
    diagnostics:
        - { level: info, marks: '<mathInput name="mi" bindValueTo="$g.xMin"/>' }
        - { level: info, marks: '<mathInput name="ms" bindValueTo="$g.yScale"/>' }
steps:
    - do: typeMath
      name: mi
      value: "-4"
      expect:
          showsOf:
              - { name: mi, shows: "[-10]" }
          renders:
              g: { xMin: -10 }
    - do: setBoolean
      name: b
      value: false
      expect:
          renders:
              g: { navigable: true }
    - do: typeMath
      name: mi
      value: "-4"
      expect:
          showsOf:
              - { name: mi, shows: "[-4]" }
          renders:
              g: { xMin: -4 }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no info at a binding that can't write while fixAxes is true"
        fails:
            - 'no info at "<mathInput name=\"mi\" bindValueTo=\"$g.xMin\"/>"'
            - 'no info at "<mathInput name=\"ms\" bindValueTo=\"$g.yScale\"/>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<mathInput name=\"mi\" bindValueTo=\"$g.xMin\"/>"'
            - 'no info at "<mathInput name=\"ms\" bindValueTo=\"$g.yScale\"/>"'
```

```yaml case
name: an input that is itself disabled or fixed, bound to a bound or a scale of a graph with fixAxes, gets no warning
principle: INTERACTION-1.1
doenetML: |
    <graph name="g" fixAxes/>
    <mathInput name="md" bindValueTo="$g.yMin" disabled/>
    <mathInput name="mx" bindValueTo="$g.xScale" fixed/>
    <section fixed><mathInput name="mn" bindValueTo="$g.xMax"/></section>
expect:
    showsOf:
        - { name: md, shows: "[-10]" }
        - { name: mx, shows: "[20]" }
        - { name: mn, shows: "[10]" }
```

## Changes through an input

### graph.bound-input: a reader's change to a bound, a scale, a display setting or an axis label is kept; the layout isn't changed

**Statement.** Through an input bound to it (`bindValueTo`), a reader can change a graph's bounds,
its `xScale` and `yScale` (the range keeps its center), its on/off display settings
(`displayXAxis`, `displayYAxis`, `displayXAxisTicks`, `displayYAxisTicks`,
`displayXAxisTickLabels`, `displayYAxisTickLabels`, `showBorder`, `showNavigation` and `fixAxes`)
and its axis labels (`xLabel`, `yLabel`). The change replaces what is written as plain text, or
not written, the graph is drawn with it, and it is kept on reload (ATTRIBUTES-2.1,
PROPERTIES-1.2). An `<updateValue>` aimed at one of them changes it as the input does
(ACTIONS-1.2). A value the setting can't take (a bound that isn't a number, a scale that isn't a
positive finite number, such as `-2` or `∞`) is refused, and the input snaps back
(INTERACTION-1.1). The graph's layout, its `size`, `width` and `aspectRatio`, isn't changed by a
reader: a change to it through a bound input is refused (ATTRIBUTES-2.1's exception, as decided on
#3250).

```yaml case
name: a bound and a scale changed through inputs, kept on reload
doenetML: |
    <graph name="g" xMin="2" xMax="8"/>
    <mathInput name="mi" bindValueTo="$g.yMin"/>
    <mathInput name="ms" bindValueTo="$g.xScale"/>
expect:
    renders:
        g: { xMin: 2, xMax: 8, yMin: -10, yMax: 10 }
steps:
    - do: typeMath
      name: mi
      value: "-4"
      expect:
          renders:
              g: { yMin: -4, yMax: 10 }
          references:
              - { ref: $g.yMin, value: -4 }
              - { ref: $g.yScale, value: 14 }
    - do: typeMath
      name: ms
      value: "10"
      expect:
          renders:
              g: { xMin: 0, xMax: 10 }
          references:
              - { ref: $g.xScale, value: 10 }
    - do: reload
      expect:
          renders:
              g: { xMin: 0, xMax: 10, yMin: -4, yMax: 10 }
```

```yaml case
name: a bound that isn't a number and a scale that isn't positive are refused
principle: INTERACTION-1.1
doenetML: |
    <graph name="g" xMin="-4"/>
    <mathInput name="mi" bindValueTo="$g.xMin"/>
    <mathInput name="ms" bindValueTo="$g.yScale"/>
    <mathInput name="free" bindValueTo="$g.yMax"/>
    <p name="p">$g.xMin $g.yScale</p>
expect:
    showsOf:
        - { name: p, shows: "-4 20" }
steps:
    - do: typeMath
      name: mi
      value: x
      expect:
          showsOf:
              - { name: mi, shows: "[-4]" }
              - { name: p, shows: "-4 20" }
          renders:
              g: { xMin: -4 }
    - do: typeMath
      name: ms
      value: "-2"
      expect:
          showsOf:
              - { name: ms, shows: "[20]" }
              - { name: p, shows: "-4 20" }
          renders:
              g: { yMin: -10, yMax: 10 }
    - do: typeMath
      name: free
      value: "5"
      expect:
          showsOf:
              - { name: p, shows: "-4 15" }
          renders:
              g: { yMin: -10, yMax: 5 }
expectedFailures:
    js:
        ref: "#4075"
        reason: "x typed into the input bound to xMin makes it NaN"
        fails:
            - "after step 1 (typeMath): mi shows"
            - "after step 1 (typeMath): p shows"
            - "after step 1 (typeMath): renders g: xMin"
            - "after step 2 (typeMath): p shows"
            - "after step 3 (typeMath): p shows"
```

```yaml case
name: a scale that isn't finite is refused
principle: INTERACTION-1.1
doenetML: |
    <graph name="g" xMin="2" xMax="8"/>
    <mathInput name="ms" bindValueTo="$g.xScale"/>
    <mathInput name="free" bindValueTo="$g.yScale"/>
expect:
    renders:
        g: { xMin: 2, xMax: 8 }
steps:
    - do: typeMath
      name: ms
      value: \infty
      expect:
          showsOf:
              - { name: ms, shows: "[6]" }
          renders:
              g: { xMin: 2, xMax: 8 }
          references:
              - { ref: $g.xScale, value: 6 }
    - do: typeMath
      name: free
      value: "10"
      expect:
          renders:
              g: { yMin: -5, yMax: 5 }
```

```yaml case
name: the display settings changed through inputs, kept on reload
doenetML: |
    <graph name="g"/><graph name="free"/>
    <booleanInput name="bx" bindValueTo="$g.displayXAxis"/>
    <booleanInput name="by" bindValueTo="$g.displayYAxis"/>
    <booleanInput name="blx" bindValueTo="$g.displayXAxisTickLabels"/>
    <booleanInput name="bly" bindValueTo="$g.displayYAxisTickLabels"/>
    <booleanInput name="btx" bindValueTo="$g.displayXAxisTicks"/>
    <booleanInput name="bty" bindValueTo="$g.displayYAxisTicks"/>
    <booleanInput name="bb" bindValueTo="$g.showBorder"/>
    <booleanInput name="bn" bindValueTo="$g.showNavigation"/>
    <booleanInput name="bf" bindValueTo="$free.fixAxes"/>
expect:
    renders:
        g: { xAxis: true, yAxis: true, xTicks: true, yTicks: true, xTickLabels: true, yTickLabels: true, border: true, navigationBar: true }
        free: { navigable: true }
steps:
    - do: setBoolean
      name: bx
      value: false
      expect:
          renders:
              g: { xAxis: false, yAxis: true }
    - do: setBoolean
      name: by
      value: false
      expect:
          renders:
              g: { yAxis: false }
    - do: setBoolean
      name: blx
      value: false
      expect:
          renders:
              g: { xTickLabels: false, xTicks: true }
    - do: setBoolean
      name: bly
      value: false
      expect:
          renders:
              g: { yTickLabels: false, yTicks: true }
    - do: setBoolean
      name: btx
      value: false
      expect:
          renders:
              g: { xTicks: false }
    - do: setBoolean
      name: bty
      value: false
      expect:
          renders:
              g: { yTicks: false }
    - do: setBoolean
      name: bb
      value: false
      expect:
          renders:
              g: { border: false }
    - do: setBoolean
      name: bn
      value: false
      expect:
          renders:
              g: { navigationBar: false, navigable: true }
    - do: setBoolean
      name: bf
      value: true
      expect:
          renders:
              free: { navigable: false, navigationBar: false }
          references:
              - { ref: $free.fixAxes, value: true }
    - do: navigate
      name: free
      to: [0, 4, 0, 4]
      expect:
          renders:
              free: { xMin: -10, xMax: 10, yMin: -10, yMax: 10 }
    - do: reload
      expect:
          renders:
              g: { xAxis: false, yAxis: false, xTicks: false, yTicks: false, xTickLabels: false, yTickLabels: false, border: false, navigationBar: false }
              free: { navigable: false }
          references:
              - { ref: $g.displayXAxis, value: false }
              - { ref: $g.showBorder, value: false }
expectedFailures:
    js:
        ref: "#4075"
        reason: "the tick labels and fixAxes refuse the change"
        fails:
            - "after step 3 (setBoolean): renders g: xTickLabels"
            - "after step 4 (setBoolean): renders g: yTickLabels"
            - "after step 9 (setBoolean): renders free: navigable"
            - "after step 9 (setBoolean): renders free: navigationBar"
            - "after step 9 (setBoolean): $free.fixAxes is"
            - "after step 10 (navigate): renders free: xMin"
            - "after step 10 (navigate): renders free: xMax"
            - "after step 10 (navigate): renders free: yMin"
            - "after step 10 (navigate): renders free: yMax"
            - "after step 11 (reload): renders free: navigable"
```

```yaml case
name: the axis labels changed through inputs, kept on reload
doenetML: |
    <graph name="g"><xLabel>x</xLabel></graph>
    <textInput name="tx" bindValueTo="$g.xLabel"/>
    <textInput name="ty" bindValueTo="$g.yLabel"/>
expect:
    renders:
        g: { xLabel: x, yLabel: "" }
steps:
    - do: typeText
      name: tx
      value: time
      expect:
          renders:
              g: { xLabel: time }
          references:
              - { ref: $g.xLabel, value: time }
    - do: typeText
      name: ty
      value: height
      expect:
          renders:
              g: { yLabel: height }
          references:
              - { ref: $g.yLabel, value: height }
    - do: reload
      expect:
          renders:
              g: { xLabel: time, yLabel: height }
```

```yaml case
name: an updateValue changes the axis labels as an input does, kept on reload
principle: ACTIONS-1.2
doenetML: |
    <graph name="g"/>
    <updateValue name="uvx" target="$g.xLabel" type="text" newValue="s"><label>x-label</label></updateValue>
    <updateValue name="uvy" target="$g.yLabel" type="text" newValue="t"><label>y-label</label></updateValue>
expect:
    renders:
        g: { xLabel: "", yLabel: "" }
steps:
    - do: click
      name: uvx
      expect:
          renders:
              g: { xLabel: s, yLabel: "" }
          references:
              - { ref: $g.xLabel, value: s }
    - do: click
      name: uvy
      expect:
          renders:
              g: { xLabel: s, yLabel: t }
          references:
              - { ref: $g.yLabel, value: t }
    - do: reload
      expect:
          renders:
              g: { xLabel: s, yLabel: t }
```

```yaml case
name: the size and the aspect ratio aren't changed through an input
doenetML: |
    <graph name="g" xMin="-4"/>
    <textInput name="ts" bindValueTo="$g.size"/>
    <mathInput name="ma" bindValueTo="$g.aspectRatio"/>
    <mathInput name="free" bindValueTo="$g.xMin"/>
expect:
    renders:
        g: { width: 425px, aspectRatio: 1 }
steps:
    - do: typeText
      name: ts
      value: large
      expect:
          showsOf:
              - { name: ts, shows: "[medium]" }
          renders:
              g: { width: 425px }
          references:
              - { ref: $g.size, value: medium }
    - do: typeMath
      name: ma
      value: "2"
      expect:
          showsOf:
              - { name: ma, shows: "[1]" }
          renders:
              g: { aspectRatio: 1 }
          references:
              - { ref: $g.aspectRatio, value: 1 }
    - do: typeMath
      name: free
      value: "-8"
      expect:
          renders:
              g: { xMin: -8 }
    - do: reload
      expect:
          renders:
              g: { xMin: -8, width: 425px, aspectRatio: 1 }
```

```yaml case
name: a yScale changed on a range off center keeps its center, on the graph and through a graph in it, and a scale of 0 is refused
principle: graph.children
doenetML: |
    <graph name="g" yMin="-3" yMax="7"/><mathInput name="ys" bindValueTo="$g.yScale"/>
    <graph name="o" yMin="-5" yMax="3"><graph name="i"/></graph><mathInput name="yi" bindValueTo="$i.yScale"/><p name="p">$i.yMin $i.yMax $i.yScale</p>
expect: { renders: { g: { yMin: -3, yMax: 7 }, o: { yMin: -5, yMax: 3 } } }
steps:
    - { do: typeMath, name: ys, value: "20", expect: { renders: { g: { yMin: -8, yMax: 12 } } } }
    - { do: typeMath, name: ys, value: "0", expect: { showsOf: [{ name: ys, shows: "[20]" }], renders: { g: { yMin: -8, yMax: 12 } } } }
    - { do: typeMath, name: yi, value: "2", expect: { showsOf: [{ name: p, shows: "-2 0 2" }], renders: { o: { yMin: -2, yMax: 0 } } } }
```

## What is drawn around the objects

### graph.display: axes, ticks, tick labels, a border and a navigation bar are drawn unless turned off

**Statement.** A graph draws its x- and y-axes, each with tick marks and numbered ticks, a
border, and a navigation bar with zoom buttons, unless turned off: `displayXAxis` and
`displayYAxis` turn off an axis, `displayXAxisTicks` and `displayYAxisTicks` an axis's ticks,
`displayXAxisTickLabels` and `displayYAxisTickLabels` its numbers, `showBorder` the border and
`showNavigation` the navigation bar. An axis whose ticks are turned off has no tick labels unless
`displayXAxisTickLabels` (or `displayYAxisTickLabels`) is written. Each may come from a reference,
and follows it (ATTRIBUTES-1.2), and each is a property of the graph (PROPERTIES-2.1).

```yaml case
name: by default the axes, their ticks and tick labels, the border and the navigation bar are drawn
doenetML: <graph name="g"/>
expect:
    renders:
        g:
            xAxis: true
            yAxis: true
            xTicks: true
            yTicks: true
            xTickLabels: true
            yTickLabels: true
            border: true
            navigationBar: true
```

```yaml case
name: each turned off
doenetML: |
    <graph name="g1" displayXAxis="false" showBorder="false" showNavigation="false"/>
    <graph name="g2" displayYAxis="false"/>
expect:
    renders:
        g1: { xAxis: false, yAxis: true, border: false, navigationBar: false, navigable: true }
        g2: { xAxis: true, yAxis: false, border: true, navigationBar: true }
```

```yaml case
name: an axis with its ticks turned off has no tick labels, unless they are written
doenetML: |
    <graph name="g1" displayXAxisTicks="false"/>
    <graph name="g2" displayYAxisTicks="false" displayYAxisTickLabels="true"/>
    <graph name="g3" displayXAxisTickLabels="false"/>
expect:
    renders:
        g1: { xTicks: false, xTickLabels: false, yTicks: true, yTickLabels: true }
        g2: { yTicks: false, yTickLabels: true, xTicks: true, xTickLabels: true }
        g3: { xTicks: true, xTickLabels: false, yTickLabels: true }
```

```yaml case
name: settings from a reference follow it
principle: ATTRIBUTES-1.2
doenetML: |
    <booleanInput name="bi" prefill="true"/>
    <graph name="g" displayXAxis="$bi" displayYAxisTickLabels="$bi" showBorder="$bi" showNavigation="$bi"/>
expect:
    renders:
        g: { xAxis: true, yTickLabels: true, border: true, navigationBar: true }
steps:
    - do: setBoolean
      name: bi
      value: false
      expect:
          renders:
              g: { xAxis: false, yTickLabels: false, border: false, navigationBar: false }
```

```yaml case
name: each is a property of the graph
principle: PROPERTIES-2.1
doenetML: <graph name="g" displayYAxis="false" showBorder="false"/>
expect:
    references:
        - { ref: $g.displayXAxis, value: true }
        - { ref: $g.displayYAxis, value: false }
        - { ref: $g.displayXAxisTicks, value: true }
        - { ref: $g.displayXAxisTickLabels, value: true }
        - { ref: $g.showBorder, value: false }
        - { ref: $g.showNavigation, value: true }
```

```yaml case
name: ticks from a reference follow it, and so do tick labels not written; labels written follow their own reference
principle: ATTRIBUTES-1.2
doenetML: <booleanInput name="t" prefill="true"/><booleanInput name="l" prefill="true"/><graph name="g" displayXAxisTicks="$t" displayYAxisTicks="$t" displayXAxisTickLabels="$l" displayYAxis="$l"/>
expect: { renders: { g: { xTicks: true, yTicks: true, xTickLabels: true, yTickLabels: true, yAxis: true } } }
steps:
    - { do: setBoolean, name: t, value: false, expect: { renders: { g: { xTicks: false, yTicks: false, xTickLabels: true, yTickLabels: false } } } }
    - { do: setBoolean, name: t, value: true, expect: { renders: { g: { xTicks: true, yTicks: true, xTickLabels: true, yTickLabels: true } } } }
    - { do: setBoolean, name: l, value: false, expect: { renders: { g: { xTicks: true, xTickLabels: false, yTickLabels: true, yAxis: false } } } }
```

```yaml case
name: an axis turned off by an expression, and by an input in a language with its own word for true
principle: ATTRIBUTES-1.3
doenetML: |
    <document lang="es">
    <booleanInput name="b"/>
    <graph name="g" displayXAxis="$b" displayYAxis="not $b"/>
    </document>
expect:
    renders:
        g: { xAxis: false, yAxis: true }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          renders:
              g: { xAxis: true, yAxis: false }
```

### graph.half-axis: an axis can be drawn on only its positive or its negative side

**Statement.** `displayXAxis` and `displayYAxis` also take a word: `positiveOnly` draws only the
half of the axis from the origin toward the positive numbers, and `negativeOnly` only the half
toward the negative numbers. `full` is the same as `true` and `none` the same as `false`. The word
is read in any case. A reference is read by its type and followed, as in every attribute that takes
words, and `true` or `false` (ATTRIBUTES-1.2, ATTRIBUTES-1.4). The
property is still a boolean, whether any of the axis is drawn, so half of an axis is `true`. A
change that turns off an axis drawn in half replaces the word, so turned on again it is drawn in
full; one that turns on an axis already drawn in half leaves it so.

What the attribute can't use is read as if the attribute weren't written, so the whole axis is drawn:
another word written there (`foo`), an error at the attribute; an empty attribute, a warning at it
(ATTRIBUTES-1.1, DIAGNOSTICS-2.8); and a reference to a text that is none of the four words, to a
number or a point, or to an empty `<group>`, with the diagnostic ATTRIBUTES-1.4 gives. A choice input
that always holds one of the words gives no info (DIAGNOSTICS-2.9). `displayXAxis="$t = true"` tests a
text that says `true`.

```yaml case
name: half of an axis, and the words for all of it and none of it
doenetML: |
    <graph name="g1" displayXAxis="positiveOnly" displayYAxis="negativeOnly"/>
    <graph name="g2" displayXAxis="NegativeOnly" displayYAxis="positiveonly"/>
    <graph name="g3" displayXAxis="full" displayYAxis="none"/>
    <graph name="g4"/>
expect:
    renders:
        g1: { xAxis: true, xAxisPortion: positiveOnly, yAxis: true, yAxisPortion: negativeOnly }
        g2: { xAxis: true, xAxisPortion: negativeOnly, yAxis: true, yAxisPortion: positiveOnly }
        g3: { xAxis: true, xAxisPortion: full, yAxis: false }
        g4: { xAxis: true, xAxisPortion: full, yAxis: true, yAxisPortion: full }
    references:
        - { ref: $g1.displayXAxis, value: true }
        - { ref: $g1.displayYAxis, value: true }
        - { ref: $g3.displayXAxis, value: true }
        - { ref: $g3.displayYAxis, value: false }
expectedFailures:
    cells:
        ref: "#5630"
        reason: "`displayXAxis` and `displayYAxis` take only true and false"
        fails:
            - 'xAxisPortion is not sent'
            - 'yAxisPortion is not sent'
            - 'renders g3: yAxis'
            - '$g3.displayYAxis is'
            - 'unexpected error cells-bad-keyword'
```

```yaml case
name: a graph that extends or copies one has the half it has, unless it is written
doenetML: |
    <graph name="g" displayXAxis="positiveOnly"/>
    <graph name="e" extend="$g"/><graph name="c" copy="$g"/><graph name="w" extend="$g" displayXAxis="false"/>
expect:
    renders:
        e: { xAxis: true, xAxisPortion: positiveOnly }
        c: { xAxis: true, xAxisPortion: positiveOnly }
        w: { xAxis: false }
expectedFailures:
    cells:
        ref: "#5630"
        reason: "`displayXAxis` and `displayYAxis` take only true and false"
        fails:
            - 'xAxisPortion is not sent'
            - 'unexpected error cells-bad-keyword'
```

```yaml case
name: the half from a reference follows it, kept on reload
principle: ATTRIBUTES-1.2
doenetML: |
    <textInput name="t" prefill="positiveOnly"/>
    <graph name="g" displayXAxis="$t" displayYAxis="$t"/>
expect:
    renders:
        g: { xAxis: true, xAxisPortion: positiveOnly, yAxis: true, yAxisPortion: positiveOnly }
    diagnostics:
        - { level: info, marks: 'displayXAxis="$t"' }
        - { level: info, marks: 'displayYAxis="$t"' }
steps:
    - do: typeText
      name: t
      value: negativeOnly
      expect:
          renders:
              g: { xAxis: true, xAxisPortion: negativeOnly, yAxis: true, yAxisPortion: negativeOnly }
    - do: typeText
      name: t
      value: none
      expect:
          renders:
              g: { xAxis: false, yAxis: false }
    - do: typeText
      name: t
      value: full
      expect:
          renders:
              g: { xAxis: true, xAxisPortion: full, yAxis: true, yAxisPortion: full }
    - do: typeText
      name: t
      value: positiveOnly
      expect:
          renders:
              g: { xAxis: true, xAxisPortion: positiveOnly, yAxis: true, yAxisPortion: positiveOnly }
    - do: reload
      expect:
          renders:
              g: { xAxis: true, xAxisPortion: positiveOnly, yAxis: true, yAxisPortion: positiveOnly }
expectedFailures:
    cells:
        ref: "#5630"
        reason: "`displayXAxis` and `displayYAxis` take only true and false"
        fails:
            - "after the load: renders g: xAxis"
            - "after the load: renders g: xAxisPortion"
            - "after the load: renders g: yAxis"
            - "after the load: renders g: yAxisPortion"
            - 'no info at "displayXAxis=\"$t\""'
            - 'no info at "displayYAxis=\"$t\""'
            - 'unexpected warning doenet-w0203 at "$t"'
            - "after step 1 (typeText): renders g: xAxis"
            - "after step 1 (typeText): renders g: xAxisPortion"
            - "after step 1 (typeText): renders g: yAxis"
            - "after step 1 (typeText): renders g: yAxisPortion"
            - "after step 3 (typeText): renders g: xAxis"
            - "after step 3 (typeText): renders g: xAxisPortion"
            - "after step 3 (typeText): renders g: yAxis"
            - "after step 3 (typeText): renders g: yAxisPortion"
            - "after step 4 (typeText): renders g: xAxis"
            - "after step 4 (typeText): renders g: xAxisPortion"
            - "after step 4 (typeText): renders g: yAxis"
            - "after step 4 (typeText): renders g: yAxisPortion"
            - "after step 5 (reload): renders g: xAxis"
            - "after step 5 (reload): renders g: xAxisPortion"
            - "after step 5 (reload): renders g: yAxis"
            - "after step 5 (reload): renders g: yAxisPortion"
```

```yaml case
name: the half chosen in a choice input
principle: ATTRIBUTES-1.2
doenetML: |
    <choiceInput name="ci" preselectChoice="1"><choice>full</choice><choice>none</choice><choice>positiveOnly</choice><choice>negativeOnly</choice></choiceInput>
    <graph name="g" displayYAxis="$ci"/>
expect:
    renders:
        g: { yAxis: true, yAxisPortion: full }
steps:
    - do: choose
      name: ci
      text: positiveOnly
      expect:
          renders:
              g: { yAxis: true, yAxisPortion: positiveOnly }
    - do: choose
      name: ci
      text: negativeOnly
      expect:
          renders:
              g: { yAxis: true, yAxisPortion: negativeOnly }
    - do: choose
      name: ci
      text: none
      expect:
          renders:
              g: { yAxis: false }
expectedFailures:
    cells:
        ref: "#5630"
        reason: "`displayXAxis` and `displayYAxis` take only true and false"
        fails:
            - 'renders g: yAxis is'
            - 'yAxisPortion is not sent'
            - 'unexpected warning doenet-w0203'
```

```yaml case
name: another word written is an error at the attribute, and an empty attribute a warning; the axis is drawn
principle: [ATTRIBUTES-1.1, DIAGNOSTICS-2.8]
doenetML: |
    <graph name="g1" displayXAxis="foo"/>
    <graph name="g2" displayYAxis=""/>
    <graph name="g3" displayXAxis=" "/>
expect:
    shows: "[graph] ⟦⟧ [graph] [graph]"
    renders:
        g1: { xAxis: true, yAxis: true }
        g2: { xAxis: true, yAxis: true }
        g3: { xAxis: true, yAxis: true }
    diagnostics:
        - { level: error, marks: 'displayXAxis="foo"' }
        - { level: warning, marks: 'displayYAxis=""' }
        - { level: warning, marks: 'displayXAxis=" "' }
expectedFailures:
    js:
        ref: "#5654"
        reason: "no error or warning, and the axis isn't drawn"
        fails:
            - "after the load: shows"
            - "after the load: renders g1: xAxis"
            - "after the load: renders g2: yAxis"
            - "after the load: renders g3: xAxis"
            - 'after the load: no error at "displayXAxis=\"foo\""'
            - 'after the load: no warning at "displayYAxis=\"\""'
            - 'after the load: no warning at "displayXAxis=\" \""'
```

```yaml case
name: a reference to a text that is none of the words, true and false among them, is a warning, and the axis is drawn
principle: [ATTRIBUTES-1.4, DIAGNOSTICS-2.2]
doenetML: |
    <text name="w">foo</text><text name="t">true</text><text name="f">false</text><text name="e"></text>
    <graph name="g1" displayXAxis="$w"/>
    <graph name="g2" displayXAxis="$t"/>
    <graph name="g3" displayYAxis="$f"/>
    <graph name="g4" displayYAxis="$e"/>
    <graph name="g5" extend="$g1" displayYAxis="$w"/>
    <graph name="g6" displayXAxis="$t = true" displayYAxis="$f = true"/>
expect:
    renders:
        g1: { xAxis: true, xAxisPortion: full, yAxis: true }
        g2: { xAxis: true, xAxisPortion: full, yAxis: true }
        g3: { xAxis: true, yAxis: true, yAxisPortion: full }
        g4: { xAxis: true, yAxis: true, yAxisPortion: full }
        g5: { xAxis: true, xAxisPortion: full, yAxis: true, yAxisPortion: full }
        g6: { xAxis: true, yAxis: false }
    references:
        - { ref: $g1.displayXAxis, value: true }
        - { ref: $g3.displayYAxis, value: true }
    diagnostics:
        - { level: warning, marks: 'displayXAxis="$w"' }
        - { level: warning, marks: 'displayXAxis="$t"' }
        - { level: warning, marks: 'displayYAxis="$f"' }
        - { level: warning, marks: 'displayYAxis="$e"' }
        - { level: warning, marks: 'displayYAxis="$w"' }
expectedFailures:
    cells:
        ref: "#5630"
        reason: "`displayXAxis` and `displayYAxis` take only true and false"
        fails:
            - "after the load: renders g1: xAxis"
            - "after the load: renders g1: xAxisPortion"
            - "after the load: renders g2: xAxis"
            - "after the load: renders g2: xAxisPortion"
            - "after the load: renders g3: yAxis"
            - "after the load: renders g3: yAxisPortion"
            - "after the load: renders g4: yAxis"
            - "after the load: renders g4: yAxisPortion"
            - "after the load: renders g5: xAxis"
            - "after the load: renders g5: xAxisPortion"
            - "after the load: renders g5: yAxis"
            - "after the load: renders g5: yAxisPortion"
            - "after the load: $g1.displayXAxis is"
            - "after the load: $g3.displayYAxis is"
            - 'after the load: no warning at "displayXAxis=\"$w\""'
            - 'after the load: no warning at "displayXAxis=\"$t\""'
            - 'after the load: no warning at "displayYAxis=\"$f\""'
            - 'after the load: no warning at "displayYAxis=\"$e\""'
            - 'after the load: no warning at "displayYAxis=\"$w\""'
            - 'after the load: unexpected warning doenet-w0203 at "$w"'
            - 'after the load: unexpected warning doenet-w0203 at "$t"'
            - 'after the load: unexpected warning doenet-w0203 at "$f"'
            - 'after the load: unexpected warning doenet-w0203 at "$e"'
```

```yaml case
name: while a text input holds none of the words, the whole axis is drawn, with an info at load, through a reload
principle: [ATTRIBUTES-1.4, DIAGNOSTICS-2.9]
doenetML: |
    <textInput name="t"/>
    <graph name="g" displayXAxis="$t"/>
expect:
    renders:
        g: { xAxis: true, xAxisPortion: full }
    diagnostics:
        - { level: info, marks: 'displayXAxis="$t"' }
steps:
    - { do: typeText, name: t, value: none, expect: { renders: { g: { xAxis: false } } } }
    - { do: typeText, name: t, value: foo, expect: { renders: { g: { xAxis: true, xAxisPortion: full } } } }
    - { do: typeText, name: t, value: NegativeOnly, expect: { renders: { g: { xAxis: true, xAxisPortion: negativeOnly } } } }
    - { do: typeText, name: t, value: "false", expect: { renders: { g: { xAxis: true, xAxisPortion: full } } } }
    - { do: reload, expect: { renders: { g: { xAxis: true, xAxisPortion: full } } } }
expectedFailures:
    cells:
        ref: "#5630"
        reason: "`displayXAxis` and `displayYAxis` take only true and false"
        fails:
            - "after the load: renders g: xAxis"
            - "after the load: renders g: xAxisPortion"
            - 'no info at "displayXAxis=\"$t\""'
            - 'unexpected warning doenet-w0203 at "$t"'
            - "after step 2 (typeText): renders g: xAxis"
            - "after step 2 (typeText): renders g: xAxisPortion"
            - "after step 3 (typeText): renders g: xAxis"
            - "after step 3 (typeText): renders g: xAxisPortion"
            - "after step 4 (typeText): renders g: xAxis"
            - "after step 4 (typeText): renders g: xAxisPortion"
            - "after step 5 (reload): renders g: xAxis"
            - "after step 5 (reload): renders g: xAxisPortion"
```

```yaml case
name: a text a button changes, a choice input with nothing chosen or with another choice, and a case that holds another word are infos
principle: [DIAGNOSTICS-2.2, DIAGNOSTICS-2.9]
doenetML: |
    <text name="t">positiveOnly</text><updateValue name="u" target="$t" type="text" newValue="foo"/>
    <choiceInput name="c1"><choice>full</choice><choice>none</choice></choiceInput>
    <choiceInput name="c2" preselectChoice="2"><choice>foo</choice><choice>none</choice></choiceInput>
    <booleanInput name="b"/><conditionalContent name="cc"><case condition="$b"><text>foo</text></case><else><text>none</text></else></conditionalContent>
    <graph name="g" displayXAxis="$t"/>
    <graph name="g1" displayXAxis="$c1"/>
    <graph name="g2" displayXAxis="$c2"/>
    <graph name="g3" displayXAxis="$cc"/>
expect:
    renders:
        g: { xAxis: true, xAxisPortion: positiveOnly }
        g1: { xAxis: true, xAxisPortion: full }
        g2: { xAxis: false }
        g3: { xAxis: false }
    diagnostics:
        - { level: info, marks: 'displayXAxis="$t"' }
        - { level: info, marks: 'displayXAxis="$c1"' }
        - { level: info, marks: 'displayXAxis="$c2"' }
        - { level: info, marks: 'displayXAxis="$cc"' }
steps:
    - { do: click, name: u, expect: { renders: { g: { xAxis: true, xAxisPortion: full } } } }
    - { do: choose, name: c1, text: none, expect: { renders: { g1: { xAxis: false } } } }
    - { do: choose, name: c2, text: foo, expect: { renders: { g2: { xAxis: true, xAxisPortion: full } } } }
    - { do: setBoolean, name: b, value: true, expect: { renders: { g3: { xAxis: true, xAxisPortion: full } } } }
    - { do: reload, expect: { renders: { g: { xAxisPortion: full }, g1: { xAxis: false }, g2: { xAxis: true }, g3: { xAxis: true } } } }
expectedFailures:
    cells:
        ref: "#5630"
        reason: "`displayXAxis` and `displayYAxis` take only true and false"
        fails:
            - "after the load: renders g: xAxis"
            - "after the load: renders g: xAxisPortion"
            - "after the load: renders g1: xAxis"
            - "after the load: renders g1: xAxisPortion"
            - 'no info at "displayXAxis=\"$t\""'
            - 'no info at "displayXAxis=\"$c1\""'
            - 'no info at "displayXAxis=\"$c2\""'
            - 'no info at "displayXAxis=\"$cc\""'
            - 'unexpected warning doenet-w0203 at "$t"'
            - 'unexpected warning doenet-w0203 at "$c1"'
            - 'unexpected warning doenet-w0203 at "$c2"'
            - 'unexpected warning doenet-w0203 at "$cc"'
            - "after step 1 (click): renders g: xAxis"
            - "after step 1 (click): renders g: xAxisPortion"
            - "after step 3 (choose): renders g2: xAxis"
            - "after step 3 (choose): renders g2: xAxisPortion"
            - "after step 4 (setBoolean): renders g3: xAxis"
            - "after step 4 (setBoolean): renders g3: xAxisPortion"
            - "after step 5 (reload): renders g: xAxisPortion"
            - "after step 5 (reload): renders g2: xAxis"
            - "after step 5 (reload): renders g3: xAxis"
```

```yaml case
name: a choice input that always holds one of the words has no diagnostic, and one whose choices, or which is chosen, can change has an info at load
principle: [DIAGNOSTICS-2.2, DIAGNOSTICS-2.9]
doenetML: |
    <choiceInput name="c1" preselectChoice="1"><choice>positiveOnly</choice><choice>none</choice></choiceInput>
    <choiceInput name="c2"><choice>none</choice><choice preSelect>full</choice></choiceInput>
    <textInput name="t" prefill="none"/><choiceInput name="c3" preselectChoice="1"><choice>full</choice><choice>$t</choice></choiceInput>
    <textInput name="u" prefill="none"/><choiceInput name="c4" bindValueTo="$u"><choice>full</choice><choice>none</choice></choiceInput>
    <graph name="g1" displayXAxis="$c1"/>
    <graph name="g2" displayXAxis="$c2"/>
    <graph name="g3" displayXAxis="$c3"/>
    <graph name="g4" displayXAxis="$c4"/>
expect:
    renders:
        g1: { xAxis: true, xAxisPortion: positiveOnly }
        g2: { xAxis: true, xAxisPortion: full }
        g3: { xAxis: true, xAxisPortion: full }
        g4: { xAxis: false }
    diagnostics:
        - { level: info, marks: 'displayXAxis="$c3"' }
        - { level: info, marks: 'displayXAxis="$c4"' }
steps:
    - { do: choose, name: c1, text: none, expect: { renders: { g1: { xAxis: false } } } }
    - { do: typeText, name: t, value: foo, expect: { renders: { g3: { xAxis: true, xAxisPortion: full } } } }
    - { do: choose, name: c3, text: foo, expect: { renders: { g3: { xAxis: true, xAxisPortion: full } } } }
    - { do: typeText, name: u, value: foo, expect: { renders: { g4: { xAxis: true, xAxisPortion: full } } } }
expectedFailures:
    cells:
        ref: "#5630"
        reason: "`displayXAxis` and `displayYAxis` take only true and false"
        fails:
            - "after the load: renders g1: xAxis is"
            - "after the load: renders g1: xAxisPortion is"
            - "after the load: renders g2: xAxis is"
            - "after the load: renders g2: xAxisPortion is"
            - "after the load: renders g3: xAxis is"
            - "after the load: renders g3: xAxisPortion is"
            - 'no info at "displayXAxis=\"$c3\""'
            - 'no info at "displayXAxis=\"$c4\""'
            - 'unexpected warning doenet-w0203 at "$c1"'
            - 'unexpected warning doenet-w0203 at "$c2"'
            - 'unexpected warning doenet-w0203 at "$c3"'
            - 'unexpected warning doenet-w0203 at "$c4"'
            - "after step 2 (typeText): renders g3: xAxis is"
            - "after step 2 (typeText): renders g3: xAxisPortion is"
            - "after step 3 (choose): renders g3: xAxis is"
            - "after step 3 (choose): renders g3: xAxisPortion is"
            - "after step 4 (typeText): renders g4: xAxis is"
            - "after step 4 (typeText): renders g4: xAxisPortion is"
```

```yaml case
name: a word a case holds as plain text, by reference to the conditional, is read as a text is
principle: [CHOICES-1.8, DIAGNOSTICS-2.2]
doenetML: |
    <booleanInput name="b"/><conditionalContent name="cc" hide><case condition="$b">foo</case><else>negativeOnly</else></conditionalContent>
    <graph name="g" displayXAxis="$cc"/>
expect:
    renders:
        g: { xAxis: true, xAxisPortion: negativeOnly }
    diagnostics:
        - { level: info, marks: 'displayXAxis="$cc"' }
steps:
    - { do: setBoolean, name: b, value: true, expect: { renders: { g: { xAxis: true, xAxisPortion: full } } } }
expectedFailures:
    cells:
        ref: "#5628, #5630"
        reason: "a reference to a conditional whose cases hold plain text has no value there"
        fails:
            - "after the load: renders g: it is not drawn"
            - 'no info at "displayXAxis=\"$cc\""'
            - 'unexpected error cells-no-default-prop at "<graph name=\"g\" displayXAxis=\"$cc\"/>"'
            - "after step 1 (setBoolean): renders g: it is not drawn"
```

```yaml case
name: turned off and on again through an input, half of an axis is drawn in full
doenetML: |
    <graph name="g" displayXAxis="negativeOnly"/>
    <booleanInput name="b" bindValueTo="$g.displayXAxis"/>
expect:
    renders:
        g: { xAxis: true, xAxisPortion: negativeOnly }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          renders:
              g: { xAxis: true, xAxisPortion: negativeOnly }
    - do: setBoolean
      name: b
      value: false
      expect:
          renders:
              g: { xAxis: false }
    - do: setBoolean
      name: b
      value: true
      expect:
          renders:
              g: { xAxis: true, xAxisPortion: full }
    - do: reload
      expect:
          renders:
              g: { xAxis: true, xAxisPortion: full }
expectedFailures:
    cells:
        ref: "#5630"
        reason: "`displayXAxis` and `displayYAxis` take only true and false"
        fails:
            - 'xAxisPortion is not sent'
            - 'unexpected error cells-bad-keyword'
```

### graph.grid: `grid` draws grid lines, `medium` or `dense`, or at the spacings written

**Statement.** A graph draws no grid unless `grid` is written. `grid` with no value, or `true`, is
`medium`; `dense` is denser; `none` or `false` draws none. The keyword is read without case
(ATTRIBUTES-1.1). Two numbers, `grid="1 2"`, draw grid lines that far apart across and up; a
number may be any math (`pi/2`), and the two may be separated by a comma, as any list of two
(LISTS-1.6). A reference is read by its type, and followed: a boolean stands for `medium` or `none`, and
a text is one of the three words, so not `true`, `false` or two numbers (ATTRIBUTES-1.2,
ATTRIBUTES-1.4). A copy of a graph has its grid (INHERITANCE-1.7). A value written there that is
none of these (`foo`, one number, a spacing that isn't positive) is an error at the attribute, and
the graph is drawn with no grid, as if it weren't written (ATTRIBUTES-1.1, DIAGNOSTICS-2.8). A text
that is none of the words, or a spacing from a value that can't be used, is a warning at the attribute
when the value can't change (DIAGNOSTICS-2.2), and otherwise an info there, at load, and no grid is
drawn while the value can't be used (DIAGNOSTICS-2.9). An empty `grid=""` is read as not written, with a warning at it
(DIAGNOSTICS-2.8).

PreFigure (`renderer="prefigure"`) leaves out a grid whose spacing is too fine for the graph's
bounds. That is a warning at the attribute, or an info there, at load, when a value a reader can
change decides it (DIAGNOSTICS-2.2).

A graph has no property `grid`: `$g.grid` is an error (PROPERTIES-2.1's exception). The two kinds
of grid are different things: a named grid (`medium`, `dense`) rescales with the graph as it is
zoomed, while a numeric grid has fixed units, so one property can't describe both (as decided on
#3250).

```yaml case
name: no grid unless written
doenetML: <graph name="g"/>
expect:
    renders:
        g: { grid: none }
```

```yaml case
name: the keywords
doenetML: |
    <graph name="g1" grid/>
    <graph name="g2" grid="true"/>
    <graph name="g3" grid="medium"/>
    <graph name="g4" grid="dense"/>
    <graph name="g5" grid="Dense"/>
    <graph name="g6" grid="none"/>
    <graph name="g7" grid="false"/>
expect:
    renders:
        g1: { grid: medium }
        g2: { grid: medium }
        g3: { grid: medium }
        g4: { grid: dense }
        g5: { grid: dense }
        g6: { grid: none }
        g7: { grid: none }
```

```yaml case
name: two numbers are the spacings across and up
doenetML: |
    <graph name="g1" grid="1 2"/>
    <graph name="g2" grid="1 pi/2"/>
expect:
    renders:
        g1: { grid: [1, 2] }
        g2: { grid: [1, 1.5707963267948966] }
```

```yaml case
name: two numbers separated by a comma
principle: LISTS-1.6
doenetML: <graph name="g" grid="1,2"/>
expect:
    renders:
        g: { grid: [1, 2] }
```

```yaml case
name: a grid from references follows them
principle: ATTRIBUTES-1.2
doenetML: |
    <mathInput name="a" prefill="2"/><mathInput name="b" prefill="3"/>
    <textInput name="t" prefill="dense"/>
    <graph name="g1" grid="$a $b"/>
    <graph name="g2" grid="$t"/>
expect:
    renders:
        g1: { grid: [2, 3] }
        g2: { grid: dense }
    diagnostics:
        - { level: info, marks: 'grid="$a $b"' }
        - { level: info, marks: 'grid="$t"' }
steps:
    - do: typeMath
      name: a
      value: "5"
      expect:
          renders:
              g1: { grid: [5, 3] }
    - do: typeText
      name: t
      value: medium
      expect:
          renders:
              g2: { grid: medium }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "grid=\"$a $b\""'
            - 'no info at "grid=\"$t\""'
```

```yaml case
name: a copy of a graph has its grid
principle: INHERITANCE-1.7
doenetML: <graph name="g" grid="dense"/><graph name="g2" copy="$g"/><graph name="g3" extend="$g"/>
expect:
    renders:
        g2: { grid: dense }
        g3: { grid: dense }
```

```yaml case
name: a grid value it can't use is an error at the attribute, and no grid is drawn
principle: DIAGNOSTICS-2.8
doenetML: |
    <graph name="g1" grid="foo"/>
    <graph name="g2" grid="1"/>
    <graph name="g3" grid="0 1"/>
expect:
    shows: "[graph] ⟦⟧ [graph] ⟦⟧ [graph] ⟦⟧"
    renders:
        g1: { grid: none }
        g2: { grid: none }
        g3: { grid: none }
    diagnostics:
        - { level: error, marks: 'grid="foo"' }
        - { level: error, marks: 'grid="1"' }
        - { level: error, marks: 'grid="0 1"' }
expectedFailures:
    js:
        ref: "#3072"
        reason: "a warning at the whole graph, and no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "grid=\"foo\""'
            - 'after the load: no error at "grid=\"1\""'
            - 'after the load: no error at "grid=\"0 1\""'
            - 'after the load: unexpected warning doenet-w0119 at "<graph name=\"g1\" grid=\"foo\"/>"'
            - 'after the load: unexpected warning doenet-w0119 at "<graph name=\"g2\" grid=\"1\"/>"'
            - 'after the load: unexpected warning doenet-w0119 at "<graph name=\"g3\" grid=\"0 1\"/>"'
```

```yaml case
name: a grid from an input is an info at load, and no grid is drawn while it can't be used
principle: DIAGNOSTICS-2.2
doenetML: |
    <textInput name="t" prefill="dense"/>
    <graph name="g" grid="$t"/>
expect:
    renders:
        g: { grid: dense }
    diagnostics:
        - { level: info, marks: 'grid="$t"' }
steps:
    - do: typeText
      name: t
      value: bogus
      expect:
          renders:
              g: { grid: none }
    - do: typeText
      name: t
      value: medium
      expect:
          renders:
              g: { grid: medium }
expectedFailures:
    js:
        ref: "#3072"
        reason: "the info is at the whole graph"
        fails:
            - 'after step 1 (typeText): unexpected info doenet-w0119 at "<graph name=\"g\" grid=\"$t\"/>"'
            - 'no info at "grid=\"$t\""'
```

```yaml case
name: a grid written empty is read as not written, and one from a text that can't change and can't be used draws none, each with a warning at it
principle: [DIAGNOSTICS-2.2, DIAGNOSTICS-2.8]
doenetML: |
    <graph name="g1" grid=""/>
    <text name="t">foo</text><graph name="g2" grid="$t"/>
expect:
    renders:
        g1: { grid: none }
        g2: { grid: none }
    diagnostics:
        - { level: warning, marks: 'grid=""' }
        - { level: warning, marks: 'grid="$t"' }
expectedFailures:
    js:
        ref: "#3072"
        reason: "each warning is at the whole graph"
        fails:
            - 'after the load: no warning at "grid=\"\""'
            - 'after the load: no warning at "grid=\"$t\""'
            - 'after the load: unexpected warning doenet-w0119 at "<graph name=\"g1\" grid=\"\"/>"'
            - 'after the load: unexpected warning doenet-w0119 at "<graph name=\"g2\" grid=\"$t\"/>"'
    cells:
        ref: "#5656"
        reason: "an empty grid is a medium one, and there are no warnings"
        fails:
            - "after the load: renders g1: grid"
            - 'after the load: no warning at "grid=\"\""'
            - 'after the load: no warning at "grid=\"$t\""'
```

```yaml case
name: a grid from a boolean follows it in a document in another language
principle: ATTRIBUTES-1.2
doenetML: <document lang="es"><booleanInput name="b"/><graph name="g" grid="$b"/></document>
expect: { renders: { g: { grid: none } } }
steps:
    - { do: setBoolean, name: b, value: true, expect: { renders: { g: { grid: medium } } } }
expectedFailures:
    js:
        ref: "#5655"
        reason: "the boolean is read as the word for it in Spanish"
        fails:
            - 'unexpected info doenet-w0119 at "<graph name=\"g\" grid=\"$b\"/>"'
            - "after step 1 (setBoolean): renders g: grid"
```

```yaml case
name: a graph has no property grid
doenetML: <graph name="g" grid="dense"/><p>$g.grid</p>
expect:
    shows: "[graph] ⟦⟧"
    diagnostics:
        - { level: error, marks: "$g.grid" }
```

```yaml case
name: a grid of two spacings written as products, read from inputs, is an info at load, and no grid while they are empty or one isn't positive
principle: [ATTRIBUTES-1.3, LISTS-1.6, DIAGNOSTICS-2.2]
doenetML: |
    <mathInput name="a"/><mathInput name="b"/><number name="n">$b</number>
    <graph name="g" grid="$a $b"/><graph name="h" grid="2$a 3$n"/>
expect:
    renders: { g: { grid: none }, h: { grid: none } }
    diagnostics: [{ level: info, marks: grid="$a $b" }, { level: info, marks: grid="2$a 3$n" }]
steps:
    - do: typeMath
      name: a
      value: "3"
      expect:
          renders: { g: { grid: none }, h: { grid: none } }
    - { do: typeMath, name: b, value: "1.5", expect: { renders: { g: { grid: [3, 1.5] }, h: { grid: [6, 4.5] } } } }
    - do: typeMath
      name: a
      value: "-1"
      expect:
          renders: { g: { grid: none }, h: { grid: none } }
expectedFailures:
    js:
        ref: "#3072"
        reason: "the info is at the whole graph"
        fails:
            - 'no info at "grid=\"$a $b\""'
            - 'no info at "grid=\"2$a 3$n\""'
            - 'unexpected info doenet-w0119 at "<graph name=\"g\" grid=\"$a $b\"/>"'
            - 'unexpected info doenet-w0119 at "<graph name=\"h\" grid=\"2$a 3$n\"/>"'
```

```yaml case
name: a grid follows a boolean, or a text that is one of its words, not true, false or two numbers, and spaces stay inside a spacing beside a comma
principle: [ATTRIBUTES-1.4, LISTS-1.6]
doenetML: <booleanInput name="b"/><graph name="g" grid="$b"/><textInput name="t" prefill="true"/><graph name="h" grid="$t"/><graph name="k" grid="pi / 2, 1"/>
expect: { renders: { g: { grid: none }, h: { grid: none }, k: { grid: [1.5707963267948966, 1] } }, diagnostics: [{ level: info, marks: 'grid="$t"' }] }
steps:
    - { do: setBoolean, name: b, value: true, expect: { renders: { g: { grid: medium } } } }
    - { do: typeText, name: t, value: "medium", expect: { renders: { h: { grid: medium } } } }
    - { do: typeText, name: t, value: "false", expect: { renders: { h: { grid: none } } } }
    - { do: typeText, name: t, value: "1 2", expect: { renders: { h: { grid: none } } } }
    - { do: typeText, name: t, value: "dense", expect: { renders: { h: { grid: dense } } } }
    - { do: typeText, name: t, value: "none", expect: { renders: { h: { grid: none } } } }
expectedFailures:
    js:
        ref: "#5711, #3949"
        reason: "a text of true is read as true, and there is no info at load"
        fails:
            - "after the load: renders h: grid"
            - 'no info at "grid=\"$t\""'
            - 'after step 4 (typeText): unexpected info doenet-w0119 at "<graph name=\"h\" grid=\"$t\"/>"'
    cells:
        ref: "#5711"
        reason: "a text of true is read as true"
        fails:
            - "after the load: renders h: grid"
```

```yaml case
name: spaces around a grid's spacings don't count, and a grid from an empty text is an info
principle: [LISTS-1.6, DIAGNOSTICS-2.2]
doenetML: <graph name="g" grid="  2   3  "/><textInput name="t"/><graph name="h" grid="$t"/>
expect:
    renders: { g: { grid: [2, 3] }, h: { grid: none } }
    diagnostics: [{ level: info, marks: grid="$t" }]
steps:
    - { do: typeText, name: t, value: dense, expect: { renders: { h: { grid: dense } } } }
expectedFailures:
    js:
        ref: "#3072"
        reason: "the info is at the whole graph"
        fails:
            - 'after the load: unexpected info doenet-w0119 at "<graph name=\"h\" grid=\"$t\"/>"'
            - 'no info at "grid=\"$t\""'
```

```yaml case
principle: DIAGNOSTICS-2.2
name: a grid PreFigure leaves out for being too fine is a warning at it, or an info at load when a value a reader can change decides it
doenetML: |
    <graph renderer="prefigure" grid="0.000001 1"/><graph renderer="prefigure" grid="1 2"/>
    <mathInput name="a" prefill="0.000001"/><graph renderer="prefigure" grid="$a 1"/>
    <mathInput name="b" prefill="1"/><graph renderer="prefigure" grid="1 $b"/>
expect:
    diagnostics:
        - { level: warning, marks: 'grid="0.000001 1"' }
        - { level: info, marks: 'grid="$a 1"' }
        - { level: info, marks: 'grid="1 $b"' }
steps:
    - { do: typeMath, name: a, value: "1", expect: {} }
    - { do: typeMath, name: b, value: "0.000001", expect: {} }
expectedFailures:
    js:
        ref: "#5409, #3949"
        reason: "the warning and the info are at the graph, not at grid, and the info comes and goes with the value"
        fails:
            - 'no warning at "grid=\"0.000001 1\""'
            - 'no info at "grid=\"$a 1\""'
            - 'no info at "grid=\"1 $b\""'
            - 'unexpected warning doenet-w0118 at "<graph renderer=\"prefigure\" grid=\"0.000001 1\"/>"'
            - 'after the load: unexpected info doenet-w0118 at "<graph renderer=\"prefigure\" grid=\"$a 1\"/>"'
            - 'after step 2 (typeMath): unexpected info doenet-w0118 at "<graph renderer=\"prefigure\" grid=\"1 $b\"/>"'
    cells:
        ref: "#5409"
        reason: "no warning"
        fails:
            - 'no warning at "grid=\"0.000001 1\""'
```

## Size

### graph.size: a graph is drawn at one of five widths, `medium` unless written, and at its aspect ratio

**Statement.** A graph is drawn at one of five widths, its `size`: `tiny`, `small`, `medium` (the
default), `large` or `full`, 70, 255, 425, 595 or 850 pixels wide; the keyword is read without case
(ATTRIBUTES-1.1). A `width` written instead is drawn at the size nearest it, the smaller when it is halfway between
two, a percentage of the
width available as a percentage of `full`. Its height is its width over its `aspectRatio`, 1
unless written, a number above 0 or a fraction (`2/1`). `size` and `width` may come from a reference, and
follow it (ATTRIBUTES-1.2). With `size` written, a `width` is ignored, with a warning at it
(DIAGNOSTICS-2.8). A value it can't use (`size="bogus"`, `aspectRatio="x"`, `aspectRatio="-1"`) is an error at the
attribute, and the graph is drawn as if it weren't written (ATTRIBUTES-1.1, DIAGNOSTICS-2.8).
`size` and `aspectRatio` are properties of the graph (PROPERTIES-2.1), `size` the keyword it is
drawn at; `width` is the width it is drawn at, in its normal form (`255px`), as an input's width
is (as decided on #2995 and #3250).

```yaml case
name: medium and square by default
doenetML: <graph name="g"/>
expect:
    renders:
        g: { width: 425px, aspectRatio: 1 }
    references:
        - { ref: $g.size, value: medium }
        - { ref: $g.aspectRatio, value: 1 }
```

```yaml case
name: the five sizes
doenetML: |
    <graph name="g1" size="tiny"/>
    <graph name="g2" size="small"/>
    <graph name="g3" size="medium"/>
    <graph name="g4" size="Large"/>
    <graph name="g5" size="full"/>
expect:
    renders:
        g1: { width: 70px }
        g2: { width: 255px }
        g3: { width: 425px }
        g4: { width: 595px }
        g5: { width: 850px }
    references:
        - { ref: $g1.size, value: tiny }
        - { ref: $g4.size, value: large }
```

```yaml case
name: a width is drawn at the size nearest it
doenetML: |
    <graph name="g1" width="300px"/>
    <graph name="g2" width="300"/>
    <graph name="g3" width="400px"/>
    <graph name="g4" width="50%"/>
    <graph name="g5" width="6in"/>
    <graph name="g6" width="9999px"/>
expect:
    renders:
        g1: { width: 255px }
        g2: { width: 255px }
        g3: { width: 425px }
        g4: { width: 425px }
        g5: { width: 595px }
        g6: { width: 850px }
    references:
        - { ref: $g1.size, value: small }
        - { ref: $g4.size, value: medium }
        - { ref: $g5.size, value: large }
        - { ref: $g6.size, value: full }
```

```yaml case
name: an aspect ratio, a number or a fraction
doenetML: <graph name="g1" aspectRatio="2"/><graph name="g2" aspectRatio="1/2"/>
expect:
    renders:
        g1: { aspectRatio: 2 }
        g2: { aspectRatio: 0.5 }
    references:
        - { ref: $g1.aspectRatio, value: 2 }
        - { ref: $g2.aspectRatio, value: 0.5 }
```

```yaml case
name: a width and a size from a reference follow it
principle: ATTRIBUTES-1.2
doenetML: |
    <mathInput name="w" prefill="80"/>
    <textInput name="s" prefill="small"/>
    <graph name="g1" width="$w"/>
    <graph name="g2" size="$s"/>
expect:
    renders:
        g1: { width: 70px }
        g2: { width: 255px }
    references:
        - { ref: $g1.size, value: tiny }
        - { ref: $g2.size, value: small }
    diagnostics:
        - { level: info, marks: 'width="$w"' }
        - { level: info, marks: 'size="$s"' }
steps:
    - do: typeMath
      name: w
      value: "600"
      expect:
          renders:
              g1: { width: 595px }
          references:
              - { ref: $g1.size, value: large }
    - do: typeText
      name: s
      value: full
      expect:
          renders:
              g2: { width: 850px }
          references:
              - { ref: $g2.size, value: full }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "width=\"$w\""'
            - 'no info at "size=\"$s\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "width=\"$w\""'
            - 'no info at "size=\"$s\""'
```

```yaml case
name: width is the width the graph is drawn at, in its normal form
doenetML: |
    <graph name="g1"/>
    <graph name="g2" width="300px"/>
    <graph name="g3" size="large"/>
expect:
    references:
        - { ref: $g1.width, value: 425px }
        - { ref: $g2.width, value: 255px }
        - { ref: $g3.width, value: 595px }
expectedFailures:
    js:
        ref: "#4006"
        reason: "a size property shows nothing"
        fails:
            - "after the load: $g1.width is"
            - "after the load: $g2.width is"
            - "after the load: $g3.width is"
```

```yaml case
name: a width written with a size is ignored, with a warning
principle: DIAGNOSTICS-2.8
doenetML: <graph name="g" size="small" width="500px"/>
expect:
    renders:
        g: { width: 255px }
    references:
        - { ref: $g.size, value: small }
    diagnostics:
        - { level: warning, marks: 'width="500px"' }
expectedFailures:
    js:
        ref: "#4080"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "width=\"500px\""'
```

```yaml case
name: a size or an aspect ratio it can't read is an error at the attribute
principle: DIAGNOSTICS-2.8
doenetML: |
    <graph name="g1" size="bogus"/>
    <graph name="g2" aspectRatio="x"/>
expect:
    shows: "[graph] ⟦⟧ [graph] ⟦⟧"
    renders:
        g1: { width: 425px }
        g2: { aspectRatio: 1 }
    references:
        - { ref: $g1.size, value: medium }
        - { ref: $g2.aspectRatio, value: 1 }
    diagnostics:
        - { level: error, marks: 'size="bogus"' }
        - { level: error, marks: 'aspectRatio="x"' }
expectedFailures:
    js:
        ref: "#3072"
        reason: "an info at the whole graph for size, nothing for aspectRatio, and no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "size=\"bogus\""'
            - 'after the load: no error at "aspectRatio=\"x\""'
            - 'after the load: unexpected info doenet-i0048 at "<graph name=\"g1\" size=\"bogus\"/>"'
```

```yaml case
name: a width it can't read is an error at the attribute
principle: DIAGNOSTICS-2.8
doenetML: <graph name="g" width="bad"/>
expect:
    shows: "[graph] ⟦⟧"
    renders:
        g: { width: 425px }
    references:
        - { ref: $g.size, value: medium }
    diagnostics:
        - { level: error, marks: 'width="bad"' }
expectedFailures:
    js:
        ref: "#3072"
        reason: "a warning at the attribute, not an error, and no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "width=\"bad\""'
            - 'after the load: unexpected warning doenet-w0218 at "width=\"bad\""'
```

```yaml case
name: a width halfway between two sizes is drawn at the smaller
doenetML: <graph name="a" width="340px"/><graph name="b" width="510px"/>
expect: { renders: { a: { width: 255px }, b: { width: 425px } } }
```

```yaml case
name: an aspectRatio that isn't above 0 is an error at it, read as not written, and one from an input an info at load
principle: [DIAGNOSTICS-2.8, DIAGNOSTICS-2.9]
doenetML: |
    <mathInput name="a" prefill="2"/><graph name="g" aspectRatio="-1"/><graph name="z" aspectRatio="0"/><graph name="h" aspectRatio="$a"/>
expect:
    renders: { g: { aspectRatio: 1 }, z: { aspectRatio: 1 }, h: { aspectRatio: 2 } }
    diagnostics:
        - { level: error, marks: 'aspectRatio="-1"' }
        - { level: error, marks: 'aspectRatio="0"' }
        - { level: info, marks: 'aspectRatio="$a"' }
steps:
    - { do: typeMath, name: a, value: "-1", expect: { renders: { h: { aspectRatio: 1 } } } }
expectedFailures:
    js:
        ref: "#5234, #3949"
        reason: "no diagnostic, and the graph is drawn with that aspect ratio"
        fails:
            - 'after the load: renders g: aspectRatio'
            - 'after the load: renders z: aspectRatio'
            - 'no error at "aspectRatio=\"-1\""'
            - 'no error at "aspectRatio=\"0\""'
            - 'no info at "aspectRatio=\"$a\""'
            - 'after step 1 (typeMath): renders h: aspectRatio'
    cells:
        ref: "#5234, #5180"
        reason: "no diagnostic, and the graph is drawn with that aspect ratio"
        fails:
            - 'after the load: renders g: aspectRatio'
            - 'after the load: renders z: aspectRatio'
            - 'no error at "aspectRatio=\"-1\""'
            - 'no error at "aspectRatio=\"0\""'
            - 'no info at "aspectRatio=\"$a\""'
            - 'after step 1 (typeMath): renders h: aspectRatio'
```

### graph.identical-axis-scales: with `identicalAxisScales`, a unit is as long across as up

**Statement.** With `identicalAxisScales`, a unit across is drawn as long as a unit up: the
graph's aspect ratio is its `xScale` over its `yScale`. When `aspectRatio` is written too, the
bounds not written follow from it: with `xMin` and `xMax` written, the y range is centered where
it would be and as tall as the ratio says; with none written, x runs from −10 to 10. A range with one of its bounds written starts, or ends,
there, and is as long as it would be. With only the y range written, the x range is as long as the
ratio says. Without `aspectRatio`, a bound not written keeps its default, and the ratio follows the
bounds as they change. When a reader
navigates, or changes a scale through an input bound to it (which changes only that range, around
its center), the aspect ratio follows the new bounds unless `aspectRatio` is written. With
`aspectRatio` and all four bounds written, and the ratio not what the bounds give, the range too
short for the ratio is lengthened past its `xMax` (or `yMax`), keeping its `xMin` (or `yMin`): that
max is ignored, with a warning at it (DIAGNOSTICS-2.8). It is a property of the graph
(PROPERTIES-2.1).

```yaml case
name: the aspect ratio follows the bounds
doenetML: |
    <graph name="g1" identicalAxisScales/>
    <graph name="g2" identicalAxisScales xMin="-5" xMax="5"/>
    <graph name="g3" identicalAxisScales xMin="0" xMax="4" yMin="0" yMax="2"/>
expect:
    renders:
        g1: { xMin: -10, xMax: 10, yMin: -10, yMax: 10, aspectRatio: 1 }
        g2: { xMin: -5, xMax: 5, yMin: -10, yMax: 10, aspectRatio: 0.5 }
        g3: { xMin: 0, xMax: 4, yMin: 0, yMax: 2, aspectRatio: 2 }
```

```yaml case
name: with an aspect ratio written, the bounds not written follow from it
doenetML: |
    <graph name="g1" identicalAxisScales aspectRatio="2"/>
    <graph name="g2" identicalAxisScales aspectRatio="2" xMin="-5" xMax="5"/>
expect:
    renders:
        g1: { xMin: -10, xMax: 10, yMin: -5, yMax: 5, aspectRatio: 2 }
        g2: { xMin: -5, xMax: 5, yMin: -2.5, yMax: 2.5, aspectRatio: 2 }
```

```yaml case
name: with an aspect ratio from a reference, one bound or three written, the others follow from it
principle: ATTRIBUTES-1.2
doenetML: |
    <mathInput name="r" prefill="1"/>
    <graph name="g1" identicalAxisScales aspectRatio="$r" xMin="-5"/>
    <graph name="g2" identicalAxisScales aspectRatio="$r" xMin="-30" yMin="-20" yMax="40"/>
expect:
    renders:
        g1: { xMin: -5, xMax: 15, yMin: -10, yMax: 10, aspectRatio: 1 }
        g2: { xMin: -30, xMax: 30, yMin: -20, yMax: 40, aspectRatio: 1 }
    diagnostics:
        - { level: info, marks: 'aspectRatio="$r"' }
        - { level: info, marks: 'aspectRatio="$r"' }
steps:
    - do: typeMath
      name: r
      value: "2"
      expect:
          renders:
              g1: { xMin: -5, xMax: 15, yMin: -5, yMax: 5, aspectRatio: 2 }
              g2: { xMin: -30, xMax: 90, yMin: -20, yMax: 40, aspectRatio: 2 }
    - do: typeMath
      name: r
      value: "1/2"
      expect:
          renders:
              g1: { xMin: -5, xMax: 15, yMin: -20, yMax: 20, aspectRatio: 0.5 }
              g2: { xMin: -30, xMax: 0, yMin: -20, yMax: 40, aspectRatio: 0.5 }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "aspectRatio=\"$r\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "aspectRatio=\"$r\""'
```

```yaml case
name: with all four bounds written, the range too short for the ratio is lengthened, with a warning at its max
principle: DIAGNOSTICS-2.8
doenetML: |
    <graph name="g1" identicalAxisScales aspectRatio="2" xMin="0" xMax="10" yMin="0" yMax="10"/>
    <graph name="g2" identicalAxisScales aspectRatio="1/2" xMin="0" xMax="8" yMin="0" yMax="8"/>
expect:
    renders:
        g1: { xMin: 0, xMax: 20, yMin: 0, yMax: 10, aspectRatio: 2 }
        g2: { xMin: 0, xMax: 8, yMin: 0, yMax: 16, aspectRatio: 0.5 }
    references:
        - { ref: $g1.xMax, value: 20 }
        - { ref: $g2.yMax, value: 16 }
    diagnostics:
        - { level: warning, marks: 'xMax="10"' }
        - { level: warning, marks: 'yMax="8"' }
expectedFailures:
    js:
        ref: "#4080"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "xMax=\"10\""'
            - 'after the load: no warning at "yMax=\"8\""'
```

```yaml case
name: navigating changes the aspect ratio when it isn't written
doenetML: |
    <graph name="g" identicalAxisScales/>
    <graph name="g2" identicalAxisScales aspectRatio="2"/>
expect:
    renders:
        g: { aspectRatio: 1 }
        g2: { aspectRatio: 2 }
steps:
    - do: navigate
      name: g
      to: [0, 40, -10, 10]
      expect:
          renders:
              g: { xMin: 0, xMax: 40, yMin: -10, yMax: 10, aspectRatio: 2 }
    - do: navigate
      name: g2
      to: [0, 20, -5, 5]
      expect:
          renders:
              g2: { xMin: 0, xMax: 20, yMin: -5, yMax: 5, aspectRatio: 2 }
    - do: reload
      expect:
          renders:
              g: { xMin: 0, xMax: 40, aspectRatio: 2 }
              g2: { xMin: 0, xMax: 20, aspectRatio: 2 }
```

```yaml case
name: a scale changed through an input changes only its range, and the aspect ratio follows
doenetML: |
    <graph name="g" identicalAxisScales/>
    <mathInput name="xs" bindValueTo="$g.xScale"/>
    <mathInput name="ys" bindValueTo="$g.yScale"/>
expect:
    renders:
        g: { xMin: -10, xMax: 10, yMin: -10, yMax: 10, aspectRatio: 1 }
steps:
    - do: typeMath
      name: xs
      value: "10"
      expect:
          renders:
              g: { xMin: -5, xMax: 5, yMin: -10, yMax: 10, aspectRatio: 0.5 }
    - do: typeMath
      name: ys
      value: "8"
      expect:
          renders:
              g: { xMin: -5, xMax: 5, yMin: -4, yMax: 4, aspectRatio: 1.25 }
    - do: reload
      expect:
          renders:
              g: { xMin: -5, xMax: 5, yMin: -4, yMax: 4, aspectRatio: 1.25 }
```

```yaml case
name: identicalAxisScales is a property
principle: PROPERTIES-2.1
doenetML: <graph name="g1"/><graph name="g2" identicalAxisScales/>
expect:
    references:
        - { ref: $g1.identicalAxisScales, value: false }
        - { ref: $g2.identicalAxisScales, value: true }
```

```yaml case
name: whichever bounds are written are kept, and the others follow from the aspect ratio
doenetML: |
    <graph name="a" identicalAxisScales aspectRatio="2" xMax="5"/><graph name="b" identicalAxisScales aspectRatio="2" yMin="-4"/><graph name="c" identicalAxisScales aspectRatio="2" yMax="4"/>
    <graph name="d" identicalAxisScales aspectRatio="2" yMin="-20" yMax="40"/><graph name="e" identicalAxisScales aspectRatio="2" xMax="30" yMin="-20" yMax="40"/>
    <graph name="f" identicalAxisScales aspectRatio="2" xMin="-50" xMax="30" yMax="40"/><graph name="h" identicalAxisScales aspectRatio="2" xMin="-50" xMax="30" yMin="-40"/>
expect:
    renders:
        a: { xMin: -15, xMax: 5, yMin: -5, yMax: 5 }
        b: { xMin: -10, xMax: 10, yMin: -4, yMax: 6 }
        c: { xMin: -10, xMax: 10, yMin: -6, yMax: 4 }
        d: { xMin: -60, xMax: 60, yMin: -20, yMax: 40 }
        e: { xMin: -90, xMax: 30, yMin: -20, yMax: 40 }
        f: { xMin: -50, xMax: 30, yMin: 0, yMax: 40 }
        h: { xMin: -50, xMax: 30, yMin: -40, yMax: 0 }
```

```yaml case
name: a bound changed through an input on a graph with identicalAxisScales changes alone, and its aspect ratio with it
principle: graph.bound-input
doenetML: <graph name="g" identicalAxisScales/><mathInput name="mi" bindValueTo="$g.xMin"/><mathInput name="ma" bindValueTo="$g.yMax"/>
expect: { renders: { g: { xMin: -10, xMax: 10, yMin: -10, yMax: 10 } } }
steps:
    - { do: typeMath, name: mi, value: "-5", expect: { renders: { g: { xMin: -5, xMax: 10, yMin: -10, yMax: 10, aspectRatio: 0.75 } } } }
    - { do: typeMath, name: ma, value: "0", expect: { renders: { g: { xMin: -5, xMax: 10, yMin: -10, yMax: 0, aspectRatio: 1.5 } } } }
```

```yaml case
name: one bound written, with no aspect ratio, leaves the others at their defaults, and the ratio follows
doenetML: <graph name="g" identicalAxisScales xMin="0"/>
expect: { renders: { g: { xMin: 0, xMax: 10, yMin: -10, yMax: 10, aspectRatio: 0.5 } } }
```

```yaml case
name: with an aspect ratio, one bound written keeps its range as long as with none written, and starts or ends it there
doenetML: <graph name="g" identicalAxisScales aspectRatio="2" xMin="0"/><graph name="h" identicalAxisScales aspectRatio="2" xMax="0"/>
expect: { renders: { g: { xMin: 0, xMax: 20, yMin: -5, yMax: 5, aspectRatio: 2 }, h: { xMin: -20, xMax: 0, yMin: -5, yMax: 5, aspectRatio: 2 } } }
```

```yaml case
name: with an aspect ratio, the y range written gives the length of the x range, centered or from the bound written
doenetML: <graph name="g" identicalAxisScales aspectRatio="2" yMin="0" yMax="4"/><graph name="h" identicalAxisScales aspectRatio="2" yMin="0" yMax="4" xMin="1"/>
expect: { renders: { g: { xMin: -4, xMax: 4, yMin: 0, yMax: 4, aspectRatio: 2 }, h: { xMin: 1, xMax: 9, yMin: 0, yMax: 4, aspectRatio: 2 } } }
```

```yaml case
name: the ratio follows a bound from an input
doenetML: <mathInput name="n" prefill="10"/><graph name="g" identicalAxisScales xMax="$n"/>
expect: { renders: { g: { xMin: -10, xMax: 10, yMin: -10, yMax: 10, aspectRatio: 1 } }, diagnostics: [{ level: info, marks: 'xMax="$n"' }, { level: info, marks: '<graph name="g" identicalAxisScales xMax="$n"/>' }] }
steps:
    - { do: typeMath, name: n, value: "30", expect: { renders: { g: { xMin: -10, xMax: 30, yMin: -10, yMax: 10, aspectRatio: 2 } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "xMax=\"$n\""'
            - 'no info at "<graph name=\"g\" identicalAxisScales xMax=\"$n\"/>"'
    cells:
        ref: "#4079"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<graph name=\"g\" identicalAxisScales xMax=\"$n\"/>"'
```

### graph.layout: `displayMode` and `horizontalAlign` place a graph on the page

**Statement.** A graph is a block of its own, centered, unless written otherwise: `displayMode`
is `block` or `inline`, and `horizontalAlign` is `center`, `left` or `right`. Each is a property of
the graph (PROPERTIES-2.1). Another value (`displayMode="sideways"`) is an error at the attribute,
and the graph is placed as if it weren't written (DIAGNOSTICS-2.8).

```yaml case
name: a centered block by default, and as written
doenetML: <graph name="g1"/><graph name="g2" displayMode="inline" horizontalAlign="left"/>
expect:
    renders:
        g1: { displayMode: block, horizontalAlign: center }
        g2: { displayMode: inline, horizontalAlign: left }
    references:
        - { ref: $g1.displayMode, value: block }
        - { ref: $g2.displayMode, value: inline }
        - { ref: $g2.horizontalAlign, value: left }
```

```yaml case
name: a displayMode or a horizontalAlign it can't read is an error at the attribute
principle: DIAGNOSTICS-2.8
doenetML: <graph name="g" displayMode="sideways" horizontalAlign="middle"/>
expect:
    shows: "[graph] ⟦⟧⟦⟧"
    renders:
        g: { displayMode: block, horizontalAlign: center }
    references:
        - { ref: $g.displayMode, value: block }
        - { ref: $g.horizontalAlign, value: center }
    diagnostics:
        - { level: error, marks: 'displayMode="sideways"' }
        - { level: error, marks: 'horizontalAlign="middle"' }
expectedFailures:
    js:
        ref: "#3072"
        reason: "an info at the whole graph for each, and no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "displayMode=\"sideways\""'
            - 'after the load: no error at "horizontalAlign=\"middle\""'
            - 'after the load: unexpected info doenet-i0048 at "<graph name=\"g\" displayMode=\"sideways\" horizontalAlign=\"middle\"/>"'
```

```yaml case
name: a graph aligned right
doenetML: <graph name="g" horizontalAlign="right"/>
expect: { renders: { g: { horizontalAlign: right } } }
```

## Axis labels

### graph.label-placement: an axis label is drawn at the end of its axis, where the graph says

**Statement.** The x-axis's label (an `<xLabel>`) is drawn at the axis's `right` end unless
`xLabelPosition` is `left`; the y-axis's (a `<yLabel>`) at its `top` unless `yLabelPosition` is
`bottom`, and to the `left` of the axis unless `yLabelAlignment` is `right`. Each keyword is read
without case (ATTRIBUTES-1.1), and each is a property of the graph (PROPERTIES-2.1). Another value
(`xLabelPosition="top"`) is an error at the attribute, and the label is placed as if it weren't
written (DIAGNOSTICS-2.8).

```yaml case
name: the defaults
doenetML: <graph name="g"><xLabel>x</xLabel><yLabel>y</yLabel></graph>
expect:
    references:
        - { ref: $g.xLabelPosition, value: right }
        - { ref: $g.yLabelPosition, value: top }
        - { ref: $g.yLabelAlignment, value: left }
```

```yaml case
name: placed as written
doenetML: |
    <graph name="g" xLabelPosition="Left" yLabelPosition="bottom" yLabelAlignment="right">
        <xLabel>x</xLabel><yLabel>y</yLabel>
    </graph>
expect:
    renders:
        g: { xLabelPosition: left, yLabelPosition: bottom, yLabelAlignment: right }
    references:
        - { ref: $g.xLabelPosition, value: left }
        - { ref: $g.yLabelPosition, value: bottom }
        - { ref: $g.yLabelAlignment, value: right }
```

```yaml case
name: a placement from a reference follows it
principle: ATTRIBUTES-1.2
doenetML: |
    <textInput name="xp" prefill="left"/>
    <textInput name="yp" prefill="bottom"/>
    <textInput name="ya" prefill="right"/>
    <graph name="g" xLabelPosition="$xp" yLabelPosition="$yp" yLabelAlignment="$ya">
        <xLabel>x</xLabel><yLabel>y</yLabel>
    </graph>
expect:
    renders:
        g: { xLabelPosition: left, yLabelPosition: bottom, yLabelAlignment: right }
    references:
        - { ref: $g.xLabelPosition, value: left }
        - { ref: $g.yLabelPosition, value: bottom }
        - { ref: $g.yLabelAlignment, value: right }
    diagnostics:
        - { level: info, marks: 'xLabelPosition="$xp"' }
        - { level: info, marks: 'yLabelPosition="$yp"' }
        - { level: info, marks: 'yLabelAlignment="$ya"' }
steps:
    - do: typeText
      name: xp
      value: right
      expect:
          renders:
              g: { xLabelPosition: right }
          references:
              - { ref: $g.xLabelPosition, value: right }
    - do: typeText
      name: yp
      value: top
      expect:
          renders:
              g: { yLabelPosition: top }
          references:
              - { ref: $g.yLabelPosition, value: top }
    - do: typeText
      name: ya
      value: left
      expect:
          renders:
              g: { yLabelAlignment: left }
          references:
              - { ref: $g.yLabelAlignment, value: left }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "xLabelPosition=\"$xp\""'
            - 'no info at "yLabelPosition=\"$yp\""'
            - 'no info at "yLabelAlignment=\"$ya\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "xLabelPosition=\"$xp\""'
            - 'no info at "yLabelPosition=\"$yp\""'
            - 'no info at "yLabelAlignment=\"$ya\""'
```

```yaml case
name: a placement it can't read is an error at the attribute
principle: DIAGNOSTICS-2.8
doenetML: |
    <graph name="g" xLabelPosition="top" yLabelAlignment="center">
        <xLabel>x</xLabel><yLabel>y</yLabel>
    </graph>
expect:
    shows: "[graph] ⟦⟧⟦⟧"
    references:
        - { ref: $g.xLabelPosition, value: right }
        - { ref: $g.yLabelAlignment, value: left }
    diagnostics:
        - { level: error, marks: 'xLabelPosition="top"' }
        - { level: error, marks: 'yLabelAlignment="center"' }
expectedFailures:
    js:
        ref: "#3072"
        reason: "an info at the whole graph, and no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "xLabelPosition=\"top\""'
            - 'after the load: no error at "yLabelAlignment=\"center\""'
            - 'after the load: unexpected info doenet-i0048 at "<graph name=\"g\" xLabelPosition=\"top\" yLabelAlignment=\"center\">'
```

## What a graph holds

### graph.children: a graph draws the graphical objects in it, and what it can place at an anchor

**Statement.** A graph draws the graphical objects written in it (points, lines, curves, …), those
in a `<group>` in it (PLACEMENT-1.2), what it can place at an anchor, its axis labels and its
legend. What it places at an anchor (`anchor`, with `positionFromAnchor`) is a `<text>`, a `<math>`,
an `<m>`, an `<md>`, a `<number>`, an `<image>`, a `<label>`, a `<textInput>`, a `<mathInput>`, a
`<booleanInput>`, and an `<updateValue>`, a `<callAction>` and a `<triggerSet>` (each a button). An
input placed there takes typing as it does anywhere, and what follows it outside the graph follows
it; a button placed there acts when clicked. Where each is drawn, and how a reader drags it, is
graph.anchor. Other content (text, a `<p>`, a `<section>`) isn't drawn, with a warning at the tag,
or at the graph for text: an exception, in DIAGNOSTICS-2.1, to its rule that a misplaced tag that
means something on its own is still drawn. A graph written inside a graph is drawn in the outer
graph, in the outer graph's region: its objects are drawn there, and navigating it, or changing its
bounds or scales through an input bound to them, changes the outer graph's. Bounds written on the
inner graph are ignored, since it is drawn on the outer graph's axes: its bounds are the outer
graph's, and each bound written on it is a warning at that bound (DIAGNOSTICS-2.8), as decided on
#3250.

```yaml case
name: the objects in it, in a group, and what it places at an anchor
doenetML: |
    <graph>
        <point name="P">(1,2)</point>
        <group><point name="Q">(3,4)</point></group>
        <text>hello</text><math>x^2</math><number>3</number>
    </graph>
expect:
    shows: "[graph: point, point, text, math, number]"
    renders:
        P: { coords: [1, 2] }
        Q: { coords: [3, 4] }
```

```yaml case
name: a text input and a math input placed at an anchor in a graph take typing, and a reference outside the graph follows each
doenetML: |
    <graph>
        <textInput name="ti" anchor="(1,2)" positionFromAnchor="upperRight" prefill="a"/>
        <mathInput name="mi" anchor="(3,4)" positionFromAnchor="lowerLeft" prefill="x"/>
    </graph>
    <p name="p">$ti $mi</p>
expect:
    shows: "[graph: textInput, mathInput] a x"
    references:
        - { ref: $ti.anchor, value: "(1,2)" }
        - { ref: $mi.anchor, value: "(3,4)" }
steps:
    - do: typeText
      name: ti
      value: hello
      expect: { shows: "[graph: textInput, mathInput] hello x" }
    - do: typeMath
      name: mi
      value: y^2
      expect: { shows: "[graph: textInput, mathInput] hello y^{2}" }
```

```yaml case
name: an update-value button placed at an anchor in a graph acts when clicked
doenetML: |
    <number name="n">1</number>
    <graph>
        <updateValue name="uv" target="$n" newValue="$n+1" anchor="(1,1)"><label>add one</label></updateValue>
    </graph>
expect:
    shows: "1 [graph: updateValue]"
    references:
        - { ref: $uv.anchor, value: "(1,1)" }
steps:
    - do: click
      name: uv
      expect: { shows: "2 [graph: updateValue]" }
```

```yaml case
name: text, a paragraph or a section in a graph isn't drawn, with a warning
doenetML: <graph><point>(1,2)</point>hello<p>para</p><section>sec</section></graph>
expect:
    shows: "[graph: point]"
    diagnostics:
        - { level: warning, marks: '<graph><point>(1,2)</point>hello<p>para</p><section>sec</section></graph>' }
        - { level: warning, marks: <p>para</p> }
        - { level: warning, marks: <section>sec</section> }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<p>para</p>"'
            - 'after the load: no warning at "<section>sec</section>"'
    cells:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<p>para</p>"'
            - 'after the load: no warning at "<section>sec</section>"'
```

```yaml case
name: a graph in a graph is drawn in the outer graph's region
doenetML: |
    <graph name="g" xMin="-4" xMax="4">
        <point name="P">(1,2)</point>
        <graph name="g2"><point name="Q">(3,4)</point></graph>
    </graph>
expect:
    shows: "[graph: point, graph]"
    renders:
        g: { xMin: -4, xMax: 4 }
        g2: { kind: graph }
        Q: { coords: [3, 4] }
    references:
        - { ref: $g2.xMin, value: -4 }
        - { ref: $g2.xMax, value: 4 }
steps:
    - do: navigate
      name: g2
      to: [-6, 6, -7, 7]
      expect:
          renders:
              g: { xMin: -6, xMax: 6, yMin: -7, yMax: 7 }
          references:
              - { ref: $g2.xMin, value: -6 }
```

```yaml case
name: a scale of a graph in a graph changed through an input changes the outer graph's region
doenetML: |
    <graph name="g" xMin="2" xMax="8"><graph name="g2"/></graph>
    <mathInput name="xs" bindValueTo="$g2.xScale"/>
expect:
    renders:
        g: { xMin: 2, xMax: 8 }
steps:
    - do: typeMath
      name: xs
      value: "10"
      expect:
          renders:
              g: { xMin: 0, xMax: 10 }
          references:
              - { ref: $g2.xMin, value: 0 }
              - { ref: $g2.xScale, value: 10 }
```

```yaml case
name: bounds written on a graph in a graph are ignored, with a warning at each
principle: DIAGNOSTICS-2.8
doenetML: |
    <graph name="g1">
        <graph name="g1inner" xMin="-2" xMax="5" yMin="-3" yMax="4"><point name="P">(6,9)</point></graph>
    </graph>
    <graph name="g2" xMin="-15" xMax="15" yMin="-15" yMax="15">$g1</graph>
expect:
    renders:
        g1: { xMin: -10, xMax: 10, yMin: -10, yMax: 10 }
        g2: { xMin: -15, xMax: 15, yMin: -15, yMax: 15 }
        P: { coords: [6, 9] }
    references:
        - { ref: $g1inner.xMin, value: -10 }
        - { ref: $g1inner.xMax, value: 10 }
        - { ref: $g1inner.yMin, value: -10 }
        - { ref: $g1inner.yMax, value: 10 }
    diagnostics:
        - { level: warning, marks: 'xMin="-2"' }
        - { level: warning, marks: 'xMax="5"' }
        - { level: warning, marks: 'yMin="-3"' }
        - { level: warning, marks: 'yMax="4"' }
expectedFailures:
    js:
        ref: "#4131"
        reason: "no warning at the ignored bounds"
        fails:
            - 'after the load: no warning at "xMin=\"-2\""'
            - 'after the load: no warning at "xMax=\"5\""'
            - 'after the load: no warning at "yMin=\"-3\""'
            - 'after the load: no warning at "yMax=\"4\""'
```

### graph.anchor: what a graph places at an `anchor` is drawn there, and a drag moves the anchor

**Statement.** What a graph places at an anchor (graph.children lists it) is drawn at its `anchor`,
a point in the graph's coordinates, the origin unless written. `positionFromAnchor` says which side
of the anchor it is drawn on, as `labelPosition` does for a point's label (point.label-position):
`center`, the default, or `upperRight`, `top`, `left`, …, in any case. It shows there what it would
show elsewhere, and follows its content. One written outside a graph and drawn in it by a reference,
an extend or a copy is at its anchor there too. `$t.anchor` is its anchor and
`$t.positionFromAnchor` its placement.

The anchor may come from other values, and it follows them: anchored at a point (`anchor="$P"`) or
at a formula of its coordinates, it moves when the point does. A reader drags it by its anchor. The
drag writes the anchor back to where it comes from (INTERACTION-1.2, INTERACTION-1.3), so dragging
a label anchored at a point moves the point, to where the point's own constraints allow; a coordinate
that can't be written back stays (INTERACTION-2.2). One with an anchor of its own moves alone, and
stays there on a reload (SAVING-2.1). An extend that writes no anchor shares its source's, so a drag of
either moves both (REFERENCES-1.5); one that writes its own moves alone. `draggable="false"`,
`fixed` and `fixLocation` hold it (INHERITANCE-1.3, INHERITANCE-1.1, INHERITANCE-1.2). Its anchor and
its position are its location: `fixed` and `fixLocation` also refuse a change to either from an input
bound to it, while both still follow what they are written from.

An `anchor` or a `positionFromAnchor` that isn't one is an error at the attribute when the DoenetML
shows it (`anchor="x"`, `positionFromAnchor="bogus"`), and what it is on is drawn as if the
attribute weren't written (DIAGNOSTICS-2.8). When a value that can change gives it, there is an info
at the attribute, at load (DIAGNOSTICS-2.9): while the value can't be used, a `positionFromAnchor`
is read as not written, and what follows an `anchor` stays at the last one that was a point
(math.anchor). A coordinate that isn't a number (`(1,b)`) is no error: as a point there would be, it
isn't drawn until the coordinate is a number.

```yaml case
name: a text, a math, a number and an m are drawn at their anchors, the origin and centered unless written
doenetML: |
    <graph>
        <text name="t" anchor="(3,4)" positionFromAnchor="upperLeft">hi there</text>
        <math name="m" anchor="(1,2)">x+1</math>
        <number name="n">5</number>
        <m name="mm" anchor="(1/2,-3)" positionFromAnchor="bottom">y</m>
    </graph>
expect:
    shows: "[graph: text, math, number, m]"
    renders:
        t: { kind: text, anchor: [3, 4], positionFromAnchor: upperleft, text: hi there, movable: true }
        m: { kind: math, anchor: [1, 2], positionFromAnchor: center, text: x + 1, movable: true }
        n: { kind: number, anchor: [0, 0], positionFromAnchor: center, text: "5", movable: true }
        mm: { kind: m, anchor: [0.5, -3], positionFromAnchor: bottom, text: y, movable: true }
steps:
    - do: drag
      name: t
      to: [-1, -2]
      expect:
          renders:
              t: { anchor: [-1, -2], positionFromAnchor: upperleft }
              m: { anchor: [1, 2] }
    - do: drag
      name: m
      to: [6, 0]
      expect:
          renders:
              m: { anchor: [6, 0] }
    - do: drag
      name: n
      to: [2, 2.5]
      expect:
          renders:
              n: { anchor: [2, 2.5] }
    - do: reload
      expect:
          renders:
              t: { anchor: [-1, -2] }
              m: { anchor: [6, 0] }
              n: { anchor: [2, 2.5] }
              mm: { anchor: [0.5, -3] }
```

```yaml case
name: a position is read in any case
doenetML: |
    <graph>
        <text name="a" positionFromAnchor="UPPERRIGHT">a</text>
        <text name="b" positionFromAnchor="lowerLeft">b</text>
        <math name="c" positionFromAnchor="lowerright">c</math>
        <number name="d" positionFromAnchor="Left">1</number>
        <m name="e" positionFromAnchor="center">e</m>
    </graph>
expect:
    renders:
        a: { positionFromAnchor: upperright }
        b: { positionFromAnchor: lowerleft }
        c: { positionFromAnchor: lowerright }
        d: { positionFromAnchor: left }
        e: { positionFromAnchor: center }
```

```yaml case
name: anchored at a point, or a formula of its coordinates, a text follows the point, and a drag of the text moves it
principle: [INTERACTION-1.2, INTERACTION-1.3]
doenetML: |
    <graph>
        <point name="P">(2,3)</point>
        <text name="t" anchor="$P">P</text>
        <text name="u" anchor="($P.x+1, 5)">u</text>
    </graph>
expect:
    renders:
        t: { anchor: [2, 3] }
        u: { anchor: [3, 5] }
steps:
    - do: drag
      name: P
      to: [4, 1]
      expect:
          renders:
              t: { anchor: [4, 1] }
              u: { anchor: [5, 5] }
    - do: drag
      name: t
      to: [-1, 2]
      expect:
          renders:
              P: { coords: [-1, 2] }
              t: { anchor: [-1, 2] }
              u: { anchor: [0, 5] }
    - do: drag
      name: u
      to: [7, 8]
      expect:
          renders:
              P: { coords: [6, 2] }
              t: { anchor: [6, 2] }
              u: { anchor: [7, 8] }
```

```yaml case
name: a coordinate of an anchor that doesn't run backward stays in a drag, and the other moves
principle: INTERACTION-2.2
doenetML: |
    <graph><point name="P">(2,3)</point><text name="t" anchor="($P.x^2, $P.y)">a</text></graph>
expect:
    renders:
        t: { anchor: [4, 3] }
steps:
    - do: drag
      name: t
      to: [9, 1]
      expect:
          renders:
              P: { coords: [2, 1] }
              t: { anchor: [4, 1] }
```

```yaml case
name: a drag of a text anchored at a constrained point lands where the constraint allows, and at a fixed point stays
principle: point.drag-constrained
doenetML: |
    <graph>
        <point name="G">(1,1)<constrainToGrid/></point>
        <text name="v" anchor="$G">v</text>
        <point name="F" fixed>(4,4)</point>
        <text name="f" anchor="$F">f</text>
    </graph>
expect:
    renders:
        v: { anchor: [1, 1] }
        f: { anchor: [4, 4] }
steps:
    - do: drag
      name: v
      to: [2.4, 3.8]
      expect:
          renders:
              G: { coords: [2, 4] }
              v: { anchor: [2, 4] }
    - do: drag
      name: f
      to: [2.4, 3.8]
      expect:
          renders:
              F: { coords: [4, 4] }
              f: { anchor: [4, 4] }
```

```yaml case
name: an anchor's coordinate that isn't a number yet, then is
doenetML: |
    <graph><text name="t" anchor="(1,$y)">a</text></graph>
    <mathInput name="y" prefill="b"/>
expect:
    renders:
        t: { anchor: [1, null] }
    diagnostics:
        - { level: info, marks: 'anchor="(1,$y)"' }
steps:
    - do: typeMath
      name: y
      value: "3"
      expect:
          renders:
              t: { anchor: [1, 3] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "anchor=\"(1,$y)\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "anchor=\"(1,$y)\""'
```

```yaml case
name: a number in a graph follows its value, and a hidden text isn't drawn
doenetML: |
    <graph><text name="t" anchor="(1,2)" hide="$b">a</text><number name="n" anchor="(1,1)">$x</number></graph>
    <booleanInput name="b"/><mathInput name="x" prefill="4"/>
expect:
    shows: "[graph: text, number] [false] [4]"
    renders:
        n: { text: "4" }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { shows: "[graph: number] [true] [4]" }
    - do: typeMath
      name: x
      value: "7"
      expect:
          renders:
              n: { text: "7", anchor: [1, 1] }
```

```yaml case
name: an extend that writes no anchor shares its source's, and a drag of either moves both
principle: REFERENCES-1.5
doenetML: |
    <graph><text name="t" anchor="(1,2)">a</text><math name="m">x</math></graph>
    <graph><text extend="$t" name="t2"/><math extend="$m" name="m2"/><text extend="$t.value" name="t3"/></graph>
expect:
    renders:
        t2: { anchor: [1, 2], text: a }
        m2: { anchor: [0, 0] }
        t3: { anchor: [0, 0], text: a }
steps:
    - do: drag
      name: t2
      to: [3, 4]
      expect:
          renders:
              t: { anchor: [3, 4] }
              t2: { anchor: [3, 4] }
              t3: { anchor: [0, 0] }
    - do: drag
      name: m
      to: [-1, 5]
      expect:
          renders:
              m: { anchor: [-1, 5] }
              m2: { anchor: [-1, 5] }
    - do: drag
      name: t3
      to: [6, 6]
      expect:
          renders:
              t: { anchor: [3, 4] }
              t3: { anchor: [6, 6] }
```

```yaml case
name: texts of a repeat have their own anchors; an extend with its own anchor keeps the rest, and moves alone
principle: REFERENCES-1.5
doenetML: |
    <graph>
        <text name="t" anchor="(1,2)" positionFromAnchor="top">a</text>
        <repeatForSequence name="r" from="1" to="2" valueName="v"><text name="u" anchor="($v,5)">$v</text></repeatForSequence>
        <text extend="$t" name="e" anchor="(3,3)"/>
    </graph>
expect:
    renders:
        "r[1].u": { anchor: [1, 5], text: "1" }
        "r[2].u": { anchor: [2, 5], text: "2" }
        e: { anchor: [3, 3], positionFromAnchor: top, text: a }
steps:
    - do: drag
      name: e
      to: [0, 1]
      expect:
          renders:
              t: { anchor: [1, 2] }
              e: { anchor: [0, 1] }
```

```yaml case
name: an anchor, a position and the settings that hold a text, from inputs, and an anchor and draggable changed by inputs bound to them
principle: [ATTRIBUTES-1.2, INTERACTION-1.1]
doenetML: |
    <graph>
        <text name="t" anchor="$a" positionFromAnchor="$pos" draggable="$d" fixed="$f" fixLocation="$fl">t</text>
        <text name="u">u</text>
    </graph>
    <mathInput name="a" prefill="(1,3)"/><textInput name="pos" prefill="top"/>
    <booleanInput name="d" prefill="true"/><booleanInput name="f"/><booleanInput name="fl"/>
    <mathInput name="ba" bindValueTo="$u.anchor"/><booleanInput name="bd" bindValueTo="$u.draggable"/>
expect:
    renders:
        t: { anchor: [1, 3], positionFromAnchor: top, movable: true }
        u: { anchor: [0, 0], movable: true }
    diagnostics:
        - { level: info, marks: 'anchor="$a"' }
        - { level: info, marks: 'positionFromAnchor="$pos"' }
steps:
    - do: drag
      name: t
      to: [-2, 3]
      expect:
          showsOf: [{ name: a, shows: "[(-2, 3)]" }]
          renders:
              t: { anchor: [-2, 3] }
    - do: typeMath
      name: a
      value: "(6,7)"
      expect:
          renders:
              t: { anchor: [6, 7] }
    - do: drag
      name: u
      to: [4, 5]
      expect:
          showsOf: [{ name: ba, shows: "[(4, 5)]" }]
          renders:
              u: { anchor: [4, 5] }
    - do: typeMath
      name: ba
      value: "(8,9)"
      expect:
          renders:
              u: { anchor: [8, 9] }
    - do: setBoolean
      name: bd
      value: false
      expect:
          renders:
              u: { movable: false }
    - do: setBoolean
      name: d
      value: false
      expect:
          renders:
              t: { movable: false }
    - do: setBoolean
      name: d
      value: true
      expect:
          renders:
              t: { movable: true }
    - do: setBoolean
      name: f
      value: true
      expect:
          renders:
              t: { movable: false }
    - do: setBoolean
      name: f
      value: false
      expect:
          renders:
              t: { movable: true }
    - do: setBoolean
      name: fl
      value: true
      expect:
          renders:
              t: { movable: false }
    - do: drag
      name: t
      to: [0, 0]
      expect:
          renders:
              t: { anchor: [6, 7] }
    - do: setBoolean
      name: fl
      value: false
      expect:
          renders:
              t: { movable: true }
    - do: drag
      name: t
      to: [0, 0]
      expect:
          renders:
              t: { anchor: [0, 0] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "anchor=\"$a\""'
            - 'no info at "positionFromAnchor=\"$pos\""'
    cells:
        ref: "#5180, #4238"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "anchor=\"$a\""'
            - 'no info at "positionFromAnchor=\"$pos\""'
```

```yaml case
name: a text held by fixLocation or fixed follows the input its anchor is written from, and refuses one bound to it
principle: [INHERITANCE-1.1, INHERITANCE-1.2]
doenetML: |
    <graph>
        <text name="t" anchor="$a" positionFromAnchor="$pos" fixLocation="$fl" fixed="$f">t</text>
        <text name="u" anchor="(5,5)" positionFromAnchor="left" fixLocation="$fl" fixed="$f">u</text>
    </graph>
    <mathInput name="a" prefill="(1,3)"/><textInput name="pos" prefill="top"/>
    <booleanInput name="fl" prefill="true"/><booleanInput name="f"/>
    <mathInput name="ba" bindValueTo="$u.anchor"/><textInput name="bpos" bindValueTo="$u.positionFromAnchor"/>
expect:
    renders:
        t: { anchor: [1, 3], positionFromAnchor: top, movable: false }
        u: { anchor: [5, 5], positionFromAnchor: left, movable: false }
    diagnostics:
        - { level: info, marks: 'anchor="$a"' }
        - { level: info, marks: 'positionFromAnchor="$pos"' }
steps:
    - do: typeMath
      name: a
      value: "(6,7)"
      expect:
          renders:
              t: { anchor: [6, 7] }
    - do: typeMath
      name: ba
      value: "(8,9)"
      expect:
          renders:
              u: { anchor: [5, 5] }
    - do: typeText
      name: pos
      value: right
      expect:
          renders:
              t: { positionFromAnchor: right }
    - do: typeText
      name: bpos
      value: right
      expect:
          renders:
              u: { positionFromAnchor: left }
    - do: setBoolean
      name: fl
      value: false
      expect:
          renders:
              u: { movable: true }
    - do: typeText
      name: bpos
      value: top
      expect:
          renders:
              u: { positionFromAnchor: top }
    - do: typeMath
      name: ba
      value: "(2,2)"
      expect:
          renders:
              u: { anchor: [2, 2] }
    - do: setBoolean
      name: f
      value: true
      expect:
          renders:
              u: { movable: false }
    - do: typeMath
      name: ba
      value: "(8,9)"
      expect:
          renders:
              u: { anchor: [2, 2] }
    - do: typeText
      name: bpos
      value: right
      expect:
          renders:
              u: { positionFromAnchor: top }
    - do: typeMath
      name: a
      value: "(0,1)"
      expect:
          renders:
              t: { anchor: [0, 1] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "anchor=\"$a\""'
            - 'no info at "positionFromAnchor=\"$pos\""'
    cells:
        ref: "#5180, #4238"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "anchor=\"$a\""'
            - 'no info at "positionFromAnchor=\"$pos\""'
```

```yaml case
name: draggable="false", fixed and fixLocation hold what is placed at an anchor
principle: [INHERITANCE-1.1, INHERITANCE-1.2, INHERITANCE-1.3]
doenetML: |
    <graph>
        <text name="a" anchor="(1,1)" draggable="false">a</text>
        <math name="b" anchor="(2,2)" fixed>b</math>
        <number name="c" anchor="(3,3)" fixLocation>3</number>
        <text name="free" anchor="(4,4)">free</text>
    </graph>
expect:
    renders:
        a: { movable: false }
        b: { movable: false }
        c: { movable: false }
        free: { movable: true }
steps:
    - do: drag
      name: a
      to: [-1, -2]
      expect:
          renders:
              a: { anchor: [1, 1] }
    - do: drag
      name: b
      to: [-1, -2]
      expect:
          renders:
              b: { anchor: [2, 2] }
    - do: drag
      name: c
      to: [-1, -2]
      expect:
          renders:
              c: { anchor: [3, 3] }
    - do: drag
      name: free
      to: [-1, -2]
      expect:
          renders:
              free: { anchor: [-1, -2] }
```

```yaml case
name: an m and an md are dragged by their anchors
doenetML: |
    <graph><m name="m" anchor="(1,2)">x</m><md name="d" anchor="(3,4)" positionFromAnchor="top"><mrow>x=1</mrow></md></graph>
expect:
    renders:
        d: { kind: md, anchor: [3, 4], positionFromAnchor: top }
steps:
    - do: drag
      name: m
      to: [5, 6]
      expect:
          renders:
              m: { anchor: [5, 6] }
    - do: drag
      name: d
      to: [0, 1]
      expect:
          renders:
              d: { anchor: [0, 1] }
```

```yaml case
name: an me is drawn at its anchor and dragged by it, and a fixed one stays
doenetML: |
    <graph><me name="e" anchor="(1,2)" positionFromAnchor="left">\frac{\partial f}{\partial x}</me><me name="f" anchor="(3,4)" fixed>y</me></graph>
expect:
    renders:
        e: { anchor: [1, 2], positionFromAnchor: left, movable: true }
        f: { anchor: [3, 4], movable: false }
steps:
    - do: drag
      name: e
      to: [5, 6]
      expect:
          renders:
              e: { anchor: [5, 6] }
    - do: drag
      name: f
      to: [0, 1]
      expect:
          renders:
              f: { anchor: [3, 4] }
```

```yaml case
name: an m, an me and an md take their anchor, position and draggable from inputs, and a drag writes the anchor back
principle: [ATTRIBUTES-1.2, INTERACTION-1.1]
doenetML: |
    <graph>
        <m name="m" anchor="$am" positionFromAnchor="$pos" draggable="$dr">x</m>
        <me name="e" anchor="$ae" positionFromAnchor="$pos" draggable="$dr">y</me>
        <md name="d" anchor="$ad" positionFromAnchor="$pos" draggable="$dr"><mrow>z=1</mrow></md>
        <me name="e0">u</me>
        <md name="d0"><mrow>v</mrow></md>
    </graph>
    <mathInput name="am" prefill="(1,3)"/><mathInput name="ae" prefill="(2,3)"/><mathInput name="ad" prefill="(3,3)"/>
    <textInput name="pos" prefill="top"/><booleanInput name="dr" prefill="true"/>
expect:
    renders:
        m: { anchor: [1, 3], positionFromAnchor: top, movable: true }
        e: { anchor: [2, 3], positionFromAnchor: top, movable: true }
        d: { anchor: [3, 3], positionFromAnchor: top, movable: true }
        e0: { anchor: [0, 0], positionFromAnchor: center }
        d0: { anchor: [0, 0], positionFromAnchor: center }
    diagnostics:
        - { level: info, marks: 'anchor="$am"' }
        - { level: info, marks: 'positionFromAnchor="$pos"' }
        - { level: info, marks: 'anchor="$ae"' }
        - { level: info, marks: 'positionFromAnchor="$pos"' }
        - { level: info, marks: 'anchor="$ad"' }
        - { level: info, marks: 'positionFromAnchor="$pos"' }
steps:
    - do: drag
      name: m
      to: [-2, 3]
      expect:
          showsOf: [{ name: am, shows: "[(-2, 3)]" }]
          renders:
              m: { anchor: [-2, 3] }
    - do: drag
      name: e
      to: [-3, 4]
      expect:
          showsOf: [{ name: ae, shows: "[(-3, 4)]" }]
          renders:
              e: { anchor: [-3, 4] }
    - do: drag
      name: d
      to: [-4, 5]
      expect:
          showsOf: [{ name: ad, shows: "[(-4, 5)]" }]
          renders:
              d: { anchor: [-4, 5] }
    - do: typeMath
      name: am
      value: "(6,7)"
      expect:
          renders:
              m: { anchor: [6, 7] }
    - do: typeMath
      name: ae
      value: "(7,8)"
      expect:
          renders:
              e: { anchor: [7, 8] }
    - do: typeMath
      name: ad
      value: "(8,9)"
      expect:
          renders:
              d: { anchor: [8, 9] }
    - do: typeText
      name: pos
      value: lowerleft
      expect:
          renders:
              m: { positionFromAnchor: lowerleft }
              e: { positionFromAnchor: lowerleft }
              d: { positionFromAnchor: lowerleft }
    - do: setBoolean
      name: dr
      value: false
      expect:
          renders:
              m: { movable: false }
              e: { movable: false }
              d: { movable: false }
    - do: drag
      name: m
      to: [0, 0]
      expect:
          renders:
              m: { anchor: [6, 7] }
    - do: drag
      name: e
      to: [0, 0]
      expect:
          renders:
              e: { anchor: [7, 8] }
    - do: drag
      name: d
      to: [0, 0]
      expect:
          renders:
              d: { anchor: [8, 9] }
    - do: setBoolean
      name: dr
      value: true
      expect:
          renders:
              m: { movable: true }
              e: { movable: true }
              d: { movable: true }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "anchor=\"$am\""'
            - 'no info at "positionFromAnchor=\"$pos\""'
            - 'no info at "anchor=\"$ae\""'
            - 'no info at "anchor=\"$ad\""'
    cells:
        ref: "#5180, #4238"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "anchor=\"$am\""'
            - 'no info at "positionFromAnchor=\"$pos\""'
            - 'no info at "anchor=\"$ae\""'
            - 'no info at "anchor=\"$ad\""'
```

```yaml case
name: an m, an me and an md held by fixLocation or fixed follow the inputs they are written from, and refuse ones bound to them
principle: [INHERITANCE-1.1, INHERITANCE-1.2]
doenetML: |
    <graph>
        <m name="m" anchor="$a" positionFromAnchor="$pos" fixLocation="$fl" fixed="$f">x</m>
        <m name="m2" fixLocation="$fl" fixed="$f">y</m>
        <me name="e" fixLocation="$fl" fixed="$f">z</me>
        <md name="d" fixLocation="$fl" fixed="$f"><mrow>w</mrow></md>
    </graph>
    <mathInput name="a" prefill="(1,2)"/><textInput name="pos" prefill="top"/>
    <booleanInput name="fl"/><booleanInput name="f"/>
    <mathInput name="bm" bindValueTo="$m2.anchor"/><textInput name="pm" bindValueTo="$m2.positionFromAnchor"/>
    <mathInput name="be" bindValueTo="$e.anchor"/><textInput name="pe" bindValueTo="$e.positionFromAnchor"/>
    <mathInput name="bd" bindValueTo="$d.anchor"/><textInput name="pd" bindValueTo="$d.positionFromAnchor"/>
expect:
    renders:
        m: { anchor: [1, 2], positionFromAnchor: top, movable: true }
        m2: { anchor: [0, 0], positionFromAnchor: center, movable: true }
    showsOf: [{ name: bm, shows: "[(0, 0)]" }, { name: pm, shows: "[center]" }]
    diagnostics:
        - { level: info, marks: 'anchor="$a"' }
        - { level: info, marks: 'positionFromAnchor="$pos"' }
steps:
    - { do: typeMath, name: bm, value: "(8,9)", expect: { renders: { m2: { anchor: [8, 9] } } } }
    - { do: typeText, name: pm, value: lowerright, expect: { renders: { m2: { positionFromAnchor: lowerright } } } }
    - { do: typeMath, name: be, value: "(7,8)", expect: { renders: { e: { anchor: [7, 8] } } } }
    - { do: typeText, name: pe, value: left, expect: { renders: { e: { positionFromAnchor: left } } } }
    - { do: typeMath, name: bd, value: "(6,7)", expect: { renders: { d: { anchor: [6, 7] } } } }
    - { do: typeText, name: pd, value: right, expect: { renders: { d: { positionFromAnchor: right } } } }
    - do: setBoolean
      name: fl
      value: true
      expect:
          renders:
              m: { movable: false }
              m2: { movable: false }
              e: { movable: false }
              d: { movable: false }
    - { do: typeMath, name: bm, value: "(-8,-7)", expect: { renders: { m2: { anchor: [8, 9] } } } }
    - { do: typeText, name: pm, value: top, expect: { renders: { m2: { positionFromAnchor: lowerright } } } }
    - { do: typeMath, name: be, value: "(-8,-7)", expect: { renders: { e: { anchor: [7, 8] } } } }
    - { do: typeText, name: pe, value: top, expect: { renders: { e: { positionFromAnchor: left } } } }
    - { do: typeMath, name: bd, value: "(-8,-7)", expect: { renders: { d: { anchor: [6, 7] } } } }
    - { do: typeText, name: pd, value: top, expect: { renders: { d: { positionFromAnchor: right } } } }
    - { do: typeMath, name: a, value: "(3,4)", expect: { renders: { m: { anchor: [3, 4] } } } }
    - { do: typeText, name: pos, value: left, expect: { renders: { m: { positionFromAnchor: left } } } }
    - do: setBoolean
      name: fl
      value: false
      expect:
          renders:
              m2: { movable: true }
    - do: setBoolean
      name: f
      value: true
      expect:
          renders:
              m: { movable: false }
              m2: { movable: false }
              e: { movable: false }
              d: { movable: false }
    - { do: typeMath, name: bm, value: "(-8,-7)", expect: { renders: { m2: { anchor: [8, 9] } } } }
    - { do: typeText, name: pm, value: top, expect: { renders: { m2: { positionFromAnchor: lowerright } } } }
    - { do: typeMath, name: be, value: "(-8,-7)", expect: { renders: { e: { anchor: [7, 8] } } } }
    - { do: typeMath, name: bd, value: "(-8,-7)", expect: { renders: { d: { anchor: [6, 7] } } } }
    - { do: typeMath, name: a, value: "(1,2)", expect: { renders: { m: { anchor: [1, 2] } } } }
    - { do: typeText, name: pos, value: top, expect: { renders: { m: { positionFromAnchor: top } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "anchor=\"$a\""'
            - 'no info at "positionFromAnchor=\"$pos\""'
    cells:
        ref: "#5180, #4238"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "anchor=\"$a\""'
            - 'no info at "positionFromAnchor=\"$pos\""'
```

```yaml case
name: an m's, an me's and an md's draggable, fixLocation and fixed are read, and written by inputs bound to them
principle: [INHERITANCE-1.1, PROPERTIES-2.1]
doenetML: |
    <graph>
        <m name="m" anchor="(1,2)">x</m>
        <me name="e" anchor="(3,4)">y</me>
        <md name="d" anchor="(5,6)"><mrow>z</mrow></md>
    </graph>
    <p name="p">$m.draggable $m.fixLocation $m.fixed $e.draggable $e.fixLocation $e.fixed $d.draggable $d.fixLocation $d.fixed</p>
    <booleanInput name="bmd" bindValueTo="$m.draggable"/><booleanInput name="bmfl" bindValueTo="$m.fixLocation"/><booleanInput name="bmf" bindValueTo="$m.fixed"/>
    <booleanInput name="bed" bindValueTo="$e.draggable"/><booleanInput name="befl" bindValueTo="$e.fixLocation"/><booleanInput name="bef" bindValueTo="$e.fixed"/>
    <booleanInput name="bdd" bindValueTo="$d.draggable"/><booleanInput name="bdfl" bindValueTo="$d.fixLocation"/><booleanInput name="bdf" bindValueTo="$d.fixed"/>
expect:
    showsOf: [{ name: p, shows: "true false false true false false true false false" }]
    renders:
        m: { anchor: [1, 2], movable: true }
        e: { anchor: [3, 4], movable: true }
        d: { anchor: [5, 6], movable: true }
steps:
    - { do: setBoolean, name: bmd, value: false, expect: { showsOf: [{ name: p, shows: "false false false true false false true false false" }], renders: { m: { movable: false } } } }
    - { do: drag, name: m, to: [9, 9], expect: { renders: { m: { anchor: [1, 2] } } } }
    - { do: setBoolean, name: bmd, value: true, expect: { showsOf: [{ name: p, shows: "true false false true false false true false false" }], renders: { m: { movable: true } } } }
    - { do: drag, name: m, to: [-1, -2], expect: { renders: { m: { anchor: [-1, -2] } } } }
    - { do: setBoolean, name: bmfl, value: true, expect: { showsOf: [{ name: p, shows: "true true false true false false true false false" }], renders: { m: { movable: false } } } }
    - { do: drag, name: m, to: [9, 9], expect: { renders: { m: { anchor: [-1, -2] } } } }
    - { do: setBoolean, name: bmfl, value: false, expect: { showsOf: [{ name: p, shows: "true false false true false false true false false" }], renders: { m: { movable: true } } } }
    - { do: setBoolean, name: bmf, value: true, expect: { showsOf: [{ name: p, shows: "true false true true false false true false false" }], renders: { m: { movable: false } } } }
    - { do: drag, name: m, to: [9, 9], expect: { renders: { m: { anchor: [-1, -2] } } } }
    - { do: drag, name: e, to: [4, 3], expect: { renders: { e: { anchor: [4, 3] } } } }
    - { do: setBoolean, name: bed, value: false, expect: { showsOf: [{ name: p, shows: "true false true false false false true false false" }], renders: { e: { movable: false } } } }
    - { do: drag, name: e, to: [9, 9], expect: { renders: { e: { anchor: [4, 3] } } } }
    - { do: setBoolean, name: bed, value: true, expect: { showsOf: [{ name: p, shows: "true false true true false false true false false" }], renders: { e: { movable: true } } } }
    - { do: drag, name: e, to: [-3, -4], expect: { renders: { e: { anchor: [-3, -4] } } } }
    - { do: setBoolean, name: befl, value: true, expect: { showsOf: [{ name: p, shows: "true false true true true false true false false" }], renders: { e: { movable: false } } } }
    - { do: drag, name: e, to: [9, 9], expect: { renders: { e: { anchor: [-3, -4] } } } }
    - { do: setBoolean, name: befl, value: false, expect: { showsOf: [{ name: p, shows: "true false true true false false true false false" }], renders: { e: { movable: true } } } }
    - { do: setBoolean, name: bef, value: true, expect: { showsOf: [{ name: p, shows: "true false true true false true true false false" }], renders: { e: { movable: false } } } }
    - { do: drag, name: e, to: [9, 9], expect: { renders: { e: { anchor: [-3, -4] } } } }
    - { do: drag, name: d, to: [6, 5], expect: { renders: { d: { anchor: [6, 5] } } } }
    - { do: setBoolean, name: bdd, value: false, expect: { showsOf: [{ name: p, shows: "true false true true false true false false false" }], renders: { d: { movable: false } } } }
    - { do: drag, name: d, to: [9, 9], expect: { renders: { d: { anchor: [6, 5] } } } }
    - { do: setBoolean, name: bdd, value: true, expect: { showsOf: [{ name: p, shows: "true false true true false true true false false" }], renders: { d: { movable: true } } } }
    - { do: drag, name: d, to: [-5, -6], expect: { renders: { d: { anchor: [-5, -6] } } } }
    - { do: setBoolean, name: bdfl, value: true, expect: { showsOf: [{ name: p, shows: "true false true true false true true true false" }], renders: { d: { movable: false } } } }
    - { do: drag, name: d, to: [9, 9], expect: { renders: { d: { anchor: [-5, -6] } } } }
    - { do: setBoolean, name: bdfl, value: false, expect: { showsOf: [{ name: p, shows: "true false true true false true true false false" }], renders: { d: { movable: true } } } }
    - { do: setBoolean, name: bdf, value: true, expect: { showsOf: [{ name: p, shows: "true false true true false true true false true" }], renders: { d: { movable: false } } } }
    - { do: drag, name: d, to: [9, 9], expect: { renders: { d: { anchor: [-5, -6] } } } }
```

```yaml case
name: an m extended into another graph shares its anchor and its style, and a text of its latex has its own
principle: [REFERENCES-1.5, INHERITANCE-1.5]
doenetML: |
    <setup><styleDefinition styleNumber="2" textColor="green"/><styleDefinition styleNumber="3" textColor="red"/></setup>
    <graph><m styleNumber="2" name="m1">x^2</m><m styleNumber="3" anchor="(3,4)" name="m2">x^3</m></graph>
    <graph><m extend="$m1" name="m1a"/><m extend="$m2" name="m2a"/></graph>
    <graph><text extend="$m1.latex" name="m1b"/><text extend="$m2.latex" name="m2b"/></graph>
    <p><m extend="$m1" name="m1c"/> <m extend="$m2" name="m2c"/></p>
    <p><text extend="$m1.latex" name="m1d"/> <text extend="$m2.latex" name="m2d"/></p>
expect:
    shows: "[graph: m, m] [graph: m, m] [graph: text, text] x^2 x^3 x^2 x^3"
    renders:
        m1: { anchor: [0, 0] }
        m2: { anchor: [3, 4] }
        m1a: { anchor: [0, 0] }
        m2a: { anchor: [3, 4] }
        m1b: { anchor: [0, 0], text: x^2 }
        m2b: { anchor: [0, 0], text: x^3 }
    references:
        - { ref: $m1.styleNumber, value: 2 }
        - { ref: $m2.styleNumber, value: 3 }
        - { ref: $m1a.styleNumber, value: 2 }
        - { ref: $m2a.styleNumber, value: 3 }
        - { ref: $m1c.styleNumber, value: 2 }
        - { ref: $m2c.styleNumber, value: 3 }
        - { ref: $m1b.styleNumber, value: 0 }
        - { ref: $m2b.styleNumber, value: 0 }
        - { ref: $m1d.styleNumber, value: 0 }
        - { ref: $m2d.styleNumber, value: 0 }
steps:
    - do: drag
      name: m1
      to: [-2, 3]
      expect:
          renders:
              m1: { anchor: [-2, 3] }
              m1a: { anchor: [-2, 3] }
              m2: { anchor: [3, 4] }
              m2a: { anchor: [3, 4] }
              m1b: { anchor: [0, 0] }
              m2b: { anchor: [0, 0] }
    - do: drag
      name: m2
      to: [4, -5]
      expect:
          renders:
              m1: { anchor: [-2, 3] }
              m1a: { anchor: [-2, 3] }
              m2: { anchor: [4, -5] }
              m2a: { anchor: [4, -5] }
              m1b: { anchor: [0, 0] }
              m2b: { anchor: [0, 0] }
    - do: drag
      name: m1a
      to: [7, 1]
      expect:
          renders:
              m1: { anchor: [7, 1] }
              m1a: { anchor: [7, 1] }
              m2: { anchor: [4, -5] }
              m2a: { anchor: [4, -5] }
              m1b: { anchor: [0, 0] }
              m2b: { anchor: [0, 0] }
    - do: drag
      name: m2a
      to: [-8, 2]
      expect:
          renders:
              m1: { anchor: [7, 1] }
              m1a: { anchor: [7, 1] }
              m2: { anchor: [-8, 2] }
              m2a: { anchor: [-8, 2] }
              m1b: { anchor: [0, 0] }
              m2b: { anchor: [0, 0] }
    - do: drag
      name: m1b
      to: [-6, 3]
      expect:
          renders:
              m1: { anchor: [7, 1] }
              m1a: { anchor: [7, 1] }
              m2: { anchor: [-8, 2] }
              m2a: { anchor: [-8, 2] }
              m1b: { anchor: [-6, 3] }
              m2b: { anchor: [0, 0] }
    - do: drag
      name: m2b
      to: [-5, -4]
      expect:
          renders:
              m1: { anchor: [7, 1] }
              m1a: { anchor: [7, 1] }
              m2: { anchor: [-8, 2] }
              m2a: { anchor: [-8, 2] }
              m1b: { anchor: [-6, 3] }
              m2b: { anchor: [-5, -4] }
```

```yaml case
name: a math extended into another graph shares its anchor and its style, and an extend of its value has its own
principle: [REFERENCES-1.5, INHERITANCE-1.5, INHERITANCE-1.13]
doenetML: |
    <setup><styleDefinition styleNumber="2" textColor="green"/><styleDefinition styleNumber="3" textColor="red"/></setup>
    <graph><math styleNumber="2" name="m1">x^2</math><math styleNumber="3" anchor="(3,4)" name="m2">x^3</math></graph>
    <graph><math extend="$m1" name="m1a"/><math extend="$m2" name="m2a"/></graph>
    <graph><math extend="$m1.value" name="m1b"/><math extend="$m2.value" name="m2b"/></graph>
    <p><math extend="$m1" name="m1c"/> <math extend="$m2" name="m2c"/></p>
    <p><math extend="$m1.value" name="m1d"/> <math extend="$m2.value" name="m2d"/></p>
expect:
    shows: "[graph: math, math] [graph: math, math] [graph: math, math] x^{2} x^{3} x^{2} x^{3}"
    renders:
        m1: { anchor: [0, 0], textColor: green }
        m2: { anchor: [3, 4], textColor: red }
        m1a: { anchor: [0, 0], textColor: green }
        m2a: { anchor: [3, 4], textColor: red }
        m1b: { anchor: [0, 0], textColor: black }
        m2b: { anchor: [0, 0], textColor: black }
        m1c: { textColor: green }
        m2c: { textColor: red }
        m1d: { textColor: black }
        m2d: { textColor: black }
    references:
        - { ref: $m1.styleNumber, value: 2 }
        - { ref: $m2.styleNumber, value: 3 }
        - { ref: $m1a.styleNumber, value: 2 }
        - { ref: $m2a.styleNumber, value: 3 }
        - { ref: $m1c.styleNumber, value: 2 }
        - { ref: $m2c.styleNumber, value: 3 }
        - { ref: $m1b.styleNumber, value: 0 }
        - { ref: $m2b.styleNumber, value: 0 }
        - { ref: $m1d.styleNumber, value: 0 }
        - { ref: $m2d.styleNumber, value: 0 }
steps:
    - do: drag
      name: m1
      to: [-2, 3]
      expect:
          renders:
              m1: { anchor: [-2, 3] }
              m1a: { anchor: [-2, 3] }
              m2a: { anchor: [3, 4] }
              m1b: { anchor: [0, 0] }
    - do: drag
      name: m2a
      to: [-8, 2]
      expect:
          renders:
              m2: { anchor: [-8, 2] }
              m2a: { anchor: [-8, 2] }
              m1a: { anchor: [-2, 3] }
              m2b: { anchor: [0, 0] }
    - do: drag
      name: m1b
      to: [-6, 3]
      expect:
          renders:
              m1: { anchor: [-2, 3] }
              m1a: { anchor: [-2, 3] }
              m1b: { anchor: [-6, 3] }
              m2b: { anchor: [0, 0] }
    - do: drag
      name: m2b
      to: [-5, -4]
      expect:
          renders:
              m2: { anchor: [-8, 2] }
              m2a: { anchor: [-8, 2] }
              m2b: { anchor: [-5, -4] }
```

```yaml case
name: a math's anchor, position, draggable, fixed and fixLocation from inputs, and inputs bound to each of them
principle: [ATTRIBUTES-1.2, INTERACTION-1.1, INHERITANCE-1.1, INHERITANCE-1.2, INHERITANCE-1.3]
doenetML: |
    <graph>
        <math name="item1" anchor="$a1" positionFromAnchor="$pos1" draggable="$d1" fixed="$f1" fixLocation="$fl1">x^2/3</math>
        <math name="item2">e^(-x^2)</math>
    </graph>
    <mathInput name="a1" prefill="(1,3)"/><mathInput name="a2" bindValueTo="$item2.anchor"/>
    <textInput name="pos1" prefill="upperRight"/><textInput name="pos2" bindValueTo="$item2.positionFromAnchor"/>
    <booleanInput name="d1" prefill="true"/><booleanInput name="d2" bindValueTo="$item2.draggable"/>
    <booleanInput name="f1"/><booleanInput name="f2" bindValueTo="$item2.fixed"/>
    <booleanInput name="fl1"/><booleanInput name="fl2" bindValueTo="$item2.fixLocation"/>
expect:
    renders:
        item1: { kind: math, anchor: [1, 3], positionFromAnchor: upperright, movable: true }
        item2: { kind: math, anchor: [0, 0], positionFromAnchor: center, movable: true }
    showsOf: [ { name: pos2, shows: "[center]" }, { name: d2, shows: "[true]" }, { name: f2, shows: "[false]" }, { name: fl2, shows: "[false]" } ]
    diagnostics:
        - { level: info, marks: 'anchor="$a1"' }
        - { level: info, marks: 'positionFromAnchor="$pos1"' }
steps:
    - { do: drag, name: item1, to: [-2, 5], expect: { showsOf: [ { name: a1, shows: "[(-2, 5)]" } ], renders: { item1: { anchor: [-2, 5] } } } }
    - { do: drag, name: item2, to: [4, -5], expect: { showsOf: [ { name: a2, shows: "[(4, -5)]" } ], renders: { item2: { anchor: [4, -5] } } } }
    - { do: typeMath, name: a1, value: "(6,7)", expect: { renders: { item1: { anchor: [6, 7] } } } }
    - { do: typeMath, name: a2, value: "(8,9)", expect: { renders: { item2: { anchor: [8, 9] } } } }
    - { do: typeText, name: pos1, value: lowerLeft, expect: { renders: { item1: { positionFromAnchor: lowerleft } } } }
    - { do: typeText, name: pos2, value: lowerRight, expect: { renders: { item2: { positionFromAnchor: lowerright } } } }
    - { do: setBoolean, name: d1, value: false, expect: { renders: { item1: { movable: false } } } }
    - { do: setBoolean, name: d2, value: false, expect: { renders: { item2: { movable: false } } } }
    - { do: drag, name: item1, to: [-10, -9], expect: { renders: { item1: { anchor: [6, 7] } } } }
    - { do: drag, name: item2, to: [-8, -7], expect: { renders: { item2: { anchor: [8, 9] } } } }
    - { do: setBoolean, name: d1, value: true, expect: { renders: { item1: { movable: true } } } }
    - { do: setBoolean, name: d2, value: true, expect: { renders: { item2: { movable: true } } } }
    - { do: drag, name: item1, to: [-10, -9], expect: { renders: { item1: { anchor: [-10, -9] } } } }
    - { do: drag, name: item2, to: [-8, -7], expect: { renders: { item2: { anchor: [-8, -7] } } } }
    - { do: setBoolean, name: fl1, value: true, expect: { renders: { item1: { movable: false } } } }
    - { do: setBoolean, name: fl2, value: true, expect: { renders: { item2: { movable: false } } } }
    - { do: typeMath, name: a1, value: "(1,2)", expect: { renders: { item1: { anchor: [1, 2] } } } }
    - { do: typeMath, name: a2, value: "(3,4)", expect: { renders: { item2: { anchor: [-8, -7] } } } }
    - { do: drag, name: item1, to: [4, 6], expect: { renders: { item1: { anchor: [1, 2] } } } }
    - { do: drag, name: item2, to: [7, 8], expect: { renders: { item2: { anchor: [-8, -7] } } } }
    - { do: typeText, name: pos1, value: top, expect: { renders: { item1: { positionFromAnchor: top } } } }
    - { do: typeText, name: pos2, value: bottom, expect: { renders: { item2: { positionFromAnchor: lowerright } } } }
    - { do: setBoolean, name: f1, value: true, expect: { renders: { item1: { movable: false } } } }
    - { do: setBoolean, name: f2, value: true, expect: { showsOf: [ { name: f2, shows: "[true]" } ], renders: { item2: { movable: false } } } }
    - { do: typeMath, name: a1, value: "(5,6)", expect: { renders: { item1: { anchor: [5, 6] } } } }
    - { do: typeMath, name: a2, value: "(7,8)", expect: { renders: { item2: { anchor: [-8, -7] } } } }
    - { do: typeText, name: pos1, value: right, expect: { renders: { item1: { positionFromAnchor: right } } } }
    - { do: typeText, name: pos2, value: left, expect: { renders: { item2: { positionFromAnchor: lowerright } } } }
    - { do: setBoolean, name: fl1, value: false, expect: { renders: { item1: { movable: false } } } }
    - { do: drag, name: item1, to: [2, 2], expect: { showsOf: [ { name: a1, shows: "[(5, 6)]" } ], renders: { item1: { anchor: [5, 6] } } } }
    - { do: setBoolean, name: fl2, value: false, expect: { showsOf: [ { name: fl2, shows: "[true]" } ], renders: { item2: { movable: false } } } }
    - { do: drag, name: item2, to: [3, 3], expect: { renders: { item2: { anchor: [-8, -7] } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "anchor=\"$a1\""'
            - 'no info at "positionFromAnchor=\"$pos1\""'
    cells:
        ref: "#5180, #4238"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "anchor=\"$a1\""'
            - 'no info at "positionFromAnchor=\"$pos1\""'
```

```yaml case
name: a number's anchor, position, draggable, fixed and fixLocation from inputs, and inputs bound to each of them
principle: [ATTRIBUTES-1.2, INTERACTION-1.1, INHERITANCE-1.1, INHERITANCE-1.2, INHERITANCE-1.3]
doenetML: |
    <graph>
        <number name="item1" anchor="$a1" positionFromAnchor="$pos1" draggable="$d1" fixed="$f1" fixLocation="$fl1">3</number>
        <number name="item2">5</number>
    </graph>
    <mathInput name="a1" prefill="(1,3)"/><mathInput name="a2" bindValueTo="$item2.anchor"/>
    <textInput name="pos1" prefill="upperRight"/><textInput name="pos2" bindValueTo="$item2.positionFromAnchor"/>
    <booleanInput name="d1" prefill="true"/><booleanInput name="d2" bindValueTo="$item2.draggable"/>
    <booleanInput name="f1"/><booleanInput name="f2" bindValueTo="$item2.fixed"/>
    <booleanInput name="fl1"/><booleanInput name="fl2" bindValueTo="$item2.fixLocation"/>
expect:
    renders:
        item1: { kind: number, anchor: [1, 3], positionFromAnchor: upperright, movable: true }
        item2: { kind: number, anchor: [0, 0], positionFromAnchor: center, movable: true }
    showsOf: [ { name: pos2, shows: "[center]" }, { name: d2, shows: "[true]" }, { name: f2, shows: "[false]" }, { name: fl2, shows: "[false]" } ]
    diagnostics:
        - { level: info, marks: 'anchor="$a1"' }
        - { level: info, marks: 'positionFromAnchor="$pos1"' }
steps:
    - { do: drag, name: item1, to: [-2, 5], expect: { showsOf: [ { name: a1, shows: "[(-2, 5)]" } ], renders: { item1: { anchor: [-2, 5] } } } }
    - { do: drag, name: item2, to: [4, -5], expect: { showsOf: [ { name: a2, shows: "[(4, -5)]" } ], renders: { item2: { anchor: [4, -5] } } } }
    - { do: typeMath, name: a1, value: "(6,7)", expect: { renders: { item1: { anchor: [6, 7] } } } }
    - { do: typeMath, name: a2, value: "(8,9)", expect: { renders: { item2: { anchor: [8, 9] } } } }
    - { do: typeText, name: pos1, value: lowerLeft, expect: { renders: { item1: { positionFromAnchor: lowerleft } } } }
    - { do: typeText, name: pos2, value: lowerRight, expect: { renders: { item2: { positionFromAnchor: lowerright } } } }
    - { do: setBoolean, name: d1, value: false, expect: { renders: { item1: { movable: false } } } }
    - { do: setBoolean, name: d2, value: false, expect: { renders: { item2: { movable: false } } } }
    - { do: drag, name: item1, to: [-10, -9], expect: { renders: { item1: { anchor: [6, 7] } } } }
    - { do: drag, name: item2, to: [-8, -7], expect: { renders: { item2: { anchor: [8, 9] } } } }
    - { do: setBoolean, name: d1, value: true, expect: { renders: { item1: { movable: true } } } }
    - { do: setBoolean, name: d2, value: true, expect: { renders: { item2: { movable: true } } } }
    - { do: drag, name: item1, to: [-10, -9], expect: { renders: { item1: { anchor: [-10, -9] } } } }
    - { do: drag, name: item2, to: [-8, -7], expect: { renders: { item2: { anchor: [-8, -7] } } } }
    - { do: setBoolean, name: fl1, value: true, expect: { renders: { item1: { movable: false } } } }
    - { do: setBoolean, name: fl2, value: true, expect: { renders: { item2: { movable: false } } } }
    - { do: typeMath, name: a1, value: "(1,2)", expect: { renders: { item1: { anchor: [1, 2] } } } }
    - { do: typeMath, name: a2, value: "(3,4)", expect: { renders: { item2: { anchor: [-8, -7] } } } }
    - { do: drag, name: item1, to: [4, 6], expect: { renders: { item1: { anchor: [1, 2] } } } }
    - { do: drag, name: item2, to: [7, 8], expect: { renders: { item2: { anchor: [-8, -7] } } } }
    - { do: typeText, name: pos1, value: top, expect: { renders: { item1: { positionFromAnchor: top } } } }
    - { do: typeText, name: pos2, value: bottom, expect: { renders: { item2: { positionFromAnchor: lowerright } } } }
    - { do: setBoolean, name: f1, value: true, expect: { renders: { item1: { movable: false } } } }
    - { do: setBoolean, name: f2, value: true, expect: { showsOf: [ { name: f2, shows: "[true]" } ], renders: { item2: { movable: false } } } }
    - { do: typeMath, name: a1, value: "(5,6)", expect: { renders: { item1: { anchor: [5, 6] } } } }
    - { do: typeMath, name: a2, value: "(7,8)", expect: { renders: { item2: { anchor: [-8, -7] } } } }
    - { do: typeText, name: pos1, value: right, expect: { renders: { item1: { positionFromAnchor: right } } } }
    - { do: typeText, name: pos2, value: left, expect: { renders: { item2: { positionFromAnchor: lowerright } } } }
    - { do: setBoolean, name: fl1, value: false, expect: { renders: { item1: { movable: false } } } }
    - { do: drag, name: item1, to: [2, 2], expect: { showsOf: [ { name: a1, shows: "[(5, 6)]" } ], renders: { item1: { anchor: [5, 6] } } } }
    - { do: setBoolean, name: fl2, value: false, expect: { showsOf: [ { name: fl2, shows: "[true]" } ], renders: { item2: { movable: false } } } }
    - { do: drag, name: item2, to: [3, 3], expect: { renders: { item2: { anchor: [-8, -7] } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "anchor=\"$a1\""'
            - 'no info at "positionFromAnchor=\"$pos1\""'
    cells:
        ref: "#5180, #4238"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "anchor=\"$a1\""'
            - 'no info at "positionFromAnchor=\"$pos1\""'
```

```yaml case
name: a label written in a graph is drawn at its anchor, with its math, and a drag moves the point it is anchored at
doenetML: |
    <graph>
        <point name="P">(2,3)</point>
        <label name="l" anchor="$P" positionFromAnchor="right">height <m>h</m></label>
        <label name="k">origin</label>
    </graph>
expect:
    shows: "[graph: point, label, label]"
    renders:
        l: { kind: label, anchor: [2, 3], positionFromAnchor: right, text: height h, movable: true }
        k: { anchor: [0, 0], positionFromAnchor: center, text: origin }
steps:
    - do: drag
      name: l
      to: [-1, -2]
      expect:
          renders:
              P: { coords: [-1, -2] }
              l: { anchor: [-1, -2] }
```

```yaml case
name: an input placed at an anchor is dragged by it, and follows the position given
doenetML: |
    <graph>
        <textInput name="ti" anchor="(3,4)" positionFromAnchor="$pos" prefill="q"/>
        <mathInput name="mi" anchor="(1,2)"/>
        <booleanInput name="bi" anchor="(5,6)" draggable="false"/>
    </graph>
    <textInput name="pos" prefill="left"/>
expect:
    renders:
        ti: { anchor: [3, 4], positionFromAnchor: left, movable: true }
        mi: { anchor: [1, 2], positionFromAnchor: center, movable: true }
        bi: { anchor: [5, 6], movable: false }
    diagnostics:
        - { level: info, marks: 'positionFromAnchor="$pos"' }
steps:
    - do: drag
      name: ti
      to: [-1, -2]
      expect:
          renders:
              ti: { anchor: [-1, -2] }
    - do: drag
      name: mi
      to: [-3, 0]
      expect:
          renders:
              mi: { anchor: [-3, 0] }
    - do: drag
      name: bi
      to: [0, 0]
      expect:
          renders:
              bi: { anchor: [5, 6] }
    - do: typeText
      name: pos
      value: Top
      expect:
          renders:
              ti: { positionFromAnchor: top }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "positionFromAnchor=\"$pos\""'
    cells:
        ref: "#4238"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "positionFromAnchor=\"$pos\""'
```

```yaml case
name: an input's anchor, read outside the graph or made into coords, follows a drag of the input
doenetML: |
    <graph><mathInput name="mi" anchor="(3,4)" positionFromAnchor="upperRight" prefill="x"/></graph>
    <p name="p">$mi.anchor <coords extend="$mi.anchor"/></p>
expect:
    showsOf: [{ name: p, shows: "(3, 4) (3, 4)" }]
    renders: { mi: { anchor: [3, 4], positionFromAnchor: upperright } }
steps:
    - do: drag
      name: mi
      to: [1, 2]
      expect:
          showsOf: [{ name: p, shows: "(1, 2) (1, 2)" }]
          renders: { mi: { anchor: [1, 2], positionFromAnchor: upperright } }
```

```yaml case
name: an input's and a button's disabled may change where they are held by fixLocation, not by fixed
principle: [INHERITANCE-1.1, INHERITANCE-1.2]
doenetML: |
    <graph>
        <textInput name="ti" fixLocation fixed="$f"/>
        <updateValue name="uv" target="$n" newValue="2" fixLocation fixed="$f"/>
        <textInput name="ti2" disabled="$d" fixed/>
    </graph>
    <number name="n">1</number>
    <booleanInput name="f"/><booleanInput name="d"/>
    <booleanInput name="bt" bindValueTo="$ti.disabled"/><booleanInput name="bu" bindValueTo="$uv.disabled"/>
expect:
    references:
        - { ref: $ti.disabled, value: false }
        - { ref: $uv.disabled, value: false }
        - { ref: $ti2.disabled, value: false }
steps:
    - do: setBoolean
      name: bt
      value: true
      expect:
          references: [{ ref: $ti.disabled, value: true }]
    - do: setBoolean
      name: bu
      value: true
      expect:
          references: [{ ref: $uv.disabled, value: true }]
    - do: setBoolean
      name: f
      value: true
      expect: {}
    - do: setBoolean
      name: bt
      value: false
      expect:
          references: [{ ref: $ti.disabled, value: true }]
    - do: setBoolean
      name: bu
      value: false
      expect:
          references: [{ ref: $uv.disabled, value: true }]
    - do: setBoolean
      name: d
      value: true
      expect:
          references: [{ ref: $ti2.disabled, value: true }]
```

```yaml case
name: a button placed at an anchor is dragged by it
doenetML: |
    <number name="n">1</number>
    <graph>
        <updateValue name="uv" target="$n" newValue="$n+1" anchor="(1,1)" positionFromAnchor="top"><label>add</label></updateValue>
        <callAction name="ca" target="$uv" actionName="updateValue"/>
        <triggerSet name="ts" anchor="(2,1)" fixed/>
    </graph>
expect:
    renders:
        uv: { anchor: [1, 1], positionFromAnchor: top, movable: true }
        ca: { anchor: [0, 0], positionFromAnchor: center, movable: true }
        ts: { anchor: [2, 1], movable: false }
steps:
    - do: drag
      name: uv
      to: [-1, -2]
      expect:
          renders:
              uv: { anchor: [-1, -2] }
    - do: drag
      name: ca
      to: [3, 0]
      expect:
          renders:
              ca: { anchor: [3, 0] }
    - do: drag
      name: ts
      to: [3, 3]
      expect:
          renders:
              ts: { anchor: [2, 1] }
```

```yaml case
name: an update-value button's anchor, position, draggable, disabled, fixed and fixLocation from inputs, and inputs bound to them
principle: [INHERITANCE-1.1, INHERITANCE-1.2, INHERITANCE-1.3]
doenetML: |
    <number name="n">1</number>
    <graph>
        <updateValue name="item1" anchor="$a1" positionFromAnchor="$pos1" draggable="$d1" disabled="$dis1" fixed="$f1" fixLocation="$fl1" target="$n" newValue="$n+1"><label>increment</label></updateValue>
        <updateValue name="item2" target="$n" newValue="$n-1"><label>decrement</label></updateValue>
    </graph>
    <mathInput name="a1" prefill="(1,3)"/><mathInput name="a2" bindValueTo="$item2.anchor"/>
    <textInput name="pos1" prefill="upperRight"/><textInput name="pos2" bindValueTo="$item2.positionFromAnchor"/>
    <booleanInput name="d1" prefill="true"/><booleanInput name="d2" bindValueTo="$item2.draggable"/>
    <booleanInput name="dis1" prefill="true"/><booleanInput name="dis2" bindValueTo="$item2.disabled"/>
    <booleanInput name="f1"/><booleanInput name="f2" bindValueTo="$item2.fixed"/>
    <booleanInput name="fl1"/><booleanInput name="fl2" bindValueTo="$item2.fixLocation"/>
expect:
    renders:
        item1: { anchor: [1, 3], positionFromAnchor: upperright, movable: true }
        item2: { anchor: [0, 0], positionFromAnchor: center, movable: true }
    references:
        - { ref: $item1.disabled, value: true }
        - { ref: $item2.disabled, value: false }
    diagnostics:
        - { level: info, marks: 'anchor="$a1"' }
        - { level: info, marks: 'positionFromAnchor="$pos1"' }
steps:
    - { do: drag, name: item1, to: [-2, 3], expect: { showsOf: [ { name: a1, shows: "[(-2, 3)]" } ], renders: { item1: { anchor: [-2, 3] } } } }
    - { do: drag, name: item2, to: [4, -5], expect: { showsOf: [ { name: a2, shows: "[(4, -5)]" } ], renders: { item2: { anchor: [4, -5] } } } }
    - { do: typeMath, name: a1, value: "(6,7)", expect: { renders: { item1: { anchor: [6, 7] } } } }
    - { do: typeMath, name: a2, value: "(8,9)", expect: { renders: { item2: { anchor: [8, 9] } } } }
    - { do: typeText, name: pos1, value: lowerLeft, expect: { renders: { item1: { positionFromAnchor: lowerleft } } } }
    - { do: typeText, name: pos2, value: lowerRight, expect: { renders: { item2: { positionFromAnchor: lowerright } } } }
    - { do: setBoolean, name: d1, value: false, expect: { renders: { item1: { movable: false } } } }
    - { do: setBoolean, name: d2, value: false, expect: { renders: { item2: { movable: false } } } }
    - { do: drag, name: item1, to: [-10, -9], expect: { renders: { item1: { anchor: [6, 7] } } } }
    - { do: drag, name: item2, to: [-8, -7], expect: { renders: { item2: { anchor: [8, 9] } } } }
    - { do: setBoolean, name: d1, value: true, expect: { renders: { item1: { movable: true } } } }
    - { do: setBoolean, name: d2, value: true, expect: { renders: { item2: { movable: true } } } }
    - { do: drag, name: item1, to: [-10, -9], expect: { renders: { item1: { anchor: [-10, -9] } } } }
    - { do: drag, name: item2, to: [-8, -7], expect: { renders: { item2: { anchor: [-8, -7] } } } }
    - { do: setBoolean, name: fl1, value: true, expect: { renders: { item1: { movable: false } } } }
    - { do: setBoolean, name: fl2, value: true, expect: { renders: { item2: { movable: false } } } }
    - { do: typeMath, name: a1, value: "(1,2)", expect: { renders: { item1: { anchor: [1, 2] } } } }
    - { do: typeMath, name: a2, value: "(3,4)", expect: { renders: { item2: { anchor: [-8, -7] } } } }
    - { do: drag, name: item1, to: [4, 6], expect: { renders: { item1: { anchor: [1, 2] } } } }
    - { do: drag, name: item2, to: [7, 8], expect: { renders: { item2: { anchor: [-8, -7] } } } }
    - { do: typeText, name: pos1, value: top, expect: { renders: { item1: { positionFromAnchor: top } } } }
    - { do: typeText, name: pos2, value: bottom, expect: { renders: { item2: { positionFromAnchor: lowerright } } } }
    - { do: setBoolean, name: dis1, value: false, expect: { references: [ { ref: $item1.disabled, value: false } ] } }
    - { do: setBoolean, name: dis2, value: true, expect: { references: [ { ref: $item2.disabled, value: true } ] } }
    - { do: setBoolean, name: f1, value: true, expect: { renders: { item1: { movable: false } } } }
    - { do: setBoolean, name: f2, value: true, expect: { renders: { item2: { movable: false } } } }
    - { do: typeMath, name: a1, value: "(5,6)", expect: { renders: { item1: { anchor: [5, 6] } } } }
    - { do: typeMath, name: a2, value: "(7,8)", expect: { renders: { item2: { anchor: [-8, -7] } } } }
    - { do: typeText, name: pos1, value: right, expect: { renders: { item1: { positionFromAnchor: right } } } }
    - { do: typeText, name: pos2, value: left, expect: { renders: { item2: { positionFromAnchor: lowerright } } } }
    - { do: setBoolean, name: dis1, value: true, expect: { references: [ { ref: $item1.disabled, value: true } ] } }
    - { do: setBoolean, name: dis2, value: false, expect: { references: [ { ref: $item2.disabled, value: true } ] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "anchor=\"$a1\""'
            - 'no info at "positionFromAnchor=\"$pos1\""'
    cells:
        ref: "#5180, #4238"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "anchor=\"$a1\""'
            - 'no info at "positionFromAnchor=\"$pos1\""'
```

```yaml case
name: a text input's anchor, position, draggable, disabled, fixed and fixLocation from inputs, and inputs bound to each of them
doenetML: |
    <graph>
        <textInput name="ti" anchor="$a" positionFromAnchor="$pos" draggable="$d" disabled="$dis" fixed="$f" fixLocation="$fl"><label>one</label></textInput>
        <textInput name="u"><label>two</label></textInput>
    </graph>
    <mathInput name="a" prefill="(1,3)"/><textInput name="pos" prefill="upperRight"/>
    <booleanInput name="d" prefill="true"/><booleanInput name="dis" prefill="true"/><booleanInput name="f"/><booleanInput name="fl"/>
    <mathInput name="ba" bindValueTo="$u.anchor"/><textInput name="bpos" bindValueTo="$u.positionFromAnchor"/>
    <booleanInput name="bd" bindValueTo="$u.draggable"/><booleanInput name="bdis" bindValueTo="$u.disabled"/>
    <booleanInput name="bf" bindValueTo="$u.fixed"/><booleanInput name="bfl" bindValueTo="$u.fixLocation"/>
expect:
    renders:
        ti: { anchor: [1, 3], positionFromAnchor: upperright, movable: true }
        u: { anchor: [0, 0], positionFromAnchor: center, movable: true }
    references:
        - { ref: $ti.disabled, value: true }
        - { ref: $u.disabled, value: false }
    diagnostics:
        - { level: info, marks: 'anchor="$a"' }
        - { level: info, marks: 'positionFromAnchor="$pos"' }
steps:
    - do: drag
      name: ti
      to: [-2, 3]
      expect:
          showsOf: [{ name: a, shows: "[(-2, 3)]" }]
          renders:
              ti: { anchor: [-2, 3] }
    - do: drag
      name: u
      to: [4, -5]
      expect:
          showsOf: [{ name: ba, shows: "[(4, -5)]" }]
          renders:
              u: { anchor: [4, -5] }
    - do: typeMath
      name: a
      value: "(6,7)"
      expect:
          renders:
              ti: { anchor: [6, 7] }
    - do: typeMath
      name: ba
      value: "(8,9)"
      expect:
          renders:
              u: { anchor: [8, 9] }
    - do: typeText
      name: pos
      value: lowerLeft
      expect:
          renders:
              ti: { positionFromAnchor: lowerleft }
    - do: typeText
      name: bpos
      value: lowerRight
      expect:
          renders:
              u: { positionFromAnchor: lowerright }
    - do: setBoolean
      name: d
      value: false
      expect:
          renders:
              ti: { movable: false }
    - do: setBoolean
      name: bd
      value: false
      expect:
          renders:
              u: { movable: false }
    - do: drag
      name: ti
      to: [-10, -9]
      expect:
          renders:
              ti: { anchor: [6, 7] }
    - do: drag
      name: u
      to: [-8, -7]
      expect:
          renders:
              u: { anchor: [8, 9] }
    - do: setBoolean
      name: d
      value: true
      expect:
          renders:
              ti: { movable: true }
    - do: setBoolean
      name: bd
      value: true
      expect:
          renders:
              u: { movable: true }
    - do: drag
      name: ti
      to: [-10, -9]
      expect:
          renders:
              ti: { anchor: [-10, -9] }
    - do: drag
      name: u
      to: [-8, -7]
      expect:
          renders:
              u: { anchor: [-8, -7] }
    - do: setBoolean
      name: fl
      value: true
      expect:
          renders:
              ti: { movable: false }
    - do: setBoolean
      name: bfl
      value: true
      expect:
          renders:
              u: { movable: false }
    - do: typeMath
      name: a
      value: "(1,2)"
      expect:
          renders:
              ti: { anchor: [1, 2] }
    - do: typeMath
      name: ba
      value: "(3,4)"
      expect:
          renders:
              u: { anchor: [-8, -7] }
    - do: drag
      name: ti
      to: [4, 6]
      expect:
          renders:
              ti: { anchor: [1, 2] }
    - do: drag
      name: u
      to: [7, 8]
      expect:
          renders:
              u: { anchor: [-8, -7] }
    - do: typeText
      name: pos
      value: top
      expect:
          renders:
              ti: { positionFromAnchor: top }
    - do: typeText
      name: bpos
      value: bottom
      expect:
          renders:
              u: { positionFromAnchor: lowerright }
    - do: setBoolean
      name: dis
      value: false
      expect:
          references: [{ ref: $ti.disabled, value: false }]
    - do: setBoolean
      name: bdis
      value: true
      expect:
          references: [{ ref: $u.disabled, value: true }]
    - do: setBoolean
      name: f
      value: true
      expect:
          renders:
              ti: { movable: false }
    - do: setBoolean
      name: bf
      value: true
      expect:
          renders:
              u: { movable: false }
    - do: typeMath
      name: a
      value: "(5,6)"
      expect:
          renders:
              ti: { anchor: [5, 6] }
    - do: typeMath
      name: ba
      value: "(7,8)"
      expect:
          renders:
              u: { anchor: [-8, -7] }
    - do: typeText
      name: pos
      value: right
      expect:
          renders:
              ti: { positionFromAnchor: right }
    - do: typeText
      name: bpos
      value: left
      expect:
          renders:
              u: { positionFromAnchor: lowerright }
    - do: setBoolean
      name: dis
      value: true
      expect:
          references: [{ ref: $ti.disabled, value: true }]
    - do: setBoolean
      name: bdis
      value: false
      expect:
          references: [{ ref: $u.disabled, value: true }]
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "anchor=\"$a\""'
            - 'no info at "positionFromAnchor=\"$pos\""'
    cells:
        ref: "#5180, #4238"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "anchor=\"$a\""'
            - 'no info at "positionFromAnchor=\"$pos\""'
```

```yaml case
name: a boolean input's anchor, position, draggable, disabled, fixed and fixLocation from inputs, and inputs bound to each of them
doenetML: |
    <graph>
        <booleanInput name="ti" anchor="$a" positionFromAnchor="$pos" draggable="$d" disabled="$dis" fixed="$f" fixLocation="$fl"><label>one</label></booleanInput>
        <booleanInput name="u"><label>two</label></booleanInput>
    </graph>
    <mathInput name="a" prefill="(1,3)"/><textInput name="pos" prefill="upperRight"/>
    <booleanInput name="d" prefill="true"/><booleanInput name="dis" prefill="true"/><booleanInput name="f"/><booleanInput name="fl"/>
    <mathInput name="ba" bindValueTo="$u.anchor"/><textInput name="bpos" bindValueTo="$u.positionFromAnchor"/>
    <booleanInput name="bd" bindValueTo="$u.draggable"/><booleanInput name="bdis" bindValueTo="$u.disabled"/>
    <booleanInput name="bf" bindValueTo="$u.fixed"/><booleanInput name="bfl" bindValueTo="$u.fixLocation"/>
expect:
    renders:
        ti: { anchor: [1, 3], positionFromAnchor: upperright, movable: true }
        u: { anchor: [0, 0], positionFromAnchor: center, movable: true }
    references:
        - { ref: $ti.disabled, value: true }
        - { ref: $u.disabled, value: false }
    diagnostics:
        - { level: info, marks: 'anchor="$a"' }
        - { level: info, marks: 'positionFromAnchor="$pos"' }
steps:
    - do: drag
      name: ti
      to: [-2, 3]
      expect:
          showsOf: [{ name: a, shows: "[(-2, 3)]" }]
          renders:
              ti: { anchor: [-2, 3] }
    - do: drag
      name: u
      to: [4, -5]
      expect:
          showsOf: [{ name: ba, shows: "[(4, -5)]" }]
          renders:
              u: { anchor: [4, -5] }
    - do: typeMath
      name: a
      value: "(6,7)"
      expect:
          renders:
              ti: { anchor: [6, 7] }
    - do: typeMath
      name: ba
      value: "(8,9)"
      expect:
          renders:
              u: { anchor: [8, 9] }
    - do: typeText
      name: pos
      value: lowerLeft
      expect:
          renders:
              ti: { positionFromAnchor: lowerleft }
    - do: typeText
      name: bpos
      value: lowerRight
      expect:
          renders:
              u: { positionFromAnchor: lowerright }
    - do: setBoolean
      name: d
      value: false
      expect:
          renders:
              ti: { movable: false }
    - do: setBoolean
      name: bd
      value: false
      expect:
          renders:
              u: { movable: false }
    - do: drag
      name: ti
      to: [-10, -9]
      expect:
          renders:
              ti: { anchor: [6, 7] }
    - do: drag
      name: u
      to: [-8, -7]
      expect:
          renders:
              u: { anchor: [8, 9] }
    - do: setBoolean
      name: d
      value: true
      expect:
          renders:
              ti: { movable: true }
    - do: setBoolean
      name: bd
      value: true
      expect:
          renders:
              u: { movable: true }
    - do: drag
      name: ti
      to: [-10, -9]
      expect:
          renders:
              ti: { anchor: [-10, -9] }
    - do: drag
      name: u
      to: [-8, -7]
      expect:
          renders:
              u: { anchor: [-8, -7] }
    - do: setBoolean
      name: fl
      value: true
      expect:
          renders:
              ti: { movable: false }
    - do: setBoolean
      name: bfl
      value: true
      expect:
          renders:
              u: { movable: false }
    - do: typeMath
      name: a
      value: "(1,2)"
      expect:
          renders:
              ti: { anchor: [1, 2] }
    - do: typeMath
      name: ba
      value: "(3,4)"
      expect:
          renders:
              u: { anchor: [-8, -7] }
    - do: drag
      name: ti
      to: [4, 6]
      expect:
          renders:
              ti: { anchor: [1, 2] }
    - do: drag
      name: u
      to: [7, 8]
      expect:
          renders:
              u: { anchor: [-8, -7] }
    - do: typeText
      name: pos
      value: top
      expect:
          renders:
              ti: { positionFromAnchor: top }
    - do: typeText
      name: bpos
      value: bottom
      expect:
          renders:
              u: { positionFromAnchor: lowerright }
    - do: setBoolean
      name: dis
      value: false
      expect:
          references: [{ ref: $ti.disabled, value: false }]
    - do: setBoolean
      name: bdis
      value: true
      expect:
          references: [{ ref: $u.disabled, value: true }]
    - do: setBoolean
      name: f
      value: true
      expect:
          renders:
              ti: { movable: false }
    - do: setBoolean
      name: bf
      value: true
      expect:
          renders:
              u: { movable: false }
    - do: typeMath
      name: a
      value: "(5,6)"
      expect:
          renders:
              ti: { anchor: [5, 6] }
    - do: typeMath
      name: ba
      value: "(7,8)"
      expect:
          renders:
              u: { anchor: [-8, -7] }
    - do: typeText
      name: pos
      value: right
      expect:
          renders:
              ti: { positionFromAnchor: right }
    - do: typeText
      name: bpos
      value: left
      expect:
          renders:
              u: { positionFromAnchor: lowerright }
    - do: setBoolean
      name: dis
      value: true
      expect:
          references: [{ ref: $ti.disabled, value: true }]
    - do: setBoolean
      name: bdis
      value: false
      expect:
          references: [{ ref: $u.disabled, value: true }]
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "anchor=\"$a\""'
            - 'no info at "positionFromAnchor=\"$pos\""'
    cells:
        ref: "#5180, #4238"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "anchor=\"$a\""'
            - 'no info at "positionFromAnchor=\"$pos\""'
```

```yaml case
principle: [ATTRIBUTES-1.2, INTERACTION-1.1, INHERITANCE-1.1, INHERITANCE-1.2]
name: a callAction and a triggerSet take their anchor, position and draggable from inputs or bound to inputs, and fixLocation and fixed hold them as they hold a text
doenetML: |
    <number name="n">1</number>
    <setup><updateValue name="uv" target="$n" newValue="$n+1"/></setup>
    <graph>
        <callAction name="c1" target="$uv" actionName="updateValue" anchor="$a" positionFromAnchor="$pos" draggable="$d" fixLocation="$fl" fixed="$f"><label>c1</label></callAction>
        <triggerSet name="t1" anchor="$a" positionFromAnchor="$pos" draggable="$d" fixLocation="$fl" fixed="$f"><label>t1</label><updateValue target="$n" newValue="$n+1"/></triggerSet>
        <callAction name="c2" target="$uv" actionName="updateValue"><label>c2</label></callAction>
        <triggerSet name="t2"><label>t2</label><updateValue target="$n" newValue="$n+1"/></triggerSet>
    </graph>
    <p name="p1"><mathInput name="a" prefill="(1,3)"/> <textInput name="pos" prefill="upperRight"/> <booleanInput name="d" prefill="true"/></p>
    <p name="pc2"><mathInput name="ba" bindValueTo="$c2.anchor"/> <textInput name="bpos" bindValueTo="$c2.positionFromAnchor"/> <booleanInput name="bd" bindValueTo="$c2.draggable"/> <booleanInput name="bdis" bindValueTo="$c2.disabled"/> <booleanInput name="bfl" bindValueTo="$c2.fixLocation"/> <booleanInput name="bf" bindValueTo="$c2.fixed"/></p>
    <p name="pt2"><mathInput name="tba" bindValueTo="$t2.anchor"/> <textInput name="tbpos" bindValueTo="$t2.positionFromAnchor"/> <booleanInput name="tbd" bindValueTo="$t2.draggable"/> <booleanInput name="tbdis" bindValueTo="$t2.disabled"/> <booleanInput name="tbfl" bindValueTo="$t2.fixLocation"/> <booleanInput name="tbf" bindValueTo="$t2.fixed"/></p>
    <booleanInput name="fl"/><booleanInput name="f"/>
expect:
    renders:
        c1: { anchor: [1, 3], positionFromAnchor: upperright, movable: true }
        t1: { anchor: [1, 3], positionFromAnchor: upperright, movable: true }
        c2: { anchor: [0, 0], positionFromAnchor: center, movable: true }
        t2: { anchor: [0, 0], positionFromAnchor: center, movable: true }
    references:
        - { ref: $c2.disabled, value: false }
        - { ref: $t2.disabled, value: false }
    diagnostics:
        - { level: info, marks: 'anchor="$a"' }
        - { level: info, marks: 'positionFromAnchor="$pos"' }
        - { level: info, marks: 'anchor="$a"' }
        - { level: info, marks: 'positionFromAnchor="$pos"' }
steps:
    - { do: drag, name: c1, to: [-2, 3], expect: { showsOf: [{ name: p1, shows: "[(-2, 3)] [upperRight] [true]" }], renders: { c1: { anchor: [-2, 3] }, t1: { anchor: [-2, 3] } } } }
    - { do: drag, name: t1, to: [-1, 4], expect: { showsOf: [{ name: p1, shows: "[(-1, 4)] [upperRight] [true]" }], renders: { c1: { anchor: [-1, 4] }, t1: { anchor: [-1, 4] } } } }
    - { do: drag, name: c2, to: [4, -5], expect: { showsOf: [{ name: pc2, shows: "[(4, -5)] [center] [true] [false] [false] [false]" }], renders: { c2: { anchor: [4, -5] } } } }
    - { do: drag, name: t2, to: [3, -2], expect: { showsOf: [{ name: pt2, shows: "[(3, -2)] [center] [true] [false] [false] [false]" }], renders: { t2: { anchor: [3, -2] } } } }
    - { do: typeMath, name: a, value: "(6,7)", expect: { renders: { c1: { anchor: [6, 7] }, t1: { anchor: [6, 7] } } } }
    - { do: typeMath, name: ba, value: "(8,9)", expect: { renders: { c2: { anchor: [8, 9] } } } }
    - { do: typeMath, name: tba, value: "(7,7)", expect: { renders: { t2: { anchor: [7, 7] } } } }
    - { do: typeText, name: pos, value: lowerLeft, expect: { renders: { c1: { positionFromAnchor: lowerleft }, t1: { positionFromAnchor: lowerleft } } } }
    - { do: typeText, name: bpos, value: lowerRight, expect: { renders: { c2: { positionFromAnchor: lowerright } } } }
    - { do: typeText, name: tbpos, value: lowerRight, expect: { renders: { t2: { positionFromAnchor: lowerright } } } }
    - { do: setBoolean, name: d, value: false, expect: { renders: { c1: { movable: false }, t1: { movable: false } } } }
    - { do: setBoolean, name: bd, value: false, expect: { renders: { c2: { movable: false } } } }
    - { do: setBoolean, name: tbd, value: false, expect: { renders: { t2: { movable: false } } } }
    - { do: drag, name: c1, to: [-10, -9], expect: { renders: { c1: { anchor: [6, 7] } } } }
    - { do: drag, name: t2, to: [-10, -9], expect: { renders: { t2: { anchor: [7, 7] } } } }
    - { do: setBoolean, name: d, value: true, expect: { renders: { c1: { movable: true }, t1: { movable: true } } } }
    - { do: setBoolean, name: bd, value: true, expect: { renders: { c2: { movable: true } } } }
    - { do: setBoolean, name: tbd, value: true, expect: { renders: { t2: { movable: true } } } }
    - { do: setBoolean, name: fl, value: true, expect: { renders: { c1: { movable: false }, t1: { movable: false } } } }
    - { do: setBoolean, name: bfl, value: true, expect: { renders: { c2: { movable: false } } } }
    - { do: setBoolean, name: tbfl, value: true, expect: { renders: { t2: { movable: false } } } }
    - { do: typeMath, name: a, value: "(1,2)", expect: { renders: { c1: { anchor: [1, 2] }, t1: { anchor: [1, 2] } } } }
    - { do: typeMath, name: ba, value: "(3,4)", expect: { renders: { c2: { anchor: [8, 9] } } } }
    - { do: typeMath, name: tba, value: "(3,4)", expect: { renders: { t2: { anchor: [7, 7] } } } }
    - { do: drag, name: t1, to: [4, 6], expect: { renders: { c1: { anchor: [1, 2] }, t1: { anchor: [1, 2] } } } }
    - { do: typeText, name: pos, value: top, expect: { renders: { c1: { positionFromAnchor: top }, t1: { positionFromAnchor: top } } } }
    - { do: typeText, name: bpos, value: top, expect: { renders: { c2: { positionFromAnchor: lowerright } } } }
    - { do: typeText, name: tbpos, value: top, expect: { renders: { t2: { positionFromAnchor: lowerright } } } }
    - { do: setBoolean, name: bdis, value: true, expect: { references: [{ ref: $c2.disabled, value: true }] } }
    - { do: setBoolean, name: tbdis, value: true, expect: { references: [{ ref: $t2.disabled, value: true }] } }
    - { do: setBoolean, name: f, value: true, expect: { references: [{ ref: $c1.fixed, value: true }, { ref: $t1.fixed, value: true }] } }
    - { do: setBoolean, name: bf, value: true, expect: { references: [{ ref: $c2.fixed, value: true }] } }
    - { do: setBoolean, name: tbf, value: true, expect: { references: [{ ref: $t2.fixed, value: true }] } }
    - { do: typeMath, name: a, value: "(5,6)", expect: { renders: { c1: { anchor: [5, 6] }, t1: { anchor: [5, 6] } } } }
    - { do: typeText, name: pos, value: right, expect: { renders: { c1: { positionFromAnchor: right }, t1: { positionFromAnchor: right } } } }
    - { do: setBoolean, name: bdis, value: false, expect: { references: [{ ref: $c2.disabled, value: true }] } }
    - { do: setBoolean, name: tbdis, value: false, expect: { references: [{ ref: $t2.disabled, value: true }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "anchor=\"$a\""'
            - 'no info at "positionFromAnchor=\"$pos\""'
    cells:
        ref: "#5180, #4238"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "anchor=\"$a\""'
            - 'no info at "positionFromAnchor=\"$pos\""'
```

```yaml case
name: an image placed at an anchor is dragged by it
doenetML: |
    <graph>
        <image name="im" source="x.png" anchor="(1,2)" positionFromAnchor="lowerRight" decorative/>
        <image name="k" source="x.png" fixLocation decorative/>
    </graph>
expect:
    renders:
        im: { kind: image, anchor: [1, 2], positionFromAnchor: lowerright, movable: true }
        k: { anchor: [0, 0], positionFromAnchor: center, movable: false }
steps:
    - do: drag
      name: im
      to: [-3, 4]
      expect:
          renders:
              im: { anchor: [-3, 4] }
    - do: drag
      name: k
      to: [-3, 4]
      expect:
          renders:
              k: { anchor: [0, 0] }
```

```yaml case
name: an anchor, a position and the settings that hold an image, from inputs, and an anchor and draggable changed by inputs bound to them
principle: [ATTRIBUTES-1.2, INTERACTION-1.1]
doenetML: |
    <graph>
        <image name="t" anchor="$a" positionFromAnchor="$pos" draggable="$d" fixed="$f" fixLocation="$fl" source="x.png" decorative/>
        <image name="u" source="x.png" decorative/>
    </graph>
    <mathInput name="a" prefill="(1,3)"/><textInput name="pos" prefill="top"/>
    <booleanInput name="d" prefill="true"/><booleanInput name="f"/><booleanInput name="fl"/>
    <mathInput name="ba" bindValueTo="$u.anchor"/><booleanInput name="bd" bindValueTo="$u.draggable"/>
expect:
    renders:
        t: { anchor: [1, 3], positionFromAnchor: top, movable: true }
        u: { anchor: [0, 0], movable: true }
    diagnostics:
        - { level: info, marks: 'anchor="$a"' }
        - { level: info, marks: 'positionFromAnchor="$pos"' }
steps:
    - do: drag
      name: t
      to: [-2, 3]
      expect:
          showsOf: [{ name: a, shows: "[(-2, 3)]" }]
          renders:
              t: { anchor: [-2, 3] }
    - do: typeMath
      name: a
      value: "(6,7)"
      expect:
          renders:
              t: { anchor: [6, 7] }
    - do: drag
      name: u
      to: [4, 5]
      expect:
          showsOf: [{ name: ba, shows: "[(4, 5)]" }]
          renders:
              u: { anchor: [4, 5] }
    - do: typeMath
      name: ba
      value: "(8,9)"
      expect:
          renders:
              u: { anchor: [8, 9] }
    - do: setBoolean
      name: bd
      value: false
      expect:
          renders:
              u: { movable: false }
    - do: setBoolean
      name: d
      value: false
      expect:
          renders:
              t: { movable: false }
    - do: setBoolean
      name: d
      value: true
      expect:
          renders:
              t: { movable: true }
    - do: setBoolean
      name: f
      value: true
      expect:
          renders:
              t: { movable: false }
    - do: setBoolean
      name: f
      value: false
      expect:
          renders:
              t: { movable: true }
    - do: setBoolean
      name: fl
      value: true
      expect:
          renders:
              t: { movable: false }
    - do: drag
      name: t
      to: [0, 0]
      expect:
          renders:
              t: { anchor: [6, 7] }
    - do: setBoolean
      name: fl
      value: false
      expect:
          renders:
              t: { movable: true }
    - do: drag
      name: t
      to: [0, 0]
      expect:
          renders:
              t: { anchor: [0, 0] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "anchor=\"$a\""'
            - 'no info at "positionFromAnchor=\"$pos\""'
    cells:
        ref: "#5180, #4238"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "anchor=\"$a\""'
            - 'no info at "positionFromAnchor=\"$pos\""'
```

```yaml case
name: an image held by fixLocation or fixed follows the input its anchor is written from, and refuses one bound to it
principle: [INHERITANCE-1.1, INHERITANCE-1.2, INHERITANCE-1.3]
doenetML: |
    <graph>
        <image name="t" anchor="$a" positionFromAnchor="$pos" fixLocation="$fl" fixed="$f" source="x.png" decorative/>
        <image name="u" anchor="(5,5)" positionFromAnchor="left" fixLocation="$fl" fixed="$f" source="x.png" decorative/>
    </graph>
    <mathInput name="a" prefill="(1,3)"/><textInput name="pos" prefill="top"/>
    <booleanInput name="fl" prefill="true"/><booleanInput name="f"/>
    <mathInput name="ba" bindValueTo="$u.anchor"/><textInput name="bpos" bindValueTo="$u.positionFromAnchor"/><booleanInput name="bdis" bindValueTo="$u.disabled"/>
expect:
    renders:
        t: { anchor: [1, 3], positionFromAnchor: top, movable: false }
        u: { anchor: [5, 5], positionFromAnchor: left, movable: false }
    diagnostics:
        - { level: info, marks: 'anchor="$a"' }
        - { level: info, marks: 'positionFromAnchor="$pos"' }
steps:
    - do: typeMath
      name: a
      value: "(6,7)"
      expect:
          renders:
              t: { anchor: [6, 7] }
    - do: typeMath
      name: ba
      value: "(8,9)"
      expect:
          renders:
              u: { anchor: [5, 5] }
    - do: typeText
      name: pos
      value: right
      expect:
          renders:
              t: { positionFromAnchor: right }
    - do: typeText
      name: bpos
      value: right
      expect:
          renders:
              u: { positionFromAnchor: left }
    - do: setBoolean
      name: fl
      value: false
      expect:
          renders:
              u: { movable: true }
    - do: typeText
      name: bpos
      value: top
      expect:
          renders:
              u: { positionFromAnchor: top }
    - do: typeMath
      name: ba
      value: "(2,2)"
      expect:
          renders:
              u: { anchor: [2, 2] }
    - do: setBoolean
      name: f
      value: true
      expect:
          renders:
              u: { movable: false }
    - do: typeMath
      name: ba
      value: "(8,9)"
      expect:
          renders:
              u: { anchor: [2, 2] }
    - do: typeText
      name: bpos
      value: right
      expect:
          renders:
              u: { positionFromAnchor: top }
    - do: setBoolean
      name: bdis
      value: true
      expect:
          references: [{ ref: $u.disabled, value: false }]
    - do: typeMath
      name: a
      value: "(0,1)"
      expect:
          renders:
              t: { anchor: [0, 1] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "anchor=\"$a\""'
            - 'no info at "positionFromAnchor=\"$pos\""'
    cells:
        ref: "#5180, #4238"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "anchor=\"$a\""'
            - 'no info at "positionFromAnchor=\"$pos\""'
```

```yaml case
name: a positionFromAnchor written that isn't a position is an error, and the text is centered
principle: DIAGNOSTICS-2.8
doenetML: <graph><text name="t" anchor="(3,4)" positionFromAnchor="bogus">a</text></graph>
expect:
    renders:
        t: { anchor: [3, 4], positionFromAnchor: center, text: a }
    diagnostics:
        - { level: error, marks: positionFromAnchor="bogus" }
expectedFailures:
    js:
        ref: "#4238"
        reason: "an info at the whole text, not an error at the attribute"
        fails:
            - 'after the load: no error at "positionFromAnchor=\"bogus\""'
            - 'after the load: unexpected info doenet-i0048 at "<text name=\"t\"'
```

```yaml case
name: a positionFromAnchor from a value follows it, and is centered while it isn't a position, with an info at load
principle: [ATTRIBUTES-1.2, DIAGNOSTICS-2.2, DIAGNOSTICS-2.9]
doenetML: |
    <graph><text name="t" anchor="(3,4)" positionFromAnchor="$w">a</text></graph>
    <textInput name="w" prefill="left"/>
expect:
    renders:
        t: { positionFromAnchor: left }
    diagnostics:
        - { level: info, marks: positionFromAnchor="$w" }
steps:
    - do: typeText
      name: w
      value: Top
      expect:
          renders:
              t: { positionFromAnchor: top }
    - do: typeText
      name: w
      value: bogus
      expect:
          renders:
              t: { positionFromAnchor: center }
    - do: typeText
      name: w
      value: right
      expect:
          renders:
              t: { positionFromAnchor: right }
expectedFailures:
    js:
        ref: "#4238"
        reason: "the info is at the whole text, and stays once the value is a position"
        fails:
            - 'no info at "positionFromAnchor=\"$w\""'
            - 'unexpected info doenet-i0048 at "<text name=\"t\" anchor=\"(3,4)\" positionFromAnchor=\"$w\">a</text>"'
    cells:
        ref: "#4238"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "positionFromAnchor=\"$w\""'
```

```yaml case
principle: [graph.anchor, INHERITANCE-1.9]
name: a label drawn again in another graph by a reference keeps its style and shares its anchor, and a drag of either moves both
doenetML: |
    <setup><styleDefinition styleNumber="2" textColor="green"/></setup>
    <graph><label name="m" styleNumber="2" anchor="(3,4)">two: <m>x^3</m></label></graph><graph><label name="ma" extend="$m"/></graph>
expect: { renders: { m: { anchor: [3, 4], textColor: green }, ma: { anchor: [3, 4], textColor: green } } }
steps:
    - { do: drag, name: ma, to: [5, 6], expect: { renders: { m: { anchor: [5, 6] }, ma: { anchor: [5, 6] } } } }
    - { do: drag, name: m, to: [1, 2], expect: { renders: { m: { anchor: [1, 2] }, ma: { anchor: [1, 2] } } } }
```

```yaml case
name: a text, a math, a number and a label written outside a graph and extended into it are drawn at their anchors, in a setup, a paragraph or a section, with the position written there
doenetML: |
    <setup><text name="t" anchor="(1,2)" positionFromAnchor="top">a</text><label name="l" anchor="(3,4)">L</label></setup>
    <p><math name="m" anchor="(5,6)">x</math></p><section><number name="n" anchor="(7,8)">3</number><p><text name="z">b</text></p></section>
    <graph><text name="t2" extend="$t"/><label name="l2" extend="$l"/><math name="m2" extend="$m"/><number name="n2" extend="$n"/><text name="z2" extend="$z"/></graph>
expect:
    renders:
        t2: { kind: text, anchor: [1, 2], positionFromAnchor: top, text: a }
        l2: { kind: label, anchor: [3, 4], text: L }
        m2: { kind: math, anchor: [5, 6], text: x }
        n2: { kind: number, anchor: [7, 8], text: "3" }
        z2: { kind: text, anchor: [0, 0], text: b }
steps:
    - { do: drag, name: t2, to: [3, 3], expect: { renders: { t2: { anchor: [3, 3] } }, references: [{ ref: $t.anchor, value: "(3,3)" }] } }
expectedFailures:
    cells:
        ref: "#5828"
        reason: "its anchor isn't sent, so it isn't drawn"
        fails:
            - "after the load: renders t2: anchor"
            - "after the load: renders l2: anchor"
            - "after the load: renders m2: anchor"
            - "after the load: renders n2: anchor"
            - "after the load: renders z2: anchor"
            - "after step 1 (drag): renders t2: anchor"
            - "after step 1 (drag): $t.anchor is"
```

```yaml case
name: an image, an input and a button written outside a graph and extended into it are drawn at their anchors
doenetML: |
    <setup><image name="i" anchor="(1,2)" source="a.png"><shortDescription>x</shortDescription></image></setup>
    <p><mathInput name="mi" anchor="(3,4)"><shortDescription>y</shortDescription></mathInput> <updateValue name="u" anchor="(5,6)" target="$mi" newValue="1"><label>u</label></updateValue></p>
    <graph><image name="i2" extend="$i"/><mathInput name="mi2" extend="$mi"/><updateValue name="u2" extend="$u"/></graph>
expect:
    renders:
        i2: { kind: image, anchor: [1, 2] }
        mi2: { kind: mathInput, anchor: [3, 4] }
        u2: { kind: updateValue, anchor: [5, 6] }
expectedFailures:
    cells:
        ref: "#5828"
        reason: "its anchor isn't sent, so it isn't drawn"
        fails:
            - "after the load: renders i2: anchor"
            - "after the load: renders mi2: anchor"
            - "after the load: renders u2: anchor"
```

```yaml case
name: a text in a group, a repeat, a conditional or a module written outside a graph is drawn at its anchor where a copy or an extend of it is in one
doenetML: |
    <setup>
        <group name="g"><text name="a" anchor="(1,2)">a</text></group>
        <repeat name="r" for="1 2" valueName="v"><text name="b" anchor="($v,3)">b</text></repeat>
        <conditionalContent name="c"><case condition="true"><text name="d" anchor="(4,5)">d</text></case></conditionalContent>
        <module name="m"><moduleAttributes><point name="A">(6,7)</point></moduleAttributes><text name="e" anchor="$A">e</text></module>
    </setup>
    <graph><group name="g2" extend="$g"/><repeat name="r2" extend="$r"/><conditionalContent name="c2" extend="$c"/><module name="m2" copy="$m" A="(8,9)"/><module name="m3" extend="$m"/></graph>
expect:
    renders:
        g2.a: { anchor: [1, 2] }
        "r2[1].b": { anchor: [1, 3] }
        "r2[2].b": { anchor: [2, 3] }
        c2.d: { anchor: [4, 5] }
        m2.e: { anchor: [8, 9] }
        m3.e: { anchor: [6, 7] }
expectedFailures:
    cells:
        ref: "#5828"
        reason: "its anchor isn't sent, so it isn't drawn"
        fails:
            - "after the load: renders g2.a: anchor"
            - "after the load: renders r2[1].b: anchor"
            - "after the load: renders r2[2].b: anchor"
            - "after the load: renders c2.d: anchor"
            - "after the load: renders m2.e: anchor"
            - "after the load: renders m3.e: anchor"
```

```yaml case
name: a text and a math written outside a graph and anchored at a point follow the point where an extend of each is in the graph, and a drag of either moves the point
doenetML: |
    <setup><point name="P">(1,2)</point><text name="t" anchor="$P">a</text></setup><p><math name="m" anchor="($P.x,$P.y+1)">x</math></p>
    <graph><point name="Q" extend="$P"/><text name="t2" extend="$t"/><math name="m2" extend="$m"/></graph>
expect: { renders: { Q: { coords: [1, 2] }, t2: { anchor: [1, 2] }, m2: { anchor: [1, 3] } } }
steps:
    - { do: drag, name: Q, to: [4, 5], expect: { renders: { t2: { anchor: [4, 5] }, m2: { anchor: [4, 6] } } } }
    - { do: drag, name: t2, to: [6, 1], expect: { renders: { Q: { coords: [6, 1] }, t2: { anchor: [6, 1] }, m2: { anchor: [6, 2] } } } }
    - { do: drag, name: m2, to: [-3, 4], expect: { renders: { Q: { coords: [-3, 3] }, t2: { anchor: [-3, 3] }, m2: { anchor: [-3, 4] } } } }
    - { do: reload, expect: { renders: { Q: { coords: [-3, 3] }, t2: { anchor: [-3, 3] }, m2: { anchor: [-3, 4] } } } }
expectedFailures:
    cells:
        ref: "#5828"
        reason: "its anchor isn't sent, so it isn't drawn, and a drag of it moves nothing"
        fails:
            - "after the load: renders t2: anchor"
            - "after the load: renders m2: anchor"
            - "after step 1 (drag): renders t2: anchor"
            - "after step 1 (drag): renders m2: anchor"
            - "after step 2 (drag): renders Q: coords"
            - "after step 2 (drag): renders t2: anchor"
            - "after step 2 (drag): renders m2: anchor"
            - "after step 3 (drag): renders Q: coords"
            - "after step 3 (drag): renders t2: anchor"
            - "after step 3 (drag): renders m2: anchor"
            - "after step 4 (reload): renders Q: coords"
            - "after step 4 (reload): renders t2: anchor"
            - "after step 4 (reload): renders m2: anchor"
```

### graph.controls: with `addControls`, a graph has a control beside it for each object a reader can move

**Statement.** `addControls` draws, beside the graph, inputs, sliders or both that move the objects in it, for a
reader who can't drag. Without it a graph has none (ATTRIBUTES-1.1 states its values). Each point, vector,
segment, circle or polygon a reader can move has one, in the order they are drawn, for the parts its own
`addControls` names that the reader can move; `addControls="none"` leaves an object out, and so does one that
can't be moved. An object's `controlOrder`, 1 or more, asks for that place among the controls; those with none
fill the places left.

```yaml case
name: a graph has a control for each point a reader can move, PreFigure's too, and none without addControls
doenetML: |
    <graph name="p" renderer="prefigure" addControls><point>(3,4)</point></graph>
    <graph name="g" addControls><point>(3,4)</point><point addControls="none">(5,6)</point><point draggable="false">(7,8)</point></graph><graph name="h"><point>(3,4)</point></graph><graph name="i" addControls="none"><point>(3,4)</point></graph>
expect: { renders: { p: { controls: [point both] }, g: { controls: [point both] }, h: { controls: [] }, i: { controls: [] } } }
```

```yaml case
name: an object has controls for the parts it names that a reader can move
doenetML: |
    <graph name="g" addControls><triangle vertices="(0,0) (3,0) (0,3)" addControls="center"/><polygon vertices="(5,0) (6,0) (6,1)" addControls="center"/><rectangle vertices="(0,0) (4,2)" addControls="centerWidthAndHeight" draggable="false" verticesDraggable="true"/><vector tail="(0,0)" addControls="headAndTail" tailDraggable="false">(2,3)</vector></graph>
expect: { renders: { g: { controls: [triangle center, polygon center, rectangle widthandheight, vector headonly] } } }
```

```yaml case
name: controlOrder asks for a place among the controls, and one below 1 is none
doenetML: |
    <graph name="g" addControls><point controlOrder="2">(1,1)</point><vector tail="(0,0)" displacement="(2,3)" addControls="displacement" controlOrder="1"/><circle addControls="center"/><point controlOrder="-5">(4,4)</point></graph>
expect: { renders: { g: { controls: [vector displacement, point both, circle center, point both] } } }
```

```yaml case
name: each entry of a list of points or vectors has one control, a point written in it and those of a list in it too
doenetML: |
    <graph name="g" addControls><list type="point"><point>(1,2)</point> (3,4) <list type="point">(5,6)</list></list><list type="vector">(1,1)</list><point>(5,5)</point></graph>
expect: { renders: { g: { controls: [point both, point both, point both, vector displacement, point both] } } }
expectedFailures:
    cells:
        ref: "#5807"
        reason: "a list's vector has no control"
        fails:
            - 'after the load: renders g: controls'
```

### graph.painting-order: objects that overlap are painted by kind and `layer`, with text over everything

**Statement.** Objects in a graph that overlap are painted over each other in one order, whichever renderer
draws the graph (decided on #3250):
- Text is painted over everything else, whatever the `layer` of either: a text, a math, a number, a label, and
  the label of an object.
- Among texts placed at an anchor, and among the rest, a larger `layer` (0 unless written) is painted over a
  smaller.
- In one layer, points are painted over lines, curves and shapes, whose fills are painted with them.
- Otherwise a later one is painted over an earlier, in the order written. A function's curve, and what a repeat
  makes, come where the function or the repeat is written.

Not stated yet:
- where an object's label comes among other text;
- where an image, a pegboard, a legend and the axes come among what isn't text;
- where a button, an input, and the handles a reader drags a shape by come;
- what a `layer` below 0 does.

The cases are under graph.prefigure-order, as a check reads the order of a picture only. None covers an
object's label: a check doesn't say what that is painted over.

### graph.placement: a graph may be written in a figure, a table, a cell or a list item

**Statement.** A graph is drawn where it is written (PLACEMENT-1.1), and may be written in a
`<figure>`, a `<table>`, a `<cell>` of a `<tabular>` or an `<li>`, with no diagnostic.

```yaml case
# Pinning: no principle says where a graph may be written; both cores draw it in a figure, a
# table, a cell and a list item, with no diagnostic. The case marks what they do, so that a
# change shows.
name: in a figure, a table, a cell and a list item
doenetML: |
    <figure><graph><point>(1,2)</point></graph></figure>
    <table><title>t</title><graph><point>(1,2)</point></graph></table>
    <tabular><row><cell><graph><point>(1,2)</point></graph></cell></row></tabular>
    <ol><li><graph><point>(1,2)</point></graph></li></ol>
expect:
    shows: "[graph: point]Figure 1 t[graph: point] [graph: point] [graph: point]"
```

### graph.in-paragraph: a graph in a `<p>` is drawn, with a warning

**Statement.** A graph is a block of its own, and a `<p>` doesn't take one: a graph written in a
`<p>` is drawn where it is written, with a warning at the graph, as a table in a `<p>` is: by
DIAGNOSTICS-2.1, a misplaced tag that means something on its own is still drawn, and a graph does.
The warning is as decided on #3250.

```yaml case
name: a graph in a paragraph, with a warning
doenetML: <p name="p">a <graph><point>(1,2)</point></graph> b</p>
expect:
    shows: "a [graph: point] b"
    diagnostics:
        - { level: warning, marks: '<graph><point>(1,2)</point></graph>' }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<graph><point>(1,2)</point></graph>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p name=\"p\">a <graph><point>(1,2)</point></graph> b</p>"'
    cells:
        ref: "#5232"
        reason: "the warning is at the tag that holds the misplaced one, not at it"
        fails:
            - 'after the load: no warning at "<graph><point>(1,2)</point></graph>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p name=\"p\">a <graph><point>(1,2)</point></graph> b</p>"'
```

## Drawn by PreFigure

### graph.prefigure: with `renderer="prefigure"`, PreFigure draws the graph as a picture, of the same size, region, axes and axis labels

**Statement.** With `renderer="prefigure"` a graph is drawn by PreFigure, as a picture a screen reader
can step through (annotations.steps), which a reader doesn't drag or navigate. It is as large as the
graph would be (graph.size) and shows the same region (graph.bounds), with the axes that `displayXAxis`
and `displayYAxis` leave in it, half of one where they say so (graph.half-axis), each with its label, math typeset. An axis that isn't drawn has no label.
A graph written in it is drawn in it (graph.children), so a `renderer` on the inner graph does nothing, with
a warning at it (DIAGNOSTICS-2.8). An extend of a graph may write a `renderer` of its own.

The x-axis's label is drawn at its right end and the y-axis's at its top: PreFigure takes no other
place. An `xLabelPosition="left"` or a `yLabelPosition="bottom"` does nothing there, with a warning at
the attribute (DIAGNOSTICS-2.8). It always numbers the axes, and has the y-axis's label on one side: what
it doesn't take of `displayXAxisTicks`, `displayXAxisTickLabels`, `yLabelAlignment` and the like is #877.

```yaml case
name: a graph is drawn by PreFigure only where it says so
doenetML: <graph name="g1"/><graph name="g2" renderer="doenet"/><graph name="g3" renderer="prefigure"/>
expect:
    renders:
        g1: { kind: graph, renderer: doenet }
        g2: { kind: graph, renderer: doenet }
        g3: { kind: graph, renderer: prefigure }
```

```yaml case
name: a graph with nothing written has the size, region and axes any graph has
doenetML: <graph name="g" renderer="prefigure"/>
expect:
    renders:
        g: { kind: prefigure, width: 425px, aspectRatio: 1, xRange: [-10, 10], yRange: [-10, 10], xAxis: true, yAxis: true, xLabel: "", yLabel: "", grid: none, draws: [], spoken: null }
```

```yaml case
name: its size, aspect ratio and bounds are the graph's
doenetML: <graph name="g" renderer="prefigure" size="full" aspectRatio="2" xMin="0" yMax="4"/>
expect:
    renders:
        g: { kind: prefigure, width: 850px, aspectRatio: 2, xRange: [0, 10], yRange: [-10, 4] }
```

```yaml case
name: an axis turned off isn't drawn, nor is its label
doenetML: |
    <graph name="g1" renderer="prefigure" displayYAxis="false"><xLabel>a</xLabel><yLabel>b</yLabel></graph>
    <graph name="g2" renderer="prefigure" displayXAxis="false"><xLabel>a</xLabel><yLabel>b</yLabel></graph>
    <graph name="g3" renderer="prefigure" displayXAxis="false" displayYAxis="false"><xLabel>a</xLabel><yLabel>b</yLabel></graph>
expect:
    renders:
        g1: { kind: prefigure, xAxis: true, yAxis: false, xLabel: a, yLabel: "" }
        g2: { kind: prefigure, xAxis: false, yAxis: true, xLabel: "", yLabel: b }
        g3: { kind: prefigure, xAxis: false, yAxis: false, xLabel: "", yLabel: "" }
```

```yaml case
name: half of an axis is drawn where the graph says so
principle: graph.half-axis
doenetML: <graph name="g" renderer="prefigure" displayXAxis="positiveOnly" displayYAxis="negativeOnly"/>
expect:
    renders:
        g: { kind: prefigure, xAxis: true, xAxisPortion: positiveOnly, yAxis: true, yAxisPortion: negativeOnly }
expectedFailures:
    js:
        ref: "#5652"
        reason: "the whole axis is drawn"
        fails:
            - 'after the load: renders g: xAxisPortion is "full", expected "positiveOnly"'
            - 'after the load: renders g: yAxisPortion is "full", expected "negativeOnly"'
    cells:
        ref: "#5652, #5630"
        reason: "the whole axis is drawn, and the words are errors"
        fails:
            - 'after the load: renders g: xAxisPortion is "full", expected "positiveOnly"'
            - 'after the load: renders g: yAxisPortion is "full", expected "negativeOnly"'
            - 'after the load: unexpected error cells-bad-keyword at "displayXAxis=\"positiveOnly\""'
            - 'after the load: unexpected error cells-bad-keyword at "displayYAxis=\"negativeOnly\""'
```

```yaml case
name: math in an axis label is typeset
doenetML: <graph name="g" renderer="prefigure"><xLabel><m>x^2</m></xLabel><yLabel>rate <m>y_1</m></yLabel></graph>
expect:
    renders:
        g: { kind: prefigure, xLabel: '\(x^2\)', yLabel: 'rate \(y_1\)' }
```

```yaml case
name: an axis label placed at the left or the bottom is drawn at the usual end, with a warning at the attribute
principle: DIAGNOSTICS-2.8
doenetML: |
    <graph name="g" renderer="prefigure" xLabelPosition="left" yLabelPosition="bottom">
        <xLabel>time</xLabel><yLabel>value</yLabel>
    </graph>
expect:
    renders:
        g: { kind: prefigure, xLabel: time, yLabel: value }
    diagnostics:
        - { level: warning, marks: 'xLabelPosition="left"' }
        - { level: warning, marks: 'yLabelPosition="bottom"' }
expectedFailures:
    js:
        ref: "#5645"
        reason: "the warnings are at the graph"
        fails:
            - 'after the load: no warning at "xLabelPosition=\"left\""'
            - 'after the load: no warning at "yLabelPosition=\"bottom\""'
            - 'after the load: unexpected warning doenet-w0060 at "<graph name=\"g\" renderer=\"prefigure\" xLabelPosition=\"left\" yLabelPosition=\"bottom\">\n    <xLabel>time</xLabel><yLabel>value</yLabel>\n</graph>"'
            - 'after the load: unexpected warning doenet-w0061 at "<graph name=\"g\" renderer=\"prefigure\" xLabelPosition=\"left\" yLabelPosition=\"bottom\">\n    <xLabel>time</xLabel><yLabel>value</yLabel>\n</graph>"'
```

```yaml case
name: a graph in it is drawn in it, and a renderer written on it is a warning
principle: DIAGNOSTICS-2.8
doenetML: |
    <graph name="o" renderer="prefigure">
        <graph renderer="doenet"><point>(1,2)</point></graph>
    </graph>
expect:
    renders:
        o: { kind: prefigure, draws: [{ kind: point, at: [1, 2] }] }
    diagnostics:
        - { level: warning, marks: 'renderer="doenet"' }
expectedFailures:
    js:
        ref: "#5651"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "renderer=\"doenet\""'
    cells:
        ref: "#5651"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "renderer=\"doenet\""'
```

```yaml case
name: an extend of a graph is drawn by PreFigure where it says so, with what its source holds
doenetML: |
    <styleDefinition styleNumber="7" markerStyle="square" markerSize="16" markerColor="green" markerOpacity="0.4"/>
    <graph name="g"><point styleNumber="7">(1,2)</point></graph>
    <graph name="h" extend="$g" renderer="prefigure"/>
expect:
    renders:
        g: { kind: graph, renderer: doenet }
        h: { kind: prefigure, draws: [{ kind: point, at: [1, 2], marker: square, size: 16, color: green, opacity: 0.4 }] }
```

### graph.prefigure-grid: PreFigure draws the grid asked for, behind everything else

**Statement.** PreFigure draws the grid `grid` asks for (graph.grid), behind the axes and the objects. A
`medium` grid has the spacing PreFigure picks from the graph's bounds. A `dense` one has five spaces to each of
those. Two numbers are the spacings across and up, and each line is at a multiple of its spacing, not
counted from the graph's edge; a spacing with no multiple within the bounds draws no line. It is drawn
between reversed bounds too (graph.crossed-bounds). A grid too fine to draw is left out, with a warning
(graph.grid).

```yaml case
name: no grid unless written, and the one that PreFigure spaces
doenetML: |
    <graph name="g1" renderer="prefigure"/>
    <graph name="g2" renderer="prefigure" grid="none"/>
    <graph name="g3" renderer="prefigure" grid/>
    <graph name="g4" renderer="prefigure" grid="medium"><point>(1,2)</point></graph>
expect:
    renders:
        g1: { kind: prefigure, grid: none }
        g2: { kind: prefigure, grid: none }
        g3: { kind: prefigure, grid: medium }
        g4: { kind: prefigure, grid: medium, draws: [{ kind: point }] }
```

```yaml case
name: a dense grid has five spaces to each of the spacing picked from the bounds
# Pinning: PreFigure's spacings are 2.5 from -10 to 10, 0.25 over 2, 25 over 200 and 1 over 12.5.
doenetML: |
    <graph name="g1" renderer="prefigure" grid="dense"/>
    <graph name="g2" renderer="prefigure" grid="dense" xMin="-1" xMax="1" yMin="-100" yMax="100"/>
    <graph name="g3" renderer="prefigure" grid="dense" xMin="0" xMax="12.5"/>
expect:
    renders:
        g1: { kind: prefigure, grid: [0.5, 0.5] }
        g2: { kind: prefigure, grid: [0.05, 5] }
        g3: { kind: prefigure, grid: [0.2, 0.5] }
```

```yaml case
name: two numbers are the spacings, with lines at their multiples, and none for one with no multiple in the graph
doenetML: |
    <graph name="g1" renderer="prefigure" grid="2 0.5"/>
    <graph name="g2" renderer="prefigure" grid="pi/4 .5" xMin="-0.5" xMax="2" yMin="-0.5" yMax="1.5"/>
    <graph name="g3" renderer="prefigure" grid="7 1" xMin="1" xMax="6"/>
expect:
    renders:
        g1: { kind: prefigure, grid: [2, 0.5] }
        g2: { kind: prefigure, grid: [0.7853981633974483, 0.5] }
        g3: { kind: prefigure, grid: [null, 1] }
```

```yaml case
name: a grid too fine to draw is left out, with a warning at grid
principle: graph.grid
doenetML: <graph name="g" renderer="prefigure" grid="0.001 1"/>
expect:
    renders:
        g: { kind: prefigure, grid: none }
    diagnostics:
        - { level: warning, marks: 'grid="0.001 1"' }
expectedFailures:
    js:
        ref: "#5409"
        reason: "the warning is at the graph"
        fails:
            - 'after the load: no warning at "grid=\"0.001 1\""'
            - 'after the load: unexpected warning doenet-w0118 at "<graph name=\"g\" renderer=\"prefigure\" grid=\"0.001 1\"/>"'
    cells:
        ref: "#5409"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "grid=\"0.001 1\""'
```

```yaml case
name: a grid between reversed bounds is drawn
# This reads what PreFigure is given to draw. PreFigure 0.7.6 itself leaves out the lines across a reversed
# x-axis, so giving it this grid isn't enough (#5649).
principle: graph.crossed-bounds
doenetML: <graph name="g" renderer="prefigure" grid="2 2" xMin="5" xMax="-5"/>
expect:
    renders:
        g: { kind: prefigure, xRange: [5, -5], grid: [2, 2] }
    diagnostics:
        - { level: info, marks: '<graph name="g" renderer="prefigure" grid="2 2" xMin="5" xMax="-5"/>' }
expectedFailures:
    js:
        ref: "#5649, #4079"
        reason: "no grid, and no info"
        fails:
            - 'after the load: renders g: grid is "none", expected [2,2]'
            - 'after the load: no info at "<graph name=\"g\" renderer=\"prefigure\" grid=\"2 2\" xMin=\"5\" xMax=\"-5\"/>"'
    cells:
        ref: "#5649, #4079"
        reason: "no grid, and a warning, not an info"
        fails:
            - 'after the load: renders g: grid is "none", expected [2,2]'
            - 'after the load: no info at "<graph name=\"g\" renderer=\"prefigure\" grid=\"2 2\" xMin=\"5\" xMax=\"-5\"/>"'
            - 'after the load: unexpected warning cells-graph-bounds-cross at "<graph name=\"g\" renderer=\"prefigure\" grid=\"2 2\" xMin=\"5\" xMax=\"-5\"/>"'
```

```yaml case
name: a spacing near the largest number, with no multiple in the graph, draws no line, and the other its own
doenetML: <graph name="g" renderer="prefigure" grid="10^308 1" xMin="1.7e308" xMax="1.75e308"/>
expect:
    renders:
        g: { kind: prefigure, grid: [null, 1] }
expectedFailures:
    js:
        ref: "#5649"
        reason: "no grid, and a warning that it is too fine"
        fails:
            - 'after the load: renders g: grid is "none", expected [null,1]'
            - 'after the load: unexpected warning doenet-w0118 at "<graph name=\"g\" renderer=\"prefigure\" grid=\"10^308 1\" xMin=\"1.7e308\" xMax=\"1.75e308\"/>"'
    cells:
        ref: "#5649"
        reason: "no grid"
        fails:
            - 'after the load: renders g: grid is "none", expected [null,1]'
```

```yaml case
name: a graph whose ends are further apart than the largest number has no grid
# Pinning: no principle says what such a graph draws; both cores leave its grid out.
doenetML: |
    <graph name="g1" renderer="prefigure" grid xMin="-1e308" xMax="1e308"/>
    <graph name="g2" renderer="prefigure" grid="dense" xMin="-1e308" xMax="1e308"/>
expect:
    renders:
        g1: { kind: prefigure, grid: none }
        g2: { kind: prefigure, grid: none }
```

### graph.prefigure-objects: PreFigure draws an object where it is, in its style, with its label

**Statement.** PreFigure draws the objects a graph draws (graph.children), each in the style it has. One
that is hidden isn't drawn. A point is its marker, of its shape, size, color and opacity, not filled when
it is open (an open `<endpoint>`, an unstable `<equilibriumPoint>`), and its label is on the side its
`labelPosition` says (point.label-position) where it fits there, math typeset. A label stays inside the
graph: one that would run past an edge is on another side of its point, where it fits. PreFigure has no triangle: it draws a point
whose marker is one as a diamond, with a warning at the point. A closed shape that is `filled` has its
fill's color, opacity and pattern (`fillStyle`), a pattern as opaque as its `fillPatternOpacity` says.

Which objects PreFigure doesn't draw, and which parts of an object's style or label, is #877.

```yaml case
name: a point is drawn in its marker's shape, size, color and opacity
doenetML: |
    <styleDefinition styleNumber="7" markerStyle="square" markerSize="6" markerColor="green" markerOpacity="0.4" lineWidth="3"/>
    <graph name="g" renderer="prefigure"><point styleNumber="7">(1,2)</point></graph>
expect:
    renders:
        g:
            kind: prefigure
            draws: [{ kind: point, at: [1, 2], marker: square, size: 6, filled: true, color: green, opacity: 0.4, label: "" }]
```

```yaml case
name: an endpoint and an equilibrium point are drawn as points, not filled when open or unstable
doenetML: |
    <graph name="g" renderer="prefigure">
        <endpoint>(1,2)</endpoint><endpoint open>(3,4)</endpoint>
        <equilibriumPoint>(5,6)</equilibriumPoint><equilibriumPoint stable="false">(7,8)</equilibriumPoint>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: point, at: [1, 2], marker: circle, filled: true }
                - { kind: point, at: [3, 4], marker: circle, filled: false }
                - { kind: point, at: [5, 6], marker: circle, filled: true }
                - { kind: point, at: [7, 8], marker: circle, filled: false }
```

```yaml case
name: a triangle marker is drawn as a diamond, with a warning at the point
# Pinning: PreFigure has no triangle; both cores draw a diamond and warn at the point.
doenetML: |
    <styleDefinition styleNumber="7" markerStyle="triangleRight" markerColor="purple"/>
    <graph name="g" renderer="prefigure"><point styleNumber="7">(1,2)</point></graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: point, at: [1, 2], marker: diamond, color: purple }] }
    diagnostics:
        - { level: warning, marks: '<point styleNumber="7">(1,2)</point>' }
```

```yaml case
name: a point's label is on the side its labelPosition says, its math typeset
doenetML: |
    <graph name="g" renderer="prefigure">
        <point labelPosition="upperLeft">(1,2)<label>A</label></point>
        <point labelPosition="top">(3,4)<label><m>x^2</m></label></point>
        <point>(5,6)<label>C</label></point>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: point, at: [1, 2], label: A, side: upperleft }
                - { kind: point, at: [3, 4], label: '\(x^2\)', side: top }
                - { kind: point, at: [5, 6], label: C, side: upperright, labelColor: black }
```

```yaml case
name: a point's label that would run past the edges is on the side where it fits
# At a corner of the graph, only the side toward its middle is inside it.
doenetML: |
    <graph name="g" renderer="prefigure">
        <point>(10,10)<label>A</label></point><point labelPosition="left">(-10,-10)<label>B</label></point>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws: [{ at: [10, 10], label: A, side: lowerleft }, { at: [-10, -10], label: B, side: upperright }]
```

```yaml case
name: a hidden point and a hidden line aren't drawn, and one hidden by a value follows it
doenetML: |
    <booleanInput name="b"/>
    <graph name="g" renderer="prefigure">
        <point>(1,2)</point><point hide>(3,4)</point><line hide through="(0,0) (1,1)"/>
        <point hide="$b">(5,6)</point>
    </graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: point, at: [1, 2] }, { kind: point, at: [5, 6] }] }
steps:
    - do: setBoolean
      name: b
      value: true
      expect:
          renders:
              g: { kind: prefigure, draws: [{ kind: point, at: [1, 2] }] }
```

```yaml case
name: a filled shape has its fill's color, pattern and opacity
doenetML: |
    <styleDefinition styleNumber="7" fillColor="green" fillStyle="dots" fillOpacity="0.3" fillPatternOpacity="0.8" lineOpacity="0.6"/>
    <graph name="g" renderer="prefigure">
        <polygon styleNumber="7" filled vertices="(0,0) (2,0) (1,1)"/>
        <polygon styleNumber="7" filled fillStyle="solid" vertices="(0,0) (2,0) (1,1)"/>
        <polygon styleNumber="7" vertices="(0,0) (2,0) (1,1)"/>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: polygon, opacity: 0.6, fillColor: green, fillStyle: dots, fillOpacity: 0.8 }
                - { kind: polygon, opacity: 0.6, fillColor: green, fillStyle: solid, fillOpacity: 0.3 }
                - { kind: polygon, opacity: 0.6, fillColor: null, fillStyle: null }
```

```yaml case
name: a shape's line is drawn in its style's color and opacity
doenetML: |
    <styleDefinition styleNumber="7" lineColor="red" lineOpacity="0.4"/>
    <graph name="g" renderer="prefigure">
        <line styleNumber="7" through="(0,0) (1,1)"/><polyline styleNumber="7" vertices="(0,0) (2,0) (1,1)"/>
        <circle styleNumber="7"/><polygon vertices="(0,0) (2,0) (1,1)"/>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: line, color: red, opacity: 0.4, fillColor: null }
                - { kind: polyline, color: red, opacity: 0.4, fillColor: null }
                - { kind: circle, color: red, opacity: 0.4, fillColor: null }
                - { kind: polygon, color: "#1F5DFF", opacity: 0.7, fillColor: null }
```

```yaml case
name: each pattern of a fill
doenetML: |
    <graph name="g" renderer="prefigure">
        <circle filled fillStyle="horizontal"/><circle filled fillStyle="vertical"/>
        <circle filled fillStyle="diagonal"/><circle filled fillStyle="backDiagonal"/>
        <circle filled fillStyle="dots"/><circle filled fillStyle="diamonds"/>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: circle, fillStyle: horizontal }
                - { kind: circle, fillStyle: vertical }
                - { kind: circle, fillStyle: diagonal }
                - { kind: circle, fillStyle: backdiagonal }
                - { kind: circle, fillStyle: dots }
                - { kind: circle, fillStyle: diamonds }
```

### graph.prefigure-order: PreFigure paints objects over each other as an interactive graph does

**Statement.** PreFigure's picture has the objects that overlap painted over each other in the order of
graph.painting-order.

```yaml case
name: in a layer, points are painted over lines and text over points, whatever the order written
doenetML: <graph name="g" renderer="prefigure"><text>t</text><point>(0,0)</point><line/></graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: line }, { kind: point }, { kind: text }] }
expectedFailures:
    js:
        ref: "#5680"
        reason: "they are painted in the order written"
        fails:
            - 'after the load: renders g: draws[1].kind is "text", expected "line"'
            - 'after the load: renders g: draws[3].kind is "line", expected "text"'
    cells:
        ref: "#5680"
        reason: "they are painted in the order written"
        fails:
            - 'after the load: renders g: draws[1].kind is "text", expected "line"'
            - 'after the load: renders g: draws[3].kind is "line", expected "text"'
```

```yaml case
name: lines, curves and shapes are painted in the order written, a function's curve too
doenetML: |
    <graph name="g" renderer="prefigure">
        <function>x^2</function><polygon filled vertices="(-1,-1) (2,0) (1,3)"/><circle/>
    </graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: curve }, { kind: polygon }, { kind: circle }] }
expectedFailures:
    js:
        ref: "#5680"
        reason: "a function's curve is painted over the shapes"
        fails:
            - 'after the load: renders g: draws[1].kind is "polygon", expected "curve"'
            - 'after the load: renders g: draws[2].kind is "circle", expected "polygon"'
            - 'after the load: renders g: draws[3].kind is "curve", expected "circle"'
    cells:
        ref: "#5680"
        reason: "a function's curve is painted over the shapes"
        fails:
            - 'after the load: renders g: draws[1].kind is "polygon", expected "curve"'
            - 'after the load: renders g: draws[2].kind is "circle", expected "polygon"'
            - 'after the load: renders g: draws[3].kind is "curve", expected "circle"'
```

```yaml case
name: a shape in a larger layer is painted over a point and a line in a smaller
doenetML: |
    <graph name="g" renderer="prefigure">
        <circle layer="1"/><point>(1,0)</point><line/>
    </graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: line }, { kind: point }, { kind: circle }] }
expectedFailures:
    js:
        ref: "#5680"
        reason: "layer isn't read"
        fails:
            - 'after the load: renders g: draws[1].kind is "circle", expected "line"'
            - 'after the load: renders g: draws[3].kind is "line", expected "circle"'
    cells:
        ref: "#5680"
        reason: "layer isn't read"
        fails:
            - 'after the load: renders g: draws[1].kind is "circle", expected "line"'
            - 'after the load: renders g: draws[3].kind is "line", expected "circle"'
```

```yaml case
name: a text, a math, a number and a label are painted over a shape and a point in a larger layer
doenetML: |
    <graph name="g" renderer="prefigure">
        <text>t</text><math>x</math><number>3</number><label>L</label><circle layer="2" filled/><point layer="1">(1,0)</point>
    </graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: point }, { kind: circle }, { kind: text }, { kind: text }, { kind: text }, { kind: text }] }
expectedFailures:
    js:
        ref: "#5680"
        reason: "they are painted in the order written"
        fails:
            - "after the load: renders g: draws[1].kind"
            - "after the load: renders g: draws[2].kind"
            - "after the load: renders g: draws[5].kind"
            - "after the load: renders g: draws[6].kind"
    cells:
        ref: "#5680"
        reason: "they are painted in the order written"
        fails:
            - "after the load: renders g: draws[1].kind"
            - "after the load: renders g: draws[2].kind"
            - "after the load: renders g: draws[5].kind"
            - "after the load: renders g: draws[6].kind"
```

```yaml case
name: a text in a larger layer is painted over a math in a smaller
doenetML: <graph name="g" renderer="prefigure"><text layer="1">t</text><math>x</math></graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: text, text: '\(x\)' }, { kind: text, text: t }] }
expectedFailures:
    js:
        ref: "#5680"
        reason: "layer isn't read"
        fails:
            - 'after the load: renders g: draws[1].text'
            - 'after the load: renders g: draws[2].text'
    cells:
        ref: "#5680"
        reason: "layer isn't read"
        fails:
            - 'after the load: renders g: draws[1].text'
            - 'after the load: renders g: draws[2].text'
```

```yaml case
name: in a layer, points are painted over a curve and a filled shape, and points, and texts, in the order written
doenetML: |
    <graph name="g" renderer="prefigure">
        <text>t</text><math>x</math><point>(1,1)</point><point>(2,2)</point><function>x^2</function><circle filled/>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: curve }
                - { kind: circle }
                - { kind: point, at: [1, 1] }
                - { kind: point, at: [2, 2] }
                - { kind: text, text: t }
                - { kind: text, text: '\(x\)' }
expectedFailures:
    js:
        ref: "#5680"
        reason: "they are painted in the order written, but a function's curve after the shapes"
        fails:
            - "after the load: renders g: draws[1].kind"
            - "after the load: renders g: draws[2].kind"
            - "after the load: renders g: draws[5].kind"
            - "after the load: renders g: draws[5].text"
            - "after the load: renders g: draws[6].kind"
            - "after the load: renders g: draws[6].text"
    cells:
        ref: "#5680"
        reason: "they are painted in the order written, but a function's curve after the shapes"
        fails:
            - "after the load: renders g: draws[1].kind"
            - "after the load: renders g: draws[2].kind"
            - "after the load: renders g: draws[5].kind"
            - "after the load: renders g: draws[5].text"
            - "after the load: renders g: draws[6].kind"
            - "after the load: renders g: draws[6].text"
```

```yaml case
name: what a repeat makes is painted in its place
doenetML: |
    <graph name="g" renderer="prefigure">
        <repeat for="1" valueName="v"><circle filled/></repeat><line/>
    </graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: circle }, { kind: line }] }
expectedFailures:
    js:
        ref: "#5680"
        reason: "what a repeat makes is painted last"
        fails:
            - 'after the load: renders g: draws[1].kind is "line", expected "circle"'
            - 'after the load: renders g: draws[2].kind is "circle", expected "line"'
```

### graph.prefigure-shapes: PreFigure draws a line, a ray, a vector, a circle, a polygon or an angle where it is

**Statement.** PreFigure draws a line, a line segment, a ray, a vector, a circle, a polygon (a triangle
and a rectangle too), a polyline and an angle where a graph draws them, each line in its style's color,
width and dashes. A ray is drawn to the edge of the graph. A vector's width is rounded to a whole
pixel, at least 1; one of width 0 isn't drawn, though its label is. An angle is the sector of the angle
it is (angle.reflex), filled, with its label. A right angle has no square (angle.right-angle): that is
#877.

What a graph draws nothing for, an object with a coordinate that isn't a number, a polygon of two
vertices or a ray that doesn't cross the graph, PreFigure draws nothing for either, with no
diagnostic of its own: it is no more a mistake with PreFigure than without.

```yaml case
name: a line, a segment and a ray are where they are, whichever way they are written, a ray to the edge of the graph
doenetML: |
    <graph name="g" renderer="prefigure">
        <line through="(1,2) (3,4)"/><line through="(3,4) (1,2)"/><line through="(2,1) (2,-3)"/>
        <lineSegment endpoints="(3,4) (1,2)"/>
        <ray endpoint="(0,0)" through="(1,1)"/><ray endpoint="(20,0)" through="(0,0)"/>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: line, through: [[0, 1], [5, 6]], fillColor: null }
                - { kind: line, through: [[0, 1], [5, 6]] }
                - { kind: line, through: [[2, 0], [2, 1]] }
                - { kind: lineSegment, ends: [[1, 2], [3, 4]] }
                - { kind: lineSegment, ends: [[0, 0], [10, 10]] }
                - { kind: lineSegment, ends: [[-10, 0], [10, 0]] }
```

```yaml case
name: a line's width and dashes
doenetML: |
    <graph name="g" renderer="prefigure">
        <line lineStyle="dashed" lineWidth="2.5"/><line lineStyle="dotted"/><line/>
        <polygon vertices="(0,0) (2,0) (1,1)" lineStyle="dashed" lineWidth="6"/>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: line, lineStyle: dashed, lineWidth: 2.5 }
                - { kind: line, lineStyle: dotted, lineWidth: 4 }
                - { kind: line, lineStyle: solid }
                - { kind: polygon, lineStyle: dashed, lineWidth: 6 }
```

```yaml case
name: a vector from its tail to its head, its width a whole number of pixels, and with none only its label
# Pinning: PreFigure can draw an arrow only of a whole number of pixels, so both cores round it. A vector
# of no width has no arrow in any graph.
doenetML: |
    <graph name="g" renderer="prefigure">
        <vector tail="(3,5)" head="(-4,2)" lineWidth="2.5"/>
        <vector tail="(0,0)" head="(-2,3)" lineWidth="0.4"/>
        <vector tail="(0,0)" head="(1,1)"/>
        <vector tail="(0,0)" head="(2,-3)" lineWidth="0"/>
        <vector tail="(0,0)" head="(4,0)" lineWidth="0"><label>v</label></vector>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: vector, tail: [3, 5], head: [-4, 2], lineWidth: 3 }
                - { kind: vector, tail: [0, 0], head: [-2, 3], lineWidth: 1 }
                - { kind: vector, tail: [0, 0], head: [1, 1], lineWidth: 4 }
                - { kind: text, at: [2, 0], text: v, side: top }
```

```yaml case
name: a circle, a polygon, a polyline, a triangle and a rectangle, each drawn once, and filled where it says so
doenetML: |
    <styleDefinition styleNumber="7" fillColor="red" fillOpacity="0.4"/>
    <graph name="g" renderer="prefigure">
        <circle center="(1,2)" radius="3"/><circle center="(4,5)" radius="2" styleNumber="7" filled/>
        <polygon vertices="(0,0) (2,0) (1,1)"/><polygon vertices="(3,0) (5,0) (4,1)" styleNumber="7" filled/>
        <polyline vertices="(0,0) (2,0) (1,1)"/>
        <triangle vertices="(0,0) (2,0) (1,1)"/><triangle vertices="(3,0) (5,0) (4,1)" styleNumber="7" filled/>
        <rectangle center="(4,0.5)" width="2" height="1"/><rectangle center="(4,2.5)" width="2" height="1" styleNumber="7" filled/>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: circle, center: [1, 2], radius: 3, fillColor: null }
                - { kind: circle, center: [4, 5], radius: 2, fillColor: red, fillOpacity: 0.4 }
                - { kind: polygon, vertices: [[0, 0], [2, 0], [1, 1]], fillColor: null }
                - { kind: polygon, vertices: [[3, 0], [5, 0], [4, 1]], fillColor: red, fillOpacity: 0.4 }
                - { kind: polyline, vertices: [[0, 0], [2, 0], [1, 1]], fillColor: null }
                - { kind: polygon, vertices: [[0, 0], [2, 0], [1, 1]], fillColor: null }
                - { kind: polygon, vertices: [[3, 0], [5, 0], [4, 1]], fillColor: red, fillOpacity: 0.4 }
                - { kind: polygon, vertices: [[3, 0], [5, 0], [5, 1], [3, 1]], fillColor: null }
                - { kind: polygon, vertices: [[3, 2], [5, 2], [5, 3], [3, 3]], fillColor: red, fillOpacity: 0.4 }
```

```yaml case
name: an angle is the sector of the angle it is, filled, with its label
# Pinning: no principle says that an angle is filled; both cores fill its sector.
principle: angle.reflex
doenetML: |
    <graph name="g" renderer="prefigure">
        <angle through="(1,0) (0,0) (1,1)"><label><m>\theta</m></label></angle>
        <angle through="(3,3) (2,2) (3,2)" radius="2"/>
        <angle through="(3,2) (2,2) (3,3)" radius="0.5" chooseReflexAngle="always"/>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: angle, vertex: [0, 0], arc: [0, 45], radius: 1, fillColor: "#1F5DFF", label: '\(\theta\)' }
                - { kind: angle, vertex: [2, 2], arc: [0, 45], radius: 2, label: "" }
                - { kind: angle, vertex: [2, 2], arc: [45, 0], radius: 0.5 }
```

```yaml case
name: what no graph draws isn't drawn, with no diagnostic
doenetML: |
    <graph name="g" renderer="prefigure">
        <ray endpoint="(20,20)" through="(30,30)"/><line through="(0,0) (a,1)"/><circle center="(a,1)"/>
        <polygon vertices="(0,0) (2,0)"/><polyline vertices="(0,0)"/><point>(b,1)</point><point>(1,2)</point>
    </graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: point, at: [1, 2] }] }
expectedFailures:
    js:
        ref: "#5664"
        reason: "a warning at each"
        fails:
            - 'after the load: unexpected warning doenet-w0085 at "<ray endpoint=\"(20,20)\" through=\"(30,30)\"/>"'
            - 'after the load: unexpected warning doenet-w0085 at "<line through=\"(0,0) (a,1)\"/>"'
            - 'after the load: unexpected warning doenet-w0085 at "<circle center=\"(a,1)\"/>"'
            - 'after the load: unexpected warning doenet-w0085 at "<polygon vertices=\"(0,0) (2,0)\"/>"'
            - 'after the load: unexpected warning doenet-w0085 at "<polyline vertices=\"(0,0)\"/>"'
            - 'after the load: unexpected warning doenet-w0085 at "<point>(b,1)</point>"'
```

### graph.prefigure-line-labels: a label is by its line, where its `labelPosition` says and inside the graph

**Statement.** The label of a line, a segment, a ray or a vector is above it, at its middle, unless
`labelPosition` says where (line.label-position). On a level line, `left`, `upperLeft` and `lowerLeft` are near
its left end, `right`, `upperRight` and `lowerRight` near its right end, and `bottom`, `lowerLeft` and
`lowerRight` below it. On a line that slopes, the label is toward the side of the graph its position
names; just where isn't stated. For what runs out of the graph, all of this is of the part in view.

A label stays inside the graph: where one would run past an edge, it is on the other side of its line, or
elsewhere along it, where it fits. Which of these it tries first isn't stated.

```yaml case
name: a label is above the middle of its line unless a position says otherwise
doenetML: |
    <graph name="g" renderer="prefigure">
        <lineSegment endpoints="(6,1) (-6,1)"><label>1</label></lineSegment>
        <lineSegment endpoints="(-6,1) (6,1)" labelPosition="top"><label>2</label></lineSegment>
        <lineSegment endpoints="(-6,1) (6,1)" labelPosition="bottom"><label>3</label></lineSegment>
        <lineSegment endpoints="(-6,1) (6,1)" labelPosition="left"><label>4</label></lineSegment>
        <lineSegment endpoints="(-6,1) (6,1)" labelPosition="right"><label>5</label></lineSegment>
        <lineSegment endpoints="(-6,1) (6,1)" labelPosition="upperLeft"><label>6</label></lineSegment>
        <lineSegment endpoints="(-6,1) (6,1)" labelPosition="upperRight"><label>7</label></lineSegment>
        <lineSegment endpoints="(-6,1) (6,1)" labelPosition="lowerLeft"><label>8</label></lineSegment>
        <lineSegment endpoints="(-6,1) (6,1)" labelPosition="lowerRight"><label>9</label></lineSegment>
        <line through="(1,2) (3,4)"><label>L <m>x</m></label></line>
        <ray endpoint="(6,1)" through="(-6,1)" labelPosition="lowerRight"><label>R</label></ray>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { label: "1", labelNear: middle, side: top }
                - { label: "2", labelNear: middle, side: top }
                - { label: "3", labelNear: middle, side: bottom }
                - { label: "4", labelNear: left, side: top }
                - { label: "5", labelNear: right, side: top }
                - { label: "6", labelNear: left, side: top }
                - { label: "7", labelNear: right, side: top }
                - { label: "8", labelNear: left, side: bottom }
                - { label: "9", labelNear: right, side: bottom }
                - { label: 'L \(x\)', labelNear: middle, side: top }
                - { label: R, labelNear: right, side: bottom }
```

```yaml case
name: the label of a segment that runs out of the graph is on the part in view
doenetML: |
    <graph name="g" renderer="prefigure">
        <lineSegment endpoints="(-30,1) (6,1)"><label>1</label></lineSegment>
        <lineSegment endpoints="(-30,1) (50,1)"><label>2</label></lineSegment>
        <lineSegment endpoints="(-30,1) (6,1)" labelPosition="upperLeft"><label>3</label></lineSegment>
        <lineSegment endpoints="(-6,1) (30,1)" labelPosition="lowerRight"><label>4</label></lineSegment>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { label: "1", labelNear: middle }
                - { label: "2", labelNear: middle }
                - { label: "3", labelNear: left }
                - { label: "4", labelNear: right }
```

```yaml case
name: a label that would run past the edge of the graph is on the side of its line where it fits
# Beside an edge of the graph, only one side of the line is inside it.
doenetML: |
    <graph name="g" renderer="prefigure">
        <lineSegment endpoints="(-6,9.9) (6,9.9)"><label>A</label></lineSegment>
        <line through="(0,-9.9) (1,-9.9)" labelPosition="bottom"><label>B</label></line>
    </graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ label: A, side: bottom }, { label: B, side: top }] }
```

```yaml case
name: a vector's label is where its position says, whichever way the vector points
doenetML: |
    <graph name="g" renderer="prefigure">
        <vector tail="(-6,1)" head="(6,1)"><label>1</label></vector>
        <vector tail="(-6,1)" head="(6,1)" labelPosition="right"><label>2</label></vector>
        <vector tail="(6,1)" head="(-6,1)" labelPosition="upperRight"><label>3</label></vector>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { label: "1", labelNear: middle, side: top }
                - { label: "2", labelNear: right, side: top }
                - { label: "3", labelNear: right, side: top }
```

```yaml case
name: a vector's label is below it where its position says so
doenetML: |
    <graph name="g" renderer="prefigure">
        <vector tail="(-6,1)" head="(6,1)" labelPosition="bottom"><label>1</label></vector>
        <vector tail="(-6,1)" head="(6,1)" labelPosition="lowerLeft"><label>2</label></vector>
    </graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ label: "1", labelNear: middle, side: bottom }, { label: "2", labelNear: left, side: bottom }] }
expectedFailures:
    js:
        ref: "#995"
        reason: "every label is above its vector"
        fails:
            - 'after the load: renders g: draws[1].side is "top", expected "bottom"'
            - 'after the load: renders g: draws[2].side is "top", expected "bottom"'
    cells:
        ref: "#995"
        reason: "every label is above its vector"
        fails:
            - 'after the load: renders g: draws[1].side is "top", expected "bottom"'
            - 'after the load: renders g: draws[2].side is "top", expected "bottom"'
```

```yaml case
name: a vector's label stays inside the graph, on the part of the vector in view
doenetML: |
    <graph name="g" renderer="prefigure">
        <vector tail="(0,1)" head="(40,1)"><label>1</label></vector>
        <vector tail="(-6,9.9)" head="(6,9.9)"><label>2</label></vector>
    </graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ label: "1", labelNear: middle }, { label: "2", side: bottom }] }
expectedFailures:
    js:
        ref: "#995"
        reason: "one is out of the graph, and one runs past the edge"
        fails:
            - 'after the load: renders g: draws[1].labelNear is "outside", expected "middle"'
            - 'after the load: renders g: draws[2].side is "top", expected "bottom"'
    cells:
        ref: "#995"
        reason: "one is out of the graph, and one runs past the edge"
        fails:
            - 'after the load: renders g: draws[1].labelNear is "outside", expected "middle"'
            - 'after the load: renders g: draws[2].side is "top", expected "bottom"'
```

### graph.prefigure-curves: PreFigure draws a curve, and the region between two, along its functions

**Statement.** PreFigure draws a function, a `<curve>` of one function or two, a curve through points and
a piecewise function where a graph draws them, and a region between two curves over the interval between
its two `boundaryValues`. A curve stops at the ends of its function's domain (curve.function-domain). What a
function's variable is called makes no difference.

PreFigure draws functions from their formulas. One it has no function for (`sign`), a region whose
functions aren't formulas or are flipped, and an object it has no way to draw at all (a `<parabola>`, a
`<regularPolygon>`), isn't drawn, with a warning at it; the rest of the graph is. A label on a curve
isn't drawn, with a warning at the label (DIAGNOSTICS-2.1).

```yaml case
name: a function and a curve of one go where their values say, in the curve's color and width
doenetML: |
    <styleDefinition styleNumber="7" lineColor="orange" lineWidth="6"/>
    <graph name="g" renderer="prefigure">
        <curve styleNumber="7"><function>x^2</function></curve>
        <curve><function>3x</function></curve><curve><function>(x-2)(x-5)</function></curve>
        <function domain="(-1,1)">2x</function>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: curve, passesThrough: [[-3, 9], [0, 0], [10, 100]], color: orange, lineWidth: 6, lineStyle: solid, fillColor: null }
                - { kind: curve, passesThrough: [[-2, -6], [1, 3]] }
                - { kind: curve, passesThrough: [[2, 0], [3, -2], [5, 0]] }
                - { kind: curve, passesThrough: [[-2, null], [0.5, 1], [2, null]] }
```

```yaml case
name: the functions of a formula are drawn, each with its value
doenetML: |
    <graph name="g" renderer="prefigure">
        <function>sin(pi x)</function><function>|x|</function><function>arcsin(x/10)</function><function>arctan(x)</function>
        <function>asin(x/10)</function><function>erf(x)</function><function>max(x, 0)</function><function>atan2(x, 2)</function>
        <function>acot(x)</function><function>log(x, 2)</function><function>round(x, 1)</function>
        <function variable="gamma">gamma!</function><function>arccoth(x)</function>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { passesThrough: [[0.5, 1], [1, 0]] }
                - { passesThrough: [[-3, 3], [2, 2]] }
                - { passesThrough: [[5, 0.5236], [10, 1.5708]] }
                - { passesThrough: [[1, 0.7854], [-1, -0.7854]] }
                - { passesThrough: [[5, 0.5236]] }
                - { passesThrough: [[0.5, 0.5205], [-0.5, -0.5205]] }
                - { passesThrough: [[-3, 0], [2, 2]] }
                - { passesThrough: [[2, 0.7854]] }
                - { passesThrough: [[1, 0.7854], [-1, -0.7854], [0, 1.5708]] }
                - { passesThrough: [[8, 3], [-1, null]] }
                - { passesThrough: [[1.26, 1.3], [-1.26, -1.3]] }
                - { passesThrough: [[3, 6], [4, 24]] }
                - { passesThrough: [[2, 0.5493]] }
```

```yaml case
name: a function of a variable called lambda is drawn
doenetML: |
    <graph name="g" renderer="prefigure">
        <function variable="lambda">lambda^2</function><slopeField><function variables="lambda y">lambda y</function></slopeField>
    </graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ passesThrough: [[2, 4]] }, { marks: [[2, 3, 6]] }] }
expectedFailures:
    js:
        ref: "#5703"
        reason: "neither is drawn, with a warning at each"
        fails:
            - 'after the load: renders g: draws: 0 drawn (), expected 2'
            - 'after the load: unexpected warning doenet-w0170 at "<slopeField><function variables=\"lambda y\">lambda y</function></slopeField>"'
            - 'after the load: unexpected warning doenet-w0170 at "<function variable=\"lambda\">lambda^2</function>"'
    cells:
        ref: "#5703"
        reason: "neither is drawn, with a warning at each"
        fails:
            - 'after the load: renders g: draws: 0 drawn (), expected 2'
            - 'after the load: unexpected warning doenet-w0170 at "<function variable=\"lambda\">lambda^2</function>"'
            - 'after the load: unexpected warning doenet-w0170 at "<slopeField><function variables=\"lambda y\">lambda y</function></slopeField>"'
```

```yaml case
name: a curve of two functions, whatever each calls its variable, one through points, closed or not, and one flipped
doenetML: |
    <graph name="g" renderer="prefigure">
        <curve parMin="-2" parMax="3"><function>3x</function><function>x^2</function></curve>
        <curve><function variable="u">u^2</function><function variable="v">v^3</function></curve>
        <curve through="(0,0) (1,2) (2,1)"/>
        <curve through="(0,0) (1,2) (2,1) (0,0)" periodic/>
        <curve flipFunction><function>x^2</function></curve>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: curve, passesThrough: [[-6, 4], [0, 0], [9, 9], [-7, null], [10, null]], fillColor: null }
                - { kind: curve, passesThrough: [[1, 1], [1, -1], [4, 8], [-1, null]] }
                - { kind: curve, passesThrough: [[0, 0], [1, 2], [2, 1]] }
                - { kind: curve, passesThrough: [[0, 0], [1, 2], [2, 1]] }
                - { kind: curve, passesThrough: [[4, 2], [4, -2], [-1, null]] }
```

```yaml case
name: a function through points, and a piecewise function, each one curve
doenetML: |
    <graph name="g" renderer="prefigure">
        <curve><piecewiseFunction><function domain="(-2,2)">x^3</function><function>x^2</function></piecewiseFunction></curve>
        <curve>
            <piecewiseFunction><function domain="(-2,2)">x^3/10</function><function>x^2</function></piecewiseFunction>
            <piecewiseFunction><function domain="(-3,3)">x</function><function>x^3/10</function></piecewiseFunction>
        </curve>
        <function through="(1,1) (2,2) (3,1)"/><function through="(1,1) (2,2) (3,1)" domain="(1,2)"/>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: curve, passesThrough: [[-3, 9], [-1, -1], [1.5, 3.375], [3, 9]], fillColor: null }
                - { kind: curve, passesThrough: [[0.1, 1], [-0.1, -1], [6.25, 2.5]] }
                - { kind: curve, passesThrough: [[1, 1], [2, 2], [3, 1]] }
                - { kind: curve, passesThrough: [[1, 1], [2, 2], [0.5, null], [2.5, null]] }
```

```yaml case
name: a piecewise function with a piece through points, and one with a piece out of the curve's range
doenetML: |
    <graph name="g" renderer="prefigure">
        <curve><piecewiseFunction><function through="(0,0) (1,1) (2,0)" domain="(-2,2)"/><function>x^2</function></piecewiseFunction></curve>
        <curve parMin="-1" parMax="1"><piecewiseFunction><function through="(2,2) (3,3) (4,2)" domain="(2,4)"/><function domain="(-1,1)">x^2</function></piecewiseFunction></curve>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: curve, passesThrough: [[0, 0], [1, 1], [3, 9], [-3, 9]] }
                - { kind: curve, passesThrough: [[0.5, 0.25], [2, null], [3, null]] }
expectedFailures:
    js:
        ref: "#5664"
        reason: "a warning at the curve with a piece out of its range"
        fails:
            - 'after the load: unexpected warning  at "<curve parMin=\"-1\" parMax=\"1\"><piecewiseFunction><function through=\"(2,2) (3,3) (4,2)\" domain=\"(2,4)\"/><function domain=\"(-1,1)\">x^2</function></piecewiseFunction></curve>": <curve>: function piecewise child 1 has no pieces overlapping the active domain/bounds; child skipped.'
    cells:
        ref: "#5668"
        reason: "neither is drawn"
        fails:
            - 'after the load: renders g: draws: 0 drawn (), expected 2'
```

```yaml case
name: a written range past the function's domain is drawn within the domain
principle: curve.function-domain
doenetML: <graph name="g" renderer="prefigure"><curve parMin="-10" parMax="10"><function domain="(-1,1)">x^2</function></curve></graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: curve, passesThrough: [[-2, null], [0.5, 0.25], [2, null]] }] }
expectedFailures:
    js:
        ref: "#5665"
        reason: "it is drawn past the domain"
        fails:
            - 'after the load: renders g: draws[1].passesThrough: it is drawn at (-2, 4), expected none at x = -2'
            - 'after the load: renders g: draws[1].passesThrough: it is drawn at (2, 4), expected none at x = 2'
    cells:
        ref: "#5665"
        reason: "it is drawn past the domain"
        fails:
            - 'after the load: renders g: draws[1].passesThrough: it is drawn at (-2, 4), expected none at x = -2'
            - 'after the load: renders g: draws[1].passesThrough: it is drawn at (2, 4), expected none at x = 2'
```

```yaml case
name: a curve with no value anywhere in its range isn't drawn, with no diagnostic
doenetML: |
    <graph name="g" renderer="prefigure">
        <curve parMin="-1" parMax="1"><piecewiseFunction><function domain="(2,3)">x^2</function><function domain="(3,4)">x^3</function></piecewiseFunction></curve>
        <curve through="(0,0) (a,2) (2,1)"/>
    </graph>
expect:
    renders:
        g: { kind: prefigure, draws: [] }
expectedFailures:
    js:
        ref: "#5664"
        reason: "a warning at each"
        fails:
            - 'after the load: unexpected warning doenet-w0085 at "<curve parMin=\"-1\" parMax=\"1\"><piecewiseFunction><function domain=\"(2,3)\">x^2</function><function domain=\"(3,4)\">x^3</function></piecewiseFunction></curve>"'
            - 'after the load: unexpected warning doenet-w0085 at "<curve through=\"(0,0) (a,2) (2,1)\"/>"'
```

```yaml case
name: a region covers what is between its curves, over the interval between its two values, in its fill
doenetML: |
    <styleDefinition styleNumber="7" lineColor="red" fillColor="pink"/>
    <graph name="g" renderer="prefigure">
        <regionBetweenCurves boundaryValues="-1 2"><function>x^2</function><function>x+1</function></regionBetweenCurves>
        <regionBetweenCurves boundaryValues="3 -2" styleNumber="7"><function variable="u">|u|</function><function variable="v">cos(pi v)</function></regionBetweenCurves>
        <regionBetweenCurves boundaryValues="0 3"><function variable="gamma">gamma!</function><function>x</function></regionBetweenCurves>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: regionBetweenCurves, covers: [[0, 0, 1], [1, 1, 2], [2, 3, 4], [3, null, null], [-2, null, null]] }
                - { kind: regionBetweenCurves, covers: [[1, -1, 1], [-2, 1, 2], [3, -1, 3], [4, null, null]], color: red, fillColor: pink }
                - { kind: regionBetweenCurves, covers: [[2, 2, 2], [3, 3, 6]] }
```

```yaml case
name: a region of one function isn't drawn, with a warning at it
principle: regionBetweenCurves.diagnostics
doenetML: <graph name="g" renderer="prefigure"><regionBetweenCurves boundaryValues="0 2"><function>x^2</function></regionBetweenCurves></graph>
expect:
    renders:
        g: { kind: prefigure, draws: [] }
    diagnostics:
        - { level: warning, marks: '<regionBetweenCurves boundaryValues="0 2"><function>x^2</function></regionBetweenCurves>' }
expectedFailures:
    cells:
        ref: "#5235"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<regionBetweenCurves boundaryValues=\"0 2\"><function>x^2</function></regionBetweenCurves>"'
```

```yaml case
name: a region and a curve of two functions are drawn where both functions have a value, and so is what is after them
doenetML: |
    <graph name="g1" renderer="prefigure">
        <regionBetweenCurves boundaryValues="-1 1"><function>sqrt(x)</function><function>x</function></regionBetweenCurves><point>(1,2)</point>
    </graph>
    <graph name="g2" renderer="prefigure">
        <regionBetweenCurves boundaryValues="-1 1"><function>sqrt(1-x^2)</function><function>0</function></regionBetweenCurves><point>(1,2)</point>
    </graph>
    <graph name="g3" renderer="prefigure">
        <curve><function>sqrt(x)</function><function>x</function></curve><function>x-5</function>
    </graph>
expect:
    renders:
        g1: { kind: prefigure, draws: [{ kind: regionBetweenCurves, covers: [[0.25, 0.25, 0.5]] }, { kind: point }] }
        g2: { kind: prefigure, draws: [{ kind: regionBetweenCurves, covers: [[0, 0, 1]] }, { kind: point }] }
        g3: { kind: prefigure, draws: [{ kind: curve, passesThrough: [[2, 4]] }, { kind: curve, passesThrough: [[0, -5]] }] }
expectedFailures:
    js:
        ref: "#5673"
        reason: "PreFigure stops at the region or the curve"
        fails:
            - 'after the load: renders g1: its drawing can''t be read: PreFigure draws nothing from a region on: no value at -1'
            - 'after the load: renders g2: its drawing can''t be read: PreFigure draws nothing from a region on: no value at 1.000000000000001'
            - 'after the load: renders g3: its drawing can''t be read: PreFigure draws nothing from a curve on: no value at -10'
    cells:
        ref: "#5673"
        reason: "PreFigure stops at the region or the curve"
        fails:
            - 'after the load: renders g1: its drawing can''t be read: PreFigure draws nothing from a region on: no value at -1'
            - 'after the load: renders g2: its drawing can''t be read: PreFigure draws nothing from a region on: no value at 1.000000000000001'
            - 'after the load: renders g3: its drawing can''t be read: PreFigure draws nothing from a curve on: no value at -10'
```

```yaml case
name: a curve of an odd root is drawn on both sides of 0
principle: number.odd-roots
doenetML: <graph name="g" renderer="prefigure"><function>x^(1/3)</function></graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: curve, passesThrough: [[8, 2], [-8, -2]] }] }
expectedFailures:
    js:
        ref: "#5674"
        reason: "none of it is drawn, as it starts at a complex number"
        fails:
            - 'after the load: renders g: draws[1].passesThrough: it isn''t drawn at x = 8, expected 2'
            - 'after the load: renders g: draws[1].passesThrough: it isn''t drawn at x = -8, expected -2'
    cells:
        ref: "#5674"
        reason: "none of it is drawn, as it starts at a complex number"
        fails:
            - 'after the load: renders g: draws[1].passesThrough: it isn''t drawn at x = 8, expected 2'
            - 'after the load: renders g: draws[1].passesThrough: it isn''t drawn at x = -8, expected -2'
```

```yaml case
name: a curve in a graph whose y bounds are reversed is drawn
principle: graph.crossed-bounds
doenetML: <graph name="g" renderer="prefigure" yMin="10" yMax="-10"><function>x^2</function></graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: curve, passesThrough: [[2, 4]] }] }
    diagnostics:
        - { level: info, marks: '<graph name="g" renderer="prefigure" yMin="10" yMax="-10"><function>x^2</function></graph>' }
expectedFailures:
    js:
        ref: "#5649, #4079"
        reason: "PreFigure draws no curve, and there is no info"
        fails:
            - 'after the load: renders g: draws[1].passesThrough: it isn''t drawn at x = 2, expected 4'
            - 'after the load: no info at "<graph name=\"g\" renderer=\"prefigure\" yMin=\"10\" yMax=\"-10\"><function>x^2</function></graph>"'
    cells:
        ref: "#5649, #4079"
        reason: "PreFigure draws no curve, and there is a warning, not an info"
        fails:
            - 'after the load: renders g: draws[1].passesThrough: it isn''t drawn at x = 2, expected 4'
            - 'after the load: no info at "<graph name=\"g\" renderer=\"prefigure\" yMin=\"10\" yMax=\"-10\"><function>x^2</function></graph>"'
            - 'after the load: unexpected warning cells-graph-bounds-cross at "<graph name=\"g\" renderer=\"prefigure\" yMin=\"10\" yMax=\"-10\"><function>x^2</function></graph>"'
```

```yaml case
name: a curve's control vectors aren't drawn, with no diagnostic
# Pinning: a control is a handle a reader drags, and nothing is dragged in PreFigure's picture.
doenetML: |
    <graph name="g" renderer="prefigure">
        <curve through="(0,0) (1,2) (2,1)"><bezierControls alwaysVisible>(1,1) (-1,1) (1,-1) (-1,-1)</bezierControls></curve>
    </graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: curve, passesThrough: [[1, 2]] }] }
expectedFailures:
    js:
        ref: "#5664"
        reason: "a warning for the controls"
        fails:
            - 'after the load: unexpected warning doenet-w0084 at "<graph name=\"g\" renderer=\"prefigure\">\n    <curve through=\"(0,0) (1,2) (2,1)\"><bezierControls alwaysVisible>(1,1) (-1,1) (1,-1) (-1,-1)</bezierControls></curve>\n</graph>"'
```

```yaml case
name: a formula, a region or an object that PreFigure can't draw is a warning at it, and the rest is drawn
# Pinning: what PreFigure can't draw, and that it is a warning at the object, both cores agree on.
doenetML: |
    <graph name="g" renderer="prefigure">
        <function>sign(x)</function><function>x^2</function><parabola/><regularPolygon/>
        <regionBetweenCurves boundaryValues="-1 2" flipFunctions><function>x^2</function><function>x+1</function></regionBetweenCurves>
        <regionBetweenCurves boundaryValues="0 2"><function through="(0,0) (1,1) (2,0)"/><function>x</function></regionBetweenCurves>
        <regionBetweenCurves boundaryValues="0 3"><function>sign(x)</function><function>x</function></regionBetweenCurves>
    </graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: curve, passesThrough: [[2, 4]] }] }
    diagnostics:
        - { level: warning, marks: "<function>sign(x)</function>" }
        - { level: warning, marks: "<parabola/>" }
        - { level: warning, marks: "<regularPolygon/>" }
        - { level: warning, marks: '<regionBetweenCurves boundaryValues="-1 2" flipFunctions><function>x^2</function><function>x+1</function></regionBetweenCurves>' }
        - { level: warning, marks: '<regionBetweenCurves boundaryValues="0 2"><function through="(0,0) (1,1) (2,0)"/><function>x</function></regionBetweenCurves>' }
        - { level: warning, marks: '<regionBetweenCurves boundaryValues="0 3"><function>sign(x)</function><function>x</function></regionBetweenCurves>' }
```

```yaml case
name: a curve's label isn't drawn, with a warning at the label
principle: DIAGNOSTICS-2.1
doenetML: |
    <graph name="g" renderer="prefigure">
        <curve><function>x^2</function><label>f</label></curve><function>x<label>h</label></function>
    </graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: curve }, { kind: curve }] }
    diagnostics:
        - { level: warning, marks: "<label>f</label>" }
        - { level: warning, marks: "<label>h</label>" }
expectedFailures:
    js:
        ref: "#5666"
        reason: "the warnings are at the curve and the function"
        fails:
            - 'after the load: no warning at "<label>f</label>"'
            - 'after the load: no warning at "<label>h</label>"'
            - 'after the load: unexpected warning doenet-w0086 at "<curve><function>x^2</function><label>f</label></curve>"'
            - 'after the load: unexpected warning doenet-w0086 at "<function>x<label>h</label></function>"'
    cells:
        ref: "#5666"
        reason: "one warning, at the curve"
        fails:
            - 'after the load: no warning at "<label>f</label>"'
            - 'after the load: no warning at "<label>h</label>"'
            - 'after the load: unexpected warning doenet-w0086 at "<curve><function>x^2</function><label>f</label></curve>"'
```

### graph.prefigure-fields: PreFigure draws a field's marks and arrows where they are, along its function

**Statement.** PreFigure draws the marks of a `<slopeField>` and the arrows of a `<vectorField>` as a graph
does without it: at the points of the field's lattice, fewer of them past `maxMarks`, each with its function's slope or
along its vector there, and none where the function has no value (slopeField.marks,
slopeField.lattice, vectorField.arrows). They are in the field's line color and width, an arrow's width
rounded to a whole pixel, as a vector's is. An arrow under 2 pixels long isn't drawn.

PreFigure has a length of its own for a slope field's marks, from how far apart they are, and draws every
field's marks as solid lines that nothing shows through. So a slope field's `markLength`, a dashed or
dotted `lineStyle` and a style definition's `lineOpacity` do nothing here, with a warning: at the attribute when
the field has it (DIAGNOSTICS-2.1), or at the field when a style definition does. Where a unit across isn't as long as a unit
up, `normalize` doesn't make a field's arrows as long as each other, but as long in the graph's units, with a
warning at `normalize`.

A field whose function isn't a formula, as one through points or a piecewise one, isn't drawn, with a
warning at it, though a curve of such a function is (graph.prefigure-curves). Nor is a field, as a curve isn't,
whose formula has a function PreFigure doesn't have (`sign`). A field or a curve that has no value anywhere, as one
with a symbol in its formula that isn't its variable, isn't drawn either, with no diagnostic, as without PreFigure.

```yaml case
name: a slope field's marks have its function's slope, of x and y, of one variable, by its own variables, or one part of a pair
doenetML: |
    <graph name="g" renderer="prefigure">
        <slopeField>y - x</slopeField><slopeField><function>x^2</function></slopeField>
        <slopeField><function variables="s t">t - s</function></slopeField>
        <slopeField><function variables="y x">x - 2y</function></slopeField>
        <slopeField><function numOutputs="1">(x, y)</function></slopeField>
        <slopeField>4cos(pi x) + |y|</slopeField>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: slopeField, marks: [[3, 5, 2], [-1, -4, -3], [0.5, 0, null]], color: "#1F5DFF", lineWidth: 4 }
                - { kind: slopeField, marks: [[3, 5, 9], [3, -1, 9]] }
                - { kind: slopeField, marks: [[3, 5, 2]] }
                - { kind: slopeField, marks: [[3, 5, -1]] }
                - { kind: slopeField, marks: [[3, 5, 3]] }
                - { kind: slopeField, marks: [[1, -2, -2]] }
```

```yaml case
name: a field's marks are at the points of its lattice, and in its function's domain
principle: slopeField.lattice
doenetML: |
    <graph name="g" renderer="prefigure">
        <slopeField dx="2" dy="0.5" xOffset="1" yOffset="0.25">y</slopeField>
        <slopeField dx="-2" dy="-0.5" xOffset="1" yOffset="0.25">y</slopeField>
        <slopeField><function variables="x y" domain="[0,5) (-2,2]">x y</function></slopeField>
        <slopeField><function domain="[1.5,3]">x</function></slopeField>
        <vectorField normalize dx="5"><function variables="x y" domain="(-infinity,infinity) [0,infinity)">(1, sqrt(y))</function></vectorField>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: slopeField, marks: [[1, 0.25, 0.25], [-9, 9.75, 9.75], [0, 0.25, null], [1, 0, null]] }
                - { kind: slopeField, marks: [[1, 0.25, 0.25], [-9, 9.75, 9.75], [0, 0.25, null], [1, 0, null]] }
                - { kind: slopeField, marks: [[0, 2, 0], [4, -1, -4], [5, 1, null], [-1, 1, null], [1, -2, null], [1, 3, null]] }
                - { kind: slopeField, marks: [[2, 9, 2], [3, -9, 3], [1, 0, null], [4, 0, null]] }
                - { kind: vectorField, marks: [[5, 0, [24, 0]], [5, -1, null], [1, 0, null]] }
```

```yaml case
# Pinning: which lines: both renderers of a graph count them from the offsets, and leave out no more than it
# takes to come to `maxMarks`.
name: past maxMarks, a field keeps the marks of every second line of its lattice, or of every third
doenetML: |
    <graph name="g" renderer="prefigure">
        <slopeField maxMarks="200">y</slopeField><slopeField maxMarks="100">y</slopeField>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: slopeField, marks: [[0, 0, 0], [2, 2, 2], [-10, 10, 10], [1, 2, null], [2, 3, null]] }
                - { kind: slopeField, marks: [[0, 0, 0], [3, 3, 3], [-9, 9, 9], [2, 3, null], [3, 2, null], [10, 10, null]] }
```

```yaml case
# Pinning: the arrow at 0.5, of 1.2 pixels, isn't drawn: both cores have PreFigure draw it, which leaves out one
# under 2.
name: a vector field's longest arrow is markLength pixels long, and with normalize every one is
principle: vectorField.arrows
doenetML: |
    <graph name="g" renderer="prefigure">
        <vectorField dx="0.5">(x, 0)</vectorField><vectorField markLength="50">(3, 4)</vectorField>
        <vectorField normalize><function variables="s t">(t, s)</function></vectorField>
        <vectorField normalize markLength="10">(3y, 4y)</vectorField>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: vectorField, marks: [[10, 1, [24, 0]], [-5, 1, [-12, 0]], [1, 1, [2.4, 0]], [0.5, 1, null], [0, 1, null]] }
                - { kind: vectorField, marks: [[0, 0, [30, 40]], [-3, 7, [30, 40]]] }
                - { kind: vectorField, marks: [[4, 3, [14.4, 19.2]], [-3, 4, [19.2, -14.4]]] }
                - { kind: vectorField, marks: [[2, 1, [6, 8]], [2, -9, [-6, -8]], [2, 0, null]] }
```

```yaml case
name: a field of very short or very long vectors has its arrows, and one with both has each with normalize
doenetML: |
    <graph name="g" renderer="prefigure">
        <vectorField>(10^(-12), 0)</vectorField><vectorField>(10^(-309), 0)</vectorField>
        <vectorField>(10^200, 0)</vectorField>
        <vectorField normalize>(10^(-12) y, 0)</vectorField><vectorField normalize>(10^200 x, 10^(-200))</vectorField>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: vectorField, marks: [[1, 1, [24, 0]]] }
                - { kind: vectorField, marks: [[1, 1, [24, 0]]] }
                - { kind: vectorField, marks: [[1, 1, [24, 0]]] }
                - { kind: vectorField, marks: [[1, 1, [24, 0]], [1, -9, [-24, 0]]] }
                - { kind: vectorField, marks: [[1, 1, [24, 0]], [0, 1, [0, 24]]] }
```

```yaml case
name: a field with no point in its domain, no value or no length isn't drawn, nor a hidden one, nor a vector field of width 0
doenetML: |
    <graph name="g" renderer="prefigure">
        <slopeField><function domain="[20,30]">x</function></slopeField><slopeField>ln(-1 - x^2)</slopeField>
        <vectorField>(0, 0)</vectorField><vectorField>(sqrt(-1 - x^2), 1)</vectorField>
        <vectorField lineWidth="0">(y, -x)</vectorField><slopeField hide>y</slopeField><point>(1,2)</point>
    </graph>
expect:
    renders: { g: { kind: prefigure, draws: [{ kind: point }] } }
```

```yaml case
name: a field has its line's color and width, an arrow's in whole pixels
doenetML: |
    <styleDefinition styleNumber="7" lineColor="orange" lineWidth="6"/>
    <graph name="g" renderer="prefigure">
        <slopeField styleNumber="7">y</slopeField><vectorField styleNumber="7">(y, -x)</vectorField>
        <vectorField lineWidth="2.5">(y, -x)</vectorField>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: slopeField, color: orange, lineWidth: 6 }
                - { kind: vectorField, color: orange, lineWidth: 6 }
                - { kind: vectorField, lineWidth: 3 }
```

```yaml case
name: a slope field's markLength, and a field's dashes and opacity, do nothing, with a warning at each
principle: DIAGNOSTICS-2.1
doenetML: |
    <styleDefinition styleNumber="7" lineOpacity="0.3"/><styleDefinition styleNumber="8" lineStyle="dashed"/>
    <graph name="g" renderer="prefigure">
        <slopeField markLength="30">y</slopeField><vectorField lineStyle="dotted">(y, -x)</vectorField>
        <slopeField styleNumber="7">y</slopeField><slopeField styleNumber="8">x</slopeField>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: slopeField, marks: [[1, 2, 2]] }
                - { kind: vectorField, lineStyle: solid }
                - { kind: slopeField, opacity: 1 }
                - { kind: slopeField, lineStyle: solid }
    diagnostics:
        - { level: warning, marks: 'markLength="30"' }
        - { level: warning, marks: 'lineStyle="dotted"' }
        - { level: warning, marks: '<slopeField styleNumber="7">y</slopeField>' }
        - { level: warning, marks: '<slopeField styleNumber="8">x</slopeField>' }
expectedFailures:
    js:
        ref: "#5699"
        reason: "the warnings are at the whole field, and there is none for the opacity"
        fails:
            - 'after the load: no warning at "markLength=\"30\""'
            - 'after the load: no warning at "lineStyle=\"dotted\""'
            - 'after the load: no warning at "<slopeField styleNumber=\"7\">y</slopeField>"'
            - 'after the load: unexpected warning doenet-w0173 at "<slopeField markLength=\"30\">y</slopeField>"'
            - 'after the load: unexpected warning doenet-w0175 at "<vectorField lineStyle=\"dotted\">(y, -x)</vectorField>"'
    cells:
        ref: "#5699"
        reason: "the warnings are at the whole field, and there is none for the opacity"
        fails:
            - 'after the load: no warning at "markLength=\"30\""'
            - 'after the load: no warning at "lineStyle=\"dotted\""'
            - 'after the load: no warning at "<slopeField styleNumber=\"7\">y</slopeField>"'
            - 'after the load: unexpected warning doenet-w0173 at "<slopeField markLength=\"30\">y</slopeField>"'
            - 'after the load: unexpected warning doenet-w0175 at "<vectorField lineStyle=\"dotted\">(y, -x)</vectorField>"'
```

```yaml case
# Pinning: how long: the 24 pixels of markLength are an arrow's whose units across and up are as long as the
# two scales' geometric mean, so here one across is half as long and one up twice as long.
name: with normalize, arrows on axes of different scales are as long in the graph's units, with a warning at normalize
doenetML: <graph name="g" renderer="prefigure" xMin="-20" xMax="20" yMin="-5" yMax="5"><vectorField normalize>(y, -x)</vectorField></graph>
expect:
    renders:
        g:
            kind: prefigure
            draws: [{ kind: vectorField, marks: [[0, 1, [12, 0]], [-1, 0, [0, 48]], [0, 0, null]] }]
    diagnostics: [{ level: warning, marks: normalize }]
expectedFailures:
    js:
        ref: "#5699"
        reason: "the warning is at the whole field"
        fails:
            - 'after the load: no warning at "normalize"'
            - 'after the load: unexpected warning doenet-w0174 at "<vectorField normalize>(y, -x)</vectorField>"'
    cells:
        ref: "#5699"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "normalize"'
```

```yaml case
name: a field PreFigure has no formula for is a warning at it, and the rest is drawn
doenetML: |
    <graph name="g" renderer="prefigure">
        <slopeField><function through="(0,0) (1,1) (2,0)"/></slopeField><slopeField>sign(x)</slopeField>
        <vectorField>(1, sign(x))</vectorField><point>(1,2)</point>
    </graph>
expect:
    renders: { g: { kind: prefigure, draws: [{ kind: point }] } }
    diagnostics:
        - { level: warning, marks: '<slopeField><function through="(0,0) (1,1) (2,0)"/></slopeField>' }
        - { level: warning, marks: "<slopeField>sign(x)</slopeField>" }
        - { level: warning, marks: "<vectorField>(1, sign(x))</vectorField>" }
```

```yaml case
name: a field of a piecewise function isn't drawn, with a warning at it
doenetML: |
    <setup>
      <piecewiseFunction name="f"><function domain="(-infinity, 0)">1</function><function domain="[0, infinity)">2</function></piecewiseFunction>
    </setup>
    <graph name="g" renderer="prefigure"><slopeField>$f</slopeField><point>(1,2)</point></graph>
expect:
    renders: { g: { kind: prefigure, draws: [{ kind: point }] } }
    diagnostics: [{ level: warning, marks: "<slopeField>$f</slopeField>" }]
```

```yaml case
name: a field or a curve of a formula with another symbol has no value, so it isn't drawn, with no diagnostic
principle: slopeField.marks
doenetML: |
    <graph name="g" renderer="prefigure">
        <slopeField>k x</slopeField><slopeField><function variables="t s">x + t</function></slopeField>
        <curve><function>k x</function></curve><function>k x</function><point>(1,2)</point>
    </graph>
expect:
    renders: { g: { kind: prefigure, draws: [{ kind: point }] } }
expectedFailures:
    js:
        ref: "#5700"
        reason: "a warning at each"
        fails:
            - 'after the load: unexpected warning doenet-w0170 at "<slopeField>k x</slopeField>"'
            - 'after the load: unexpected warning doenet-w0170 at "<slopeField><function variables=\"t s\">x + t</function></slopeField>"'
            - 'after the load: unexpected warning doenet-w0170 at "<curve><function>k x</function></curve>"'
            - 'after the load: unexpected warning doenet-w0170 at "<function>k x</function>"'
    cells:
        ref: "#5700"
        reason: "a warning at each"
        fails:
            - 'after the load: unexpected warning doenet-w0170 at "<slopeField>k x</slopeField>"'
            - 'after the load: unexpected warning doenet-w0170 at "<slopeField><function variables=\"t s\">x + t</function></slopeField>"'
            - 'after the load: unexpected warning doenet-w0170 at "<curve><function>k x</function></curve>"'
            - 'after the load: unexpected warning doenet-w0170 at "<function>k x</function>"'
```

```yaml case
name: a field has no mark where its function has no value, and has the others, and what is after it is drawn
principle: slopeField.marks
doenetML: |
    <graph name="g" renderer="prefigure">
        <slopeField>sqrt(y)</slopeField><vectorField normalize>(1, ln(y))</vectorField><point>(1,2)</point>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: slopeField, marks: [[1, 4, 2], [1, -4, null]] }
                - { kind: vectorField, marks: [[1, 1, [24, 0]], [1, -4, null], [1, 0, null]] }
                - { kind: point }
expectedFailures:
    js:
        ref: "#5673"
        reason: "PreFigure stops at the field, and there is a warning at each"
        fails:
            - 'after the load: renders g: its drawing can''t be read: PreFigure draws nothing from a field on: no value at [-10,-10]'
            - 'after the load: unexpected warning doenet-w0172 at "<slopeField>sqrt(y)</slopeField>"'
            - 'after the load: unexpected warning doenet-w0172 at "<vectorField normalize>(1, ln(y))</vectorField>"'
    cells:
        ref: "#5673"
        reason: "PreFigure stops at the field"
        fails:
            - 'after the load: renders g: its drawing can''t be read: PreFigure draws nothing from a field on: no value at [-10,-10]'
```

```yaml case
name: a slope field has an upright mark where its slope is infinite, of either sign, and none at 0/0
principle: slopeField.marks
doenetML: <graph name="g" renderer="prefigure"><slopeField>y/x</slopeField></graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: slopeField, marks: [[1, 4, 4], [0, 4, upright], [0, -4, upright], [0, 0, null]] }] }
```

```yaml case
name: a slope field has an upright mark where a logarithm is infinite, and what is after it is drawn
principle: slopeField.marks
doenetML: <graph name="g" renderer="prefigure"><slopeField>ln(|x|)</slopeField><point>(1,2)</point></graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: slopeField, marks: [[1, 4, 0], [0, 4, upright]] }, { kind: point }] }
expectedFailures:
    js:
        ref: "#5673"
        reason: "PreFigure stops at the field, and there is a warning at it"
        fails:
            - 'after the load: renders g: its drawing can''t be read: PreFigure draws nothing from a field on: no value at [0,-10]'
            - 'after the load: unexpected warning doenet-w0172 at "<slopeField>ln(|x|)</slopeField>"'
    cells:
        ref: "#5673"
        reason: "PreFigure stops at the field"
        fails:
            - 'after the load: renders g: its drawing can''t be read: PreFigure draws nothing from a field on: no value at [0,-10]'
```

```yaml case
name: a vector field has no arrow where its function divides by 0, and has the others
principle: vectorField.arrows
doenetML: <graph name="g" renderer="prefigure"><vectorField>(1/x, 0)</vectorField></graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: vectorField, marks: [[1, 1, [24, 0]], [-2, 1, [-12, 0]], [0, 1, null]] }] }
```

```yaml case
name: a reader hears of a field, and it is highlighted
principle: annotations.ref
doenetML: |
    <graph name="g" renderer="prefigure">
        <slopeField name="s">y - x</slopeField><vectorField name="v">(y, -x)</vectorField>
        <annotations>
            <annotation ref="$s" text="slopes"/><annotation ref="$v" text="arrows"/>
        </annotations>
    </graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: slopeField }, { kind: vectorField }], spoken: { about: 1, text: slopes } }
```

### graph.prefigure-text: PreFigure draws a text, a math, a number and a label at its anchor

**Statement.** What a graph places at an anchor as words or math (a `<text>`, a `<number>`, a
`<math>`, an `<m>`, an `<me>`, an `<md>`, a `<label>`, and each entry of a list of them) is drawn by
PreFigure at its `anchor`, on the side `positionFromAnchor` says (graph.anchor), in its style's
text color, and only once. An `<md>` keeps its rows and what it aligns, but a numbered row is drawn
without its number. What shows nothing, such as an empty text, isn't drawn, and an empty `<math>` is
its blank, `＿`. One whose anchor has a coordinate that isn't a number isn't drawn until it is one
(graph.anchor).

```yaml case
name: a text, a number, a math, an m and a label are drawn at their anchors, in the page's color
doenetML: |
    <graph name="g" renderer="prefigure">
        <text anchor="(1,2)">hello</text>
        <number anchor="(3,4)">5</number>
        <math anchor="(-1,-2)">x^2</math>
        <m anchor="(-3,-4)">\alpha x</m>
        <label anchor="(5,6)">L <m>y</m></label>
        <text>a &lt; b &amp; c</text>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: text, at: [1, 2], text: hello, side: center, color: black }
                - { kind: text, at: [3, 4], text: "5", side: center, color: black }
                - { kind: text, at: [-1, -2], text: '\(x^{2}\)', side: center, color: black }
                - { kind: text, at: [-3, -4], text: '\(\alpha x\)', side: center, color: black }
                - { kind: text, at: [5, 6], text: 'L \(y\)', side: center, color: black }
                - { kind: text, at: [0, 0], text: a < b & c, side: center }
```

```yaml case
name: an integer, a value of a function, an me and an mdn are drawn as the kind each is
doenetML: |
    <function name="f">x^2</function>
    <graph name="g" renderer="prefigure">
        <integer anchor="(1,1)">3</integer>
        <evaluate anchor="(4,4)" function="$f" input="2"/>
        <me anchor="(3,3)">y</me>
        <mdn anchor="(2,2)"><mrow>a = b</mrow></mdn>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { kind: text, at: [1, 1], text: "3" }
                - { kind: text, at: [4, 4], text: '\(4\)' }
                - { kind: text, at: [3, 3], text: '\(y\)' }
                - { kind: text, at: [2, 2], text: '\(\begin{aligned}a=b\end{aligned}\)' }
```

```yaml case
name: an md keeps its rows aligned, and a numbered row is drawn without its number
doenetML: |
    <graph name="g" renderer="prefigure">
        <md anchor="(1,1)"><mrow>a &amp;= b</mrow><mrow number>c &amp;= d</mrow></md>
    </graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: text, at: [1, 1], text: '\(\begin{aligned}a&=b\\c&=d\end{aligned}\)' }] }
```

```yaml case
name: positionFromAnchor is the side of the anchor a text is drawn on
doenetML: |
    <graph name="g" renderer="prefigure">
        <text positionFromAnchor="upperRight">1</text><text positionFromAnchor="upperLeft">2</text>
        <text positionFromAnchor="lowerRight">3</text><text positionFromAnchor="lowerLeft">4</text>
        <text positionFromAnchor="top">5</text><text positionFromAnchor="bottom">6</text>
        <text positionFromAnchor="left">7</text><text positionFromAnchor="right">8</text>
        <text positionFromAnchor="center">9</text>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { text: "1", side: upperright }
                - { text: "2", side: upperleft }
                - { text: "3", side: lowerright }
                - { text: "4", side: lowerleft }
                - { text: "5", side: top }
                - { text: "6", side: bottom }
                - { text: "7", side: left }
                - { text: "8", side: right }
                - { text: "9", side: center }
```

```yaml case
name: a text is drawn in its style's text color, white too
doenetML: |
    <styleDefinition styleNumber="7" textColor="red"/><styleDefinition styleNumber="8" textColor="white"/>
    <graph name="g" renderer="prefigure"><text styleNumber="7">a</text><text styleNumber="8">b</text></graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ text: a, color: red }, { text: b, color: white }] }
```

```yaml case
name: a hidden or empty text, an empty m and an empty md aren't drawn, and an empty math is its blank
doenetML: |
    <graph name="g" renderer="prefigure">
        <text hide>hidden</text><text></text><m></m><md></md><math></math><text>shown</text>
    </graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ text: '\(＿\)' }, { text: shown }] }
```

```yaml case
name: a point's label is drawn with the point, not again as a text, and a short description isn't drawn
doenetML: |
    <graph name="g" renderer="prefigure">
        <shortDescription>A labeled point</shortDescription>
        <point>(1,2)<label>P</label></point>
    </graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ kind: point, label: P }] }
```

```yaml case
name: a text of a repeat, one from a reference and one in a graph inside are drawn
doenetML: |
    <text name="o">copied</text>
    <graph name="g1" renderer="prefigure">
        <repeatForSequence from="1" to="2" valueName="i"><text anchor="($i,-5)">R$i</text></repeatForSequence>
        $o
    </graph>
    <graph name="g2" renderer="prefigure"><graph><text anchor="(-3,3)">nested</text></graph></graph>
expect:
    renders:
        g1: { kind: prefigure, draws: [{ at: [1, -5], text: R1 }, { at: [2, -5], text: R2 }, { at: [0, 0], text: copied }] }
        g2: { kind: prefigure, draws: [{ at: [-3, 3], text: nested }] }
```

```yaml case
name: a text, a math and a number written outside a graph and read in it by a reference are drawn at their anchors
doenetML: |
    <setup><text name="t" anchor="(1,2)">a</text><number name="n" anchor="(5,6)">7</number></setup><p><math name="m" anchor="(3,4)">x</math></p>
    <graph name="g" renderer="prefigure">$t $m $n</graph>
expect: { renders: { g: { kind: prefigure, draws: [{ at: [1, 2], text: a }, { at: [3, 4], text: '\(x\)' }, { at: [5, 6], text: "7" }] } } }
expectedFailures:
    cells:
        ref: "#5828"
        reason: "its anchor isn't sent, so it is drawn at the origin"
        fails:
            - "after the load: renders g: draws[1].at"
            - "after the load: renders g: draws[2].at"
            - "after the load: renders g: draws[3].at"
```

```yaml case
name: each entry of a list of texts, numbers or maths is drawn once, at its own anchor
doenetML: |
    <graph name="g" renderer="prefigure">
        <list type="text">a b</list>
        <list type="text"><text anchor="(1,2)">p</text><text anchor="(3,4)" positionFromAnchor="left">q</text></list>
        <list type="number">7 8</list>
        <list type="math"><math anchor="(5,5)">x</math><math anchor="(6,6)">y</math></list>
    </graph>
expect:
    renders:
        g:
            kind: prefigure
            draws:
                - { at: [0, 0], text: a }
                - { at: [0, 0], text: b }
                - { at: [1, 2], text: p, side: center }
                - { at: [3, 4], text: q, side: left }
                - { at: [0, 0], text: "7" }
                - { at: [0, 0], text: "8" }
                - { at: [5, 5], text: '\(x\)' }
                - { at: [6, 6], text: '\(y\)' }
```

```yaml case
name: a text whose anchor has a coordinate that isn't a number isn't drawn
doenetML: <graph name="g" renderer="prefigure"><text anchor="(a,2)">T</text><text>shown</text></graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ text: shown }] }
expectedFailures:
    js:
        ref: "#5644"
        reason: "it is drawn, the coordinate read as 0"
        fails:
            - 'after the load: renders g: draws: 2 drawn (text, text), expected 1'
    cells:
        ref: "#5644"
        reason: "it is drawn, the coordinate read as 0"
        fails:
            - 'after the load: renders g: draws: 2 drawn (text, text), expected 1'
```

```yaml case
name: what a graph can't show as words, such as a periodic set, isn't drawn
# Pinning: no principle says what a graph does with a `<periodicSet>`; both cores draw nothing for it
# and say nothing.
doenetML: <graph name="g" renderer="prefigure"><periodicSet offsets="1" period="2"/><text>shown</text></graph>
expect:
    renders:
        g: { kind: prefigure, draws: [{ text: shown }] }
```
