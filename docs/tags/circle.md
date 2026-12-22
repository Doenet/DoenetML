# `<circle>`

What a `<circle>` does: how it is given by its center, its radius and points it passes through,
what it gives as properties, how a reader drags it, and how it is drawn. This is a tag spec
([README](README.md)): each statement has an id from what it says, `circle.definition`, and under
it the cases that check it, run on the JavaScript core and the cells core. The statements are
grouped under headings that carry no id. What every graphical object shares (`fixed`,
`fixLocation`, `draggable`, a drag passing back through what a point is written from, a
reference, a reload, a click, being drawn in its style with its label) is stated by the
principles, and checked there, with circles among their cases; a statement here names the
principle, and its cases check only what is particular to a circle.

A result reads as the principle cases do: `shows` is what the document shows, a graph the kinds it
draws, `[graph: circle]`; `renders` is what a circle in a graph is drawn as (its center and radius,
whether it is filled, its label, its style, and whether a reader can drag it); a reference check is
a reference's exact `value`, written at the end of the document without changing it.

## Definition

### circle.definition: a circle is given by its `center` and its `radius`

**Statement.** `center` is a circle's center, a point, and `radius` its radius. Unwritten, the
center is the origin and the radius 1. A comma outside brackets in `center`, as in `center="1, 2"`,
is an error at the circle (LISTS-1.7). A negative radius is 0. A point may be a reference to a
point, which it then is (ATTRIBUTES-1.2: a drag of the circle moves the point, INTERACTION-1.2).
With nothing else written, a circle isn't filled, has no label, and a reader can drag it. Outside a
graph a circle draws nothing, and its properties can still be read: at the document's top level
with no diagnostic, and in a paragraph with a warning that it does nothing there (DIAGNOSTICS-2.1,
whose cases have circles among them).

```yaml case
name: the default circle, and one with a center and a radius
doenetML: |
    <graph>
      <circle name="a"/>
      <circle name="b" center="(1,2)" radius="3"/>
    </graph>
expect:
    shows: "[graph: circle, circle]"
    renders:
        a:
            kind: circle
            center: [0, 0]
            radius: 1
            filled: false
            label: ""
            labelHasLatex: false
            movable: true
        b: { center: [1, 2], radius: 3 }
```

```yaml case
name: a radius alone, a center alone, and a center from a point
doenetML: |
    <graph>
      <point name="O">(-1,3)</point>
      <circle name="r" radius="2"/>
      <circle name="c" center="(1,2)"/>
      <circle name="o" center="$O" radius="2"/>
    </graph>
expect:
    renders:
        r: { center: [0, 0], radius: 2 }
        c: { center: [1, 2], radius: 1 }
        o: { center: [-1, 3], radius: 2 }
```

```yaml case
# Pinning: no principle decides what a negative radius gives; both cores make it 0.
name: a negative radius is 0
doenetML: <graph><circle name="c" radius="-2"/></graph>
expect:
    renders:
        c: { center: [0, 0], radius: 0 }
    references:
        - { ref: $c.radius, value: 0 }
        - { ref: $c.area, value: 0 }
```

```yaml case
name: outside a graph a circle draws nothing, and its properties are read
doenetML: <circle name="c" center="(1,2)" radius="2"/><p>$c.radius $c.diameter</p>
expect:
    shows: "2 4"
```

```yaml case
name: a comma outside brackets in a circle's center is an error, less-than and greater-than signs around it or not
doenetML: <graph><circle center="1,2"/><circle center="&lt;1,2&gt;"/></graph>
expect:
    diagnostics:
        - { level: error, marks: '<circle center="1,2"/>', code: doenet-e0098 }
        - { level: error, marks: '<circle center="&lt;1,2&gt;"/>', code: doenet-e0098 }
expectedFailures:
    cells:
        ref: "#4402"
        reason: "no diagnostic for the first, and a warning for the second"
        fails:
            - 'after the load: no error at "<circle center=\"1,2\"/>"'
            - 'after the load: no error at "<circle center=\"&lt;1,2&gt;\"/>"'
            - 'after the load: unexpected warning doenet-w0033 at "<circle center=\"&lt;1,2&gt;\"/>"'
```

### circle.through: points written as `through` the circle passes through

**Statement.** `through` lists points the circle passes through, separated by spaces or by commas,
and with `center` and `radius` they define it. One point with neither: a circle of radius 1 whose
center is straight below the point. One point and a `radius`: the center is straight below the
point by the radius. A `center` and one point: the radius is their distance. Two points: the
smallest circle through them, centered at their midpoint (for two that are the same, radius 0 at
them). Two points and a `radius`: the circle of that radius through them whose center is to the
left of the chord going from the first point to the second. Three points: the circle through all
three. A point may be a reference to a point (a drag of the circle moves it, INTERACTION-1.2), and a
list of points written as `through` gives one point per entry (LISTS-2.2).

