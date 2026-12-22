# `<lineSegment>`

What a `<lineSegment>` does: how its endpoints are written, or worked out from a midpoint, a slope
and a length, what it gives as properties, how a reader drags it, whole or by one endpoint, and how
it is drawn. This is a tag spec ([README](README.md)): each statement has an id from what it says,
`lineSegment.endpoints`, and under it the cases that check it, run on the JavaScript core and the
cells core. The statements are grouped under headings that carry no id. What every graphical
object shares (`fixed`, `fixLocation`, `draggable`, a drag passing back through what an endpoint is
written from, a reference, a reload, a click, being drawn in its style with its label) is stated by
the principles, and checked there, with segments among their cases; a statement here names the
principle, and its cases check only what is particular to a segment.

A result reads as the principle cases do: `shows` is what the document shows, a graph the kinds it
draws, `[graph: lineSegment]`; `renders` is what a segment in a graph is drawn as (its endpoints,
its label and where it is drawn, its style, and which of its parts a reader can drag); a reference
check is a reference's exact `value`, written at the end of the document without changing it.

## Endpoints

### lineSegment.endpoints: a segment is drawn between its two `endpoints`

**Statement.** `endpoints` lists a segment's two endpoints as points, separated by spaces or by
commas. In a graph the segment is drawn from the first to the second, with a handle at each. An
endpoint may be a reference to a point, which it then is (ATTRIBUTES-1.2: a drag of the endpoint
moves the point, INTERACTION-1.2); a list of two points written as `endpoints` gives one endpoint
per entry (LISTS-2.2). With nothing else written, a segment has no label, its label would be drawn
at its `center`, and a reader can drag it whole and by each endpoint. Outside a graph a segment
draws nothing, and its properties can still be read (DIAGNOSTICS-2.1, whose cases have shapes among
them).

```yaml case
name: a segment between two endpoints
doenetML: <graph><lineSegment name="s" endpoints="(1,2) (-3,4)"/></graph>
expect:
    shows: "[graph: lineSegment]"
    renders:
        s:
            kind: lineSegment
            endpoints: [[1, 2], [-3, 4]]
            label: ""
            labelHasLatex: false
            labelPosition: center
            movable: true
            endpointsMovable: true
```

```yaml case
name: endpoints separated by a comma, and written from points
doenetML: |
    <graph>
      <point name="A">(1,2)</point>
      <point name="B">(3,4)</point>
      <lineSegment name="s" endpoints="(1,2), (3,4)"/>
      <lineSegment name="t" endpoints="$A $B"/>
      <lineSegment name="u" endpoints="$t.endpoints"/>
    </graph>
expect:
    shows: "[graph: point, point, lineSegment, lineSegment, lineSegment]"
    renders:
        s: { endpoints: [[1, 2], [3, 4]] }
        t: { endpoints: [[1, 2], [3, 4]] }
        u: { endpoints: [[1, 2], [3, 4]] }
```

```yaml case
name: outside a graph a segment draws nothing, and its properties are read
doenetML: <lineSegment name="s" endpoints="(0,0) (3,4)"/><p>$s.length</p>
expect:
    shows: "5"
```

### lineSegment.defaults: an endpoint not written is worked out, or is the origin

**Statement.** A segment always has two endpoints. With no `endpoints`, `midpoint`, `slope` or
`length` written, they are `(1,0)` and `(0,0)`. With one endpoint written and none of the others,
the second is `(0,0)`. Where `midpoint`, `slope` or `length` is written, what they leave open is
worked out as lineSegment.defined-by says. An empty `endpoints` (`endpoints=""`) is a list of no
points, a value a segment takes, with no diagnostic: the endpoints it lacks are worked out the same
way, so it is the segment with none written.

```yaml case
# Pinning: no principle decides where a segment with nothing written is drawn, or the second
# endpoint of one with only the first written; both cores agree.
name: no endpoints, and one endpoint
doenetML: |
    <graph>
      <lineSegment name="s"/>
      <lineSegment name="t" endpoints="(1,2)"/>
    </graph>
expect:
    renders:
        s: { endpoints: [[1, 0], [0, 0]] }
        t: { endpoints: [[1, 2], [0, 0]] }
```

```yaml case
# Pinning: what an empty list makes is decided on #3250 (a list of no points, with no diagnostic,
# what it lacks coming from the defaults). Both cores agree.
name: an empty endpoints is no endpoints, with no diagnostic
doenetML: <graph><lineSegment name="s" endpoints=""/></graph>
expect:
    renders:
        s: { endpoints: [[1, 0], [0, 0]] }
```

### lineSegment.endpoint-not-a-point: an endpoint written as a number is an error; one written as a symbol keeps its math

