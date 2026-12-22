# `<triangle>`

What a `<triangle>` does: which three vertices it has when fewer are written, and what it ignores
when more are. A triangle is a polygon with three vertices, and what it shares with every polygon
is stated in [polygon.md](polygon.md): a vertex that isn't a point (polygon.vertex-not-a-point),
vertices of different dimensions (polygon.dimensions), its properties (polygon.properties,
polygon.attribute-properties), its style descriptions (polygon.style-description), how it is filled
(polygon.filled) and labeled (polygon.label), how a reader drags it, whole or by one vertex
(polygon.drag), `rigid` and `preserveSimilarity`, which keep its shape (polygon.rigid), and the
`reflectPolygon` action (polygon.reflect). This is a tag spec ([README](README.md)): each statement
has an id from what it says, `triangle.vertices`, and under it the cases that check it, run on the
JavaScript core and the cells core. What every graphical object shares (`fixed`, `fixLocation`,
`draggable`, a drag passing back through what a vertex is written from, a reference, a reload, a
click, being drawn in its style with its label) is stated by the principles, and checked there,
with polygons among their cases.

A result reads as the principle cases do: `shows` is what the document shows, a graph the kinds it
draws, `[graph: triangle]`; `renders` is what a triangle in a graph is drawn as (its vertices,
whether it is filled, its label, its style, and which of its parts a reader can drag); a reference
check is a reference's exact `value`, written at the end of the document without changing it.

## Vertices

### triangle.vertices: a triangle has three vertices; those not written come from its default

**Statement.** `vertices` lists a triangle's vertices as points, separated by spaces or by commas,
and it is drawn through them, closed, as a polygon is (polygon.vertices), as a `triangle`. With none
written, its vertices are `(0,1)`, `(1,0)` and `(0,0)`, in that order. With one or two written, the
rest are the last of those: one written is followed by `(1,0)` and `(0,0)`, two by `(0,0)`. An empty
`vertices` (`vertices=""`) is a list of no points, a value a triangle takes, with no diagnostic:
the vertices it lacks come from the default, as for one or two written, so it is the default
triangle.

```yaml case
# Pinning: no principle decides a triangle's default vertices, nor which of them fill in for those
# not written; both cores give these.
name: the default triangle, and one or two vertices written
doenetML: |
    <graph>
      <triangle name="d"/>
      <triangle name="a" vertices="(2,3)"/>
      <triangle name="b" vertices="(2,3) (4,5)"/>
      <triangle name="c" vertices="(0,0), (4,0), (4,3)"/>
    </graph>
expect:
    shows: "[graph: triangle, triangle, triangle, triangle]"
    renders:
        d:
            kind: triangle
            vertices: [[0, 1], [1, 0], [0, 0]]
            filled: false
            label: ""
            movable: true
            verticesMovable: [true, true, true]
        a: { vertices: [[2, 3], [1, 0], [0, 0]] }
        b: { vertices: [[2, 3], [4, 5], [0, 0]] }
        c: { vertices: [[0, 0], [4, 0], [4, 3]] }
    references:
        - { ref: $d.numVertices, value: 3 }
        - { ref: $a.numVertices, value: 3 }
```

```yaml case
# Pinning: what an empty list makes is decided on #3250 (a list of no points, with no diagnostic);
# the vertices it lacks are the default's, pinned above. Both cores agree.
name: an empty vertices is no points, with no diagnostic
doenetML: <graph><triangle name="t" vertices=""/></graph>
expect:
    renders:
        t: { vertices: [[0, 1], [1, 0], [0, 0]] }
```

```yaml case
name: vertices written from points
doenetML: |
    <graph>
      <point name="A">(1,2)</point>
      <point name="B">(3,4)</point>
      <triangle name="t" vertices="$A $B (5,0)"/>
    </graph>
expect:
    shows: "[graph: point, point, triangle]"
    renders:
        t: { vertices: [[1, 2], [3, 4], [5, 0]] }
```

