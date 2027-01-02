# `<polygon>`

What a `<polygon>` does: how its vertices are written, what it gives as properties, how a reader
drags it, whole or by one vertex, what `rigid` and `preserveSimilarity` keep, and how it is drawn.
This is a tag spec ([README](README.md)): each statement has an id from what it says,
`polygon.vertices`, and under it the cases that check it, run on the JavaScript core and the cells
core. The statements are grouped under headings that carry no id. What every graphical object
shares (`fixed`, `fixLocation`, `draggable`, a drag passing back through what a vertex is written
from, a reference, a reload, being drawn in its style with its label) is stated by the principles,
and checked there, with polygons among their cases; a statement here names the principle, and its
cases check only what is particular to a polygon.

A result reads as the principle cases do: `shows` is what the document shows, a graph the kinds it
draws, `[graph: polygon]`; `renders` is what a polygon in a graph is drawn as (its vertices,
whether it is filled, its label, its style, and which of its parts a reader can drag); a reference
check is a reference's exact `value`, written at the end of the document without changing it.

## Vertices

### polygon.vertices: a polygon is drawn through its `vertices`, in the order written, and closed

**Statement.** `vertices` lists a polygon's vertices as points, separated by spaces or by commas. In
a graph the polygon is drawn through them in the order written, with a side from the last back to
the first, and a handle at each vertex. A vertex may be a reference to a point, which it then is
(ATTRIBUTES-1.2: a drag of the vertex moves the point, INTERACTION-1.2), or a vertex of another
polygon; a list of points written as `vertices` gives one vertex per entry (LISTS-2.2). One read
from what a reader enters has an info at `vertices`, at load (DIAGNOSTICS-2.9). With nothing else
written, a polygon isn't filled, has no label, and a reader can drag it whole and by each vertex. A polygon with no
`vertices`, none from what it extends either, can never draw anything, so it is an error at the tag, and one with an empty `vertices`
(`vertices=""`) an error at it (DIAGNOSTICS-2.1, DIAGNOSTICS-2.8); in a `<setup>`, where it may be there to be extended, there is no diagnostic.
Nor is there an error where `vertices` is a reference to a list that is empty for now: the polygon has no vertices while it is
(polygon.properties). Outside a graph
a polygon draws nothing, and its properties can still be read: at the document's top level with no
diagnostic, and in a paragraph with a warning that it does nothing there (DIAGNOSTICS-2.1, whose
cases have shapes among them).

```yaml case
name: a polygon through three vertices
doenetML: <graph><polygon name="pg" vertices="(1,2) (3,4) (-5,6)"/></graph>
expect:
    shows: "[graph: polygon]"
    renders:
        pg:
            kind: polygon
            vertices: [[1, 2], [3, 4], [-5, 6]]
            filled: false
            label: ""
            labelHasLatex: false
            movable: true
            verticesMovable: [true, true, true]
```

```yaml case
name: vertices separated by commas
doenetML: <graph><polygon name="pg" vertices="(1,2),(3,4),(5,-6),(0,0)"/></graph>
expect:
    renders:
        pg: { vertices: [[1, 2], [3, 4], [5, -6], [0, 0]] }
    references:
        - { ref: $pg.numVertices, value: 4 }
```

```yaml case
name: vertices written from points, and from another polygon's vertices
doenetML: |
    <graph>
      <point name="A">(1,2)</point>
      <point name="B">(3,4)</point>
      <polygon name="pg" vertices="$A $B (5,0)"/>
      <polygon name="q" vertices="$pg.vertices"/>
    </graph>
expect:
    shows: "[graph: point, point, polygon, polygon]"
    renders:
        pg: { vertices: [[1, 2], [3, 4], [5, 0]] }
        q: { vertices: [[1, 2], [3, 4], [5, 0]] }
```

```yaml case
principle: [INTERACTION-1.2, REFERENCES-1.4]
name: a polygon written from another's vertices, and its copy in an extend of its graph, drag the other whole
doenetML: |
    <graph name="g1"><polygon name="pg" vertices="(-9,6) (-3,7) (4,0) (8,5)"/></graph>
    <graph name="g2"><polygon name="pg" vertices="$g1.pg.vertices"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        g2.pg: { vertices: [[-9, 6], [-3, 7], [4, 0], [8, 5]] }
        g3.pg: { vertices: [[-9, 6], [-3, 7], [4, 0], [8, 5]] }
steps:
    - do: drag
      name: g1.pg
      to: [[-5, 8], [1, 9], [8, 2], [12, 7]]
      expect:
          renders:
              g2.pg: { vertices: [[-5, 8], [1, 9], [8, 2], [12, 7]] }
              g3.pg: { vertices: [[-5, 8], [1, 9], [8, 2], [12, 7]] }
    - do: drag
      name: g2.pg
      to: [[-12, 11], [-6, 12], [1, 5], [5, 10]]
      expect:
          renders:
              g1.pg: { vertices: [[-12, 11], [-6, 12], [1, 5], [5, 10]] }
              g3.pg: { vertices: [[-12, 11], [-6, 12], [1, 5], [5, 10]] }
    - do: drag
      name: g3.pg
      to: [[-13, 7], [-7, 8], [0, 1], [4, 6]]
      expect:
          renders:
              g1.pg: { vertices: [[-13, 7], [-7, 8], [0, 1], [4, 6]] }
              g2.pg: { vertices: [[-13, 7], [-7, 8], [0, 1], [4, 6]] }
```

```yaml case
principle: [LISTS-2.2, REFERENCES-1.4]
name: vertices from the points of a repeat that starts with none follow it, in an extend in another graph and in an extend of that graph
doenetML: |
    <mathInput name="n" prefill="0"/>
    <graph name="g1">
      <repeatForSequence name="r" from="0" length="$n" valueName="x"><point>($x, 2$x)</point></repeatForSequence>
      <polygon name="pg" vertices="$r"/>
    </graph>
    <graph name="g2"><polygon name="pg" extend="$g1.pg"/></graph>
    <graph name="g3" extend="$g2"/>
    <p>$g1.pg.numVertices $g2.pg.numVertices $g3.pg.numVertices</p>
expect:
    shows: "[0] [graph: polygon] [graph: polygon] [graph: polygon] 0 0 0"
    diagnostics:
        - { level: info, marks: 'length="$n"' }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect:
          shows: "[1] [graph: point, polygon] [graph: polygon] [graph: polygon] 1 1 1"
          renders:
              g3.pg: { vertices: [[0, 0]] }
    - do: typeMath
      name: n
      value: "3"
      expect:
          shows: "[3] [graph: point, point, point, polygon] [graph: polygon] [graph: polygon] 3 3 3"
          renders:
              g2.pg: { vertices: [[0, 0], [1, 2], [2, 4]] }
              g3.pg: { vertices: [[0, 0], [1, 2], [2, 4]] }
    - do: typeMath
      name: n
      value: "2"
      expect:
          shows: "[2] [graph: point, point, polygon] [graph: polygon] [graph: polygon] 2 2 2"
          renders:
              g3.pg: { vertices: [[0, 0], [1, 2]] }
    - do: typeMath
      name: n
      value: "0"
      expect:
          shows: "[0] [graph: polygon] [graph: polygon] [graph: polygon] 0 0 0"
    - do: typeMath
      name: n
      value: "4"
      expect:
          shows: "[4] [graph: point, point, point, point, polygon] [graph: polygon] [graph: polygon] 4 4 4"
          renders:
              g2.pg: { vertices: [[0, 0], [1, 2], [2, 4], [3, 6]] }
              g3.pg: { vertices: [[0, 0], [1, 2], [2, 4], [3, 6]] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
```

```yaml case
name: a polygon with a label whose vertices are two points from each iteration of a repeat
doenetML: |
    <setup><number name="n">2</number></setup>
    <graph><repeatForSequence name="r" from="1" to="$n" valueName="v"><point>($v,0)</point><point>($v,1)</point></repeatForSequence><polygon name="g" vertices="$r"><label>a</label></polygon></graph>
    <p name="p">$g.vertices</p>
expect: { showsOf: [{ name: p, shows: "(1,0), (1,1), (2,0), (2,1)" }] }
expectedFailures:
    cells:
        ref: "#5987"
        reason: "the core stops at load"
        fails:
            - 'does not load: RuntimeError'
```

```yaml case
name: a blank vertex keeps its place, with a warning at vertices
principle: DIAGNOSTICS-2.1
doenetML: <graph><polygon name="pg" vertices="(1,2) (3,4) ( , ) (5,0)"/></graph>
expect:
    renders:
        pg: { vertices: [[1, 2], [3, 4], [null, null], [5, 0]] }
    references:
        - { ref: $pg.numVertices, value: 4 }
    diagnostics: [{ level: warning, marks: 'vertices="(1,2) (3,4) ( , ) (5,0)"' }]
expectedFailures:
    js:
        ref: "#5482"
        reason: "no warning at a point written with a blank coordinate"
        fails:
            - 'after the load: no warning at "vertices=\"(1,2) (3,4) ( , ) (5,0)\""'
```