**Statement.** An endpoint is a point. One written as a number (`endpoints="(1,2) 3"`) is an error at
`endpoints`; the segment is still made, with that endpoint blank, not drawn (DIAGNOSTICS-2.8,
DIAGNOSTICS-2.5), as a polygon's vertex (polygon.vertex-not-a-point). One written as a symbol or
another math that isn't a point (`endpoints="A B"`) keeps its math as the endpoint, isn't drawn,
and has no diagnostic. An endpoint with a coordinate that isn't a number (`(a,2)`) keeps it, and
what the segment's properties work out from it keep it too (`length`, `midpoint`).

```yaml case
name: an endpoint written as a number is an error at endpoints, and the endpoint is blank
doenetML: <graph><lineSegment name="s" endpoints="(1,2) 3"/></graph>
expect:
    shows: "[graph: lineSegment] ⟦⟧"
    renders:
        s: { endpoints: [[1, 2], [null, null]] }
    diagnostics:
        - { level: error, marks: 'endpoints="(1,2) 3"' }
expectedFailures:
    js:
        ref: "#4070"
        reason: "the number is read as the endpoint (3, 0), with no diagnostic"
        fails:
            - "after the load: shows"
            - "after the load: renders s: endpoints"
            - 'after the load: no error at "endpoints='
    cells:
        ref: "#4070"
        reason: "an error at the whole tag, and the segment isn't made"
        fails:
            - "after the load: shows"
            - "after the load: renders s: it is not drawn"
            - 'after the load: no error at "endpoints='
            - 'after the load: unexpected error cells-bad-math at "<lineSegment name=\"s\"'
```

```yaml case
name: endpoints written as symbols keep their math, with no diagnostic
doenetML: <graph><lineSegment name="s" endpoints="A B"/></graph>
expect:
    shows: "[graph: lineSegment]"
    references:
        - { ref: "$s.endpoints[1]", value: A }
        - { ref: "$s.endpoints[2]", value: B }
expectedFailures:
    js:
        ref: "#4070"
        reason: "each symbol is padded to the point (A, 0)"
        fails:
            - "after the load: $s.endpoints[1] is"
            - "after the load: $s.endpoints[2] is"
    cells:
        ref: "#4070, #3441"
        reason: "each endpoint is NaN, with a warning at the whole tag"
        fails:
            - "after the load: $s.endpoints[1] is"
            - "after the load: $s.endpoints[2] is"
            - 'after the load: unexpected warning cells-point-not-numerical at "<lineSegment name=\"s\"'
```

```yaml case
name: an endpoint with a coordinate that isn't a number keeps it, and so do the length and the midpoint
doenetML: <graph><lineSegment name="s" endpoints="(a,2) (3,4)"/></graph>
expect:
    references:
        - { ref: "$s.endpoints[1]", value: "(a,2)" }
        - { ref: "$s.endpoints[2]", value: "(3,4)" }
        - { ref: $s.length, value: "sqrt((a-3)^2+4)" }
        - { ref: $s.midpoint, value: "((a+3)/2,3)" }
expectedFailures:
    cells:
        ref: "#3441"
        reason: "the coordinate that isn't a number is NaN, and so are the length and the midpoint's first coordinate"
        fails:
            - "after the load: $s.endpoints[1] is"
            - "after the load: $s.length is"
            - "after the load: $s.midpoint is"
```

### lineSegment.dimensions: a segment's endpoints may have three coordinates

**Statement.** A segment whose endpoints have three coordinates is three-dimensional: its
`numDimensions` is 3, and its `length` is measured in three dimensions. Endpoints of different
dimensions are padded with 0 to the larger, with a warning at `endpoints`, as a polygon's vertices
are (polygon.dimensions).

```yaml case
name: a segment in three dimensions
doenetML: <graph><lineSegment name="s" endpoints="(1,2,3) (2,4,5)"/></graph>
expect:
    references:
        - { ref: $s.numDimensions, value: 3 }
        - { ref: $s.length, value: 3 }
        - { ref: "$s.endpoints[2][3]", value: 5 }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a third coordinate is refused: an error at the whole tag, and the segment isn't made"
        fails:
            - "after the load: $s.numDimensions is"
            - "after the load: $s.length is"
            - "after the load: $s.endpoints[2][3] is"
            - 'after the load: unexpected error cells-bad-math at "<lineSegment name=\"s\"'
```

```yaml case
name: an endpoint with two coordinates beside one with three is padded, with a warning
doenetML: <graph><lineSegment name="s" endpoints="(1,2) (2,4,5)"/></graph>
expect:
    references:
        - { ref: $s.numDimensions, value: 3 }
        - { ref: "$s.endpoints[1][3]", value: 0 }
    diagnostics:
        - { level: warning, marks: 'endpoints="(1,2) (2,4,5)"' }
expectedFailures:
    js:
        ref: "#4072"
        reason: "padded with no warning"
        fails:
            - 'after the load: no warning at "endpoints='
    cells:
        ref: "#2989, #4072"
        reason: "a third coordinate is refused: an error at the whole tag, and the segment isn't made"
        fails:
            - "after the load: $s.numDimensions is"
            - "after the load: $s.endpoints[1][3] is"
            - 'after the load: no warning at "endpoints='
            - 'after the load: unexpected error cells-bad-math at "<lineSegment name=\"s\"'
```