```yaml case
name: a list of three points gives one vertex per entry
doenetML: |
    <list type="point" name="pts">(1,2) (3,4) (5,0)</list>
    <graph><triangle name="t" vertices="$pts"/></graph>
expect:
    renders:
        t: { vertices: [[1, 2], [3, 4], [5, 0]] }
expectedFailures:
    cells:
        ref: "#4058"
        reason: "a list of points as vertices gives only its first point; the rest are the defaults"
        fails:
            - "after the load: renders t: vertices"
```

### triangle.overspecified: vertices past the third are ignored, with a warning

**Statement.** A triangle uses the first three vertices written. Those past the third are ignored,
with a warning at `vertices` (DIAGNOSTICS-2.8).

```yaml case
name: a fourth vertex is ignored, with a warning at vertices
doenetML: <graph><triangle name="t" vertices="(0,0) (1,0) (0,1) (5,5)"/></graph>
expect:
    renders:
        t: { vertices: [[0, 0], [1, 0], [0, 1]] }
    references:
        - { ref: $t.numVertices, value: 3 }
    diagnostics:
        - { level: warning, marks: 'vertices="(0,0) (1,0) (0,1) (5,5)"' }
expectedFailures:
    js:
        ref: "#4071"
        reason: "ignored with no diagnostic"
        fails:
            - 'after the load: no warning at "vertices=\"(0,0) (1,0) (0,1) (5,5)\""'
    cells:
        ref: "#4071"
        reason: "ignored with no diagnostic"
        fails:
            - 'after the load: no warning at "vertices=\"(0,0) (1,0) (0,1) (5,5)\""'
```

## Properties

### triangle.properties: three vertices, three sides, its area and its perimeter

**Statement.** A triangle's properties are a polygon's (polygon.properties): `numVertices` and
`numSides` are 3, and `area` and `perimeter` are its own. Three vertices in a line make a triangle
with area 0, drawn as a polygon is.

```yaml case
name: the number of vertices and sides, the area and the perimeter
doenetML: |
    <graph><triangle name="t" vertices="(0,0) (4,0) (4,3)"/></graph>
    <p name="p">$t.vertices</p>
expect:
    showsOf:
        - { name: p, shows: "(0,0), (4,0), (4,3)" }
    references:
        - { ref: $t.numVertices, value: 3 }
        - { ref: $t.numSides, value: 3 }
        - { ref: $t.area, value: 6 }
        - { ref: $t.perimeter, value: 12 }
        - { ref: "$t.vertices[2]", value: "(4,0)" }
steps:
    - do: drag
      name: t
      part: 2
      to: [8, 0]
      expect:
          references:
              - { ref: $t.area, value: 12 }
              - { ref: $t.perimeter, value: 18 }
expectedFailures:
    cells:
        ref: "#3447, #4059"
        reason: "vertices gives one coordinate, not points, and numSides is unknown"
        fails:
            - "after the load: p shows"
            - "after the load: $t.numSides is"
            - "after the load: $t.vertices[2] is"
```

```yaml case
# Pinning: no principle decides whether three vertices in a line make a triangle or none; both
# cores draw it, with area 0.
name: three vertices in a line make a triangle with area 0
doenetML: <graph><triangle name="t" vertices="(0,0) (1,1) (2,2)"/></graph>
expect:
    renders:
        t: { vertices: [[0, 0], [1, 1], [2, 2]] }
    references:
        - { ref: $t.area, value: 0 }
        - { ref: $t.perimeter, value: 5.656854249492381 }
```

## Dragging

### triangle.drag: dragged as a polygon is

**Statement.** A reader drags a triangle whole or by one vertex, as a polygon (polygon.drag), and a
reload restores it where the drag left it (SAVING-2.1). A point extending a vertex
(`$t.vertices[1]`) is drawn there, moves with the triangle, and dragged, moves that vertex
(REFERENCES-1.4).

```yaml case
name: dragged whole, then by its second vertex, and restored after a reload
doenetML: <graph><triangle name="t" vertices="(0,0) (4,0) (4,3)"/></graph>
expect:
    renders:
        t: { vertices: [[0, 0], [4, 0], [4, 3]] }
steps:
    - do: drag
      name: t
      to: [[1, 1], [5, 1], [5, 4]]
      expect:
          renders:
              t: { vertices: [[1, 1], [5, 1], [5, 4]] }
    - do: drag
      name: t
      part: 2
      to: [6, 0]
      expect:
          renders:
              t: { vertices: [[1, 1], [6, 0], [5, 4]] }
    - do: reload
      expect:
          renders:
              t: { vertices: [[1, 1], [6, 0], [5, 4]] }
```