```yaml case
name: a triangle, a rectangle and a regular polygon with a blank coordinate in a vertex aren't drawn, with a warning at vertices
principle: DIAGNOSTICS-2.1
doenetML: |
    <graph><triangle name="t" vertices="(,1)"/><rectangle name="r" vertices="(,1) (2,3)"/><regularPolygon name="g" vertices="(,1)"/></graph>
expect:
    shows: "[graph: triangle, rectangle, regularPolygon]"
    renders:
        t: { vertices: [[null, 1], [1, 0], [0, 0]] }
        r: { vertices: [[null, 1], [2, 1], [2, 3], [null, 3]] }
        g: { vertices: [[null, null], [null, null], [null, null]] }
    diagnostics:
        - { level: warning, marks: 'vertices="(,1)"' }
        - { level: warning, marks: 'vertices="(,1) (2,3)"' }
        - { level: warning, marks: 'vertices="(,1)"' }
expectedFailures:
    js:
        ref: "#5482, #4408"
        reason: "no warning at a point written with a blank coordinate, and a vertex with one is sent with both coordinates null"
        fails:
            - "after the load: renders t: vertices"
            - "after the load: renders r: vertices"
            - 'after the load: no warning at "vertices=\"(,1)\""'
            - 'after the load: no warning at "vertices=\"(,1) (2,3)\""'
```

```yaml case
name: outside a graph a polygon draws nothing, and its properties are read
doenetML: <polygon name="pg" vertices="(0,0) (4,0) (4,3)"/><p>$pg.numVertices $pg.area</p>
expect:
    shows: "3 6"
```

```yaml case
name: a polygon with more than a hundred vertices written
doenetML: |
    <graph><polygon name="pg" vertices="(0,0) (1,1) (2,4) (3,9) (4,16) (5,25) (6,36) (7,49) (8,64) (9,81) (10,100) (11,121) (12,144) (13,169) (14,196) (15,225) (16,256) (17,289) (18,324) (19,361) (20,400) (21,441) (22,484) (23,529) (24,576) (25,625) (26,676) (27,729) (28,784) (29,841) (30,900) (31,961) (32,1024) (33,1089) (34,1156) (35,1225) (36,1296) (37,1369) (38,1444) (39,1521) (40,1600) (41,1681) (42,1764) (43,1849) (44,1936) (45,2025) (46,2116) (47,2209) (48,2304) (49,2401) (50,2500) (51,2601) (52,2704) (53,2809) (54,2916) (55,3025) (56,3136) (57,3249) (58,3364) (59,3481) (60,3600) (61,3721) (62,3844) (63,3969) (64,4096) (65,4225) (66,4356) (67,4489) (68,4624) (69,4761) (70,4900) (71,5041) (72,5184) (73,5329) (74,5476) (75,5625) (76,5776) (77,5929) (78,6084) (79,6241) (80,6400) (81,6561) (82,6724) (83,6889) (84,7056) (85,7225) (86,7396) (87,7569) (88,7744) (89,7921) (90,8100) (91,8281) (92,8464) (93,8649) (94,8836) (95,9025) (96,9216) (97,9409) (98,9604) (99,9801) (100,10000)"/></graph>
    <p name="p">$pg.numVertices</p>
expect:
    showsOf: [{ name: p, shows: "101" }]
```

### polygon.vertex-not-a-point: a vertex written as a number is an error; one written as a symbol keeps its math

**Statement.** A vertex is a point. One written as a number (`vertices="(1,2) 3 (5,6)"`) is an error
at `vertices`; the polygon is still made, with that vertex blank: counted in `numVertices` and in
its place, and not drawn (DIAGNOSTICS-2.8, DIAGNOSTICS-2.5). One read from what a reader enters, who
types a number, is blank in the same way until they enter a point; there the diagnostic is the info
at load. One written as a symbol or another
math that isn't a point (`vertices="(1,2) A (5,6)"`) keeps its math as the vertex, isn't drawn,
and has no diagnostic, as a vector's part that isn't numbers (vector.not-numbers). A vertex with a
coordinate that is blank or isn't a number (`(a,4)`) isn't drawn, and is given to the renderer with
`null` for that coordinate and the other kept (`[null, 4]`); its value is checked with a reference. One
written with a blank coordinate (`( , )`, `(,4)`) keeps its place too, with a warning at `vertices`
(DIAGNOSTICS-2.1), also in a `<triangle>`, a `<rectangle>`, a `<regularPolygon>` and a `<polyline>`.

```yaml case
name: a vertex from an input is blank while a reader's number is there, not a point with a 0
doenetML: <mathInput name="i" prefill="(0,1)"/><graph><polygon name="pg" vertices="$i (1,2) (3,4)"/></graph><p name="p">$pg.numVertices</p>
expect:
    showsOf: [{ name: p, shows: "3" }]
    renders: { pg: { vertices: [[0, 1], [1, 2], [3, 4]] } }
    diagnostics: [{ level: info, marks: 'vertices="$i (1,2) (3,4)"' }]
steps:
    - { do: typeMath, name: i, value: "5", expect: { showsOf: [{ name: p, shows: "3" }], renders: { pg: { vertices: [[null, null], [1, 2], [3, 4]] } } } }
    - { do: typeMath, name: i, value: "(5,1)", expect: { renders: { pg: { vertices: [[5, 1], [1, 2], [3, 4]] } } } }
expectedFailures:
    js:
        ref: "#5965, #3949"
        reason: "the number is read as the vertex (5, 0), and no info says at load that a reader could do this"
        fails:
            - 'no info at "vertices='
            - "after step 1 (typeMath): renders pg: vertices"
    cells:
        ref: "#5965"
        reason: "the number is the vertex's first coordinate"
        fails:
            - "after step 1 (typeMath): renders pg: vertices"
```

```yaml case
name: a vertex written as a number is an error at vertices, and the vertex is blank
doenetML: <graph><polygon name="pg" vertices="(1,2) 3 (5,6)"/></graph>
expect:
    shows: "[graph: polygon] ⟦⟧"
    renders:
        pg: { vertices: [[1, 2], [null, null], [5, 6]] }
    references:
        - { ref: $pg.numVertices, value: 3 }
    diagnostics:
        - { level: error, marks: 'vertices="(1,2) 3 (5,6)"' }
expectedFailures:
    js:
        ref: "#4070"
        reason: "the number is read as the vertex (3, 0), with no diagnostic"
        fails:
            - "after the load: shows"
            - "after the load: renders pg: vertices"
            - 'after the load: no error at "vertices='
```

```yaml case
name: a vertex written as a symbol keeps its math, with no diagnostic
doenetML: <graph><polygon name="pg" vertices="(1,2) A (5,6)"/><polygon name="q" vertices="A"/></graph>
expect:
    shows: "[graph: polygon, polygon]"
    references:
        - { ref: $pg.numVertices, value: 3 }
        - { ref: $q.numVertices, value: 1 }
        - { ref: "$pg.vertices[2]", value: A }
        - { ref: "$pg.vertices[3][1]", value: 5 }
expectedFailures:
    js:
        ref: "#4070"
        reason: "the symbol is padded to the point (A, 0)"
        fails:
            - "after the load: $pg.vertices[2] is"
```

```yaml case
principle: VALUES-1.2
name: a vertex with a coordinate from an empty input has a blank there, and takes the number once one is typed
doenetML: |
    <mathInput name="mi"/>
    <graph name="g1"><polygon name="pg" vertices="(1,2) ($mi,7) (3,-5)"/></graph>
    <graph name="g2"><polygon name="pg" extend="$g1.pg"/></graph>
    <graph name="g3" extend="$g2"/>
    <p name="p1">$g1.pg.vertices[2][1] $g1.pg.vertices[2][2]</p>
    <p name="p2">$g2.pg.vertices[2][1] $g2.pg.vertices[2][2]</p>
    <p name="p3">$g3.pg.vertices[2][1] $g3.pg.vertices[2][2]</p>
expect:
    showsOf:
        - { name: p1, shows: "＿ 7" }
        - { name: p2, shows: "＿ 7" }
        - { name: p3, shows: "＿ 7" }
    renders:
        g1.pg: { vertices: [[1, 2], [null, 7], [3, -5]] }
        g2.pg: { vertices: [[1, 2], [null, 7], [3, -5]] }
        g3.pg: { vertices: [[1, 2], [null, 7], [3, -5]] }
    references:
        - { ref: $g1.pg.numVertices, value: 3 }
        - { ref: $g2.pg.numVertices, value: 3 }
        - { ref: $g3.pg.numVertices, value: 3 }
    diagnostics:
        - { level: info, marks: 'vertices="(1,2) ($mi,7) (3,-5)"' }
steps:
    - do: typeMath
      name: mi
      value: "-2"
      expect:
          showsOf:
              - { name: p1, shows: "-2 7" }
              - { name: p2, shows: "-2 7" }
              - { name: p3, shows: "-2 7" }
          renders:
              g1.pg: { vertices: [[1, 2], [-2, 7], [3, -5]] }
              g2.pg: { vertices: [[1, 2], [-2, 7], [3, -5]] }
              g3.pg: { vertices: [[1, 2], [-2, 7], [3, -5]] }
expectedFailures:
    js:
        ref: "#4408, #3949"
        reason: "the vertex with a blank coordinate is given with both coordinates null; no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - "after the load: renders g1.pg: vertices"
            - "after the load: renders g2.pg: vertices"
            - "after the load: renders g3.pg: vertices"
            - 'no info at "vertices=\"(1,2) ($mi,7) (3,-5)\""'
```

```yaml case
name: a vertex with a coordinate that isn't a number keeps its math, and is drawn with that coordinate null
doenetML: <graph><polygon name="pg" vertices="(1,2) (a,4) (5,6)"/></graph>
expect:
    renders:
        pg: { vertices: [[1, 2], [null, 4], [5, 6]] }
    references:
        - { ref: $pg.numVertices, value: 3 }
        - { ref: "$pg.vertices[2]", value: "(a,4)" }
expectedFailures:
    js:
        ref: "#4408"
        reason: "the vertex with a coordinate that isn't a number is given with both coordinates null"
        fails:
            - "after the load: renders pg: vertices"
```

