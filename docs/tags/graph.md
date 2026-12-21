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
(ATTRIBUTES-1.1, DIAGNOSTICS-2.8). Each bound is a property of the graph (PROPERTIES-2.1), and so
are `xScale` and `yScale`, the width `xMax − xMin` and the height `yMax − yMin` of the region.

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
    cells:
        ref: "#3075"
        reason: "an error at the whole graph, which isn't drawn, and every bound is blank"
        fails:
            - "after the load: shows"
            - "after the load: renders g: it is not drawn"
            - "after the load: $g.xMin is"
            - 'after the load: no error at "xMin=\"abc\""'
            - 'after the load: unexpected error cells-bad-attribute-value at "<graph name=\"g\" xMin=\"abc\"/>"'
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

**Statement.** A graph with `fixAxes` can't be panned or zoomed: a reader's navigation is
refused, and it is drawn with no navigation bar. `fixAxes` holds only the bounds: the objects in
the graph can still be dragged. A `fixed` graph refuses every change (INHERITANCE-1.1), so it has
`fixAxes` too, and the objects in it are fixed as well (INHERITANCE-1.5). `fixAxes` is a property
of the graph (PROPERTIES-2.1), true for a fixed graph. An extend or a copy of a graph with
`fixAxes` has it too (REFERENCES-1.5, INHERITANCE-1.7).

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
expectedFailures:
    cells:
        ref: "#3320"
        reason: "a graph's boolean property is 0 or 1"
        fails:
            - "after the load: $g1.fixAxes is"
            - "after the load: $g2.fixAxes is"
            - "after the load: $g3.fixAxes is"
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
expectedFailures:
    cells:
        ref: "#4067"
        reason: "the extend is sent fixAxes false and $g2.fixAxes is 0, though the pan is refused"
        fails:
            - "after the load: renders g2: navigable"
            - "after the load: renders g2: navigationBar"
            - "after the load: $g2.fixAxes is"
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
expectedFailures:
    cells:
        ref: "#4067"
        reason: "the copy has no fixAxes, and the pan moves it"
        fails:
            - "after the load: renders g3: navigable"
            - "after step 1 (navigate): renders g3: xMin"
            - "after step 1 (navigate): renders g3: xMax"
            - "after step 1 (navigate): renders g3: yMin"
            - "after step 1 (navigate): renders g3: yMax"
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
expectedFailures:
    cells:
        ref: "#3320"
        reason: "a graph's boolean property is 0 or 1"
        fails:
            - "after the load: $g.displayXAxis is"
            - "after the load: $g.displayYAxis is"
            - "after the load: $g.displayXAxisTicks is"
            - "after the load: $g.displayXAxisTickLabels is"
            - "after the load: $g.showBorder is"
            - "after the load: $g.showNavigation is"
```

### graph.grid: `grid` draws grid lines, `medium` or `dense`, or at the spacings written

**Statement.** A graph draws no grid unless `grid` is written. `grid` with no value, or `true`, is
`medium`; `dense` is denser; `none` or `false` draws none. The keyword is read without case
(ATTRIBUTES-1.1). Two numbers, `grid="1 2"`, draw grid lines that far apart across and up; a
number may be any math (`pi/2`), and the two may be separated by a comma, as any list of two
(LISTS-1.6). It may come from a reference, a text that is one of the keywords or two numbers, and
follows it (ATTRIBUTES-1.2). A copy of a graph has its grid (INHERITANCE-1.7).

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
expectedFailures:
    cells:
        ref: "#4069"
        reason: "the grid is split at spaces only: no grid, with a warning"
        fails:
            - "after the load: renders g: grid"
            - 'after the load: unexpected warning doenet-w0119 at "<graph name=\"g\" grid=\"1,2\"/>"'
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
```

```yaml case
name: a copy of a graph has its grid
principle: INHERITANCE-1.7
doenetML: <graph name="g" grid="dense"/><graph name="g2" copy="$g"/><graph name="g3" extend="$g"/>
expect:
    renders:
        g2: { grid: dense }
        g3: { grid: dense }
expectedFailures:
    cells:
        ref: "#4067"
        reason: "the copy has no grid"
        fails:
            - "after the load: renders g2: grid"
```