## Midpoint, slope and length

### lineSegment.defined-by: with fewer than two endpoints, `midpoint`, `slope` and `length` place it

**Statement.** A segment written with fewer than two endpoints may be placed by `midpoint`, `slope`
and `length`:
- one endpoint and `midpoint`: the second endpoint is where `midpoint` is the segment's midpoint;
- `slope` and `length` (no endpoint): the first endpoint is the origin, and the second is `length`
  from it in the direction of `slope`, rising to the right; a negative `length` points it the other
  way;
- one endpoint and `slope`, or `length`: the second endpoint is `length` (1 when not written) from
  the first in the direction of `slope` (0 when not written);
- `midpoint`, with or without `slope` and `length`: the segment of that slope (0) and length (1) is
  centered on it.

`midpointOffset` (from -1 to 1, 0 by default, a value past either end taken as that end) moves the
point `midpoint` names along the segment: at -1 it is the first endpoint, at 1 the second. With
one endpoint written, `midpointOffset="1"` makes `midpoint` the second endpoint; at -1, where it
would be the endpoint already written, the second endpoint is blank.

```yaml case
name: one endpoint and a midpoint
doenetML: <graph><lineSegment name="s" endpoints="(1,2)" midpoint="(2,3)"/></graph>
expect:
    renders:
        s: { endpoints: [[1, 2], [3, 4]] }
```

```yaml case
name: a slope and a length, and a negative length
doenetML: |
    <graph>
      <lineSegment name="s" slope="1" length="2"/>
      <lineSegment name="t" slope="0" length="-3"/>
    </graph>
expect:
    renders:
        s: { endpoints: [[0, 0], [1.4142135623730951, 1.4142135623730951]] }
        t: { endpoints: [[0, 0], [-3, 0]] }
    references:
        - { ref: $s.slope, value: 1 }
        - { ref: $s.length, value: 2 }
        - { ref: $t.length, value: 3 }
```

```yaml case
name: one endpoint and a slope, and one endpoint and a length
doenetML: |
    <graph>
      <lineSegment name="s" endpoints="(1,2)" slope="0"/>
      <lineSegment name="t" endpoints="(1,2)" length="3"/>
    </graph>
expect:
    renders:
        s: { endpoints: [[1, 2], [2, 2]] }
        t: { endpoints: [[1, 2], [4, 2]] }
```

```yaml case
name: a midpoint alone, and with a slope and a length
doenetML: |
    <graph>
      <lineSegment name="s" midpoint="(3,3)"/>
      <lineSegment name="t" midpoint="(1,1)" slope="0" length="4"/>
    </graph>
expect:
    renders:
        s: { endpoints: [[2.5, 3], [3.5, 3]] }
        t: { endpoints: [[-1, 1], [3, 1]] }
```

```yaml case
name: midpointOffset moves the midpoint along the segment
doenetML: |
    <graph>
      <point name="P">(0,0)</point>
      <lineSegment name="s" midpoint="$P" slope="0" length="4" midpointOffset="$o"/>
    </graph>
    <mathInput name="o" prefill="0"/>
expect:
    renders:
        s: { endpoints: [[-2, 0], [2, 0]] }
steps:
    - do: typeMath
      name: o
      value: "-1"
      expect:
          renders:
              s: { endpoints: [[0, 0], [4, 0]] }
    - do: typeMath
      name: o
      value: "1"
      expect:
          renders:
              s: { endpoints: [[-4, 0], [0, 0]] }
    - do: typeMath
      name: o
      value: "0.5"
      expect:
          renders:
              s: { endpoints: [[-3, 0], [1, 0]] }
          references:
              - { ref: $s.midpoint, value: "(-1,0)" }
    - do: typeMath
      name: o
      value: "3"
      expect:
          renders:
              s: { endpoints: [[-4, 0], [0, 0]] }
    - do: typeMath
      name: o
      value: "-3"
      expect:
          renders:
              s: { endpoints: [[0, 0], [4, 0]] }
```

```yaml case
name: with one endpoint, midpointOffset 1 makes the midpoint the second endpoint, and -1 leaves it blank
doenetML: |
    <graph>
      <lineSegment name="a" endpoints="(1,2)" midpoint="(2,3)" midpointOffset="1"/>
      <lineSegment name="b" endpoints="(1,2)" midpoint="(2,3)" midpointOffset="-1"/>
    </graph>
expect:
    renders:
        a: { endpoints: [[1, 2], [2, 3]] }
        b: { endpoints: [[1, 2], [null, null]] }
```

### lineSegment.overspecified: what two endpoints leave unused is ignored, with a warning

**Statement.** Two endpoints define a segment: `midpoint`, `slope` or `length` written beside them
is ignored, with a warning at it (DIAGNOSTICS-2.8). Points in `endpoints` past the second are
ignored too, with a warning at `endpoints`. So are `slope` and `length` beside one endpoint and a
`midpoint`, which place the segment alone, and `midpointOffset` with no `midpoint`, each with a
warning at it.

