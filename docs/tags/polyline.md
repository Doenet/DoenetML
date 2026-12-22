# `<polyline>`

What a `<polyline>` does: how its vertices are written, what it gives as properties, how a reader
drags it, whole or by one vertex, and how it is drawn. A polyline is a polygon's open path: drawn
through its vertices in order, with no side from the last back to the first and no inside to fill.
This is a tag spec ([README](README.md)): each statement has an id from what it says,
`polyline.vertices`, and under it the cases that check it, run on the JavaScript core and the cells
core. Where a polyline does what a polygon does, the statement names the polygon's
([polygon.md](polygon.md)) and its cases check it on a polyline. What every graphical object shares
(`fixed`, `fixLocation`, `draggable`, a drag passing back through what a vertex is written from, a
reference, a reload, being drawn in its style with its label) is stated by the principles, and
checked there, with polylines among their cases.

A result reads as the principle cases do: `shows` is what the document shows, a graph the kinds it
draws, `[graph: polyline]`; `renders` is what a polyline in a graph is drawn as (its vertices, its
label, its style, and which of its parts a reader can drag); a reference check is a reference's
exact `value`, written at the end of the document without changing it.

## Vertices

### polyline.vertices: a polyline is drawn through its `vertices`, in the order written

**Statement.** `vertices` lists a polyline's vertices as a polygon's does (polygon.vertices): points
separated by spaces or by commas, a point written as a reference being that point, a list of points
one vertex per entry, and a vertex written as a number or a symbol, or vertices of different
dimensions, as a polygon's (polygon.vertex-not-a-point, polygon.dimensions). In a graph the polyline is drawn through them in the order written, from the
first to the last, with a handle at each vertex. With nothing else written, it has no label and a
reader can drag it whole and by each vertex. An empty `vertices` (`vertices=""`) is a list of no
points, a value a polyline takes, with no diagnostic: the polyline has no vertices, as with none
written (polyline.properties). Outside a graph it draws nothing (DIAGNOSTICS-2.1,
whose cases have shapes among them).

```yaml case
name: a polyline through four vertices
doenetML: <graph><polyline name="c" vertices="(0,0) (2,2) (-1,5) (-5,1)"/></graph>
expect:
    shows: "[graph: polyline]"
    renders:
        c:
            kind: polyline
            vertices: [[0, 0], [2, 2], [-1, 5], [-5, 1]]
            label: ""
            labelHasLatex: false
            movable: true
            verticesMovable: [true, true, true, true]
```

```yaml case
name: vertices written from points, separated by commas
doenetML: |
    <graph>
      <point name="A">(1,2)</point>
      <polyline name="c" vertices="$A, (3,4), (5,0)"/>
    </graph>
expect:
    renders:
        c: { vertices: [[1, 2], [3, 4], [5, 0]] }
    references:
        - { ref: $c.numVertices, value: 3 }
```

```yaml case
name: a vertex written as a number, as a symbol, or with a third coordinate, as a polygon's
doenetML: |
    <graph>
      <polyline name="a" vertices="(1,2) 3 (5,6)"/>
      <polyline name="b" vertices="(1,2) A (5,6)"/>
      <polyline name="d" vertices="(1,2) (4,5,6) (7,8)"/>
    </graph>
expect:
    renders:
        a: { vertices: [[1, 2], [null, null], [5, 6]] }
    references:
        - { ref: $a.numVertices, value: 3 }
        - { ref: "$b.vertices[2]", value: A }
        - { ref: $d.numDimensions, value: 3 }
        - { ref: "$d.vertices[1][3]", value: 0 }
    diagnostics:
        - { level: error, marks: 'vertices="(1,2) 3 (5,6)"' }
        - { level: warning, marks: 'vertices="(1,2) (4,5,6) (7,8)"' }
expectedFailures:
    js:
        ref: "#4070, #4072"
        reason: "the number is read as the vertex (3, 0) and the symbol as (A, 0), and nothing is diagnosed"
        fails:
            - "after the load: renders a: vertices"
            - "after the load: $b.vertices[2] is"
            - 'after the load: no error at "vertices='
            - 'after the load: no warning at "vertices='
    cells:
        ref: "#4070, #3441, #2989, #4072"
        reason: "an error at the whole tag for the number and for the third coordinate, neither polyline made, and the symbol NaN with a warning at the whole tag"
        fails:
            - "after the load: renders a: it is not drawn"
            - "after the load: $a.numVertices is"
            - "after the load: $b.vertices[2] is"
            - "after the load: $d.numDimensions is"
            - "after the load: $d.vertices[1][3] is"
            - 'after the load: no error at "vertices='
            - 'after the load: no warning at "vertices='
            - 'after the load: unexpected error cells-bad-math at "<polyline name=\"a\"'
            - 'after the load: unexpected warning cells-point-not-numerical at "<polyline name=\"b\"'
            - 'after the load: unexpected error cells-bad-math at "<polyline name=\"d\"'
```

