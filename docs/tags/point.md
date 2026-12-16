# `<point>`

What a `<point>` does: where its coordinates come from, what its properties give, how a reader
drags it, and what holds it in place. This is a tag spec ([README](README.md)): each statement has
an id from what it says, `point.coordinates`, and under it the cases that check it, run on the
JavaScript core and the cells core. The statements are grouped under headings that carry no id. What
every graphical object shares (`fixed`, `fixLocation`, `draggable`, a drag passing back through
what the point is written from) is stated by the principles, INHERITANCE and INTERACTION; a
statement here names the principle and checks only what is particular to a point.

A result reads as the principle cases do: `shows` is what the document shows, a point outside a
graph showing its coordinates, `(1, 2)`, and a graph the kinds it draws, `[graph: point]` (or
`[graph]`, when a case doesn't check them); `renders` is what a point in a graph is drawn as (its
coordinates, label, style, and whether a reader can drag it); a reference check is what `$ref`
shows, or its exact `value`, written at the end of the document (or inside `at`) without
changing it.

## Coordinates

### point.coordinates: a point's coordinates are one value, a tuple or a vector in brackets, written as its content or in `coords`

**Statement.** A point's coordinates are one value, a tuple or a vector in brackets, written as
its content or in `coords`. `<point>(1, 2)</point>` is the point (1, 2), and `(1, 2, 3)` a point of
three dimensions. The content may be any math whose value is a tuple or a vector: arithmetic on
points and tuples, a `<vector>`, a reference to a point or a math. A vector in angle brackets,
`⟨5,6⟩`, gives the coordinates 5 and 6. A single value is a point of one dimension. A point with no
coordinates is the origin, (0, 0). A comma outside brackets, as in `<point>1, 2</point>` or
`coords="1, 2"`, is an error at the point. An array in square brackets, `[5,6]`, isn't
coordinates: it gives a blank coordinate, with a warning at the point suggesting `(5,6)`
(VALUES-2.6).

```yaml case
name: a tuple as content
doenetML: <point name="P">(1,2)</point>
expect:
    shows: "(1,2)"
```

```yaml case
name: three coordinates
doenetML: <point name="P">(1,2,3)</point>
expect:
    shows: "(1,2,3)"
    references:
        - { ref: $P.numDimensions, value: 3 }
        - { ref: $P.z, value: 3 }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point has two coordinates: three are refused"
        fails:
            - "after the load: shows"
            - "after the load: $P.numDimensions is"
            - "after the load: $P.z is"
            - 'after the load: unexpected error cells-bad-math at "<point name=\"P\">(1,2,3)</point>"'
```

```yaml case
name: no coordinates is the origin
doenetML: <point name="P"/>
expect:
    shows: "(0,0)"
```

```yaml case
name: one value is a point of one dimension
doenetML: <point name="P">1</point>
expect:
    shows: "1"
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point has two coordinates: one is an error, cells-bad-math"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-bad-math at "<point name=\"P\">1</point>"'
```

```yaml case
name: arithmetic on tuples and points
doenetML: |
    <math name="m" fixed>(6,3)</math>
    <point name="P">(3,4) + 2(1,-1)</point>
    <point name="Q">2$m - 3$P</point>
expect:
    shows: "(6,3) (5,2) (-3,0)"
```

```yaml case
name: a vector, a reference to a point, a reference to a math
doenetML: |
    <math name="m">(4,5)</math>
    <point name="A"><vector>(1,2)</vector></point>
    <point name="B">$A</point>
    <point name="C">$m</point>
expect:
    shows: "(4,5) (1,2) (1,2) (4,5)"
```

```yaml case
name: the midpoint of two points
doenetML: |
    <point name="P">(1,2)</point><point name="Q">(3,-4)</point>
    <point name="M">($P+$Q)/2</point>
expect:
    shows: "(1,2) (3,-4) (2,-1)"
```

```yaml case
name: a reference to another point's coordinates
doenetML: |
    <point name="P1">(5,6)</point>
    <point name="P2">(1, $P1.y)</point>
expect:
    shows: "(5,6) (1,6)"
```

```yaml case
name: a matrix times a point
doenetML: |
    <matrix name="A"><row>3 -1</row><row>1 2</row></matrix>
    <point name="P">(1,2)</point>
    <point name="Q">$A$P</point>
expect:
    references:
        - { ref: $Q, value: "(1,5)" }
expectedFailures:
    cells:
        ref: "#3326"
        reason: "a matrix times a point is (NaN, NaN)"
        fails:
            - "after the load: $Q is"
```

```yaml case
name: a comma outside brackets is an error
doenetML: <point name="P">1, 2</point>
expect:
    diagnostics:
        - { level: error, marks: '<point name="P">1, 2</point>', code: doenet-e0098 }
```

```yaml case
name: an array gives a blank coordinate, with a warning
doenetML: <point name="P">[5,6]</point>
expect:
    shows: "＿"
    diagnostics:
        - { level: warning, marks: '<point name="P">[5,6]</point>', quotes: ["(5, 6)"] }
expectedFailures:
    cells:
        ref: "#3327"
        reason: "the array is read as the coordinates (5, 6), with no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<point name=\"P\">[5,6]</point>"'
```

```yaml case
name: a vector in angle brackets gives its coordinates
doenetML: <point name="P">⟨5,6⟩</point>
expect:
    shows: "(5,6)"
```

### point.attributes: `coords`, `xs`, `x`, `y` and `z` give its coordinates as attributes

