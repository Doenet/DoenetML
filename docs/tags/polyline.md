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
reader can drag it whole and by each vertex. A polyline with no
`vertices`, none from what it extends either, can never draw anything, so it is an error at the tag, and one with an empty `vertices`
(`vertices=""`) an error at it (DIAGNOSTICS-2.1, DIAGNOSTICS-2.8); in a `<setup>`, where it may be there to be extended, there is no diagnostic.
Nor is there an error where `vertices` is a reference to a list that is empty for now: the polyline has no vertices while it is
(polyline.properties). Outside a graph it draws nothing (DIAGNOSTICS-2.1,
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
```

```yaml case
name: a polyline whose only vertex is a symbol is made, with one vertex
doenetML: <graph><polyline name="c" vertices="A"/></graph><p>$c.numVertices</p>
expect:
    shows: "[graph: polyline] 1"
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
    diagnostics:
        - { level: info, marks: 'vertices="(1,2) (-1,5) ($mi,7) (3,-5) (-4,-3)"' }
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
    js:
        ref: "#4408, #3949"
        reason: "a vertex with a blank coordinate is sent with both coordinates null; no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - "after the load: renders g1.pg: vertices"
            - 'no info at "vertices=\"(1,2) (-1,5) ($mi,7) (3,-5) (-4,-3)\""'
```

```yaml case
principle: [NAMES-1.7, INTERACTION-1.3]
name: a vertex may read a later vertex of its own polyline, and a drag of either, or of the whole, runs back through it
doenetML: <graph><polyline name="p" vertices="($p.vertices[3].x+1,$p.vertices[3].y+1) (1,2) ($p.vertices[5].x+1,$p.vertices[5].y+1) (5,7) (3,1)"/></graph>
expect:
    renders: { p: { vertices: [[5, 3], [1, 2], [4, 2], [5, 7], [3, 1]] } }
steps:
    - { do: drag, name: p, part: 1, to: [2, 2], expect: { renders: { p: { vertices: [[2, 2], [1, 2], [1, 1], [5, 7], [0, 0]] } } } }
    - { do: drag, name: p, part: 3, to: [6, 6], expect: { renders: { p: { vertices: [[7, 7], [1, 2], [6, 6], [5, 7], [5, 5]] } } } }
    - { do: drag, name: p, part: 5, to: [0, 0], expect: { renders: { p: { vertices: [[2, 2], [1, 2], [1, 1], [5, 7], [0, 0]] } } } }
    - { do: drag, name: p, to: [[3, 3], [2, 3], [2, 2], [6, 8], [1, 1]], expect: { renders: { p: { vertices: [[3, 3], [2, 3], [2, 2], [6, 8], [1, 1]] } } } }
```

```yaml case
principle: [NAMES-1.7, INTERACTION-1.2]
name: a vertex may be another vertex of its own polyline, before or after it, by a reference or a point extending it, and they move together
doenetML: |
    <setup><point name="v" extend="$p.vertices[1]"/><point name="w" extend="$q.vertices[4]"/></setup>
    <graph>
      <polyline name="p" vertices="(1,2) (3,4) (-5,6) $v"/>
      <polyline name="q" vertices="$w (3,4) (-5,6) (1,2) ($q.vertices[1].x+1,2)"/>
      <polyline name="r" vertices="$r.vertices[3] (3,4) (1,2)"/>
    </graph>
expect:
    renders:
        p: { vertices: [[1, 2], [3, 4], [-5, 6], [1, 2]] }
        q: { vertices: [[1, 2], [3, 4], [-5, 6], [1, 2], [2, 2]] }
        r: { vertices: [[1, 2], [3, 4], [1, 2]] }
steps:
    - { do: drag, name: p, part: 4, to: [0, 5], expect: { renders: { p: { vertices: [[0, 5], [3, 4], [-5, 6], [0, 5]] } } } }
    - { do: drag, name: p, to: [[1, 5], [4, 4], [-4, 6], [1, 5]], expect: { renders: { p: { vertices: [[1, 5], [4, 4], [-4, 6], [1, 5]] } } } }
    - { do: drag, name: q, part: 1, to: [2, 2], expect: { renders: { q: { vertices: [[2, 2], [3, 4], [-5, 6], [2, 2], [3, 2]] } } } }
    - { do: drag, name: q, part: 5, to: [6, 6], expect: { renders: { q: { vertices: [[5, 2], [3, 4], [-5, 6], [5, 2], [6, 6]] } } } }
    - { do: drag, name: r, part: 1, to: [0, 0], expect: { renders: { r: { vertices: [[0, 0], [3, 4], [0, 0]] } } } }
expectedFailures:
    js:
        ref: "#479"
        reason: "a cycle, so the vertex is left out, or the polyline is an error"
        fails:
            - "after the load: renders p: vertices"
            - "after the load: renders q: vertices"
            - "after the load: renders r: it is drawn"
            - 'after the load: unexpected error doenet-e0005 at "<point name=\"v\" extend=\"$p.vertices[1]\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "<point name=\"w\" extend=\"$q.vertices[4]\"/>"'
            - 'after the load: unexpected error doenet-e0005 at "$r.vertices[3]"'
            - "after step 1 (drag): renders p: vertices"
            - 'after step 1 (drag): unexpected error doenet-e0005 at "<point name=\"v\" extend=\"$p.vertices[1]\"/>"'
            - 'after step 1 (drag): unexpected error doenet-e0005 at "<point name=\"w\" extend=\"$q.vertices[4]\"/>"'
            - 'after step 1 (drag): unexpected error doenet-e0005 at "$r.vertices[3]"'
            - "after step 2 (drag): renders p: vertices"
            - 'after step 2 (drag): unexpected error doenet-e0005 at "<point name=\"v\" extend=\"$p.vertices[1]\"/>"'
            - 'after step 2 (drag): unexpected error doenet-e0005 at "<point name=\"w\" extend=\"$q.vertices[4]\"/>"'
            - 'after step 2 (drag): unexpected error doenet-e0005 at "$r.vertices[3]"'
            - "after step 3 (drag): renders q: vertices"
            - 'after step 3 (drag): unexpected error doenet-e0005 at "<point name=\"v\" extend=\"$p.vertices[1]\"/>"'
            - 'after step 3 (drag): unexpected error doenet-e0005 at "<point name=\"w\" extend=\"$q.vertices[4]\"/>"'
            - 'after step 3 (drag): unexpected error doenet-e0005 at "$r.vertices[3]"'
            - "after step 4 (drag): renders q: vertices"
            - 'after step 4 (drag): unexpected error doenet-e0005 at "<point name=\"v\" extend=\"$p.vertices[1]\"/>"'
            - 'after step 4 (drag): unexpected error doenet-e0005 at "<point name=\"w\" extend=\"$q.vertices[4]\"/>"'
            - 'after step 4 (drag): unexpected error doenet-e0005 at "$r.vertices[3]"'
            - "after step 5 (drag): Error: a <_error> has no part 1 to drag"
```

```yaml case
principle: [LISTS-2.10, INTERACTION-1.3]
name: a vertex may be a vector, its displacement, and a drag of it moves what the vector is written from
doenetML: |
    <math name="m" fixed>(-3,2)</math>
    <graph>
      <point name="P">(2,1)</point><polyline name="c" vertices="$u $v $w"/>
      <vector name="u">2(2,-3)+(3,4)</vector><vector name="v">3$P</vector><vector name="w">$P+2$m</vector>
    </graph>
expect:
    renders: { c: { vertices: [[7, -2], [6, 3], [-4, 5]] } }
steps:
    - { do: drag, name: c, part: 1, to: [3, 5], expect: { renders: { c: { vertices: [[3, 5], [6, 3], [-4, 5]] }, u: { head: [3, 5] } } } }
    - { do: drag, name: c, part: 2, to: [-9, -6], expect: { renders: { P: { coords: [-3, -2] }, c: { vertices: [[3, 5], [-9, -6], [-9, 2]] } } } }
    - { do: drag, name: c, part: 3, to: [-3, 1], expect: { renders: { P: { coords: [3, -3] }, c: { vertices: [[3, 5], [9, -9], [-3, 1]] } } } }
```

```yaml case
principle: [LISTS-2.2, INTERACTION-1.2]
name: vertices from a list of tuples are its entries, and a drag moves them
doenetML: |
    <setup><list name="l">(0,0) (2,2) (-1,5)</list></setup><graph><polyline name="p" vertices="$l"/></graph>
expect:
    renders: { p: { vertices: [[0, 0], [2, 2], [-1, 5]] } }
steps:
    - { do: drag, name: p, part: 1, to: [7, -1], expect: { renders: { p: { vertices: [[7, -1], [2, 2], [-1, 5]] } }, references: [{ ref: "$l[1]", value: "(7,-1)" }] } }
```

```yaml case
principle: [LISTS-2.2, INTERACTION-1.2, DIAGNOSTICS-2.9]
name: vertices from a math input that holds a list of tuples are its entries, through a list too, with an info at load, and a drag, through an extend too, or what is typed moves them
doenetML: |
    <mathInput name="i" list prefill="(0,0),(2,2),(-1,5)"/><setup><list name="k" type="math">$i</list></setup>
    <graph><polyline name="q" vertices="$i"/><polyline name="t" vertices="$k"/></graph><graph><polyline name="r" extend="$q"/></graph>
expect:
    renders: { q: { vertices: [[0, 0], [2, 2], [-1, 5]] }, t: { vertices: [[0, 0], [2, 2], [-1, 5]] } }
    diagnostics: [{ level: info, marks: 'vertices="$i"' }, { level: info, marks: 'vertices="$k"' }]
steps:
    - { do: drag, name: q, part: 1, to: [7, -1], expect: { renders: { q: { vertices: [[7, -1], [2, 2], [-1, 5]] }, t: { vertices: [[7, -1], [2, 2], [-1, 5]] } } } }
    - { do: drag, name: r, to: [[8, -1], [3, 2], [0, 5]], expect: { renders: { q: { vertices: [[8, -1], [3, 2], [0, 5]] } } } }
    - { do: typeMath, name: i, value: "(1,2),(3,4)", expect: { renders: { q: { vertices: [[1, 2], [3, 4]] }, r: { vertices: [[1, 2], [3, 4]] } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "vertices=\"$i\""'
            - 'no info at "vertices=\"$k\""'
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
```

```yaml case
name: with no vertices, in a setup, the length is 0, and an extend of it that has some is drawn
doenetML: |
    <setup><polyline name="c"/><polyline name="e" vertices=""/></setup><graph><polyline name="x" extend="$c" vertices="(1,2) (3,4)"/></graph>
    <p name="p">$c.numVertices $c.length|$e.numVertices $e.length|$x.numVertices</p>
expect: { showsOf: [{ name: p, shows: "0 0|0 0|2" }] }
```

```yaml case
name: a polyline that can never have a vertex is an error, and one whose list is empty for now is not
principle: [DIAGNOSTICS-2.1, DIAGNOSTICS-2.8]
doenetML: |
    <setup><repeatForSequence name="r" from="1" to="0" valueName="i"><point>($i,$i)</point></repeatForSequence></setup>
    <graph><polyline name="a"/></graph><graph><polyline name="b" vertices=""/></graph><graph><polyline name="c" vertices="$r"/></graph>
    <p name="p">$a.numVertices $b.numVertices $c.numVertices</p>
expect:
    showsOf: [{ name: p, shows: "0 0 0" }]
    diagnostics:
        - { level: error, marks: '<polyline name="a"/>' }
        - { level: error, marks: 'vertices=""' }
expectedFailures:
    cells:
        ref: "#6018"
        reason: "no diagnostic"
        fails:
            - 'after the load: no error at "<polyline name=\"a\"/>"'
            - 'after the load: no error at "vertices=\"\""'
    js:
        ref: "#6018"
        reason: "no diagnostic"
        fails:
            - 'after the load: no error at "<polyline name=\"a\"/>"'
            - 'after the load: no error at "vertices=\"\""'
```

```yaml case
name: with a vertex written but blank the length is blank
doenetML: <graph><polyline name="c" vertices="(0,0) ( , ) (4,3)"/></graph><p>$c.numVertices $c.length</p>
expect:
    shows: "[graph] 3 ＿"
    diagnostics: [{ level: warning, marks: 'vertices="(0,0) ( , ) (4,3)"' }]
expectedFailures:
    js:
        ref: "#3210, #5482"
        reason: "the length is NaN, and no warning at a point written with a blank coordinate"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "vertices=\"(0,0) ( , ) (4,3)\""'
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
name: a point extending a vertex, in each graph the polyline is drawn in, moves that vertex alone
principle: [INTERACTION-1.2, REFERENCES-1.4]
doenetML: |
    <graph name="g"><point name="A">(0,0)</point><polyline name="pg" vertices="$A (2,0) (1,3)"/><point name="p1" extend="$pg.vertices[1]"/><point name="p2" extend="$pg.vertices[2]"/></graph>
    <graph><polyline name="q" extend="$g.pg"/><point name="q2" extend="$q.vertices[2]"/><point name="q3" extend="$q.vertices[3]"/></graph>
expect: { renders: { pg: { vertices: [[0, 0], [2, 0], [1, 3]] }, q2: { coords: [2, 0] } } }
steps:
    - { do: drag, name: p1, to: [-1, 1], expect: { renders: { pg: { vertices: [[-1, 1], [2, 0], [1, 3]] }, q: { vertices: [[-1, 1], [2, 0], [1, 3]] }, A: { coords: [-1, 1] } } } }
    - { do: drag, name: q2, to: [4, 0], expect: { renders: { pg: { vertices: [[-1, 1], [4, 0], [1, 3]] }, p2: { coords: [4, 0] } } } }
    - { do: drag, name: q3, to: [2, 5], expect: { renders: { pg: { vertices: [[-1, 1], [4, 0], [2, 5]] }, q: { vertices: [[-1, 1], [4, 0], [2, 5]] } } } }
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
    diagnostics:
        - { level: info, marks: 'length="$n"' }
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
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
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
        - { level: error, marks: '<callAction name="flipD" target="$d" actionName="reflectPolyline"><label>flip d</label></callAction>' }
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
            - 'after the load: shows'
            - 'no error at "<callAction name=\"flipD\" target=\"$d\" actionName=\"reflectPolyline\"><label>flip d</label></callAction>"'
```