### polygon.dimensions: vertices of different dimensions are padded with 0, with a warning

**Statement.** A polygon's vertices all have its dimension, that of its vertex with the most
coordinates: a vertex with fewer is padded with 0 (`(1,2)` beside `(4,5,6)` is `(1,2,0)`), and the
author is warned at `vertices` (DIAGNOSTICS-2.1). A polygon all of whose vertices have three
coordinates is three-dimensional, with no diagnostic. Its `center`, the mean of its vertices, then
has three coordinates, as a polyline's does, and its `area` is a blank: the area of its first two
coordinates isn't its area.

```yaml case
name: a vertex with two coordinates beside one with three is padded, with a warning
doenetML: <graph><polygon name="pg" vertices="(1,2) (4,5,6) (7,8)"/></graph>
expect:
    references:
        - { ref: $pg.numDimensions, value: 3 }
        - { ref: "$pg.vertices[1][3]", value: 0 }
        - { ref: "$pg.vertices[2][3]", value: 6 }
        - { ref: "$pg.vertices[3][1]", value: 7 }
    diagnostics:
        - { level: warning, marks: 'vertices="(1,2) (4,5,6) (7,8)"' }
expectedFailures:
    js:
        ref: "#4072"
        reason: "padded with no warning"
        fails:
            - 'after the load: no warning at "vertices='
```

```yaml case
name: a polygon in three dimensions
doenetML: <graph><polygon name="pg" vertices="(1,2,3) (4,5,6) (7,8,9)"/></graph>
expect:
    references:
        - { ref: $pg.numDimensions, value: 3 }
        - { ref: "$pg.vertices[2][3]", value: 6 }
```

```yaml case
name: in three dimensions a polygon, a triangle and a polyline have a center of three coordinates, and an area is a blank
principle: [polyline.properties, VALUES-2.3]
doenetML: |
    <graph><polygon name="pg" vertices="(1,2,3) (4,5,6) (7,2,0)"/><triangle name="t" vertices="(1,2,3) (4,5,6) (7,2,0)"/><polyline name="pl" vertices="(1,2,3) (4,5,6) (7,2,0)"/></graph>
    <p name="p">$pg.area|$t.area</p>
expect:
    showsOf: [{ name: p, shows: "＿|＿" }]
    references:
        - { ref: $pg.center, value: "(4,3,3)" }
        - { ref: $t.center, value: "(4,3,3)" }
        - { ref: $pl.center, value: "(4,3,3)" }
expectedFailures:
    js:
        ref: "#4803"
        reason: "the area is that of the first two coordinates"
        fails:
            - "after the load: p shows"
```

## Properties

### polygon.properties: its vertices, their number, its area, its perimeter and its center

