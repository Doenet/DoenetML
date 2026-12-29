# `<regularPolygon>`

What a `<regularPolygon>` does: how many vertices it has, how it is placed and sized, what it gives as
properties, what a change to one of them keeps, and how a reader drags it, whole or by a vertex. A
regular polygon is a polygon whose sides are equal and whose angles are equal, and it stays one. What it
shares with every polygon is stated in [polygon.md](polygon.md): how it is filled (polygon.filled) and
labeled (polygon.label), and its style descriptions (polygon.style-description); what a regular
polygon is called there is open (#1545). This is a tag spec ([README](README.md)): each statement has
an id from what it says, `regularPolygon.placement`, and under it the cases that check it, run on the
JavaScript core and the cells core. What every graphical object shares (`fixed`, `fixLocation`,
`draggable`, a drag passing back through what a vertex is written from, a reference, a reload, being
drawn in its style with its label) is stated by the principles, and checked there.

A result reads as the principle cases do: `shows` is what the document shows, a graph the kinds it
draws, `[graph: regularPolygon]`; `renders` is what a regular polygon in a graph is drawn as (its
`vertices`, whether it is filled, its label, its style, and whether a reader can drag it whole); a
reference check is a reference's exact `value`, written at the end of the document without changing
it. Which of its vertices are drawn with a handle is open (#3804): the cases drag its first vertex by
its handle, and another through a point that extends it, and check no `verticesMovable`.

## Its vertices

### regularPolygon.count: `numVertices`, or `numSides`, is how many vertices it has

**Statement.** `numVertices` and `numSides` are two names for how many vertices, and so sides, a regular
polygon has: 3 with neither written. It is rounded to a whole number (ATTRIBUTES-1.1), and follows a
reference as any value does (ATTRIBUTES-1.2). With both written, `numVertices` counts and `numSides` is
ignored, with a warning at it (DIAGNOSTICS-2.8). One that isn't a number, or is negative, is no count: an
error at the attribute (DIAGNOSTICS-2.8), or an info where a reader can enter one, and while it is one the
attribute is read as not written. What a count of 0, 1 or 2 draws isn't stated.

```yaml case
name: three vertices by default, a count by either name, and one rounded
doenetML: |
    <graph>
      <regularPolygon name="a"/><regularPolygon name="b" numVertices="4"/><regularPolygon name="c" numSides="4"/><regularPolygon name="d" numVertices="4.4"/>
    </graph>
expect:
    shows: "[graph: regularPolygon, regularPolygon, regularPolygon, regularPolygon]"
    renders:
        a: { vertices: [[1, 0], [-0.5, 0.8660254037844386], [-0.5, -0.8660254037844386]] }
        b: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] }
        c: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] }
        d: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] }
    references:
        - { ref: $a.numVertices, value: 3 }
        - { ref: $a.numSides, value: 3 }
        - { ref: $c.numVertices, value: 4 }
        - { ref: $d.numSides, value: 4 }
```

```yaml case
name: numSides beside numVertices is ignored, with a warning
doenetML: <graph><regularPolygon name="a" numVertices="4" numSides="6"/></graph>
expect:
    renders: { a: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] } }
    references: [{ ref: $a.numSides, value: 4 }]
    diagnostics:
        - { level: warning, marks: 'numSides="6"' }
expectedFailures:
    js:
        ref: "#4071"
        reason: "ignored with no diagnostic"
        fails:
            - 'after the load: no warning at "numSides=\"6\""'
    cells:
        ref: "#4071"
        reason: "ignored with no diagnostic"
        fails:
            - 'after the load: no warning at "numSides=\"6\""'
```

```yaml case
name: a count that is no number, or negative, is an error, and an empty one a warning, each read as not written
doenetML: |
    <graph><regularPolygon name="a" numVertices="x"/></graph>
    <graph><regularPolygon name="b" numSides="-3"/></graph>
    <graph><regularPolygon name="c" numVertices=""/></graph>
    <p>$a.numVertices $b.numVertices $c.numVertices</p>
expect:
    shows: "[graph: regularPolygon] ⟦⟧ [graph: regularPolygon] ⟦⟧ [graph: regularPolygon]\n3 3 3"
    diagnostics:
        - { level: error, marks: 'numVertices="x"' }
        - { level: error, marks: 'numSides="-3"' }
        - { level: warning, marks: 'numVertices=""' }
expectedFailures:
    js:
        ref: "#5448"
        reason: "the document doesn't load"
        fails:
            - "does not load: Error: Invalid array length"
    cells:
        ref: "#5448"
        reason: "a polygon with no vertices, and no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "numVertices=\"x\""'
            - 'after the load: no error at "numSides=\"-3\""'
```

```yaml case
name: a count from an input is followed, and is read as not written while it is no number
principle: ATTRIBUTES-1.2
doenetML: |
    <mathInput name="n" prefill="4"/>
    <graph><regularPolygon name="a" numSides="$n" circumRadius="2"/></graph>
    <p name="p">$a.numSides</p>
expect:
    showsOf: [{ name: p, shows: "4" }]
    renders: { a: { vertices: [[2, 0], [0, 2], [-2, 0], [0, -2]] } }
    diagnostics:
        - { level: info, marks: 'numSides="$n"' }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect:
          showsOf: [{ name: p, shows: "3" }]
          renders: { a: { vertices: [[2, 0], [-1, 1.7320508075688772], [-1, -1.7320508075688772]] } }
    - do: typeMath
      name: n
      value: "4"
      expect:
          renders: { a: { vertices: [[2, 0], [0, 2], [-2, 0], [0, -2]] } }
    - do: typeMath
      name: n
      value: x
      expect:
          showsOf: [{ name: p, shows: "3" }]
expectedFailures:
    js:
        ref: "#3949, #5448"
        reason: "no info at load where a reader could cause it, and an entry that is no number throws"
        fails:
            - 'after the load: no info at "numSides=\"$n\""'
            - 'after step 1 (typeMath): no info at "numSides=\"$n\""'
            - 'after step 2 (typeMath): no info at "numSides=\"$n\""'
            - 'after step 3 (typeMath): Error: The core refused the action "updateValue": Invalid array length'
    cells:
        ref: "#5180, #5448"
        reason: "no info at load where a reader could cause it, and a count that is no number is NaN"
        fails:
            - 'no info at "numSides=\"$n\""'
            - "after step 3 (typeMath): p shows"
```

### regularPolygon.placement: it is placed by its center and its first vertices, and sized by one measure

**Statement.** The vertices of a regular polygon go around it counterclockwise from the first. It is
placed and sized by what is written of these:
- `vertices` with two points and no `center`: they are its first two vertices, and the rest are to the left
  of the side from the first to the second;
- `center` and `vertices` with one point: that point is its first vertex;
- `center`, or `vertices` with one point, or neither: its first vertex is to the right of its center, which
  is at `center`, or where the vertex written puts it, or at the origin; and its size is given by one of
  its measures: `circumRadius` (or `radius`), from its center to a vertex; `inRadius` (or `apothem`), from
  its center to the middle of a side; `sideLength`; `perimeter`; or `area`. With none written, its
  `circumRadius` is 1.

A vertex or a center written as a reference to a point is that point (ATTRIBUTES-1.2). An empty `vertices`
is a list of no points, with no diagnostic, and an empty `center` or measure is read as not written, with a
warning at it (DIAGNOSTICS-2.8), as for a circle. A negative measure is a value it can't use, read as not
written, as a circle's radius is (circle.definition): written, it is an error at the attribute; from a value
nothing can change, a warning there; from one a reader can change, an info there at load, and it is read as
not written while the value is negative (DIAGNOSTICS-2.2, DIAGNOSTICS-2.9).

```yaml case
name: a negative measure is read as not written, with an error at it, or a warning at one from a fixed value
principle: DIAGNOSTICS-2.8
doenetML: |
    <setup><number name="r" fixed>-3</number></setup>
    <graph>
      <regularPolygon name="a" numSides="4" circumRadius="-2"/><regularPolygon name="b" numSides="4" radius="-2.5"/><regularPolygon name="c" numSides="4" inRadius="-4"/>
      <regularPolygon name="d" numSides="4" apothem="-5"/><regularPolygon name="e" numSides="4" sideLength="-6"/><regularPolygon name="f" numSides="4" perimeter="-7"/>
      <regularPolygon name="g" numSides="4" area="-8"/><regularPolygon name="h" numSides="4" circumRadius="$r"/>
    </graph>
expect:
    renders:
        a: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] }
        b: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] }
        c: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] }
        d: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] }
        e: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] }
        f: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] }
        g: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] }
        h: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] }
    diagnostics:
        - { level: error, marks: 'circumRadius="-2"' }
        - { level: error, marks: 'radius="-2.5"' }
        - { level: error, marks: 'inRadius="-4"' }
        - { level: error, marks: 'apothem="-5"' }
        - { level: error, marks: 'sideLength="-6"' }
        - { level: error, marks: 'perimeter="-7"' }
        - { level: error, marks: 'area="-8"' }
        - { level: warning, marks: 'circumRadius="$r"' }
expectedFailures:
    js:
        ref: "#5485"
        reason: "the polygon is turned half a turn, or not drawn for a negative area, with no diagnostic"
        fails:
            - "after the load: renders a: vertices"
            - "after the load: renders b: vertices"
            - "after the load: renders c: vertices"
            - "after the load: renders d: vertices"
            - "after the load: renders e: vertices"
            - "after the load: renders f: vertices"
            - "after the load: renders g: vertices"
            - "after the load: renders h: vertices"
            - 'after the load: no error at "circumRadius=\"-2\""'
            - 'after the load: no error at "radius=\"-2.5\""'
            - 'after the load: no error at "inRadius=\"-4\""'
            - 'after the load: no error at "apothem=\"-5\""'
            - 'after the load: no error at "sideLength=\"-6\""'
            - 'after the load: no error at "perimeter=\"-7\""'
            - 'after the load: no error at "area=\"-8\""'
            - 'after the load: no warning at "circumRadius=\"$r\""'
    cells:
        ref: "#5485"
        reason: "the polygon is turned half a turn, or not drawn for a negative area, with no diagnostic"
        fails:
            - "after the load: renders a: vertices"
            - "after the load: renders b: vertices"
            - "after the load: renders c: vertices"
            - "after the load: renders d: vertices"
            - "after the load: renders e: vertices"
            - "after the load: renders f: vertices"
            - "after the load: renders g: vertices"
            - "after the load: renders h: vertices"
            - 'after the load: no error at "circumRadius=\"-2\""'
            - 'after the load: no error at "radius=\"-2.5\""'
            - 'after the load: no error at "inRadius=\"-4\""'
            - 'after the load: no error at "apothem=\"-5\""'
            - 'after the load: no error at "sideLength=\"-6\""'
            - 'after the load: no error at "perimeter=\"-7\""'
            - 'after the load: no error at "area=\"-8\""'
            - 'after the load: no warning at "circumRadius=\"$r\""'
```

```yaml case
name: a square of the same size given by each of its measures
doenetML: |
    <graph>
      <regularPolygon name="a" numVertices="4" circumRadius="2"/><regularPolygon name="b" numVertices="4" radius="2"/>
      <regularPolygon name="c" numVertices="4" inRadius="sqrt(2)"/><regularPolygon name="d" numVertices="4" apothem="sqrt(2)"/>
      <regularPolygon name="e" numVertices="4" sideLength="2 sqrt(2)"/><regularPolygon name="f" numVertices="4" perimeter="8 sqrt(2)"/>
      <regularPolygon name="g" numVertices="4" area="8"/>
    </graph>
expect:
    renders:
        a: { vertices: [[2, 0], [0, 2], [-2, 0], [0, -2]] }
        b: { vertices: [[2, 0], [0, 2], [-2, 0], [0, -2]] }
        c: { vertices: [[2, 0], [0, 2], [-2, 0], [0, -2]] }
        d: { vertices: [[2, 0], [0, 2], [-2, 0], [0, -2]] }
        e: { vertices: [[2, 0], [0, 2], [-2, 0], [0, -2]] }
        f: { vertices: [[2, 0], [0, 2], [-2, 0], [0, -2]] }
        g: { vertices: [[2, 0], [0, 2], [-2, 0], [0, -2]] }
```

```yaml case
name: a center, a vertex, both, or two vertices, with a measure or without
doenetML: |
    <graph>
      <regularPolygon name="a" numVertices="4" center="(-5,-3)"/>
      <regularPolygon name="b" numVertices="4" center="(-6,-2)" circumRadius="7"/>
      <regularPolygon name="c" numVertices="4" vertices="(2,-5)"/>
      <regularPolygon name="d" numVertices="4" vertices="(2,-5)" circumRadius="3"/>
      <regularPolygon name="e" numVertices="4" vertices="(2,-5)" center="(-1,-3)"/>
      <regularPolygon name="f" numVertices="4" vertices="(2,-5) (5,1)"/>
      <regularPolygon name="g" numVertices="6" vertices="(0,0) (2,0)"/>
    </graph>
expect:
    renders:
        a: { vertices: [[-4, -3], [-5, -2], [-6, -3], [-5, -4]] }
        b: { vertices: [[1, -2], [-6, 5], [-13, -2], [-6, -9]] }
        c: { vertices: [[2, -5], [1, -4], [0, -5], [1, -6]] }
        d: { vertices: [[2, -5], [-1, -2], [-4, -5], [-1, -8]] }
        e: { vertices: [[2, -5], [1, 0], [-4, -1], [-3, -6]] }
        f: { vertices: [[2, -5], [5, 1], [-1, 4], [-4, -2]] }
        g: { vertices: [[0, 0], [2, 0], [3, 1.7320508075688772], [2, 3.4641016151377544], [0, 3.4641016151377544], [-1, 1.7320508075688772]] }
    references:
        - { ref: $c.center, value: "(1,-5)" }
        - { ref: $f.center, value: "(0.5,-0.5)" }
```

```yaml case
name: an empty vertices is no points, and an empty center or measure is read as not written, with a warning
doenetML: |
    <graph>
      <regularPolygon name="a" numVertices="4" vertices=""/><regularPolygon name="b" numVertices="4" center=""/><regularPolygon name="c" numVertices="4" radius="" area="8"/>
    </graph>
expect:
    renders:
        a: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] }
        b: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] }
        c: { vertices: [[2, 0], [0, 2], [-2, 0], [0, -2]] }
    diagnostics:
        - { level: warning, marks: 'center=""' }
        - { level: warning, marks: 'radius=""' }
expectedFailures:
    js:
        ref: "#4169"
        reason: "an empty measure is a blank, and there is no warning"
        fails:
            - "after the load: renders c: vertices"
            - 'after the load: no warning at "center=\"\""'
            - 'after the load: no warning at "radius=\"\""'
    cells:
        ref: "#4169"
        reason: "an empty measure is a blank, with no warning"
        fails:
            - "after the load: renders c: vertices"
            - 'after the load: no warning at "radius=\"\""'
```

### regularPolygon.overspecified: what its placement doesn't use is ignored, with a warning

**Statement.** Of what is written, a regular polygon uses what its placement takes
(regularPolygon.placement): with a `center`, only the first point of `vertices`; without one, the first two;
and a measure only when these don't give its size. Of the measures, it uses the first written of
`circumRadius`, `radius`, `inRadius`, `apothem`, `sideLength`, `perimeter` and `area`, in that order. What
isn't used is ignored, with a warning at it (DIAGNOSTICS-2.8); points of `vertices` past those used, with a
warning at `vertices`.

```yaml case
name: a vertex and a center, or two vertices, come before every measure, and a center before a second vertex
doenetML: |
    <graph>
      <regularPolygon name="a" numVertices="4" vertices="(2,-5) (10,12)" center="(-1,-3)"/>
      <regularPolygon name="b" numVertices="4" vertices="(2,-5)" center="(-1,-3)" circumRadius="11" area="99"/>
      <regularPolygon name="c" numVertices="4" vertices="(2,-5) (5,1)" sideLength="5"/>
      <regularPolygon name="d" numVertices="4" vertices="(0,0) (1,0) (3,3)"/>
    </graph>
expect:
    renders:
        a: { vertices: [[2, -5], [1, 0], [-4, -1], [-3, -6]] }
        b: { vertices: [[2, -5], [1, 0], [-4, -1], [-3, -6]] }
        c: { vertices: [[2, -5], [5, 1], [-1, 4], [-4, -2]] }
        d: { vertices: [[0, 0], [1, 0], [1, 1], [0, 1]] }
    diagnostics:
        - { level: warning, marks: 'vertices="(2,-5) (10,12)"' }
        - { level: warning, marks: 'circumRadius="11"' }
        - { level: warning, marks: 'area="99"' }
        - { level: warning, marks: 'sideLength="5"' }
        - { level: warning, marks: 'vertices="(0,0) (1,0) (3,3)"' }
expectedFailures:
    js:
        ref: "#4071"
        reason: "ignored with no diagnostic"
        fails:
            - 'after the load: no warning at "vertices=\"(2,-5) (10,12)\""'
            - 'after the load: no warning at "circumRadius=\"11\""'
            - 'after the load: no warning at "area=\"99\""'
            - 'after the load: no warning at "sideLength=\"5\""'
            - 'after the load: no warning at "vertices=\"(0,0) (1,0) (3,3)\""'
    cells:
        ref: "#4071"
        reason: "ignored with no diagnostic"
        fails:
            - 'after the load: no warning at "vertices=\"(2,-5) (10,12)\""'
            - 'after the load: no warning at "circumRadius=\"11\""'
            - 'after the load: no warning at "area=\"99\""'
            - 'after the load: no warning at "sideLength=\"5\""'
            - 'after the load: no warning at "vertices=\"(0,0) (1,0) (3,3)\""'
```

```yaml case
name: the first of its measures, in their order, whatever order they are written in
doenetML: |
    <graph>
      <regularPolygon name="a" numVertices="4" area="99" perimeter="10" sideLength="5" apothem="4" inRadius="3" radius="6" circumRadius="2"/>
      <regularPolygon name="b" numVertices="4" center="(-1,-3)" inRadius="3" radius="2"/>
      <regularPolygon name="c" numVertices="4" apothem="4" inRadius="sqrt(2)"/>
      <regularPolygon name="d" numVertices="4" sideLength="5" apothem="sqrt(2)"/>
      <regularPolygon name="e" numVertices="4" perimeter="10" sideLength="2 sqrt(2)"/>
      <regularPolygon name="f" numVertices="4" area="99" perimeter="8 sqrt(2)"/>
    </graph>
expect:
    renders:
        a: { vertices: [[2, 0], [0, 2], [-2, 0], [0, -2]] }
        b: { vertices: [[1, -3], [-1, -1], [-3, -3], [-1, -5]] }
        c: { vertices: [[2, 0], [0, 2], [-2, 0], [0, -2]] }
        d: { vertices: [[2, 0], [0, 2], [-2, 0], [0, -2]] }
        e: { vertices: [[2, 0], [0, 2], [-2, 0], [0, -2]] }
        f: { vertices: [[2, 0], [0, 2], [-2, 0], [0, -2]] }
    diagnostics:
        - { level: warning, marks: 'area="99"' }
        - { level: warning, marks: 'perimeter="10"' }
        - { level: warning, marks: 'sideLength="5"' }
        - { level: warning, marks: 'apothem="4"' }
        - { level: warning, marks: 'inRadius="3"' }
        - { level: warning, marks: 'radius="6"' }
        - { level: warning, marks: 'inRadius="3"' }
        - { level: warning, marks: 'apothem="4"' }
        - { level: warning, marks: 'sideLength="5"' }
        - { level: warning, marks: 'perimeter="10"' }
        - { level: warning, marks: 'area="99"' }
expectedFailures:
    js:
        ref: "#4071"
        reason: "ignored with no diagnostic"
        fails:
            - 'after the load: no warning at "area=\"99\""'
            - 'after the load: no warning at "perimeter=\"10\""'
            - 'after the load: no warning at "sideLength=\"5\""'
            - 'after the load: no warning at "apothem=\"4\""'
            - 'after the load: no warning at "inRadius=\"3\""'
            - 'after the load: no warning at "radius=\"6\""'
    cells:
        ref: "#4071"
        reason: "ignored with no diagnostic"
        fails:
            - 'after the load: no warning at "area=\"99\""'
            - 'after the load: no warning at "perimeter=\"10\""'
            - 'after the load: no warning at "sideLength=\"5\""'
            - 'after the load: no warning at "apothem=\"4\""'
            - 'after the load: no warning at "inRadius=\"3\""'
            - 'after the load: no warning at "radius=\"6\""'
```

### regularPolygon.not-numbers: placed or sized by what isn't numbers, it isn't drawn

**Statement.** A vertex or a center is a point: one written as a number is an error at its attribute, as
a polygon's vertex is (polygon.vertex-not-a-point). A vertex, a center or a measure that isn't numbers
(`vertices="(a,b)"`) has no diagnostic; a vertex or a center written with a blank coordinate (`(,1)`) has a
warning at its attribute (polygon.vertex-not-a-point). A regular polygon placed or sized by one isn't drawn, and a
measure worked out from it is a blank (VALUES-1.2). Whether the center of one placed by symbols keeps
their math, as a circle's does (circle.point-not-a-point), and whether a measure that doesn't come from
the symbols is given, isn't stated. A regular polygon is drawn in a plane: a vertex or a center written
with a third coordinate is taken without it, with a warning at its attribute, as a rectangle's corner is
(rectangle.dimensions).

```yaml case
name: a vertex whose coordinates are symbols
doenetML: |
    <graph><regularPolygon name="a" numVertices="4" vertices="(a,b)"/><regularPolygon name="b" numVertices="4" vertices="(a,b) (1,2)"/></graph>
    <p name="p">$b.area, $b.sideLength, $a.numVertices</p>
expect:
    showsOf: [{ name: p, shows: "＿, ＿, 4" }]
    renders: { a: { vertices: [[null, null], [null, null], [null, null], [null, null]] } }
expectedFailures:
    js:
        ref: "#5449"
        reason: "the measures are NaN, not blanks"
        fails:
            - "after the load: p shows"
    cells:
        ref: "#5449"
        reason: "the measures are NaN, not blanks"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a center written with a blank coordinate, with a warning at center
principle: DIAGNOSTICS-2.1
doenetML: <graph><regularPolygon name="a" numVertices="4" center="(,1)"/><regularPolygon name="b" numVertices="4" center="( , )" circumRadius="2"/></graph>
expect:
    renders:
        a: { vertices: [[null, null], [null, null], [null, null], [null, null]] }
        b: { vertices: [[null, null], [null, null], [null, null], [null, null]] }
    diagnostics:
        - { level: warning, marks: 'center="(,1)"' }
        - { level: warning, marks: 'center="( , )"' }
expectedFailures:
    js:
        ref: "#5482"
        reason: "no warning at a point written with a blank coordinate"
        fails:
            - 'after the load: no warning at "center=\"(,1)\""'
            - 'after the load: no warning at "center=\"( , )\""'
    cells:
        ref: "#5482"
        reason: "no warning at a point written with a blank coordinate"
        fails:
            - 'after the load: no warning at "center=\"(,1)\""'
            - 'after the load: no warning at "center=\"( , )\""'
```

```yaml case
name: a center or a measure that is a symbol
doenetML: |
    <graph><regularPolygon name="a" numVertices="4" center="(a,b)"/><regularPolygon name="b" numVertices="4" circumRadius="x"/><regularPolygon name="c" numVertices="4" center="(a,b)" vertices="(1,2)"/></graph>
    <p name="p">$b.area, $b.sideLength, $c.area</p>
expect:
    showsOf: [{ name: p, shows: "＿, ＿, ＿" }]
    renders:
        a: { vertices: [[null, null], [null, null], [null, null], [null, null]] }
        b: { vertices: [[null, null], [null, null], [null, null], [null, null]] }
expectedFailures:
    js:
        ref: "#5449"
        reason: "the measures are NaN, not blanks"
        fails:
            - "after the load: p shows"
    cells:
        ref: "#5449"
        reason: "the measures are NaN, not blanks"
        fails:
            - "after the load: p shows"
```

```yaml case
name: a vertex or a center written as a number is an error at its attribute, and the polygon isn't drawn
doenetML: |
    <graph><regularPolygon name="a" numVertices="4" vertices="3"/></graph>
    <graph><regularPolygon name="b" numVertices="4" center="3"/></graph>
expect:
    shows: "[graph: regularPolygon] ⟦⟧ [graph: regularPolygon] ⟦⟧"
    renders: { a: { vertices: [[null, null], [null, null], [null, null], [null, null]] } }
    diagnostics:
        - { level: error, marks: 'vertices="3"' }
        - { level: error, marks: 'center="3"' }
expectedFailures:
    js:
        ref: "#4070"
        reason: "no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "vertices=\"3\""'
            - 'after the load: no error at "center=\"3\""'
    cells:
        ref: "#4070"
        reason: "a number for the center is an error at the whole tag, and the polygon isn't made"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "center=\"3\""'
            - 'after the load: unexpected error cells-bad-math at "<regularPolygon name=\"b\" numVertices=\"4\" center=\"3\"/>"'
```

```yaml case
name: a third coordinate of a vertex or a center is dropped, with a warning
doenetML: |
    <graph><regularPolygon name="a" numVertices="4" vertices="(2,1,3)"/><regularPolygon name="b" numVertices="4" center="(1,1,3)"/></graph>
expect:
    renders:
        a: { vertices: [[2, 1], [1, 2], [0, 1], [1, 0]] }
        b: { vertices: [[2, 1], [1, 2], [0, 1], [1, 0]] }
    diagnostics:
        - { level: warning, marks: 'vertices="(2,1,3)"' }
        - { level: warning, marks: 'center="(1,1,3)"' }
expectedFailures:
    js:
        ref: "#5451, #4072"
        reason: "the document doesn't load"
        fails:
            - "does not load: Error: Cannot read properties of undefined (reading 'evaluate_to_constant')"
```

### regularPolygon.degenerate: placed by one point twice, it is no polygon, with a warning or an info

**Statement.** With two vertices at one place, a regular polygon's side has no direction, so it has
no other vertices: it isn't drawn, and its measures are blanks (VALUES-1.2). It is a warning at
`vertices` when nothing can change it, and an info there when a reader could separate them, or could
set them exactly at one place (DIAGNOSTICS-2.9), as for a line through one point twice
(line.degenerate). What a vertex at the center gives isn't stated.

```yaml case
name: two vertices written at one place make no polygon, with a warning
doenetML: |
    <graph><regularPolygon name="a" vertices="(1,1) (1,1)"/></graph>
    <p name="p">$a.area, $a.perimeter</p>
expect:
    showsOf: [{ name: p, shows: "＿, ＿" }]
    renders: { a: { vertices: [[null, null], [null, null], [null, null]] } }
    diagnostics: [{ level: warning, marks: 'vertices="(1,1) (1,1)"' }]
expectedFailures:
    js:
        ref: "#5449, #5455"
        reason: "the measures are NaN, not blanks, and there is no diagnostic"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "vertices=\"(1,1) (1,1)\""'
    cells:
        ref: "#5449, #5455"
        reason: "the measures are NaN, not blanks, and there is no diagnostic"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "vertices=\"(1,1) (1,1)\""'
```

```yaml case
name: two vertices at one place that a reader can drag apart, and a polygon once they are, with an info that stays
principle: DIAGNOSTICS-2.9
doenetML: |
    <graph><point name="A">(1,1)</point><regularPolygon name="a" numVertices="4" vertices="(1,1) $A"/></graph>
    <p name="p">$a.area</p>
expect:
    showsOf: [{ name: p, shows: ＿ }]
    renders: { a: { vertices: [[null, null], [null, null], [null, null], [null, null]] } }
    diagnostics: [{ level: info, marks: 'vertices="(1,1) $A"' }]
steps:
    - do: drag
      name: A
      to: [3, 1]
      expect:
          showsOf: [{ name: p, shows: "4" }]
          renders: { a: { vertices: [[1, 1], [3, 1], [3, 3], [1, 3]] } }
expectedFailures:
    js:
        ref: "#5449, #5455"
        reason: "the area is NaN, not a blank, and there is no diagnostic"
        fails:
            - "after the load: p shows"
            - 'no info at "vertices=\"(1,1) $A\""'
    cells:
        ref: "#5449, #5455"
        reason: "the area is NaN, not a blank, and there is no diagnostic"
        fails:
            - "after the load: p shows"
            - 'no info at "vertices=\"(1,1) $A\""'
```

```yaml case
name: two vertices on a grid, which a reader can set exactly at one place, have an info at load, and make no polygon there
principle: DIAGNOSTICS-2.9
doenetML: |
    <graph><point name="A">(3,1)<constrainToGrid/></point><regularPolygon name="a" numVertices="4" vertices="(1,1) $A"/></graph>
    <p name="p">$a.area</p>
expect:
    showsOf: [{ name: p, shows: "4" }]
    renders: { a: { vertices: [[1, 1], [3, 1], [3, 3], [1, 3]] } }
    diagnostics: [{ level: info, marks: 'vertices="(1,1) $A"' }]
steps:
    - do: drag
      name: A
      to: [1, 1]
      expect:
          showsOf: [{ name: p, shows: ＿ }]
          renders: { a: { vertices: [[null, null], [null, null], [null, null], [null, null]] } }
expectedFailures:
    js:
        ref: "#5449, #5455"
        reason: "the area is NaN, not a blank, and there is no diagnostic"
        fails:
            - "after step 1 (drag): p shows"
            - 'no info at "vertices=\"(1,1) $A\""'
    cells:
        ref: "#5449, #5455"
        reason: "the area is NaN, not a blank, and there is no diagnostic"
        fails:
            - "after step 1 (drag): p shows"
            - 'no info at "vertices=\"(1,1) $A\""'
```

## Properties

### regularPolygon.properties: its measures, its center and its vertices

**Statement.** A regular polygon's properties (PROPERTIES-1.1) are its measures, however it is written:
`circumRadius` and `radius`, two names for one; `inRadius` and `apothem`, two names for one; `sideLength`,
`perimeter` and `area`; its `center`; and those of every polygon (polygon.properties): `vertices`, an index
reaching one, `numVertices` and `numSides`.

```yaml case
name: the measures of a square, written by its area, and of the default triangle
doenetML: |
    <setup><regularPolygon name="s" numVertices="4" area="16" center="(1,2)"/><regularPolygon name="t"/></setup>
expect:
    references:
        - { ref: $s.sideLength, value: 4 }
        - { ref: $s.perimeter, value: 16 }
        - { ref: $s.inRadius, value: 2 }
        - { ref: $s.apothem, value: 2 }
        - { ref: $s.circumRadius, value: 2.8284271247461903 }
        - { ref: $s.radius, value: 2.8284271247461903 }
        - { ref: $s.center, value: "(1,2)" }
        - { ref: $s.numDimensions, value: 2 }
        - { ref: $t.circumRadius, value: 1 }
        - { ref: $t.inRadius, value: 0.5 }
        - { ref: $t.sideLength, value: 1.7320508075688772 }
        - { ref: $t.perimeter, value: 5.196152422706632 }
        - { ref: $t.area, value: 1.299038105676658 }
        - { ref: "$t.vertices[1]", value: "(1,0)" }
```

```yaml case
name: the measures of a square written by two vertices, and of one written by its center and a vertex
doenetML: |
    <setup><regularPolygon name="v" numVertices="4" vertices="(0,0) (0,-2)"/><regularPolygon name="c" numVertices="4" center="(1,1)" vertices="(-1,1)"/></setup>
expect:
    references:
        - { ref: $v.circumRadius, value: 1.4142135623730951 }
        - { ref: $v.inRadius, value: 1 }
        - { ref: $v.sideLength, value: 2 }
        - { ref: $v.perimeter, value: 8 }
        - { ref: $v.area, value: 4 }
        - { ref: $c.radius, value: 2 }
        - { ref: $c.apothem, value: 1.4142135623730951 }
        - { ref: $c.area, value: 8 }
```

### regularPolygon.change: a measure changed scales it about its center, and a new count keeps what it is written with

**Statement.** A change to one of its measures through the property (an input bound to it) scales a
regular polygon about its center, keeping where its first vertex points, whatever it is written with, and
every other measure follows. A change to how many vertices it has, through `numVertices`, `numSides` or what they
are written from, keeps what places and sizes it: a polygon written with a measure keeps that measure, one
written with its first two vertices keeps them, and any other keeps its center and its first vertex. A
change to its `center`, or a point that extends it, dragged, moves the whole polygon. Each is restored on
a reload (SAVING-2.1). A negative measure typed is refused, and the entry snaps back (INTERACTION-1.1).

```yaml case
name: a negative measure typed for the polygon is refused, and one typed for the value a measure is written from is read as not written
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="n" prefill="3"/>
    <graph><regularPolygon name="a" numSides="4" circumRadius="$n"/><regularPolygon name="b" numSides="4" circumRadius="2"/></graph>
    <mathInput name="cr" bindValueTo="$b.circumRadius"/><mathInput name="pe" bindValueTo="$b.perimeter"/><mathInput name="ar" bindValueTo="$b.area"/>
    <p name="p">$a.circumRadius $b.circumRadius $b.area</p>
expect:
    showsOf: [{ name: p, shows: "3 2 8" }]
    diagnostics: [{ level: info, marks: 'circumRadius="$n"' }]
steps:
    - { do: typeMath, name: n, value: "-5", expect: { showsOf: [{ name: p, shows: "1 2 8" }], renders: { a: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] } } } }
    - { do: typeMath, name: n, value: "4", expect: { showsOf: [{ name: p, shows: "4 2 8" }] } }
    - { do: typeMath, name: cr, value: "-4", expect: { showsOf: [{ name: p, shows: "4 2 8" }, { name: cr, shows: "[2]" }], renders: { b: { vertices: [[2, 0], [0, 2], [-2, 0], [0, -2]] } } } }
    - { do: typeMath, name: pe, value: "-4", expect: { showsOf: [{ name: p, shows: "4 2 8" }] } }
    - { do: typeMath, name: ar, value: "-4", expect: { showsOf: [{ name: p, shows: "4 2 8" }, { name: ar, shows: "[8]" }] } }
expectedFailures:
    js:
        ref: "#5485, #3949"
        reason: "a negative measure is its size, turned, and no info at load where a reader could cause it"
        fails:
            - 'no info at "circumRadius=\"$n\""'
            - "after step 1 (typeMath): p shows"
            - "after step 1 (typeMath): renders a: vertices"
            - "after step 3 (typeMath): p shows"
            - "after step 3 (typeMath): cr shows"
            - "after step 3 (typeMath): renders b: vertices"
            - "after step 4 (typeMath): p shows"
            - "after step 5 (typeMath): p shows"
            - "after step 5 (typeMath): ar shows"
    cells:
        ref: "#5485, #5180"
        reason: "a negative measure is its size, turned, and no info at load where a reader could cause it"
        fails:
            - 'no info at "circumRadius=\"$n\""'
            - "after step 1 (typeMath): p shows"
            - "after step 1 (typeMath): renders a: vertices"
            - "after step 3 (typeMath): p shows"
            - "after step 3 (typeMath): cr shows"
            - "after step 3 (typeMath): renders b: vertices"
            - "after step 4 (typeMath): p shows"
            - "after step 5 (typeMath): p shows"
            - "after step 5 (typeMath): ar shows"
```

```yaml case
name: each measure typed scales the polygon about its center
doenetML: |
    <graph><regularPolygon name="a" numVertices="4" center="(1,1)"/></graph>
    <mathInput name="cr" bindValueTo="$a.circumRadius"/><mathInput name="r" bindValueTo="$a.radius"/><mathInput name="ir" bindValueTo="$a.inRadius"/>
    <mathInput name="ap" bindValueTo="$a.apothem"/><mathInput name="sl" bindValueTo="$a.sideLength"/><mathInput name="pe" bindValueTo="$a.perimeter"/><mathInput name="ar" bindValueTo="$a.area"/>
expect:
    renders: { a: { vertices: [[2, 1], [1, 2], [0, 1], [1, 0]] } }
steps:
    - { do: typeMath, name: cr, value: "2", expect: { renders: { a: { vertices: [[3, 1], [1, 3], [-1, 1], [1, -1]] } }, references: [{ ref: $a.area, value: 8 }] } }
    - { do: typeMath, name: r, value: "3", expect: { renders: { a: { vertices: [[4, 1], [1, 4], [-2, 1], [1, -2]] } }, references: [{ ref: $a.circumRadius, value: 3 }] } }
    - { do: typeMath, name: ir, value: "5", expect: { references: [{ ref: $a.sideLength, value: 10 }, { ref: $a.apothem, value: 5 }] } }
    - { do: typeMath, name: ap, value: "4", expect: { references: [{ ref: $a.sideLength, value: 8 }, { ref: $a.inRadius, value: 4 }] } }
    - { do: typeMath, name: sl, value: "2", expect: { references: [{ ref: $a.perimeter, value: 8 }] } }
    - { do: typeMath, name: pe, value: "4", expect: { references: [{ ref: $a.area, value: 1 }] } }
    - { do: typeMath, name: ar, value: "8", expect: { renders: { a: { vertices: [[3, 1], [1, 3], [-1, 1], [1, -1]] } }, references: [{ ref: $a.center, value: "(1,1)" }] } }
    - { do: reload, expect: { renders: { a: { vertices: [[3, 1], [1, 3], [-1, 1], [1, -1]] } } } }
```

```yaml case
name: a measure typed for a polygon written with two vertices, or a center and a vertex, scales it about its center, moving the points it is written from
doenetML: |
    <graph>
      <point name="A">(1,1)</point><point name="B">(3,1)</point><regularPolygon name="v" numVertices="4" vertices="$A $B"/>
      <point name="C">(-5,0)</point><regularPolygon name="c" numVertices="4" center="$C" vertices="(-3,0)"/>
    </graph>
    <mathInput name="sl" bindValueTo="$v.sideLength"/><mathInput name="ar" bindValueTo="$c.area"/>
expect:
    renders: { v: { vertices: [[1, 1], [3, 1], [3, 3], [1, 3]] } }
steps:
    - do: typeMath
      name: sl
      value: "4"
      expect:
          renders:
              v: { vertices: [[0, 0], [4, 0], [4, 4], [0, 4]] }
              A: { coords: [0, 0] }
              B: { coords: [4, 0] }
    - do: typeMath
      name: ar
      value: "32"
      expect:
          renders:
              c: { vertices: [[-1, 0], [-5, 4], [-9, 0], [-5, -4]] }
              C: { coords: [-5, 0] }
```

```yaml case
name: a new count keeps the measure, the two vertices, or the center and the first vertex it is written with
doenetML: |
    <graph>
      <regularPolygon name="r" numVertices="4" center="(1,1)"/><regularPolygon name="i" numVertices="4" inRadius="3"/><regularPolygon name="s" numVertices="4" sideLength="2"/>
      <regularPolygon name="p" numVertices="4" perimeter="24"/><regularPolygon name="a" numVertices="4" area="16"/>
      <regularPolygon name="v" numVertices="4" vertices="(0,0) (2,0)"/><regularPolygon name="c" numVertices="4" center="(1,1)" vertices="(1,3)"/>
    </graph>
    <mathInput name="nr" bindValueTo="$r.numVertices"/><mathInput name="ni" bindValueTo="$i.numSides"/><mathInput name="ns" bindValueTo="$s.numVertices"/>
    <mathInput name="np" bindValueTo="$p.numSides"/><mathInput name="na" bindValueTo="$a.numVertices"/><mathInput name="nv" bindValueTo="$v.numSides"/><mathInput name="nc" bindValueTo="$c.numVertices"/>
expect:
    references: [{ ref: $r.numSides, value: 4 }]
steps:
    - { do: typeMath, name: nr, value: "6", expect: { renders: { r: { vertices: [[2, 1], [1.5, 1.8660254037844386], [0.5, 1.8660254037844386], [0, 1], [0.5, 0.1339745962155614], [1.5, 0.1339745962155614]] } }, references: [{ ref: $r.circumRadius, value: 1 }] } }
    - { do: typeMath, name: ni, value: "6", expect: { references: [{ ref: $i.inRadius, value: 3 }, { ref: $i.numVertices, value: 6 }] } }
    - { do: typeMath, name: ns, value: "6", expect: { renders: { s: { vertices: [[2, 0], [1, 1.7320508075688772], [-1, 1.7320508075688772], [-2, 0], [-1, -1.7320508075688772], [1, -1.7320508075688772]] } }, references: [{ ref: $s.sideLength, value: 2 }] } }
    - { do: typeMath, name: np, value: "6", expect: { references: [{ ref: $p.perimeter, value: 24 }, { ref: $p.sideLength, value: 4 }] } }
    - { do: typeMath, name: na, value: "3", expect: { references: [{ ref: $a.area, value: 16 }, { ref: $a.numSides, value: 3 }] } }
    - { do: typeMath, name: nv, value: "3", expect: { renders: { v: { vertices: [[0, 0], [2, 0], [1, 1.7320508075688772]] } } } }
    - { do: typeMath, name: nc, value: "3", expect: { renders: { c: { vertices: [[1, 3], [-0.7320508075688772, 0], [2.732050807568877, 0]] } }, references: [{ ref: $c.center, value: "(1,1)" }] } }
    - do: reload
      expect:
          renders: { v: { vertices: [[0, 0], [2, 0], [1, 1.7320508075688772]] } }
          references: [{ ref: $i.numVertices, value: 6 }, { ref: $a.numSides, value: 3 }, { ref: $a.area, value: 16 }]
```

## Dragging

### regularPolygon.drag: a reader drags it whole, or by a vertex, which turns and scales it about its center

**Statement.** Dragged by a side (or by its inside, when filled), the whole polygon moves, keeping its
size and its direction (INTERACTION-1.4). Dragged by a vertex, it turns and scales about its center, which
stays, until that vertex is where it is dropped, whatever the polygon is written with: every measure
follows, and it is still a regular polygon. A vertex or a center changed through a reference to it (a point
that extends it, dragged, an input bound to it) does the same as a drag of that vertex or of the whole. Where
a drag lands is what every change does (INTERACTION-1.2): the points and the measure it is written from take
it. A whole polygon one of whose points is constrained moves rigidly by where that point lands, and one with
a point that can't move stays where it was. Which parts a reader may drag: `draggable` holds the whole and
`verticesDraggable` its vertices, `verticesDraggable` being `draggable` unless written (INHERITANCE-1.3).
A reload restores it where the drag left it (SAVING-2.1). What a vertex dropped on the center gives isn't stated.

```yaml case
name: dragged by its first vertex, then whole, whatever it is written with, and restored after a reload
doenetML: |
    <graph>
      <regularPolygon name="n" numVertices="4"/><regularPolygon name="s" numVertices="4" area="8" center="(1,1)"/>
      <regularPolygon name="v" numVertices="4" vertices="(0,0) (2,0)"/><regularPolygon name="c" numVertices="4" center="(1,1)" vertices="(3,1)"/>
    </graph>
expect:
    renders: { n: { movable: true, vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] } }
steps:
    - { do: drag, name: n, part: 1, to: [0, 2], expect: { renders: { n: { vertices: [[0, 2], [-2, 0], [0, -2], [2, 0]] } }, references: [{ ref: $n.circumRadius, value: 2 }] } }
    - { do: drag, name: s, part: 1, to: [2, 2], expect: { renders: { s: { vertices: [[2, 2], [0, 2], [0, 0], [2, 0]] } }, references: [{ ref: $s.area, value: 4 }] } }
    - { do: drag, name: v, part: 1, to: [-1, -1], expect: { renders: { v: { vertices: [[-1, -1], [3, -1], [3, 3], [-1, 3]] } } } }
    - { do: drag, name: c, part: 1, to: [1, 0], expect: { renders: { c: { vertices: [[1, 0], [2, 1], [1, 2], [0, 1]] } } } }
    - { do: drag, name: n, to: [[1, 3], [-1, 1], [1, -1], [3, 1]], expect: { renders: { n: { vertices: [[1, 3], [-1, 1], [1, -1], [3, 1]] } } } }
    - { do: drag, name: s, to: [[5, 1], [3, 1], [3, -1], [5, -1]], expect: { renders: { s: { vertices: [[5, 1], [3, 1], [3, -1], [5, -1]] } }, references: [{ ref: $s.center, value: "(4,0)" }] } }
    - { do: drag, name: v, to: [[0, 0], [4, 0], [4, 4], [0, 4]], expect: { renders: { v: { vertices: [[0, 0], [4, 0], [4, 4], [0, 4]] } } } }
    - { do: drag, name: c, to: [[2, 0], [3, 1], [2, 2], [1, 1]], expect: { renders: { c: { vertices: [[2, 0], [3, 1], [2, 2], [1, 1]] } } } }
    - do: reload
      expect:
          renders:
              n: { vertices: [[1, 3], [-1, 1], [1, -1], [3, 1]] }
              s: { vertices: [[5, 1], [3, 1], [3, -1], [5, -1]] }
              v: { vertices: [[0, 0], [4, 0], [4, 4], [0, 4]] }
              c: { vertices: [[2, 0], [3, 1], [2, 2], [1, 1]] }
```

```yaml case
name: a point extending the center moves the whole polygon, again and again, keeping its size
doenetML: |
    <graph><regularPolygon name="a" numVertices="4"/><regularPolygon name="v" numVertices="4" vertices="(0,0) (2,0)"/></graph>
    <graph><point name="A" extend="$a.center"/><point name="V" extend="$v.center"/></graph>
expect:
    renders: { V: { coords: [1, 1] } }
steps:
    - { do: drag, name: A, to: [3, 2], expect: { renders: { a: { vertices: [[4, 2], [3, 3], [2, 2], [3, 1]] } } } }
    - { do: drag, name: V, to: [5, 5], expect: { renders: { v: { vertices: [[4, 4], [6, 4], [6, 6], [4, 6]] } } } }
    - { do: drag, name: V, to: [4, 5], expect: { renders: { v: { vertices: [[3, 4], [5, 4], [5, 6], [3, 6]] } }, references: [{ ref: $v.center, value: "(4,5)" }, { ref: $v.sideLength, value: 2 }] } }
    - do: reload
      expect:
          renders:
              a: { vertices: [[4, 2], [3, 3], [2, 2], [3, 1]] }
              v: { vertices: [[3, 4], [5, 4], [5, 6], [3, 6]] }
```

```yaml case
name: a point extending any vertex, dragged, turns and scales the polygon about its center
principle: REFERENCES-1.4
doenetML: |
    <graph><regularPolygon name="a" numVertices="4"/><regularPolygon name="v" numVertices="4" vertices="(0,0) (2,0)"/></graph>
    <graph><point name="A1" extend="$a.vertices[1]"/><point name="A2" extend="$a.vertices[2]"/><point name="V3" extend="$v.vertices[3]"/></graph>
expect:
    renders: { A2: { coords: [0, 1] }, V3: { coords: [2, 2] } }
steps:
    - { do: drag, name: A1, to: [2, 0], expect: { renders: { a: { vertices: [[2, 0], [0, 2], [-2, 0], [0, -2]] }, A2: { coords: [0, 2] } } } }
    - { do: drag, name: A2, to: [3, 0], expect: { renders: { a: { vertices: [[0, -3], [3, 0], [0, 3], [-3, 0]] } } } }
    - { do: drag, name: V3, to: [3, 3], expect: { renders: { v: { vertices: [[-1, -1], [3, -1], [3, 3], [-1, 3]] } } } }
expectedFailures:
    cells:
        ref: "#5450"
        reason: "the points don't move"
        fails:
            - "after step 1 (drag): renders a: vertices"
            - "after step 1 (drag): renders A2: coords"
            - "after step 2 (drag): renders a: vertices"
            - "after step 3 (drag): renders v: vertices"
```

```yaml case
name: a vertex typed through an input bound to it turns and scales the polygon about its center
doenetML: |
    <graph><regularPolygon name="a" numVertices="4"/></graph><mathInput name="mi" bindValueTo="$a.vertices[2]"/>
expect:
    renders: { a: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] } }
steps:
    - { do: typeMath, name: mi, value: "(3,0)", expect: { renders: { a: { vertices: [[0, -3], [3, 0], [0, 3], [-3, 0]] } } } }
```

```yaml case
name: a center typed through an input bound to it moves the whole polygon
doenetML: |
    <graph><regularPolygon name="a" numVertices="4"/></graph><mathInput name="mi" bindValueTo="$a.center"/>
expect:
    renders: { a: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] } }
steps:
    - { do: typeMath, name: mi, value: "(3,2)", expect: { renders: { a: { vertices: [[4, 2], [3, 3], [2, 2], [3, 1]] } } } }
```

```yaml case
name: an extend of it, in another graph and in that graph's extend, dragged by a vertex and whole, drags it
principle: REFERENCES-1.4
doenetML: |
    <graph><regularPolygon name="a" numVertices="4"/></graph>
    <graph name="g3"><regularPolygon name="b" extend="$a"/></graph>
    <graph name="g4" extend="$g3"/>
expect:
    renders: { g4.b: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] } }
steps:
    - do: drag
      name: g3.b
      part: 1
      to: [0, 2]
      expect:
          renders:
              a: { vertices: [[0, 2], [-2, 0], [0, -2], [2, 0]] }
              g4.b: { vertices: [[0, 2], [-2, 0], [0, -2], [2, 0]] }
    - do: drag
      name: g4.b
      to: [[1, 3], [-1, 1], [1, -1], [3, 1]]
      expect:
          renders:
              a: { vertices: [[1, 3], [-1, 1], [1, -1], [3, 1]] }
              g3.b: { vertices: [[1, 3], [-1, 1], [1, -1], [3, 1]] }
    - do: drag
      name: g4.b
      part: 1
      to: [1, 2]
      expect: { renders: { a: { vertices: [[1, 2], [0, 1], [1, 0], [2, 1]] } } }
```

```yaml case
name: a drag goes back to the center and the measure it is written from
principle: INTERACTION-1.2
doenetML: |
    <mathInput name="r" prefill="2"/>
    <graph><point name="C">(1,1)</point><regularPolygon name="a" numVertices="4" center="$C" circumRadius="$r"/></graph>
expect:
    renders: { a: { vertices: [[3, 1], [1, 3], [-1, 1], [1, -1]] } }
    diagnostics:
        - { level: info, marks: 'circumRadius="$r"' }
steps:
    - { do: drag, name: a, part: 1, to: [6, 1], expect: { shows: "[5] [graph]", renders: { a: { vertices: [[6, 1], [1, 6], [-4, 1], [1, -4]] }, C: { coords: [1, 1] } } } }
    - { do: drag, name: a, to: [[7, 2], [2, 7], [-3, 2], [2, -3]], expect: { shows: "[5] [graph]", renders: { C: { coords: [2, 2] } } } }
    - { do: drag, name: a, part: 1, to: [2, 3], expect: { shows: "[1] [graph]", renders: { a: { vertices: [[2, 3], [1, 2], [2, 1], [3, 2]] } } } }
    - { do: typeMath, name: r, value: "3", expect: { renders: { a: { vertices: [[2, 5], [-1, 2], [2, -1], [5, 2]] } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "circumRadius=\"$r\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "circumRadius=\"$r\""'
```

```yaml case
name: a whole drag moves the points it is written from, and one of them held to a grid moves the whole polygon by where it lands
doenetML: |
    <graph>
      <point name="P">(1,3)<constrainToGrid dx="3" dy="2"/></point><point name="Q">(6,5)</point><point name="S">(1,3)</point><point name="T">(6,5.4)<constrainToGrid dx="3" dy="2"/></point>
    </graph>
    <graph><regularPolygon name="a" numSides="4" vertices="$P $Q"/></graph>
    <graph><regularPolygon name="b" numSides="4" vertices="$Q $P"/></graph>
    <graph><regularPolygon name="c" numSides="4" vertices="$P" center="$Q"/></graph>
    <graph><regularPolygon name="d" numSides="4" vertices="$S" center="$T"/></graph>
expect:
    renders:
        a: { vertices: [[0, 4], [6, 5], [5, 11], [-1, 10]] }
        b: { vertices: [[6, 5], [0, 4], [1, -2], [7, -1]] }
        c: { vertices: [[0, 4], [7, -1], [12, 6], [5, 11]] }
        d: { vertices: [[1, 3], [9, 1], [11, 9], [3, 11]] }
steps:
    - do: drag
      name: a
      to: [[-7, -0.6], [-1, 0.4], [-2, 6.4], [-8, 5.4]]
      expect:
          renders:
              a: { vertices: [[-6, 0], [0, 1], [-1, 7], [-7, 6]] }
              P: { coords: [-6, 0] }
              Q: { coords: [0, 1] }
    - do: drag
      name: b
      to: [[-0.8, 5.5], [-6.8, 4.5], [-5.8, -1.5], [0.2, -0.5]]
      expect: { renders: { b: { vertices: [[0, 5], [-6, 4], [-5, -2], [1, -1]] } } }
    - do: drag
      name: c
      to: [[-3.4, 0.3], [3.6, -4.7], [8.6, 2.3], [1.6, 7.3]]
      expect: { renders: { c: { vertices: [[-3, 0], [4, -5], [9, 2], [2, 7]] } } }
    - do: drag
      name: d
      to: [[-6, -1.6], [2, -3.6], [4, 4.4], [-4, 6.4]]
      expect: { renders: { d: { vertices: [[-5, -1], [3, -3], [5, 5], [-3, 7]] }, T: { coords: [0, 2] } } }
```

```yaml case
name: one with a point that can't move stays where it was, whole, and can still be dragged by a vertex
doenetML: |
    <graph><point name="A" fixed>(0,0)</point><regularPolygon name="a" numVertices="4" center="$A" circumRadius="2"/></graph>
expect:
    renders: { a: { vertices: [[2, 0], [0, 2], [-2, 0], [0, -2]] } }
steps:
    - { do: drag, name: a, to: [[3, 1], [1, 3], [-1, 1], [1, -1]], expect: { renders: { a: { vertices: [[2, 0], [0, 2], [-2, 0], [0, -2]] } } } }
    - { do: drag, name: a, part: 1, to: [0, 3], expect: { renders: { a: { vertices: [[0, 3], [-3, 0], [0, -3], [3, 0]] } } } }
```

```yaml case
name: draggable and verticesDraggable hold the whole and the vertices, as inputs say
principle: INHERITANCE-1.3
doenetML: |
    <graph><regularPolygon name="a" numSides="4" vertices="(0,0) (2,0)" draggable="$d" verticesDraggable="$v"/></graph>
    <booleanInput name="d"/><booleanInput name="v"/>
expect:
    renders: { a: { movable: false, vertices: [[0, 0], [2, 0], [2, 2], [0, 2]] } }
steps:
    - { do: drag, name: a, part: 1, to: [1, -1], expect: { renders: { a: { vertices: [[0, 0], [2, 0], [2, 2], [0, 2]] } } } }
    - { do: drag, name: a, to: [[1, 1], [3, 1], [3, 3], [1, 3]], expect: { renders: { a: { vertices: [[0, 0], [2, 0], [2, 2], [0, 2]] } } } }
    - { do: setBoolean, name: v, value: true, expect: { references: [{ ref: $a.verticesDraggable, value: true }, { ref: $a.draggable, value: false }] } }
    - { do: drag, name: a, to: [[1, 1], [3, 1], [3, 3], [1, 3]], expect: { renders: { a: { vertices: [[0, 0], [2, 0], [2, 2], [0, 2]] } } } }
    - { do: drag, name: a, part: 1, to: [1, -1], expect: { renders: { a: { vertices: [[1, -1], [3, 1], [1, 3], [-1, 1]] } } } }
    - { do: setBoolean, name: d, value: true, expect: { renders: { a: { movable: true } } } }
    - { do: drag, name: a, part: 1, to: [0, 0], expect: { renders: { a: { vertices: [[0, 0], [2, 0], [2, 2], [0, 2]] } } } }
    - { do: drag, name: a, to: [[1, 1], [3, 1], [3, 3], [1, 3]], expect: { renders: { a: { vertices: [[1, 1], [3, 1], [3, 3], [1, 3]] } } } }
    - { do: setBoolean, name: v, value: false, expect: { references: [{ ref: $a.verticesDraggable, value: false }] } }
    - { do: drag, name: a, part: 1, to: [0, 0], expect: { renders: { a: { vertices: [[1, 1], [3, 1], [3, 3], [1, 3]] } } } }
    - { do: drag, name: a, to: [[2, 0], [4, 0], [4, 2], [2, 2]], expect: { renders: { a: { vertices: [[2, 0], [4, 0], [4, 2], [2, 2]] } } } }
```

```yaml case
name: verticesDraggable is as draggable is unless written
principle: INHERITANCE-1.3
doenetML: |
    <graph><regularPolygon name="a" numVertices="4" draggable="false"/><regularPolygon name="b" numVertices="4"/></graph>
expect:
    references: [{ ref: $a.verticesDraggable, value: false }, { ref: $b.verticesDraggable, value: true }]
steps:
    - { do: drag, name: a, part: 1, to: [2, 0], expect: { renders: { a: { vertices: [[1, 0], [0, 1], [-1, 0], [0, -1]] } } } }
    - { do: drag, name: b, part: 1, to: [2, 0], expect: { renders: { b: { vertices: [[2, 0], [0, 2], [-2, 0], [0, -2]] } } } }
```

## Drawing

### regularPolygon.drawn: filled and labeled as a polygon is

**Statement.** A regular polygon is filled as a polygon is (polygon.filled), and labeled as a polygon is
(polygon.label). Outside a graph it draws nothing, and its properties can still be read
(polygon.vertices).

```yaml case
name: filled, labeled, and its style in words
doenetML: |
    <graph><regularPolygon name="a" numVertices="4" filled labelIsName/><regularPolygon name="b" numVertices="4" styleNumber="2"><label>sq</label></regularPolygon></graph>
    <p name="p">$a.styleDescription, $b.styleDescription</p>
expect:
    showsOf: [{ name: p, shows: "filled blue with thick border, red" }]
    renders:
        a: { filled: true, label: a }
        b: { filled: false, label: sq }
```

```yaml case
name: outside a graph it draws nothing, with a warning at one in a paragraph, and its properties are read
doenetML: |
    <regularPolygon name="a" numVertices="4"/>
    <p>x <regularPolygon numVertices="4"/> $a.area</p>
expect:
    shows: x 2
    diagnostics:
        - { level: warning, marks: '<regularPolygon numVertices="4"/>' }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the whole paragraph"
        fails:
            - 'after the load: no warning at "<regularPolygon numVertices=\"4\"/>"'
            - 'after the load: unexpected warning doenet-w0107 at "<p>x <regularPolygon numVertices=\"4\"/> $a.area</p>"'
    cells:
        ref: "#4061"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<regularPolygon numVertices=\"4\"/>"'
```