```yaml case
# Pinning: where the center of a circle through one point, with or without a radius, is placed
# isn't decided by a principle; both cores put it straight below the point.
name: one point, alone, with a radius, and with a center
doenetML: |
    <graph>
      <circle name="a" through="(3,4)"/>
      <circle name="b" through="(3,4)" radius="2"/>
      <circle name="c" center="(-1,1)" through="(2,5)"/>
    </graph>
expect:
    renders:
        a: { center: [3, 3], radius: 1 }
        b: { center: [3, 2], radius: 2 }
        c: { center: [-1, 1], radius: 5 }
```

```yaml case
# Pinning: which side of two points the center of a circle of a written radius goes isn't decided by
# a principle; both cores put it to the left of the chord from the first point to the second.
name: two points, alone and with a radius, in either order
doenetML: |
    <graph>
      <circle name="a" through="(-2,0) (2,0)"/>
      <circle name="b" through="(-2,0), (2,0)" radius="5"/>
      <circle name="c" through="(2,0) (-2,0)" radius="5"/>
    </graph>
expect:
    renders:
        a: { center: [0, 0], radius: 2 }
        b: { center: [0, 4.58257569495584], radius: 5 }
        c: { center: [0, -4.58257569495584], radius: 5 }
```

```yaml case
# The smallest circle through two points that are the same is the point itself: radius 0, at it.
name: two points that are the same, written or dragged onto each other, give a circle of radius 0 at them
doenetML: |
    <graph>
      <circle name="a" through="(2,3) (2,3)"/>
      <point name="A">(2,-3)</point>
      <point name="B">(3,4)</point>
      <circle name="b" through="$A $B"/>
    </graph>
    <p name="p">$a.radius</p>
    <p name="q">$b.radius</p>
expect:
    renders:
        a: { center: [2, 3], radius: 0 }
    showsOf:
        - { name: p, shows: "0" }
steps:
    - do: drag
      name: B
      to: [2, -3]
      expect:
          renders:
              b: { center: [2, -3], radius: 0 }
          showsOf:
              - { name: q, shows: "0" }
```

```yaml case
name: three points, written and from points
doenetML: |
    <graph>
      <point name="A">(-1,0)</point>
      <point name="B">(1,0)</point>
      <circle name="a" through="(-1,0) (1,0) (0,1)"/>
      <circle name="b" through="$A $B (0,-1)"/>
    </graph>
expect:
    renders:
        a: { center: [0, 0], radius: 1 }
        b: { center: [0, 0], radius: 1 }
```

```yaml case
name: a list of points gives one point per entry
doenetML: |
    <list type="point" name="pts">(-2,0) (2,0)</list>
    <graph><circle name="c" through="$pts"/></graph>
expect:
    renders:
        c: { center: [0, 0], radius: 2 }
expectedFailures:
    cells:
        ref: "#4058"
        reason: "a list of points as through gives only its first point"
        fails:
            - "after the load: renders c: center"
            - "after the load: renders c: radius"
```

### circle.overspecified: what a circle can't use is ignored, with a warning at `through`

**Statement.** A written `center` and `radius` are used first; `through` supplies only what they
leave: with both written, no point; with `center`, its first point; with `radius`, its first two;
with neither, its first three. The points past those are ignored, with a warning at `through`
(DIAGNOSTICS-2.8), and the circle is drawn from what is used.

