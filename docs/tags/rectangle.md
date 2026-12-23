# `<rectangle>`

What a `<rectangle>` does: how it is given by its corners, its center, its width and its height,
what it gives as properties, how a reader drags it, whole or by one corner, and how it is drawn. A
rectangle is a polygon with four vertices that stays upright (its sides are horizontal and
vertical), and what it shares with every polygon is stated in [polygon.md](polygon.md): its
properties `numVertices`, `perimeter` and `area` (polygon.properties), its style descriptions
(polygon.style-description), how it is filled (polygon.filled) and labeled (polygon.label), and
`rigid` and `preserveSimilarity`, which keep its shape. This is a tag spec ([README](README.md)):
each statement has an id from what it says, `rectangle.definition`, and under it the cases that
check it, run on the JavaScript core and the cells core. What every graphical object shares
(`fixed`, `fixLocation`, `draggable`, a drag passing back through what a corner is written from, a
reference, a reload, being drawn in its style with its label) is stated by the principles, and
checked there, with rectangles among their cases.

A result reads as the principle cases do: `shows` is what the document shows, a graph the kinds it
draws, `[graph: rectangle]`; `renders` is what a rectangle in a graph is drawn as (its four
vertices, whether it is filled, its label, its style, and which of its parts a reader can drag); a
reference check is a reference's exact `value`, written at the end of the document without
changing it.

## Definition

### rectangle.definition: a rectangle is given by a corner or its center, and its size, or by two opposite corners

**Statement.** A rectangle's four vertices go around it from its first corner: the first corner,
the corner across its width, the opposite corner, and the corner across its height. It is given by
what is written of these:

- `vertices` with two points: they are opposite corners, the first and the third vertex.
- `vertices` with one point: that is the first corner, and the rectangle goes `width` to the right
  and `height` up from it.
- `center` alone, or with `width` and `height`: the rectangle is centered there.
- `center` and `vertices` with one point: that point is the first corner, and the opposite corner
  is across the center from it.
- Nothing of these: the first corner is at the origin. An empty `vertices` (`vertices=""`) is a
  list of no points, a value a rectangle takes, with no diagnostic: it is as if no corner were
  written.

`width` and `height` are 1 unless written or worked out from what is written. A negative `width`
goes to the left, and a negative `height` down. A corner written as a reference to a point is that
point (ATTRIBUTES-1.2), and `width`, `height` and `center` written as one reference are that
reference.

```yaml case
name: the default rectangle
doenetML: <graph><rectangle name="r"/></graph>
expect:
    shows: "[graph: rectangle]"
    renders:
        r:
            kind: rectangle
            vertices: [[0, 0], [1, 0], [1, 1], [0, 1]]
            filled: false
            label: ""
            movable: true
            verticesMovable: [true, true, true, true]
    references:
        - { ref: $r.width, value: 1 }
        - { ref: $r.height, value: 1 }
        - { ref: $r.center, value: "(1/2,1/2)" }
```

```yaml case
# Pinning: what an empty list makes is decided on #3250 (a list of no points, with no diagnostic,
# what it lacks coming from the defaults). Both cores agree.
name: an empty vertices is no corner written, with no diagnostic
doenetML: |
    <graph>
      <rectangle name="r" vertices=""/>
      <rectangle name="s" vertices="" width="3" height="2"/>
    </graph>
expect:
    renders:
        r: { vertices: [[0, 0], [1, 0], [1, 1], [0, 1]] }
        s: { vertices: [[0, 0], [3, 0], [3, 2], [0, 2]] }
```

```yaml case
name: the width, the height or the center written alone
doenetML: |
    <graph>
      <rectangle name="w" width="3"/>
      <rectangle name="h" height="3"/>
      <rectangle name="c" center="(-1,2)"/>
    </graph>
expect:
    renders:
        w: { vertices: [[0, 0], [3, 0], [3, 1], [0, 1]] }
        h: { vertices: [[0, 0], [1, 0], [1, 3], [0, 3]] }
        c: { vertices: [[-1.5, 1.5], [-0.5, 1.5], [-0.5, 2.5], [-1.5, 2.5]] }
```

```yaml case
name: one corner, and two opposite corners
doenetML: |
    <graph>
      <rectangle name="a" vertices="(2,3)"/>
      <rectangle name="b" vertices="(2,3) (6,1)"/>
      <rectangle name="c" vertices="(1,2)" width="4" height="2"/>
    </graph>
expect:
    renders:
        a: { vertices: [[2, 3], [3, 3], [3, 4], [2, 4]] }
        b: { vertices: [[2, 3], [6, 3], [6, 1], [2, 1]] }
        c: { vertices: [[1, 2], [5, 2], [5, 4], [1, 4]] }
    references:
        - { ref: $b.width, value: 4 }
        - { ref: $b.height, value: 2 }
        - { ref: $b.center, value: "(4,2)" }
        - { ref: $c.center, value: "(3,3)" }
```

```yaml case
name: a center with a size, and a center with a corner
doenetML: |
    <graph>
      <rectangle name="a" center="(1,2)" width="4" height="2"/>
      <rectangle name="b" center="(1,2)" width="4"/>
      <rectangle name="c" center="(1,2)" vertices="(3,5)"/>
    </graph>
expect:
    renders:
        a: { vertices: [[-1, 1], [3, 1], [3, 3], [-1, 3]] }
        b: { vertices: [[-1, 1.5], [3, 1.5], [3, 2.5], [-1, 2.5]] }
        c: { vertices: [[3, 5], [-1, 5], [-1, -1], [3, -1]] }
    references:
        - { ref: $c.width, value: 4 }
        - { ref: $c.height, value: 6 }
```

```yaml case
# Pinning: no principle decides what a negative width or height is. Both cores draw the rectangle
# to the left of its first corner, or below it, and give its width and height as its size, positive.
name: a negative width goes to the left and a negative height down, and each is its size
doenetML: |
    <graph>
      <rectangle name="r" width="-2" height="3"/>
      <rectangle name="s" height="-3"/>
      <rectangle name="t" center="(-3,-4)" width="6" height="-3"/>
    </graph>
expect:
    renders:
        r: { vertices: [[0, 0], [-2, 0], [-2, 3], [0, 3]] }
        s: { vertices: [[0, 0], [1, 0], [1, -3], [0, -3]] }
        t: { vertices: [[-6, -2.5], [0, -2.5], [0, -5.5], [-6, -5.5]] }
    references:
        - { ref: $r.width, value: 2 }
        - { ref: $r.center, value: "(-1,3/2)" }
        - { ref: $s.height, value: 3 }
        - { ref: $s.center, value: "(1/2,-3/2)" }
        - { ref: $t.height, value: 3 }
        - { ref: $t.center, value: "(-3,-4)" }
```

```yaml case
name: corners from points, and a width from a number
doenetML: |
    <graph>
      <point name="P">(1,2)</point>
      <point name="Q">(4,6)</point>
      <rectangle name="a" vertices="$P $Q"/>
      <rectangle name="b" width="$w"/>
    </graph>
    <number name="w">5</number>
expect:
    renders:
        a: { vertices: [[1, 2], [4, 2], [4, 6], [1, 6]] }
        b: { vertices: [[0, 0], [5, 0], [5, 1], [0, 1]] }
    references:
        - { ref: $a.width, value: 3 }
        - { ref: $a.height, value: 4 }
```

### rectangle.overspecified: what a rectangle's definition doesn't use is ignored, with a warning

**Statement.** Of what is written, a rectangle uses what its definition takes (rectangle.definition),
in this order: two opposite corners from `vertices`, then a corner from `vertices` with `center`,
then `width` and `height`. An attribute that definition leaves unused (`center` or `width` beside
two corners, `width` or `height` beside a center and a corner) is ignored, with a warning at it
(DIAGNOSTICS-2.8). Points in `vertices` past the second are ignored too, with a warning at
`vertices`: the first two written are always the opposite corners.

```yaml case
name: center and width beside two corners are ignored, with a warning at each
doenetML: |
    <graph>
      <rectangle name="r" vertices="(0,0) (4,2)" center="(10,10)" width="10"/>
      <rectangle name="q" center="(1,2)" vertices="(3,5)" width="10"/>
    </graph>
expect:
    renders:
        r: { vertices: [[0, 0], [4, 0], [4, 2], [0, 2]] }
        q: { vertices: [[3, 5], [-1, 5], [-1, -1], [3, -1]] }
    diagnostics:
        - { level: warning, marks: 'center="(10,10)"' }
        - { level: warning, marks: 'width="10"' }
        - { level: warning, marks: 'width="10"' }
expectedFailures:
    js:
        ref: "#4071"
        reason: "ignored with no diagnostic"
        fails:
            - 'after the load: no warning at "center='
            - 'after the load: no warning at "width='
```

```yaml case
# Pinning (decided on #3250): the first two vertices written are the opposite corners, whatever
# follows them.
name: points past the second in vertices are ignored, with a warning
doenetML: <graph><rectangle name="r" vertices="(2,3) (6,3) (6,5) (2,5)"/></graph>
expect:
    renders:
        r: { vertices: [[2, 3], [6, 3], [6, 3], [2, 3]] }
    references:
        - { ref: $r.height, value: 0 }
    diagnostics:
        - { level: warning, marks: 'vertices="(2,3) (6,3) (6,5) (2,5)"' }
expectedFailures:
    js:
        ref: "#4071"
        reason: "ignored with no diagnostic"
        fails:
            - 'after the load: no warning at "vertices='
```

### rectangle.dimensions: a corner with a third coordinate loses it, with a warning

**Statement.** A rectangle is drawn in a plane: a corner written with a third coordinate is taken
without it, and the author is warned at the attribute (DIAGNOSTICS-2.1).

```yaml case
name: a corner's third coordinate is dropped, with a warning
doenetML: <graph><rectangle name="r" vertices="(1,2,3)"/></graph>
expect:
    renders:
        r: { vertices: [[1, 2], [2, 2], [2, 3], [1, 3]] }
    diagnostics:
        - { level: warning, marks: 'vertices="(1,2,3)"' }
expectedFailures:
    js:
        ref: "#4072"
        reason: "dropped with no warning"
        fails:
            - 'after the load: no warning at "vertices='
    cells:
        ref: "#2989, #4072"
        reason: "a third coordinate is refused: an error at the whole tag, and the rectangle isn't made"
        fails:
            - "after the load: renders r: it is not drawn"
            - 'after the load: no warning at "vertices='
            - 'after the load: unexpected error cells-bad-math at "<rectangle name=\"r\"'
```

## Properties

### rectangle.properties: its width, its height and its center, with a polygon's properties