**Statement.** A polygon's properties (PROPERTIES-1.1) are `vertices`, its vertices as points, an
index reaching one vertex and a second index one coordinate (`$pg.vertices[2]`,
`$pg.vertices[2][1]`, PROPERTIES-1.5); `numVertices` and `numSides`, how many vertices it has;
`perimeter`, the sum of the lengths of its sides; `area`, the area it encloses, positive whichever
way its vertices go around, for a polygon whose sides don't cross (no statement is made for one
whose sides cross); and `center`, the mean of its vertices. Whether a center worked out from
numbers is written exactly (`8/3`) or as a decimal is open (#4066), so the cases check only centers
that are the same either way. A polygon with no vertices has `area` and `perimeter` 0, a sum
over no sides; one with a vertex written but blank has a blank `area` and `perimeter` (VALUES-2.3).
A polygon has no `text`, `latex` or `value` of its own.

```yaml case
name: the vertices, their number, the area and the perimeter
doenetML: |
    <graph><polygon name="x" vertices="(0,0) (4,0) (4,3)"/></graph>
    <p name="p">$x.vertices</p>
expect:
    showsOf:
        - { name: p, shows: "(0,0), (4,0), (4,3)" }
    references:
        - { ref: $x.numVertices, value: 3 }
        - { ref: $x.numSides, value: 3 }
        - { ref: $x.area, value: 6 }
        - { ref: $x.perimeter, value: 12 }
        - { ref: "$x.vertices[2]", value: "(4,0)" }
        - { ref: "$x.vertices[3][2]", value: 3 }
        - { ref: "$x.vertices[2].x", value: 4 }
```

```yaml case
name: with no vertices, in a setup, the area and the perimeter are 0, and an extend of it that has some is drawn
doenetML: |
    <setup><polygon name="c"/><polygon name="e" vertices=""/></setup><graph><polygon name="x" extend="$c" vertices="(1,2) (3,4) (5,0)"/></graph>
    <p name="p">$c.numVertices $c.area $c.perimeter|$e.numVertices $e.area $e.perimeter|$x.numVertices</p>
expect: { showsOf: [{ name: p, shows: "0 0 0|0 0 0|3" }] }
```

```yaml case
name: a polygon that can never have a vertex is an error, and one whose list is empty for now is not
principle: [DIAGNOSTICS-2.1, DIAGNOSTICS-2.8]
doenetML: |
    <setup><repeatForSequence name="r" from="1" to="0" valueName="i"><point>($i,$i)</point></repeatForSequence></setup>
    <graph><polygon name="a"/></graph><graph><polygon name="b" vertices=""/></graph><graph><polygon name="c" vertices="$r"/></graph>
    <p name="p">$a.numVertices $b.numVertices $c.numVertices</p>
expect:
    showsOf: [{ name: p, shows: "0 0 0" }]
    diagnostics:
        - { level: error, marks: '<polygon name="a"/>' }
        - { level: error, marks: 'vertices=""' }
expectedFailures:
    cells:
        ref: "#6018"
        reason: "no diagnostic"
        fails:
            - 'after the load: no error at "<polygon name=\"a\"/>"'
            - 'after the load: no error at "vertices=\"\""'
    js:
        ref: "#6018"
        reason: "no diagnostic"
        fails:
            - 'after the load: no error at "<polygon name=\"a\"/>"'
            - 'after the load: no error at "vertices=\"\""'
```

```yaml case
name: with a vertex written but blank the area and the perimeter are blank
doenetML: <graph><polygon name="x" vertices="(0,0) ( , ) (4,3)"/></graph><p>$x.numVertices $x.area $x.perimeter</p>
expect:
    shows: "[graph] 3 ＿ ＿"
    diagnostics: [{ level: warning, marks: 'vertices="(0,0) ( , ) (4,3)"' }]
expectedFailures:
    js:
        ref: "#3210, #5482"
        reason: "the area and the perimeter are NaN, and no warning at a point written with a blank coordinate"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "vertices=\"(0,0) ( , ) (4,3)\""'
```

```yaml case
name: the area is positive with the vertices clockwise
doenetML: <graph><polygon name="x" vertices="(0,0) (0,3) (4,0)"/></graph>
expect:
    references:
        - { ref: $x.area, value: 6 }
```

```yaml case
name: the center is the mean of the vertices
doenetML: <graph><polygon name="x" vertices="(0,0) (6,0) (3,3) (-1,1)"/></graph>
expect:
    references:
        - { ref: $x.center, value: "(2,1)" }
```

```yaml case
name: the center keeps the symbols in the vertices
doenetML: <graph><polygon name="x" vertices="(0,0) (4,0) (a,3)"/><polygon name="y" vertices="(0,0) (b,0) (a,c)"/></graph>
expect: { references: [{ ref: $x.center, value: "((a+4)/3,1)" }, { ref: $y.center, value: "((a+b)/3,c/3)" }] }
```

```yaml case
name: a point extending a vertex is drawn there
doenetML: |
    <graph>
      <polygon name="x" vertices="(0,0) (4,0) (4,3)"/>
      <point name="P" extend="$x.vertices[2]"/>
    </graph>
expect:
    renders:
        P: { coords: [4, 0] }
```

```yaml case
name: an index from an input reaches a vertex, and a second one its coordinate
doenetML: |
    <graph><polygon name="pg" vertices="(2,-3) (3,4) (-3,4)"/></graph>
    <mathInput name="n"/>
    <p name="a">$pg.vertices[$n]</p>
    <p name="b">$pg.vertices[2][$n]</p>
expect: { shows: "[graph: polygon] [] ＿ ＿", diagnostics: [{ level: info, marks: '$pg.vertices[$n]' }, { level: info, marks: '$pg.vertices[2][$n]' }] }
steps:
    - { do: typeMath, name: n, value: "1", expect: { shows: "[graph: polygon] [1] (2,-3) 3" } }
    - { do: typeMath, name: n, value: "2", expect: { shows: "[graph: polygon] [2] (3,4) 4" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[graph: polygon] [3] (-3,4) ＿" } }
    - { do: typeMath, name: n, value: "4", expect: { shows: "[graph: polygon] [4] ＿ ＿" } }
```

```yaml case
name: a polygon has no text, latex or value
doenetML: <graph><polygon name="x" vertices="(0,0) (4,0) (4,3)"/></graph><p>$x.text</p><p>$x.latex</p><p>$x.value</p>
expect:
    shows: "[graph] ⟦⟧ ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: $x.text }
        - { level: error, marks: $x.latex }
        - { level: error, marks: $x.value }
```

```yaml case
name: a polygon of forty vertices has its area, its perimeter and its center
doenetML: |
    <setup>
      <repeatForSequence name="r" from="0" to="38" step="2" valueName="v"><point>($v, 0)</point></repeatForSequence>
      <repeatForSequence name="s" from="38" to="0" step="-2" valueName="v"><point>($v, 2)</point></repeatForSequence>
    </setup>
    <graph><polygon name="pg" vertices="$r $s"/></graph>
    <p name="p">$pg.numVertices|$pg.area|$pg.perimeter|$pg.center</p>
expect:
    showsOf: [{ name: p, shows: "40|76|80|(19, 1)" }]
```

### polygon.attribute-properties: `filled`, `rigid`, `preserveSimilarity`, `draggable` and `verticesDraggable` are properties

**Statement.** A polygon's `filled`, `rigid`, `preserveSimilarity`, `draggable` and
`verticesDraggable` are properties too, booleans, each the attribute's value (PROPERTIES-2.1).

```yaml case
name: attributes read as properties
doenetML: |
    <graph>
      <polygon name="a" vertices="(0,0) (4,0) (4,3)"/>
      <polygon name="b" filled rigid draggable="false" verticesDraggable vertices="(0,0) (4,0) (4,3)"/>
      <polygon name="c" preserveSimilarity vertices="(0,0) (4,0) (4,3)"/>
    </graph>
expect:
    references:
        - { ref: $a.filled, value: false }
        - { ref: $a.rigid, value: false }
        - { ref: $a.preserveSimilarity, value: false }
        - { ref: $a.draggable, value: true }
        - { ref: $a.verticesDraggable, value: true }
        - { ref: $b.filled, value: true }
        - { ref: $b.rigid, value: true }
        - { ref: $b.draggable, value: false }
        - { ref: $b.verticesDraggable, value: true }
        - { ref: $c.preserveSimilarity, value: true }
```

### polygon.style-description: its style in words

**Statement.** `styleDescription` describes a polygon's style in words, its line's width and color
(`thick blue` for style 1); `styleDescriptionWithNoun` adds the noun (`thick blue polygon`);
`borderStyleDescription` describes its line alone, and `fillStyleDescription` its fill, `unfilled`
when it isn't filled. A filled polygon is described by its fill and its border
(`filled blue with thick border`, `filled blue polygon with a thick border`): a fill's pattern is named
(`filled blue with dots`), and the border's color where it isn't the fill's (`filled green with horizontal
lines and red border`). A circle and a rectangle are described the same way.

```yaml case
name: an unfilled and a filled polygon in style 1, and one in style 2
doenetML: |
    <graph>
      <polygon name="a" vertices="(0,0) (4,0) (4,3)"/>
      <polygon name="b" filled vertices="(0,0) (4,0) (4,3)"/>
      <polygon name="c" styleNumber="2" vertices="(0,0) (4,0) (4,3)"/>
    </graph>
    <p name="pa">$a.styleDescription | $a.styleDescriptionWithNoun | $a.borderStyleDescription | $a.fillStyleDescription</p>
    <p name="pb">$b.styleDescription | $b.styleDescriptionWithNoun | $b.borderStyleDescription | $b.fillStyleDescription</p>
    <p name="pc">$c.styleDescription</p>
expect:
    showsOf:
        - { name: pa, shows: "thick blue | thick blue polygon | thick blue | unfilled" }
        - { name: pb, shows: "filled blue with thick border | filled blue polygon with a thick border | thick blue | blue" }
        - { name: pc, shows: "red" }
```

```yaml case
name: a fill's pattern and a color of its own are named, in a polygon, a circle and a rectangle
doenetML: |
    <setup>
        <styleDefinition styleNumber="1" lineColor="blue" fillColor="blue" lineWidth="2"/><styleDefinition styleNumber="2" lineColor="red" fillColor="green" lineWidth="2" fillStyle="horizontal"/>
        <styleDefinition styleNumber="4" lineColor="red" fillColor="green" lineWidth="1" lineStyle="dotted" fillStyle="backDiagonal"/>
    </setup>
    <graph><polygon vertices="(0,0) (2,0) (0,2)" name="a" filled fillStyle="dots"/><polygon vertices="(0,0) (2,0) (0,2)" name="b" styleNumber="2" filled/><polygon vertices="(0,0) (2,0) (0,2)" name="c" styleNumber="4" filled/><polygon vertices="(0,0) (2,0) (0,2)" name="d" styleNumber="2"/><circle name="e" styleNumber="2" filled/><rectangle name="f" styleNumber="4" filled/></graph>
    <p name="pa">$a.styleDescription | $a.styleDescriptionWithNoun | $a.borderStyleDescription | $a.fillStyleDescription</p>
    <p name="pb">$b.styleDescription | $b.styleDescriptionWithNoun | $b.borderStyleDescription | $b.fillStyleDescription</p>
    <p name="pc">$c.styleDescription | $c.styleDescriptionWithNoun | $c.borderStyleDescription | $c.fillStyleDescription</p>
    <p name="pd">$d.styleDescription | $d.fillStyleDescription</p><p name="pe">$e.styleDescriptionWithNoun | $f.styleDescriptionWithNoun</p>
expect:
    showsOf:
        - { name: pa, shows: "filled blue with dots | filled blue polygon with dots | blue | blue dots" }
        - { name: pb, shows: "filled green with horizontal lines and red border | filled green polygon with horizontal lines and a red border | red | green horizontal lines" }
        - { name: pc, shows: "filled green with reverse diagonal lines and thin dotted red border | filled green polygon with reverse diagonal lines and a thin dotted red border | thin dotted red | green reverse diagonal lines" }
        - { name: pd, shows: "red | unfilled" }
        - { name: pe, shows: "filled green circle with horizontal lines and a red border | filled green rectangle with reverse diagonal lines and a thin dotted red border" }
```

## Drawing

### polygon.filled: `filled` fills the polygon in its style's fill

**Statement.** A `filled` polygon is drawn with its inside filled, in its style's fill color and
opacity (INHERITANCE-1.11); `fillOpacity` written on it sets the opacity. An unfilled polygon is
drawn as its sides alone.

```yaml case
name: filled in style 1, and with fillOpacity written
doenetML: |
    <graph>
      <polygon name="a" vertices="(0,0) (4,0) (4,3)"/>
      <polygon name="b" filled vertices="(0,0) (4,0) (4,3)"/>
      <polygon name="c" filled fillOpacity="0.8" vertices="(0,0) (4,0) (4,3)"/>
    </graph>
expect:
    renders:
        a: { filled: false }
        b:
            filled: true
            style: { fillColor: "#1f5dff", fillColorDarkMode: "#648FFF", fillOpacity: 0.3 }
        c: { filled: true, style: { fillOpacity: 0.8 } }
```

### polygon.label: a polygon's label, and no `label` attribute

**Statement.** A polygon is labeled as every object is (INHERITANCE-1.9): by a `<label>` child or,
with `labelIsName`, by its name; its label is drawn beside it, with math typeset, in its style's
text color (INHERITANCE-1.11). The cases, on polygons, are under those principles. A polygon has
no `label` attribute: written, it is an attribute the tag doesn't have (DIAGNOSTICS-2.8). Where a
polygon's `labelPosition` places its label is open (#4155): no spec states it yet.

```yaml case
name: label isn't an attribute of a polygon
doenetML: |
    <graph>
      <polygon name="b" label="tri" vertices="(0,0) (4,0) (4,3)"/>
    </graph>
expect:
    shows: "[graph: polygon] ⟦⟧"
    renders:
        b: { label: "" }
    diagnostics:
        - { level: error, marks: label="tri" }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
```

## Dragging

### polygon.drag: a reader drags the whole polygon, or one vertex alone

**Statement.** A polygon in a graph can be dragged two ways. Dragged by a side (or by its inside,
when filled), the whole polygon moves: every vertex moves by the same amount. Dragged by one
vertex, that vertex moves where it is dropped and the others stay. Where the drag lands is what
every change does (INTERACTION-1.2): a vertex written from a point moves that point. A whole
polygon moves rigidly, or not at all (INTERACTION-1.4): when vertices written from points with
constraints land elsewhere than dropped, every vertex moves by where they land. Which parts a
reader may drag: `draggable` holds the whole polygon and `verticesDraggable` each vertex alone,
`verticesDraggable` being `draggable` unless written (INHERITANCE-1.3); `fixed` and `fixLocation` hold both
(INHERITANCE-1.1, INHERITANCE-1.2). A reload restores the polygon where the drag left it
(SAVING-2.1). A polygon that extends a `<rectangle>`, a `<triangle>` or a `<regularPolygon>` has its
source's state (REFERENCES-1.2), so a vertex dragged on it is that vertex dragged on the source, which
stays a rectangle or a regular polygon. The cases of those principles have polygons among them.

```yaml case
name: whole, then by one vertex
doenetML: <graph><polygon name="pg" vertices="(1,2) (3,4) (-5,6)"/></graph>
expect:
    renders:
        pg: { vertices: [[1, 2], [3, 4], [-5, 6]] }
steps:
    - do: drag
      name: pg
      to: [[2, 2], [4, 4], [-4, 6]]
      expect:
          renders:
              pg: { vertices: [[2, 2], [4, 4], [-4, 6]] }
    - do: drag
      name: pg
      part: 2
      to: [7, 8]
      expect:
          renders:
              pg: { vertices: [[2, 2], [7, 8], [-4, 6]] }
          references:
              - { ref: "$pg.vertices[2].x", value: 7 }
```

```yaml case
name: a point extending a vertex, in each graph the polygon is drawn in, moves that vertex alone
principle: [INTERACTION-1.2, REFERENCES-1.4]
doenetML: |
    <graph name="g"><point name="A">(0,0)</point><polygon name="pg" vertices="$A (2,0) (1,3)"/><point name="p1" extend="$pg.vertices[1]"/><point name="p2" extend="$pg.vertices[2]"/></graph>
    <graph><polygon name="q" extend="$g.pg"/><point name="q2" extend="$q.vertices[2]"/><point name="q3" extend="$q.vertices[3]"/></graph>
expect: { renders: { pg: { vertices: [[0, 0], [2, 0], [1, 3]] }, q2: { coords: [2, 0] } } }
steps:
    - { do: drag, name: p1, to: [-1, 1], expect: { renders: { pg: { vertices: [[-1, 1], [2, 0], [1, 3]] }, q: { vertices: [[-1, 1], [2, 0], [1, 3]] }, A: { coords: [-1, 1] } } } }
    - { do: drag, name: q2, to: [4, 0], expect: { renders: { pg: { vertices: [[-1, 1], [4, 0], [1, 3]] }, p2: { coords: [4, 0] } } } }
    - { do: drag, name: q3, to: [2, 5], expect: { renders: { pg: { vertices: [[-1, 1], [4, 0], [2, 5]] }, q: { vertices: [[-1, 1], [4, 0], [2, 5]] } } } }
```

```yaml case
name: a graph that reads a polygon's or a polyline's vertices draws them, and a drag of one is a drag of that vertex
principle: [INTERACTION-1.2, INTERACTION-1.4, PROPERTIES-1.1]
doenetML: |
    <graph><polygon name="a" vertices="(0,0) (2,0) (1,3)"/><polygon name="r" rigid vertices="(0,0) (2,0) (1,3)"/><polyline name="b" vertices="(0,0) (2,0) (1,3)"/></graph>
    <graph name="g">$a.vertices</graph><graph name="h">$r.vertices</graph><graph name="i">$b.vertices</graph>
expect: { renders: { "g/point[3]": { coords: [1, 3] }, "h/point[3]": { coords: [1, 3] }, "i/point[3]": { coords: [1, 3] } } }
steps:
    - { do: drag, name: "g/point[2]", to: [4, 0], expect: { renders: { a: { vertices: [[0, 0], [4, 0], [1, 3]] } } } }
    - { do: drag, name: "h/point[2]", to: [3, 3], expect: { renders: { r: { vertices: [[2, 0], [2, 2], [-1, 1]] }, "h/point[1]": { coords: [2, 0] } } } }
    - { do: drag, name: "i/point[3]", to: [5, 5], expect: { renders: { b: { vertices: [[0, 0], [2, 0], [5, 5]] } } } }
```

```yaml case
name: a whole polygon with vertices from points constrained to a grid moves by where they land
doenetML: |
    <graph>
      <point name="A">(3,5)<constrainToGrid dx="3" dy="4"/></point>
      <point name="B">(5,2)<constrainToGrid dx="3" dy="4"/></point>
      <polygon name="pg" vertices="$A $B (-3,4)"/>
    </graph>
expect:
    renders:
        pg: { vertices: [[3, 4], [6, 4], [-3, 4]] }
steps:
    - do: drag
      name: pg
      to: [[7, 7], [10, 7], [1, 7]]
      expect:
          renders:
              A: { coords: [6, 8] }
              B: { coords: [9, 8] }
              pg: { vertices: [[6, 8], [9, 8], [0, 8]] }
    - do: drag
      name: pg
      part: 3
      to: [1, 2]
      expect:
          renders:
              pg: { vertices: [[6, 8], [9, 8], [1, 2]] }
    - do: drag
      name: pg
      part: 1
      to: [4, 1]
      expect:
          renders:
              A: { coords: [3, 0] }
              pg: { vertices: [[3, 0], [9, 8], [1, 2]] }
```

```yaml case
principle: REFERENCES-1.4
name: a polygon from points, one on a grid, and a math, its extend in another graph and the extend in an extend of that graph drag together
doenetML: |
    <math name="m">-1</math>
    <graph name="g1">
      <point name="A">(3,5)</point>
      <point name="B">(5,2)<constrainToGrid dx="3" dy="4"/></point>
      <polygon name="pg" vertices="$A $B (-3,$m)"/>
    </graph>
    <graph name="g2"><polygon name="pg" extend="$g1.pg"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    shows: "-1 [graph: point, point, polygon] [graph: polygon] [graph: polygon]"
    renders:
        g1.pg: { vertices: [[3, 5], [6, 4], [-3, -1]] }
        g2.pg: { vertices: [[3, 5], [6, 4], [-3, -1]] }
        g3.pg: { vertices: [[3, 5], [6, 4], [-3, -1]] }
steps:
    - do: drag
      name: g1.pg
      part: 1
      to: [4, 7]
      expect:
          renders:
              g1.A: { coords: [4, 7] }
              g1.pg: { vertices: [[4, 7], [6, 4], [-3, -1]] }
              g2.pg: { vertices: [[4, 7], [6, 4], [-3, -1]] }
              g3.pg: { vertices: [[4, 7], [6, 4], [-3, -1]] }
    - do: drag
      name: g2.pg
      to: [[8, 10], [10, 7], [1, 2]]
      expect:
          shows: "3 [graph: point, point, polygon] [graph: polygon] [graph: polygon]"
          renders:
              g1.A: { coords: [7, 11] }
              g1.B: { coords: [9, 8] }
              g1.pg: { vertices: [[7, 11], [9, 8], [0, 3]] }
              g2.pg: { vertices: [[7, 11], [9, 8], [0, 3]] }
              g3.pg: { vertices: [[7, 11], [9, 8], [0, 3]] }
    - do: drag
      name: g3.pg
      part: 3
      to: [-2, -5]
      expect:
          shows: "-5 [graph: point, point, polygon] [graph: polygon] [graph: polygon]"
          renders:
              g1.pg: { vertices: [[7, 11], [9, 8], [-2, -5]] }
              g2.pg: { vertices: [[7, 11], [9, 8], [-2, -5]] }
              g3.pg: { vertices: [[7, 11], [9, 8], [-2, -5]] }
    - do: drag
      name: g3.pg
      part: 2
      to: [1, 1]
      expect:
          renders:
              g1.B: { coords: [0, 0] }
              g1.pg: { vertices: [[7, 11], [0, 0], [-2, -5]] }
              g2.pg: { vertices: [[7, 11], [0, 0], [-2, -5]] }
              g3.pg: { vertices: [[7, 11], [0, 0], [-2, -5]] }
    - do: drag
      name: g3.pg
      to: [[8, 4], [1, -7], [-1, -12]]
      expect:
          shows: "-13 [graph: point, point, polygon] [graph: polygon] [graph: polygon]"
          renders:
              g1.B: { coords: [0, -8] }
              g1.pg: { vertices: [[7, 3], [0, -8], [-2, -13]] }
              g2.pg: { vertices: [[7, 3], [0, -8], [-2, -13]] }
              g3.pg: { vertices: [[7, 3], [0, -8], [-2, -13]] }
```

```yaml case
name: a polygon whose vertices are a repeat's points written from its value isn't dragged, whole or through them, nor through its extends
doenetML: |
    <graph name="g1">
      <setup><sequence from="1" to="3" name="s"/></setup>
      <repeat hide for="$s" name="mps" valueName="x"><point name="P">($x, 2$x)</point></repeat>
      <polygon vertices="$mps" name="pg"/>
      <point name="free">(0,0)</point>
    </graph>
    <graph name="g2"><polygon extend="$g1.pg" name="pg"/></graph>
    <graph extend="$g2" name="g3"/>
expect:
    renders:
        g1.pg: { vertices: [[1, 2], [2, 4], [3, 6]] }
        g2.pg: { vertices: [[1, 2], [2, 4], [3, 6]] }
        g3.pg: { vertices: [[1, 2], [2, 4], [3, 6]] }
steps:
    - do: drag
      name: g1.mps[1].P
      to: [9, -8]
      expect:
          renders:
              g1.pg: { vertices: [[1, 2], [2, 4], [3, 6]] }
              g3.pg: { vertices: [[1, 2], [2, 4], [3, 6]] }
    - do: drag
      name: g1.pg
      to: [[4, 4], [5, 6], [6, 8]]
      expect:
          renders:
              g1.pg: { vertices: [[1, 2], [2, 4], [3, 6]] }
              g2.pg: { vertices: [[1, 2], [2, 4], [3, 6]] }
              g3.pg: { vertices: [[1, 2], [2, 4], [3, 6]] }
    - do: drag
      name: g1.pg
      part: 2
      to: [5, 5]
      expect:
          renders:
              g1.pg: { vertices: [[1, 2], [2, 4], [3, 6]] }
              g3.pg: { vertices: [[1, 2], [2, 4], [3, 6]] }
    - do: drag
      name: g2.pg
      to: [[-4, 8], [-3, 10], [-2, 12]]
      expect:
          renders:
              g1.pg: { vertices: [[1, 2], [2, 4], [3, 6]] }
              g2.pg: { vertices: [[1, 2], [2, 4], [3, 6]] }
              g3.pg: { vertices: [[1, 2], [2, 4], [3, 6]] }
    - do: drag
      name: g3.pg
      to: [[8, -2], [9, 0], [10, 2]]
      expect:
          renders:
              g1.pg: { vertices: [[1, 2], [2, 4], [3, 6]] }
              g2.pg: { vertices: [[1, 2], [2, 4], [3, 6]] }
              g3.pg: { vertices: [[1, 2], [2, 4], [3, 6]] }
    - do: drag
      name: g1.free
      to: [1, 1]
      expect:
          renders:
              g1.free: { coords: [1, 1] }
              g1.pg: { vertices: [[1, 2], [2, 4], [3, 6]] }
```

```yaml case
name: a polygon whose vertices are a repeat's points written with a math in each coordinate is dragged through them, whole, and through its extends
doenetML: |
    <graph name="g1">
      <setup><sequence from="1" to="3" name="s"/></setup>
      <repeat hide for="$s" name="mps" valueName="x"><point name="P">($x + <math>0</math>, 2$x + <math>0</math>)</point></repeat>
      <polygon vertices="$mps" name="pg"/>
    </graph>
    <graph name="g2"><polygon extend="$g1.pg" name="pg"/></graph>
    <graph extend="$g2" name="g3"/>
expect:
    renders:
        g1.pg: { vertices: [[1, 2], [2, 4], [3, 6]] }
        g2.pg: { vertices: [[1, 2], [2, 4], [3, 6]] }
        g3.pg: { vertices: [[1, 2], [2, 4], [3, 6]] }
steps:
    - do: drag
      name: g1.mps[1].P
      to: [9, -8]
      expect:
          renders:
              g1.pg: { vertices: [[9, -8], [2, 4], [3, 6]] }
              g2.pg: { vertices: [[9, -8], [2, 4], [3, 6]] }
              g3.pg: { vertices: [[9, -8], [2, 4], [3, 6]] }
    - do: drag
      name: g1.mps[3].P
      to: [-8, 4]
      expect:
          renders:
              g1.pg: { vertices: [[9, -8], [2, 4], [-8, 4]] }
              g3.pg: { vertices: [[9, -8], [2, 4], [-8, 4]] }
    - do: drag
      name: g1.pg
      to: [[12, -6], [5, 6], [-5, 6]]
      expect:
          renders:
              g1.pg: { vertices: [[12, -6], [5, 6], [-5, 6]] }
              g2.pg: { vertices: [[12, -6], [5, 6], [-5, 6]] }
              g3.pg: { vertices: [[12, -6], [5, 6], [-5, 6]] }
    - do: drag
      name: g1.pg
      part: 2
      to: [5, 5]
      expect:
          renders:
              g1.pg: { vertices: [[12, -6], [5, 5], [-5, 6]] }
              g3.pg: { vertices: [[12, -6], [5, 5], [-5, 6]] }
    - do: drag
      name: g2.pg
      to: [[7, 0], [0, 11], [-10, 12]]
      expect:
          renders:
              g1.pg: { vertices: [[7, 0], [0, 11], [-10, 12]] }
              g2.pg: { vertices: [[7, 0], [0, 11], [-10, 12]] }
              g3.pg: { vertices: [[7, 0], [0, 11], [-10, 12]] }
    - do: drag
      name: g3.pg
      to: [[14, -4], [7, 7], [-3, 8]]
      expect:
          renders:
              g1.pg: { vertices: [[14, -4], [7, 7], [-3, 8]] }
              g2.pg: { vertices: [[14, -4], [7, 7], [-3, 8]] }
              g3.pg: { vertices: [[14, -4], [7, 7], [-3, 8]] }
```

```yaml case
name: a polygon that extends a rectangle or a regular polygon has its source's state, so a vertex dragged on it is a vertex dragged on the source
principle: REFERENCES-1.2
doenetML: |
    <graph><rectangle name="r" vertices="(0,0) (4,2)"/></graph><graph><polygon name="p" extend="$r"/></graph>
    <graph><regularPolygon name="g" center="(0,0)" vertices="(2,0)" numVertices="4"/></graph><graph><polygon name="q" extend="$g"/></graph>
expect: { renders: { p: { vertices: [[0, 0], [4, 0], [4, 2], [0, 2]] } } }
steps:
    - { do: drag, name: p, part: 3, to: [6, 5], expect: { renders: { p: { vertices: [[0, 0], [6, 0], [6, 5], [0, 5]] }, r: { vertices: [[0, 0], [6, 0], [6, 5], [0, 5]] } } } }
    - { do: drag, name: q, part: 1, to: [0, 3], expect: { renders: { q: { vertices: [[0, 3], [-3, 0], [0, -3], [3, 0]] }, g: { vertices: [[0, 3], [-3, 0], [0, -3], [3, 0]] } } } }
expectedFailures:
    js:
        ref: "#5108"
        reason: "the polygon has no vertices, with a warning"
        fails:
            - "after the load: renders p: vertices"
            - "after step 1 (drag): renders p: vertices"
            - 'unexpected warning doenet-w0107 at "<polygon name=\"p\" extend=\"$r\"/>"'
            - 'unexpected warning doenet-w0107 at "<polygon name=\"q\" extend=\"$g\"/>"'
            - "after step 1 (drag): renders r: vertices"
            - "after step 2 (drag): renders q: vertices"
            - "after step 2 (drag): renders g: vertices"
```

### polygon.rigid: `rigid` and `preserveSimilarity` keep its shape

**Statement.** A `rigid` polygon keeps its shape and size, and one with `preserveSimilarity` its
shape (INTERACTION-1.4). Dragged whole, either is translated. Dragged by its first vertex, its
rotation handle, a rigid polygon turns about its center (the mean of its vertices) until that
vertex lies toward where it was dropped, and one with `preserveSimilarity` turns and scales
uniformly about its center until that vertex is where it was dropped. `allowTranslation="false"`
refuses the whole drag; `allowRotation="false"` keeps it from turning, so a polygon with
`preserveSimilarity` only scales; `allowDilation="false"` keeps it from scaling, so
`preserveSimilarity` with it is `rigid`. Beside `rigid`, `preserveSimilarity="false"` and
`allowDilation` do nothing, with a warning at each (DIAGNOSTICS-2.1). `rotateAround="vertex"` turns it about the vertex
`rotationVertex` names instead of its center, and `rotateAround="point"` about the point `rotationCenter` names. A scale stops where the dragged vertex is `minShrink`
from the center, and vertices written from constrained points make the drag end at the nearest
allowed move they all accept, or, when there is none, leave it where it was (INTERACTION-1.4). Only the first vertex of such a
polygon is drawn with a handle, and the others can't be dragged by one: on a touch screen, a reader who means to move a small shape
would catch a vertex instead. (Another way to handle such shapes may come later: #3804.) A
point extending a vertex (`<point extend="$pg.vertices[2]"/>`) is that vertex (REFERENCES-1.4), whichever it is, and has a
handle of its own: dragging it moves the polygon as a drag of the vertex would. With neither turning nor scaling allowed,
a dragged vertex translates the polygon, unless `allowTranslation="false"` keeps it where it is. A point a vertex is written
from, or the `rotationCenter`, is dragged as any point: the first deforms the polygon, and the second moves no vertex.
How far a rigid polygon with a vertex held in place turns about that vertex, when its first vertex
is dragged and it may be translated, is open too (noted on #4142): the angle a turn about its
center would take, or toward the drop as seen from the held vertex. No case checks it.

```yaml case
name: a rigid polygon dragged whole is translated, and by its first vertex turns about its center
doenetML: <graph><polygon name="pg" rigid vertices="(0,0) (2,0) (1,3)"/></graph>
expect:
    references:
        - { ref: $pg.center, value: "(1,1)" }
steps:
    - do: drag
      name: pg
      to: [[1, 1], [3, 1], [2, 4]]
      expect:
          renders:
              pg: { vertices: [[1, 1], [3, 1], [2, 4]] }
    - do: drag
      name: pg
      part: 1
      to: [4, 4]
      expect:
          renders:
              pg: { vertices: [[3, 3], [1, 3], [2, 0]] }
```

```yaml case
name: only the first vertex of a rigid polygon, or of one that keeps its similarity, has a handle
doenetML: |
    <graph><polygon name="a" rigid vertices="(0,0) (2,0) (1,3)"/><polygon name="b" preserveSimilarity vertices="(0,0) (2,0) (1,3)"/><triangle name="t" rigid/><polygon name="c" vertices="(0,0) (2,0) (1,3)"/><polygon name="d" rigid verticesDraggable="false" vertices="(0,0) (2,0) (1,3)"/></graph>
expect:
    renders:
        a: { verticesMovable: [true, false, false] }
        b: { verticesMovable: [true, false, false] }
        t: { verticesMovable: [true, false, false] }
        c: { verticesMovable: [true, true, true] }
        d: { verticesMovable: [false, false, false] }
```

```yaml case
name: beside rigid, preserveSimilarity="false" and allowDilation do nothing, with a warning at each
principle: [polygon.rigid, DIAGNOSTICS-2.1]
doenetML: <graph><polygon name="pg" rigid preserveSimilarity="false" allowDilation vertices="(0,0) (2,0) (1,3)"/></graph>
expect: { diagnostics: [{ level: warning, marks: preserveSimilarity="false" }, { level: warning, marks: allowDilation }] }
steps:
    - { do: drag, name: pg, part: 1, to: [4, 4], expect: { renders: { pg: { vertices: [[2, 2], [0, 2], [1, -1]] } } } }
expectedFailures:
    js:
        ref: "#5843"
        reason: "no warning"
        fails:
            - 'no warning at "preserveSimilarity=\"false\""'
            - 'no warning at "allowDilation"'
    cells:
        ref: "#5843"
        reason: "no warning"
        fails:
            - 'no warning at "preserveSimilarity=\"false\""'
            - 'no warning at "allowDilation"'
```

```yaml case
name: a rigid polygon with a symbol for a vertex can't be turned, and stays
principle: [polygon.rigid, INTERACTION-1.4]
doenetML: <graph><polygon name="pg" vertices="(1,2) (a,b) (3,4)" rigid rotateAround="vertex" rotationVertex="3"/></graph>
expect: { references: [{ ref: "$pg.vertices[1]", value: "(1,2)" }, { ref: "$pg.vertices[3]", value: "(3,4)" }] }
steps:
    - { do: drag, name: pg, part: 1, to: [5, 5], expect: { references: [{ ref: "$pg.vertices[1]", value: "(1,2)" }, { ref: "$pg.vertices[3]", value: "(3,4)" }] } }
expectedFailures:
    js:
        ref: "#5842"
        reason: "every vertex becomes NaN"
        fails:
            - "after step 1 (drag): $pg.vertices[1] is"
            - "after step 1 (drag): $pg.vertices[3] is"
```

```yaml case
name: the center a rigid polygon turns about is the mean of its vertices, not the center of its area
doenetML: <graph><polygon name="pg" rigid vertices="(0,0) (6,0) (6,2) (0,6)"/></graph>
expect:
    references:
        - { ref: $pg.center, value: "(3,2)" }
steps:
    - do: drag
      name: pg
      part: 1
      to: [6, 4]
      expect:
          renders:
              pg: { vertices: [[6, 4], [0, 4], [0, 2], [6, -2]] }
```

```yaml case
name: a point extending any vertex turns, scales or translates the polygon as its attributes allow
principle: [INTERACTION-1.4, REFERENCES-1.4]
doenetML: |
    <graph name="g">
      <point name="A">(0,0)</point>
      <polygon name="r" rigid vertices="$A (2,0) (1,3)"/><point name="r2" extend="$r.vertices[2]"/>
      <polygon name="s" preserveSimilarity vertices="(0,0) (2,0) (1,3)"/><point name="s2" extend="$s.vertices[2]"/>
      <polygon name="d" preserveSimilarity allowRotation="false" vertices="(0,0) (2,0) (1,3)"/><point name="d2" extend="$d.vertices[2]"/>
      <polygon name="t" preserveSimilarity allowRotation="false" allowDilation="false" vertices="(0,0) (2,0) (1,3)"/><point name="t2" extend="$t.vertices[2]"/>
      <polygon name="n" preserveSimilarity allowTranslation="false" allowRotation="false" allowDilation="false" vertices="(0,0) (2,0) (1,3)"/><point name="n2" extend="$n.vertices[2]"/>
    </graph>
    <graph><polygon name="q" extend="$g.r"/><point name="q3" extend="$q.vertices[3]"/></graph>
expect: { renders: { r: { vertices: [[0, 0], [2, 0], [1, 3]] } } }
steps:
    - { do: drag, name: r2, to: [3, 3], expect: { renders: { r: { vertices: [[2, 0], [2, 2], [-1, 1]] }, q: { vertices: [[2, 0], [2, 2], [-1, 1]] }, A: { coords: [2, 0] } } } }
    - { do: drag, name: q3, to: [1, 5], expect: { renders: { r: { vertices: [[0, 0], [2, 0], [1, 3]] }, q: { vertices: [[0, 0], [2, 0], [1, 3]] } } } }
    - { do: drag, name: A, to: [-1, 1], expect: { renders: { r: { vertices: [[-1, 1], [2, 0], [1, 3]] } } } }
    - { do: drag, name: s2, to: [3, 3], expect: { renders: { s: { vertices: [[3, -1], [3, 3], [-3, 1]] } } } }
    - { do: drag, name: d2, to: [3, -1], expect: { renders: { d: { vertices: [[-1, -1], [3, -1], [1, 5]] } } } }
    - { do: drag, name: t2, to: [4, 1], expect: { renders: { t: { vertices: [[2, 1], [4, 1], [3, 4]] } } } }
    - { do: drag, name: n2, to: [4, 1], expect: { renders: { n: { vertices: [[0, 0], [2, 0], [1, 3]] } } } }
    - { do: drag, name: n, to: [[1, 1], [3, 1], [2, 4]], expect: { renders: { n: { vertices: [[0, 0], [2, 0], [1, 3]] } } } }
```

```yaml case
name: a point extending a vertex turns it about the vertex or the point named, and scales no smaller than minShrink; a rotationCenter dragged moves no vertex
principle: [INTERACTION-1.4, REFERENCES-1.4]
doenetML: |
    <graph>
      <polygon name="v" rigid rotateAround="vertex" rotationVertex="2" vertices="(0,0) (2,0) (2,2)"/><point name="v3" extend="$v.vertices[3]"/>
      <point name="R">(5,5)</point><polygon name="c" preserveSimilarity rotateAround="point" rotationCenter="$R" vertices="(0,0) (2,0) (2,2)"/><point name="c3" extend="$c.vertices[3]"/>
      <polygon name="m" preserveSimilarity minShrink="1" vertices="(2,0) (0,2) (-2,0) (0,-2)"/><point name="m2" extend="$m.vertices[2]"/>
    </graph>
expect: {}
steps:
    - { do: drag, name: v3, to: [6, 0], expect: { renders: { v: { vertices: [[2, 2], [2, 0], [4, 0]] } } } }
    - { do: drag, name: R, to: [2, 0], expect: { renders: { c: { vertices: [[0, 0], [2, 0], [2, 2]] } } } }
    - { do: drag, name: c3, to: [6, 0], expect: { renders: { c: { vertices: [[2, 4], [2, 0], [6, 0]] } } } }
    - { do: drag, name: m2, to: [0, 0.5], expect: { renders: { m: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] } } } }
    - { do: drag, name: c, to: [[3, 4], [3, 0], [7, 0]], expect: { renders: { c: { vertices: [[3, 4], [3, 0], [7, 0]] } } } }
    - { do: drag, name: c3, to: [2, 5], expect: { renders: { c: { vertices: [[-2, 1], [2, 1], [2, 5]] } } } }