```yaml case
name: through points past what the circle needs are ignored, with a warning at through
doenetML: |
    <graph>
      <circle name="a" through="(0,0) (2,0) (0,2) (5,5)"/>
      <circle name="b" center="(1,2)" radius="1" through="(3,4)"/>
      <circle name="c" center="(1,2)" through="(4,6) (3,4)"/>
      <circle name="d" radius="5" through="(-3,0) (3,0) (9,9)"/>
    </graph>
expect:
    renders:
        a: { center: [1, 1], radius: 1.4142135623730951 }
        b: { center: [1, 2], radius: 1 }
        c: { center: [1, 2], radius: 5 }
        d: { center: [0, 4], radius: 5 }
    diagnostics:
        - { level: warning, marks: 'through="(0,0) (2,0) (0,2) (5,5)"' }
        - { level: warning, marks: 'through="(3,4)"' }
        - { level: warning, marks: 'through="(4,6) (3,4)"' }
        - { level: warning, marks: 'through="(-3,0) (3,0) (9,9)"' }
expectedFailures:
    js:
        ref: "#4167"
        reason: "no circle is made from what can be used: the center or the radius is blank, with a warning at the whole tag"
        fails:
            - "after the load: renders a: center"
            - "after the load: renders a: radius"
            - "after the load: renders b: center"
            - "after the load: renders b: radius"
            - "after the load: renders c: radius"
            - "after the load: renders d: center"
            - 'after the load: no warning at "through=\"(0,0) (2,0) (0,2) (5,5)\""'
            - 'after the load: no warning at "through=\"(3,4)\""'
            - 'after the load: no warning at "through=\"(4,6) (3,4)\""'
            - 'after the load: no warning at "through=\"(-3,0) (3,0) (9,9)\""'
            - 'after the load: unexpected warning doenet-w0028 at "<circle name=\"a\"'
            - 'after the load: unexpected warning doenet-w0029 at "<circle name=\"b\"'
            - 'after the load: unexpected warning doenet-w0030 at "<circle name=\"c\"'
            - 'after the load: unexpected warning doenet-w0032 at "<circle name=\"d\"'
    cells:
        ref: "#4167"
        reason: "no circle is made from what can be used: the center and the radius are blank, with a warning at the whole tag"
        fails:
            - "after the load: renders a: center"
            - "after the load: renders a: radius"
            - "after the load: renders b: center"
            - "after the load: renders b: radius"
            - "after the load: renders c: center"
            - "after the load: renders c: radius"
            - "after the load: renders d: center"
            - "after the load: renders d: radius"
            - 'after the load: no warning at "through=\"(0,0) (2,0) (0,2) (5,5)\""'
            - 'after the load: no warning at "through=\"(3,4)\""'
            - 'after the load: no warning at "through=\"(4,6) (3,4)\""'
            - 'after the load: no warning at "through=\"(-3,0) (3,0) (9,9)\""'
            - 'after the load: unexpected warning doenet-w0028 at "<circle name=\"a\"'
            - 'after the load: unexpected warning doenet-w0029 at "<circle name=\"b\"'
            - 'after the load: unexpected warning doenet-w0030 at "<circle name=\"c\"'
            - 'after the load: unexpected warning doenet-w0032 at "<circle name=\"d\"'
```

### circle.degenerate: points no circle passes through give none, with a warning or an info

**Statement.** Three points in a line, or two points farther apart than twice a written radius,
make no circle: the circle isn't drawn, and its center, radius and the measures from them are
blank (VALUES-1.2). When the points are written as literals, that is a warning at `through`; when
they can change (points a reader drags, an input), an info there (DIAGNOSTICS-2.1,
DIAGNOSTICS-2.2), which goes once they make a circle.

```yaml case
name: three points written in a line make no circle, with a warning
doenetML: |
    <graph><circle name="c" through="(0,0) (1,1) (2,2)"/></graph>
    <p name="p">$c.radius</p>
    <p name="q">$c.area</p>
expect:
    showsOf:
        - { name: p, shows: "＿" }
        - { name: q, shows: "＿" }
    renders:
        c: { radius: null }
    diagnostics:
        - { level: warning, marks: 'through="(0,0) (1,1) (2,2)"' }
expectedFailures:
    js:
        ref: "#4168"
        reason: "the area is a product of blanks, not a blank, and there is no diagnostic"
        fails:
            - "after the load: q shows"
            - 'after the load: no warning at "through=\"(0,0) (1,1) (2,2)\""'
    cells:
        ref: "#4168"
        reason: "the radius and the area are NaN, and there is no diagnostic"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'after the load: no warning at "through=\"(0,0) (1,1) (2,2)\""'
```

```yaml case
name: two points too far apart for the radius written make no circle, with a warning
doenetML: |
    <graph><circle name="c" radius="1" through="(-4,0) (4,0)"/></graph>
    <p name="p">$c.center</p>
expect:
    showsOf:
        - { name: p, shows: "( ＿, ＿ )" }
    diagnostics:
        - { level: warning, marks: 'through="(-4,0) (4,0)"' }
expectedFailures:
    js:
        ref: "#4168"
        reason: "the warning is at the whole tag, not at through"
        fails:
            - 'after the load: no warning at "through=\"(-4,0) (4,0)\""'
            - 'after the load: unexpected warning doenet-w0031 at "<circle name=\"c\"'
    cells:
        ref: "#4168, #4164"
        reason: "the center is NaN, and there is no warning"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "through=\"(-4,0) (4,0)\""'
```

```yaml case
name: three points a reader drags into a line make no circle, with an info
doenetML: |
    <graph>
      <point name="A">(0,0)</point>
      <point name="B">(1,1)</point>
      <point name="C">(2,2)</point>
      <circle name="c" through="$A $B $C"/>
    </graph>
    <p name="p">$c.radius</p>
expect:
    showsOf:
        - { name: p, shows: "＿" }
    diagnostics:
        - { level: info, marks: 'through="$A $B $C"' }
steps:
    - do: drag
      name: C
      to: [0, 2]
      expect:
          renders:
              c: { center: [0, 1], radius: 1 }
    - do: drag
      name: C
      to: [2, 2]
      expect:
          showsOf:
              - { name: p, shows: "＿" }
          diagnostics:
              - { level: info, marks: 'through="$A $B $C"' }
expectedFailures:
    js:
        ref: "#4168"
        reason: "no diagnostic"
        fails:
            - 'after the load: no info at "through=\"$A $B $C\""'
            - 'after step 2 (drag): no info at "through=\"$A $B $C\""'
    cells:
        ref: "#4168"
        reason: "the radius is NaN, and there is no diagnostic"
        fails:
            - "after the load: p shows"
            - 'after the load: no info at "through=\"$A $B $C\""'
            - "after step 2 (drag): p shows"
            - 'after step 2 (drag): no info at "through=\"$A $B $C\""'
```