## Size

### graph.size: a graph is drawn at one of five widths, `medium` unless written, and at its aspect ratio

**Statement.** A graph is drawn at one of five widths, its `size`: `tiny`, `small`, `medium` (the
default), `large` or `full`, 70, 255, 425, 595 or 850 pixels wide; the keyword is read without case
(ATTRIBUTES-1.1). A `width` written instead is drawn at the size nearest it, a percentage of the
width available as a percentage of `full`. Its height is its width over its `aspectRatio`, 1
unless written, a number or a fraction (`2/1`). `size` and `aspectRatio` are properties of the
graph (PROPERTIES-2.1), `size` the keyword it is drawn at.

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

### graph.identical-axis-scales: with `identicalAxisScales`, a unit is as long across as up

**Statement.** With `identicalAxisScales`, a unit across is drawn as long as a unit up: the
graph's aspect ratio is its `xScale` over its `yScale`. When `aspectRatio` is written too, the
bounds not written follow from it: with `xMin` and `xMax` written, the y range is centered where
it would be and as tall as the ratio says; with none written, x runs from −10 to 10. When a reader
navigates, the aspect ratio follows the new bounds unless `aspectRatio` is written. It is a
property of the graph (PROPERTIES-2.1).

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
name: identicalAxisScales is a property
principle: PROPERTIES-2.1
doenetML: <graph name="g1"/><graph name="g2" identicalAxisScales/>
expect:
    references:
        - { ref: $g1.identicalAxisScales, value: false }
        - { ref: $g2.identicalAxisScales, value: true }
expectedFailures:
    cells:
        ref: "#3000"
        reason: "a graph has no property identicalAxisScales"
        fails:
            - "after the load: $g1.identicalAxisScales is"
            - "after the load: $g2.identicalAxisScales is"
```

### graph.layout: `displayMode` and `horizontalAlign` place a graph on the page

**Statement.** A graph is a block of its own, centered, unless written otherwise: `displayMode`
is `block` or `inline`, and `horizontalAlign` is `center`, `left` or `right`. Each is a property of
the graph (PROPERTIES-2.1).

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

## Axis labels

### graph.label-placement: an axis label is drawn at the end of its axis, where the graph says

**Statement.** The x-axis's label (an `<xLabel>`) is drawn at the axis's `right` end unless
`xLabelPosition` is `left`; the y-axis's (a `<yLabel>`) at its `top` unless `yLabelPosition` is
`bottom`, and to the `left` of the axis unless `yLabelAlignment` is `right`. Each keyword is read
without case (ATTRIBUTES-1.1), and each is a property of the graph (PROPERTIES-2.1).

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
expectedFailures:
    cells:
        ref: "#3294"
        reason: "the placements are properties, but aren't sent to the renderer"
        fails:
            - "after the load: renders g: xLabelPosition"
            - "after the load: renders g: yLabelPosition"
            - "after the load: renders g: yLabelAlignment"
```

## What a graph holds

### graph.children: a graph draws the graphical objects in it, and what it can place at an anchor

**Statement.** A graph draws the graphical objects written in it (points, lines, curves, …),
those in a `<group>` in it (PLACEMENT-1.2), and what it can place at an anchor (a `<text>`, a
`<math>`, a `<number>`, an `<image>`), its axis labels and its legend. Other content (text, a
`<p>`, a `<section>`) isn't drawn, with a warning at the graph. A graph written inside a graph is
drawn in the outer graph, in the outer graph's region: its objects are drawn there, and
navigating it navigates the outer graph.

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
name: text, a paragraph or a section in a graph isn't drawn, with a warning
doenetML: <graph><point>(1,2)</point>hello<p>para</p><section>sec</section></graph>
expect:
    shows: "[graph: point]"
    diagnostics:
        - { level: warning, marks: "<graph><point>(1,2)</point>hello<p>para</p><section>sec</section></graph>" }
expectedFailures:
    cells:
        ref: "#4061"
        reason: "no warning, and the paragraph and the section are drawn in the graph"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<graph><point>(1,2)</point>hello'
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
    shows: "[graph: point] t[graph: point] [graph: point] [graph: point]"
```