**Statement.** A rectangle's `width` and `height` are its size, never negative, and its `center`
is its center (whether a center worked out from numbers is written exactly, `1/2`, or as a
decimal, `0.5`, is open, #4066: the cases compare it by value); these and its `vertices` are properties (PROPERTIES-1.1, PROPERTIES-2.1), with
those of every polygon (polygon.properties): `numVertices` is 4, `area` is its width times its
height and `perimeter` twice their sum. An index reaches one vertex (PROPERTIES-1.5).

```yaml case
name: the properties of a rectangle
doenetML: |
    <graph><rectangle name="r" center="(1,1)" width="4" height="2"/></graph>
    <p name="p">$r.vertices</p>
expect:
    showsOf:
        - { name: p, shows: "(-1,0), (3,0), (3,2), (-1,2)" }
    references:
        - { ref: $r.width, value: 4 }
        - { ref: $r.height, value: 2 }
        - { ref: $r.center, value: "(1,1)" }
        - { ref: $r.numVertices, value: 4 }
        - { ref: $r.area, value: 8 }
        - { ref: $r.perimeter, value: 12 }
        - { ref: "$r.vertices[3]", value: "(3,2)" }
        - { ref: "$r.vertices[3][1]", value: 3 }
```

```yaml case
principle: [PROPERTIES-1.3, PROPERTIES-1.5]
name: a property after a vertex is that vertex's, by index or by its entry name, after a drag too
doenetML: |
    <graph><rectangle name="r"/></graph>
    <p name="p1">$r.vertex1.x, $r.vertex1.y</p>
    <p name="p2">$r.vertices[2].x, $r.vertices[2].y</p>
    <p name="p3">$r.vertex3.x, $r.vertex3.y</p>
    <p name="p4">$r.vertices[4].x, $r.vertices[4].y</p>
expect:
    showsOf:
        - { name: p1, shows: "0, 0" }
        - { name: p2, shows: "1, 0" }
        - { name: p3, shows: "1, 1" }
        - { name: p4, shows: "0, 1" }
    diagnostics:
        - { level: warning, marks: $r.vertex1.x }
        - { level: warning, marks: $r.vertex1.y }
        - { level: warning, marks: $r.vertex3.x }
        - { level: warning, marks: $r.vertex3.y }
steps:
    - do: drag
      name: r
      part: 2
      to: [9, -3]
      expect:
          renders:
              r: { vertices: [[0, -3], [9, -3], [9, 1], [0, 1]] }
          diagnostics:
              - { level: warning, marks: $r.vertex1.x }
              - { level: warning, marks: $r.vertex1.y }
              - { level: warning, marks: $r.vertex3.x }
              - { level: warning, marks: $r.vertex3.y }
    - do: drag
      name: r
      part: 4
      to: [-5, 2]
      expect:
          showsOf:
              - { name: p1, shows: "-5, -3" }
              - { name: p2, shows: "9, -3" }
              - { name: p3, shows: "9, 2" }
              - { name: p4, shows: "-5, 2" }
          diagnostics:
              - { level: warning, marks: $r.vertex1.x }
              - { level: warning, marks: $r.vertex1.y }
              - { level: warning, marks: $r.vertex3.x }
              - { level: warning, marks: $r.vertex3.y }
expectedFailures:
    js:
        ref: "#3446"
        reason: "an entry name is read with no warning"
        fails:
            - 'after the load: no warning at "$r.vertex1.x"'
            - 'after the load: no warning at "$r.vertex1.y"'
            - 'after the load: no warning at "$r.vertex3.x"'
            - 'after the load: no warning at "$r.vertex3.y"'
            - 'after step 1 (drag): no warning at "$r.vertex1.x"'
            - 'after step 1 (drag): no warning at "$r.vertex1.y"'
            - 'after step 1 (drag): no warning at "$r.vertex3.x"'
            - 'after step 1 (drag): no warning at "$r.vertex3.y"'
            - 'after step 2 (drag): no warning at "$r.vertex1.x"'
            - 'after step 2 (drag): no warning at "$r.vertex1.y"'
            - 'after step 2 (drag): no warning at "$r.vertex3.x"'
            - 'after step 2 (drag): no warning at "$r.vertex3.y"'
    cells:
        ref: "#3448, #3369"
        reason: "an entry name is read with no warning, and a drag of the second corner moves the fourth too"
        fails:
            - 'after the load: no warning at "$r.vertex1.x"'
            - 'after the load: no warning at "$r.vertex1.y"'
            - 'after the load: no warning at "$r.vertex3.x"'
            - 'after the load: no warning at "$r.vertex3.y"'
            - "after step 1 (drag): renders r: vertices"
            - 'after step 1 (drag): no warning at "$r.vertex1.x"'
            - 'after step 1 (drag): no warning at "$r.vertex1.y"'
            - 'after step 1 (drag): no warning at "$r.vertex3.x"'
            - 'after step 1 (drag): no warning at "$r.vertex3.y"'
            - "after step 2 (drag): p2 shows"
            - "after step 2 (drag): p3 shows"
            - 'after step 2 (drag): no warning at "$r.vertex1.x"'
            - 'after step 2 (drag): no warning at "$r.vertex1.y"'
            - 'after step 2 (drag): no warning at "$r.vertex3.x"'
            - 'after step 2 (drag): no warning at "$r.vertex3.y"'
```

## Dragging

### rectangle.drag: a reader drags the whole rectangle, or one corner, which holds the opposite corner

**Statement.** A rectangle in a graph can be dragged two ways, as a polygon (polygon.drag): dragged
by a side, the whole rectangle moves and keeps its size; dragged by one corner, that corner moves
where it is dropped and the opposite corner stays where it is, so the rectangle stays upright
(INTERACTION-1.4) and its width, its height and its center change. A rectangle given by its center
or a corner and its size is dragged the same way, and a drag writes its corner, its center, its
width and its height back to what each is written from (INTERACTION-1.2). A point extending its
center or a vertex drags it as that part would be dragged. A width or a height changed through the
property (an input bound to `$r.width`, PROPERTIES-1.2) keeps its center, whatever it is given by.

```yaml case
name: a corner dragged holds the opposite corner, after a whole drag too
doenetML: <graph><rectangle name="r"/></graph>
expect:
    renders:
        r: { vertices: [[0, 0], [1, 0], [1, 1], [0, 1]] }
    references:
        - { ref: $r.area, value: 1 }
        - { ref: $r.perimeter, value: 4 }
steps:
    - do: drag
      name: r
      to: [[1, 1], [2, 1], [2, 2], [1, 2]]
      expect:
          renders:
              r: { vertices: [[1, 1], [2, 1], [2, 2], [1, 2]] }
          references:
              - { ref: $r.width, value: 1 }
              - { ref: $r.center, value: "(3/2,3/2)" }
    - do: drag
      name: r
      part: 3
      to: [4, 5]
      expect:
          renders:
              r: { vertices: [[1, 1], [4, 1], [4, 5], [1, 5]] }
          references:
              - { ref: $r.width, value: 3 }
              - { ref: $r.height, value: 4 }
              - { ref: $r.area, value: 12 }
              - { ref: $r.perimeter, value: 14 }
    - do: drag
      name: r
      part: 2
      to: [6, 0]
      expect:
          renders:
              r: { vertices: [[1, 0], [6, 0], [6, 5], [1, 5]] }
          references:
              - { ref: $r.width, value: 5 }
              - { ref: $r.height, value: 5 }
expectedFailures:
    cells:
        ref: "#3369"
        reason: "after earlier drags, a corner dragged moves the opposite corner too"
        fails:
            - "after step 3 (drag): renders r: vertices"
            - "after step 3 (drag): $r.height is"
```

```yaml case
name: a rectangle given by its center and size, dragged by a corner and whole
doenetML: <graph><rectangle name="r" center="(0,0)" width="4" height="2"/></graph>
expect:
    renders:
        r: { vertices: [[-2, -1], [2, -1], [2, 1], [-2, 1]] }
steps:
    - do: drag
      name: r
      part: 3
      to: [3, 3]
      expect:
          renders:
              r: { vertices: [[-2, -1], [3, -1], [3, 3], [-2, 3]] }
          references:
              - { ref: $r.width, value: 5 }
              - { ref: $r.height, value: 4 }
              - { ref: $r.center, value: "(1/2,1)" }
    - do: drag
      name: r
      to: [[-1, -1], [4, -1], [4, 3], [-1, 3]]
      expect:
          renders:
              r: { vertices: [[-1, -1], [4, -1], [4, 3], [-1, 3]] }
          references:
              - { ref: $r.width, value: 5 }
              - { ref: $r.height, value: 4 }
```

```yaml case
name: a rectangle given by two corners, dragged by its second and its fourth corner
doenetML: <graph><rectangle name="r" vertices="(0,0) (4,2)"/></graph>
expect:
    renders:
        r: { vertices: [[0, 0], [4, 0], [4, 2], [0, 2]] }
steps:
    - do: drag
      name: r
      part: 2
      to: [5, -1]
      expect:
          renders:
              r: { vertices: [[0, -1], [5, -1], [5, 2], [0, 2]] }
    - do: drag
      name: r
      part: 4
      to: [-1, 3]
      expect:
          renders:
              r: { vertices: [[-1, -1], [5, -1], [5, 3], [-1, 3]] }
```

```yaml case
name: the first corner dragged holds the third
doenetML: <graph><rectangle name="r"/></graph>
expect:
    renders:
        r: { vertices: [[0, 0], [1, 0], [1, 1], [0, 1]] }
steps:
    - do: drag
      name: r
      part: 1
      to: [4, 4]
      expect:
          renders:
              r: { vertices: [[4, 4], [1, 4], [1, 1], [4, 1]] }
          references:
              - { ref: $r.width, value: 3 }
expectedFailures:
    cells:
        ref: "#3369"
        reason: "a drag of the first corner translates the rectangle"
        fails:
            - "after step 1 (drag): renders r: vertices"
            - "after step 1 (drag): $r.width is"
```

```yaml case
# Pinning: no principle decides which point a rectangle keeps when its width or height is changed
# through the property. Both cores keep its center, whatever it is given by.
name: a width or a height changed through an input keeps the center
doenetML: |
    <graph>
      <rectangle name="r" vertices="(2,3) (6,9)"/>
      <rectangle name="s" width="4" height="2"/>
    </graph>
    <mathInput name="w" bindValueTo="$r.width"/>
    <mathInput name="h" bindValueTo="$r.height"/>
    <mathInput name="sw" bindValueTo="$s.width"/>
expect:
    renders:
        r: { vertices: [[2, 3], [6, 3], [6, 9], [2, 9]] }
steps:
    - do: typeMath
      name: w
      value: "10"
      expect:
          renders:
              r: { vertices: [[-1, 3], [9, 3], [9, 9], [-1, 9]] }
    - do: typeMath
      name: h
      value: "12"
      expect:
          renders:
              r: { vertices: [[-1, 0], [9, 0], [9, 12], [-1, 12]] }
    - do: typeMath
      name: sw
      value: "10"
      expect:
          renders:
              s: { vertices: [[-3, 0], [7, 0], [7, 2], [-3, 2]] }
```

```yaml case
name: a point extending the center or a corner drags the rectangle
doenetML: |
    <graph>
      <rectangle name="r" vertices="(2,3) (6,9)"/>
      <point name="C" extend="$r.center"/>
      <point name="V" extend="$r.vertices[2]"/>
    </graph>
expect:
    renders:
        C: { coords: [4, 6] }
        V: { coords: [6, 3] }
steps:
    - do: drag
      name: C
      to: [5, 7]
      expect:
          renders:
              r: { vertices: [[3, 4], [7, 4], [7, 10], [3, 10]] }
    - do: drag
      name: V
      to: [12, 0]
      expect:
          renders:
              r: { vertices: [[3, 0], [12, 0], [12, 10], [3, 10]] }
```

```yaml case
name: a whole rectangle with a corner or its center from a point constrained to a grid moves by where it lands
doenetML: |
    <graph>
      <point name="P">(1,3)<constrainToGrid dx="3" dy="2"/></point>
      <rectangle name="r" vertices="$P"/>
      <point name="Q">(1,3)</point>
      <point name="C">(6,5)<constrainToGrid dx="3" dy="2"/></point>
      <rectangle name="s" vertices="$Q" center="$C"/>
      <point name="P2">(1,3)<constrainToGrid dx="3" dy="2"/></point>
      <point name="Q2">(6,5)</point>
      <rectangle name="t" vertices="$P2 $Q2"/>
      <point name="P3">(1,3)<constrainToGrid dx="3" dy="2"/></point>
      <point name="C3">(6,5)</point>
      <rectangle name="u" vertices="$P3" center="$C3"/>
    </graph>
expect:
    renders:
        r: { vertices: [[0, 4], [1, 4], [1, 5], [0, 5]] }
        s: { vertices: [[1, 3], [11, 3], [11, 9], [1, 9]] }
        t: { vertices: [[0, 4], [6, 4], [6, 5], [0, 5]] }
        u: { vertices: [[0, 4], [12, 4], [12, 6], [0, 6]] }
steps:
    - do: drag
      name: r
      to: [[8, 9], [9, 9], [9, 10], [8, 10]]
      expect:
          renders:
              P: { coords: [9, 10] }
              r: { vertices: [[9, 10], [10, 10], [10, 11], [9, 11]] }
    - do: drag
      name: s
      to: [[2, 4], [12, 4], [12, 10], [2, 10]]
      expect:
          renders:
              C: { coords: [6, 8] }
              s: { vertices: [[1, 5], [11, 5], [11, 11], [1, 11]] }
    - do: drag
      name: t
      to: [[-8, -9], [-2, -9], [-2, -8], [-8, -8]]
      expect:
          renders:
              P2: { coords: [-9, -8] }
              Q2: { coords: [-3, -7] }
              t: { vertices: [[-9, -8], [-3, -8], [-3, -7], [-9, -7]] }
    - do: drag
      name: u
      to: [[-8, -9], [4, -9], [4, -7], [-8, -7]]
      expect:
          renders:
              P3: { coords: [-9, -8] }
              C3: { coords: [-3, -7] }
              u: { vertices: [[-9, -8], [3, -8], [3, -6], [-9, -6]] }
```

```yaml case
name: the default rectangle, dragged by each corner and whole, by points extending its center and each corner, and through its extends
doenetML: |
    <graph><rectangle name="r"/></graph>
    <graph>
      <point name="C" extend="$r.center"/>
      <point name="V1" extend="$r.vertices[1]"/>
      <point name="V2" extend="$r.vertices[2]"/>
      <point name="V3" extend="$r.vertices[3]"/>
      <point name="V4" extend="$r.vertices[4]"/>
    </graph>
    <graph name="g3"><rectangle name="rc" extend="$r"/></graph>
    <graph name="g4" extend="$g3"/>
expect:
    renders:
        r: { vertices: [[0, 0], [1, 0], [1, 1], [0, 1]] }
        g3.rc: { vertices: [[0, 0], [1, 0], [1, 1], [0, 1]] }
        g4.rc: { vertices: [[0, 0], [1, 0], [1, 1], [0, 1]] }
        C: { coords: [0.5, 0.5] }
        V1: { coords: [0, 0] }
        V2: { coords: [1, 0] }
        V3: { coords: [1, 1] }
        V4: { coords: [0, 1] }
    references:
        - { ref: $r.width, value: 1 }
        - { ref: $r.height, value: 1 }
steps:
    - do: drag
      name: r
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [1, -1], [1, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [1, -1], [1, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [1, -1], [1, 1], [2, 1]] }
              C: { coords: [1.5, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [1, -1] }
              V3: { coords: [1, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 1 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: r
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: r
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: r
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: r
      to: [[4, 3], [-3, 3], [-3, 5], [4, 5]]
      expect:
          renders:
              r: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g3.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g4.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              C: { coords: [0.5, 4] }
              V1: { coords: [4, 3] }
              V2: { coords: [-3, 3] }
              V3: { coords: [-3, 5] }
              V4: { coords: [4, 5] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: C
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g3.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g4.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              C: { coords: [0, 0] }
              V1: { coords: [3.5, -1] }
              V2: { coords: [-3.5, -1] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [3.5, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V1
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              C: { coords: [-1.75, 0.5] }
              V1: { coords: [0, 0] }
              V2: { coords: [-3.5, 0] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.5 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: r
      part: 3
      to: [-3.5,  1]
      expect:
          renders:
              r: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              C: { coords: [-1.75, 0.5] }
              V1: { coords: [0, 0] }
              V2: { coords: [-3.5, 0] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.5 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: V2
      to: [1, -1]
      expect:
          renders:
              r: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g3.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g4.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              C: { coords: [0.5, 0] }
              V1: { coords: [0, -1] }
              V2: { coords: [1, -1] }
              V3: { coords: [1, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 1 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V3
      to: [2.25, 2.25]
      expect:
          renders:
              r: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g3.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g4.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              C: { coords: [1.125, 0.625] }
              V1: { coords: [0, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, 2.25] }
              V4: { coords: [0, 2.25] }
          references:
              - { ref: $r.width, value: 2.25 }
              - { ref: $r.height, value: 3.25 }
    - do: drag
      name: V4
      to: [-1, -5]
      expect:
          renders:
              r: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g3.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g4.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              C: { coords: [0.625, -3] }
              V1: { coords: [-1, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, -5] }
              V4: { coords: [-1, -5] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: r
      part: 2
      to: [2.25,  -1]
      expect:
          renders:
              r: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g3.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g4.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              C: { coords: [0.625, -3] }
              V1: { coords: [-1, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, -5] }
              V4: { coords: [-1, -5] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      to: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]]
      expect:
          renders:
              r: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              C: { coords: [1.625, 3] }
              V1: { coords: [0, 5] }
              V2: { coords: [3.25, 5] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              C: { coords: [2.625, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [3.25, -1] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 1.25 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g3.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g3.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g3.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      to: [[1, -1], [-6, -1], [-6, 1], [1, 1]]
      expect:
          renders:
              r: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g3.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g4.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              C: { coords: [-2.5, 0] }
              V1: { coords: [1, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [1, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              C: { coords: [-2, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 8 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g4.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g4.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
expectedFailures:
    js:
        ref: "#4390"
        reason: "a point extending a corner (the first, the fourth, or after them the second) moves the rectangle, or keeps its width or height, instead of holding the opposite corner"
        fails:
            - "after step 7 (drag): renders"
            - "after step 7 (drag): $r.width is"
            - "after step 7 (drag): $r.height is"
            - "after step 9 (drag): renders"
            - "after step 9 (drag): $r.height is"
            - "after step 11 (drag): renders"
            - "after step 11 (drag): $r.width is"
    cells:
        ref: "#3369, #4390"
        reason: "a drag of the first, second or fourth corner, or of a point extending the first or fourth, doesn't hold the opposite corner"
        fails:
            - "after step 1 (drag): renders"
            - "after step 1 (drag): $r.height is"
            - "after step 2 (drag): renders"
            - "after step 4 (drag): renders"
            - "after step 4 (drag): $r.width is"
            - "after step 7 (drag): renders"
            - "after step 7 (drag): $r.width is"
            - "after step 7 (drag): $r.height is"
            - "after step 9 (drag): renders"
            - "after step 9 (drag): $r.height is"
            - "after step 11 (drag): renders"
            - "after step 11 (drag): $r.width is"
            - "after step 14 (drag): renders"
            - "after step 14 (drag): $r.width is"
            - "after step 14 (drag): $r.height is"
            - "after step 15 (drag): renders"
            - "after step 15 (drag): $r.height is"
            - "after step 17 (drag): renders"
            - "after step 17 (drag): $r.width is"
            - "after step 19 (drag): renders"
            - "after step 19 (drag): $r.width is"
            - "after step 20 (drag): renders"
            - "after step 20 (drag): $r.height is"
            - "after step 22 (drag): renders"
            - "after step 22 (drag): $r.width is"
```

```yaml case
name: a rectangle given by its height alone, dragged by each corner and whole, by points extending its center and each corner, and through its extends
doenetML: |
    <graph><rectangle name="r" height="-3"/></graph>
    <graph>
      <point name="C" extend="$r.center"/>
      <point name="V1" extend="$r.vertices[1]"/>
      <point name="V2" extend="$r.vertices[2]"/>
      <point name="V3" extend="$r.vertices[3]"/>
      <point name="V4" extend="$r.vertices[4]"/>
    </graph>
    <graph name="g3"><rectangle name="rc" extend="$r"/></graph>
    <graph name="g4" extend="$g3"/>
expect:
    renders:
        r: { vertices: [[0, 0], [1, 0], [1, -3], [0, -3]] }
        g3.rc: { vertices: [[0, 0], [1, 0], [1, -3], [0, -3]] }
        g4.rc: { vertices: [[0, 0], [1, 0], [1, -3], [0, -3]] }
        C: { coords: [0.5, -1.5] }
        V1: { coords: [0, 0] }
        V2: { coords: [1, 0] }
        V3: { coords: [1, -3] }
        V4: { coords: [0, -3] }
    references:
        - { ref: $r.width, value: 1 }
        - { ref: $r.height, value: 3 }
steps:
    - do: drag
      name: r
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [1, -1], [1, -3], [2, -3]] }
              g3.rc: { vertices: [[2, -1], [1, -1], [1, -3], [2, -3]] }
              g4.rc: { vertices: [[2, -1], [1, -1], [1, -3], [2, -3]] }
              C: { coords: [1.5, -2] }
              V1: { coords: [2, -1] }
              V2: { coords: [1, -1] }
              V3: { coords: [1, -3] }
              V4: { coords: [2, -3] }
          references:
              - { ref: $r.width, value: 1 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: r
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, -3], [2, -3]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, -3], [2, -3]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, -3], [2, -3]] }
              C: { coords: [1, -0.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, -3] }
              V4: { coords: [2, -3] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 5 }
    - do: drag
      name: r
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: r
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: r
      to: [[4, 3], [-3, 3], [-3, 5], [4, 5]]
      expect:
          renders:
              r: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g3.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g4.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              C: { coords: [0.5, 4] }
              V1: { coords: [4, 3] }
              V2: { coords: [-3, 3] }
              V3: { coords: [-3, 5] }
              V4: { coords: [4, 5] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: C
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g3.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g4.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              C: { coords: [0, 0] }
              V1: { coords: [3.5, -1] }
              V2: { coords: [-3.5, -1] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [3.5, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V1
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              C: { coords: [-1.75, 0.5] }
              V1: { coords: [0, 0] }
              V2: { coords: [-3.5, 0] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.5 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: r
      part: 3
      to: [-3.5,  1]
      expect:
          renders:
              r: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              C: { coords: [-1.75, 0.5] }
              V1: { coords: [0, 0] }
              V2: { coords: [-3.5, 0] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.5 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: V2
      to: [1, -1]
      expect:
          renders:
              r: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g3.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g4.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              C: { coords: [0.5, 0] }
              V1: { coords: [0, -1] }
              V2: { coords: [1, -1] }
              V3: { coords: [1, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 1 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V3
      to: [2.25, 2.25]
      expect:
          renders:
              r: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g3.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g4.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              C: { coords: [1.125, 0.625] }
              V1: { coords: [0, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, 2.25] }
              V4: { coords: [0, 2.25] }
          references:
              - { ref: $r.width, value: 2.25 }
              - { ref: $r.height, value: 3.25 }
    - do: drag
      name: V4
      to: [-1, -5]
      expect:
          renders:
              r: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g3.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g4.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              C: { coords: [0.625, -3] }
              V1: { coords: [-1, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, -5] }
              V4: { coords: [-1, -5] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: r
      part: 2
      to: [2.25,  -1]
      expect:
          renders:
              r: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g3.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g4.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              C: { coords: [0.625, -3] }
              V1: { coords: [-1, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, -5] }
              V4: { coords: [-1, -5] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      to: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]]
      expect:
          renders:
              r: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              C: { coords: [1.625, 3] }
              V1: { coords: [0, 5] }
              V2: { coords: [3.25, 5] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              C: { coords: [2.625, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [3.25, -1] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 1.25 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g3.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g3.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g3.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      to: [[1, -1], [-6, -1], [-6, 1], [1, 1]]
      expect:
          renders:
              r: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g3.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g4.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              C: { coords: [-2.5, 0] }
              V1: { coords: [1, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [1, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              C: { coords: [-2, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 8 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g4.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g4.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
expectedFailures:
    js:
        ref: "#4390"
        reason: "a point extending a corner (the first, the fourth, or after them the second) moves the rectangle, or keeps its width or height, instead of holding the opposite corner"
        fails:
            - "after step 7 (drag): renders"
            - "after step 7 (drag): $r.width is"
            - "after step 7 (drag): $r.height is"
            - "after step 9 (drag): renders"
            - "after step 9 (drag): $r.height is"
            - "after step 11 (drag): renders"
            - "after step 11 (drag): $r.width is"
    cells:
        ref: "#3369, #4390"
        reason: "a drag of the first, second or fourth corner, or of a point extending the first or fourth, doesn't hold the opposite corner"
        fails:
            - "after step 1 (drag): renders"
            - "after step 1 (drag): $r.height is"
            - "after step 2 (drag): renders"
            - "after step 2 (drag): $r.height is"
            - "after step 4 (drag): renders"
            - "after step 4 (drag): $r.width is"
            - "after step 7 (drag): renders"
            - "after step 7 (drag): $r.width is"
            - "after step 7 (drag): $r.height is"
            - "after step 9 (drag): renders"
            - "after step 9 (drag): $r.height is"
            - "after step 11 (drag): renders"
            - "after step 11 (drag): $r.width is"
            - "after step 14 (drag): renders"
            - "after step 14 (drag): $r.width is"
            - "after step 14 (drag): $r.height is"
            - "after step 15 (drag): renders"
            - "after step 15 (drag): $r.height is"
            - "after step 17 (drag): renders"
            - "after step 17 (drag): $r.width is"
            - "after step 19 (drag): renders"
            - "after step 19 (drag): $r.width is"
            - "after step 20 (drag): renders"
            - "after step 20 (drag): $r.height is"
            - "after step 22 (drag): renders"
            - "after step 22 (drag): $r.width is"
```

```yaml case
name: a rectangle given by its width and height, dragged by each corner and whole, by points extending its center and each corner, and through its extends
doenetML: |
    <graph><rectangle name="r" width="3" height="5"/></graph>
    <graph>
      <point name="C" extend="$r.center"/>
      <point name="V1" extend="$r.vertices[1]"/>
      <point name="V2" extend="$r.vertices[2]"/>
      <point name="V3" extend="$r.vertices[3]"/>
      <point name="V4" extend="$r.vertices[4]"/>
    </graph>
    <graph name="g3"><rectangle name="rc" extend="$r"/></graph>
    <graph name="g4" extend="$g3"/>
expect:
    renders:
        r: { vertices: [[0, 0], [3, 0], [3, 5], [0, 5]] }
        g3.rc: { vertices: [[0, 0], [3, 0], [3, 5], [0, 5]] }
        g4.rc: { vertices: [[0, 0], [3, 0], [3, 5], [0, 5]] }
        C: { coords: [1.5, 2.5] }
        V1: { coords: [0, 0] }
        V2: { coords: [3, 0] }
        V3: { coords: [3, 5] }
        V4: { coords: [0, 5] }
    references:
        - { ref: $r.width, value: 3 }
        - { ref: $r.height, value: 5 }
steps:
    - do: drag
      name: r
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [3, -1], [3, 5], [2, 5]] }
              g3.rc: { vertices: [[2, -1], [3, -1], [3, 5], [2, 5]] }
              g4.rc: { vertices: [[2, -1], [3, -1], [3, 5], [2, 5]] }
              C: { coords: [2.5, 2] }
              V1: { coords: [2, -1] }
              V2: { coords: [3, -1] }
              V3: { coords: [3, 5] }
              V4: { coords: [2, 5] }
          references:
              - { ref: $r.width, value: 1 }
              - { ref: $r.height, value: 6 }
    - do: drag
      name: r
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 5], [2, 5]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 5], [2, 5]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 5], [2, 5]] }
              C: { coords: [1, 3.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 5] }
              V4: { coords: [2, 5] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 3 }
    - do: drag
      name: r
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: r
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: r
      to: [[4, 3], [-3, 3], [-3, 5], [4, 5]]
      expect:
          renders:
              r: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g3.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g4.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              C: { coords: [0.5, 4] }
              V1: { coords: [4, 3] }
              V2: { coords: [-3, 3] }
              V3: { coords: [-3, 5] }
              V4: { coords: [4, 5] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: C
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g3.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g4.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              C: { coords: [0, 0] }
              V1: { coords: [3.5, -1] }
              V2: { coords: [-3.5, -1] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [3.5, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V1
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              C: { coords: [-1.75, 0.5] }
              V1: { coords: [0, 0] }
              V2: { coords: [-3.5, 0] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.5 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: r
      part: 3
      to: [-3.5,  1]
      expect:
          renders:
              r: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              C: { coords: [-1.75, 0.5] }
              V1: { coords: [0, 0] }
              V2: { coords: [-3.5, 0] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.5 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: V2
      to: [1, -1]
      expect:
          renders:
              r: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g3.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g4.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              C: { coords: [0.5, 0] }
              V1: { coords: [0, -1] }
              V2: { coords: [1, -1] }
              V3: { coords: [1, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 1 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V3
      to: [2.25, 2.25]
      expect:
          renders:
              r: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g3.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g4.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              C: { coords: [1.125, 0.625] }
              V1: { coords: [0, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, 2.25] }
              V4: { coords: [0, 2.25] }
          references:
              - { ref: $r.width, value: 2.25 }
              - { ref: $r.height, value: 3.25 }
    - do: drag
      name: V4
      to: [-1, -5]
      expect:
          renders:
              r: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g3.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g4.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              C: { coords: [0.625, -3] }
              V1: { coords: [-1, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, -5] }
              V4: { coords: [-1, -5] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: r
      part: 2
      to: [2.25,  -1]
      expect:
          renders:
              r: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g3.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g4.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              C: { coords: [0.625, -3] }
              V1: { coords: [-1, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, -5] }
              V4: { coords: [-1, -5] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      to: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]]
      expect:
          renders:
              r: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              C: { coords: [1.625, 3] }
              V1: { coords: [0, 5] }
              V2: { coords: [3.25, 5] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              C: { coords: [2.625, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [3.25, -1] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 1.25 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g3.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g3.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g3.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      to: [[1, -1], [-6, -1], [-6, 1], [1, 1]]
      expect:
          renders:
              r: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g3.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g4.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              C: { coords: [-2.5, 0] }
              V1: { coords: [1, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [1, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              C: { coords: [-2, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 8 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g4.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g4.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
expectedFailures:
    js:
        ref: "#4390"
        reason: "a point extending a corner (the first, the fourth, or after them the second) moves the rectangle, or keeps its width or height, instead of holding the opposite corner"
        fails:
            - "after step 7 (drag): renders"
            - "after step 7 (drag): $r.width is"
            - "after step 7 (drag): $r.height is"
            - "after step 9 (drag): renders"
            - "after step 9 (drag): $r.height is"
            - "after step 11 (drag): renders"
            - "after step 11 (drag): $r.width is"
    cells:
        ref: "#3369, #4390"
        reason: "a drag of the first, second or fourth corner, or of a point extending the first or fourth, doesn't hold the opposite corner"
        fails:
            - "after step 1 (drag): renders"
            - "after step 1 (drag): $r.width is"
            - "after step 1 (drag): $r.height is"
            - "after step 2 (drag): renders"
            - "after step 2 (drag): $r.height is"
            - "after step 4 (drag): renders"
            - "after step 4 (drag): $r.width is"
            - "after step 7 (drag): renders"
            - "after step 7 (drag): $r.width is"
            - "after step 7 (drag): $r.height is"
            - "after step 9 (drag): renders"
            - "after step 9 (drag): $r.height is"
            - "after step 11 (drag): renders"
            - "after step 11 (drag): $r.width is"
            - "after step 14 (drag): renders"
            - "after step 14 (drag): $r.width is"
            - "after step 14 (drag): $r.height is"
            - "after step 15 (drag): renders"
            - "after step 15 (drag): $r.height is"
            - "after step 17 (drag): renders"
            - "after step 17 (drag): $r.width is"
            - "after step 19 (drag): renders"
            - "after step 19 (drag): $r.width is"
            - "after step 20 (drag): renders"
            - "after step 20 (drag): $r.height is"
            - "after step 22 (drag): renders"
            - "after step 22 (drag): $r.width is"
```

```yaml case
name: a rectangle given by its center alone, dragged by each corner and whole, by points extending its center and each corner, and through its extends
doenetML: |
    <graph><rectangle name="r" center="(-1,5)"/></graph>
    <graph>
      <point name="C" extend="$r.center"/>
      <point name="V1" extend="$r.vertices[1]"/>
      <point name="V2" extend="$r.vertices[2]"/>
      <point name="V3" extend="$r.vertices[3]"/>
      <point name="V4" extend="$r.vertices[4]"/>
    </graph>
    <graph name="g3"><rectangle name="rc" extend="$r"/></graph>
    <graph name="g4" extend="$g3"/>
expect:
    renders:
        r: { vertices: [[-1.5, 4.5], [-0.5, 4.5], [-0.5, 5.5], [-1.5, 5.5]] }
        g3.rc: { vertices: [[-1.5, 4.5], [-0.5, 4.5], [-0.5, 5.5], [-1.5, 5.5]] }
        g4.rc: { vertices: [[-1.5, 4.5], [-0.5, 4.5], [-0.5, 5.5], [-1.5, 5.5]] }
        C: { coords: [-1, 5] }
        V1: { coords: [-1.5, 4.5] }
        V2: { coords: [-0.5, 4.5] }
        V3: { coords: [-0.5, 5.5] }
        V4: { coords: [-1.5, 5.5] }
    references:
        - { ref: $r.width, value: 1 }
        - { ref: $r.height, value: 1 }
steps:
    - do: drag
      name: r
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [-0.5, -1], [-0.5, 5.5], [2, 5.5]] }
              g3.rc: { vertices: [[2, -1], [-0.5, -1], [-0.5, 5.5], [2, 5.5]] }
              g4.rc: { vertices: [[2, -1], [-0.5, -1], [-0.5, 5.5], [2, 5.5]] }
              C: { coords: [0.75, 2.25] }
              V1: { coords: [2, -1] }
              V2: { coords: [-0.5, -1] }
              V3: { coords: [-0.5, 5.5] }
              V4: { coords: [2, 5.5] }
          references:
              - { ref: $r.width, value: 2.5 }
              - { ref: $r.height, value: 6.5 }
    - do: drag
      name: r
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 5.5], [2, 5.5]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 5.5], [2, 5.5]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 5.5], [2, 5.5]] }
              C: { coords: [1, 3.75] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 5.5] }
              V4: { coords: [2, 5.5] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 3.5 }
    - do: drag
      name: r
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: r
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: r
      to: [[4, 3], [-3, 3], [-3, 5], [4, 5]]
      expect:
          renders:
              r: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g3.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g4.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              C: { coords: [0.5, 4] }
              V1: { coords: [4, 3] }
              V2: { coords: [-3, 3] }
              V3: { coords: [-3, 5] }
              V4: { coords: [4, 5] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: C
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g3.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g4.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              C: { coords: [0, 0] }
              V1: { coords: [3.5, -1] }
              V2: { coords: [-3.5, -1] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [3.5, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V1
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              C: { coords: [-1.75, 0.5] }
              V1: { coords: [0, 0] }
              V2: { coords: [-3.5, 0] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.5 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: V2
      to: [1, -1]
      expect:
          renders:
              r: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g3.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g4.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              C: { coords: [0.5, 0] }
              V1: { coords: [0, -1] }
              V2: { coords: [1, -1] }
              V3: { coords: [1, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 1 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V3
      to: [2.25, 2.25]
      expect:
          renders:
              r: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g3.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g4.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              C: { coords: [1.125, 0.625] }
              V1: { coords: [0, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, 2.25] }
              V4: { coords: [0, 2.25] }
          references:
              - { ref: $r.width, value: 2.25 }
              - { ref: $r.height, value: 3.25 }
    - do: drag
      name: V4
      to: [-1, -5]
      expect:
          renders:
              r: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g3.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g4.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              C: { coords: [0.625, -3] }
              V1: { coords: [-1, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, -5] }
              V4: { coords: [-1, -5] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      to: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]]
      expect:
          renders:
              r: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              C: { coords: [1.625, 3] }
              V1: { coords: [0, 5] }
              V2: { coords: [3.25, 5] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              C: { coords: [2.625, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [3.25, -1] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 1.25 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g3.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g3.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g3.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      to: [[1, -1], [-6, -1], [-6, 1], [1, 1]]
      expect:
          renders:
              r: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g3.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g4.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              C: { coords: [-2.5, 0] }
              V1: { coords: [1, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [1, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              C: { coords: [-2, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 8 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g4.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g4.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
```

```yaml case
name: a rectangle given by its center and width, dragged by each corner and whole, by points extending its center and each corner, and through its extends
doenetML: |
    <graph><rectangle name="r" width="-2" center="(-4,2)"/></graph>
    <graph>
      <point name="C" extend="$r.center"/>
      <point name="V1" extend="$r.vertices[1]"/>
      <point name="V2" extend="$r.vertices[2]"/>
      <point name="V3" extend="$r.vertices[3]"/>
      <point name="V4" extend="$r.vertices[4]"/>
    </graph>
    <graph name="g3"><rectangle name="rc" extend="$r"/></graph>
    <graph name="g4" extend="$g3"/>
expect:
    renders:
        r: { vertices: [[-3, 1.5], [-5, 1.5], [-5, 2.5], [-3, 2.5]] }
        g3.rc: { vertices: [[-3, 1.5], [-5, 1.5], [-5, 2.5], [-3, 2.5]] }
        g4.rc: { vertices: [[-3, 1.5], [-5, 1.5], [-5, 2.5], [-3, 2.5]] }
        C: { coords: [-4, 2] }
        V1: { coords: [-3, 1.5] }
        V2: { coords: [-5, 1.5] }
        V3: { coords: [-5, 2.5] }
        V4: { coords: [-3, 2.5] }
    references:
        - { ref: $r.width, value: 2 }
        - { ref: $r.height, value: 1 }
steps:
    - do: drag
      name: r
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [-5, -1], [-5, 2.5], [2, 2.5]] }
              g3.rc: { vertices: [[2, -1], [-5, -1], [-5, 2.5], [2, 2.5]] }
              g4.rc: { vertices: [[2, -1], [-5, -1], [-5, 2.5], [2, 2.5]] }
              C: { coords: [-1.5, 0.75] }
              V1: { coords: [2, -1] }
              V2: { coords: [-5, -1] }
              V3: { coords: [-5, 2.5] }
              V4: { coords: [2, 2.5] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 3.5 }
    - do: drag
      name: r
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 2.5], [2, 2.5]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 2.5], [2, 2.5]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 2.5], [2, 2.5]] }
              C: { coords: [1, 2.25] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 2.5] }
              V4: { coords: [2, 2.5] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 0.5 }
    - do: drag
      name: r
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: r
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: r
      to: [[4, 3], [-3, 3], [-3, 5], [4, 5]]
      expect:
          renders:
              r: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g3.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g4.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              C: { coords: [0.5, 4] }
              V1: { coords: [4, 3] }
              V2: { coords: [-3, 3] }
              V3: { coords: [-3, 5] }
              V4: { coords: [4, 5] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: C
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g3.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g4.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              C: { coords: [0, 0] }
              V1: { coords: [3.5, -1] }
              V2: { coords: [-3.5, -1] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [3.5, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V1
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              C: { coords: [-1.75, 0.5] }
              V1: { coords: [0, 0] }
              V2: { coords: [-3.5, 0] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.5 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: V2
      to: [1, -1]
      expect:
          renders:
              r: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g3.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g4.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              C: { coords: [0.5, 0] }
              V1: { coords: [0, -1] }
              V2: { coords: [1, -1] }
              V3: { coords: [1, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 1 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V3
      to: [2.25, 2.25]
      expect:
          renders:
              r: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g3.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g4.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              C: { coords: [1.125, 0.625] }
              V1: { coords: [0, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, 2.25] }
              V4: { coords: [0, 2.25] }
          references:
              - { ref: $r.width, value: 2.25 }
              - { ref: $r.height, value: 3.25 }
    - do: drag
      name: V4
      to: [-1, -5]
      expect:
          renders:
              r: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g3.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g4.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              C: { coords: [0.625, -3] }
              V1: { coords: [-1, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, -5] }
              V4: { coords: [-1, -5] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      to: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]]
      expect:
          renders:
              r: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              C: { coords: [1.625, 3] }
              V1: { coords: [0, 5] }
              V2: { coords: [3.25, 5] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              C: { coords: [2.625, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [3.25, -1] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 1.25 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g3.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g3.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g3.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      to: [[1, -1], [-6, -1], [-6, 1], [1, 1]]
      expect:
          renders:
              r: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g3.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g4.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              C: { coords: [-2.5, 0] }
              V1: { coords: [1, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [1, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              C: { coords: [-2, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 8 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g4.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g4.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
```

```yaml case
name: a rectangle given by one corner, dragged by each corner and whole, by points extending its center and each corner, and through its extends
doenetML: |
    <graph><rectangle name="r" vertices="(2,3)"/></graph>
    <graph>
      <point name="C" extend="$r.center"/>
      <point name="V1" extend="$r.vertices[1]"/>
      <point name="V2" extend="$r.vertices[2]"/>
      <point name="V3" extend="$r.vertices[3]"/>
      <point name="V4" extend="$r.vertices[4]"/>
    </graph>
    <graph name="g3"><rectangle name="rc" extend="$r"/></graph>
    <graph name="g4" extend="$g3"/>
expect:
    renders:
        r: { vertices: [[2, 3], [3, 3], [3, 4], [2, 4]] }
        g3.rc: { vertices: [[2, 3], [3, 3], [3, 4], [2, 4]] }
        g4.rc: { vertices: [[2, 3], [3, 3], [3, 4], [2, 4]] }
        C: { coords: [2.5, 3.5] }
        V1: { coords: [2, 3] }
        V2: { coords: [3, 3] }
        V3: { coords: [3, 4] }
        V4: { coords: [2, 4] }
    references:
        - { ref: $r.width, value: 1 }
        - { ref: $r.height, value: 1 }
steps:
    - do: drag
      name: r
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [3, -1], [3, 4], [2, 4]] }
              g3.rc: { vertices: [[2, -1], [3, -1], [3, 4], [2, 4]] }
              g4.rc: { vertices: [[2, -1], [3, -1], [3, 4], [2, 4]] }
              C: { coords: [2.5, 1.5] }
              V1: { coords: [2, -1] }
              V2: { coords: [3, -1] }
              V3: { coords: [3, 4] }
              V4: { coords: [2, 4] }
          references:
              - { ref: $r.width, value: 1 }
              - { ref: $r.height, value: 5 }
    - do: drag
      name: r
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 4], [2, 4]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 4], [2, 4]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 4], [2, 4]] }
              C: { coords: [1, 3] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 4] }
              V4: { coords: [2, 4] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: r
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: r
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: r
      to: [[4, 3], [-3, 3], [-3, 5], [4, 5]]
      expect:
          renders:
              r: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g3.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g4.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              C: { coords: [0.5, 4] }
              V1: { coords: [4, 3] }
              V2: { coords: [-3, 3] }
              V3: { coords: [-3, 5] }
              V4: { coords: [4, 5] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: C
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g3.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g4.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              C: { coords: [0, 0] }
              V1: { coords: [3.5, -1] }
              V2: { coords: [-3.5, -1] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [3.5, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V1
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              C: { coords: [-1.75, 0.5] }
              V1: { coords: [0, 0] }
              V2: { coords: [-3.5, 0] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.5 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: r
      part: 3
      to: [-3.5,  1]
      expect:
          renders:
              r: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              C: { coords: [-1.75, 0.5] }
              V1: { coords: [0, 0] }
              V2: { coords: [-3.5, 0] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.5 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: V2
      to: [1, -1]
      expect:
          renders:
              r: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g3.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g4.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              C: { coords: [0.5, 0] }
              V1: { coords: [0, -1] }
              V2: { coords: [1, -1] }
              V3: { coords: [1, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 1 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V3
      to: [2.25, 2.25]
      expect:
          renders:
              r: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g3.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g4.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              C: { coords: [1.125, 0.625] }
              V1: { coords: [0, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, 2.25] }
              V4: { coords: [0, 2.25] }
          references:
              - { ref: $r.width, value: 2.25 }
              - { ref: $r.height, value: 3.25 }
    - do: drag
      name: V4
      to: [-1, -5]
      expect:
          renders:
              r: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g3.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g4.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              C: { coords: [0.625, -3] }
              V1: { coords: [-1, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, -5] }
              V4: { coords: [-1, -5] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: r
      part: 2
      to: [2.25,  -1]
      expect:
          renders:
              r: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g3.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g4.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              C: { coords: [0.625, -3] }
              V1: { coords: [-1, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, -5] }
              V4: { coords: [-1, -5] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      to: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]]
      expect:
          renders:
              r: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              C: { coords: [1.625, 3] }
              V1: { coords: [0, 5] }
              V2: { coords: [3.25, 5] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              C: { coords: [2.625, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [3.25, -1] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 1.25 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g3.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g3.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g3.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      to: [[1, -1], [-6, -1], [-6, 1], [1, 1]]
      expect:
          renders:
              r: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g3.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g4.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              C: { coords: [-2.5, 0] }
              V1: { coords: [1, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [1, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              C: { coords: [-2, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 8 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g4.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g4.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
expectedFailures:
    js:
        ref: "#4390"
        reason: "a point extending a corner (the first, the fourth, or after them the second) moves the rectangle, or keeps its width or height, instead of holding the opposite corner"
        fails:
            - "after step 7 (drag): renders"
            - "after step 7 (drag): $r.width is"
            - "after step 7 (drag): $r.height is"
            - "after step 9 (drag): renders"
            - "after step 9 (drag): $r.height is"
            - "after step 11 (drag): renders"
            - "after step 11 (drag): $r.width is"
    cells:
        ref: "#3369, #4390"
        reason: "a drag of the first, second or fourth corner, or of a point extending the first or fourth, doesn't hold the opposite corner"
        fails:
            - "after step 1 (drag): renders"
            - "after step 1 (drag): $r.height is"
            - "after step 2 (drag): renders"
            - "after step 2 (drag): $r.height is"
            - "after step 4 (drag): renders"
            - "after step 4 (drag): $r.width is"
            - "after step 7 (drag): renders"
            - "after step 7 (drag): $r.width is"
            - "after step 7 (drag): $r.height is"
            - "after step 9 (drag): renders"
            - "after step 9 (drag): $r.height is"
            - "after step 11 (drag): renders"
            - "after step 11 (drag): $r.width is"
            - "after step 14 (drag): renders"
            - "after step 14 (drag): $r.width is"
            - "after step 14 (drag): $r.height is"
            - "after step 15 (drag): renders"
            - "after step 15 (drag): $r.height is"
            - "after step 17 (drag): renders"
            - "after step 17 (drag): $r.width is"
            - "after step 19 (drag): renders"
            - "after step 19 (drag): $r.width is"
            - "after step 20 (drag): renders"
            - "after step 20 (drag): $r.height is"
            - "after step 22 (drag): renders"
            - "after step 22 (drag): $r.width is"
```

```yaml case
name: a rectangle given by one corner and its height, dragged by each corner and whole, by points extending its center and each corner, and through its extends
doenetML: |
    <graph><rectangle name="r" height="6" vertices="(-3,4)"/></graph>
    <graph>
      <point name="C" extend="$r.center"/>
      <point name="V1" extend="$r.vertices[1]"/>
      <point name="V2" extend="$r.vertices[2]"/>
      <point name="V3" extend="$r.vertices[3]"/>
      <point name="V4" extend="$r.vertices[4]"/>
    </graph>
    <graph name="g3"><rectangle name="rc" extend="$r"/></graph>
    <graph name="g4" extend="$g3"/>
expect:
    renders:
        r: { vertices: [[-3, 4], [-2, 4], [-2, 10], [-3, 10]] }
        g3.rc: { vertices: [[-3, 4], [-2, 4], [-2, 10], [-3, 10]] }
        g4.rc: { vertices: [[-3, 4], [-2, 4], [-2, 10], [-3, 10]] }
        C: { coords: [-2.5, 7] }
        V1: { coords: [-3, 4] }
        V2: { coords: [-2, 4] }
        V3: { coords: [-2, 10] }
        V4: { coords: [-3, 10] }
    references:
        - { ref: $r.width, value: 1 }
        - { ref: $r.height, value: 6 }
steps:
    - do: drag
      name: r
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [-2, -1], [-2, 10], [2, 10]] }
              g3.rc: { vertices: [[2, -1], [-2, -1], [-2, 10], [2, 10]] }
              g4.rc: { vertices: [[2, -1], [-2, -1], [-2, 10], [2, 10]] }
              C: { coords: [0, 4.5] }
              V1: { coords: [2, -1] }
              V2: { coords: [-2, -1] }
              V3: { coords: [-2, 10] }
              V4: { coords: [2, 10] }
          references:
              - { ref: $r.width, value: 4 }
              - { ref: $r.height, value: 11 }
    - do: drag
      name: r
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 10], [2, 10]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 10], [2, 10]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 10], [2, 10]] }
              C: { coords: [1, 6] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 10] }
              V4: { coords: [2, 10] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 8 }
    - do: drag
      name: r
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: r
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: r
      to: [[4, 3], [-3, 3], [-3, 5], [4, 5]]
      expect:
          renders:
              r: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g3.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g4.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              C: { coords: [0.5, 4] }
              V1: { coords: [4, 3] }
              V2: { coords: [-3, 3] }
              V3: { coords: [-3, 5] }
              V4: { coords: [4, 5] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: C
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g3.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g4.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              C: { coords: [0, 0] }
              V1: { coords: [3.5, -1] }
              V2: { coords: [-3.5, -1] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [3.5, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V1
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              C: { coords: [-1.75, 0.5] }
              V1: { coords: [0, 0] }
              V2: { coords: [-3.5, 0] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.5 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: r
      part: 3
      to: [-3.5,  1]
      expect:
          renders:
              r: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              C: { coords: [-1.75, 0.5] }
              V1: { coords: [0, 0] }
              V2: { coords: [-3.5, 0] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.5 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: V2
      to: [1, -1]
      expect:
          renders:
              r: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g3.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g4.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              C: { coords: [0.5, 0] }
              V1: { coords: [0, -1] }
              V2: { coords: [1, -1] }
              V3: { coords: [1, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 1 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V3
      to: [2.25, 2.25]
      expect:
          renders:
              r: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g3.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g4.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              C: { coords: [1.125, 0.625] }
              V1: { coords: [0, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, 2.25] }
              V4: { coords: [0, 2.25] }
          references:
              - { ref: $r.width, value: 2.25 }
              - { ref: $r.height, value: 3.25 }
    - do: drag
      name: V4
      to: [-1, -5]
      expect:
          renders:
              r: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g3.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g4.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              C: { coords: [0.625, -3] }
              V1: { coords: [-1, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, -5] }
              V4: { coords: [-1, -5] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: r
      part: 2
      to: [2.25,  -1]
      expect:
          renders:
              r: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g3.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g4.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              C: { coords: [0.625, -3] }
              V1: { coords: [-1, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, -5] }
              V4: { coords: [-1, -5] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      to: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]]
      expect:
          renders:
              r: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              C: { coords: [1.625, 3] }
              V1: { coords: [0, 5] }
              V2: { coords: [3.25, 5] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              C: { coords: [2.625, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [3.25, -1] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 1.25 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g3.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g3.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g3.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      to: [[1, -1], [-6, -1], [-6, 1], [1, 1]]
      expect:
          renders:
              r: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g3.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g4.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              C: { coords: [-2.5, 0] }
              V1: { coords: [1, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [1, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              C: { coords: [-2, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 8 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g4.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g4.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
expectedFailures:
    js:
        ref: "#4390"
        reason: "a point extending a corner (the first, the fourth, or after them the second) moves the rectangle, or keeps its width or height, instead of holding the opposite corner"
        fails:
            - "after step 7 (drag): renders"
            - "after step 7 (drag): $r.width is"
            - "after step 7 (drag): $r.height is"
            - "after step 9 (drag): renders"
            - "after step 9 (drag): $r.height is"
            - "after step 11 (drag): renders"
            - "after step 11 (drag): $r.width is"
    cells:
        ref: "#3369, #4390"
        reason: "a drag of the first, second or fourth corner, or of a point extending the first or fourth, doesn't hold the opposite corner"
        fails:
            - "after step 1 (drag): renders"
            - "after step 1 (drag): $r.width is"
            - "after step 1 (drag): $r.height is"
            - "after step 2 (drag): renders"
            - "after step 2 (drag): $r.height is"
            - "after step 4 (drag): renders"
            - "after step 4 (drag): $r.width is"
            - "after step 7 (drag): renders"
            - "after step 7 (drag): $r.width is"
            - "after step 7 (drag): $r.height is"
            - "after step 9 (drag): renders"
            - "after step 9 (drag): $r.height is"
            - "after step 11 (drag): renders"
            - "after step 11 (drag): $r.width is"
            - "after step 14 (drag): renders"
            - "after step 14 (drag): $r.width is"
            - "after step 14 (drag): $r.height is"
            - "after step 15 (drag): renders"
            - "after step 15 (drag): $r.height is"
            - "after step 17 (drag): renders"
            - "after step 17 (drag): $r.width is"
            - "after step 19 (drag): renders"
            - "after step 19 (drag): $r.width is"
            - "after step 20 (drag): renders"
            - "after step 20 (drag): $r.height is"
            - "after step 22 (drag): renders"
            - "after step 22 (drag): $r.width is"
```

```yaml case
name: a rectangle given by its center, width and height, dragged by each corner and whole, by points extending its center and each corner, and through its extends
doenetML: |
    <graph><rectangle name="r" width="6" height="-3" center="(-3,-4)"/></graph>
    <graph>
      <point name="C" extend="$r.center"/>
      <point name="V1" extend="$r.vertices[1]"/>
      <point name="V2" extend="$r.vertices[2]"/>
      <point name="V3" extend="$r.vertices[3]"/>
      <point name="V4" extend="$r.vertices[4]"/>
    </graph>
    <graph name="g3"><rectangle name="rc" extend="$r"/></graph>
    <graph name="g4" extend="$g3"/>
expect:
    renders:
        r: { vertices: [[-6, -2.5], [0, -2.5], [0, -5.5], [-6, -5.5]] }
        g3.rc: { vertices: [[-6, -2.5], [0, -2.5], [0, -5.5], [-6, -5.5]] }
        g4.rc: { vertices: [[-6, -2.5], [0, -2.5], [0, -5.5], [-6, -5.5]] }
        C: { coords: [-3, -4] }
        V1: { coords: [-6, -2.5] }
        V2: { coords: [0, -2.5] }
        V3: { coords: [0, -5.5] }
        V4: { coords: [-6, -5.5] }
    references:
        - { ref: $r.width, value: 6 }
        - { ref: $r.height, value: 3 }
steps:
    - do: drag
      name: r
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [0, -1], [0, -5.5], [2, -5.5]] }
              g3.rc: { vertices: [[2, -1], [0, -1], [0, -5.5], [2, -5.5]] }
              g4.rc: { vertices: [[2, -1], [0, -1], [0, -5.5], [2, -5.5]] }
              C: { coords: [1, -3.25] }
              V1: { coords: [2, -1] }
              V2: { coords: [0, -1] }
              V3: { coords: [0, -5.5] }
              V4: { coords: [2, -5.5] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 4.5 }
    - do: drag
      name: r
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, -5.5], [2, -5.5]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, -5.5], [2, -5.5]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, -5.5], [2, -5.5]] }
              C: { coords: [1, -1.75] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, -5.5] }
              V4: { coords: [2, -5.5] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 7.5 }
    - do: drag
      name: r
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: r
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: r
      to: [[4, 3], [-3, 3], [-3, 5], [4, 5]]
      expect:
          renders:
              r: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g3.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g4.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              C: { coords: [0.5, 4] }
              V1: { coords: [4, 3] }
              V2: { coords: [-3, 3] }
              V3: { coords: [-3, 5] }
              V4: { coords: [4, 5] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: C
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g3.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g4.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              C: { coords: [0, 0] }
              V1: { coords: [3.5, -1] }
              V2: { coords: [-3.5, -1] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [3.5, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V1
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              C: { coords: [-1.75, 0.5] }
              V1: { coords: [0, 0] }
              V2: { coords: [-3.5, 0] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.5 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: V2
      to: [1, -1]
      expect:
          renders:
              r: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g3.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g4.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              C: { coords: [0.5, 0] }
              V1: { coords: [0, -1] }
              V2: { coords: [1, -1] }
              V3: { coords: [1, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 1 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V3
      to: [2.25, 2.25]
      expect:
          renders:
              r: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g3.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g4.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              C: { coords: [1.125, 0.625] }
              V1: { coords: [0, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, 2.25] }
              V4: { coords: [0, 2.25] }
          references:
              - { ref: $r.width, value: 2.25 }
              - { ref: $r.height, value: 3.25 }
    - do: drag
      name: V4
      to: [-1, -5]
      expect:
          renders:
              r: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g3.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g4.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              C: { coords: [0.625, -3] }
              V1: { coords: [-1, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, -5] }
              V4: { coords: [-1, -5] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      to: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]]
      expect:
          renders:
              r: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              C: { coords: [1.625, 3] }
              V1: { coords: [0, 5] }
              V2: { coords: [3.25, 5] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              C: { coords: [2.625, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [3.25, -1] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 1.25 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g3.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g3.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g3.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      to: [[1, -1], [-6, -1], [-6, 1], [1, 1]]
      expect:
          renders:
              r: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g3.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g4.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              C: { coords: [-2.5, 0] }
              V1: { coords: [1, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [1, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              C: { coords: [-2, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 8 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g4.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g4.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
```

```yaml case
name: a rectangle given by one corner, its width and its height, dragged by each corner and whole, by points extending its center and each corner, and through its extends
doenetML: |
    <graph><rectangle name="r" width="7" height="4" vertices="(-1,2)"/></graph>
    <graph>
      <point name="C" extend="$r.center"/>
      <point name="V1" extend="$r.vertices[1]"/>
      <point name="V2" extend="$r.vertices[2]"/>
      <point name="V3" extend="$r.vertices[3]"/>
      <point name="V4" extend="$r.vertices[4]"/>
    </graph>
    <graph name="g3"><rectangle name="rc" extend="$r"/></graph>
    <graph name="g4" extend="$g3"/>
expect:
    renders:
        r: { vertices: [[-1, 2], [6, 2], [6, 6], [-1, 6]] }
        g3.rc: { vertices: [[-1, 2], [6, 2], [6, 6], [-1, 6]] }
        g4.rc: { vertices: [[-1, 2], [6, 2], [6, 6], [-1, 6]] }
        C: { coords: [2.5, 4] }
        V1: { coords: [-1, 2] }
        V2: { coords: [6, 2] }
        V3: { coords: [6, 6] }
        V4: { coords: [-1, 6] }
    references:
        - { ref: $r.width, value: 7 }
        - { ref: $r.height, value: 4 }
steps:
    - do: drag
      name: r
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [6, -1], [6, 6], [2, 6]] }
              g3.rc: { vertices: [[2, -1], [6, -1], [6, 6], [2, 6]] }
              g4.rc: { vertices: [[2, -1], [6, -1], [6, 6], [2, 6]] }
              C: { coords: [4, 2.5] }
              V1: { coords: [2, -1] }
              V2: { coords: [6, -1] }
              V3: { coords: [6, 6] }
              V4: { coords: [2, 6] }
          references:
              - { ref: $r.width, value: 4 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: r
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 6], [2, 6]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 6], [2, 6]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 6], [2, 6]] }
              C: { coords: [1, 4] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 6] }
              V4: { coords: [2, 6] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: r
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: r
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: r
      to: [[4, 3], [-3, 3], [-3, 5], [4, 5]]
      expect:
          renders:
              r: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g3.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g4.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              C: { coords: [0.5, 4] }
              V1: { coords: [4, 3] }
              V2: { coords: [-3, 3] }
              V3: { coords: [-3, 5] }
              V4: { coords: [4, 5] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: C
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g3.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g4.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              C: { coords: [0, 0] }
              V1: { coords: [3.5, -1] }
              V2: { coords: [-3.5, -1] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [3.5, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V1
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              C: { coords: [-1.75, 0.5] }
              V1: { coords: [0, 0] }
              V2: { coords: [-3.5, 0] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.5 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: r
      part: 3
      to: [-3.5,  1]
      expect:
          renders:
              r: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              C: { coords: [-1.75, 0.5] }
              V1: { coords: [0, 0] }
              V2: { coords: [-3.5, 0] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.5 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: V2
      to: [1, -1]
      expect:
          renders:
              r: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g3.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g4.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              C: { coords: [0.5, 0] }
              V1: { coords: [0, -1] }
              V2: { coords: [1, -1] }
              V3: { coords: [1, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 1 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V3
      to: [2.25, 2.25]
      expect:
          renders:
              r: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g3.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g4.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              C: { coords: [1.125, 0.625] }
              V1: { coords: [0, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, 2.25] }
              V4: { coords: [0, 2.25] }
          references:
              - { ref: $r.width, value: 2.25 }
              - { ref: $r.height, value: 3.25 }
    - do: drag
      name: V4
      to: [-1, -5]
      expect:
          renders:
              r: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g3.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g4.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              C: { coords: [0.625, -3] }
              V1: { coords: [-1, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, -5] }
              V4: { coords: [-1, -5] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: r
      part: 2
      to: [2.25,  -1]
      expect:
          renders:
              r: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g3.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g4.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              C: { coords: [0.625, -3] }
              V1: { coords: [-1, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, -5] }
              V4: { coords: [-1, -5] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      to: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]]
      expect:
          renders:
              r: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              C: { coords: [1.625, 3] }
              V1: { coords: [0, 5] }
              V2: { coords: [3.25, 5] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              C: { coords: [2.625, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [3.25, -1] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 1.25 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g3.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g3.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g3.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      to: [[1, -1], [-6, -1], [-6, 1], [1, 1]]
      expect:
          renders:
              r: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g3.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g4.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              C: { coords: [-2.5, 0] }
              V1: { coords: [1, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [1, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              C: { coords: [-2, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 8 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g4.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g4.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
expectedFailures:
    js:
        ref: "#4390"
        reason: "a point extending a corner (the first, the fourth, or after them the second) moves the rectangle, or keeps its width or height, instead of holding the opposite corner"
        fails:
            - "after step 7 (drag): renders"
            - "after step 7 (drag): $r.width is"
            - "after step 7 (drag): $r.height is"
            - "after step 9 (drag): renders"
            - "after step 9 (drag): $r.height is"
            - "after step 11 (drag): renders"
            - "after step 11 (drag): $r.width is"
    cells:
        ref: "#3369, #4390"
        reason: "a drag of the first, second or fourth corner, or of a point extending the first or fourth, doesn't hold the opposite corner"
        fails:
            - "after step 1 (drag): renders"
            - "after step 1 (drag): $r.width is"
            - "after step 1 (drag): $r.height is"
            - "after step 4 (drag): renders"
            - "after step 4 (drag): $r.width is"
            - "after step 7 (drag): renders"
            - "after step 7 (drag): $r.width is"
            - "after step 7 (drag): $r.height is"
            - "after step 9 (drag): renders"
            - "after step 9 (drag): $r.height is"
            - "after step 11 (drag): renders"
            - "after step 11 (drag): $r.width is"
            - "after step 14 (drag): renders"
            - "after step 14 (drag): $r.width is"
            - "after step 14 (drag): $r.height is"
            - "after step 15 (drag): renders"
            - "after step 15 (drag): $r.height is"
            - "after step 17 (drag): renders"
            - "after step 17 (drag): $r.width is"
            - "after step 19 (drag): renders"
            - "after step 19 (drag): $r.width is"
            - "after step 20 (drag): renders"
            - "after step 20 (drag): $r.height is"
            - "after step 22 (drag): renders"
            - "after step 22 (drag): $r.width is"
```

```yaml case
name: a rectangle given by one corner and its center, dragged by each corner and whole, by points extending its center and each corner, and through its extends
doenetML: |
    <graph><rectangle name="r" vertices="(-2,-4)" center="(1,-1)"/></graph>
    <graph>
      <point name="C" extend="$r.center"/>
      <point name="V1" extend="$r.vertices[1]"/>
      <point name="V2" extend="$r.vertices[2]"/>
      <point name="V3" extend="$r.vertices[3]"/>
      <point name="V4" extend="$r.vertices[4]"/>
    </graph>
    <graph name="g3"><rectangle name="rc" extend="$r"/></graph>
    <graph name="g4" extend="$g3"/>
expect:
    renders:
        r: { vertices: [[-2, -4], [4, -4], [4, 2], [-2, 2]] }
        g3.rc: { vertices: [[-2, -4], [4, -4], [4, 2], [-2, 2]] }
        g4.rc: { vertices: [[-2, -4], [4, -4], [4, 2], [-2, 2]] }
        C: { coords: [1, -1] }
        V1: { coords: [-2, -4] }
        V2: { coords: [4, -4] }
        V3: { coords: [4, 2] }
        V4: { coords: [-2, 2] }
    references:
        - { ref: $r.width, value: 6 }
        - { ref: $r.height, value: 6 }
steps:
    - do: drag
      name: r
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [4, -1], [4, 2], [2, 2]] }
              g3.rc: { vertices: [[2, -1], [4, -1], [4, 2], [2, 2]] }
              g4.rc: { vertices: [[2, -1], [4, -1], [4, 2], [2, 2]] }
              C: { coords: [3, 0.5] }
              V1: { coords: [2, -1] }
              V2: { coords: [4, -1] }
              V3: { coords: [4, 2] }
              V4: { coords: [2, 2] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 3 }
    - do: drag
      name: r
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 2], [2, 2]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 2], [2, 2]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 2], [2, 2]] }
              C: { coords: [1, 2] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 2] }
              V4: { coords: [2, 2] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 0 }
    - do: drag
      name: r
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: r
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: r
      to: [[4, 3], [-3, 3], [-3, 5], [4, 5]]
      expect:
          renders:
              r: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g3.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g4.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              C: { coords: [0.5, 4] }
              V1: { coords: [4, 3] }
              V2: { coords: [-3, 3] }
              V3: { coords: [-3, 5] }
              V4: { coords: [4, 5] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: C
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g3.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g4.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              C: { coords: [0, 0] }
              V1: { coords: [3.5, -1] }
              V2: { coords: [-3.5, -1] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [3.5, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V1
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              C: { coords: [-1.75, 0.5] }
              V1: { coords: [0, 0] }
              V2: { coords: [-3.5, 0] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.5 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: r
      part: 3
      to: [-3.5,  1]
      expect:
          renders:
              r: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              C: { coords: [-1.75, 0.5] }
              V1: { coords: [0, 0] }
              V2: { coords: [-3.5, 0] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.5 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: V2
      to: [1, -1]
      expect:
          renders:
              r: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g3.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g4.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              C: { coords: [0.5, 0] }
              V1: { coords: [0, -1] }
              V2: { coords: [1, -1] }
              V3: { coords: [1, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 1 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V3
      to: [2.25, 2.25]
      expect:
          renders:
              r: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g3.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g4.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              C: { coords: [1.125, 0.625] }
              V1: { coords: [0, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, 2.25] }
              V4: { coords: [0, 2.25] }
          references:
              - { ref: $r.width, value: 2.25 }
              - { ref: $r.height, value: 3.25 }
    - do: drag
      name: V4
      to: [-1, -5]
      expect:
          renders:
              r: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g3.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g4.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              C: { coords: [0.625, -3] }
              V1: { coords: [-1, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, -5] }
              V4: { coords: [-1, -5] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: r
      part: 2
      to: [2.25,  -1]
      expect:
          renders:
              r: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g3.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g4.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              C: { coords: [0.625, -3] }
              V1: { coords: [-1, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, -5] }
              V4: { coords: [-1, -5] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      to: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]]
      expect:
          renders:
              r: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              C: { coords: [1.625, 3] }
              V1: { coords: [0, 5] }
              V2: { coords: [3.25, 5] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              C: { coords: [2.625, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [3.25, -1] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 1.25 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g3.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g3.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g3.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      to: [[1, -1], [-6, -1], [-6, 1], [1, 1]]
      expect:
          renders:
              r: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g3.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g4.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              C: { coords: [-2.5, 0] }
              V1: { coords: [1, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [1, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              C: { coords: [-2, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 8 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g4.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g4.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
expectedFailures:
    js:
        ref: "#4390"
        reason: "a point extending a corner (the first, the fourth, or after them the second) moves the rectangle, or keeps its width or height, instead of holding the opposite corner"
        fails:
            - "after step 7 (drag): renders"
            - "after step 7 (drag): $r.width is"
            - "after step 7 (drag): $r.height is"
            - "after step 9 (drag): renders"
            - "after step 9 (drag): $r.height is"
            - "after step 11 (drag): renders"
            - "after step 11 (drag): $r.width is"
    cells:
        ref: "#3369, #4390"
        reason: "a drag of the first, second or fourth corner, or of a point extending the first or fourth, doesn't hold the opposite corner"
        fails:
            - "after step 1 (drag): renders"
            - "after step 1 (drag): $r.height is"
            - "after step 2 (drag): renders"
            - "after step 2 (drag): $r.height is"
            - "after step 4 (drag): renders"
            - "after step 4 (drag): $r.width is"
            - "after step 7 (drag): renders"
            - "after step 7 (drag): $r.width is"
            - "after step 7 (drag): $r.height is"
            - "after step 9 (drag): renders"
            - "after step 9 (drag): $r.height is"
            - "after step 11 (drag): renders"
            - "after step 11 (drag): $r.width is"
            - "after step 14 (drag): renders"
            - "after step 14 (drag): $r.width is"
            - "after step 14 (drag): $r.height is"
            - "after step 15 (drag): renders"
            - "after step 15 (drag): $r.height is"
            - "after step 17 (drag): renders"
            - "after step 17 (drag): $r.width is"
            - "after step 19 (drag): renders"
            - "after step 19 (drag): $r.width is"
            - "after step 20 (drag): renders"
            - "after step 20 (drag): $r.height is"
            - "after step 22 (drag): renders"
            - "after step 22 (drag): $r.width is"
```

```yaml case
name: a rectangle given by two corners, dragged by each corner and whole, by points extending its center and each corner, and through its extends
doenetML: |
    <graph><rectangle name="r" vertices="(-5,-9) (-1,-2)"/></graph>
    <graph>
      <point name="C" extend="$r.center"/>
      <point name="V1" extend="$r.vertices[1]"/>
      <point name="V2" extend="$r.vertices[2]"/>
      <point name="V3" extend="$r.vertices[3]"/>
      <point name="V4" extend="$r.vertices[4]"/>
    </graph>
    <graph name="g3"><rectangle name="rc" extend="$r"/></graph>
    <graph name="g4" extend="$g3"/>
expect:
    renders:
        r: { vertices: [[-5, -9], [-1, -9], [-1, -2], [-5, -2]] }
        g3.rc: { vertices: [[-5, -9], [-1, -9], [-1, -2], [-5, -2]] }
        g4.rc: { vertices: [[-5, -9], [-1, -9], [-1, -2], [-5, -2]] }
        C: { coords: [-3, -5.5] }
        V1: { coords: [-5, -9] }
        V2: { coords: [-1, -9] }
        V3: { coords: [-1, -2] }
        V4: { coords: [-5, -2] }
    references:
        - { ref: $r.width, value: 4 }
        - { ref: $r.height, value: 7 }
steps:
    - do: drag
      name: r
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [-1, -1], [-1, -2], [2, -2]] }
              g3.rc: { vertices: [[2, -1], [-1, -1], [-1, -2], [2, -2]] }
              g4.rc: { vertices: [[2, -1], [-1, -1], [-1, -2], [2, -2]] }
              C: { coords: [0.5, -1.5] }
              V1: { coords: [2, -1] }
              V2: { coords: [-1, -1] }
              V3: { coords: [-1, -2] }
              V4: { coords: [2, -2] }
          references:
              - { ref: $r.width, value: 3 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: r
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, -2], [2, -2]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, -2], [2, -2]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, -2], [2, -2]] }
              C: { coords: [1, 0] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, -2] }
              V4: { coords: [2, -2] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: r
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: r
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: r
      to: [[4, 3], [-3, 3], [-3, 5], [4, 5]]
      expect:
          renders:
              r: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g3.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              g4.rc: { vertices: [[4, 3], [-3, 3], [-3, 5], [4, 5]] }
              C: { coords: [0.5, 4] }
              V1: { coords: [4, 3] }
              V2: { coords: [-3, 3] }
              V3: { coords: [-3, 5] }
              V4: { coords: [4, 5] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: C
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g3.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              g4.rc: { vertices: [[3.5, -1], [-3.5, -1], [-3.5, 1], [3.5, 1]] }
              C: { coords: [0, 0] }
              V1: { coords: [3.5, -1] }
              V2: { coords: [-3.5, -1] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [3.5, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V1
      to: [0, 0]
      expect:
          renders:
              r: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 0], [-3.5, 0], [-3.5, 1], [0, 1]] }
              C: { coords: [-1.75, 0.5] }
              V1: { coords: [0, 0] }
              V2: { coords: [-3.5, 0] }
              V3: { coords: [-3.5, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.5 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: V2
      to: [1, -1]
      expect:
          renders:
              r: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g3.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              g4.rc: { vertices: [[0, -1], [1, -1], [1, 1], [0, 1]] }
              C: { coords: [0.5, 0] }
              V1: { coords: [0, -1] }
              V2: { coords: [1, -1] }
              V3: { coords: [1, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 1 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: V3
      to: [2.25, 2.25]
      expect:
          renders:
              r: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g3.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              g4.rc: { vertices: [[0, -1], [2.25, -1], [2.25, 2.25], [0, 2.25]] }
              C: { coords: [1.125, 0.625] }
              V1: { coords: [0, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, 2.25] }
              V4: { coords: [0, 2.25] }
          references:
              - { ref: $r.width, value: 2.25 }
              - { ref: $r.height, value: 3.25 }
    - do: drag
      name: V4
      to: [-1, -5]
      expect:
          renders:
              r: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g3.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              g4.rc: { vertices: [[-1, -1], [2.25, -1], [2.25, -5], [-1, -5]] }
              C: { coords: [0.625, -3] }
              V1: { coords: [-1, -1] }
              V2: { coords: [2.25, -1] }
              V3: { coords: [2.25, -5] }
              V4: { coords: [-1, -5] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      to: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]]
      expect:
          renders:
              r: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g3.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              g4.rc: { vertices: [[0, 5], [3.25, 5], [3.25, 1], [0, 1]] }
              C: { coords: [1.625, 3] }
              V1: { coords: [0, 5] }
              V2: { coords: [3.25, 5] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [0, 1] }
          references:
              - { ref: $r.width, value: 3.25 }
              - { ref: $r.height, value: 4 }
    - do: drag
      name: g3.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [3.25, -1], [3.25, 1], [2, 1]] }
              C: { coords: [2.625, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [3.25, -1] }
              V3: { coords: [3.25, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 1.25 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g3.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g3.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g3.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      to: [[1, -1], [-6, -1], [-6, 1], [1, 1]]
      expect:
          renders:
              r: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g3.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              g4.rc: { vertices: [[1, -1], [-6, -1], [-6, 1], [1, 1]] }
              C: { coords: [-2.5, 0] }
              V1: { coords: [1, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [1, 1] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 1
      to: [2, -1]
      expect:
          renders:
              r: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g3.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              g4.rc: { vertices: [[2, -1], [-6, -1], [-6, 1], [2, 1]] }
              C: { coords: [-2, 0] }
              V1: { coords: [2, -1] }
              V2: { coords: [-6, -1] }
              V3: { coords: [-6, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 8 }
              - { ref: $r.height, value: 2 }
    - do: drag
      name: g4.rc
      part: 2
      to: [0, 2]
      expect:
          renders:
              r: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g3.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              g4.rc: { vertices: [[2, 2], [0, 2], [0, 1], [2, 1]] }
              C: { coords: [1, 1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [0, 2] }
              V3: { coords: [0, 1] }
              V4: { coords: [2, 1] }
          references:
              - { ref: $r.width, value: 2 }
              - { ref: $r.height, value: 1 }
    - do: drag
      name: g4.rc
      part: 3
      to: [-4, -5]
      expect:
          renders:
              r: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g3.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              g4.rc: { vertices: [[2, 2], [-4, 2], [-4, -5], [2, -5]] }
              C: { coords: [-1, -1.5] }
              V1: { coords: [2, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, -5] }
              V4: { coords: [2, -5] }
          references:
              - { ref: $r.width, value: 6 }
              - { ref: $r.height, value: 7 }
    - do: drag
      name: g4.rc
      part: 4
      to: [3, 4]
      expect:
          renders:
              r: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g3.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              g4.rc: { vertices: [[3, 2], [-4, 2], [-4, 4], [3, 4]] }
              C: { coords: [-0.5, 3] }
              V1: { coords: [3, 2] }
              V2: { coords: [-4, 2] }
              V3: { coords: [-4, 4] }
              V4: { coords: [3, 4] }
          references:
              - { ref: $r.width, value: 7 }
              - { ref: $r.height, value: 2 }
```

```yaml case
name: in each way it is written, a width or a height typed keeps the center, a whole drag translates it, and a drag of the third corner holds the first
doenetML: |
    <graph>
      <rectangle name="R1" draggable verticesDraggable/>
      <rectangle name="R2" width="4" height="2" draggable verticesDraggable/>
      <rectangle name="R3" width="4" center="(1,3)" draggable verticesDraggable/>
      <rectangle name="R4" center="(1,3)" draggable verticesDraggable/>
      <rectangle name="R5" vertices="(2,3)" draggable verticesDraggable/>
      <rectangle name="R6" vertices="(2,3)" width="5" height="7" draggable verticesDraggable/>
      <rectangle name="R7" vertices="(2,3)" center="(4,5)" draggable verticesDraggable/>
      <rectangle name="R8" vertices="(2,3) (6,9)" draggable verticesDraggable/>
    </graph>
    <mathInput name="w1" bindValueTo="$R1.width"/><mathInput name="h1" bindValueTo="$R1.height"/>
    <mathInput name="w2" bindValueTo="$R2.width"/><mathInput name="h2" bindValueTo="$R2.height"/>
    <mathInput name="w3" bindValueTo="$R3.width"/><mathInput name="h3" bindValueTo="$R3.height"/>
    <mathInput name="w4" bindValueTo="$R4.width"/><mathInput name="h4" bindValueTo="$R4.height"/>
    <mathInput name="w5" bindValueTo="$R5.width"/><mathInput name="h5" bindValueTo="$R5.height"/>
    <mathInput name="w6" bindValueTo="$R6.width"/><mathInput name="h6" bindValueTo="$R6.height"/>
    <mathInput name="w7" bindValueTo="$R7.width"/><mathInput name="h7" bindValueTo="$R7.height"/>
    <mathInput name="w8" bindValueTo="$R8.width"/><mathInput name="h8" bindValueTo="$R8.height"/>
expect:
    renders:
        R1: { vertices: [[0, 0], [1, 0], [1, 1], [0, 1]] }
        R2: { vertices: [[0, 0], [4, 0], [4, 2], [0, 2]] }
        R3: { vertices: [[-1, 2.5], [3, 2.5], [3, 3.5], [-1, 3.5]] }
        R4: { vertices: [[0.5, 2.5], [1.5, 2.5], [1.5, 3.5], [0.5, 3.5]] }
        R5: { vertices: [[2, 3], [3, 3], [3, 4], [2, 4]] }
        R6: { vertices: [[2, 3], [7, 3], [7, 10], [2, 10]] }
        R7: { vertices: [[2, 3], [6, 3], [6, 7], [2, 7]] }
        R8: { vertices: [[2, 3], [6, 3], [6, 9], [2, 9]] }
    references:
        - { ref: $R1.width, value: 1 }
        - { ref: $R1.height, value: 1 }
        - { ref: $R1.center, value: "(1/2,1/2)" }
        - { ref: $R2.width, value: 4 }
        - { ref: $R2.height, value: 2 }
        - { ref: $R2.center, value: "(2,1)" }
        - { ref: $R3.width, value: 4 }
        - { ref: $R3.height, value: 1 }
        - { ref: $R3.center, value: "(1,3)" }
        - { ref: $R4.width, value: 1 }
        - { ref: $R4.height, value: 1 }
        - { ref: $R4.center, value: "(1,3)" }
        - { ref: $R5.width, value: 1 }
        - { ref: $R5.height, value: 1 }
        - { ref: $R5.center, value: "(5/2,7/2)" }
        - { ref: $R6.width, value: 5 }
        - { ref: $R6.height, value: 7 }
        - { ref: $R6.center, value: "(9/2,13/2)" }
        - { ref: $R7.width, value: 4 }
        - { ref: $R7.height, value: 4 }
        - { ref: $R7.center, value: "(4,5)" }
        - { ref: $R8.width, value: 4 }
        - { ref: $R8.height, value: 6 }
        - { ref: $R8.center, value: "(4,6)" }
steps:
    - do: typeMath
      name: w1
      value: "10"
      expect:
          renders:
              R1: { vertices: [[-4.5, 0], [5.5, 0], [5.5, 1], [-4.5, 1]] }
          references:
              - { ref: $R1.width, value: 10 }
              - { ref: $R1.height, value: 1 }
              - { ref: $R1.center, value: "(1/2,1/2)" }
    - do: typeMath
      name: w2
      value: "10"
      expect:
          renders:
              R2: { vertices: [[-3, 0], [7, 0], [7, 2], [-3, 2]] }
          references:
              - { ref: $R2.width, value: 10 }
              - { ref: $R2.height, value: 2 }
              - { ref: $R2.center, value: "(2,1)" }
    - do: typeMath
      name: w3
      value: "10"
      expect:
          renders:
              R3: { vertices: [[-4, 2.5], [6, 2.5], [6, 3.5], [-4, 3.5]] }
          references:
              - { ref: $R3.width, value: 10 }
              - { ref: $R3.height, value: 1 }
              - { ref: $R3.center, value: "(1,3)" }
    - do: typeMath
      name: w4
      value: "10"
      expect:
          renders:
              R4: { vertices: [[-4, 2.5], [6, 2.5], [6, 3.5], [-4, 3.5]] }
          references:
              - { ref: $R4.width, value: 10 }
              - { ref: $R4.height, value: 1 }
              - { ref: $R4.center, value: "(1,3)" }
    - do: typeMath
      name: w5
      value: "10"
      expect:
          renders:
              R5: { vertices: [[-2.5, 3], [7.5, 3], [7.5, 4], [-2.5, 4]] }
          references:
              - { ref: $R5.width, value: 10 }
              - { ref: $R5.height, value: 1 }
              - { ref: $R5.center, value: "(5/2,7/2)" }
    - do: typeMath
      name: w6
      value: "10"
      expect:
          renders:
              R6: { vertices: [[-0.5, 3], [9.5, 3], [9.5, 10], [-0.5, 10]] }
          references:
              - { ref: $R6.width, value: 10 }
              - { ref: $R6.height, value: 7 }
              - { ref: $R6.center, value: "(9/2,13/2)" }
    - do: typeMath
      name: w7
      value: "10"
      expect:
          renders:
              R7: { vertices: [[-1, 3], [9, 3], [9, 7], [-1, 7]] }
          references:
              - { ref: $R7.width, value: 10 }
              - { ref: $R7.height, value: 4 }
              - { ref: $R7.center, value: "(4,5)" }
    - do: typeMath
      name: w8
      value: "10"
      expect:
          renders:
              R8: { vertices: [[-1, 3], [9, 3], [9, 9], [-1, 9]] }
          references:
              - { ref: $R8.width, value: 10 }
              - { ref: $R8.height, value: 6 }
              - { ref: $R8.center, value: "(4,6)" }
    - do: load
      expect:
          renders:
              R1: { vertices: [[0, 0], [1, 0], [1, 1], [0, 1]] }
    - do: typeMath
      name: h1
      value: "12"
      expect:
          renders:
              R1: { vertices: [[0, -5.5], [1, -5.5], [1, 6.5], [0, 6.5]] }
          references:
              - { ref: $R1.width, value: 1 }
              - { ref: $R1.height, value: 12 }
              - { ref: $R1.center, value: "(1/2,1/2)" }
    - do: typeMath
      name: h2
      value: "12"
      expect:
          renders:
              R2: { vertices: [[0, -5], [4, -5], [4, 7], [0, 7]] }
          references:
              - { ref: $R2.width, value: 4 }
              - { ref: $R2.height, value: 12 }
              - { ref: $R2.center, value: "(2,1)" }
    - do: typeMath
      name: h3
      value: "12"
      expect:
          renders:
              R3: { vertices: [[-1, -3], [3, -3], [3, 9], [-1, 9]] }
          references:
              - { ref: $R3.width, value: 4 }
              - { ref: $R3.height, value: 12 }
              - { ref: $R3.center, value: "(1,3)" }
    - do: typeMath
      name: h4
      value: "12"
      expect:
          renders:
              R4: { vertices: [[0.5, -3], [1.5, -3], [1.5, 9], [0.5, 9]] }
          references:
              - { ref: $R4.width, value: 1 }
              - { ref: $R4.height, value: 12 }
              - { ref: $R4.center, value: "(1,3)" }
    - do: typeMath
      name: h5
      value: "12"
      expect:
          renders:
              R5: { vertices: [[2, -2.5], [3, -2.5], [3, 9.5], [2, 9.5]] }
          references:
              - { ref: $R5.width, value: 1 }
              - { ref: $R5.height, value: 12 }
              - { ref: $R5.center, value: "(5/2,7/2)" }
    - do: typeMath
      name: h6
      value: "12"
      expect:
          renders:
              R6: { vertices: [[2, 0.5], [7, 0.5], [7, 12.5], [2, 12.5]] }
          references:
              - { ref: $R6.width, value: 5 }
              - { ref: $R6.height, value: 12 }
              - { ref: $R6.center, value: "(9/2,13/2)" }
    - do: typeMath
      name: h7
      value: "12"
      expect:
          renders:
              R7: { vertices: [[2, -1], [6, -1], [6, 11], [2, 11]] }
          references:
              - { ref: $R7.width, value: 4 }
              - { ref: $R7.height, value: 12 }
              - { ref: $R7.center, value: "(4,5)" }
    - do: typeMath
      name: h8
      value: "12"
      expect:
          renders:
              R8: { vertices: [[2, 0], [6, 0], [6, 12], [2, 12]] }
          references:
              - { ref: $R8.width, value: 4 }
              - { ref: $R8.height, value: 12 }
              - { ref: $R8.center, value: "(4,6)" }
    - do: load
      expect:
          renders:
              R1: { vertices: [[0, 0], [1, 0], [1, 1], [0, 1]] }
    - do: drag
      name: R1
      to: [[5, 3], [6, 3], [6, 4], [5, 4]]
      expect:
          renders:
              R1: { vertices: [[5, 3], [6, 3], [6, 4], [5, 4]] }
          references:
              - { ref: $R1.width, value: 1 }
              - { ref: $R1.height, value: 1 }
              - { ref: $R1.center, value: "(11/2,7/2)" }
    - do: drag
      name: R2
      to: [[5, 3], [9, 3], [9, 5], [5, 5]]
      expect:
          renders:
              R2: { vertices: [[5, 3], [9, 3], [9, 5], [5, 5]] }
          references:
              - { ref: $R2.width, value: 4 }
              - { ref: $R2.height, value: 2 }
              - { ref: $R2.center, value: "(7,4)" }
    - do: drag
      name: R3
      to: [[4, 5.5], [8, 5.5], [8, 6.5], [4, 6.5]]
      expect:
          renders:
              R3: { vertices: [[4, 5.5], [8, 5.5], [8, 6.5], [4, 6.5]] }
          references:
              - { ref: $R3.width, value: 4 }
              - { ref: $R3.height, value: 1 }
              - { ref: $R3.center, value: "(6,6)" }
    - do: drag
      name: R4
      to: [[5.5, 5.5], [6.5, 5.5], [6.5, 6.5], [5.5, 6.5]]
      expect:
          renders:
              R4: { vertices: [[5.5, 5.5], [6.5, 5.5], [6.5, 6.5], [5.5, 6.5]] }
          references:
              - { ref: $R4.width, value: 1 }
              - { ref: $R4.height, value: 1 }
              - { ref: $R4.center, value: "(6,6)" }
    - do: drag
      name: R5
      to: [[7, 6], [8, 6], [8, 7], [7, 7]]
      expect:
          renders:
              R5: { vertices: [[7, 6], [8, 6], [8, 7], [7, 7]] }
          references:
              - { ref: $R5.width, value: 1 }
              - { ref: $R5.height, value: 1 }
              - { ref: $R5.center, value: "(15/2,13/2)" }
    - do: drag
      name: R6
      to: [[7, 6], [12, 6], [12, 13], [7, 13]]
      expect:
          renders:
              R6: { vertices: [[7, 6], [12, 6], [12, 13], [7, 13]] }
          references:
              - { ref: $R6.width, value: 5 }
              - { ref: $R6.height, value: 7 }
              - { ref: $R6.center, value: "(19/2,19/2)" }
    - do: drag
      name: R7
      to: [[7, 6], [11, 6], [11, 10], [7, 10]]
      expect:
          renders:
              R7: { vertices: [[7, 6], [11, 6], [11, 10], [7, 10]] }
          references:
              - { ref: $R7.width, value: 4 }
              - { ref: $R7.height, value: 4 }
              - { ref: $R7.center, value: "(9,8)" }
    - do: drag
      name: R8
      to: [[7, 6], [11, 6], [11, 12], [7, 12]]
      expect:
          renders:
              R8: { vertices: [[7, 6], [11, 6], [11, 12], [7, 12]] }
          references:
              - { ref: $R8.width, value: 4 }
              - { ref: $R8.height, value: 6 }
              - { ref: $R8.center, value: "(9,9)" }
    - do: load
      expect:
          renders:
              R1: { vertices: [[0, 0], [1, 0], [1, 1], [0, 1]] }
    - do: drag
      name: R1
      part: 3
      to: [6, 4]
      expect:
          renders:
              R1: { vertices: [[0, 0], [6, 0], [6, 4], [0, 4]] }
          references:
              - { ref: $R1.width, value: 6 }
              - { ref: $R1.height, value: 4 }
              - { ref: $R1.center, value: "(3,2)" }
    - do: drag
      name: R2
      part: 3
      to: [9, 5]
      expect:
          renders:
              R2: { vertices: [[0, 0], [9, 0], [9, 5], [0, 5]] }
          references:
              - { ref: $R2.width, value: 9 }
              - { ref: $R2.height, value: 5 }
              - { ref: $R2.center, value: "(9/2,5/2)" }
    - do: drag
      name: R3
      part: 3
      to: [8, 6.5]
      expect:
          renders:
              R3: { vertices: [[-1, 2.5], [8, 2.5], [8, 6.5], [-1, 6.5]] }
          references:
              - { ref: $R3.width, value: 9 }
              - { ref: $R3.height, value: 4 }
              - { ref: $R3.center, value: "(7/2,9/2)" }
    - do: drag
      name: R4
      part: 3
      to: [6.5, 6.5]
      expect:
          renders:
              R4: { vertices: [[0.5, 2.5], [6.5, 2.5], [6.5, 6.5], [0.5, 6.5]] }
          references:
              - { ref: $R4.width, value: 6 }
              - { ref: $R4.height, value: 4 }
              - { ref: $R4.center, value: "(7/2,9/2)" }
    - do: drag
      name: R5
      part: 3
      to: [8, 7]
      expect:
          renders:
              R5: { vertices: [[2, 3], [8, 3], [8, 7], [2, 7]] }
          references:
              - { ref: $R5.width, value: 6 }
              - { ref: $R5.height, value: 4 }
              - { ref: $R5.center, value: "(5,5)" }
    - do: drag
      name: R6
      part: 3
      to: [12, 13]
      expect:
          renders:
              R6: { vertices: [[2, 3], [12, 3], [12, 13], [2, 13]] }
          references:
              - { ref: $R6.width, value: 10 }
              - { ref: $R6.height, value: 10 }
              - { ref: $R6.center, value: "(7,8)" }
    - do: drag
      name: R7
      part: 3
      to: [11, 10]
      expect:
          renders:
              R7: { vertices: [[2, 3], [11, 3], [11, 10], [2, 10]] }
          references:
              - { ref: $R7.width, value: 9 }
              - { ref: $R7.height, value: 7 }
              - { ref: $R7.center, value: "(13/2,13/2)" }
    - do: drag
      name: R8
      part: 3
      to: [11, 12]
      expect:
          renders:
              R8: { vertices: [[2, 3], [11, 3], [11, 12], [2, 12]] }
          references:
              - { ref: $R8.width, value: 9 }
              - { ref: $R8.height, value: 9 }
              - { ref: $R8.center, value: "(13/2,15/2)" }
```

```yaml case
principle: [REFERENCES-1.4, REFERENCES-1.5]
name: a chain of extends, each writing a corner, a width or a center, keeps what it writes and passes the rest back, in an extend of their group too
doenetML: |
    <group name="g1">
      <graph><rectangle name="r1"/></graph>
      <graph><rectangle name="r2" extend="$r1" vertices="(3,4)" styleNumber="2"/></graph>
      <graph><rectangle name="r3" extend="$r2" width="5" styleNumber="3"/></graph>
      <graph><rectangle name="r4" extend="$r3" center="(4,5)" styleNumber="4"/></graph>
    </group>
    <group name="g2" extend="$g1"/>
expect:
    renders:
        g1.r1: { vertices: [[0, 0], [1, 0], [1, 1], [0, 1]] }
        g1.r2: { vertices: [[3, 4], [4, 4], [4, 5], [3, 5]] }
        g1.r3: { vertices: [[3, 4], [8, 4], [8, 5], [3, 5]] }
        g1.r4: { vertices: [[3, 4], [5, 4], [5, 6], [3, 6]] }
        g2.r1: { vertices: [[0, 0], [1, 0], [1, 1], [0, 1]] }
        g2.r2: { vertices: [[3, 4], [4, 4], [4, 5], [3, 5]] }
        g2.r3: { vertices: [[3, 4], [8, 4], [8, 5], [3, 5]] }
        g2.r4: { vertices: [[3, 4], [5, 4], [5, 6], [3, 6]] }
    references:
        - { ref: $g1.r1.width, value: 1 }
        - { ref: $g1.r1.height, value: 1 }
        - { ref: $g1.r1.center, value: "(1/2,1/2)" }
        - { ref: $g1.r2.width, value: 1 }
        - { ref: $g1.r2.height, value: 1 }
        - { ref: $g1.r2.center, value: "(7/2,9/2)" }
        - { ref: $g1.r3.width, value: 5 }
        - { ref: $g1.r3.height, value: 1 }
        - { ref: $g1.r3.center, value: "(11/2,9/2)" }
        - { ref: $g1.r4.width, value: 2 }
        - { ref: $g1.r4.height, value: 2 }
        - { ref: $g1.r4.center, value: "(4,5)" }
        - { ref: $g2.r1.width, value: 1 }
        - { ref: $g2.r1.height, value: 1 }
        - { ref: $g2.r1.center, value: "(1/2,1/2)" }
        - { ref: $g2.r2.width, value: 1 }
        - { ref: $g2.r2.height, value: 1 }
        - { ref: $g2.r2.center, value: "(7/2,9/2)" }
        - { ref: $g2.r3.width, value: 5 }
        - { ref: $g2.r3.height, value: 1 }
        - { ref: $g2.r3.center, value: "(11/2,9/2)" }
        - { ref: $g2.r4.width, value: 2 }
        - { ref: $g2.r4.height, value: 2 }
        - { ref: $g2.r4.center, value: "(4,5)" }
steps:
    - do: drag
      name: g1.r1
      to: [[-2, 4], [-1, 4], [-1, 5], [-2, 5]]
      expect:
          renders:
              g1.r1: { vertices: [[-2, 4], [-1, 4], [-1, 5], [-2, 5]] }
              g1.r2: { vertices: [[3, 4], [4, 4], [4, 5], [3, 5]] }
              g1.r3: { vertices: [[3, 4], [8, 4], [8, 5], [3, 5]] }
              g1.r4: { vertices: [[3, 4], [5, 4], [5, 6], [3, 6]] }
              g2.r1: { vertices: [[-2, 4], [-1, 4], [-1, 5], [-2, 5]] }
              g2.r2: { vertices: [[3, 4], [4, 4], [4, 5], [3, 5]] }
              g2.r3: { vertices: [[3, 4], [8, 4], [8, 5], [3, 5]] }
              g2.r4: { vertices: [[3, 4], [5, 4], [5, 6], [3, 6]] }
          references:
              - { ref: $g1.r1.width, value: 1 }
              - { ref: $g1.r1.height, value: 1 }
              - { ref: $g1.r1.center, value: "(-3/2,9/2)" }
              - { ref: $g1.r2.width, value: 1 }
              - { ref: $g1.r2.height, value: 1 }
              - { ref: $g1.r2.center, value: "(7/2,9/2)" }
              - { ref: $g1.r3.width, value: 5 }
              - { ref: $g1.r3.height, value: 1 }
              - { ref: $g1.r3.center, value: "(11/2,9/2)" }
              - { ref: $g1.r4.width, value: 2 }
              - { ref: $g1.r4.height, value: 2 }
              - { ref: $g1.r4.center, value: "(4,5)" }
              - { ref: $g2.r1.width, value: 1 }
              - { ref: $g2.r1.height, value: 1 }
              - { ref: $g2.r1.center, value: "(-3/2,9/2)" }
              - { ref: $g2.r2.width, value: 1 }
              - { ref: $g2.r2.height, value: 1 }
              - { ref: $g2.r2.center, value: "(7/2,9/2)" }
              - { ref: $g2.r3.width, value: 5 }
              - { ref: $g2.r3.height, value: 1 }
              - { ref: $g2.r3.center, value: "(11/2,9/2)" }
              - { ref: $g2.r4.width, value: 2 }
              - { ref: $g2.r4.height, value: 2 }
              - { ref: $g2.r4.center, value: "(4,5)" }
    - do: drag
      name: g2.r1
      part: 1
      to: [1, 8]
      expect:
          renders:
              g1.r1: { vertices: [[1, 8], [-1, 8], [-1, 5], [1, 5]] }
              g1.r2: { vertices: [[3, 4], [1, 4], [1, 1], [3, 1]] }
              g1.r3: { vertices: [[3, 4], [8, 4], [8, 1], [3, 1]] }
              g1.r4: { vertices: [[3, 4], [5, 4], [5, 6], [3, 6]] }
              g2.r1: { vertices: [[1, 8], [-1, 8], [-1, 5], [1, 5]] }
              g2.r2: { vertices: [[3, 4], [1, 4], [1, 1], [3, 1]] }
              g2.r3: { vertices: [[3, 4], [8, 4], [8, 1], [3, 1]] }
              g2.r4: { vertices: [[3, 4], [5, 4], [5, 6], [3, 6]] }
          references:
              - { ref: $g1.r1.width, value: 2 }
              - { ref: $g1.r1.height, value: 3 }
              - { ref: $g1.r1.center, value: "(0,13/2)" }
              - { ref: $g1.r2.width, value: 2 }
              - { ref: $g1.r2.height, value: 3 }
              - { ref: $g1.r2.center, value: "(2,5/2)" }
              - { ref: $g1.r3.width, value: 5 }
              - { ref: $g1.r3.height, value: 3 }
              - { ref: $g1.r3.center, value: "(11/2,5/2)" }
              - { ref: $g1.r4.width, value: 2 }
              - { ref: $g1.r4.height, value: 2 }
              - { ref: $g1.r4.center, value: "(4,5)" }
              - { ref: $g2.r1.width, value: 2 }
              - { ref: $g2.r1.height, value: 3 }
              - { ref: $g2.r1.center, value: "(0,13/2)" }
              - { ref: $g2.r2.width, value: 2 }
              - { ref: $g2.r2.height, value: 3 }
              - { ref: $g2.r2.center, value: "(2,5/2)" }
              - { ref: $g2.r3.width, value: 5 }
              - { ref: $g2.r3.height, value: 3 }
              - { ref: $g2.r3.center, value: "(11/2,5/2)" }
              - { ref: $g2.r4.width, value: 2 }
              - { ref: $g2.r4.height, value: 2 }
              - { ref: $g2.r4.center, value: "(4,5)" }
    - do: drag
      name: g1.r2
      part: 1
      to: [-5, -2]
      expect:
          renders:
              g1.r1: { vertices: [[1, 8], [7, 8], [7, 11], [1, 11]] }
              g1.r2: { vertices: [[-5, -2], [1, -2], [1, 1], [-5, 1]] }
              g1.r3: { vertices: [[-5, -2], [0, -2], [0, 1], [-5, 1]] }
              g1.r4: { vertices: [[-5, -2], [13, -2], [13, 12], [-5, 12]] }
              g2.r1: { vertices: [[1, 8], [7, 8], [7, 11], [1, 11]] }
              g2.r2: { vertices: [[-5, -2], [1, -2], [1, 1], [-5, 1]] }
              g2.r3: { vertices: [[-5, -2], [0, -2], [0, 1], [-5, 1]] }
              g2.r4: { vertices: [[-5, -2], [13, -2], [13, 12], [-5, 12]] }
          references:
              - { ref: $g1.r1.width, value: 6 }
              - { ref: $g1.r1.height, value: 3 }
              - { ref: $g1.r1.center, value: "(4,19/2)" }
              - { ref: $g1.r2.width, value: 6 }
              - { ref: $g1.r2.height, value: 3 }
              - { ref: $g1.r2.center, value: "(-2,-1/2)" }
              - { ref: $g1.r3.width, value: 5 }
              - { ref: $g1.r3.height, value: 3 }
              - { ref: $g1.r3.center, value: "(-5/2,-1/2)" }
              - { ref: $g1.r4.width, value: 18 }
              - { ref: $g1.r4.height, value: 14 }
              - { ref: $g1.r4.center, value: "(4,5)" }
              - { ref: $g2.r1.width, value: 6 }
              - { ref: $g2.r1.height, value: 3 }
              - { ref: $g2.r1.center, value: "(4,19/2)" }
              - { ref: $g2.r2.width, value: 6 }
              - { ref: $g2.r2.height, value: 3 }
              - { ref: $g2.r2.center, value: "(-2,-1/2)" }
              - { ref: $g2.r3.width, value: 5 }
              - { ref: $g2.r3.height, value: 3 }
              - { ref: $g2.r3.center, value: "(-5/2,-1/2)" }
              - { ref: $g2.r4.width, value: 18 }
              - { ref: $g2.r4.height, value: 14 }
              - { ref: $g2.r4.center, value: "(4,5)" }
    - do: drag
      name: g2.r2
      part: 2
      to: [-3, 3]
      expect:
          renders:
              g1.r1: { vertices: [[1, 8], [3, 8], [3, 6], [1, 6]] }
              g1.r2: { vertices: [[-5, 3], [-3, 3], [-3, 1], [-5, 1]] }
              g1.r3: { vertices: [[-5, 3], [0, 3], [0, 1], [-5, 1]] }
              g1.r4: { vertices: [[-5, 3], [13, 3], [13, 7], [-5, 7]] }
              g2.r1: { vertices: [[1, 8], [3, 8], [3, 6], [1, 6]] }
              g2.r2: { vertices: [[-5, 3], [-3, 3], [-3, 1], [-5, 1]] }
              g2.r3: { vertices: [[-5, 3], [0, 3], [0, 1], [-5, 1]] }
              g2.r4: { vertices: [[-5, 3], [13, 3], [13, 7], [-5, 7]] }
          references:
              - { ref: $g1.r1.width, value: 2 }
              - { ref: $g1.r1.height, value: 2 }
              - { ref: $g1.r1.center, value: "(2,7)" }
              - { ref: $g1.r2.width, value: 2 }
              - { ref: $g1.r2.height, value: 2 }
              - { ref: $g1.r2.center, value: "(-4,2)" }
              - { ref: $g1.r3.width, value: 5 }
              - { ref: $g1.r3.height, value: 2 }
              - { ref: $g1.r3.center, value: "(-5/2,2)" }
              - { ref: $g1.r4.width, value: 18 }
              - { ref: $g1.r4.height, value: 4 }
              - { ref: $g1.r4.center, value: "(4,5)" }
              - { ref: $g2.r1.width, value: 2 }
              - { ref: $g2.r1.height, value: 2 }
              - { ref: $g2.r1.center, value: "(2,7)" }
              - { ref: $g2.r2.width, value: 2 }
              - { ref: $g2.r2.height, value: 2 }
              - { ref: $g2.r2.center, value: "(-4,2)" }
              - { ref: $g2.r3.width, value: 5 }
              - { ref: $g2.r3.height, value: 2 }
              - { ref: $g2.r3.center, value: "(-5/2,2)" }
              - { ref: $g2.r4.width, value: 18 }
              - { ref: $g2.r4.height, value: 4 }
              - { ref: $g2.r4.center, value: "(4,5)" }
    - do: drag
      name: g1.r3
      part: 3
      to: [-8, -6]
      expect:
          renders:
              g1.r1: { vertices: [[1, 8], [3, 8], [3, -1], [1, -1]] }
              g1.r2: { vertices: [[-5, 3], [-3, 3], [-3, -6], [-5, -6]] }
              g1.r3: { vertices: [[-5, 3], [-8, 3], [-8, -6], [-5, -6]] }
              g1.r4: { vertices: [[-5, 3], [13, 3], [13, 7], [-5, 7]] }
              g2.r1: { vertices: [[1, 8], [3, 8], [3, -1], [1, -1]] }
              g2.r2: { vertices: [[-5, 3], [-3, 3], [-3, -6], [-5, -6]] }
              g2.r3: { vertices: [[-5, 3], [-8, 3], [-8, -6], [-5, -6]] }
              g2.r4: { vertices: [[-5, 3], [13, 3], [13, 7], [-5, 7]] }
          references:
              - { ref: $g1.r1.width, value: 2 }
              - { ref: $g1.r1.height, value: 9 }
              - { ref: $g1.r1.center, value: "(2,7/2)" }
              - { ref: $g1.r2.width, value: 2 }
              - { ref: $g1.r2.height, value: 9 }
              - { ref: $g1.r2.center, value: "(-4,-3/2)" }
              - { ref: $g1.r3.width, value: 3 }
              - { ref: $g1.r3.height, value: 9 }
              - { ref: $g1.r3.center, value: "(-13/2,-3/2)" }
              - { ref: $g1.r4.width, value: 18 }
              - { ref: $g1.r4.height, value: 4 }
              - { ref: $g1.r4.center, value: "(4,5)" }
              - { ref: $g2.r1.width, value: 2 }
              - { ref: $g2.r1.height, value: 9 }
              - { ref: $g2.r1.center, value: "(2,7/2)" }
              - { ref: $g2.r2.width, value: 2 }
              - { ref: $g2.r2.height, value: 9 }
              - { ref: $g2.r2.center, value: "(-4,-3/2)" }
              - { ref: $g2.r3.width, value: 3 }
              - { ref: $g2.r3.height, value: 9 }
              - { ref: $g2.r3.center, value: "(-13/2,-3/2)" }
              - { ref: $g2.r4.width, value: 18 }
              - { ref: $g2.r4.height, value: 4 }
              - { ref: $g2.r4.center, value: "(4,5)" }
    - do: drag
      name: g2.r3
      part: 4
      to: [7, -5]
      expect:
          renders:
              g1.r1: { vertices: [[1, 8], [3, 8], [3, 0], [1, 0]] }
              g1.r2: { vertices: [[7, 3], [9, 3], [9, -5], [7, -5]] }
              g1.r3: { vertices: [[7, 3], [-8, 3], [-8, -5], [7, -5]] }
              g1.r4: { vertices: [[7, 3], [1, 3], [1, 7], [7, 7]] }
              g2.r1: { vertices: [[1, 8], [3, 8], [3, 0], [1, 0]] }
              g2.r2: { vertices: [[7, 3], [9, 3], [9, -5], [7, -5]] }
              g2.r3: { vertices: [[7, 3], [-8, 3], [-8, -5], [7, -5]] }
              g2.r4: { vertices: [[7, 3], [1, 3], [1, 7], [7, 7]] }
          references:
              - { ref: $g1.r1.width, value: 2 }
              - { ref: $g1.r1.height, value: 8 }
              - { ref: $g1.r1.center, value: "(2,4)" }
              - { ref: $g1.r2.width, value: 2 }
              - { ref: $g1.r2.height, value: 8 }
              - { ref: $g1.r2.center, value: "(8,-1)" }
              - { ref: $g1.r3.width, value: 15 }
              - { ref: $g1.r3.height, value: 8 }
              - { ref: $g1.r3.center, value: "(-1/2,-1)" }
              - { ref: $g1.r4.width, value: 6 }
              - { ref: $g1.r4.height, value: 4 }
              - { ref: $g1.r4.center, value: "(4,5)" }
              - { ref: $g2.r1.width, value: 2 }
              - { ref: $g2.r1.height, value: 8 }
              - { ref: $g2.r1.center, value: "(2,4)" }
              - { ref: $g2.r2.width, value: 2 }
              - { ref: $g2.r2.height, value: 8 }
              - { ref: $g2.r2.center, value: "(8,-1)" }
              - { ref: $g2.r3.width, value: 15 }
              - { ref: $g2.r3.height, value: 8 }
              - { ref: $g2.r3.center, value: "(-1/2,-1)" }
              - { ref: $g2.r4.width, value: 6 }
              - { ref: $g2.r4.height, value: 4 }
              - { ref: $g2.r4.center, value: "(4,5)" }
    - do: drag
      name: g1.r4
      part: 2
      to: [-9, 8]
      expect:
          renders:
              g1.r1: { vertices: [[1, 8], [3, 8], [3, 0], [1, 0]] }
              g1.r2: { vertices: [[7, 8], [9, 8], [9, 0], [7, 0]] }
              g1.r3: { vertices: [[7, 8], [-8, 8], [-8, 0], [7, 0]] }
              g1.r4: { vertices: [[7, 8], [-9, 8], [-9, 7], [7, 7]] }
              g2.r1: { vertices: [[1, 8], [3, 8], [3, 0], [1, 0]] }
              g2.r2: { vertices: [[7, 8], [9, 8], [9, 0], [7, 0]] }
              g2.r3: { vertices: [[7, 8], [-8, 8], [-8, 0], [7, 0]] }
              g2.r4: { vertices: [[7, 8], [-9, 8], [-9, 7], [7, 7]] }
          references:
              - { ref: $g1.r1.width, value: 2 }
              - { ref: $g1.r1.height, value: 8 }
              - { ref: $g1.r1.center, value: "(2,4)" }
              - { ref: $g1.r2.width, value: 2 }
              - { ref: $g1.r2.height, value: 8 }
              - { ref: $g1.r2.center, value: "(8,4)" }
              - { ref: $g1.r3.width, value: 15 }
              - { ref: $g1.r3.height, value: 8 }
              - { ref: $g1.r3.center, value: "(-1/2,4)" }
              - { ref: $g1.r4.width, value: 16 }
              - { ref: $g1.r4.height, value: 1 }
              - { ref: $g1.r4.center, value: "(-1,15/2)" }
              - { ref: $g2.r1.width, value: 2 }
              - { ref: $g2.r1.height, value: 8 }
              - { ref: $g2.r1.center, value: "(2,4)" }
              - { ref: $g2.r2.width, value: 2 }
              - { ref: $g2.r2.height, value: 8 }
              - { ref: $g2.r2.center, value: "(8,4)" }
              - { ref: $g2.r3.width, value: 15 }
              - { ref: $g2.r3.height, value: 8 }
              - { ref: $g2.r3.center, value: "(-1/2,4)" }
              - { ref: $g2.r4.width, value: 16 }
              - { ref: $g2.r4.height, value: 1 }
              - { ref: $g2.r4.center, value: "(-1,15/2)" }
    - do: drag
      name: g1.r4
      part: 3
      to: [2, -5]
      expect:
          renders:
              g1.r1: { vertices: [[1, 8], [3, 8], [3, 0], [1, 0]] }
              g1.r2: { vertices: [[7, 8], [9, 8], [9, 0], [7, 0]] }
              g1.r3: { vertices: [[7, 8], [-8, 8], [-8, 0], [7, 0]] }
              g1.r4: { vertices: [[7, 8], [2, 8], [2, -5], [7, -5]] }
              g2.r1: { vertices: [[1, 8], [3, 8], [3, 0], [1, 0]] }
              g2.r2: { vertices: [[7, 8], [9, 8], [9, 0], [7, 0]] }
              g2.r3: { vertices: [[7, 8], [-8, 8], [-8, 0], [7, 0]] }
              g2.r4: { vertices: [[7, 8], [2, 8], [2, -5], [7, -5]] }
          references:
              - { ref: $g1.r1.width, value: 2 }
              - { ref: $g1.r1.height, value: 8 }
              - { ref: $g1.r1.center, value: "(2,4)" }
              - { ref: $g1.r2.width, value: 2 }
              - { ref: $g1.r2.height, value: 8 }
              - { ref: $g1.r2.center, value: "(8,4)" }
              - { ref: $g1.r3.width, value: 15 }
              - { ref: $g1.r3.height, value: 8 }
              - { ref: $g1.r3.center, value: "(-1/2,4)" }
              - { ref: $g1.r4.width, value: 5 }
              - { ref: $g1.r4.height, value: 13 }
              - { ref: $g1.r4.center, value: "(9/2,3/2)" }
              - { ref: $g2.r1.width, value: 2 }
              - { ref: $g2.r1.height, value: 8 }
              - { ref: $g2.r1.center, value: "(2,4)" }
              - { ref: $g2.r2.width, value: 2 }
              - { ref: $g2.r2.height, value: 8 }
              - { ref: $g2.r2.center, value: "(8,4)" }
              - { ref: $g2.r3.width, value: 15 }
              - { ref: $g2.r3.height, value: 8 }
              - { ref: $g2.r3.center, value: "(-1/2,4)" }
              - { ref: $g2.r4.width, value: 5 }
              - { ref: $g2.r4.height, value: 13 }
              - { ref: $g2.r4.center, value: "(9/2,3/2)" }
expectedFailures:
    cells:
        ref: "#3369"
        reason: "a drag of the first corner translates the rectangle, and after earlier drags a corner dragged moves the opposite corner too, so its width, height and center are those of where it is drawn"
        fails:
            - "after step 2 (drag): renders"
            - "after step 2 (drag): $g1.r1.width is"
            - "after step 2 (drag): $g1.r1.height is"
            - "after step 2 (drag): $g1.r1.center is"
            - "after step 2 (drag): $g1.r2.width is"
            - "after step 2 (drag): $g1.r2.height is"
            - "after step 2 (drag): $g1.r2.center is"
            - "after step 2 (drag): $g1.r3.height is"
            - "after step 2 (drag): $g1.r3.center is"
            - "after step 2 (drag): $g2.r1.width is"
            - "after step 2 (drag): $g2.r1.height is"
            - "after step 2 (drag): $g2.r1.center is"
            - "after step 2 (drag): $g2.r2.width is"
            - "after step 2 (drag): $g2.r2.height is"
            - "after step 2 (drag): $g2.r2.center is"
            - "after step 2 (drag): $g2.r3.height is"
            - "after step 2 (drag): $g2.r3.center is"
            - "after step 3 (drag): renders"
            - "after step 3 (drag): $g1.r1.width is"
            - "after step 3 (drag): $g1.r1.height is"
            - "after step 3 (drag): $g1.r1.center is"
            - "after step 3 (drag): $g1.r2.width is"
            - "after step 3 (drag): $g1.r2.height is"
            - "after step 3 (drag): $g1.r2.center is"
            - "after step 3 (drag): $g1.r3.height is"
            - "after step 3 (drag): $g1.r3.center is"
            - "after step 3 (drag): $g2.r1.width is"
            - "after step 3 (drag): $g2.r1.height is"
            - "after step 3 (drag): $g2.r1.center is"
            - "after step 3 (drag): $g2.r2.width is"
            - "after step 3 (drag): $g2.r2.height is"
            - "after step 3 (drag): $g2.r2.center is"
            - "after step 3 (drag): $g2.r3.height is"
            - "after step 3 (drag): $g2.r3.center is"
            - "after step 4 (drag): renders"
            - "after step 4 (drag): $g1.r1.height is"
            - "after step 4 (drag): $g1.r1.center is"
            - "after step 4 (drag): $g1.r2.height is"
            - "after step 4 (drag): $g1.r2.center is"
            - "after step 4 (drag): $g1.r3.height is"
            - "after step 4 (drag): $g1.r3.center is"
            - "after step 4 (drag): $g2.r1.height is"
            - "after step 4 (drag): $g2.r1.center is"
            - "after step 4 (drag): $g2.r2.height is"
            - "after step 4 (drag): $g2.r2.center is"
            - "after step 4 (drag): $g2.r3.height is"
            - "after step 4 (drag): $g2.r3.center is"
            - "after step 6 (drag): renders"
            - "after step 6 (drag): $g1.r3.width is"
            - "after step 6 (drag): $g1.r3.center is"
            - "after step 6 (drag): $g2.r3.width is"
            - "after step 6 (drag): $g2.r3.center is"
            - "after step 7 (drag): renders"
            - "after step 7 (drag): $g1.r3.width is"
            - "after step 7 (drag): $g1.r3.center is"
            - "after step 7 (drag): $g1.r4.height is"
            - "after step 7 (drag): $g1.r4.center is"
            - "after step 7 (drag): $g2.r3.width is"
            - "after step 7 (drag): $g2.r3.center is"
            - "after step 7 (drag): $g2.r4.height is"
            - "after step 7 (drag): $g2.r4.center is"
            - "after step 8 (drag): renders"
            - "after step 8 (drag): $g1.r3.width is"
            - "after step 8 (drag): $g1.r3.center is"
            - "after step 8 (drag): $g2.r3.width is"
            - "after step 8 (drag): $g2.r3.center is"
            - "after the load: unexpected warning cells-ignored-attribute at \"<rectangle name=\\\"r4\\\" extend=\\\"$r3\\\" center=\\\"(4,5)\\\" styleNumber=\\\"4\\\"/>\""
            - "after step 1 (drag): unexpected warning cells-ignored-attribute at \"<rectangle name=\\\"r4\\\" extend=\\\"$r3\\\" center=\\\"(4,5)\\\" styleNumber=\\\"4\\\"/>\""
            - "after step 2 (drag): unexpected warning cells-ignored-attribute at \"<rectangle name=\\\"r4\\\" extend=\\\"$r3\\\" center=\\\"(4,5)\\\" styleNumber=\\\"4\\\"/>\""
            - "after step 3 (drag): unexpected warning cells-ignored-attribute at \"<rectangle name=\\\"r4\\\" extend=\\\"$r3\\\" center=\\\"(4,5)\\\" styleNumber=\\\"4\\\"/>\""
            - "after step 4 (drag): unexpected warning cells-ignored-attribute at \"<rectangle name=\\\"r4\\\" extend=\\\"$r3\\\" center=\\\"(4,5)\\\" styleNumber=\\\"4\\\"/>\""
            - "after step 5 (drag): unexpected warning cells-ignored-attribute at \"<rectangle name=\\\"r4\\\" extend=\\\"$r3\\\" center=\\\"(4,5)\\\" styleNumber=\\\"4\\\"/>\""
            - "after step 6 (drag): unexpected warning cells-ignored-attribute at \"<rectangle name=\\\"r4\\\" extend=\\\"$r3\\\" center=\\\"(4,5)\\\" styleNumber=\\\"4\\\"/>\""
            - "after step 7 (drag): unexpected warning cells-ignored-attribute at \"<rectangle name=\\\"r4\\\" extend=\\\"$r3\\\" center=\\\"(4,5)\\\" styleNumber=\\\"4\\\"/>\""
            - "after step 8 (drag): unexpected warning cells-ignored-attribute at \"<rectangle name=\\\"r4\\\" extend=\\\"$r3\\\" center=\\\"(4,5)\\\" styleNumber=\\\"4\\\"/>\""
```

```yaml case
name: a rectangle whose height reads its own width, or whose width reads its height, is translated by a whole drag
doenetML: |
    <graph>
      <rectangle name="a" width="4" height="$a.width" draggable/>
      <rectangle name="b" width="4" height="$b.width" draggable/>
      <rectangle name="c" vertices="(2,3)" width="4" height="$c.width" draggable verticesDraggable/>
      <rectangle name="d" center="(1,2)" width="4" height="$d.width" draggable verticesDraggable/>
      <rectangle name="e" height="4" width="$e.height" draggable/>
    </graph>
expect:
    renders:
        a: { vertices: [[0, 0], [4, 0], [4, 4], [0, 4]] }
        c: { vertices: [[2, 3], [6, 3], [6, 7], [2, 7]] }
        d: { vertices: [[-1, 0], [3, 0], [3, 4], [-1, 4]] }
        e: { vertices: [[0, 0], [4, 0], [4, 4], [0, 4]] }
    references:
        - { ref: $a.width, value: 4 }
        - { ref: $a.height, value: 4 }
        - { ref: $a.center, value: "(2,2)" }
        - { ref: $c.width, value: 4 }
        - { ref: $c.height, value: 4 }
        - { ref: $c.center, value: "(4,5)" }
        - { ref: $d.width, value: 4 }
        - { ref: $d.height, value: 4 }
        - { ref: $d.center, value: "(1,2)" }
        - { ref: $e.width, value: 4 }
        - { ref: $e.height, value: 4 }
        - { ref: $e.center, value: "(2,2)" }
steps:
    - do: drag
      name: a
      to: [[5, 3], [9, 3], [9, 7], [5, 7]]
      expect:
          renders:
              a: { vertices: [[5, 3], [9, 3], [9, 7], [5, 7]] }
          references:
              - { ref: $a.width, value: 4 }
              - { ref: $a.height, value: 4 }
              - { ref: $a.center, value: "(7,5)" }
    - do: drag
      name: b
      to: [[0.1, 0.1], [4.1, 0.1], [4.1, 4.1], [0.1, 4.1]]
      expect:
          renders:
              b: { vertices: [[0.1, 0.1], [4.1, 0.1], [4.1, 4.1], [0.1, 4.1]] }
          references:
              - { ref: $b.width, value: 4 }
              - { ref: $b.height, value: 4 }
              - { ref: $b.center, value: "(21/10,21/10)" }
    - do: drag
      name: c
      to: [[7, 6], [11, 6], [11, 10], [7, 10]]
      expect:
          renders:
              c: { vertices: [[7, 6], [11, 6], [11, 10], [7, 10]] }
          references:
              - { ref: $c.width, value: 4 }
              - { ref: $c.height, value: 4 }
              - { ref: $c.center, value: "(9,8)" }
    - do: drag
      name: d
      to: [[4, 3], [8, 3], [8, 7], [4, 7]]
      expect:
          renders:
              d: { vertices: [[4, 3], [8, 3], [8, 7], [4, 7]] }
          references:
              - { ref: $d.width, value: 4 }
              - { ref: $d.height, value: 4 }
              - { ref: $d.center, value: "(6,5)" }
    - do: drag
      name: e
      to: [[5, 3], [9, 3], [9, 7], [5, 7]]
      expect:
          renders:
              e: { vertices: [[5, 3], [9, 3], [9, 7], [5, 7]] }
          references:
              - { ref: $e.width, value: 4 }
              - { ref: $e.height, value: 4 }
              - { ref: $e.center, value: "(7,5)" }
```

### rectangle.rigid: a `rigid` rectangle is only moved; one with `preserveSimilarity` is scaled

**Statement.** A rectangle stays upright, so `rigid` and `preserveSimilarity` (polygon.rigid) never
turn it: dragged by its first corner, a `rigid` rectangle is translated so that corner is where it
was dropped, and one with `preserveSimilarity` is scaled about its center, or about the vertex or
the point `rotateAround` names (`rotationVertex`, `rotationCenter`), and only down to where the
dragged corner is `minShrink` from that center (INTERACTION-1.4). A drag that no such move can end,
as when a corner is written from a point held in place, leaves it where it was. Which corners offer a handle is
open (#3804), so the cases drag only the first corner and check no `verticesMovable`.

```yaml case
name: by its first corner, a rigid rectangle is translated and one with preserveSimilarity scaled
doenetML: |
    <graph>
      <rectangle name="r" rigid/>
      <rectangle name="s" preserveSimilarity center="(0,0)" width="2" height="2"/>
    </graph>
expect:
    renders:
        r: { vertices: [[0, 0], [1, 0], [1, 1], [0, 1]] }
steps:
    - do: drag
      name: r
      part: 1
      to: [4, 4]
      expect:
          renders:
              r: { vertices: [[4, 4], [5, 4], [5, 5], [4, 5]] }
          references:
              - { ref: $r.width, value: 1 }
    - do: drag
      name: s
      part: 1
      to: [-2, -2]
      expect:
          renders:
              s: { vertices: [[-2, -2], [2, -2], [2, 2], [-2, 2]] }
expectedFailures:
    cells:
        ref: "#4063, #3369"
        reason: "rigid and preserveSimilarity are unsupported on a rectangle: a corner drag resizes it (step 1 passes only since a first-corner drag translates any rectangle, #3369)"
        fails:
            - "after step 2 (drag): renders s: vertices"
            - 'after the load: unexpected error cells-unsupported-attribute at "rigid"'
            - 'after the load: unexpected error cells-unsupported-attribute at "preserveSimilarity"'
            - 'after step 1 (drag): unexpected error cells-unsupported-attribute at "rigid"'
            - 'after step 1 (drag): unexpected error cells-unsupported-attribute at "preserveSimilarity"'
            - 'after step 2 (drag): unexpected error cells-unsupported-attribute at "rigid"'
            - 'after step 2 (drag): unexpected error cells-unsupported-attribute at "preserveSimilarity"'
```

```yaml case
name: with preserveSimilarity it scales about the vertex or the point rotateAround names, and only down to minShrink
doenetML: |
    <graph>
      <rectangle name="s" preserveSimilarity minShrink="1.4142135623730951" center="(0,0)" width="4" height="4"/>
      <rectangle name="t" preserveSimilarity rotateAround="vertex" rotationVertex="2" vertices="(0,0) (2,2)"/>
      <rectangle name="u" preserveSimilarity rotateAround="point" rotationCenter="(2,0)" vertices="(0,0) (2,2)"/>
    </graph>
expect: {}
steps:
    - do: drag
      name: s
      part: 1
      to: [-0.2, -0.2]
      expect:
          renders:
              s: { vertices: [[-1, -1], [1, -1], [1, 1], [-1, 1]] }
    - do: drag
      name: t
      part: 1
      to: [-2, 0]
      expect:
          renders:
              t: { vertices: [[-2, 0], [2, 0], [2, 4], [-2, 4]] }
    - do: drag
      name: u
      part: 1
      to: [-2, 0]
      expect:
          renders:
              u: { vertices: [[-2, 0], [2, 0], [2, 4], [-2, 4]] }
expectedFailures:
    js:
        ref: "#4143"
        reason: "a corner drag with rotateAround=\"point\" throws"
        fails:
            - 'after step 3 (drag): Error: The core refused the action "movePolygon"'
    cells:
        ref: "#4063"
        reason: "preserveSimilarity, minShrink, rotateAround, rotationVertex and rotationCenter are unsupported on a rectangle: a corner drag resizes it, holding the opposite corner"
        fails:
            - "after step 1 (drag): renders s: vertices"
            - "after step 2 (drag): renders t: vertices"
            - "after step 3 (drag): renders u: vertices"
            - 'after the load: unexpected error cells-unsupported-attribute at "preserveSimilarity"'
            - 'after the load: unexpected error cells-unsupported-attribute at "minShrink=\"1.4142135623730951\""'
            - 'after the load: unexpected error cells-unsupported-attribute at "rotateAround=\"vertex\""'
            - 'after the load: unexpected error cells-unsupported-attribute at "rotationVertex=\"2\""'
            - 'after the load: unexpected error cells-unsupported-attribute at "rotateAround=\"point\""'
            - 'after the load: unexpected error cells-unsupported-attribute at "rotationCenter=\"(2,0)\""'
            - 'after step 1 (drag): unexpected error cells-unsupported-attribute at "preserveSimilarity"'
            - 'after step 1 (drag): unexpected error cells-unsupported-attribute at "minShrink=\"1.4142135623730951\""'
            - 'after step 1 (drag): unexpected error cells-unsupported-attribute at "rotateAround=\"vertex\""'
            - 'after step 1 (drag): unexpected error cells-unsupported-attribute at "rotationVertex=\"2\""'
            - 'after step 1 (drag): unexpected error cells-unsupported-attribute at "rotateAround=\"point\""'
            - 'after step 1 (drag): unexpected error cells-unsupported-attribute at "rotationCenter=\"(2,0)\""'
            - 'after step 2 (drag): unexpected error cells-unsupported-attribute at "preserveSimilarity"'
            - 'after step 2 (drag): unexpected error cells-unsupported-attribute at "minShrink=\"1.4142135623730951\""'
            - 'after step 2 (drag): unexpected error cells-unsupported-attribute at "rotateAround=\"vertex\""'
            - 'after step 2 (drag): unexpected error cells-unsupported-attribute at "rotationVertex=\"2\""'
            - 'after step 2 (drag): unexpected error cells-unsupported-attribute at "rotateAround=\"point\""'
            - 'after step 2 (drag): unexpected error cells-unsupported-attribute at "rotationCenter=\"(2,0)\""'
            - 'after step 3 (drag): unexpected error cells-unsupported-attribute at "preserveSimilarity"'
            - 'after step 3 (drag): unexpected error cells-unsupported-attribute at "minShrink=\"1.4142135623730951\""'
            - 'after step 3 (drag): unexpected error cells-unsupported-attribute at "rotateAround=\"vertex\""'
            - 'after step 3 (drag): unexpected error cells-unsupported-attribute at "rotationVertex=\"2\""'
            - 'after step 3 (drag): unexpected error cells-unsupported-attribute at "rotateAround=\"point\""'
            - 'after step 3 (drag): unexpected error cells-unsupported-attribute at "rotationCenter=\"(2,0)\""'
```

```yaml case
name: a rigid rectangle with a corner held in place stays where it was
doenetML: |
    <graph>
      <point name="P" fixed>(2,2)</point>
      <point name="B">(2,2)<constrainTo>$P</constrainTo></point>
      <rectangle name="r" rigid vertices="(0,0) $B"/>
    </graph>
expect: {}
steps:
    - do: drag
      name: r
      part: 1
      to: [1, 1]
      expect:
          renders:
              r: { vertices: [[0, 0], [2, 0], [2, 2], [0, 2]] }
    - do: drag
      name: r
      to: [[1, 1], [3, 1], [3, 3], [1, 3]]
      expect:
          renders:
              r: { vertices: [[0, 0], [2, 0], [2, 2], [0, 2]] }
expectedFailures:
    cells:
        ref: "#4063"
        reason: "rigid is unsupported on a rectangle: the corner drag resizes it about the held corner, where it then stays"
        fails:
            - "after step 1 (drag): renders r: vertices"
            - "after step 2 (drag): renders r: vertices"
            - 'after the load: unexpected error cells-unsupported-attribute at "rigid"'
            - 'after step 1 (drag): unexpected error cells-unsupported-attribute at "rigid"'
            - 'after step 2 (drag): unexpected error cells-unsupported-attribute at "rigid"'
```

## Drawing

### rectangle.filled: `filled` fills a rectangle as it fills a polygon

**Statement.** A `filled` rectangle is drawn filled in its style's fill (polygon.filled).

```yaml case
name: a filled rectangle
doenetML: <graph><rectangle name="r" filled/></graph>
expect:
    shows: "[graph: rectangle]"
    renders:
        r:
            filled: true
            style: { fillColor: "#1f5dff", fillColorDarkMode: "#648FFF", fillOpacity: 0.3 }
```