### circle.empty-attribute: an empty `center` or `radius` is as if not written; an empty `through` is no points

**Statement.** An empty `center` or `radius` (`center=""`) is read as not written, with a warning at
it (DIAGNOSTICS-2.8): the center is the origin, the radius 1, or what the rest written makes. An
empty `through` (`through=""`) is a list of no points, a value a circle takes, with no diagnostic:
what it lacks comes from the defaults, as for any list too short to make the circle, so it is the
circle written with no points, and a `center` and `radius` written beside it are used as written.
A `center` or `radius` written as a
reference that is blank for now (an empty input) is blank until it has a value: the circle isn't
drawn, and once the value is there, it is drawn from it.

```yaml case
name: an empty center and an empty radius are as if not written, with a warning
doenetML: |
    <graph>
      <circle name="c" center="" radius="2"/>
      <circle name="d" center="(1,2)" radius=""/>
    </graph>
expect:
    renders:
        c: { center: [0, 0], radius: 2 }
        d: { center: [1, 2], radius: 1 }
    diagnostics:
        - { level: warning, marks: 'center=""' }
        - { level: warning, marks: 'radius=""' }
expectedFailures:
    js:
        ref: "#4169"
        reason: "the empty center is the origin with no warning, and the empty radius is a blank, with no warning"
        fails:
            - "after the load: renders d: radius"
            - 'after the load: no warning at "center=\"\""'
            - 'after the load: no warning at "radius=\"\""'
    cells:
        ref: "#4169"
        reason: "each empty attribute is a blank: the center with a warning at the whole tag, the radius with none"
        fails:
            - "after the load: renders c: center"
            - "after the load: renders d: radius"
            - 'after the load: no warning at "center=\"\""'
            - 'after the load: no warning at "radius=\"\""'
            - 'after the load: unexpected warning doenet-w0033 at "<circle name=\"c\" center=\"\" radius=\"2\"/>"'
```

```yaml case
# Pinning: what an empty list makes is decided on #3250 (a list of no points, with no diagnostic);
# the center and radius it lacks are the defaults. Both cores agree.
name: an empty through is no points, with no diagnostic
doenetML: |
    <graph>
      <circle name="c" through=""/>
      <circle name="d" through="" center="(1,2)" radius="3"/>
    </graph>
expect:
    renders:
        c: { center: [0, 0], radius: 1 }
        d: { center: [1, 2], radius: 3 }
```

```yaml case
name: a center and a radius from an empty input are blank until they have a value
doenetML: |
    <mathInput name="mc"/>
    <mathInput name="mr"/>
    <graph>
      <circle name="c" center="$mc" radius="2"/>
      <circle name="d" radius="$mr"/>
    </graph>
expect:
    renders:
        c: { center: [null, null], radius: 2 }
        d: { center: [0, 0], radius: null }
steps:
    - do: typeMath
      name: mc
      value: "(1,2)"
      expect:
          renders:
              c: { center: [1, 2], radius: 2 }
    - do: typeMath
      name: mr
      value: "3"
      expect:
          renders:
              d: { center: [0, 0], radius: 3 }
expectedFailures:
    cells:
        ref: "#3444"
        reason: "a center from a math input is an arity error, and the circle isn't drawn"
        fails:
            - "after the load: renders c: it is not drawn"
            - 'after the load: unexpected error cells-arity-mismatch at "<circle name=\"c\"'
            - "after step 1 (typeMath): renders c: it is not drawn"
            - 'after step 1 (typeMath): unexpected error cells-arity-mismatch at "<circle name=\"c\"'
            - 'after step 2 (typeMath): unexpected error cells-arity-mismatch at "<circle name=\"c\"'
```

### circle.point-not-a-point: a point written as a number is an error; one written as a symbol keeps its math

**Statement.** `center` and each point of `through` are points. One written as a number
(`center="3"`) is an error at the attribute; the circle is still made, with that point blank, and
isn't drawn (DIAGNOSTICS-2.8, DIAGNOSTICS-2.5), as a polygon's vertex (polygon.vertex-not-a-point).
One written as a symbol or another math that isn't a point (`center="A"`) keeps its math, isn't
drawn, and has no diagnostic. A point with a coordinate that isn't a number (`(a,2)`) keeps it. A
point written from a reference that names nothing is blank, with the error at the reference
(DIAGNOSTICS-2.7), and a point written blank (`( , )`) is blank: the circle isn't drawn.