**Statement.** `coords="(1, 2)"` gives the whole location as one value, as the content does, and
`xs="1 2"` gives it as a list of coordinates. `x`, `y` and `z` give one coordinate each. A
coordinate nothing gives is 0: `<point x="1"/>` is (1, 0), and `<point z="7" xs="1"/>` is
(1, 0, 7).

```yaml case
name: coords, xs, and x and y
doenetML: |
    <point name="A" coords="(3,4)"/>
    <point name="B" xs="5 6"/>
    <point name="C" x="7" y="8"/>
expect:
    shows: "(3,4) (5,6) (7,8)"
```

```yaml case
name: x alone is a point of two dimensions
doenetML: <point name="A" x="1"/>
expect:
    shows: "(1,0)"
```

```yaml case
name: xs or coords of one value is a point of one dimension
doenetML: |
    <point name="B" xs="1"/>
    <point name="C" coords="1"/>
expect:
    shows: "1 1"
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point has two coordinates: one is an error"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<point name=\"B\" xs=\"1\"/>"'
            - 'after the load: unexpected error cells-bad-math at "<point name=\"C\" coords=\"1\"/>"'
```

```yaml case
name: z after a shorter xs leaves the coordinates between at 0
doenetML: <point name="A" z="7" xs="1"/>
expect:
    shows: "(1,0,7)"
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point has two coordinates: z is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<point name=\"A\" z=\"7\" xs=\"1\"/>"'
```

```yaml case
name: coordinates from another point's properties
doenetML: |
    <point name="A">(1,2)</point>
    <point name="P" x="$A.y" y="$A.x"/>
expect:
    shows: "(1,2) (2,1)"
```

### point.attribute-order: `x`, `y` and `z` come first, then `coords` or `xs`, then the content

**Statement.** Each coordinate is taken from `x`, `y` or `z` first, then from `coords` or `xs`, then
from the point's content: `<point x="3">(5,6)</point>` is (3, 6), and `<point xs="2 3" x="5"/>`
is (5, 3). Content that the attributes override entirely, as in `<point x="3" y="4">(5,6)</point>`
or `<point coords="(3,4)">(5,6)</point>`, isn't used, and gives a warning at the point
(VALUES-2.6).

```yaml case
name: x overrides the content's first coordinate
doenetML: <point name="P" x="3">(5,6)</point>
expect:
    shows: "(3,6)"
```

```yaml case
name: x overrides xs's first coordinate, y coords's second
doenetML: |
    <point name="P" xs="2 3" x="5"/>
    <point name="Q" coords="(1,2)" y="5"/>
expect:
    shows: "(5,3) (1,5)"
```

```yaml case
name: content x and y override entirely isn't used, with a warning
doenetML: <point name="P" x="3" y="4">(5,6)</point>
expect:
    shows: "(3,4)"
    diagnostics:
        - { level: warning, marks: '<point name="P" x="3" y="4">(5,6)</point>', code: doenet-w0202 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "no warning for the content not used"
        fails:
            - 'after the load: no warning at "<point name=\"P\" x=\"3\"'
```

```yaml case
name: content coords overrides isn't used, with a warning
doenetML: <point name="P" coords="(3,4)">(5,6)</point>
expect:
    shows: "(3,4)"
    diagnostics:
        - { level: warning, marks: '<point name="P" coords="(3,4)">(5,6)</point>', code: doenet-w0202 }
expectedFailures:
    cells:
        ref: "#3163"
        reason: "no warning for the content not used"
        fails:
            - 'after the load: no warning at "<point name=\"P\" coords=\"(3,4)\">(5,6'
```

### point.properties: its coordinates are its properties, and an index selects one

**Statement.** `$P.x`, `$P.y` and `$P.z` are its coordinates; `$P.xs` is the list of them,
`$P.coords` the point's value, and `$P.numDimensions` how many it has. An index selects a
coordinate: `$P[2]` and `$P.xs[2]` are its second. A coordinate's value is exact: a display
setting rounds what it shows, not what it is.

