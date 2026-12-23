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
what the segment's properties work out from it keep it too (`length`, `midpoint`); its `slope` is
blank (lineSegment.properties).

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
doenetML: |
    <graph>
      <lineSegment name="s" endpoints="A B"/>
      <lineSegment name="t" endpoints="A"/>
    </graph>
expect:
    shows: "[graph: lineSegment, lineSegment]"
    references:
        - { ref: "$s.endpoints[1]", value: A }
        - { ref: "$s.endpoints[2]", value: B }
        - { ref: "$t.endpoints[1]", value: A }
expectedFailures:
    js:
        ref: "#4070"
        reason: "each symbol is padded to the point (A, 0)"
        fails:
            - "after the load: $s.endpoints[1] is"
            - "after the load: $s.endpoints[2] is"
            - "after the load: $t.endpoints[1] is"
    cells:
        ref: "#4070, #3441"
        reason: "each endpoint is NaN, with a warning at the whole tag"
        fails:
            - "after the load: $s.endpoints[1] is"
            - "after the load: $s.endpoints[2] is"
            - "after the load: $t.endpoints[1] is"
            - 'after the load: unexpected warning cells-point-not-numerical at "<lineSegment name=\"s\"'
            - 'after the load: unexpected warning cells-point-not-numerical at "<lineSegment name=\"t\"'
```

```yaml case
name: an endpoint with a coordinate that isn't a number keeps it, and so do the length and the midpoint
doenetML: <graph><lineSegment name="s" endpoints="(a,2) (3,4)"/></graph>
expect:
    renders:
        s: { endpoints: [[null, 2], [3, 4]] }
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

```yaml case
name: a coordinate from an input keeps a symbol, and takes a number typed
doenetML: |
    <mathInput name="x" prefill="q"/>
    <graph><lineSegment name="s" endpoints="($x,2) (-2,3)"/></graph>
expect:
    references:
        - { ref: "$s.endpoints[1]", value: "(q,2)" }
        - { ref: "$s.endpoints[2]", value: "(-2,3)" }
steps:
    - do: typeMath
      name: x
      value: "5"
      expect:
          renders:
              s: { endpoints: [[5, 2], [-2, 3]] }
expectedFailures:
    cells:
        ref: "#3441"
        reason: "the coordinate that isn't a number is NaN"
        fails:
            - "after the load: $s.endpoints[1] is"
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

```yaml case
name: one endpoint and a midpoint in three dimensions
doenetML: |
    <point name="P">(1,2,3)</point>
    <point name="T">(4,5,6)</point>
    <graph><lineSegment name="s" endpoints="$P" midpoint="$T"/></graph>
expect:
    references:
        - { ref: $s.numDimensions, value: 3 }
        - { ref: "$s.endpoints[1]", value: "(1,2,3)" }
        - { ref: "$s.endpoints[2]", value: "(7,8,9)" }
        - { ref: $s.midpoint, value: "(4,5,6)" }
expectedFailures:
    cells:
        ref: "#2989"
        reason: "a third coordinate is refused: an error at each point, and the segment has no endpoints"
        fails:
            - "after the load: $s.numDimensions is"
            - "after the load: $s.endpoints[1] is"
            - "after the load: $s.endpoints[2] is"
            - "after the load: $s.midpoint is"
            - 'after the load: unexpected error cells-bad-math at "<point name=\"P\">'
            - 'after the load: unexpected error cells-bad-math at "<point name=\"T\">'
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

A `slope` of `Infinity` points the segment up, and one of `-Infinity` points it down; a negative
`length` turns either the other way. Whichever way it points, the segment's `slope` property reads
`Infinity` (lineSegment.properties).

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
    references:
        - { ref: $s.midpoint, value: "(2,3)" }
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
name: a slope of -Infinity points the segment down, and its slope reads Infinity
doenetML: |
    <graph>
      <lineSegment name="a" slope="-Infinity"/>
      <lineSegment name="b" slope="-Infinity" length="2"/>
      <lineSegment name="c" endpoints="(1,2)" slope="-Infinity"/>
      <lineSegment name="d" midpoint="(0,0)" slope="-Infinity" length="2"/>
      <lineSegment name="e" slope="Infinity" length="-3"/>
      <lineSegment name="f" slope="-Infinity" length="-3"/>
    </graph>
expect:
    renders:
        a: { endpoints: [[0, 0], [0, -1]] }
        b: { endpoints: [[0, 0], [0, -2]] }
        c: { endpoints: [[1, 2], [1, 1]] }
        d: { endpoints: [[0, 1], [0, -1]] }
        e: { endpoints: [[0, 0], [0, -3]] }
        f: { endpoints: [[0, 0], [0, 3]] }
    references:
        - { ref: $a.slope, value: .inf }
        - { ref: $b.slope, value: .inf }
        - { ref: $c.slope, value: .inf }
        - { ref: $d.slope, value: .inf }
        - { ref: $e.slope, value: .inf }
        - { ref: $f.slope, value: .inf }
        - { ref: $e.length, value: 3 }
expectedFailures:
    js:
        ref: "#4423"
        reason: "the slope of a segment pointing down is -Infinity"
        fails:
            - "after the load: $a.slope is"
            - "after the load: $b.slope is"
            - "after the load: $c.slope is"
            - "after the load: $d.slope is"
            - "after the load: $e.slope is"
    cells:
        ref: "#4424"
        reason: "the slope of a segment pointing down is -Infinity"
        fails:
            - "after the load: $a.slope is"
            - "after the load: $b.slope is"
            - "after the load: $c.slope is"
            - "after the load: $d.slope is"
            - "after the load: $e.slope is"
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
      <lineSegment name="s" endpoints="(1,2)" midpoint="(4,5)" slope="2" length="$L" midpointOffset="0.5"/>
      <lineSegment name="t" midpointOffset="1"/>
    </graph>
    <mathInput name="L" prefill="3"/>