expectedFailures:
    js:
        ref: "#5796"
        reason: "it shrinks past minShrink"
        fails:
            - 'after step 4 (drag): renders m: vertices is [[0.5,0],[0,0.5],[-0.5,0],[0,-0.5]], expected [[1,0],[0,1],[-1,0],[0,-1]]'
```

```yaml case
name: with preserveSimilarity, dragged by its first vertex it turns and scales about its center
doenetML: <graph><polygon name="pg" preserveSimilarity vertices="(0,0) (2,0) (1,3)"/></graph>
expect:
    renders:
        pg: { vertices: [[0, 0], [2, 0], [1, 3]] }
steps:
    - do: drag
      name: pg
      part: 1
      to: [3, 3]
      expect:
          renders:
              pg: { vertices: [[3, 3], [-1, 3], [1, -3]] }
```

```yaml case
name: with preserveSimilarity and allowRotation="false" it only scales; with allowDilation="false" it only turns
doenetML: |
    <graph>
      <polygon name="s" preserveSimilarity allowRotation="false" vertices="(0,0) (2,0) (1,3)"/>
      <polygon name="r" preserveSimilarity allowDilation="false" vertices="(0,0) (2,0) (1,3)"/>
    </graph>
expect:
    renders:
        s: { vertices: [[0, 0], [2, 0], [1, 3]] }
        r: { vertices: [[0, 0], [2, 0], [1, 3]] }