```yaml case
name: a polyline whose only vertex is a symbol is made, with one vertex
doenetML: <graph><polyline name="c" vertices="A"/></graph><p>$c.numVertices</p>
expect:
    shows: "[graph: polyline] 1"
expectedFailures:
    cells:
        ref: "#4070"
        reason: "the symbol is read as a vertex that isn't a point, with a warning at the whole tag"
        fails:
            - 'after the load: unexpected warning cells-point-not-numerical at "<polyline name=\"c\"'
```

```yaml case
principle: [VALUES-1.2, REFERENCES-1.4]
name: a vertex with a coordinate from an empty input is blank there, and takes the number typed, in the polyline's extends too
doenetML: |
    <mathInput name="mi"/>
    <graph name="g1"><polyline name="pg" vertices="(1,2) (-1,5) ($mi,7) (3,-5) (-4,-3)"/></graph>
    <graph name="g2"><polyline name="pg" extend="$g1.pg"/></graph>
    <graph name="g3" extend="$g2"/>
    <p name="p1">$g1.pg.vertices[3]</p>
    <p name="p2">$g2.pg.vertices[3]</p>
    <p name="p3">$g3.pg.vertices[3]</p>
expect:
    showsOf:
        - { name: p1, shows: "(＿,7)" }
        - { name: p2, shows: "(＿,7)" }
        - { name: p3, shows: "(＿,7)" }
    references:
        - { ref: $g3.pg.numVertices, value: 5 }
    renders:
        g1.pg: { vertices: [[1, 2], [-1, 5], [null, 7], [3, -5], [-4, -3]] }
steps:
    - do: typeMath
      name: mi
      value: "-2"
      expect:
          showsOf:
              - { name: p1, shows: "(-2,7)" }
              - { name: p2, shows: "(-2,7)" }
              - { name: p3, shows: "(-2,7)" }
          renders:
              g1.pg: { vertices: [[1, 2], [-1, 5], [-2, 7], [3, -5], [-4, -3]] }
              g2.pg: { vertices: [[1, 2], [-1, 5], [-2, 7], [3, -5], [-4, -3]] }
              g3.pg: { vertices: [[1, 2], [-1, 5], [-2, 7], [3, -5], [-4, -3]] }
expectedFailures:
    cells:
        ref: "#3447"
        reason: "vertices gives one coordinate, not points"
        fails:
            - "after the load: p1 shows"
            - "after the load: p2 shows"
            - "after the load: p3 shows"
            - "after step 1 (typeMath): p1 shows"
            - "after step 1 (typeMath): p2 shows"
            - "after step 1 (typeMath): p3 shows"
    js:
        ref: "#4408"
        reason: "a vertex with a blank coordinate is sent with both coordinates null"
        fails:
            - "after the load: renders"
```

## Properties

### polyline.properties: its vertices, their number, its length and its center