```yaml case
name: a center or a through point written as a number is an error at it, and the point is blank
doenetML: |
    <graph>
      <circle name="c" center="3" radius="1"/>
      <circle name="d" through="(1,2) 3"/>
    </graph>
    <p name="p">$c.center</p>
expect:
    showsOf:
        - { name: p, shows: "( ＿, ＿ )" }
    renders:
        c: { center: [null, null], radius: 1 }
    diagnostics:
        - { level: error, marks: 'center="3"' }
        - { level: error, marks: 'through="(1,2) 3"' }
expectedFailures:
    js:
        ref: "#4070"
        reason: "the number is read as the point (3, ＿), with no diagnostic"
        fails:
            - "after the load: p shows"
            - "after the load: renders c: center"
            - 'after the load: no error at "center=\"3\""'
            - 'after the load: no error at "through=\"(1,2) 3\""'
    cells:
        ref: "#4070"
        reason: "the center is NaN with a warning at the whole tag, and the through point is an error at the whole tag, and that circle isn't made"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "center=\"3\""'
            - 'after the load: no error at "through=\"(1,2) 3\""'
            - 'after the load: unexpected warning doenet-w0033 at "<circle name=\"c\"'
            - 'after the load: unexpected error cells-bad-math at "<circle name=\"d\" through=\"(1,2) 3\"/>"'
```

```yaml case
name: a center written as a symbol keeps its math, with no diagnostic
doenetML: <graph><circle name="c" center="A" radius="1"/></graph>
expect:
    shows: "[graph: circle]"
    references:
        - { ref: $c.center, value: A }
expectedFailures:
    js:
        ref: "#4070"
        reason: "the symbol is padded to the point (A, ＿)"
        fails:
            - "after the load: $c.center is"
    cells:
        ref: "#4070, #3441"
        reason: "the center is NaN, with a warning at the whole tag"
        fails:
            - "after the load: $c.center is"
            - 'after the load: unexpected warning doenet-w0033 at "<circle name=\"c\"'
```

```yaml case
name: a coordinate that isn't a number is kept
doenetML: <graph><circle name="c" center="(a,2)" radius="1"/></graph>
expect:
    references:
        - { ref: $c.center, value: "(a,2)" }
        - { ref: $c.radius, value: 1 }
expectedFailures:
    cells:
        ref: "#3441"
        reason: "the coordinate that isn't a number is NaN"
        fails:
            - "after the load: $c.center is"
```

```yaml case
name: a center from a reference that names nothing, and a center written blank, are blank
doenetML: |
    <graph>
      <circle name="c" center="$P" radius="1"/>
      <circle name="d" center="( , )" radius="1"/>
    </graph>
    <p name="p">$c.center</p>
expect:
    showsOf:
        - { name: p, shows: "( ＿, ＿ )" }
    renders:
        c: { center: [null, null], radius: 1 }
        d: { center: [null, null], radius: 1 }
    diagnostics:
        - { level: error, marks: $P }
```

### circle.dimensions: a circle is in the plane: a third coordinate is dropped, with a warning

**Statement.** A circle's center and points have two coordinates. A third written is dropped, with a
warning at the attribute it is written in, as a rectangle's corner (rectangle.dimensions).

```yaml case
name: a center with a third coordinate loses it, with a warning
doenetML: <graph><circle name="c" center="(1,2,3)" radius="1"/></graph>
expect:
    renders:
        c: { center: [1, 2], radius: 1 }
    references:
        - { ref: $c.center, value: "(1,2)" }
    diagnostics:
        - { level: warning, marks: 'center="(1,2,3)"' }
expectedFailures:
    js:
        ref: "#4072"
        reason: "dropped with no warning"
        fails:
            - 'after the load: no warning at "center=\"(1,2,3)\""'
    cells:
        ref: "#2989, #4072"
        reason: "a third coordinate is refused: the center is NaN, with a warning at the whole tag"
        fails:
            - "after the load: renders c: center"
            - "after the load: $c.center is"
            - 'after the load: no warning at "center=\"(1,2,3)\""'
            - 'after the load: unexpected warning doenet-w0033 at "<circle name=\"c\"'
```

## Properties

### circle.properties: its center, radius, diameter, area, circumference and through points

