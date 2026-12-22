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
    cells:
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
    cells:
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
expectedFailures:
    cells:
        ref: "#3447"
        reason: "vertices gives one coordinate, not points"
        fails:
            - "after the load: p shows"
            - "after the load: $r.vertices[3] is"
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
    </graph>
expect:
    renders:
        r: { vertices: [[0, 4], [1, 4], [1, 5], [0, 5]] }
        s: { vertices: [[1, 3], [11, 3], [11, 9], [1, 9]] }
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