```yaml case
name: a slope and a midpoint beside two endpoints are ignored, with a warning at each
doenetML: |
    <graph>
      <lineSegment name="s" endpoints="(1,2) (3,4)" slope="2"/>
      <lineSegment name="t" endpoints="(1,2) (3,4)" midpoint="(0,0)"/>
      <lineSegment name="u" endpoints="(1,2) (3,4)" length="10"/>
    </graph>
expect:
    renders:
        s: { endpoints: [[1, 2], [3, 4]] }
        t: { endpoints: [[1, 2], [3, 4]] }
        u: { endpoints: [[1, 2], [3, 4]] }
    diagnostics:
        - { level: warning, marks: 'slope="2"' }
        - { level: warning, marks: 'midpoint="(0,0)"' }
        - { level: warning, marks: 'length="10"' }
expectedFailures:
    js:
        ref: "#4071"
        reason: "an info at the whole tag, not a warning at the ignored attribute"
        fails:
            - 'after the load: no warning at "slope='
            - 'after the load: no warning at "midpoint='
            - 'after the load: no warning at "length='
            - 'after the load: unexpected info doenet-i0001 at "<lineSegment name=\"s\"'
            - 'after the load: unexpected info doenet-i0001 at "<lineSegment name=\"t\"'
            - 'after the load: unexpected info doenet-i0001 at "<lineSegment name=\"u\"'
    cells:
        ref: "#4071"
        reason: "an info at the whole tag, not a warning at the ignored attribute"
        fails:
            - 'after the load: no warning at "slope='
            - 'after the load: no warning at "midpoint='
            - 'after the load: no warning at "length='
            - 'after the load: unexpected info doenet-i0001 at "<lineSegment name=\"s\"'
            - 'after the load: unexpected info doenet-i0001 at "<lineSegment name=\"t\"'
            - 'after the load: unexpected info doenet-i0001 at "<lineSegment name=\"u\"'
```

```yaml case
name: slope and length beside an endpoint and a midpoint, and midpointOffset with no midpoint, are ignored, with a warning at each
doenetML: |
    <graph>
      <lineSegment name="s" endpoints="(1,2)" midpoint="(4,5)" slope="2" length="3" midpointOffset="0.5"/>
      <lineSegment name="t" midpointOffset="1"/>
    </graph>
expect:
    renders:
        s: { endpoints: [[1, 2], [5, 6]] }
        t: { endpoints: [[1, 0], [0, 0]] }
    diagnostics:
        - { level: warning, marks: 'slope="2"' }
        - { level: warning, marks: 'length="3"' }
        - { level: warning, marks: 'midpointOffset="1"' }
expectedFailures:
    js:
        ref: "#4071"
        reason: "an info at the whole tag, not a warning at each ignored attribute"
        fails:
            - 'after the load: no warning at "slope='
            - 'after the load: no warning at "length='
            - 'after the load: no warning at "midpointOffset='
            - 'after the load: unexpected info doenet-i0002 at "<lineSegment name=\"t\"'
            - 'after the load: unexpected info doenet-i0003 at "<lineSegment name=\"s\"'
    cells:
        ref: "#4071"
        reason: "an info at the whole tag, not a warning at each ignored attribute"
        fails:
            - 'after the load: no warning at "slope='
            - 'after the load: no warning at "length='
            - 'after the load: no warning at "midpointOffset='
            - 'after the load: unexpected info doenet-i0002 at "<lineSegment name=\"t\"'
            - 'after the load: unexpected info doenet-i0003 at "<lineSegment name=\"s\"'
```

```yaml case
name: a third endpoint is ignored, with a warning
doenetML: <graph><lineSegment name="s" endpoints="(1,2) (3,4) (5,6)"/></graph>
expect:
    renders:
        s: { endpoints: [[1, 2], [3, 4]] }
    diagnostics:
        - { level: warning, marks: 'endpoints="(1,2) (3,4) (5,6)"' }
expectedFailures:
    js:
        ref: "#4071"
        reason: "ignored with no diagnostic"
        fails:
            - 'after the load: no warning at "endpoints='
    cells:
        ref: "#4071"
        reason: "ignored with no diagnostic"
        fails:
            - 'after the load: no warning at "endpoints='
```

## Properties

### lineSegment.properties: its endpoints, length, slope and midpoint