The names `$P.x1`, `$P.x2`, `$P.x3` are not part of this statement: entry names like these are
proposed for retirement in favor of the index form (#3284).

```yaml case
name: the coordinates as properties
doenetML: <point name="P">(2,3)</point>
expect:
    references:
        - { ref: $P.x, value: 2 }
        - { ref: $P.y, value: 3 }
        - { ref: $P.coords, value: "(2,3)" }
        - { ref: $P, value: "(2,3)" }
```

```yaml case
name: the third coordinate of a point of three dimensions
doenetML: <point name="P">(1,2,3)</point>
expect:
    references:
        - { ref: $P.z, value: 3 }
        - { ref: "$P[3]", value: 3 }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point has two coordinates: three are refused"
        fails:
            - "after the load: $P.z is"
            - "after the load: $P[3] is"
            - 'after the load: unexpected error cells-bad-math at "<point name=\"P\">(1,2,3)</point>"'
```

```yaml case
name: xs is the list of its coordinates
doenetML: |
    <point name="P">(2,3)</point>
    <p name="xs">$P.xs</p>
expect:
    shows: "(2,3) 2, 3"
    showsOf:
        - { name: xs, shows: "2, 3" }
    references:
        - { ref: "$P.xs[1]", value: 2 }
        - { ref: "$P.xs[2]", value: 3 }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point has no xs property: an error box"
        fails:
            - "after the load: shows"
            - "after the load: xs shows"
            - "after the load: $P.xs[1] is"
            - "after the load: $P.xs[2] is"
            - 'after the load: unexpected error cells-unknown-prop at "$P.xs"'
```

```yaml case
name: numDimensions counts its coordinates
doenetML: |
    <point name="P">(2,3)</point>
    <point name="Q" x="1"/>
expect:
    references:
        - { ref: $P.numDimensions, value: 2 }
        - { ref: $Q.numDimensions, value: 2 }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point has no numDimensions property: an error box"
        fails:
            - "after the load: $P.numDimensions is"
            - "after the load: $Q.numDimensions is"
```

```yaml case
name: numDimensions of points of one and three dimensions
doenetML: |
    <point name="A">1</point>
    <point name="B" xs="1"/>
    <point name="C">(1,2,3)</point>
expect:
    references:
        - { ref: $A.numDimensions, value: 1 }
        - { ref: $B.numDimensions, value: 1 }
        - { ref: $C.numDimensions, value: 3 }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point has two coordinates, and no numDimensions property"
        fails:
            - "after the load: $A.numDimensions is"
            - "after the load: $B.numDimensions is"
            - "after the load: $C.numDimensions is"
            - 'after the load: unexpected error cells-bad-math at "<point name=\"A\">1</point>"'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"B\" xs=\"1\"/>"'
            - 'after the load: unexpected error cells-bad-math at "<point name=\"C\">(1,2,3)</point>"'
```

```yaml case
name: an index selects a coordinate
doenetML: <point name="P">(2,3)</point>
expect:
    references:
        - { ref: "$P[1]", value: 2 }
        - { ref: "$P[2]", value: 3 }
```

```yaml case
name: a coordinate's value isn't rounded as it is shown
doenetML: <point name="P" displayDigits="2">(32.252609, 0.0672854)</point>
expect:
    shows: "(32,0.067)"
    references:
        - { ref: $P.x, value: 32.252609 }
        - { ref: $P.y, value: 0.0672854 }
```

## Dragging

### point.drag: a reader drags a point; the drag lands where the point's coordinates come from

**Statement.** A point in a graph can be dragged. A drag asks for new coordinates, and each
coordinate passes the change back to what it is written from (INTERACTION-1.2): a number written
in it, an attribute, a reference to another value. A coordinate that is a formula is changed
through it where the formula runs backward (INTERACTION-1.3).

```yaml case
name: a dragged point is where it is dropped
doenetML: <graph><point name="P">(1,2)</point></graph>
expect:
    shows: "[graph: point]"
    references:
        - { ref: $P, value: "(1,2)" }
    renders:
        P: { coords: [1, 2] }
steps:
    - do: drag
      name: P
      to: [3, -4]
      expect:
          references:
              - { ref: $P.x, value: 3 }
              - { ref: $P.y, value: -4 }
          renders:
              P: { coords: [3, -4], movable: true }
```

```yaml case
name: coordinates from attributes are dragged
principle: INTERACTION-1.2
doenetML: |
    <graph><point name="A" coords="(1,2)"/><point name="B" xs="3 4"/><point name="C" x="5" y="6"/></graph>
    <p>$A $B $C</p>
expect:
    shows: "[graph: point, point, point] (1,2) (3,4) (5,6)"
steps:
    - do: drag
      name: A
      to: [-1, -2]
      expect: { shows: "[graph: point, point, point] (-1,-2) (3,4) (5,6)" }
    - do: drag
      name: B
      to: [-3, -4]
      expect: { shows: "[graph] (-1,-2) (-3,-4) (5,6)" }
    - do: drag
      name: C
      to: [-5, -6]
      expect: { shows: "[graph] (-1,-2) (-3,-4) (-5,-6)" }
```

```yaml case
name: a drag moves the point the coordinates come from
principle: INTERACTION-1.2
doenetML: |
    <graph><point name="A">(1,2)</point><point name="P" x="$A.y" y="$A.x"/></graph>
    <p>$A $P</p>
expect:
    shows: "[graph] (1,2) (2,1)"
steps:
    - do: drag
      name: P
      to: [5, 6]
      expect: { shows: "[graph] (6,5) (5,6)" }
```

```yaml case
name: a coordinate copied from another point
principle: INTERACTION-1.2
doenetML: |
    <graph><point name="P1">(5,6)</point><point name="P2">(1, $P1.y)</point></graph>
    <p>$P1 $P2</p>
expect:
    shows: "[graph] (5,6) (1,6)"
steps:
    - do: drag
      name: P1
      to: [-1, -7]
      expect: { shows: "[graph] (-1,-7) (1,-7)" }
    - do: drag
      name: P2
      to: [9, 8]
      expect: { shows: "[graph] (-1,8) (9,8)" }
```

```yaml case
name: a coordinate that is a formula of the other follows it
principle: INTERACTION-2.2
doenetML: <graph><point name="P">($y^2/10, <math name="y">1</math>)</point></graph>
expect:
    references:
        - { ref: $P.x, value: 0.1 }
steps:
    - do: drag
      name: P
      to: [-9, 6]
      expect:
          references:
              - { ref: $P.x, value: 3.6 }
              - { ref: $P.y, value: 6 }
expectedFailures:
    cells:
        ref: "#3178"
        reason: "an info at the point, at the load and at the drag: the request on x meets no inverse"
        fails:
            - 'after the load: unexpected info cells-request-meets-no-inverse at "<point name=\"P\">($y^2/10, <math'
            - 'after step 1 (drag): unexpected info cells-request-meets-no-inverse at "<point name=\"P\">($y^2/10, <math'
```

```yaml case
name: a coordinate that is a formula runs backward
principle: INTERACTION-1.3
doenetML: |
    <math name="d">5</math>
    <graph><point name="P">($d, 3-$d)</point></graph>
expect:
    shows: "5 [graph]"
steps:
    - do: drag
      name: P
      to: [2, 1]
      expect: { shows: "2 [graph]" }
```

```yaml case
name: a point of vector arithmetic drags through it
principle: INTERACTION-1.3
doenetML: |
    <math name="m" fixed>(6,3)</math>
    <graph><point name="P">(3,4) + 2(1,-1)</point><point name="Q">2$m - 3$P</point></graph>
    <p>$P $Q</p>
expect:
    shows: "(6,3) [graph] (5,2) (-3,0)"
steps:
    - do: drag
      name: P
      to: [1, 4]
      expect: { shows: "(6,3) [graph] (1,4) (9,-6)" }
    - do: drag
      name: Q
      to: [-9, 9]
      expect: { shows: "(6,3) [graph] (7,-1) (-9,9)" }
```

### point.drag-keeps-dimension: a drag never changes a point's dimension, and keeps a coordinate it doesn't move

**Statement.** A drag gives a point new values of the coordinates it moves in, and keeps the
others: a point of three dimensions dragged in a graph keeps its `z` (INTERACTION-1.6).

```yaml case
name: z is kept by a drag
doenetML: |
    <graph><point name="A" z="7" xs="1"/><point name="B" z="7">(1)</point></graph>
    <p>$A $B</p>
expect:
    shows: "[graph] (1,0,7) (1,0,7)"
steps:
    - do: drag
      name: A
      to: [-1, -2]
      expect: { shows: "[graph] (-1,-2,7) (1,0,7)" }
    - do: drag
      name: B
      to: [-1, -2]
      expect: { shows: "[graph] (-1,-2,7) (-1,-2,7)" }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a point has two coordinates: z is refused"
        fails:
            - "after the load: shows"
            - 'after the load: unexpected error cells-unsupported at "<point name=\"A\" z=\"7\" xs=\"1\"/>"'
            - 'after the load: unexpected error cells-bad-math at "<point name=\"B\" z=\"7\">(1)</point>"'
            - "after step 1 (drag): Error: no drag for a <_error>"
```

### point.drag-saved: a dragged point is saved where it was dragged, constraints included

**Statement.** A reload restores a dragged point where the drag left it, after its constraints
(SAVING-2.1).

```yaml case
name: a point constrained to a function, dragged, then reloaded
principle: SAVING-2.1
doenetML: |
    <graph>
      <function name="f">-0.25*x^3+1.5*x+1</function>
      <point name="P"><constrainTo>$f</constrainTo></point>
    </graph>
expect:
    references:
        - { ref: $P.x, value: 0 }
        - { ref: $P.y, value: 1 }
steps:
    - do: drag
      name: P
      to: [1.7, 0.4]
      expect:
          references:
              - { ref: $P.x, value: 1.7 }
              - { ref: $P.y, value: 2.32175 }
    - do: reload
      expect:
          references:
              - { ref: $P.x, value: 1.7 }
              - { ref: $P.y, value: 2.32175 }
```

### point.drag-constrained: a drag writes the constrained drop point, which the constraints apply to again

**Statement.** A drag writes the point it was dropped at, with the constraints applied, as the
point's coordinates. The point then shows those coordinates with the constraints applied again, as
it always shows its coordinates (point.constraints). When the constraints work together, applying
them a second time changes nothing, so the drag rests where point.constraints says. When they
don't, such as two grids with different offsets, the second application can move the point again,
so it comes to rest farther from the drop point than the constraints alone would put it.

**Why.** Writing what the constraints show, rather than what was dropped, is how every value that
snaps runs backward (INTERACTION-2.3). Decided in cells ADR 0080.

```yaml case
name: two grids that don't work together move a drag twice
doenetML: |
    <graph>
      <point name="P" xs="1 3.1">
        <constrainToGrid dx="2" dy="2"/>
        <constrainToGrid dx="2" dy="2" xOffset="1" yOffset="1"/>
      </point>
    </graph>
expect:
    references:
        - { ref: $P.coords, value: "(3,5)" }
steps:
    - do: drag
      name: P
      to: [3, 2.9]
      expect:
          references:
              - { ref: $P.coords, value: "(7,5)" }
    - do: drag
      name: P
      to: [0.2, 0.2]
      expect:
          references:
              - { ref: $P.coords, value: "(3,3)" }
```

### point.fixed: `draggable`, `fixed` and `fixLocation` hold a point as they hold every graphical object

**Statement.** `draggable="false"` refuses the reader's drag (INHERITANCE-1.3), `fixLocation`
any change of where it is (INHERITANCE-1.2), `fixed` any change at all (INHERITANCE-1.1). Each
is a property of the point too. The principles' cases check them on points; this one checks the
properties.

```yaml case
name: the properties
doenetML: |
    <graph>
      <point name="P">(1,2)</point>
      <point name="Q" draggable="false">(1,2)</point>
      <point name="R" fixed>(1,2)</point>
      <point name="S" fixLocation>(1,2)</point>
    </graph>
expect:
    references:
        - { ref: $P.draggable, value: true }
        - { ref: $Q.draggable, value: false }
        - { ref: $R.fixed, value: true }
        - { ref: $P.fixed, value: false }
        - { ref: $S.fixLocation, value: true }
        - { ref: $P.fixLocation, value: false }
expectedFailures:
    cells:
        ref: "#3320"
        reason: "draggable reads as a number, 1 or 0"
        fails:
            - "after the load: $P.draggable is"
            - "after the load: $Q.draggable is"
```

A point that `draggable="false"`, `fixed` or `fixLocation` holds is drawn as one the reader can't
drag (`movable: false`), and a drag of it leaves it where it is.

```yaml case
name: draggable="false" is drawn as not movable
principle: INHERITANCE-1.3
doenetML: <graph><point name="P" draggable="false">(1,2)</point></graph>
expect:
    renders:
        P: { coords: [1, 2], movable: false }
steps:
    - do: drag
      name: P
      to: [3, 4]
      expect:
          renders:
              P: { coords: [1, 2], movable: false }
```

```yaml case
name: fixed is drawn as not movable
principle: INHERITANCE-1.1
doenetML: <graph><point name="P" fixed>(1,2)</point></graph>
expect:
    renders:
        P: { coords: [1, 2], movable: false }
steps:
    - do: drag
      name: P
      to: [3, 4]
      expect:
          renders:
              P: { coords: [1, 2], movable: false }
expectedFailures:
    cells:
        ref: "#3292"
        reason: "a fixed point is sent with only its x and y, so it is drawn as movable"
        fails:
            - "after the load: renders P: movable"
            - "after step 1 (drag): renders P: movable"
```

```yaml case
name: fixLocation is drawn as not movable
principle: INHERITANCE-1.2
doenetML: <graph><point name="P" fixLocation>(1,2)</point></graph>
expect:
    renders:
        P: { coords: [1, 2], movable: false }
steps:
    - do: drag
      name: P
      to: [3, 4]
      expect:
          renders:
              P: { coords: [1, 2], movable: false }
expectedFailures:
    cells:
        ref: "#3292"
        reason: "a point with fixLocation is sent with only its x and y, so it is drawn as movable"
        fails:
            - "after the load: renders P: movable"
            - "after step 1 (drag): renders P: movable"
```

## Constraints and attraction

### point.constraints: a constraint written in a point holds it where the constraint says

**Statement.** A point takes constraints as children: `<constrainToGrid/>`, `<constrainTo>` an
object (a line, a point, a segment, a circle, a function's graph), `<constrainToGraph/>`,
`<constrainToInterior>`. The point shows its coordinates as the constraints put them, and
`$P.constraintUsed` is `true`. Several objects in one `<constrainTo>` hold the point to the nearest
of them. Several constraints apply in the order written, each to where the one before put the
point.

When a point is dragged, it comes to rest where its constraints put the point it was dropped at.
This holds for one constraint, and for several that work together, such as a grid and then a line
through its points.

```yaml case
name: constrained to a grid
doenetML: |
    <graph><point name="P" xs="1.2 3.6"><constrainToGrid/></point></graph>
    <p>$P</p>
expect:
    shows: "[graph] (1,4)"
steps:
    - do: drag
      name: P
      to: [-2.4, 0.4]
      expect: { shows: "[graph] (-2,0)" }
```

```yaml case
name: constraintUsed says a constraint applied
principle: point.attraction
doenetML: |
    <graph>
      <point name="P" xs="1.2 3.6"><constrainToGrid/></point>
      <point name="Q" xs="-7.1 8.9"><attractToGrid/></point>
      <point name="R" xs="1 2"/>
    </graph>
expect:
    references:
        - { ref: $P.constraintUsed, value: true }
        - { ref: $Q.constraintUsed, value: true }
        - { ref: $R.constraintUsed, value: false }
steps:
    - do: drag
      name: Q
      to: [1.5, 3.9]
      expect:
          references:
              - { ref: $Q.constraintUsed, value: false }
expectedFailures:
    cells:
        ref: "#3320"
        reason: "constraintUsed reads as a number, 1 or 0"
        fails:
            - "after the load: $P.constraintUsed is"
            - "after the load: $Q.constraintUsed is"
            - "after the load: $R.constraintUsed is"
            - "after step 1 (drag): $Q.constraintUsed is"
```

```yaml case
name: a grid with a spacing and an offset
doenetML: |
    <graph><point name="P" xs="1.2 3.6"><constrainToGrid dx="2" dy="3" xOffset="1" yOffset="1"/></point></graph>
    <p>$P</p>
expect:
    shows: "[graph] (1,4)"
steps:
    - do: drag
      name: P
      to: [2.4, -1.6]
      expect: { shows: "[graph] (3,-2)" }
```

```yaml case
name: constrained to a line
doenetML: |
    <graph>
      <line name="l" through="(0,2) (2,0)"/>
      <point name="A" xs="-1 -5"><constrainTo>$l</constrainTo></point>
    </graph>
    <p>$A</p>
expect:
    shows: "[graph: line, point] (3,-1)"
steps:
    - do: drag
      name: A
      to: [0, 0]
      expect: { shows: "[graph] (1,1)" }
```

```yaml case
name: a grid, then a line, in the order written
doenetML: |
    <graph>
      <line name="l" equation="y=0" fixed/>
      <point name="P" x="-1.5" y="7.9"><constrainToGrid/><constrainTo>$l</constrainTo></point>
    </graph>
    <p>$P</p>
expect:
    shows: "[graph] (-1,0)"
steps:
    - do: drag
      name: P
      to: [8.5, -6.2]
      expect: { shows: "[graph] (9,0)" }
```

```yaml case
name: constrained to a function's graph
doenetML: |
    <graph>
      <function name="f">x^2 - 2x</function>
      <point name="P" x="2" y="5"><constrainTo>$f</constrainTo></point>
    </graph>
    <p>$P</p>
expect:
    shows: "[graph] (2,0)"
steps:
    - do: drag
      name: P
      to: [1, 7]
      expect: { shows: "[graph] (1,-1)" }
```

```yaml case
name: the nearest of several objects
doenetML: |
    <graph>
      <line name="l1">y = x + 7</line>
      <line name="l2">y = x - 3</line>
      <point name="P" xs="3 2"><constrainTo>$l1 $l2</constrainTo></point>
    </graph>
    <p>$P</p>
expect:
    shows: "[graph] (4,1)"
steps:
    - do: drag
      name: P
      to: [-5, 3]
      expect: { shows: "[graph] (-4.5,2.5)" }
```

```yaml case
name: held inside its graph
doenetML: |
    <graph><point name="A" x="1" y="2"><constrainToGraph/></point></graph>
    <p>$A</p>
expect:
    shows: "[graph] (1,2)"
steps:
    - do: drag
      name: A
      to: [105, 3]
      expect:
          references:
              - { ref: $A.x, value: 9.8 }
              - { ref: $A.y, value: 3 }
```

### point.attraction: an attraction moves a point only when it is near

**Statement.** `<attractToGrid/>` and `<attractTo>` an object move the point onto the grid or the
object only when it is within a threshold of it; elsewhere the point stays where it is put, and
`$P.constraintUsed` is `false`. With `includeGridlines`, each coordinate near its own grid line
snaps to it.

```yaml case
name: attracted to a grid, near and far
doenetML: |
    <graph><point name="P" xs="-7.1 8.9"><attractToGrid/></point></graph>
    <p>$P</p>
expect:
    shows: "[graph] (-7,9)"
steps:
    - do: drag
      name: P
      to: [1.5, 3.9]
      expect: { shows: "[graph] (1.5,3.9)" }
```

```yaml case
name: attracted to grid lines
doenetML: |
    <graph><point name="P" xs="1.5 3.9"><attractToGrid includeGridlines/></point></graph>
    <p>$P</p>
expect:
    shows: "[graph] (1.5,4)"
steps:
    - do: drag
      name: P
      to: [2.1, 0.5]
      expect: { shows: "[graph] (2,0.5)" }
```

```yaml case
name: attracted to a line
doenetML: |
    <graph>
      <line name="l" through="(0,0) (1,0)"/>
      <point name="p" x="3" y="2"><attractTo>$l</attractTo></point>
      <point name="q" x="3" y="2"><attractTo threshold="3">$l</attractTo></point>
    </graph>
    <p>$p $q</p>
expect:
    shows: "[graph] (3,2) (3,0)"
steps:
    - do: drag
      name: p
      to: [4, 0.3]
      expect: { shows: "[graph] (4,0) (3,0)" }
    - do: drag
      name: p
      to: [4, -0.6]
      expect: { shows: "[graph] (4,-0.6) (3,0)" }
```

```yaml case
name: attracted to a point
doenetML: |
    <graph>
      <point name="goal">(-4.1, 7.4)</point>
      <point name="a" x="4.9" y="-1.1"><attractTo>$goal</attractTo></point>
    </graph>
    <p>$a</p>
expect:
    shows: "[graph] (4.9,-1.1)"
steps:
    - do: drag
      name: a
      to: [-4, 7.6]
      expect: { shows: "[graph] (-4.1,7.4)" }
```

## References

### point.written-from-each-other: points may be written from each other, both ways, without a cycle

**Statement.** A point's coordinate may come from another point whose coordinate comes from the
first, as long as no coordinate comes from itself: `<point name="P1" x="$P2.y" y="2"/>` and
`<point name="P2" x="$P1.y" y="1"/>` are (1, 2) and (2, 1). Each can be dragged, and the other
follows. A coordinate may come from the point's own other coordinate,
`(3, 2$P.x+1)`.

```yaml case
name: two points written from each other
doenetML: |
    <graph><point name="P1" x="$P2.y" y="2"/><point name="P2" x="$P1.y" y="1"/></graph>
    <p>$P1 $P2</p>
expect:
    shows: "[graph] (1,2) (2,1)"
steps:
    - do: drag
      name: P1
      to: [3, 4]
      expect: { shows: "[graph] (3,4) (4,3)" }
    - do: drag
      name: P2
      to: [5, 6]
      expect: { shows: "[graph] (6,5) (5,6)" }
```

```yaml case
name: the same, written as content
doenetML: |
    <graph><point name="P1">($P2.y, 2)</point><point name="P2">($P1.y, 1)</point></graph>
    <p>$P1 $P2</p>
expect:
    shows: "[graph] (1,2) (2,1)"
```

```yaml case
name: three points in a ring
doenetML: |
    <graph>
      <point name="A">($C.y, 7)</point>
      <point name="B">($A.y, -2)</point>
      <point name="C">($B.y, 5)</point>
    </graph>
    <p>$A $B $C</p>
expect:
    shows: "[graph] (5,7) (7,-2) (-2,5)"
```

```yaml case
name: a coordinate written from the point's other coordinate
doenetML: |
    <graph><point name="P1">(3, 2$P1.x+1)</point><point name="P2">(2$P2.y+1, 3)</point></graph>
    <p>$P1 $P2</p>
expect:
    shows: "[graph] (3,7) (7,3)"
steps:
    - do: drag
      name: P1
      to: [-3, 5]
      expect: { shows: "[graph] (-3,-5) (7,3)" }
    - do: drag
      name: P2
      to: [9, -7]
      expect: { shows: "[graph] (-3,-5) (9,4)" }
expectedFailures:
    cells:
        ref: "#3328"
        reason: "the drag solves x from the dropped y: (2,5) where (-3,-5) is meant"
        fails:
            - "after step 1 (drag): shows"
            - "after step 2 (drag): shows"
```

### point.reference: a reference to a point is the point; a copy is a new point

**Statement.** `$P` and `<point extend="$P"/>` are the point again (REFERENCES-1.2, REFERENCES-1.4): dragging
either moves both. A `copy="$P"` is a point of its own, starting where `P` is written.

```yaml case
name: an extend in another graph drags the original
principle: REFERENCES-1.4
doenetML: |
    <graph name="g1"><point name="P">(1,2)</point></graph>
    <graph><point extend="$P" name="Q"/></graph>
    <p>$P $Q</p>
expect:
    shows: "[graph: point] [graph: point] (1,2) (1,2)"
steps:
    - do: drag
      name: Q
      to: [3, 4]
      expect: { shows: "[graph] [graph] (3,4) (3,4)" }
    - do: drag
      name: P
      to: [5, 6]
      expect: { shows: "[graph] [graph] (5,6) (5,6)" }
```

```yaml case
name: an extend may change a coordinate, and the rest follow
doenetML: |
    <graph><point name="A" x="1" y="2"/><point extend="$A" name="A1" x="-1"/></graph>
    <p>$A $A1</p>
expect:
    shows: "[graph] (1,2) (-1,2)"
```

```yaml case
name: a copy starts where the point is, and moves on its own
principle: COPIES-1.1
doenetML: |
    <graph><point name="P">(1,2)</point><point copy="$P" name="C"/></graph>
    <p>$P $C</p>
expect:
    shows: "[graph] (1,2) (1,2)"
steps:
    - do: drag
      name: C
      to: [3, 4]
      expect: { shows: "[graph] (1,2) (3,4)" }
```

## Label

### point.label: a point's label

**Statement.** A `<label>` child labels the point, and `labelIsName` labels it with its name.
`$P.label` is the label's text.

```yaml case
name: a label child
doenetML: <graph><point name="B">(3,4)<label>here</label></point></graph>
expect:
    references:
        - { ref: $B.label, value: "here" }
```

```yaml case
name: a label written from another point's label
doenetML: |
    <graph><point name="P1"><label>P</label>(5,6)</point><point name="P2">(1,3)<label>$P1.label'</label></point></graph>
expect:
    references:
        - { ref: $P1.label, value: "P" }
        - { ref: $P2.label, value: "P'" }
```

```yaml case
name: labelIsName
doenetML: <graph><point name="A" labelIsName>(1,2)</point></graph>
expect:
    references:
        - { ref: $A.label, value: "A" }
expectedFailures:
    cells:
        ref: "#2984"
        reason: "a point has no label property: $A.label is a number with no value"
        fails:
            - "after the load: $A.label is"
```

```yaml case
name: a label written from the point's own coordinates
doenetML: |
    <graph><point name="P">(1,2)<label>$P.x</label></point></graph>
    <p name="l">$P.label</p>
expect:
    showsOf:
        - { name: l, shows: "1" }
steps:
    - do: drag
      name: P
      to: [3, 4]
      expect:
          showsOf:
              - { name: l, shows: "3" }
```

```yaml case
name: a label is drawn beside the point, in the point's style's text color
principle: INHERITANCE-1.9
doenetML: <graph><point name="P">(1,2)<label>A</label></point></graph>
expect:
    renders:
        P:
            label: A
            labelHasLatex: false
            style: { labelColor: "#2963FF", labelColorDarkMode: "#92B4FF" }
expectedFailures:
    cells:
        ref: "#3292"
        reason: "a point is sent with no label and no style"
        fails:
            - "after the load: renders P: label"
            - "after the load: renders P: style.labelColor"
            - "after the load: renders P: style.labelColorDarkMode"
```

```yaml case
name: a label with math is typeset
doenetML: <graph><point name="P">(1,2)<label><m>\alpha^2</m></label></point></graph>
expect:
    renders:
        P: { label: '\(\alpha^2\)', labelHasLatex: true }
expectedFailures:
    cells:
        ref: "#3292"
        reason: "a point is sent with no label"
        fails:
            - "after the load: renders P: label"
            - "after the load: renders P: labelHasLatex"
```

```yaml case
name: with applyStyleToLabel, the label is drawn in the marker's color
doenetML: <graph><point name="P" styleNumber="2" applyStyleToLabel>(1,2)<label>A</label></point></graph>
expect:
    renders:
        P:
            label: A
            style: { markerColor: "#D4042D", labelColor: "#D4042D", labelColorDarkMode: "#F1466A" }
expectedFailures:
    cells:
        ref: "#3292, #2985"
        reason: "a point is sent with no label and no style, and applyStyleToLabel is refused with an error"
        fails:
            - "after the load: renders P: label"
            - "after the load: renders P: style.markerColor"
            - "after the load: renders P: style.labelColor"
            - "after the load: renders P: style.labelColorDarkMode"
            - 'after the load: unexpected error cells-unsupported-attribute at "<point name=\"P\" styleNumber=\"2\"'
```

### point.label-position: `labelPosition` places the label around the point

**Statement.** `labelPosition` says where a point's label is drawn: `upperRight` (the default),
`upperLeft`, `lowerRight`, `lowerLeft`, `top`, `bottom`, `left` or `right`, in any case.

```yaml case
name: the default and a position written
doenetML: |
    <graph>
      <point name="P">(1,2)</point>
      <point name="Q" labelPosition="lowerLeft">(3,4)</point>
    </graph>
expect:
    shows: "[graph: point, point]"
    renders:
        P: { labelPosition: upperright }
        Q: { labelPosition: lowerleft }
```

## Drawing

### point.drawn: in a graph, a point is drawn as a marker at its coordinates

**Statement.** A point in a graph is drawn as a marker at its coordinates, with its label, if it has
one, beside it. With nothing written but its coordinates, it has no label and a reader can drag it.
An `<endpoint>`, an `<equilibriumPoint>` and each entry of a `<list type="point">` are drawn as
points too: an open endpoint, and an equilibrium point that isn't stable, as an open marker.

```yaml case
name: a plain point
doenetML: <graph><point name="P">(1,2)</point></graph>
expect:
    shows: "[graph: point]"
    renders:
        P:
            kind: point
            coords: [1, 2]
            label: ""
            labelHasLatex: false
            labelPosition: upperright
            movable: true
```

```yaml case
name: points in a graph, in the order written
doenetML: |
    <graph>
      <point name="P">(1,2)</point>
      <circle/>
      <point name="Q" hide>(3,4)</point>
      <point name="R">(5,6)</point>
    </graph>
expect:
    shows: "[graph: point, circle, point]"
    renders:
        P: { coords: [1, 2] }
        R: { coords: [5, 6] }
```

```yaml case
name: an endpoint and an equilibrium point are drawn as points
doenetML: |
    <graph>
      <endpoint name="E">(1,2)</endpoint>
      <equilibriumPoint name="Q">(3,4)</equilibriumPoint>
    </graph>
expect:
    shows: "[graph: point, point]"
    renders:
        E: { kind: point, coords: [1, 2], movable: true }
        Q: { kind: point, coords: [3, 4], movable: true }
```

```yaml case
name: each entry of a point list is drawn as a point
doenetML: <graph><list type="point" name="Ps">(1,2) (3,4)</list></graph>
expect:
    shows: "[graph: point, point]"
    renders:
        Ps[1]: { kind: point, coords: [1, 2], movable: true }
        Ps[2]: { kind: point, coords: [3, 4], movable: true }
expectedFailures:
    js:
        ref: "#3316"
        reason: "Ps[1] does not resolve: a list's entry is not a component"
        fails:
            - "after the load: renders Ps[1]: it does not resolve"
            - "after the load: renders Ps[2]: it does not resolve"
```

```yaml case
name: an open endpoint and an unstable equilibrium point are drawn open
doenetML: |
    <graph>
      <endpoint name="E">(1,2)</endpoint>
      <endpoint name="F" open>(3,4)</endpoint>
      <equilibriumPoint name="Q">(5,6)</equilibriumPoint>
      <equilibriumPoint name="R" stable="false">(7,8)</equilibriumPoint>
    </graph>
expect:
    renders:
        E: { style: { filled: true } }
        F: { style: { filled: false } }
        Q: { style: { filled: true } }
        R: { style: { filled: false } }
expectedFailures:
    cells:
        ref: "#3292"
        reason: "a point is sent with no style"
        fails:
            - "after the load: renders E: style.filled"
            - "after the load: renders F: style.filled"
            - "after the load: renders Q: style.filled"
            - "after the load: renders R: style.filled"
```

### point.style: a point is drawn in the style its `styleNumber` selects, style 1 by default

**Statement.** A point's marker is drawn in the colors, shape, size and opacity of its style: style
1 unless a `styleNumber` is written on it or around it (INHERITANCE-1.5). Style 1 draws a filled
blue circle; style 2 a red square. A `<styleDefinition>` changes what a style draws, and a style
attribute written on the point (`markerStyle`, `markerSize`, `markerColor`) overrides its style's.

```yaml case
name: style 1 by default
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
expectedFailures:
    cells:
        ref: "#3292"
        reason: "a point is sent with no style"
        fails:
            - "after the load: renders P: style.markerColor"
            - "after the load: renders P: style.markerColorDarkMode"
            - "after the load: renders P: style.markerStyle"
            - "after the load: renders P: style.markerSize"
            - "after the load: renders P: style.filled"
            - "after the load: renders P: style.markerOpacity"
```

```yaml case
name: styleNumber="2"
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
expectedFailures:
    cells:
        ref: "#3292"
        reason: "a point is sent with no label and no style"
        fails:
            - "after the load: renders P: style.markerColor"
            - "after the load: renders P: style.markerColorDarkMode"
            - "after the load: renders P: style.markerStyle"
            - "after the load: renders P: style.filled"
            - "after the load: renders P: style.labelColor"
            - "after the load: renders P: style.labelColorDarkMode"
```

```yaml case
name: a style definition, and attributes written on the point
doenetML: |
    <setup><styleDefinition styleNumber="5" markerColor="green" markerStyle="triangle" markerSize="9"/></setup>
    <graph>
      <point name="P" styleNumber="5">(1,2)</point>
      <point name="Q" styleNumber="5" markerStyle="diamond" markerSize="8">(3,4)</point>
      <point name="R" markerFilled="false">(5,6)</point>
    </graph>
expect:
    renders:
        P: { style: { markerColor: green, markerStyle: triangle, markerSize: 9, filled: true } }
        Q: { style: { markerColor: green, markerStyle: diamond, markerSize: 8 } }
        R: { style: { markerColor: "#1f5dff", filled: false } }
expectedFailures:
    cells:
        ref: "#3292"
        reason: "a point is sent with no style"
        fails:
            - "after the load: renders P: style.markerColor"
            - "after the load: renders P: style.markerStyle"
            - "after the load: renders P: style.markerSize"
            - "after the load: renders P: style.filled"
            - "after the load: renders Q: style.markerColor"
            - "after the load: renders Q: style.markerStyle"
            - "after the load: renders Q: style.markerSize"
            - "after the load: renders R: style.markerColor"
            - "after the load: renders R: style.filled"
```