**Statement.** A polyline's properties (PROPERTIES-1.1) are `vertices`, an index reaching one vertex
(PROPERTIES-1.5); `numVertices`, how many vertices it has; `length`, the sum of the lengths of its
sides; and `center`, the mean of its vertices (whether a center worked out from numbers is
written exactly or as a decimal is open, #4066). A polyline with no vertices has `length` 0, a sum
over no sides; one with a vertex written but blank has a blank `length` (VALUES-2.3). It has no
`area`, `perimeter`, `text` or `latex`.

```yaml case
name: the vertices, their number and the length
doenetML: |
    <graph><polyline name="c" vertices="(0,0) (4,0) (4,3)"/></graph>
    <p name="p">$c.vertices</p>
expect:
    showsOf:
        - { name: p, shows: "(0,0), (4,0), (4,3)" }
    references:
        - { ref: $c.numVertices, value: 3 }
        - { ref: $c.length, value: 7 }
        - { ref: "$c.vertices[2]", value: "(4,0)" }
        - { ref: "$c.vertices[3][2]", value: 3 }
steps:
    - do: drag
      name: c
      part: 3
      to: [7, 4]
      expect:
          references:
              - { ref: $c.length, value: 9 }
    - do: drag
      name: c
      part: 2
      to: [0, 4]
      expect:
          references:
              - { ref: $c.length, value: 11 }
expectedFailures:
    cells:
        ref: "#3447"
        reason: "vertices gives one coordinate, not points"
        fails:
            - "after the load: p shows"
            - "after the load: $c.vertices[2] is"
```

```yaml case
name: with no vertices the length is 0
doenetML: <graph><polyline name="c"/></graph><p>$c.numVertices $c.length</p>
expect:
    shows: "[graph] 0 0"
    references:
        - { ref: $c.length, value: 0 }
expectedFailures:
    cells:
        ref: "#4140"
        reason: "the length is NaN"
        fails:
            - "after the load: shows"
            - "after the load: $c.length is"
```

```yaml case
# Pinning: what an empty list makes is decided on #3250 (a list of no points, with no diagnostic,
# what it lacks coming from the defaults). Both cores agree, but for the cells core's length.
name: an empty vertices is no vertices, with no diagnostic
doenetML: <graph><polyline name="c" vertices=""/></graph><p>$c.numVertices $c.length</p>
expect:
    shows: "[graph] 0 0"
    references:
        - { ref: $c.length, value: 0 }
expectedFailures:
    cells:
        ref: "#4140"
        reason: "the length is NaN"
        fails:
            - "after the load: shows"
            - "after the load: $c.length is"
```

```yaml case
name: with a vertex written but blank the length is blank
doenetML: <graph><polyline name="c" vertices="(0,0) ( , ) (4,3)"/></graph><p>$c.numVertices $c.length</p>
expect:
    shows: "[graph] 3 ＿"
expectedFailures:
    js:
        ref: "#3210"
        reason: "the length is NaN"
        fails:
            - "after the load: shows"
    cells:
        ref: "#4140"
        reason: "the length is NaN"
        fails:
            - "after the load: shows"
```

```yaml case
name: the center is the mean of the vertices
doenetML: <graph><polyline name="c" vertices="(0,0) (6,0) (3,3) (-1,1)"/></graph>
expect:
    references:
        - { ref: $c.center, value: "(2,1)" }
```

```yaml case
name: a polyline has no area, perimeter, text or latex
doenetML: <graph><polyline name="c" vertices="(0,0) (4,0) (4,3)"/></graph><p>$c.area</p><p>$c.perimeter</p><p>$c.text</p><p>$c.latex</p>
expect:
    shows: "[graph] ⟦⟧ ⟦⟧ ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: $c.area }
        - { level: error, marks: $c.perimeter }
        - { level: error, marks: $c.text }
        - { level: error, marks: $c.latex }
```

### polyline.attribute-properties: `draggable`, `verticesDraggable` and `rigid` are properties

**Statement.** A polyline's `draggable`, `verticesDraggable` and `rigid` are properties too,
booleans, each the attribute's value (PROPERTIES-2.1).

```yaml case
name: attributes read as properties
doenetML: <graph><polyline name="c" rigid draggable="false" vertices="(0,0) (4,0) (4,3)"/></graph>
expect:
    references:
        - { ref: $c.draggable, value: false }
        - { ref: $c.verticesDraggable, value: false }
        - { ref: $c.rigid, value: true }
expectedFailures:
    cells:
        ref: "#3320, #4059"
        reason: "draggable and verticesDraggable read as a number, 1 or 0, and rigid is an unknown property"
        fails:
            - "after the load: $c.draggable is"
            - "after the load: $c.verticesDraggable is"
            - "after the load: $c.rigid is"
```

### polyline.style-description: its style in words

**Statement.** `styleDescription` describes a polyline's style in words, its line's width and color
(`thick blue` for style 1), and `styleDescriptionWithNoun` adds the noun (`thick blue polyline`). A
polyline has no `borderStyleDescription` or `fillStyleDescription`.

```yaml case
name: a polyline in style 1 and one in style 2
doenetML: |
    <graph>
      <polyline name="a" vertices="(0,0) (4,0) (4,3)"/>
      <polyline name="b" styleNumber="2" vertices="(0,0) (4,0) (4,3)"/>
    </graph>
    <p name="pa">$a.styleDescription | $a.styleDescriptionWithNoun</p>
    <p name="pb">$b.styleDescriptionWithNoun</p>
expect:
    showsOf:
        - { name: pa, shows: "thick blue | thick blue polyline" }
        - { name: pb, shows: "red polyline" }
expectedFailures:
    cells:
        ref: "#2983"
        reason: "the style descriptions are unknown properties: an error box for each"
        fails:
            - "after the load: pa shows"
            - "after the load: pb shows"
            - 'after the load: unexpected error cells-unknown-prop at "$a.styleDescription"'
            - 'after the load: unexpected error cells-unknown-prop at "$a.styleDescriptionWithNoun"'
            - 'after the load: unexpected error cells-unknown-prop at "$b.styleDescriptionWithNoun"'
```

## Drawing

### polyline.not-filled: a polyline isn't filled

**Statement.** A polyline is drawn as its sides alone, in its style's line (INHERITANCE-1.11). It
has no `filled` and no `fillOpacity`: written, each is an attribute the tag doesn't have
(DIAGNOSTICS-2.8).

```yaml case
name: filled isn't an attribute of a polyline
doenetML: <graph><polyline name="c" filled vertices="(0,0) (1,0) (0,1)"/></graph>
expect:
    shows: "[graph: polyline] ⟦⟧"
    renders:
        c: { vertices: [[0, 0], [1, 0], [0, 1]] }
    diagnostics:
        - { level: error, marks: filled }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
    cells:
        ref: "#3075"
        reason: "filled is an unsupported attribute: an error at the whole tag, not at the attribute"
        fails:
            - 'after the load: no error at "filled"'
            - 'after the load: unexpected error cells-unsupported-attribute at "<polyline name=\"c\" filled'
```

### polyline.label: a polyline's label, and no `label` attribute

**Statement.** A polyline is labeled as every object is (INHERITANCE-1.9), as a polygon is
(polygon.label). It has no `label` attribute: written, it is an attribute the tag doesn't have
(DIAGNOSTICS-2.8). Where a polyline's `labelPosition` places its label is open (#4155): no spec
states it yet.

```yaml case
name: label isn't an attribute of a polyline
doenetML: <graph><polyline name="c" label="zig" vertices="(0,0) (1,0) (0,1)"/></graph>
expect:
    shows: "[graph: polyline] ⟦⟧"
    renders:
        c: { label: "" }
    diagnostics:
        - { level: error, marks: label="zig" }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
    cells:
        ref: "#4060"
        reason: "label is accepted silently, and draws its text"
        fails:
            - "after the load: shows"
            - "after the load: renders c: label"
            - 'after the load: no error at "label=\"zig\""'
```

## Dragging

### polyline.drag: a reader drags the whole polyline, or one vertex alone

**Statement.** A polyline is dragged as a polygon is (polygon.drag): by a side, the whole polyline
moves (by where its constrained vertices land, as a polygon's); by one vertex, that vertex moves
and the others stay. Which parts a reader may drag, and
where a drag lands, are the principles' (INHERITANCE-1.3, INHERITANCE-1.1, INHERITANCE-1.2,
INTERACTION-1.2, INTERACTION-1.4), as is a reload (SAVING-2.1).

```yaml case
name: whole, then by one vertex
doenetML: <graph><polyline name="c" vertices="(1,2) (3,4) (-5,6)"/></graph>
expect:
    renders:
        c: { vertices: [[1, 2], [3, 4], [-5, 6]] }
steps:
    - do: drag
      name: c
      to: [[2, 2], [4, 4], [-4, 6]]
      expect:
          renders:
              c: { vertices: [[2, 2], [4, 4], [-4, 6]] }
    - do: drag
      name: c
      part: 3
      to: [7, 8]
      expect:
          renders:
              c: { vertices: [[2, 2], [4, 4], [7, 8]] }
```

```yaml case
name: a whole polyline with vertices from points constrained to a grid moves by where they land
doenetML: |
    <graph>
      <point name="A">(3,5)<constrainToGrid dx="3" dy="4"/></point>
      <point name="B">(5,2)<constrainToGrid dx="3" dy="4"/></point>
      <polyline name="c" vertices="$A $B (-3,4)"/>
    </graph>
expect:
    renders:
        c: { vertices: [[3, 4], [6, 4], [-3, 4]] }
steps:
    - do: drag
      name: c
      to: [[7, 7], [10, 7], [1, 7]]
      expect:
          renders:
              A: { coords: [6, 8] }
              B: { coords: [9, 8] }
              c: { vertices: [[6, 8], [9, 8], [0, 8]] }
    - do: drag
      name: c
      part: 1
      to: [4, 1]
      expect:
          renders:
              A: { coords: [3, 0] }
              c: { vertices: [[3, 0], [9, 8], [0, 8]] }
```

```yaml case
principle: [INTERACTION-1.2, REFERENCES-1.4]
name: a polyline through points, its extend in another graph and the extend in an extend of that graph, each dragged
doenetML: |
    <graph name="g1">
      <point name="A">(3,5)</point>
      <point name="B">(-4,-1)</point>
      <point name="C">(5,2)</point>
      <point name="D">(-3,4)</point>
      <polyline name="pg" vertices="$A $B $C $D"/>
    </graph>
    <graph name="g2"><polyline name="pg" extend="$g1.pg"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        g1.pg: { vertices: [[3, 5], [-4, -1], [5, 2], [-3, 4]] }
        g2.pg: { vertices: [[3, 5], [-4, -1], [5, 2], [-3, 4]] }
        g3.pg: { vertices: [[3, 5], [-4, -1], [5, 2], [-3, 4]] }
    references:
        - { ref: $g3.pg.numVertices, value: 4 }
steps:
    - do: drag
      name: g1.pg
      part: 2
      to: [4, 7]
      expect:
          renders:
              g1.pg: { vertices: [[3, 5], [4, 7], [5, 2], [-3, 4]] }
              g2.pg: { vertices: [[3, 5], [4, 7], [5, 2], [-3, 4]] }
              g3.pg: { vertices: [[3, 5], [4, 7], [5, 2], [-3, 4]] }
    - do: drag
      name: g2.pg
      to: [[6, 7], [7, 9], [8, 4], [0, 6]]
      expect:
          renders:
              g1.pg: { vertices: [[6, 7], [7, 9], [8, 4], [0, 6]] }
              g2.pg: { vertices: [[6, 7], [7, 9], [8, 4], [0, 6]] }
              g3.pg: { vertices: [[6, 7], [7, 9], [8, 4], [0, 6]] }
    - do: drag
      name: g3.pg
      part: 3
      to: [-9, -8]
      expect:
          renders:
              g1.pg: { vertices: [[6, 7], [7, 9], [-9, -8], [0, 6]] }
              g2.pg: { vertices: [[6, 7], [7, 9], [-9, -8], [0, 6]] }
              g3.pg: { vertices: [[6, 7], [7, 9], [-9, -8], [0, 6]] }
```

```yaml case
principle: [INTERACTION-1.3, REFERENCES-1.4]
name: a polyline with a vertex reading a math, its extend in another graph and the extend in an extend of that graph, each dragged
doenetML: |
    <math name="m">-1</math>
    <graph name="g1">
      <polyline name="pg" vertices="(3,5) (-4,$m) (5,2) (-3,4)"/>
    </graph>
    <graph name="g2"><polyline name="pg" extend="$g1.pg"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        g1.pg: { vertices: [[3, 5], [-4, -1], [5, 2], [-3, 4]] }
        g2.pg: { vertices: [[3, 5], [-4, -1], [5, 2], [-3, 4]] }
        g3.pg: { vertices: [[3, 5], [-4, -1], [5, 2], [-3, 4]] }
    references:
        - { ref: $g3.pg.numVertices, value: 4 }
steps:
    - do: drag
      name: g1.pg
      part: 2
      to: [4, 7]
      expect:
          renders:
              g1.pg: { vertices: [[3, 5], [4, 7], [5, 2], [-3, 4]] }
              g2.pg: { vertices: [[3, 5], [4, 7], [5, 2], [-3, 4]] }
              g3.pg: { vertices: [[3, 5], [4, 7], [5, 2], [-3, 4]] }
    - do: drag
      name: g2.pg
      to: [[6, 7], [7, 9], [8, 4], [0, 6]]
      expect:
          renders:
              g1.pg: { vertices: [[6, 7], [7, 9], [8, 4], [0, 6]] }
              g2.pg: { vertices: [[6, 7], [7, 9], [8, 4], [0, 6]] }
              g3.pg: { vertices: [[6, 7], [7, 9], [8, 4], [0, 6]] }
    - do: drag
      name: g3.pg
      part: 3
      to: [-9, -8]
      expect:
          renders:
              g1.pg: { vertices: [[6, 7], [7, 9], [-9, -8], [0, 6]] }
              g2.pg: { vertices: [[6, 7], [7, 9], [-9, -8], [0, 6]] }
              g3.pg: { vertices: [[6, 7], [7, 9], [-9, -8], [0, 6]] }
```

```yaml case
principle: [INTERACTION-1.2, INTERACTION-1.4, REFERENCES-1.4]
name: one vertex from a point constrained to a grid, dragged through the polyline's extend in another graph and in an extend of that graph
doenetML: |
    <graph name="g1">
      <point name="A">(3,5)</point>
      <point name="B">(-4,-1)</point>
      <point name="C">(5,2)<constrainToGrid dx="3" dy="4"/></point>
      <point name="D">(-3,4)</point>
      <polyline name="pg" vertices="$A $B $C $D"/>
    </graph>
    <graph name="g2"><polyline name="pg" extend="$g1.pg"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        g1.pg: { vertices: [[3, 5], [-4, -1], [6, 4], [-3, 4]] }
        g2.pg: { vertices: [[3, 5], [-4, -1], [6, 4], [-3, 4]] }
        g3.pg: { vertices: [[3, 5], [-4, -1], [6, 4], [-3, 4]] }
    references:
        - { ref: $g3.pg.numVertices, value: 4 }
steps:
    - do: drag
      name: g1.pg
      part: 2
      to: [4, 7]
      expect:
          renders:
              g1.pg: { vertices: [[3, 5], [4, 7], [6, 4], [-3, 4]] }
              g2.pg: { vertices: [[3, 5], [4, 7], [6, 4], [-3, 4]] }
              g3.pg: { vertices: [[3, 5], [4, 7], [6, 4], [-3, 4]] }
    - do: drag
      name: g2.pg
      to: [[7, 8], [8, 10], [10, 7], [1, 7]]
      expect:
          renders:
              g1.pg: { vertices: [[6, 9], [7, 11], [9, 8], [0, 8]] }
              g2.pg: { vertices: [[6, 9], [7, 11], [9, 8], [0, 8]] }
              g3.pg: { vertices: [[6, 9], [7, 11], [9, 8], [0, 8]] }
    - do: drag
      name: g3.pg
      to: [[7, 2], [8, 4], [10, 1], [1, 1]]
      expect:
          renders:
              g1.pg: { vertices: [[6, 1], [7, 3], [9, 0], [0, 0]] }
              g2.pg: { vertices: [[6, 1], [7, 3], [9, 0], [0, 0]] }
              g3.pg: { vertices: [[6, 1], [7, 3], [9, 0], [0, 0]] }
```

```yaml case
principle: [INTERACTION-1.2, INTERACTION-1.4, REFERENCES-1.4]
name: two vertices from points constrained to a grid, dragged through the polyline's extend in another graph and in an extend of that graph
doenetML: |
    <graph name="g1">
      <point name="A">(3,5)<constrainToGrid dx="3" dy="4"/></point>
      <point name="B">(-4,-1)</point>
      <point name="C">(5,2)<constrainToGrid dx="3" dy="4"/></point>
      <point name="D">(-3,4)</point>
      <polyline name="pg" vertices="$A $B $C $D"/>
    </graph>
    <graph name="g2"><polyline name="pg" extend="$g1.pg"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        g1.pg: { vertices: [[3, 4], [-4, -1], [6, 4], [-3, 4]] }
        g2.pg: { vertices: [[3, 4], [-4, -1], [6, 4], [-3, 4]] }
        g3.pg: { vertices: [[3, 4], [-4, -1], [6, 4], [-3, 4]] }
    references:
        - { ref: $g3.pg.numVertices, value: 4 }
steps:
    - do: drag
      name: g1.pg
      part: 2
      to: [4, 7]
      expect:
          renders:
              g1.pg: { vertices: [[3, 4], [4, 7], [6, 4], [-3, 4]] }
              g2.pg: { vertices: [[3, 4], [4, 7], [6, 4], [-3, 4]] }
              g3.pg: { vertices: [[3, 4], [4, 7], [6, 4], [-3, 4]] }
    - do: drag
      name: g2.pg
      to: [[7, 7], [8, 10], [10, 7], [1, 7]]
      expect:
          renders:
              g1.pg: { vertices: [[6, 8], [7, 11], [9, 8], [0, 8]] }
              g2.pg: { vertices: [[6, 8], [7, 11], [9, 8], [0, 8]] }
              g3.pg: { vertices: [[6, 8], [7, 11], [9, 8], [0, 8]] }
    - do: drag
      name: g3.pg
      to: [[7, 1], [8, 4], [10, 1], [1, 1]]
      expect:
          renders:
              g1.pg: { vertices: [[6, 0], [7, 3], [9, 0], [0, 0]] }
              g2.pg: { vertices: [[6, 0], [7, 3], [9, 0], [0, 0]] }
              g3.pg: { vertices: [[6, 0], [7, 3], [9, 0], [0, 0]] }
```

```yaml case
principle: [INTERACTION-1.2, INTERACTION-1.4, REFERENCES-1.4]
name: three vertices from points constrained to a grid, dragged through the polyline's extend in another graph and in an extend of that graph
doenetML: |
    <graph name="g1">
      <point name="A">(3,5)<constrainToGrid dx="3" dy="4"/></point>
      <point name="B">(-4,-1)<constrainToGrid dx="3" dy="4"/></point>
      <point name="C">(5,2)<constrainToGrid dx="3" dy="4"/></point>
      <point name="D">(-3,4)</point>
      <polyline name="pg" vertices="$A $B $C $D"/>
    </graph>
    <graph name="g2"><polyline name="pg" extend="$g1.pg"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        g1.pg: { vertices: [[3, 4], [-3, 0], [6, 4], [-3, 4]] }
        g2.pg: { vertices: [[3, 4], [-3, 0], [6, 4], [-3, 4]] }
        g3.pg: { vertices: [[3, 4], [-3, 0], [6, 4], [-3, 4]] }
    references:
        - { ref: $g3.pg.numVertices, value: 4 }
steps:
    - do: drag
      name: g1.pg
      part: 2
      to: [4, 7]
      expect:
          renders:
              g1.pg: { vertices: [[3, 4], [3, 8], [6, 4], [-3, 4]] }
              g2.pg: { vertices: [[3, 4], [3, 8], [6, 4], [-3, 4]] }
              g3.pg: { vertices: [[3, 4], [3, 8], [6, 4], [-3, 4]] }
    - do: drag
      name: g2.pg
      to: [[7, 7], [7, 11], [10, 7], [1, 7]]
      expect:
          renders:
              g1.pg: { vertices: [[6, 8], [6, 12], [9, 8], [0, 8]] }
              g2.pg: { vertices: [[6, 8], [6, 12], [9, 8], [0, 8]] }
              g3.pg: { vertices: [[6, 8], [6, 12], [9, 8], [0, 8]] }
    - do: drag
      name: g3.pg
      to: [[7, 1], [7, 5], [10, 1], [1, 1]]
      expect:
          renders:
              g1.pg: { vertices: [[6, 0], [6, 4], [9, 0], [0, 0]] }
              g2.pg: { vertices: [[6, 0], [6, 4], [9, 0], [0, 0]] }
              g3.pg: { vertices: [[6, 0], [6, 4], [9, 0], [0, 0]] }
```


```yaml case
principle: [LISTS-2.2, REFERENCES-1.4]
name: a polyline whose vertices are the points of a repeat that starts empty, with its extend in another graph and in an extend of that graph
doenetML: |
    <mathInput name="n" prefill="0"/>
    <graph name="g1">
      <setup><sequence name="s" from="0" length="$n"/></setup>
      <repeat name="rp" for="$s" valueName="x"><point>($x, 2$x)</point></repeat>
      <polyline name="pg" vertices="$rp"/>
    </graph>
    <graph name="g2"><polyline name="pg" extend="$g1.pg"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        g1.pg: { vertices: [] }
        g2.pg: { vertices: [] }
        g3.pg: { vertices: [] }
    references:
        - { ref: $g3.pg.numVertices, value: 0 }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect:
          renders:
              g1.pg: { vertices: [[0, 0]] }
              g2.pg: { vertices: [[0, 0]] }
              g3.pg: { vertices: [[0, 0]] }
          references:
              - { ref: $g3.pg.numVertices, value: 1 }
    - do: typeMath
      name: n
      value: "2"
      expect:
          renders:
              g1.pg: { vertices: [[0, 0], [1, 2]] }
              g2.pg: { vertices: [[0, 0], [1, 2]] }
              g3.pg: { vertices: [[0, 0], [1, 2]] }
          references:
              - { ref: $g3.pg.numVertices, value: 2 }
    - do: typeMath
      name: n
      value: "3"
      expect:
          renders:
              g1.pg: { vertices: [[0, 0], [1, 2], [2, 4]] }
              g2.pg: { vertices: [[0, 0], [1, 2], [2, 4]] }
              g3.pg: { vertices: [[0, 0], [1, 2], [2, 4]] }
          references:
              - { ref: $g3.pg.numVertices, value: 3 }
    - do: typeMath
      name: n
      value: "2"
      expect:
          renders:
              g1.pg: { vertices: [[0, 0], [1, 2]] }
              g2.pg: { vertices: [[0, 0], [1, 2]] }
              g3.pg: { vertices: [[0, 0], [1, 2]] }
          references:
              - { ref: $g3.pg.numVertices, value: 2 }
    - do: typeMath
      name: n
      value: "0"
      expect:
          renders:
              g1.pg: { vertices: [] }
              g2.pg: { vertices: [] }
              g3.pg: { vertices: [] }
          references:
              - { ref: $g3.pg.numVertices, value: 0 }
    - do: typeMath
      name: n
      value: "5"
      expect:
          renders:
              g1.pg: { vertices: [[0, 0], [1, 2], [2, 4], [3, 6], [4, 8]] }
              g2.pg: { vertices: [[0, 0], [1, 2], [2, 4], [3, 6], [4, 8]] }
              g3.pg: { vertices: [[0, 0], [1, 2], [2, 4], [3, 6], [4, 8]] }
          references:
              - { ref: $g3.pg.numVertices, value: 5 }
    - do: load
      expect:
          renders:
              g1.pg: { vertices: [] }
              g2.pg: { vertices: [] }
              g3.pg: { vertices: [] }
          references:
              - { ref: $g3.pg.numVertices, value: 0 }
    - do: typeMath
      name: n
      value: "10"
      expect:
          renders:
              g1.pg: { vertices: [[0, 0], [1, 2], [2, 4], [3, 6], [4, 8], [5, 10], [6, 12], [7, 14], [8, 16], [9, 18]] }
              g2.pg: { vertices: [[0, 0], [1, 2], [2, 4], [3, 6], [4, 8], [5, 10], [6, 12], [7, 14], [8, 16], [9, 18]] }
              g3.pg: { vertices: [[0, 0], [1, 2], [2, 4], [3, 6], [4, 8], [5, 10], [6, 12], [7, 14], [8, 16], [9, 18]] }
          references:
              - { ref: $g3.pg.numVertices, value: 10 }
    - do: typeMath
      name: n
      value: "1"
      expect:
          renders:
              g1.pg: { vertices: [[0, 0]] }
              g2.pg: { vertices: [[0, 0]] }
              g3.pg: { vertices: [[0, 0]] }
          references:
              - { ref: $g3.pg.numVertices, value: 1 }
```

```yaml case
principle: INTERACTION-1.3
name: vertices written as vector operations, each dragged
doenetML: |
    <math name="m" fixed>(-3,2)</math>
    <graph>
      <point name="P">(2,1)</point>
      <polyline name="c" vertices="2(2,-3)+(3,4) 3$P $P+2$m"/>
    </graph>
expect:
    renders:
        c: { vertices: [[7, -2], [6, 3], [-4, 5]] }
steps:
    - do: drag
      name: c
      part: 1
      to: [3, 5]
      expect:
          renders:
              c: { vertices: [[3, 5], [6, 3], [-4, 5]] }
    - do: drag
      name: c
      part: 2
      to: [-9, -6]
      expect:
          renders:
              P: { coords: [-3, -2] }
              c: { vertices: [[3, 5], [-9, -6], [-9, 2]] }
    - do: drag
      name: c
      part: 3
      to: [-3, 1]
      expect:
          renders:
              P: { coords: [3, -3] }
              c: { vertices: [[3, 5], [9, -9], [-3, 1]] }
```

### polyline.rigid: `rigid` and `preserveSimilarity` keep its shape, as a polygon's

**Statement.** `rigid`, `preserveSimilarity`, `allowTranslation`, `allowRotation`, `allowDilation`,
`rotateAround` and `rotationVertex` do for a polyline what they do for a polygon (polygon.rigid),
about its center, the mean of its vertices.

```yaml case
name: a rigid polyline turns about its center; one with preserveSimilarity turns and scales
doenetML: |
    <graph>
      <polyline name="r" rigid vertices="(0,0) (2,0) (1,3)"/>
      <polyline name="s" preserveSimilarity vertices="(0,0) (2,0) (1,3)"/>
    </graph>
expect:
    references:
        - { ref: $r.center, value: "(1,1)" }
steps:
    - do: drag
      name: r
      part: 1
      to: [4, 4]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [1, -1]] }
    - do: drag
      name: s
      part: 1
      to: [3, 3]
      expect:
          renders:
              s: { vertices: [[3, 3], [-1, 3], [1, -3]] }
    - do: drag
      name: r
      to: [[3, 2], [1, 2], [2, -1]]
      expect:
          renders:
              r: { vertices: [[3, 2], [1, 2], [2, -1]] }
```

```yaml case
name: the center a rigid polyline turns about is the mean of its vertices
doenetML: <graph><polyline name="c" rigid vertices="(0,0) (6,0) (6,2) (0,6)"/></graph>
expect:
    references:
        - { ref: $c.center, value: "(3,2)" }
steps:
    - do: drag
      name: c
      part: 1
      to: [6, 4]
      expect:
          renders:
              c: { vertices: [[6, 4], [0, 4], [0, 2], [6, -2]] }
```

### polyline.reflect: the `reflectPolyline` action flips it across a vertical line through its center

**Statement.** The action `reflectPolyline` flips a polyline as `reflectPolygon` flips a polygon
(polygon.reflect), and `allowReflection` refuses it as it refuses that one: written `false`, a
`<callAction>` of `reflectPolyline` on the polyline is an error at load, with an error box in its
place (ACTIONS-1.5).

```yaml case
name: a polyline flipped, and one with allowReflection="false" that is an error at load
doenetML: |
    <graph>
      <polyline name="c" vertices="(0,0) (6,0) (6,2) (0,6)"/>
      <polyline name="d" allowReflection="false" vertices="(0,0) (6,0) (6,2) (0,6)"/>
    </graph>
    <callAction name="flipC" target="$c" actionName="reflectPolyline"><label>flip c</label></callAction>
    <callAction name="flipD" target="$d" actionName="reflectPolyline"><label>flip d</label></callAction>
expect:
    shows: "[graph: polyline, polyline] flip c ⟦⟧"
    diagnostics:
        - { level: error, marks: '<callAction name="flipD"' }
steps:
    - do: click
      name: flipC
      expect:
          renders:
              c: { vertices: [[6, 0], [0, 0], [0, 2], [6, 6]] }
              d: { vertices: [[0, 0], [6, 0], [6, 2], [0, 6]] }
expectedFailures:
    js:
        ref: "#4120"
        reason: "the callAction is a button whose click changes nothing, with no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<callAction name=\"flipD\""'
    cells:
        ref: "#4065, #4120"
        reason: "reflectPolyline isn't an action of a polyline: a warning at each callAction, no error, and nothing flips"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "<callAction name=\"flipD\""'
            - 'after the load: unexpected warning doenet-w0102 at "<callAction name=\"flipC\"'
            - 'after the load: unexpected warning doenet-w0102 at "<callAction name=\"flipD\"'
            - "after step 1 (click): renders c: vertices"
            - 'after step 1 (click): unexpected warning doenet-w0102 at "<callAction name=\"flipC\"'
            - 'after step 1 (click): unexpected warning doenet-w0102 at "<callAction name=\"flipD\"'
```