expect:
    renders:
        s: { endpoints: [[1, 2], [5, 6]] }
        t: { endpoints: [[1, 0], [0, 0]] }
    diagnostics:
        - { level: warning, marks: 'slope="2"' }
        - { level: warning, marks: 'length="$L"' }
        - { level: warning, marks: 'midpointOffset="1"' }
steps:
    - do: typeMath
      name: L
      value: "100"
      expect:
          renders:
              s: { endpoints: [[1, 2], [5, 6]] }
          references:
              - { ref: $L, value: 100 }
              - { ref: $s.length, value: 5.656854249492381 }
          diagnostics:
              - { level: warning, marks: 'slope="2"' }
              - { level: warning, marks: 'length="$L"' }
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
            - 'after step 1 (typeMath): no warning at "slope='
            - 'after step 1 (typeMath): no warning at "length='
            - 'after step 1 (typeMath): no warning at "midpointOffset='
            - 'after step 1 (typeMath): unexpected info doenet-i0002 at "<lineSegment name=\"t\"'
            - 'after step 1 (typeMath): unexpected info doenet-i0003 at "<lineSegment name=\"s\"'
    cells:
        ref: "#4071"
        reason: "an info at the whole tag, not a warning at each ignored attribute"
        fails:
            - 'after the load: no warning at "slope='
            - 'after the load: no warning at "length='
            - 'after the load: no warning at "midpointOffset='
            - 'after the load: unexpected info doenet-i0002 at "<lineSegment name=\"t\"'
            - 'after the load: unexpected info doenet-i0003 at "<lineSegment name=\"s\"'
            - 'after step 1 (typeMath): no warning at "slope='
            - 'after step 1 (typeMath): no warning at "length='
            - 'after step 1 (typeMath): no warning at "midpointOffset='
            - 'after step 1 (typeMath): unexpected info doenet-i0002 at "<lineSegment name=\"t\"'
            - 'after step 1 (typeMath): unexpected info doenet-i0003 at "<lineSegment name=\"s\"'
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
endpoints; `slope`, the rise over the run between its endpoints, the same whichever is first (for a
vertical segment `Infinity`, never `-Infinity`, whichever way it points; `NaN` for a segment of
length 0, which has no direction, VALUES-2.3; a blank for a segment with a coordinate that is blank
or isn't a number, VALUES-1.2); and `midpoint`, the point halfway between its endpoints. Whether a
midpoint worked out from numbers is written exactly or as a decimal is open (#4066), so the cases
check only midpoints that are the same either way. A segment has no `text`, `latex` or `value` of
its own.

A change to `slope` or `length` through a reference (an input bound to it) moves the endpoints: a
new `slope` turns the segment about its midpoint, keeping its length, and a new `length` scales it
about its midpoint, keeping its direction (INTERACTION-1.2). The `length` property is a distance,
never negative: a negative length written to it this way is ignored, and an input bound to the
length snaps back to it, as for any change refused (INTERACTION-1.1), with no diagnostic. (A drag
can write a negative number back to the source of a `length` attribute, which gives the direction,
lineSegment.drag; the property is still the distance.) A new `midpoint` written this way (an input
bound to `$s.midpoint.x`) translates the segment so that its midpoint is the one written, as a point
written from the midpoint, dragged, does (lineSegment.drag).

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
name: a vertical segment's slope is Infinity whichever way it points, and a segment of length 0 has none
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
        - { ref: $t.slope, value: .inf }
        - { ref: $u.length, value: 0 }
expectedFailures:
    js:
        ref: "#4423"
        reason: "the slope of a segment pointing down is -Infinity"
        fails:
            - "after the load: $t.slope is"
    cells:
        ref: "#4424"
        reason: "the slope of a segment pointing down is -Infinity"
        fails:
            - "after the load: $t.slope is"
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
name: a slope or a length written turns or scales a segment placed by a midpoint, a slope or a length, about its midpoint
doenetML: |
    <number name="m">0</number>
    <graph>
      <lineSegment name="a" endpoints="(0,0)" midpoint="(2,0)"/>
      <lineSegment name="b" endpoints="(0,0)" midpoint="(2,0)"/>
      <lineSegment name="c" endpoints="(0,0)" slope="0" length="4"/>
      <lineSegment name="d" endpoints="(0,0)" slope="0" length="4"/>
      <lineSegment name="e" midpoint="(2,0)" slope="0" length="4"/>
      <lineSegment name="f" midpoint="(2,0)" slope="0" length="4"/>
      <lineSegment name="g" slope="0" length="4"/>
      <lineSegment name="h" slope="$m" length="4"/>
    </graph>
    <mathInput name="ia">$a.slope</mathInput>
    <mathInput name="ib">$b.length</mathInput>
    <mathInput name="ic">$c.slope</mathInput>
    <mathInput name="id">$d.length</mathInput>
    <mathInput name="ie">$e.slope</mathInput>
    <mathInput name="if">$f.length</mathInput>
    <mathInput name="ig">$g.length</mathInput>
    <mathInput name="ih">$h.slope</mathInput>
expect:
    renders:
        a: { endpoints: [[0, 0], [4, 0]] }
        c: { endpoints: [[0, 0], [4, 0]] }
        e: { endpoints: [[0, 0], [4, 0]] }
        g: { endpoints: [[0, 0], [4, 0]] }
        h: { endpoints: [[0, 0], [4, 0]] }
steps:
    - do: typeMath
      name: ia
      value: "1"
      expect:
          renders:
              a:
                  endpoints:
                      [
                          [0.5857864376269049, -1.4142135623730951],
                          [3.414213562373095, 1.4142135623730951],
                      ]
    - do: typeMath
      name: ib
      value: "6"
      expect:
          renders:
              b: { endpoints: [[-1, 0], [5, 0]] }
    - do: typeMath
      name: ic
      value: "1"
      expect:
          renders:
              c:
                  endpoints:
                      [
                          [0.5857864376269049, -1.4142135623730951],
                          [3.414213562373095, 1.4142135623730951],
                      ]
    - do: typeMath
      name: id
      value: "6"
      expect:
          renders:
              d: { endpoints: [[-1, 0], [5, 0]] }
    - do: typeMath
      name: ie
      value: "1"
      expect:
          renders:
              e:
                  endpoints:
                      [
                          [0.5857864376269049, -1.4142135623730951],
                          [3.414213562373095, 1.4142135623730951],
                      ]
    - do: typeMath
      name: if
      value: "6"
      expect:
          renders:
              f: { endpoints: [[-1, 0], [5, 0]] }
    - do: typeMath
      name: ig
      value: "6"
      expect:
          renders:
              g: { endpoints: [[-1, 0], [5, 0]] }
    - do: typeMath
      name: ih
      value: "1"
      expect:
          renders:
              h:
                  endpoints:
                      [
                          [0.5857864376269049, -1.4142135623730951],
                          [3.414213562373095, 1.4142135623730951],
                      ]
          references:
              - { ref: $h.slope, value: 1 }
              - { ref: $h.length, value: 4 }
```

```yaml case
name: a negative length typed into an input bound to the length is ignored, and the input snaps back
doenetML: |
    <graph>
      <point name="A">(3,4)</point>
      <point name="B">(7,-2)</point>
      <lineSegment name="l" endpoints="$A $B"/>
    </graph>
    <mathInput name="ml" bindValueTo="$l.length"/>
expect:
    references:
        - { ref: $l.length, value: 7.211102550927978 }
steps:
    - do: drag
      name: A
      to: [7, 3]
      expect:
          references:
              - { ref: $l.length, value: 5 }
    - do: typeMath
      name: ml
      value: "10"
      expect:
          shows: "[graph: point, point, lineSegment] [10]"
          renders:
              A: { coords: [7, 5.5] }
              B: { coords: [7, -4.5] }
          references:
              - { ref: $l.length, value: 10 }
    - do: typeMath
      name: ml
      value: "-3"
      expect:
          shows: "[graph: point, point, lineSegment] [10]"
          renders:
              A: { coords: [7, 5.5] }
              B: { coords: [7, -4.5] }
          references:
              - { ref: $l.length, value: 10 }
    - do: drag
      name: B
      to: [-9, 5]
      expect:
          references:
              - { ref: $l.length, value: 16.00781059358212 }
```

```yaml case
name: a midpoint written through an input translates the segment, also one with a coordinate that isn't a number
doenetML: |
    <mathInput name="a" prefill="q"/>
    <graph>
      <lineSegment name="s" endpoints="(0,0) (4,0)"/>
      <lineSegment name="l" endpoints="($a,0) (2,0)"/>
    </graph>
    <math name="cx">$l.midpoint.x</math>
    <mathInput name="ms">$s.midpoint.x</mathInput>
    <mathInput name="mi">$l.midpoint.x</mathInput>
expect:
    references:
        - { ref: $s.midpoint, value: "(2,0)" }
        - { ref: $cx, value: "(q+2)/2" }
steps:
    - do: typeMath
      name: ms
      value: "5"
      expect:
          renders:
              s: { endpoints: [[3, 0], [7, 0]] }
          references:
              - { ref: $s.midpoint, value: "(5,0)" }
              - { ref: $s.length, value: 4 }
              - { ref: $s.slope, value: 0 }
    - do: typeMath
      name: mi
      value: "5"
      expect:
          references:
              - { ref: $l.midpoint, value: "(5,0)" }
              - { ref: "$l.endpoints[1]", value: "((q+8)/2,0)" }
              - { ref: "$l.endpoints[2]", value: "((12-q)/2,0)" }
              - { ref: $a, value: "(q+8)/2" }
expectedFailures:
    cells:
        ref: "#3441"
        reason: "the coordinate that isn't a number is NaN, and so is the midpoint, so the write doesn't move the segment"
        fails:
            - "after the load: $cx is"
            - "after step 2 (typeMath): $l.midpoint is"
            - "after step 2 (typeMath): $l.endpoints[1] is"
            - "after step 2 (typeMath): $l.endpoints[2] is"
            - "after step 2 (typeMath): $a is"
```

```yaml case
name: the slope of a segment with a coordinate that is blank or isn't a number is a blank
doenetML: |
    <mathInput name="mi"/>
    <lineSegment name="blank" endpoints="($mi,1) (3,4)"/>
    <lineSegment name="symbolic" endpoints="(a,1) (3,4)"/>
    <lineSegment name="numeric" endpoints="(0,1) (3,4)"/>
    <p name="p">$blank.slope, $symbolic.slope, $numeric.slope</p>
expect:
    showsOf:
        - { name: p, shows: "＿, ＿, 1" }
steps:
    - do: typeMath
      name: mi
      value: "0"
      expect:
          showsOf:
              - { name: p, shows: "1, ＿, 1" }
          references:
              - { ref: $blank.slope, value: 1 }
expectedFailures:
    js:
        ref: "#4407"
        reason: "the slope is NaN, not a blank"
        fails:
            - "after the load: p shows"
            - "after step 1 (typeMath): p shows"
    cells:
        ref: "#3441"
        reason: "the slope from a coordinate that isn't a number is NaN"
        fails:
            - "after the load: p shows"
            - "after step 1 (typeMath): p shows"
```

```yaml case
name: an index from an input reaches an endpoint, and a second one its coordinate
doenetML: |
    <graph><lineSegment name="l" endpoints="(2,-3) (3,4)"/></graph>
    <mathInput name="n" prefill="1"/>
    <p name="a">$l.endpoints[$n]</p>
    <p name="b">$l.endpoints[2][$n]</p>
expect: { shows: "[graph: lineSegment] [1] (2,-3) 3" }
steps:
    - { do: typeMath, name: n, value: "2", expect: { shows: "[graph: lineSegment] [2] (3,4) 4" } }
    - { do: typeMath, name: n, value: "3", expect: { shows: "[graph: lineSegment] [3] ＿ ＿" } }
expectedFailures:
    cells:
        ref: "#3447"
        reason: "an index into endpoints gives that endpoint's first coordinate, not the endpoint"
        fails:
            - "after the load: shows"
            - "after step 1 (typeMath): shows"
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
name: a label and a labelPosition from inputs follow them
doenetML: |
    <graph>
      <lineSegment name="s" endpoints="(1,2) (3,4)" labelPosition="$pos"><label>$lab</label></lineSegment>
    </graph>
    <textInput name="lab" prefill="line"/>
    <textInput name="pos" prefill="upperRight"/>
expect:
    renders:
        s: { label: line, labelPosition: upperright }
steps:
    - do: typeText
      name: lab
      value: l
      expect:
          renders:
              s: { label: l, labelPosition: upperright }
    - do: typeText
      name: pos
      value: upperLeft
      expect:
          renders:
              s: { label: l, labelPosition: upperleft }
    - do: typeText
      name: pos
      value: lowerRight
      expect:
          renders:
              s: { labelPosition: lowerright }
    - do: typeText
      name: pos
      value: lowerLeft
      expect:
          renders:
              s: { labelPosition: lowerleft }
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
one endpoint, that endpoint moves where it is dropped and the other stays where it is, whatever the
segment is written with: a segment placed by a `midpoint`, a `slope` or a `length` takes the two
endpoints the drag leaves, and its midpoint, slope and length follow them. Where the drag lands is
what every change does (INTERACTION-1.2): an endpoint written from a point moves that point, and a
`midpoint`, `slope` or `length` written from another value is written back to it. A segment placed
by both a `slope` and a `length` is written back with the slope of its endpoints, `Infinity` when
vertical, and the length signed for its direction: a slope points to the right, and `Infinity` up
(lineSegment.defined-by), so where the drag leaves the second endpoint to the left of the first,
or straight below it, whichever endpoint is dragged, the length is written back negative, which points the segment the other way, and
the endpoint stays where it was dropped. With its second endpoint dragged 2 units straight below
the first, it writes back the slope `Infinity` and the length -2. Its `length` property stays the distance
(lineSegment.properties). A segment placed by a `slope` and no `length`, its second endpoint dragged
straight below its first, writes back the slope `Infinity` too, and the dragged endpoint is kept,
not placed again from the slope, through a reload as well. A point extending an endpoint (`<point extend="$s.endpoints[1]"/>`) is
that endpoint, so dragging it is dragging that endpoint's handle: the endpoint moves alone and the
other holds, also for a segment placed by a `slope`, a `length` or a `midpoint`. A whole drag of a
segment whose endpoint is written from a point that is constrained moves the segment by where that
point lands, and one whose endpoint is written from a fixed point doesn't move (INTERACTION-1.4);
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
name: a drag writes back a vertical slope as Infinity, a length as the distance, and both where both are written
doenetML: |
    <number name="m">2</number>
    <number name="L">3</number>
    <number name="n">0</number>
    <number name="k">1</number>
    <number name="K">2</number>
    <graph>
      <lineSegment name="s" slope="$m"/>
      <lineSegment name="t" length="$L"/>
      <lineSegment name="v" midpoint="(0,0)" slope="$n" length="4"/>
      <lineSegment name="w" slope="$k" length="$K"/>
    </graph>
expect:
    renders:
        v: { endpoints: [[-2, 0], [2, 0]] }
        w: { endpoints: [[0, 0], [1.4142135623730951, 1.4142135623730951]] }
steps:
    - do: drag
      name: s
      part: 2
      to: [0, 3]
      expect:
          renders:
              s: { endpoints: [[0, 0], [0, 3]] }
          references:
              - { ref: $m, value: .inf }
    - do: drag
      name: s
      part: 2
      to: [-2, 0]
      expect:
          renders:
              s: { endpoints: [[0, 0], [-2, 0]] }
          references:
              - { ref: $m, value: 0 }
    - do: drag
      name: s
      part: 1
      to: [1, 1]
      expect:
          renders:
              s: { endpoints: [[1, 1], [-2, 0]] }
          references:
              - { ref: $m, value: 0.3333333333333333 }
              - { ref: $s.length, value: 3.1622776601683795 }
    - do: drag
      name: s
      to: [[2, 1], [-1, 0]]
      expect:
          renders:
              s: { endpoints: [[2, 1], [-1, 0]] }
          references:
              - { ref: $m, value: 0.3333333333333333 }
    - do: drag
      name: t
      part: 2
      to: [0, 4]
      expect:
          renders:
              t: { endpoints: [[0, 0], [0, 4]] }
          references:
              - { ref: $L, value: 4 }
    - do: drag
      name: t
      part: 2
      to: [0, -4]
      expect:
          renders:
              t: { endpoints: [[0, 0], [0, -4]] }
          references:
              - { ref: $L, value: 4 }
    - do: drag
      name: v
      part: 2
      to: [0, 2]
      expect:
          renders:
              v: { endpoints: [[-2, 0], [0, 2]] }
          references:
              - { ref: $n, value: 1 }
    - do: drag
      name: v
      part: 2
      to: [-3, 0]
      expect:
          renders:
              v: { endpoints: [[-2, 0], [-3, 0]] }
          references:
              - { ref: $n, value: 0 }
    - do: drag
      name: w
      part: 2
      to: [3, 0]
      expect:
          renders:
              w: { endpoints: [[0, 0], [3, 0]] }
          references:
              - { ref: $k, value: 0 }
              - { ref: $K, value: 3 }
    - do: drag
      name: w
      part: 1
      to: [1, 0]
      expect:
          renders:
              w: { endpoints: [[1, 0], [3, 0]] }
          references:
              - { ref: $k, value: 0 }
              - { ref: $K, value: 2 }
expectedFailures:
    cells:
        ref: "#3369, #4125"
        reason: "a drag of the first endpoint translates a segment placed by a slope, and a vertical segment reloads with no endpoints"
        fails:
            - "after step 3 (drag): renders s: endpoints"
            - "after step 3 (drag): $m is"
            - "after step 3 (drag): $s.length is"
            - "after step 10 (drag): renders w: endpoints"
            - "after step 10 (drag): $K is"
            - "after a save and reload: <graph>"
```

```yaml case
name: a drag writes back an endpoint and a slope, or an endpoint and a midpoint, written from points and numbers
doenetML: |
    <point name="P">(2,3)</point>
    <number name="m">0</number>
    <point name="Q">(1,2)</point>
    <point name="T">(4,6)</point>
    <graph>
      <lineSegment name="s" endpoints="$P" slope="$m"/>
      <lineSegment name="t" endpoints="$Q" midpoint="$T"/>
    </graph>
expect:
    renders:
        s: { endpoints: [[2, 3], [3, 3]] }
        t: { endpoints: [[1, 2], [7, 10]] }
    references:
        - { ref: $t.midpoint, value: "(4,6)" }
steps:
    - do: drag
      name: s
      part: 2
      to: [2, 6]
      expect:
          renders:
              s: { endpoints: [[2, 3], [2, 6]] }
          references:
              - { ref: $m, value: .inf }
              - { ref: $P, value: "(2,3)" }
    - do: drag
      name: s
      part: 1
      to: [0, 0]
      expect:
          renders:
              s: { endpoints: [[0, 0], [2, 6]] }
          references:
              - { ref: $P, value: "(0,0)" }
              - { ref: $m, value: 3 }
    - do: drag
      name: t
      part: 2
      to: [7, 1]
      expect:
          renders:
              t: { endpoints: [[1, 2], [7, 1]] }
          references:
              - { ref: $T, value: "(4,1.5)" }
              - { ref: $Q, value: "(1,2)" }
    - do: drag
      name: t
      part: 1
      to: [-1, 0]
      expect:
          renders:
              t: { endpoints: [[-1, 0], [7, 1]] }
          references:
              - { ref: $Q, value: "(-1,0)" }
              - { ref: $T, value: "(3,0.5)" }
expectedFailures:
    cells:
        ref: "#3369, #4125"
        reason: "a drag of the first endpoint translates a segment placed by an endpoint and a slope, and the slope written back as Infinity reloads as NaN"
        fails:
            - "after step 2 (drag): renders s: endpoints"
            - "after step 2 (drag): $m is"
            - "after a save and reload: <document>"
```

```yaml case
name: a segment placed by a slope and a length, its second endpoint dragged to the left, writes back a negative length and keeps the drop
doenetML: |
    <number name="m">0</number>
    <number name="L">3</number>
    <graph><lineSegment name="l" slope="$m" length="$L"/></graph>
expect:
    renders:
        l: { endpoints: [[0, 0], [3, 0]] }
    references:
        - { ref: $L, value: 3 }
        - { ref: $l.length, value: 3 }
steps:
    - do: drag
      name: l
      part: 2
      to: [-2, 0]
      expect:
          renders:
              l: { endpoints: [[0, 0], [-2, 0]] }
          references:
              - { ref: $m, value: 0 }
              - { ref: $L, value: -2 }
              - { ref: $l.length, value: 2 }
```

```yaml case
name: a vertical segment placed by a slope and a length, dragged, keeps the slope Infinity and puts the direction in the length's sign
doenetML: |
    <number name="m">Infinity</number>
    <number name="L">-3</number>
    <graph><lineSegment name="v" slope="$m" length="$L"/></graph>
expect:
    renders:
        v: { endpoints: [[0, 0], [0, -3]] }
    references:
        - { ref: $m, value: .inf }
        - { ref: $L, value: -3 }
        - { ref: $v.length, value: 3 }
        - { ref: $v.slope, value: .inf }
steps:
    - do: drag
      name: v
      part: 1
      to: [0, 1]
      expect:
          renders:
              v: { endpoints: [[0, 1], [0, -3]] }
          references:
              - { ref: $m, value: .inf }
              - { ref: $L, value: -4 }
              - { ref: $v.length, value: 4 }
    - do: drag
      name: v
      part: 2
      to: [0, 3]
      expect:
          renders:
              v: { endpoints: [[0, 1], [0, 3]] }
          references:
              - { ref: $m, value: .inf }
              - { ref: $L, value: 2 }
    - do: drag
      name: v
      part: 2
      to: [0, -1]
      expect:
          renders:
              v: { endpoints: [[0, 1], [0, -1]] }
          references:
              - { ref: $m, value: .inf }
              - { ref: $L, value: -2 }
              - { ref: $v.length, value: 2 }
              - { ref: $v.slope, value: .inf }
    - do: reload
      expect:
          renders:
              v: { endpoints: [[0, 1], [0, -1]] }
          references:
              - { ref: $m, value: .inf }
              - { ref: $L, value: -2 }
expectedFailures:
    js:
        ref: "#4423"
        reason: "a segment pointing down has the slope -Infinity, and a drag writes back -Infinity and the distance"
        fails:
            - "after the load: $v.slope is"
            - "after step 1 (drag): $m is"
            - "after step 1 (drag): $L is"
            - "after step 3 (drag): $m is"
            - "after step 3 (drag): $L is"
            - "after step 3 (drag): $v.slope is"
            - "after step 4 (reload): $m is"
            - "after step 4 (reload): $L is"
    cells:
        ref: "#4424, #3369, #4125"
        reason: "a segment pointing down has the slope -Infinity, and a drag writes back -Infinity and the distance; a drag of the first endpoint translates the segment, and a vertical segment reloads with no endpoints"
        fails:
            - "after the load: $v.slope is"
            - "after step 1 (drag): renders v: endpoints"
            - "after step 1 (drag): $L is"
            - "after step 1 (drag): $v.length is"
            - "after step 3 (drag): $m is"
            - "after step 3 (drag): $L is"
            - "after step 3 (drag): $v.slope is"
            - "after step 4 (reload): renders v: endpoints"
            - "after step 4 (reload): $m is"
            - "after step 4 (reload): $L is"
```

```yaml case
name: a segment placed by a slope and no length, dragged straight down, writes back Infinity and keeps the drop through a reload
doenetML: |
    <number name="m">1</number>
    <number name="n">1</number>
    <graph>
      <lineSegment name="s" slope="$m"/>
      <lineSegment name="t" endpoints="(1,1)" slope="$n"/>
    </graph>
expect:
    references:
        - { ref: $m, value: 1 }
        - { ref: $n, value: 1 }
steps:
    - do: drag
      name: s
      part: 2
      to: [0, -3]
      expect:
          renders:
              s: { endpoints: [[0, 0], [0, -3]] }
          references:
              - { ref: $m, value: .inf }
              - { ref: $s.slope, value: .inf }
    - do: drag
      name: t
      part: 2
      to: [1, -2]
      expect:
          renders:
              t: { endpoints: [[1, 1], [1, -2]] }
          references:
              - { ref: $n, value: .inf }
              - { ref: $t.slope, value: .inf }
    - do: reload
      expect:
          renders:
              s: { endpoints: [[0, 0], [0, -3]] }
              t: { endpoints: [[1, 1], [1, -2]] }
          references:
              - { ref: $m, value: .inf }
              - { ref: $n, value: .inf }
              - { ref: $s.slope, value: .inf }
expectedFailures:
    js:
        ref: "#4423"
        reason: "a drag straight down writes back the slope -Infinity"
        fails:
            - "after step 1 (drag): $m is"
            - "after step 1 (drag): $s.slope is"
            - "after step 2 (drag): $n is"
            - "after step 2 (drag): $t.slope is"
            - "after step 3 (reload): $m is"
            - "after step 3 (reload): $n is"
            - "after step 3 (reload): $s.slope is"
    cells:
        ref: "#4424, #4125"
        reason: "a drag straight down writes back the slope -Infinity, and a vertical segment reloads with no endpoints"
        fails:
            - "after step 1 (drag): $m is"
            - "after step 1 (drag): $s.slope is"
            - "after step 2 (drag): $n is"
            - "after step 2 (drag): $t.slope is"
            - "after step 3 (reload): renders s: endpoints"
            - "after step 3 (reload): renders t: endpoints"
            - "after step 3 (reload): $m is"
            - "after step 3 (reload): $n is"
            - "after step 3 (reload): $s.slope is"
```

```yaml case
name: a point extending an endpoint of a segment placed by a slope and a length is the endpoint, dragged alone
doenetML: |
    <graph>
      <lineSegment name="l" slope="1" length="2"/>
      <point extend="$l.endpoints[1]" name="p1"/>
      <lineSegment name="n" slope="1" length="2"/>
      <point extend="$n.endpoints[2]" name="p2"/>
      <lineSegment name="a" endpoints="(1,2)" slope="1" length="3"/>
      <point extend="$a.endpoints[1]" name="a1"/>
      <lineSegment name="b" endpoints="(1,2)" slope="1" length="3"/>
      <point extend="$b.endpoints[2]" name="b2"/>
    </graph>
expect:
    renders:
        l: { endpoints: [[0, 0], [1.4142135623730951, 1.4142135623730951]] }
        p1: { coords: [0, 0] }
        n: { endpoints: [[0, 0], [1.4142135623730951, 1.4142135623730951]] }
        p2: { coords: [1.4142135623730951, 1.4142135623730951] }
        a: { endpoints: [[1, 2], [3.1213203435596424, 4.121320343559642]] }
        a1: { coords: [1, 2] }
        b: { endpoints: [[1, 2], [3.1213203435596424, 4.121320343559642]] }
        b2: { coords: [3.1213203435596424, 4.121320343559642] }
    references:
        - { ref: $n.slope, value: 1 }
        - { ref: $n.length, value: 2 }
        - { ref: $b.slope, value: 1 }
        - { ref: $b.length, value: 3 }
steps:
    - do: drag
      name: p1
      to: [3, 1]
      expect:
          renders:
              l: { endpoints: [[3, 1], [1.4142135623730951, 1.4142135623730951]] }
              p1: { coords: [3, 1] }
    - do: drag
      name: p2
      to: [3, 0]
      expect:
          renders:
              n: { endpoints: [[0, 0], [3, 0]] }
              p2: { coords: [3, 0] }
          references:
              - { ref: $n.slope, value: 0 }
              - { ref: $n.length, value: 3 }
    - do: drag
      name: a1
      to: [4, 0]
      expect:
          renders:
              a: { endpoints: [[4, 0], [3.1213203435596424, 4.121320343559642]] }
              a1: { coords: [4, 0] }
    - do: drag
      name: b2
      to: [4, 2]
      expect:
          renders:
              b: { endpoints: [[1, 2], [4, 2]] }
              b2: { coords: [4, 2] }
          references:
              - { ref: $b.slope, value: 0 }
              - { ref: $b.length, value: 3 }
expectedFailures:
    js:
        ref: "#4406"
        reason: "a drag of a point extending the first endpoint translates the whole segment"
        fails:
            - "after step 1 (drag): renders l: endpoints"
            - "after step 3 (drag): renders a: endpoints"
    cells:
        ref: "#4406"
        reason: "a drag of a point extending the first endpoint translates the whole segment"
        fails:
            - "after step 1 (drag): renders l: endpoints"
            - "after step 3 (drag): renders a: endpoints"
```

```yaml case
name: a point extending an endpoint of a segment placed by a midpoint is the endpoint, dragged alone
doenetML: |
    <point name="dp1">(1,2)</point>
    <point name="T">(4,6)</point>
    <point name="U">(2,0)</point>
    <number name="m">0</number>
    <number name="L">4</number>
    <point name="V">(0,0)</point>
    <graph>
      <lineSegment name="b" endpoints="$dp1" midpoint="$T"/>
      <point extend="$b.endpoints[2]" name="b2"/>
      <lineSegment name="c" endpoints="(-3,1)" midpoint="(5,3)" midpointOffset="-1"/>
      <point extend="$c.endpoints[1]" name="c1"/>
      <lineSegment name="d" midpoint="$U" slope="0" length="4"/>
      <point extend="$d.endpoints[1]" name="d1"/>
      <lineSegment name="e" midpoint="$V" slope="$m" length="$L"/>
      <point extend="$e.endpoints[2]" name="e2"/>
    </graph>
expect:
    renders:
        b: { endpoints: [[1, 2], [7, 10]] }
        b2: { coords: [7, 10] }
        c: { endpoints: [[-3, 1], [null, null]] }
        c1: { coords: [-3, 1] }
        d: { endpoints: [[0, 0], [4, 0]] }
        e: { endpoints: [[-2, 0], [2, 0]] }
        e2: { coords: [2, 0] }
steps:
    - do: drag
      name: b2
      to: [7, 1]
      expect:
          renders:
              b: { endpoints: [[1, 2], [7, 1]] }
          references:
              - { ref: $T, value: "(4,1.5)" }
              - { ref: $dp1, value: "(1,2)" }
    - do: drag
      name: c1
      to: [2, -4]
      expect:
          renders:
              c: { endpoints: [[2, -4], [null, null]] }
              c1: { coords: [2, -4] }
    - do: drag
      name: d1
      to: [2, 0]
      expect:
          renders:
              d: { endpoints: [[2, 0], [4, 0]] }
          references:
              - { ref: $U, value: "(3,0)" }
              - { ref: $d.length, value: 2 }
    - do: drag
      name: e2
      to: [0, 2]
      expect:
          renders:
              e: { endpoints: [[-2, 0], [0, 2]] }
              e2: { coords: [0, 2] }
          references:
              - { ref: $V, value: "(-1,1)" }
              - { ref: $m, value: 1 }
              - { ref: $L, value: 2.8284271247461903 }
expectedFailures:
    js:
        ref: "#4406"
        reason: "a drag of a point extending the first endpoint translates the whole segment, and its midpoint's point with it"
        fails:
            - "after step 3 (drag): renders d: endpoints"
            - "after step 3 (drag): $U is"
            - "after step 3 (drag): $d.length is"
    cells:
        ref: "#4406"
        reason: "a drag of a point extending the first endpoint translates the whole segment, and its midpoint's point with it"
        fails:
            - "after step 3 (drag): renders d: endpoints"
            - "after step 3 (drag): $U is"
            - "after step 3 (drag): $d.length is"
```

```yaml case
name: a segment placed by a midpoint alone from a point, dragged by an endpoint, moves the point
doenetML: |
    <graph>
      <point name="W">(2,3)</point>
      <lineSegment name="s" midpoint="$W"/>
    </graph>
expect:
    renders:
        s: { endpoints: [[1.5, 3], [2.5, 3]] }
steps:
    - do: drag
      name: s
      part: 2
      to: [2.5, 4]
      expect:
          renders:
              s: { endpoints: [[1.5, 3], [2.5, 4]] }
              W: { coords: [2, 3.5] }
          references:
              - { ref: $s.slope, value: 1 }
              - { ref: $s.length, value: 1.4142135623730951 }
```

```yaml case
name: an endpoint from a fixed point holds through a point extending it, and through extends of the segment
doenetML: |
    <graph name="g1">
      <point name="p" hide fixed>(-5,9)</point>
      <lineSegment name="l" endpoints="$p"/>
      <point name="P1" extend="$l.endpoints[1]"/>
      <point name="P2" extend="$l.endpoints[2]"/>
    </graph>
    <graph name="g2"><lineSegment name="l" extend="$g1.l"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        g1.l: { endpoints: [[-5, 9], [0, 0]] }
        g3.l: { endpoints: [[-5, 9], [0, 0]] }
steps:
    - do: drag
      name: g1.P1
      to: [7, -3]
      expect:
          renders:
              g1.l: { endpoints: [[-5, 9], [0, 0]] }
              g1.P1: { coords: [-5, 9] }
    - do: drag
      name: g1.P2
      to: [-1, -4]
      expect:
          renders:
              g1.l: { endpoints: [[-5, 9], [-1, -4]] }
              g2.l: { endpoints: [[-5, 9], [-1, -4]] }
              g3.l: { endpoints: [[-5, 9], [-1, -4]] }
    - do: drag
      name: g2.l
      to: [[0, 18], [4, 5]]
      expect:
          renders:
              g1.l: { endpoints: [[-5, 9], [-1, -4]] }
              g2.l: { endpoints: [[-5, 9], [-1, -4]] }
    - do: drag
      name: g3.l
      part: 1
      to: [-3, 7]
      expect:
          renders:
              g1.l: { endpoints: [[-5, 9], [-1, -4]] }
              g3.l: { endpoints: [[-5, 9], [-1, -4]] }
    - do: drag
      name: g3.l
      part: 2
      to: [-8, -4]
      expect:
          renders:
              g1.l: { endpoints: [[-5, 9], [-8, -4]] }
              g2.l: { endpoints: [[-5, 9], [-8, -4]] }
              g3.l: { endpoints: [[-5, 9], [-8, -4]] }
              g1.P2: { coords: [-8, -4] }
    - do: drag
      name: g3.l
      to: [[-13, 7], [-16, -6]]
      expect:
          renders:
              g1.l: { endpoints: [[-5, 9], [-8, -4]] }
              g3.l: { endpoints: [[-5, 9], [-8, -4]] }
```

```yaml case
name: draggable and endpointsDraggable from inputs follow them
doenetML: |
    <graph>
      <lineSegment name="s" endpoints="(1,3) (5,7)" draggable="$d" endpointsDraggable="$e"/>
    </graph>
    <booleanInput name="d"/>
    <booleanInput name="e"/>
expect:
    renders:
        s: { endpoints: [[1, 3], [5, 7]], movable: false, endpointsMovable: false }
    references:
        - { ref: $s.draggable, value: false }
        - { ref: $s.endpointsDraggable, value: false }
steps:
    - do: drag
      name: s
      part: 1
      to: [4, 7]
      expect:
          renders:
              s: { endpoints: [[1, 3], [5, 7]] }
    - do: drag
      name: s
      part: 2
      to: [4, 7]
      expect:
          renders:
              s: { endpoints: [[1, 3], [5, 7]] }
    - do: drag
      name: s
      to: [[4, 7], [8, 11]]
      expect:
          renders:
              s: { endpoints: [[1, 3], [5, 7]] }
    - do: setBoolean
      name: e
      value: true
      expect:
          renders:
              s: { movable: false, endpointsMovable: true }
          references:
              - { ref: $s.draggable, value: false }
              - { ref: $s.endpointsDraggable, value: true }
    - do: drag
      name: s
      part: 1
      to: [4, 7]
      expect:
          renders:
              s: { endpoints: [[4, 7], [5, 7]] }
    - do: drag
      name: s
      part: 2
      to: [-5, -1]
      expect:
          renders:
              s: { endpoints: [[4, 7], [-5, -1]] }
    - do: drag
      name: s
      to: [[3, 8], [-6, 0]]
      expect:
          renders:
              s: { endpoints: [[4, 7], [-5, -1]] }
    - do: setBoolean
      name: d
      value: true
      expect:
          renders:
              s: { movable: true, endpointsMovable: true }
          references:
              - { ref: $s.draggable, value: true }
              - { ref: $s.endpointsDraggable, value: true }
    - do: drag
      name: s
      part: 1
      to: [-3, 2]
      expect:
          renders:
              s: { endpoints: [[-3, 2], [-5, -1]] }
    - do: drag
      name: s
      part: 2
      to: [-9, 0]
      expect:
          renders:
              s: { endpoints: [[-3, 2], [-9, 0]] }
    - do: drag
      name: s
      to: [[3, 8], [-3, 6]]
      expect:
          renders:
              s: { endpoints: [[3, 8], [-3, 6]] }
    - do: setBoolean
      name: e
      value: false
      expect:
          renders:
              s: { movable: true, endpointsMovable: false }
          references:
              - { ref: $s.draggable, value: true }
              - { ref: $s.endpointsDraggable, value: false }
    - do: drag
      name: s
      part: 1
      to: [9, 3]
      expect:
          renders:
              s: { endpoints: [[3, 8], [-3, 6]] }
    - do: drag
      name: s
      part: 2
      to: [9, 3]
      expect:
          renders:
              s: { endpoints: [[3, 8], [-3, 6]] }
    - do: drag
      name: s
      to: [[-4, 1], [-10, -1]]
      expect:
          renders:
              s: { endpoints: [[-4, 1], [-10, -1]] }
expectedFailures:
    cells:
        ref: "#3320"
        reason: "draggable and endpointsDraggable read as a number, 1 or 0"
        fails:
            - "after the load: $s.draggable is"
            - "after the load: $s.endpointsDraggable is"
            - "after step 4 (setBoolean): $s.draggable is"
            - "after step 4 (setBoolean): $s.endpointsDraggable is"
            - "after step 8 (setBoolean): $s.draggable is"
            - "after step 8 (setBoolean): $s.endpointsDraggable is"
            - "after step 12 (setBoolean): $s.draggable is"
            - "after step 12 (setBoolean): $s.endpointsDraggable is"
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
    - do: drag
      name: l
      to: [[0, 0], [6, 2]]
      expect:
          renders:
              M: { coords: [3, 1] }
          references:
              - { ref: $l.midpoint.x, value: 3 }
```

```yaml case
name: a point written from the midpoint of a segment placed by a midpoint, a slope or a length, dragged, translates it
doenetML: |
    <graph>
      <lineSegment name="a" endpoints="(1,2)" midpoint="(2,3)"/>
      <point name="A">$a.midpoint</point>
      <lineSegment name="b" endpoints="(1,2)" slope="1" length="3"/>
      <point name="B">$b.midpoint</point>
      <point name="T">(2,3)</point>
      <lineSegment name="c" midpoint="$T" slope="0" length="4"/>
      <point name="C">$c.midpoint</point>
      <lineSegment name="d" slope="1" length="2"/>
      <point name="D">$d.midpoint</point>
    </graph>
expect:
    renders:
        a: { endpoints: [[1, 2], [3, 4]] }
        c: { endpoints: [[0, 3], [4, 3]] }
steps:
    - do: drag
      name: A
      to: [5, 3]
      expect:
          renders:
              a: { endpoints: [[4, 2], [6, 4]] }
    - do: drag
      name: A
      to: [5, 7]
      expect:
          renders:
              a: { endpoints: [[4, 6], [6, 8]] }
    - do: drag
      name: A
      to: [0, 0]
      expect:
          renders:
              a: { endpoints: [[-1, -1], [1, 1]] }
    - do: drag
      name: B
      to: [0, 0]
      expect:
          renders:
              b:
                  endpoints:
                      [
                          [-1.0606601717798212, -1.0606601717798212],
                          [1.0606601717798212, 1.0606601717798212],
                      ]
          references:
              - { ref: $b.slope, value: 1 }
              - { ref: $b.length, value: 3 }
    - do: drag
      name: C
      to: [6, -2]
      expect:
          renders:
              c: { endpoints: [[4, -2], [8, -2]] }
              T: { coords: [6, -2] }
          references:
              - { ref: $c.slope, value: 0 }
              - { ref: $c.length, value: 4 }
    - do: drag
      name: D
      to: [0, 0]
      expect:
          renders:
              d:
                  endpoints:
                      [
                          [-0.7071067811865476, -0.7071067811865476],
                          [0.7071067811865476, 0.7071067811865476],
                      ]
          references:
              - { ref: $d.slope, value: 1 }
              - { ref: $d.length, value: 2 }
```