steps:
    - do: drag
      name: s
      part: 1
      to: [-2, -2]
      expect:
          renders:
              s: { vertices: [[-2, -2], [4, -2], [1, 7]] }
    - do: drag
      name: r
      part: 1
      to: [4, 4]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [1, -1]] }
```

```yaml case
name: with allowTranslation="false" a rigid polygon isn't moved whole, and still turns
doenetML: <graph><polygon name="pg" rigid allowTranslation="false" vertices="(0,0) (2,0) (1,3)"/></graph>
expect:
    renders:
        pg: { vertices: [[0, 0], [2, 0], [1, 3]] }
steps:
    - do: drag
      name: pg
      to: [[1, 1], [3, 1], [2, 4]]
      expect:
          renders:
              pg: { vertices: [[0, 0], [2, 0], [1, 3]] }
    - do: drag
      name: pg
      part: 1
      to: [3, 3]
      expect:
          renders:
              pg: { vertices: [[2, 2], [0, 2], [1, -1]] }
```

```yaml case
name: rotateAround="vertex" turns it about the vertex rotationVertex names
doenetML: <graph><polygon name="pg" rigid rotateAround="vertex" rotationVertex="2" vertices="(0,0) (2,0) (2,2)"/></graph>
expect:
    renders:
        pg: { vertices: [[0, 0], [2, 0], [2, 2]] }