**Statement.** A circle's properties (PROPERTIES-1.1) are `center`, a point; `radius`; `diameter`,
twice the radius; `area` and `circumference`; and `throughPoints`, the points written as `through`,
an index reaching one point and a second index one coordinate (`$c.throughPoints[2]`,
`$c.throughPoints[2][1]`, PROPERTIES-1.5), and an empty list with none written. A radius written
to it (PROPERTIES-1.2), through an input bound to it, scales the circle about its center, moving
the points it passes through, and the points they are written from; a circle through a single
point with no `center` written keeps the point instead, its center moving. A negative radius
written is 0, as a negative `radius` attribute is. Whether an area or
a circumference worked out from numbers is written exactly (`9π`) or as a decimal is open (#4066),
so the cases check them as values compared as math, never as shown.

```yaml case
name: the center, the radius, the diameter, the area and the circumference
doenetML: |
    <graph><circle name="c" center="(1,2)" radius="3"/></graph>
    <p name="p">$c.center $c.radius $c.diameter</p>
expect:
    showsOf:
        - { name: p, shows: "(1,2) 3 6" }
    references:
        - { ref: $c.center, value: "(1,2)" }
        - { ref: $c.radius, value: 3 }
        - { ref: $c.diameter, value: 6 }
        - { ref: $c.area, value: 9pi }
        - { ref: $c.circumference, value: 6pi }
```

```yaml case
name: the through points, one by one and one coordinate
doenetML: |
    <graph><circle name="c" through="(-2,0) (2,0)"/></graph>
    <p name="p">$c.throughPoints</p>
expect:
    showsOf:
        - { name: p, shows: "(-2,0), (2,0)" }
    references:
        - { ref: "$c.throughPoints[2]", value: "(2,0)" }
        - { ref: "$c.throughPoints[1][1]", value: -2 }
expectedFailures:
    cells:
        ref: "#3447"
        reason: "throughPoints gives one coordinate, not points"
        fails:
            - "after the load: p shows"
            - "after the load: $c.throughPoints[2] is"
```

```yaml case
name: with no through points, throughPoints is an empty list
doenetML: |
    <graph><circle name="c" center="(1,2)" radius="3"/></graph>
    <p name="p">$c.throughPoints</p>
    <p>after</p>
expect:
    shows: "[graph: circle] after"
expectedFailures:
    cells:
        ref: "#3913"
        reason: "reading an empty throughPoints stops the core"
        fails:
            - "does not load"
```

```yaml case
# Pinning: no principle decides what a negative radius written to a circle gives (as for the
# attribute, above), nor whether a circle through one point with no center keeps the point or its
# center when its radius is written; both cores make the radius 0, and keep the point.
name: a radius written through an input scales the circle about its center, a negative one is 0, and a circle through one point keeps the point
doenetML: |
    <graph>
      <point name="Q">(3,4)</point>
      <point name="A">(-2,0)</point>
      <point name="B">(2,0)</point>
      <circle name="a" center="(1,2)" radius="3"/>
      <circle name="b" through="(2,-3)"/>
      <circle name="d" center="(0,0)" through="$Q"/>
      <circle name="e" through="$A $B"/>
    </graph>
    <mathInput name="ra" bindValueTo="$a.radius"/>
    <mathInput name="rb" bindValueTo="$b.radius"/>
    <mathInput name="rd" bindValueTo="$d.radius"/>
    <mathInput name="re" bindValueTo="$e.radius"/>
expect:
    renders:
        b: { center: [2, -4], radius: 1 }
        d: { center: [0, 0], radius: 5 }
        e: { center: [0, 0], radius: 2 }
steps:
    - do: typeMath
      name: ra
      value: "5"
      expect:
          renders:
              a: { center: [1, 2], radius: 5 }
    - do: typeMath
      name: ra
      value: "-4"
      expect:
          renders:
              a: { center: [1, 2], radius: 0 }
          references:
              - { ref: $ra, value: 0 }
    - do: typeMath
      name: rb
      value: "5"
      expect:
          renders:
              b: { center: [2, -8], radius: 5 }
          references:
              - { ref: "$b.throughPoints[1]", value: "(2,-3)" }
    - do: typeMath
      name: rd
      value: "10"
      expect:
          renders:
              d: { center: [0, 0], radius: 10 }
              Q: { coords: [6, 8] }
    - do: typeMath
      name: re
      value: "4"
      expect:
          renders:
              e: { center: [0, 0], radius: 4 }
              A: { coords: [-4, 0] }
              B: { coords: [4, 0] }
expectedFailures:
    cells:
        ref: "#3447"
        reason: "throughPoints gives one coordinate, not points"
        fails:
            - "after step 3 (typeMath): $b.throughPoints[1] is"
```

### circle.attribute-properties: `filled` and `draggable` are properties

**Statement.** A circle's `filled` and `draggable` are properties too, booleans, each the
attribute's value (PROPERTIES-2.1). Where a circle's `labelPosition` places its label is open
(#4155): no spec states it yet.

```yaml case
name: attributes read as properties
doenetML: |
    <graph>
      <circle name="a"/>
      <circle name="b" filled draggable="false"/>
    </graph>
expect:
    references:
        - { ref: $a.filled, value: false }
        - { ref: $a.draggable, value: true }
        - { ref: $b.filled, value: true }
        - { ref: $b.draggable, value: false }
expectedFailures:
    cells:
        ref: "#4059, #4162"
        reason: "filled is an unknown property, and draggable an unsupported attribute: an error at the whole tag, and no property"
        fails:
            - "after the load: $a.filled is"
            - "after the load: $a.draggable is"
            - "after the load: $b.filled is"
            - "after the load: $b.draggable is"
            - 'after the load: unexpected error cells-unsupported-attribute at "<circle name=\"b\"'
```

### circle.style-description: its style in words

**Statement.** A circle's style is described in words as any closed shape's is (INHERITANCE-1.14),
read as a polygon's (polygon.style-description): `styleDescriptionWithNoun` is `thick blue circle`
for style 1, and `fillStyleDescription` is `unfilled` when it isn't filled.

```yaml case
name: an unfilled circle in style 1, and a filled one in style 2
doenetML: |
    <graph>
      <circle name="a"/>
      <circle name="b" filled styleNumber="2"/>
    </graph>
    <p name="pa">$a.styleDescription | $a.styleDescriptionWithNoun | $a.borderStyleDescription | $a.fillStyleDescription</p>
    <p name="pb">$b.styleDescription | $b.styleDescriptionWithNoun | $b.borderStyleDescription | $b.fillStyleDescription</p>
expect:
    showsOf:
        - { name: pa, shows: "thick blue | thick blue circle | thick blue | unfilled" }
        - { name: pb, shows: "filled red | filled red circle | red | red" }
expectedFailures:
    cells:
        ref: "#2983"
        reason: "the style descriptions are unknown properties: an error box for each"
        fails:
            - "after the load: pa shows"
            - "after the load: pb shows"
            - 'after the load: unexpected error cells-unknown-prop at "$a.styleDescription"'
            - 'after the load: unexpected error cells-unknown-prop at "$a.styleDescriptionWithNoun"'
            - 'after the load: unexpected error cells-unknown-prop at "$a.borderStyleDescription"'
            - 'after the load: unexpected error cells-unknown-prop at "$a.fillStyleDescription"'
            - 'after the load: unexpected error cells-unknown-prop at "$b.styleDescription"'
            - 'after the load: unexpected error cells-unknown-prop at "$b.styleDescriptionWithNoun"'
            - 'after the load: unexpected error cells-unknown-prop at "$b.borderStyleDescription"'
            - 'after the load: unexpected error cells-unknown-prop at "$b.fillStyleDescription"'
```

## Drawing

### circle.filled: `filled` fills the circle in its style's fill

**Statement.** A `filled` circle is drawn with its inside filled, in its style's fill color and
opacity (INHERITANCE-1.11); `fillOpacity` written on it sets the opacity. An unfilled circle is
drawn as its line alone.

```yaml case
name: filled in style 1, in style 2, and with fillOpacity written
doenetML: |
    <graph>
      <circle name="a" filled/>
      <circle name="b" filled styleNumber="2"/>
      <circle name="c" filled fillOpacity="0.8"/>
    </graph>
expect:
    renders:
        a:
            filled: true
            style: { fillColor: "#1f5dff", fillColorDarkMode: "#648FFF", fillOpacity: 0.3 }
        b: { filled: true, style: { fillColor: "#D4042D", fillColorDarkMode: "#F1466A" } }
        c: { filled: true, style: { fillOpacity: 0.8 } }
```

### circle.label: a circle's label, and no `label` attribute

**Statement.** A circle is labeled as every object is (INHERITANCE-1.9): by a `<label>` child or,
with `labelIsName`, by its name; its label is drawn beside it, with math typeset, in its style's
text color (INHERITANCE-1.11). A circle has no `label` attribute: written, it is an attribute the
tag doesn't have (DIAGNOSTICS-2.8). Where its `labelPosition` places its label is open (#4155).

```yaml case
name: a label child, a math label, and a label by name
doenetML: |
    <graph>
      <circle name="a"><label>D</label></circle>
      <circle name="b"><label><m>r</m></label></circle>
      <circle name="myCirc" labelIsName/>
    </graph>
expect:
    renders:
        a: { label: D, labelHasLatex: false }
        b: { label: '\(r\)', labelHasLatex: true }
        myCirc: { label: my Circ }
expectedFailures:
    js:
        ref: "#3636"
        reason: "the name is shown in lowercase"
        fails:
            - "after the load: renders myCirc: label"
    cells:
        ref: "#4350"
        reason: "the name is shown in lowercase"
        fails:
            - "after the load: renders myCirc: label"
```

```yaml case
name: label isn't an attribute of a circle
doenetML: <graph><circle name="c" label="att"/></graph>
expect:
    shows: "[graph: circle] ⟦⟧"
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

## Dragging

### circle.drag: a reader drags a circle by its center, which moves it without changing its size

**Statement.** A circle in a graph is dragged whole: it moves by a translation, and its radius stays
(INTERACTION-1.4). What it is written from takes the move (INTERACTION-1.2): a center written as a
point moves, and so does the point it is written from; through points move by the same amount, and
so do the points they are written from; a radius written from an input keeps its value, and still
sets the radius after the drag. A center or a through point written from a point constrained to a
grid moves the whole circle by where that point lands (point.drag-constrained). A circle whose center is a symbol can't move,
so it doesn't (INTERACTION-1.4). `fixed`, `fixLocation` and `draggable="false"` hold it
(INHERITANCE-1.1, INHERITANCE-1.2, INHERITANCE-1.3), and a reload restores it where the drag left it
(SAVING-2.1). The cases of INTERACTION-1.2, INTERACTION-1.4, INHERITANCE-1.1 and INHERITANCE-1.3
have circles among them.

```yaml case
name: dragged by its center, and restored after a reload
principle: SAVING-2.1
doenetML: <graph><circle name="c" center="(1,2)" radius="3"/></graph>
expect:
    renders:
        c: { center: [1, 2], radius: 3 }
steps:
    - do: drag
      name: c
      to: [4, 5]
      expect:
          renders:
              c: { center: [4, 5], radius: 3 }
    - do: reload
      expect:
          renders:
              c: { center: [4, 5], radius: 3 }
```

```yaml case
name: the point a center is written from, and the through points, move with it
principle: INTERACTION-1.2
doenetML: |
    <graph>
      <point name="O">(1,1)</point>
      <circle name="a" center="$O" radius="2"/>
      <circle name="b" through="(3,4)"/>
      <circle name="c" center="(0,0)" through="(3,4)"/>
      <circle name="d" through="(-1,0) (1,0) (0,1)"/>
    </graph>
expect: {}
steps:
    - do: drag
      name: a
      to: [3, 3]
      expect:
          renders:
              O: { coords: [3, 3] }
              a: { center: [3, 3], radius: 2 }
    - do: drag
      name: b
      to: [1, 1]
      expect:
          renders:
              b: { center: [1, 1], radius: 1 }
          references:
              - { ref: "$b.throughPoints[1]", value: "(1,2)" }
    - do: drag
      name: c
      to: [1, 1]
      expect:
          renders:
              c: { center: [1, 1], radius: 5 }
          references:
              - { ref: "$c.throughPoints[1]", value: "(4,5)" }
    - do: drag
      name: d
      to: [2, 2]
      expect:
          renders:
              d: { center: [2, 2], radius: 1 }
          references:
              - { ref: "$d.throughPoints[3]", value: "(2,3)" }
    - do: reload
      expect:
          renders:
              O: { coords: [3, 3] }
              d: { center: [2, 2], radius: 1 }
expectedFailures:
    cells:
        ref: "#3447"
        reason: "throughPoints gives one coordinate, not points"
        fails:
            - "after step 2 (drag): $b.throughPoints[1] is"
            - "after step 3 (drag): $c.throughPoints[1] is"
            - "after step 4 (drag): $d.throughPoints[3] is"
```

```yaml case
name: a radius written from an input keeps its value, and still sets the radius after the drag
doenetML: |
    <mathInput name="r" prefill="2"/>
    <graph><circle name="c" radius="$r"/></graph>
expect:
    renders:
        c: { center: [0, 0], radius: 2 }
steps:
    - do: drag
      name: c
      to: [3, 3]
      expect:
          renders:
              c: { center: [3, 3], radius: 2 }
          references:
              - { ref: $r, value: 2 }
    # A translation keeps any radius, so what shows the radius is still read
    # from the input is a new one typed after the drag.
    - do: typeMath
      name: r
      value: "4"
      expect:
          renders:
              c: { center: [3, 3], radius: 4 }
```

```yaml case
name: a circle whose center is a symbol doesn't move
doenetML: |
    <graph>
      <circle name="c" center="(a,2)" radius="1"/>
      <circle name="free" radius="1"/>
    </graph>
expect:
    references:
        - { ref: $c.center, value: "(a,2)" }
steps:
    - do: drag
      name: c
      to: [2, 3]
      expect:
          references:
              - { ref: $c.center, value: "(a,2)" }
    - do: drag
      name: free
      to: [2, 3]
      expect:
          renders:
              free: { center: [2, 3] }
expectedFailures:
    cells:
        ref: "#4062, #3441"
        reason: "the coordinate that isn't a number is NaN, and the circle moves"
        fails:
            - "after the load: $c.center is"
            - "after step 1 (drag): $c.center is"
```

```yaml case
name: a center or a through point from a point constrained to a grid moves the whole circle by where that point lands
doenetML: |
    <graph>
      <point name="P">(3,4)<constrainToGrid dx="3" dy="2"/></point>
      <circle name="a" center="$P" radius="1"/>
      <point name="Q">(6,8)<constrainToGrid dx="3" dy="2"/></point>
      <circle name="b" center="(3,4)" through="$Q"/>
    </graph>
expect:
    renders:
        a: { center: [3, 4], radius: 1 }
        b: { center: [3, 4], radius: 5 }
steps:
    - do: drag
      name: a
      to: [4.2, 5.3]
      expect:
          renders:
              a: { center: [3, 6], radius: 1 }
              P: { coords: [3, 6] }
    - do: drag
      name: b
      to: [4.2, 5.3]
      expect:
          renders:
              b: { center: [3, 6], radius: 5 }
              Q: { coords: [6, 10] }
```