**Statement.** A segment's properties (PROPERTIES-1.1) are `endpoints`, its endpoints as points, an
index reaching one endpoint and a second index one coordinate (`$s.endpoints[2]`,
`$s.endpoints[2][1]`, PROPERTIES-1.5); `numDimensions`; `length`, the distance between its
endpoints; `slope`, the rise over the run from the first endpoint to the second (for a vertical
segment, `Infinity` going up and `-Infinity` going down, and `NaN` for a segment of length 0, which
has no direction, VALUES-2.3); and `midpoint`, the point halfway between its endpoints. Whether a midpoint
worked out from numbers is written exactly or as a decimal is open (#4066), so the cases check only
midpoints that are the same either way. A segment has no `text`, `latex` or `value` of its own.

A change to `slope` or `length` through a reference (an input bound to it) moves the endpoints:
a new `slope` turns the segment about its midpoint, keeping its length, and a new `length` scales
it about its midpoint, keeping its direction (INTERACTION-1.2).

```yaml case
name: the endpoints, the length, the slope and the midpoint
doenetML: |
    <graph><lineSegment name="x" endpoints="(0,0) (4,3)"/></graph>
    <p name="p">$x.endpoints</p>
expect:
    showsOf:
        - { name: p, shows: "(0,0), (4,3)" }
    references:
        - { ref: $x.length, value: 5 }
        - { ref: $x.slope, value: 0.75 }
        - { ref: $x.midpoint, value: "(2,1.5)" }
        - { ref: $x.numDimensions, value: 2 }
        - { ref: "$x.endpoints[2]", value: "(4,3)" }
        - { ref: "$x.endpoints[2][2]", value: 3 }
        - { ref: "$x.endpoints[2].x", value: 4 }
expectedFailures:
    cells:
        ref: "#3447, #2989"
        reason: "endpoints as a whole is an unknown property, and numDimensions has no value"
        fails:
            - "after the load: p shows"
            - "after the load: $x.numDimensions is"
            - 'after the load: unexpected error cells-unknown-prop at "$x.endpoints"'
```

```yaml case
# Pinning: no principle decides the slope of a vertical segment. Both cores give the rise over a run
# of 0 the rise's sign.
name: a vertical segment's slope is Infinity going up and -Infinity going down, and a segment of length 0 has none
doenetML: |
    <graph>
      <lineSegment name="s" endpoints="(1,0) (1,3)"/>
      <lineSegment name="t" endpoints="(1,3) (1,0)"/>
      <lineSegment name="u" endpoints="(1,1) (1,1)"/>
    </graph>
    <p name="p">$u.slope</p>
expect:
    showsOf:
        - { name: p, shows: "NaN" }
    references:
        - { ref: $s.slope, value: .inf }
        - { ref: $t.slope, value: -.inf }
        - { ref: $u.length, value: 0 }
```

```yaml case
name: a point extending an endpoint, or the midpoint, is drawn there
doenetML: |
    <graph>
      <lineSegment name="x" endpoints="(0,0) (4,2)"/>
      <point name="P" extend="$x.endpoints[2]"/>
      <point name="M" extend="$x.midpoint"/>
    </graph>
expect:
    renders:
        P: { coords: [4, 2] }
        M: { coords: [2, 1] }
```

```yaml case
name: a slope written turns the segment about its midpoint, and a length scales it
doenetML: |
    <graph>
      <lineSegment name="a" endpoints="(0,0) (4,0)"/>
      <lineSegment name="b" endpoints="(0,0) (4,0)"/>
    </graph>
    <mathInput name="ms">$a.slope</mathInput>
    <mathInput name="ml">$b.length</mathInput>
expect:
    renders:
        a: { endpoints: [[0, 0], [4, 0]] }
steps:
    - do: typeMath
      name: ms
      value: "1"
      expect:
          renders:
              a:
                  endpoints:
                      [
                          [0.5857864376269049, -1.4142135623730951],
                          [3.414213562373095, 1.4142135623730951],
                      ]
          references:
              - { ref: $a.length, value: 4 }
              - { ref: $a.midpoint, value: "(2,0)" }
    - do: typeMath
      name: ml
      value: "6"
      expect:
          renders:
              b: { endpoints: [[-1, 0], [5, 0]] }
```

```yaml case
name: a segment has no text, latex or value
doenetML: <graph><lineSegment name="x"/></graph><p>$x.text</p><p>$x.latex</p><p>$x.value</p>
expect:
    shows: "[graph] ⟦⟧ ⟦⟧ ⟦⟧"
    diagnostics:
        - { level: error, marks: $x.text }
        - { level: error, marks: $x.latex }
        - { level: error, marks: $x.value }
```

### lineSegment.attribute-properties: `draggable`, `endpointsDraggable` and `showCoordsWhenDragging` are properties

**Statement.** A segment's `draggable`, `endpointsDraggable` and `showCoordsWhenDragging` are
properties too, booleans, each the attribute's value (PROPERTIES-2.1); `endpointsDraggable` is
`draggable` unless written (INHERITANCE-1.3). `showCoordsWhenDragging`, true unless written, says
whether a reader dragging an endpoint is shown its coordinates.

```yaml case
name: attributes read as properties
doenetML: |
    <graph>
      <lineSegment name="a"/>
      <lineSegment name="b" draggable="false"/>
      <lineSegment name="c" endpointsDraggable="false"/>
    </graph>
expect:
    references:
        - { ref: $a.draggable, value: true }
        - { ref: $a.endpointsDraggable, value: true }
        - { ref: $b.draggable, value: false }
        - { ref: $b.endpointsDraggable, value: false }
        - { ref: $c.draggable, value: true }
        - { ref: $c.endpointsDraggable, value: false }
expectedFailures:
    cells:
        ref: "#3320"
        reason: "draggable and endpointsDraggable read as a number, 1 or 0"
        fails:
            - "after the load: $a.draggable is"
            - "after the load: $a.endpointsDraggable is"
            - "after the load: $b.draggable is"
            - "after the load: $b.endpointsDraggable is"
            - "after the load: $c.draggable is"
            - "after the load: $c.endpointsDraggable is"
```

```yaml case
name: showCoordsWhenDragging read as a property
doenetML: |
    <graph>
      <lineSegment name="a"/>
      <lineSegment name="b" showCoordsWhenDragging="false"/>
    </graph>
expect:
    references:
        - { ref: $a.showCoordsWhenDragging, value: true }
        - { ref: $b.showCoordsWhenDragging, value: false }
expectedFailures:
    cells:
        ref: "#2985"
        reason: "showCoordsWhenDragging is an unsupported attribute, an error at the whole tag, and no property"
        fails:
            - "after the load: $a.showCoordsWhenDragging is"
            - "after the load: $b.showCoordsWhenDragging is"
            - 'after the load: unexpected error cells-unsupported-attribute at "<lineSegment name=\"b\"'
```

### lineSegment.style-description: its style in words

**Statement.** `styleDescription` describes a segment's style in words, its line's width, dash and
color (`thick blue` for style 1); `styleDescriptionWithNoun` adds the noun
(`thick blue line segment`).

```yaml case
name: style 1, style 2, and a thin dashed line
doenetML: |
    <graph>
      <lineSegment name="a"/>
      <lineSegment name="b" styleNumber="2"/>
      <lineSegment name="c" lineWidth="1" lineStyle="dashed"/>
    </graph>
    <p name="pa">$a.styleDescription | $a.styleDescriptionWithNoun</p>
    <p name="pb">$b.styleDescription</p>
    <p name="pc">$c.styleDescription | $c.styleDescriptionWithNoun</p>
expect:
    showsOf:
        - { name: pa, shows: "thick blue | thick blue line segment" }
        - { name: pb, shows: "red" }
        - { name: pc, shows: "thin dashed blue | thin dashed blue line segment" }
expectedFailures:
    cells:
        ref: "#2983"
        reason: "the style descriptions are unknown properties: an error box for each"
        fails:
            - "after the load: pa shows"
            - "after the load: pb shows"
            - "after the load: pc shows"
            - 'after the load: unexpected error cells-unknown-prop at "$a.styleDescription"'
            - 'after the load: unexpected error cells-unknown-prop at "$a.styleDescriptionWithNoun"'
            - 'after the load: unexpected error cells-unknown-prop at "$b.styleDescription"'
            - 'after the load: unexpected error cells-unknown-prop at "$c.styleDescription"'
            - 'after the load: unexpected error cells-unknown-prop at "$c.styleDescriptionWithNoun"'
```

## Drawing

### lineSegment.not-filled: a segment isn't filled

**Statement.** A segment is drawn as a line in its style (INHERITANCE-1.11). It has no `filled`:
written, it is an attribute the tag doesn't have (DIAGNOSTICS-2.8).

```yaml case
name: filled isn't an attribute of a segment
doenetML: <graph><lineSegment name="s" filled/></graph>
expect:
    shows: "[graph: lineSegment] ⟦⟧"
    renders:
        s: { endpoints: [[1, 0], [0, 0]] }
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
            - 'after the load: unexpected error cells-unsupported-attribute at "<lineSegment name=\"s\" filled'
```

### lineSegment.label-position: `labelPosition` places the label along the segment

**Statement.** A segment is labeled as every object is (INHERITANCE-1.9), by a `<label>` child or,
with `labelIsName`, by its name. `labelPosition` says where the label is drawn: `center` (the
default), `upperRight`, `upperLeft`, `lowerRight`, `lowerLeft`, `top`, `bottom`, `left` or `right`,
in any case. Another value is invalid, an error at `labelPosition`, and the label is drawn at the
center (DIAGNOSTICS-2.8). A segment has no `label` attribute: written, it is an attribute the tag
doesn't have.

```yaml case
name: the default and the positions written
doenetML: |
    <graph>
      <lineSegment name="a" endpoints="(0,1) (1,1)"><label>a</label></lineSegment>
      <lineSegment name="b" endpoints="(0,2) (1,2)" labelPosition="upperLeft"><label>b</label></lineSegment>
      <lineSegment name="c" endpoints="(0,3) (1,3)" labelPosition="BOTTOM"><label>c</label></lineSegment>
      <lineSegment name="d" endpoints="(0,4) (1,4)" labelPosition="lowerRight"><label>d</label></lineSegment>
      <lineSegment name="e" endpoints="(0,5) (1,5)" labelPosition="right"><label>e</label></lineSegment>
    </graph>
expect:
    renders:
        a: { label: a, labelPosition: center }
        b: { labelPosition: upperleft }
        c: { labelPosition: bottom }
        d: { labelPosition: lowerright }
        e: { labelPosition: right }
```

```yaml case
name: a labelPosition that isn't one is an error at it, and the label is drawn at the center
doenetML: <graph><lineSegment name="s" labelPosition="middle"><label>s</label></lineSegment></graph>
expect:
    shows: "[graph: lineSegment] ⟦⟧"
    renders:
        s: { label: s, labelPosition: center }
    diagnostics:
        - { level: error, marks: labelPosition="middle" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "an info at the whole tag, not an error at the attribute"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "labelPosition=\"middle\""'
            - 'after the load: unexpected info doenet-i0048 at "<lineSegment name=\"s\"'
    cells:
        ref: "#3075"
        reason: "a warning at the whole tag, not an error at the attribute"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "labelPosition=\"middle\""'
            - 'after the load: unexpected warning cells-invalid-attribute-value at "<lineSegment name=\"s\"'
```

```yaml case
name: label isn't an attribute of a segment
doenetML: <graph><lineSegment name="s" label="seg"/></graph>
expect:
    shows: "[graph: lineSegment] ⟦⟧"
    renders:
        s: { label: "" }
    diagnostics:
        - { level: error, marks: label="seg" }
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
            - "after the load: renders s: label"
            - 'after the load: no error at "label=\"seg\""'
```

## Dragging

### lineSegment.drag: a reader drags the whole segment, or one endpoint alone, which holds the other

**Statement.** A segment in a graph can be dragged two ways. Dragged by the line, the whole segment
moves: both endpoints move by the same amount, rigidly or not at all (INTERACTION-1.4). Dragged by
one endpoint, that endpoint moves where it is dropped and the other stays where it is, whatever
the segment is written with: a segment placed by a `midpoint`, a `slope` or a `length` takes the
two endpoints the drag leaves, and its midpoint, slope and length follow them. Where the drag lands
is what every change does (INTERACTION-1.2): an endpoint written from a point moves that point, and
a `midpoint`, `slope` or `length` written from another value is written back to it. A whole drag of
a segment whose endpoint is written from a point that is constrained moves the segment by where
that point lands, and one whose endpoint is written from a fixed point doesn't move (INTERACTION-1.4);
its other endpoint can still be dragged alone. A point written from the segment's `midpoint`,
dragged, translates the segment so that its midpoint is where the point is dropped.
Which parts a reader may drag: `draggable` holds the whole segment and `endpointsDraggable` each
endpoint alone, `endpointsDraggable` being `draggable` unless written (INHERITANCE-1.3); `fixed`
and `fixLocation` hold both (INHERITANCE-1.1, INHERITANCE-1.2). A reload restores the segment
where the drag left it (SAVING-2.1). The cases of those principles have segments among them.

```yaml case
name: whole, then by each endpoint
doenetML: <graph><lineSegment name="s" endpoints="(1,2) (3,4)"/></graph>
expect:
    renders:
        s: { endpoints: [[1, 2], [3, 4]] }
steps:
    - do: drag
      name: s
      to: [[2, 2], [4, 4]]
      expect:
          renders:
              s: { endpoints: [[2, 2], [4, 4]] }
    - do: drag
      name: s
      part: 1
      to: [0, 0]
      expect:
          renders:
              s: { endpoints: [[0, 0], [4, 4]] }
    - do: drag
      name: s
      part: 2
      to: [5, 1]
      expect:
          renders:
              s: { endpoints: [[0, 0], [5, 1]] }
          references:
              - { ref: $s.slope, value: 0.2 }
```

```yaml case
name: a segment placed by its midpoint, dragged by an endpoint, holds the other
doenetML: <graph><lineSegment name="s" midpoint="(3,3)"/></graph>
expect:
    renders:
        s: { endpoints: [[2.5, 3], [3.5, 3]] }
steps:
    - do: drag
      name: s
      part: 1
      to: [0, 3]
      expect:
          renders:
              s: { endpoints: [[0, 3], [3.5, 3]] }
          references:
              - { ref: $s.length, value: 3.5 }
    - do: drag
      name: s
      to: [[1, 1], [4.5, 1]]
      expect:
          renders:
              s: { endpoints: [[1, 1], [4.5, 1]] }
expectedFailures:
    cells:
        ref: "#3369"
        reason: "a drag of one endpoint translates a segment placed by its midpoint"
        fails:
            - "after step 1 (drag): renders s: endpoints"
            - "after step 1 (drag): $s.length is"
```

```yaml case
name: a segment placed by an endpoint and a slope, dragged by each endpoint
doenetML: <graph><lineSegment name="s" endpoints="(1,2)" slope="1"/></graph>
expect:
    references:
        - { ref: $s.slope, value: 1 }
steps:
    - do: drag
      name: s
      part: 2
      to: [4, 2]
      expect:
          renders:
              s: { endpoints: [[1, 2], [4, 2]] }
          references:
              - { ref: $s.slope, value: 0 }
    - do: drag
      name: s
      part: 1
      to: [0, 0]
      expect:
          renders:
              s: { endpoints: [[0, 0], [4, 2]] }
          references:
              - { ref: $s.slope, value: 0.5 }
expectedFailures:
    cells:
        ref: "#3369"
        reason: "a drag of the first endpoint translates a segment placed by an endpoint and a slope"
        fails:
            - "after step 2 (drag): renders s: endpoints"
            - "after step 2 (drag): $s.slope is"
```

```yaml case
name: a segment placed by an endpoint and a length, dragged by its second endpoint
doenetML: <graph><lineSegment name="s" endpoints="(1,2)" length="3"/></graph>
expect:
    renders:
        s: { endpoints: [[1, 2], [4, 2]] }
steps:
    - do: drag
      name: s
      part: 2
      to: [5, 2]
      expect:
          renders:
              s: { endpoints: [[1, 2], [5, 2]] }
          references:
              - { ref: $s.length, value: 4 }
```

```yaml case
name: an endpoint from a point constrained to a grid moves the whole segment by where the point lands
doenetML: |
    <graph>
      <point name="P">(3,5)<constrainToGrid dx="2" dy="3"/></point>
      <point name="Q">(-4,-1)</point>
      <lineSegment name="l" endpoints="$P $Q"/>
    </graph>
expect:
    renders:
        l: { endpoints: [[4, 6], [-4, -1]] }
steps:
    - do: drag
      name: l
      to: [[4.5, 2], [-3.5, -5]]
      expect:
          renders:
              l: { endpoints: [[4, 3], [-4, -4]] }
              P: { coords: [4, 3] }
              Q: { coords: [-4, -4] }
expectedFailures:
    cells:
        ref: "#3369"
        reason: "the whole drag writes each endpoint, and the one from the free point goes where it was asked"
        fails:
            - "after step 1 (drag): renders l: endpoints"
            - "after step 1 (drag): renders Q: coords"
```

```yaml case
name: an endpoint from a fixed point holds, and the whole segment doesn't move; the other endpoint does
doenetML: |
    <graph>
      <point name="p" hide fixed>(-5,9)</point>
      <lineSegment name="l" endpoints="$p"/>
    </graph>
expect:
    renders:
        l: { endpoints: [[-5, 9], [0, 0]] }
steps:
    - do: drag
      name: l
      part: 1
      to: [7, -3]
      expect:
          renders:
              l: { endpoints: [[-5, 9], [0, 0]] }
    - do: drag
      name: l
      part: 2
      to: [-1, -4]
      expect:
          renders:
              l: { endpoints: [[-5, 9], [-1, -4]] }
    - do: drag
      name: l
      to: [[0, 18], [4, 5]]
      expect:
          renders:
              l: { endpoints: [[-5, 9], [-1, -4]] }
```

```yaml case
name: a drag writes back the slope, the length and the midpoint the segment is placed by
doenetML: |
    <number name="m">2</number>
    <number name="L">3</number>
    <graph>
      <point name="T">(2,0)</point>
      <lineSegment name="s" slope="$m"/>
      <lineSegment name="t" length="$L"/>
      <lineSegment name="u" midpoint="$T" slope="0" length="4"/>
    </graph>
expect:
    renders:
        s: { endpoints: [[0, 0], [0.4472135954999579, 0.8944271909999159]] }
        t: { endpoints: [[0, 0], [3, 0]] }
        u: { endpoints: [[0, 0], [4, 0]] }
steps:
    - do: drag
      name: s
      part: 2
      to: [2, 3]
      expect:
          renders:
              s: { endpoints: [[0, 0], [2, 3]] }
          references:
              - { ref: $m, value: 1.5 }
    - do: drag
      name: t
      part: 2
      to: [5, 0]
      expect:
          renders:
              t: { endpoints: [[0, 0], [5, 0]] }
          references:
              - { ref: $L, value: 5 }
    - do: drag
      name: T
      to: [5, 3]
      expect:
          renders:
              u: { endpoints: [[3, 3], [7, 3]] }
    - do: drag
      name: u
      part: 2
      to: [7, 7]
      expect:
          renders:
              u: { endpoints: [[3, 3], [7, 7]] }
              T: { coords: [5, 5] }
```

```yaml case
name: a point written from the midpoint, dragged, translates the segment
doenetML: |
    <graph>
      <lineSegment name="l" endpoints="(1,2) (5,4)"/>
      <point name="M">$l.midpoint</point>
    </graph>
expect:
    renders:
        M: { coords: [3, 3] }
steps:
    - do: drag
      name: M
      to: [0, 0]
      expect:
          renders:
              l: { endpoints: [[-2, -1], [2, 1]] }
              M: { coords: [0, 0] }
    - do: drag
      name: l
      part: 2
      to: [4, 1]
      expect:
          renders:
              M: { coords: [1, 0] }
```