```yaml case
name: points extending its vertices drag them, and move with it
doenetML: |
    <graph>
      <triangle name="t" vertices="(-8,5) (6,2)"/>
      <point name="A" extend="$t.vertices[1]"/>
      <point name="B" extend="$t.vertices[2]"/>
      <point name="C" extend="$t.vertices[3]"/>
    </graph>
expect:
    renders:
        t: { vertices: [[-8, 5], [6, 2], [0, 0]] }
        A: { coords: [-8, 5] }
        B: { coords: [6, 2] }
        C: { coords: [0, 0] }
steps:
    - do: drag
      name: t
      to: [[-5, 7], [9, 4], [3, 2]]
      expect:
          renders:
              A: { coords: [-5, 7] }
              B: { coords: [9, 4] }
              C: { coords: [3, 2] }
    - do: drag
      name: A
      to: [7, -4]
      expect:
          renders:
              t: { vertices: [[7, -4], [9, 4], [3, 2]] }
    - do: drag
      name: B
      to: [-5, -9]
      expect:
          renders:
              t: { vertices: [[7, -4], [-5, -9], [3, 2]] }
    - do: drag
      name: C
      to: [-1, 8]
      expect:
          renders:
              t: { vertices: [[7, -4], [-5, -9], [-1, 8]] }
```

```yaml case
name: a rigid triangle dragged whole, then by a point extending its first vertex, turns about its center
doenetML: |
    <graph>
      <triangle name="t" rigid vertices="(0,6) (3,0)"/>
      <point name="A" extend="$t.vertices[1]"/>
      <point name="B" extend="$t.vertices[2]"/>
      <point name="C" extend="$t.vertices[3]"/>
    </graph>
expect:
    renders:
        t: { vertices: [[0, 6], [3, 0], [0, 0]] }
        A: { coords: [0, 6] }
        B: { coords: [3, 0] }
        C: { coords: [0, 0] }
steps:
    - do: drag
      name: t
      to: [[3, 8], [6, 2], [3, 2]]
      expect:
          renders:
              t: { vertices: [[3, 8], [6, 2], [3, 2]] }
              A: { coords: [3, 8] }
              B: { coords: [6, 2] }
              C: { coords: [3, 2] }
    - do: drag
      name: A
      to: [-12, 0]
      expect:
          renders:
              t: { vertices: [[0, 3], [6, 6], [6, 3]] }
              A: { coords: [0, 3] }
              B: { coords: [6, 6] }
              C: { coords: [6, 3] }
```

## Drawing

### triangle.drawn: filled and labeled as a polygon is

**Statement.** A triangle is filled as a polygon is (polygon.filled), and labeled as a polygon is
(polygon.label): by a `<label>` child or by its name, with no `label` attribute. Where its
`labelPosition` places its label is open (#4155).

```yaml case
name: a filled triangle, and a labeled one
doenetML: |
    <graph>
      <triangle name="a" filled/>
      <triangle name="b"><label>C</label></triangle>
    </graph>
expect:
    shows: "[graph: triangle, triangle]"
    renders:
        a:
            filled: true
            style: { fillColor: "#1f5dff", fillColorDarkMode: "#648FFF", fillOpacity: 0.3 }
        b: { label: C }
expectedFailures:
    cells:
        ref: "#3616"
        reason: "filled is an unsupported attribute on a triangle: an error at the whole tag, though the triangle is drawn filled"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported-attribute at "<triangle name=\"a\" filled/>"'
```

```yaml case
name: label isn't an attribute of a triangle
doenetML: <graph><triangle name="c" label="att"/></graph>
expect:
    shows: "[graph: triangle] ⟦⟧"
    renders:
        c: { label: "" }
    diagnostics:
        - { level: error, marks: label="att" }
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
            - 'after the load: no error at "label=\"att\""'
```