steps:
    - do: drag
      name: pg
      part: 1
      to: [2, 2]
      expect:
          renders:
              pg: { vertices: [[2, 2], [2, 0], [4, 0]] }
```

```yaml case
name: rotateAround="point" turns it about the point rotationCenter names
doenetML: <graph><polygon name="pg" rigid rotateAround="point" rotationCenter="(0,2)" vertices="(0,0) (2,0) (2,2)"/></graph>
expect:
    renders:
        pg: { vertices: [[0, 0], [2, 0], [2, 2]] }
steps:
    - do: drag
      name: pg
      part: 1
      to: [2, 2]
      expect:
          renders:
              pg: { vertices: [[2, 2], [2, 4], [0, 4]] }
```

```yaml case
name: with preserveSimilarity it scales down only until the dragged vertex is minShrink from the center
doenetML: |
    <graph>
      <polygon name="a" preserveSimilarity minShrink="1" vertices="(2,0) (0,2) (-2,0) (0,-2)"/>
      <polygon name="b" preserveSimilarity allowRotation="false" minShrink="1" vertices="(2,0) (0,2) (-2,0) (0,-2)"/>
    </graph>
expect: {}
steps:
    - do: drag
      name: a
      part: 1
      to: [0.5, 0]
      expect:
          renders:
              a: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] }
    - do: drag
      name: b
      part: 1
      to: [0.5, 0]
      expect:
          renders:
              b: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] }
```

```yaml case
name: a rigid polygon with vertices constrained to a grid turns only to where they land on it
doenetML: |
    <graph>
      <point name="B">(2,0)<constrainToGrid/></point>
      <point name="C">(1,3)<constrainToGrid/></point>
      <polygon name="pg" rigid vertices="(0,0) $B $C"/>
    </graph>
expect: {}
steps:
    - do: drag
      name: pg
      part: 1
      to: [0.4, -0.28]
      expect:
          renders:
              pg: { vertices: [[0, 0], [2, 0], [1, 3]] }
    - do: drag
      name: pg
      part: 1
      to: [1.81, -0.16]
      expect:
          renders:
              pg: { vertices: [[2, 0], [2, 2], [-1, 1]] }
              B: { coords: [2, 2] }
              C: { coords: [-1, 1] }
```

```yaml case
name: a rigid polygon with a vertex held in place stays where it was when no allowed move keeps it there
doenetML: |
    <graph>
      <point name="P" fixed>(2,0)</point>
      <point name="B">(2,0)<constrainTo>$P</constrainTo></point>
      <polygon name="a" rigid vertices="(0,0) $B (1,3)"/>
      <polygon name="b" rigid allowTranslation="false" vertices="(0,0) $B (1,3)"/>
    </graph>
expect: {}
steps:
    - do: drag
      name: a
      to: [[1, 1], [3, 1], [2, 4]]
      expect:
          renders:
              a: { vertices: [[0, 0], [2, 0], [1, 3]] }
    - do: drag
      name: b
      part: 1
      to: [2, 2]
      expect:
          renders:
              b: { vertices: [[0, 0], [2, 0], [1, 3]] }
```

### polygon.reflect: the `reflectPolygon` action flips it across a vertical line through its center

**Statement.** The action `reflectPolygon` (called by a `<callAction>`) flips a polygon across the
vertical line through its center, the mean of its vertices, whether or not it is `rigid` or has
`preserveSimilarity`. `allowReflection="false"` refuses the action, whether or not the polygon is
`rigid` or has `preserveSimilarity`. Written `false`, it makes an action the DoenetML proves can
never act: a `<callAction>` of `reflectPolygon` on that polygon is an error at load, at the
`<callAction>`, with an error box in its place (ACTIONS-1.5). Where a value that can change decides
`allowReflection` (`allowReflection="$b"`), there is an info at the `<callAction>`, at load
(DIAGNOSTICS-2.9): a click while it is false does nothing, and adds no diagnostic, and once it is
true the click flips the polygon.

```yaml case
name: a polygon flipped, and a rigid one
doenetML: |
    <graph name="g1">
      <point name="A">(0,0)</point>
      <polygon name="pg" vertices="$A (6,0) (6,2) (0,6)"/>
      <polygon name="r" rigid vertices="$A (6,0) (6,2) (0,6)"/>
    </graph>
    <graph name="g2"><polygon name="pg" extend="$g1.pg"/></graph>
    <callAction name="flipP" target="$g1.pg" actionName="reflectPolygon"><label>flip pg</label></callAction>
    <callAction name="flipR" target="$g1.r" actionName="reflectPolygon"><label>flip r</label></callAction>
expect:
    shows: "[graph: point, polygon, polygon] [graph: polygon] flip pg flip r"
steps:
    - do: click
      name: flipP
      expect:
          renders:
              g1.A: { coords: [6, 0] }
              g1.pg: { vertices: [[6, 0], [0, 0], [0, 2], [6, 6]] }
              g2.pg: { vertices: [[6, 0], [0, 0], [0, 2], [6, 6]] }
    - do: click
      name: flipP
      expect:
          renders:
              g1.A: { coords: [0, 0] }
              g2.pg: { vertices: [[0, 0], [6, 0], [6, 2], [0, 6]] }
    - do: click
      name: flipR
      expect:
          renders:
              g1.A: { coords: [6, 0] }
              g1.r: { vertices: [[6, 0], [0, 0], [0, 2], [6, 6]] }
```

```yaml case
name: reflectPolygon on a polygon with allowReflection="false" written is an error at load, an error box in its place, rigid or not
principle: ACTIONS-1.5
doenetML: |
    <graph>
      <polygon name="q" allowReflection="false" vertices="(0,0) (6,0) (6,2) (0,6)"/>
      <polygon name="r" rigid allowReflection="false" vertices="(0,0) (6,0) (6,2) (0,6)"/>
      <polygon name="s" preserveSimilarity allowReflection="false" vertices="(0,0) (6,0) (6,2) (0,6)"/>
      <polygon name="free" vertices="(0,0) (6,0) (6,2) (0,6)"/>
    </graph>
    <callAction name="flipQ" target="$q" actionName="reflectPolygon"><label>flip q</label></callAction>
    <callAction name="flipR" target="$r" actionName="reflectPolygon"><label>flip r</label></callAction>
    <callAction name="flipS" target="$s" actionName="reflectPolygon"><label>flip s</label></callAction>
    <callAction name="flipFree" target="$free" actionName="reflectPolygon"><label>flip free</label></callAction>
expect:
    shows: "[graph: polygon, polygon, polygon, polygon] ⟦⟧ ⟦⟧ ⟦⟧ flip free"
    diagnostics:
        - { level: error, marks: '<callAction name="flipQ" target="$q" actionName="reflectPolygon"><label>flip q</label></callAction>' }
        - { level: error, marks: '<callAction name="flipR" target="$r" actionName="reflectPolygon"><label>flip r</label></callAction>' }
        - { level: error, marks: '<callAction name="flipS" target="$s" actionName="reflectPolygon"><label>flip s</label></callAction>' }
steps:
    - do: click
      name: flipFree
      expect:
          renders:
              free: { vertices: [[6, 0], [0, 0], [0, 2], [6, 6]] }
              q: { vertices: [[0, 0], [6, 0], [6, 2], [0, 6]] }
expectedFailures:
    js:
        ref: "#4120"
        reason: "each callAction is a button whose click changes nothing, with no diagnostic"
        fails:
            - 'after the load: shows'
            - 'no error at "<callAction name=\"flipQ\" target=\"$q\" actionName=\"reflectPolygon\"><label>flip q</label></callAction>"'
            - 'no error at "<callAction name=\"flipR\" target=\"$r\" actionName=\"reflectPolygon\"><label>flip r</label></callAction>"'
            - 'no error at "<callAction name=\"flipS\" target=\"$s\" actionName=\"reflectPolygon\"><label>flip s</label></callAction>"'
```

```yaml case
name: with allowReflection from a value there is an info at load, and a click while it is false does nothing, rigid or not
principle: DIAGNOSTICS-2.2
doenetML: |
    <booleanInput name="b"/>
    <graph>
      <polygon name="pg" allowReflection="$b" vertices="(0,0) (6,0) (6,2) (0,6)"/>
      <polygon name="r" rigid allowReflection="$b" vertices="(0,0) (6,0) (6,2) (0,6)"/>
    </graph>
    <callAction name="flipP" target="$pg" actionName="reflectPolygon"><label>flip pg</label></callAction>
    <callAction name="flipR" target="$r" actionName="reflectPolygon"><label>flip r</label></callAction>
expect:
    shows: "[false] [graph: polygon, polygon] flip pg flip r"
    diagnostics:
        - { level: info, marks: '<callAction name="flipP" target="$pg" actionName="reflectPolygon"><label>flip pg</label></callAction>' }
        - { level: info, marks: '<callAction name="flipR" target="$r" actionName="reflectPolygon"><label>flip r</label></callAction>' }
steps:
    - do: click
      name: flipP
      expect:
          renders:
              pg: { vertices: [[0, 0], [6, 0], [6, 2], [0, 6]] }
    - do: click
      name: flipR
      expect:
          renders:
              r: { vertices: [[0, 0], [6, 0], [6, 2], [0, 6]] }
    - do: setBoolean
      name: b
      value: true
      expect: {}
    - do: click
      name: flipP
      expect:
          renders:
              pg: { vertices: [[6, 0], [0, 0], [0, 2], [6, 6]] }
    - do: click
      name: flipR
      expect:
          renders:
              r: { vertices: [[6, 0], [0, 0], [0, 2], [6, 6]] }
expectedFailures:
    js:
        ref: "#4139"
        reason: "a click refused while allowReflection is false gives no info"
        fails:
            - 'no info at "<callAction name=\"flipP\" target=\"$pg\" actionName=\"reflectPolygon\"><label>flip pg</label></callAction>"'
            - 'no info at "<callAction name=\"flipR\" target=\"$r\" actionName=\"reflectPolygon\"><label>flip r</label></callAction>"'
```
