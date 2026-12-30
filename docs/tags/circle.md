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
is an error at the circle (LISTS-1.7). A negative `radius` is a value it can't use, read as not written:
written, it is an error at `radius` (DIAGNOSTICS-2.8); from a value nothing can change, a warning there
(DIAGNOSTICS-2.2); from one a reader can change, an info there at load, and it is read as not written while
the value is negative (DIAGNOSTICS-2.9). A point may be a reference to a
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
name: a negative radius is read as not written, with an error at it, or a warning at one from a fixed value
principle: DIAGNOSTICS-2.8
doenetML: |
    <setup><number name="r" fixed>-2</number></setup>
    <graph><circle name="c" radius="-2"/><circle name="d" center="(1,2)" radius="$r"/><circle name="e" through="(2,-3)" radius="-pi"/></graph>
expect:
    renders:
        c: { center: [0, 0], radius: 1 }
        d: { center: [1, 2], radius: 1 }
        e: { center: [2, -4], radius: 1 }
    references:
        - { ref: $c.radius, value: 1 }
    diagnostics:
        - { level: error, marks: 'radius="-2"' }
        - { level: warning, marks: 'radius="$r"' }
        - { level: error, marks: 'radius="-pi"' }
expectedFailures:
    js:
        ref: "#5486"
        reason: "the radius is 0, with no diagnostic"
        fails:
            - "after the load: renders c: radius"
            - "after the load: renders d: radius"
            - "after the load: renders e: center"
            - "after the load: renders e: radius"
            - "after the load: $c.radius is"
            - 'after the load: no error at "radius=\"-2\""'
            - 'after the load: no warning at "radius=\"$r\""'
            - 'after the load: no error at "radius=\"-pi\""'
    cells:
        ref: "#5486"
        reason: "the radius is 0, with no diagnostic"
        fails:
            - "after the load: renders c: radius"
            - "after the load: renders d: radius"
            - "after the load: renders e: center"
            - "after the load: renders e: radius"
            - "after the load: $c.radius is"
            - 'after the load: no error at "radius=\"-2\""'
            - 'after the load: no warning at "radius=\"$r\""'
            - 'after the load: no error at "radius=\"-pi\""'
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
        - { level: error, marks: 'center="1,2"', code: doenet-e0098 }
        - { level: error, marks: 'center="&lt;1,2&gt;"', code: doenet-e0098 }
expectedFailures:
    js:
        ref: "#4797"
        reason: "the error is marked at the circle, not at the attribute"
        fails:
            - 'after the load: no error at "center=\"1,2\""'
            - 'after the load: no error at "center=\"&lt;1,2&gt;\""'
            - 'after the load: unexpected error doenet-e0098 at "<circle center=\"1,2\"/>"'
            - 'after the load: unexpected error doenet-e0098 at "<circle center=\"&lt;1,2&gt;\"/>"'
```

```yaml case
principle: [NAMES-1.7, INTERACTION-1.2, INTERACTION-2.4]
name: a radius that reads the center, a center that reads the radius or the diameter, and one coordinate of a center that reads the other, follow each drag
doenetML: |
    <graph>
      <circle name="a" center="(1,2)" radius="$a.center.y"/><point name="A" extend="$a.center"/>
      <circle name="b" radius="$b.center.y"/>
      <circle name="c" center="(1,$c.radius)" radius="2"/><point name="C" extend="$c.center"/>
      <circle name="d" center="(1,$d.radius)"/>
      <circle name="e" center="(1,$e.diameter)" radius="2"/>
      <circle name="f" center="(1,$f.center.x+1)"/>
    </graph>
expect:
    renders:
        a: { center: [1, 2], radius: 2 }
        b: { center: [0, 0], radius: 0 }
        c: { center: [1, 2], radius: 2 }
        d: { center: [1, 1], radius: 1 }
        e: { center: [1, 4], radius: 2 }
        f: { center: [1, 2], radius: 1 }
    diagnostics:
        - { level: info, marks: 'radius="$a.center.y"' }
        - { level: info, marks: 'radius="$b.center.y"' }
steps:
    - { do: drag, name: a, to: [3, 5], expect: { renders: { a: { center: [3, 5], radius: 5 } } } }
    - { do: drag, name: A, to: [4, 3], expect: { renders: { a: { center: [4, 3], radius: 3 } } } }
    # below the axis the radius it reads is negative, so it is read as not written
    - { do: drag, name: a, to: [4, -2], expect: { renders: { a: { center: [4, -2], radius: 1 } } } }
    - { do: drag, name: b, to: [3, 5], expect: { renders: { b: { center: [3, 5], radius: 5 } } } }
    - { do: drag, name: c, to: [3, 5], expect: { renders: { c: { center: [3, 5], radius: 5 } } } }
    - { do: drag, name: C, to: [4, 3], expect: { renders: { c: { center: [4, 3], radius: 3 } } } }
    # a radius takes no negative, so the coordinate that reads it stays, and the other moves
    - { do: drag, name: c, to: [6, -2], expect: { renders: { c: { center: [6, 3], radius: 3 } } } }
    - { do: drag, name: d, to: [3, 5], expect: { renders: { d: { center: [3, 5], radius: 5 } } } }
    - { do: drag, name: e, to: [3, 6], expect: { renders: { e: { center: [3, 6], radius: 3 } } } }
    # both coordinates write the first one, whose write wins
    - { do: drag, name: f, to: [3, 6], expect: { renders: { f: { center: [3, 4], radius: 1 } } } }
    - { do: reload, expect: { renders: { a: { center: [4, -2], radius: 1 }, d: { center: [3, 5], radius: 5 }, f: { center: [3, 4] } } } }
expectedFailures:
    js:
        ref: "#5486, #3949"
        reason: "below 0 the radius is 0, and no info where a reader could make it negative"
        fails:
            - 'no info at "radius=\"$a.center.y\""'
            - 'no info at "radius=\"$b.center.y\""'
            - "after step 3 (drag): renders a: radius"
            - "after step 7 (drag): renders c: center"
            - "after step 7 (drag): renders c: radius"
            - "after step 11 (reload): renders a: radius"
    cells:
        ref: "#5486, #5180"
        reason: "below 0 the radius is 0, and no info where a reader could make it negative"
        fails:
            - 'no info at "radius=\"$a.center.y\""'
            - 'no info at "radius=\"$b.center.y\""'
            - "after step 3 (drag): renders a: radius"
            - "after step 7 (drag): renders c: center"
            - "after step 7 (drag): renders c: radius"
            - "after step 11 (reload): renders a: radius"
```

### circle.through: points written as `through` the circle passes through

**Statement.** `through` lists points the circle passes through, separated by spaces or by commas,
and with `center` and `radius` they define it. One point with neither: a circle of radius 1 whose
center is straight below the point. One point and a `radius`: the center is straight below the
point by the radius. A `center` and one point: the radius is their distance. Two points: the
smallest circle through them, centered at their midpoint (for two that are the same, radius 0 at
them). Two points and a `radius`: the circle of that radius through them whose center is to the
left of the chord going from the first point to the second. Three points: the circle through all
three. Of three points, two at one place count as one, so the circle is the smallest one through the two
places, and three at one place give radius 0 there. Two at one place beside a `radius` count as one too: the
center is straight below them by the radius. A point may be a reference to a point (a drag of the
circle moves it, INTERACTION-1.2), and a list of points written as `through` gives one point per entry
(LISTS-2.2).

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
```

```yaml case
# Pinning: no principle decides what points at one place give. Both cores do this.
name: of three points, two at one place count as one, and so do two beside a radius; three at one place give a radius of 0
doenetML: |
    <graph>
      <point name="A">(0,0)</point><point name="B">(4,0)</point><point name="C">(0,6)</point>
      <circle name="a" through="$A $B $C"/>
      <circle name="b" through="(1,1) (1,1)" radius="3"/>
    </graph>
expect:
    renders:
        a: { center: [2, 3] }
        b: { center: [1, -2], radius: 3 }
steps:
    - { do: drag, name: C, to: [0, 0], expect: { renders: { a: { center: [2, 0], radius: 2 } } } }
    - { do: drag, name: C, to: [4, 0], expect: { renders: { a: { center: [2, 0], radius: 2 } } } }
    - { do: drag, name: A, to: [4, 0], expect: { renders: { a: { center: [4, 0], radius: 0 } } } }
    - { do: drag, name: C, to: [2, 0], expect: { renders: { a: { center: [3, 0], radius: 1 } } } }
```

```yaml case
principle: [NAMES-1.7, INTERACTION-1.2]
name: through points that read each other follow each drag, of the circle or of a point
doenetML: |
    <graph>
      <point name="A">(1,2)</point><circle name="a" through="$A ($a.throughPoints[1].x+1,3)"/><point name="B" extend="$a.throughPoints[2]"/>
      <point name="T">(1,2)</point><circle name="b" through="($b.throughPoints[2].x+1,3) $T ($b.throughPoints[1].x+1,5)"/><point name="U" extend="$b.throughPoints[3]"/>
    </graph>
expect:
    renders:
        a: { center: [1.5, 2.5] }
        B: { coords: [2, 3] }
        b: { center: [-2.5, 6.5] }
        U: { coords: [3, 5] }
steps:
    - { do: drag, name: a, to: [3, 5], expect: { renders: { a: { center: [3, 5], radius: 0.7071067811865476 }, A: { coords: [2.5, 4.5] }, B: { coords: [3.5, 5.5] } } } }
    - { do: drag, name: A, to: [4, 8], expect: { renders: { a: { center: [4.5, 6.75] }, B: { coords: [5, 5.5] } } } }
    - { do: drag, name: B, to: [-3, 2], expect: { renders: { a: { center: [-3.5, 5] }, A: { coords: [-4, 8] } } } }
    - { do: drag, name: b, to: [3, 5], expect: { renders: { b: { center: [3, 5] }, T: { coords: [6.5, 0.5] }, U: { coords: [8.5, 3.5] } } } }
    - { do: drag, name: U, to: [0, 7], expect: { renders: { T: { coords: [-2, 0.5] }, U: { coords: [0, 7] } } } }
```

```yaml case
principle: [NAMES-1.7, INTERACTION-1.2]
name: a radius that reads the through points, and a through point that reads the radius, follow each drag, with an info at the radius
doenetML: |
    <graph>
      <point name="A">(1,2)</point><point name="B">(3,4)</point><circle name="a" radius="abs($a.throughPoints[1].x-$a.throughPoints[2].x)" through="$A $B"/>
      <point name="C">(1,2)</point><circle name="b" radius="$b.throughPoints[1].x" through="$C ($b.radius+1,3)"/><point name="D" extend="$b.throughPoints[2]"/>
    </graph>
expect:
    renders:
        a: { center: [1, 4], radius: 2 }
        b: { center: [1, 3], radius: 1 }
        D: { coords: [2, 3] }
    diagnostics:
        - { level: info, marks: 'radius="abs($a.throughPoints[1].x-$a.throughPoints[2].x)"' }
        - { level: info, marks: 'radius="$b.throughPoints[1].x"' }
steps:
    - { do: drag, name: a, to: [3, 5], expect: { renders: { a: { center: [3, 5], radius: 2 }, A: { coords: [3, 3] }, B: { coords: [5, 5] } } } }
    # the points are farther apart than twice the radius, so there is no circle
    - { do: drag, name: B, to: [4, 9], expect: { renders: { a: { center: [null, null] } } } }
    - { do: drag, name: B, to: [1, 1], expect: { renders: { a: { center: [3, 1], radius: 2 } } } }
    - { do: drag, name: C, to: [2, 4], expect: { renders: { b: { radius: 2 }, D: { coords: [3, 3] } } } }
    - { do: drag, name: D, to: [5, 3], expect: { renders: { b: { radius: 4 }, C: { coords: [4, 4] } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could leave no circle, and one comes once they do"
        fails:
            - 'no info at "radius=\"abs($a.throughPoints[1].x-$a.throughPoints[2].x)\""'
            - 'no info at "radius=\"$b.throughPoints[1].x\""'
            - 'after step 2 (drag): unexpected info doenet-w0031 at "<circle name=\"a\" radius=\"abs($a.throughPoints[1].x-$a.throughPoints[2].x)\" through=\"$A $B\"/>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "radius=\"abs($a.throughPoints[1].x-$a.throughPoints[2].x)\""'
            - 'no info at "radius=\"$b.throughPoints[1].x\""'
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
```

### circle.degenerate: points no circle passes through give none, with a warning or an info

**Statement.** Three points in a line, or two points farther apart than twice a written radius, make
no circle: the circle isn't drawn, and its center, radius and the measures from them are blank
(VALUES-1.2). When the points are so at load and nothing can change that, it is a warning at
`through`; when a reader could change it, by any drag, an info there, which stays once they make a
circle (DIAGNOSTICS-2.9). Three points that make a circle at load are an info only where a reader
can set coordinates exactly and by that put them in a line, as for a line (line.degenerate): points
constrained to grids whose places can be in a line with each other and with where a free point
starts, say. Where only an exact coincidence of free drags would put them in a line, there is
none. Two points a reader can drag, beside a written radius, are an
info wherever they start: dragging them too far apart takes no exact coincidence. A `radius` from a value that can
change, which may be too small for two points, is an info at `radius` instead, at load.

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
```

```yaml case
name: three points in a line at load that a reader can drag make no circle, with an info, which stays once they make one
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
expectedFailures:
    js:
        ref: "#4168"
        reason: "no diagnostic"
        fails:
            - 'no info at "through=\"$A $B $C\""'
    cells:
        ref: "#4168"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "through=\"$A $B $C\""'
```

```yaml case
name: three points that make a circle at load have no diagnostic where only free drags could put them in a line, and an info where an input sets a coordinate
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="y" prefill="2"/>
    <graph>
      <point name="A">(0,0)</point>
      <point name="B">(2,0)</point>
      <point name="C">(0,2)</point>
      <point name="D">(4,$y)</point>
      <circle name="c" through="$A $B $C"/>
      <circle name="d" through="(0,0) (2,0) $D"/>
    </graph>
    <p name="p">$c.center</p><p name="q">$d.radius</p>
expect:
    showsOf:
        - { name: p, shows: "(1, 1)" }
    diagnostics:
        - { level: info, marks: 'through="(0,0) (2,0) $D"' }
        - { level: info, marks: '<point name="D">(4,$y)</point>' }
steps:
    - { do: typeMath, name: y, value: "0", expect: { showsOf: [{ name: q, shows: ＿ }] } }
    - { do: drag, name: C, to: [0, 4], expect: { showsOf: [{ name: p, shows: "(1, 2)" }] } }
expectedFailures:
    js:
        ref: "#3949, #4168"
        reason: "no info at load where a reader could put the points in a line, and the radius is NaN when they are"
        fails:
            - 'no info at "through=\"(0,0) (2,0) $D\""'
            - 'no info at "<point name=\"D\">(4,$y)</point>"'
    cells:
        ref: "#4168, #5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "through=\"(0,0) (2,0) $D\""'
            - 'no info at "<point name=\"D\">(4,$y)</point>"'
```

```yaml case
name: two points a reader can drag, near enough for the radius written, are an info at load, and make no circle once they are too far apart
doenetML: |
    <graph>
      <point name="A">(0,0)</point><point name="B">(2,0)</point><circle name="c" radius="2" through="$A $B"/>
      <point name="F" fixed>(0,0)</point><point name="G" fixed>(2,0)</point><circle name="d" radius="2" through="$F $G" fixed/>
    </graph>
expect:
    renders: { c: { center: [1, -1.7320508] } }
    diagnostics: [{ level: info, marks: 'through="$A $B"' }]
steps:
    - { do: drag, name: B, to: [9, 0], expect: { renders: { c: { center: [null, null] } } } }
    - { do: drag, name: B, to: [4, 0], expect: { renders: { c: { center: [2, 0], radius: 2 } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load, and one comes once they are too far apart"
        fails:
            - "after the load: renders c: center"
            - 'no info at "through=\"$A $B\""'
            - 'after step 1 (drag): unexpected info doenet-w0031 at "<circle name=\"c\" radius=\"2\" through=\"$A $B\"/>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - "after the load: renders c: center"
            - 'no info at "through=\"$A $B\""'
```

```yaml case
name: a radius from an input too small for the two points written makes no circle, with an info at load
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="r" prefill="1"/><graph><circle name="c" through="(0,0) (10,0)" radius="$r"/></graph>
    <p name="p">$c.center</p><p name="q">$c.area</p>
expect:
    showsOf: [{ name: p, shows: "( ＿, ＿ )" }, { name: q, shows: "＿" }]
    diagnostics:
        - { level: info, marks: 'radius="$r"' }
steps:
    - { do: typeMath, name: r, value: "13", expect: { references: [{ ref: $c.center, value: "(5,12)" }] } }
    - { do: typeMath, name: r, value: "2", expect: { showsOf: [{ name: p, shows: "( ＿, ＿ )" }, { name: q, shows: "＿" }] } }
expectedFailures:
    js:
        ref: "#3949, #4168"
        reason: "no info at load, only one at the circle while the radius is too small, and a circle that isn't made has an area"
        fails:
            - 'after the load: q shows'
            - 'after step 2 (typeMath): q shows'
            - 'no info at "radius=\"$r\""'
            - 'after the load: unexpected info doenet-w0031 at "<circle name=\"c\" through=\"(0,0) (10,0)\" radius=\"$r\"/>"'
            - 'after step 2 (typeMath): unexpected info doenet-w0031 at "<circle name=\"c\" through=\"(0,0) (10,0)\" radius=\"$r\"/>"'
    cells:
        ref: "#5180, #4168"
        reason: "no info at load where a reader could cause it, and a circle that isn't made has an area"
        fails:
            - 'after the load: q shows'
            - 'after step 2 (typeMath): q shows'
            - 'no info at "radius=\"$r\""'
```

### circle.empty-attribute: an empty `center` or `radius` is as if not written; an empty `through` is no points

**Statement.** An empty `center` or `radius` (`center=""`) is read as not written, with a warning at
it (DIAGNOSTICS-2.8): the center is the origin, the radius 1, or what the rest written makes. An
empty `through` (`through=""`) is a list of no points, a value a circle takes, with no diagnostic:
what it lacks comes from the defaults, as for any list too short to make the circle, so it is the
circle written with no points, and a `center` and `radius` written beside it are used as written. A
`center` or `radius` written as a reference that is blank for now (an empty input) is blank until it
has a value: the circle isn't drawn, and once the value is there, it is drawn from it. A `center` or
a `radius` a reader can clear has an info at it, at load (DIAGNOSTICS-2.9).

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
    <graph><circle name="e" extend="$c"/></graph>
expect:
    renders:
        c: { center: [null, null], radius: 2 }
        d: { center: [0, 0], radius: null }
        e: { center: [null, null], radius: 2 }
    diagnostics:
        - { level: info, marks: 'radius="$mr"' }
        - { level: info, marks: 'center="$mc"' }
steps:
    - do: typeMath
      name: mc
      value: "(1,2)"
      expect:
          renders:
              c: { center: [1, 2], radius: 2 }
              e: { center: [1, 2], radius: 2 }
    - do: typeMath
      name: mr
      value: "3"
      expect:
          renders:
              d: { center: [0, 0], radius: 3 }
    # A drag writes the input, and a value typed after it, or cleared, is read again.
    - do: drag
      name: c
      to: [-7, 1]
      expect:
          renders:
              c: { center: [-7, 1], radius: 2 }
              e: { center: [-7, 1], radius: 2 }
          references:
              - { ref: $mc, value: "(-7,1)" }
    - do: typeMath
      name: mc
      value: "(-7,-4)"
      expect:
          renders:
              c: { center: [-7, -4], radius: 2 }
              e: { center: [-7, -4], radius: 2 }
    - do: drag
      name: e
      to: [6, 9]
      expect:
          renders:
              c: { center: [6, 9], radius: 2 }
              e: { center: [6, 9], radius: 2 }
          references:
              - { ref: $mc, value: "(6,9)" }
    - do: typeMath
      name: mc
      value: ""
      expect:
          renders:
              c: { center: [null, null], radius: 2 }
              e: { center: [null, null], radius: 2 }
    - do: typeMath
      name: mc
      value: "(5,4)"
      expect:
          renders:
              c: { center: [5, 4], radius: 2 }
              e: { center: [5, 4], radius: 2 }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "radius=\"$mr\""'
            - 'no info at "center=\"$mc\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "radius=\"$mr\""'
            - 'no info at "center=\"$mc\""'
```

### circle.point-not-a-point: a point written as a number is an error; one written as a symbol keeps its math

**Statement.** `center` and each point of `through` are points. One written as a number
(`center="3"`) is an error at the attribute; the circle is still made, with that point blank, and
isn't drawn (DIAGNOSTICS-2.8, DIAGNOSTICS-2.5), as a polygon's vertex (polygon.vertex-not-a-point).
One written as a symbol or another math that isn't a point (`center="A"`) keeps its math, isn't
drawn, and has no diagnostic. A point with a coordinate that isn't a number (`(a,2)`) keeps it. A
point written from a reference that names nothing is blank, with the error at the reference
(DIAGNOSTICS-2.7), and a point written with a blank coordinate (`( , )`, `(,1)`) is blank there, with a
warning at the attribute (DIAGNOSTICS-2.1): the circle isn't drawn.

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
```

```yaml case
name: a center written as a symbol keeps its math, with no diagnostic
doenetML: |
    <graph>
      <circle name="c" center="A" radius="1"/>
      <circle name="d" center="A" through="B"/>
    </graph>
expect:
    shows: "[graph: circle, circle]"
    references:
        - { ref: $c.center, value: A }
expectedFailures:
    js:
        ref: "#4070"
        reason: "the symbol is padded to the point (A, ＿)"
        fails:
            - "after the load: $c.center is"
```

```yaml case
name: a coordinate that isn't a number is kept
doenetML: <graph><circle name="c" center="(a,2)" radius="1"/></graph>
expect:
    references:
        - { ref: $c.center, value: "(a,2)" }
        - { ref: $c.radius, value: 1 }
```

```yaml case
name: a center from a reference that names nothing, and a center or a through point written blank, with a warning, are blank
doenetML: |
    <graph>
      <circle name="c" center="$P" radius="1"/>
      <circle name="d" center="( , )" radius="1"/><circle name="e" through="(,1)"/>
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
        - { level: warning, marks: 'center="( , )"' }
        - { level: warning, marks: 'through="(,1)"' }
expectedFailures:
    js:
        ref: "#5482"
        reason: "no warning at a point written with a blank coordinate"
        fails:
            - 'after the load: no warning at "center=\"( , )\""'
            - 'after the load: no warning at "through=\"(,1)\""'
    cells:
        ref: "#5482"
        reason: "no warning at a point written with a blank coordinate"
        fails:
            - 'after the load: no warning at "center=\"( , )\""'
            - 'after the load: no warning at "through=\"(,1)\""'
```

```yaml case
name: a through point with a letter as a coordinate has no diagnostic, beside a radius too, and one whose coordinate an input gives is an info at load
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="a"/>
    <graph><circle through="(x,1) (2,3) (4,1)"/><circle name="c" through="($a,1) (2,3) (4,1)"/><circle through="(x,0) (10,0)" radius="6"/></graph><p name="p">$c.radius</p>
expect:
    showsOf: [{ name: p, shows: "＿" }]
    diagnostics:
        - { level: info, marks: 'through="($a,1) (2,3) (4,1)"' }
steps:
    - { do: typeMath, name: a, value: "0", expect: { showsOf: [{ name: p, shows: "2" }] } }
    - { do: typeMath, name: a, value: "", expect: { showsOf: [{ name: p, shows: "＿" }] } }
expectedFailures:
    js:
        ref: "#3949, #5297"
        reason: "a warning at each circle with a letter, and no info at load at the other, only one at the circle while the coordinate isn't a number"
        fails:
            - 'no info at "through=\"($a,1) (2,3) (4,1)\""'
            - 'unexpected warning doenet-w0027 at "<circle through=\"(x,1) (2,3) (4,1)\"/>"'
            - 'unexpected warning doenet-w0036 at "<circle through=\"(x,0) (10,0)\" radius=\"6\"/>"'
            - 'after the load: unexpected info doenet-w0027 at "<circle name=\"c\" through=\"($a,1) (2,3) (4,1)\"/>"'
            - 'after step 2 (typeMath): unexpected info doenet-w0027 at "<circle name=\"c\" through=\"($a,1) (2,3) (4,1)\"/>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "through=\"($a,1) (2,3) (4,1)\""'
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
```

## Properties

### circle.properties: its center, radius, diameter, area, circumference and through points

**Statement.** A circle's properties (PROPERTIES-1.1) are `center`, a point; `radius`; `diameter`,
twice the radius; `area` and `circumference`; and `throughPoints`, the points written as `through`,
an index reaching one point and a second index one coordinate (`$c.throughPoints[2]`,
`$c.throughPoints[2][1]`, PROPERTIES-1.5), and an empty list with none written. A radius written
to it (PROPERTIES-1.2), through an input bound to it, scales the circle about its center, moving
the points it passes through, and the points they are written from; a circle through a single
point with no `center` written keeps the point instead, its center moving. A negative radius,
diameter or circumference written to it is refused, and the entry snaps back (INTERACTION-1.1). A
diameter or a circumference writes the radius it gives; an area, which squares the radius, takes no
change, negative or not, and an input bound to it has a warning (INTERACTION-2.2). A center written to a circle whose center isn't
written (through a point extending its `center`) moves it as a drag does (circle.drag): the points
it passes through, and the points they are written from, move by the same amount, and the radius
stays. Where one of those points is constrained to a grid, the circle moves whole, by where that
point lands (point.drag-constrained), as a whole drag does (circle.drag). Whether an area or a
circumference worked out from numbers is written exactly (`9π`) or as a decimal is open (#4066),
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
name: a negative diameter, area or circumference typed for it is refused, and so is any area, with a warning at its input
principle: [INTERACTION-1.1, INTERACTION-2.2]
doenetML: |
    <graph><circle name="c" center="(1,2)" radius="3"/></graph>
    <mathInput name="d" bindValueTo="$c.diameter"/><mathInput name="a" bindValueTo="$c.area"/><mathInput name="k" bindValueTo="$c.circumference"/>
expect: { renders: { c: { center: [1, 2], radius: 3 } }, diagnostics: [{ level: warning, marks: '<mathInput name="a" bindValueTo="$c.area"/>' }] }
steps:
    - { do: typeMath, name: d, value: "8", expect: { renders: { c: { center: [1, 2], radius: 4 } } } }
    - { do: typeMath, name: a, value: "-4", expect: { renders: { c: { center: [1, 2], radius: 4 } }, references: [{ ref: $a, value: 16pi }] } }
    - { do: typeMath, name: a, value: "50", expect: { renders: { c: { center: [1, 2], radius: 4 } }, references: [{ ref: $a, value: 16pi }] } }
    - { do: typeMath, name: k, value: "-4", expect: { renders: { c: { center: [1, 2], radius: 4 } }, references: [{ ref: $k, value: 8pi }] } }
    - { do: typeMath, name: d, value: "-4", expect: { renders: { c: { center: [1, 2], radius: 4 } }, references: [{ ref: $d, value: 8 }] } }
expectedFailures:
    js:
        ref: "#5486, #3178"
        reason: "a negative diameter makes the radius 0, and no warning at an input that can never write"
        fails:
            - 'no warning at "<mathInput name=\"a\" bindValueTo=\"$c.area\"/>"'
            - "after step 5 (typeMath): renders c: radius"
            - "after step 5 (typeMath): $d is"
    cells:
        ref: "#5486"
        reason: "a negative diameter or circumference makes the radius 0"
        fails:
            - "after step 4 (typeMath): renders c: radius"
            - "after step 4 (typeMath): $k is"
            - "after step 5 (typeMath): renders c: radius"
            - "after step 5 (typeMath): $d is"
```

```yaml case
name: a circumference typed for it scales it about its center
principle: PROPERTIES-1.2
doenetML: <graph><circle name="c" center="(1,2)" radius="3"/></graph><mathInput name="k" bindValueTo="$c.circumference"/>
expect: { renders: { c: { center: [1, 2], radius: 3 } } }
steps:
    - { do: typeMath, name: k, value: "10\\pi", expect: { renders: { c: { center: [1, 2], radius: 5 } } } }
expectedFailures:
    js:
        ref: "#5545"
        reason: "it changes nothing"
        fails:
            - "after step 1 (typeMath): renders c: radius"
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
```

```yaml case
name: with no through points, throughPoints is an empty list
doenetML: |
    <graph><circle name="c" center="(1,2)" radius="3"/></graph>
    <p name="p">$c.throughPoints</p>
    <p>after</p>
expect:
    shows: "[graph: circle] after"
```

```yaml case
# Pinning: no principle decides whether a circle through one point with no center keeps the point or its
# center when its radius is written; both cores keep the point.
name: a radius written through an input scales the circle about its center, a negative one is refused, and a circle through one point keeps the point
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
              a: { center: [1, 2], radius: 5 }
          references:
              - { ref: $ra, value: 5 }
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
    js:
        ref: "#5486"
        reason: "a negative radius typed is 0"
        fails:
            - "after step 2 (typeMath): renders a: radius"
            - "after step 2 (typeMath): $ra is"
    cells:
        ref: "#5486"
        reason: "a negative radius typed is 0"
        fails:
            - "after step 2 (typeMath): renders a: radius"
            - "after step 2 (typeMath): $ra is"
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
```

## Dragging

### circle.drag: a reader drags a circle by its center, which moves it without changing its size

**Statement.** A circle in a graph is dragged whole: it moves by a translation, and its radius stays
(INTERACTION-1.4). What it is written from takes the move (INTERACTION-1.2): a center written as a
point moves, and so does the point it is written from; through points move by the same amount, and
so do the points they are written from; a radius written from an input keeps its value, and still
sets the radius after the drag. A center or a through point written from a point constrained to a
grid moves the whole circle by where that point lands (point.drag-constrained). Where the center and
a through point read one value (`center="($x,0)" through="($x,2)"`), the center is written first,
and the value follows it (INTERACTION-2.4). A circle whose center is a symbol can't move, so it
doesn't (INTERACTION-1.4). `fixed`, `fixLocation` and `draggable="false"` hold it (INHERITANCE-1.1,
INHERITANCE-1.2, INHERITANCE-1.3), and a reload restores it where the drag left it (SAVING-2.1). The
cases of INTERACTION-1.2, INTERACTION-1.4, INHERITANCE-1.1 and INHERITANCE-1.3 have circles among
them.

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
```

```yaml case
name: a radius written from an input keeps its value, and still sets the radius after the drag
doenetML: |
    <mathInput name="r" prefill="2"/>
    <graph><circle name="c" radius="$r"/></graph>
expect:
    renders:
        c: { center: [0, 0], radius: 2 }
    diagnostics:
        - { level: info, marks: 'radius="$r"' }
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
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "radius=\"$r\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "radius=\"$r\""'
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

```yaml case
name: a circle with nothing written, dragged, through an input bound to its radius, a point extending its center, and its extends
principle: [REFERENCES-1.4, circle.properties]
doenetML: |
    <mathInput name="ri">$c.radius</mathInput>
    <graph><circle name="c"/></graph>
    <graph><point name="C" extend="$c.center"/></graph>
    <math name="rn" extend="$c.radius"/>
    <graph name="g2"><circle name="e" extend="$c"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        c: { center: [0, 0], radius: 1 }
        g2.e: { center: [0, 0], radius: 1 }
        g3.e: { center: [0, 0], radius: 1 }
        C: { coords: [0, 0] }
    references:
        - { ref: $ri, value: 1 }
        - { ref: $rn, value: 1 }
steps:
    - do: drag
      name: c
      to: [2, 3]
      expect:
          renders:
              c: { center: [2, 3], radius: 1 }
              g2.e: { center: [2, 3], radius: 1 }
              g3.e: { center: [2, 3], radius: 1 }
              C: { coords: [2, 3] }
          references:
              - { ref: $ri, value: 1 }
              - { ref: $rn, value: 1 }
    - do: typeMath
      name: ri
      value: "-4"
      expect:
          renders:
              c: { center: [2, 3], radius: 1 }
              g2.e: { center: [2, 3], radius: 1 }
              g3.e: { center: [2, 3], radius: 1 }
              C: { coords: [2, 3] }
          references:
              - { ref: $ri, value: 1 }
              - { ref: $rn, value: 1 }
    - do: typeMath
      name: ri
      value: "5"
      expect:
          renders:
              c: { center: [2, 3], radius: 5 }
              g2.e: { center: [2, 3], radius: 5 }
              g3.e: { center: [2, 3], radius: 5 }
              C: { coords: [2, 3] }
          references:
              - { ref: $ri, value: 5 }
              - { ref: $rn, value: 5 }
    - do: drag
      name: C
      to: [-6, -2]
      expect:
          renders:
              c: { center: [-6, -2], radius: 5 }
              g2.e: { center: [-6, -2], radius: 5 }
              g3.e: { center: [-6, -2], radius: 5 }
              C: { coords: [-6, -2] }
          references:
              - { ref: $ri, value: 5 }
              - { ref: $rn, value: 5 }
    - do: drag
      name: g2.e
      to: [-7, 9]
      expect:
          renders:
              c: { center: [-7, 9], radius: 5 }
              g2.e: { center: [-7, 9], radius: 5 }
              g3.e: { center: [-7, 9], radius: 5 }
              C: { coords: [-7, 9] }
          references:
              - { ref: $ri, value: 5 }
              - { ref: $rn, value: 5 }
    - do: drag
      name: g3.e
      to: [6, -8]
      expect:
          renders:
              c: { center: [6, -8], radius: 5 }
              g2.e: { center: [6, -8], radius: 5 }
              g3.e: { center: [6, -8], radius: 5 }
              C: { coords: [6, -8] }
          references:
              - { ref: $ri, value: 5 }
              - { ref: $rn, value: 5 }
expectedFailures:
    js:
        ref: "#5486"
        reason: "a negative radius typed is 0"
        fails:
            - "after step 2 (typeMath): renders c: radius"
            - "after step 2 (typeMath): renders g2.e: radius"
            - "after step 2 (typeMath): renders g3.e: radius"
            - "after step 2 (typeMath): $ri is"
            - "after step 2 (typeMath): $rn is"
    cells:
        ref: "#5486"
        reason: "a negative radius typed is 0"
        fails:
            - "after step 2 (typeMath): renders c: radius"
            - "after step 2 (typeMath): renders g2.e: radius"
            - "after step 2 (typeMath): renders g3.e: radius"
            - "after step 2 (typeMath): $ri is"
            - "after step 2 (typeMath): $rn is"
```

```yaml case
name: a center from a point, dragged with the circle, through a point extending the center, and through the extends
principle: [REFERENCES-1.4, circle.properties, INTERACTION-1.2]
doenetML: |
    <mathInput name="ri">$c.radius</mathInput>
    <graph><point name="O">(-1,3)</point><circle name="c" center="$O"/></graph>
    <graph><point name="C" extend="$c.center"/></graph>
    <math name="rn" extend="$c.radius"/>
    <graph name="g2"><circle name="e" extend="$c"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        c: { center: [-1, 3], radius: 1 }
        g2.e: { center: [-1, 3], radius: 1 }
        g3.e: { center: [-1, 3], radius: 1 }
        C: { coords: [-1, 3] }
        O: { coords: [-1, 3] }
    references:
        - { ref: $ri, value: 1 }
        - { ref: $rn, value: 1 }
steps:
    - do: drag
      name: c
      to: [2, 3]
      expect:
          renders:
              c: { center: [2, 3], radius: 1 }
              g2.e: { center: [2, 3], radius: 1 }
              g3.e: { center: [2, 3], radius: 1 }
              C: { coords: [2, 3] }
              O: { coords: [2, 3] }
          references:
              - { ref: $ri, value: 1 }
              - { ref: $rn, value: 1 }
    - do: typeMath
      name: ri
      value: "-4"
      expect:
          renders:
              c: { center: [2, 3], radius: 1 }
              g2.e: { center: [2, 3], radius: 1 }
              g3.e: { center: [2, 3], radius: 1 }
              C: { coords: [2, 3] }
              O: { coords: [2, 3] }
          references:
              - { ref: $ri, value: 1 }
              - { ref: $rn, value: 1 }
    - do: typeMath
      name: ri
      value: "5"
      expect:
          renders:
              c: { center: [2, 3], radius: 5 }
              g2.e: { center: [2, 3], radius: 5 }
              g3.e: { center: [2, 3], radius: 5 }
              C: { coords: [2, 3] }
              O: { coords: [2, 3] }
          references:
              - { ref: $ri, value: 5 }
              - { ref: $rn, value: 5 }
    - do: drag
      name: O
      to: [11, -14]
      expect:
          renders:
              c: { center: [11, -14], radius: 5 }
              g2.e: { center: [11, -14], radius: 5 }
              g3.e: { center: [11, -14], radius: 5 }
              C: { coords: [11, -14] }
              O: { coords: [11, -14] }
          references:
              - { ref: $ri, value: 5 }
              - { ref: $rn, value: 5 }
    - do: drag
      name: C
      to: [-6, -2]
      expect:
          renders:
              c: { center: [-6, -2], radius: 5 }
              g2.e: { center: [-6, -2], radius: 5 }
              g3.e: { center: [-6, -2], radius: 5 }
              C: { coords: [-6, -2] }
              O: { coords: [-6, -2] }
          references:
              - { ref: $ri, value: 5 }
              - { ref: $rn, value: 5 }
    - do: drag
      name: g2.e
      to: [-7, 9]
      expect:
          renders:
              c: { center: [-7, 9], radius: 5 }
              g2.e: { center: [-7, 9], radius: 5 }
              g3.e: { center: [-7, 9], radius: 5 }
              C: { coords: [-7, 9] }
              O: { coords: [-7, 9] }
          references:
              - { ref: $ri, value: 5 }
              - { ref: $rn, value: 5 }
    - do: drag
      name: g3.e
      to: [6, -8]
      expect:
          renders:
              c: { center: [6, -8], radius: 5 }
              g2.e: { center: [6, -8], radius: 5 }
              g3.e: { center: [6, -8], radius: 5 }
              C: { coords: [6, -8] }
              O: { coords: [6, -8] }
          references:
              - { ref: $ri, value: 5 }
              - { ref: $rn, value: 5 }
expectedFailures:
    js:
        ref: "#5486"
        reason: "a negative radius typed is 0"
        fails:
            - "after step 2 (typeMath): renders c: radius"
            - "after step 2 (typeMath): renders g2.e: radius"
            - "after step 2 (typeMath): renders g3.e: radius"
            - "after step 2 (typeMath): $ri is"
            - "after step 2 (typeMath): $rn is"
    cells:
        ref: "#5486"
        reason: "a negative radius typed is 0"
        fails:
            - "after step 2 (typeMath): renders c: radius"
            - "after step 2 (typeMath): renders g2.e: radius"
            - "after step 2 (typeMath): renders g3.e: radius"
            - "after step 2 (typeMath): $ri is"
            - "after step 2 (typeMath): $rn is"
```

```yaml case
name: a radius from an input, kept by the drags, a negative typed into it read as not written, and one typed into an input bound to the radius refused
principle: [REFERENCES-1.4, circle.properties, circle.definition]
doenetML: |
    <mathInput name="ri">$c.radius</mathInput>
    <mathInput name="dr" prefill="2"/>
    <graph><circle name="c" radius="$dr"/></graph>
    <graph><point name="C" extend="$c.center"/></graph>
    <math name="rn" extend="$c.radius"/>
    <graph name="g2"><circle name="e" extend="$c"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        c: { center: [0, 0], radius: 2 }
        g2.e: { center: [0, 0], radius: 2 }
        g3.e: { center: [0, 0], radius: 2 }
        C: { coords: [0, 0] }
    references:
        - { ref: $ri, value: 2 }
        - { ref: $rn, value: 2 }
        - { ref: $dr, value: 2 }
    diagnostics:
        - { level: info, marks: 'radius="$dr"' }
steps:
    - do: drag
      name: c
      to: [2, 3]
      expect:
          renders:
              c: { center: [2, 3], radius: 2 }
              g2.e: { center: [2, 3], radius: 2 }
              g3.e: { center: [2, 3], radius: 2 }
              C: { coords: [2, 3] }
          references:
              - { ref: $ri, value: 2 }
              - { ref: $rn, value: 2 }
              - { ref: $dr, value: 2 }
    - do: typeMath
      name: ri
      value: "-4"
      expect:
          renders:
              c: { center: [2, 3], radius: 2 }
              g2.e: { center: [2, 3], radius: 2 }
              g3.e: { center: [2, 3], radius: 2 }
              C: { coords: [2, 3] }
          references:
              - { ref: $ri, value: 2 }
              - { ref: $rn, value: 2 }
              - { ref: $dr, value: 2 }
    - do: typeMath
      name: ri
      value: "5"
      expect:
          renders:
              c: { center: [2, 3], radius: 5 }
              g2.e: { center: [2, 3], radius: 5 }
              g3.e: { center: [2, 3], radius: 5 }
              C: { coords: [2, 3] }
          references:
              - { ref: $ri, value: 5 }
              - { ref: $rn, value: 5 }
              - { ref: $dr, value: 5 }
    - do: typeMath
      name: dr
      value: "-3"
      expect:
          renders:
              c: { center: [2, 3], radius: 1 }
              g2.e: { center: [2, 3], radius: 1 }
              g3.e: { center: [2, 3], radius: 1 }
              C: { coords: [2, 3] }
          references:
              - { ref: $ri, value: 1 }
              - { ref: $rn, value: 1 }
              - { ref: $dr, value: -3 }
    - do: typeMath
      name: dr
      value: "7"
      expect:
          renders:
              c: { center: [2, 3], radius: 7 }
              g2.e: { center: [2, 3], radius: 7 }
              g3.e: { center: [2, 3], radius: 7 }
              C: { coords: [2, 3] }
          references:
              - { ref: $ri, value: 7 }
              - { ref: $rn, value: 7 }
              - { ref: $dr, value: 7 }
    - do: drag
      name: C
      to: [-6, -2]
      expect:
          renders:
              c: { center: [-6, -2], radius: 7 }
              g2.e: { center: [-6, -2], radius: 7 }
              g3.e: { center: [-6, -2], radius: 7 }
              C: { coords: [-6, -2] }
          references:
              - { ref: $ri, value: 7 }
              - { ref: $rn, value: 7 }
              - { ref: $dr, value: 7 }
    - do: drag
      name: g2.e
      to: [-7, 9]
      expect:
          renders:
              c: { center: [-7, 9], radius: 7 }
              g2.e: { center: [-7, 9], radius: 7 }
              g3.e: { center: [-7, 9], radius: 7 }
              C: { coords: [-7, 9] }
          references:
              - { ref: $ri, value: 7 }
              - { ref: $rn, value: 7 }
              - { ref: $dr, value: 7 }
    - do: drag
      name: g3.e
      to: [6, -8]
      expect:
          renders:
              c: { center: [6, -8], radius: 7 }
              g2.e: { center: [6, -8], radius: 7 }
              g3.e: { center: [6, -8], radius: 7 }
              C: { coords: [6, -8] }
          references:
              - { ref: $ri, value: 7 }
              - { ref: $rn, value: 7 }
              - { ref: $dr, value: 7 }
expectedFailures:
    js:
        ref: "#5486, #3949"
        reason: "a negative radius is 0, and no info at load where a reader could cause it"
        fails:
            - 'no info at "radius=\"$dr\""'
            - "after step 2 (typeMath): renders c: radius"
            - "after step 2 (typeMath): renders g2.e: radius"
            - "after step 2 (typeMath): renders g3.e: radius"
            - "after step 2 (typeMath): $ri is"
            - "after step 2 (typeMath): $rn is"
            - "after step 2 (typeMath): $dr is"
            - "after step 4 (typeMath): renders c: radius"
            - "after step 4 (typeMath): renders g2.e: radius"
            - "after step 4 (typeMath): renders g3.e: radius"
            - "after step 4 (typeMath): $ri is"
            - "after step 4 (typeMath): $rn is"
    cells:
        ref: "#5486, #5180"
        reason: "a negative radius is 0, and no info at load where a reader could cause it"
        fails:
            - 'no info at "radius=\"$dr\""'
            - "after step 2 (typeMath): renders c: radius"
            - "after step 2 (typeMath): renders g2.e: radius"
            - "after step 2 (typeMath): renders g3.e: radius"
            - "after step 2 (typeMath): $ri is"
            - "after step 2 (typeMath): $rn is"
            - "after step 2 (typeMath): $dr is"
            - "after step 4 (typeMath): renders c: radius"
            - "after step 4 (typeMath): renders g2.e: radius"
            - "after step 4 (typeMath): renders g3.e: radius"
            - "after step 4 (typeMath): $ri is"
            - "after step 4 (typeMath): $rn is"
```

```yaml case
name: a center from a point and a radius from an input, dragged with the circle and through the extends
principle: [REFERENCES-1.4, circle.properties, INTERACTION-1.2]
doenetML: |
    <mathInput name="ri">$c.radius</mathInput>
    <mathInput name="dr" prefill="3"/>
    <graph><point name="O">(-3,5)</point><circle name="c" radius="$dr" center="$O"/></graph>
    <graph><point name="C" extend="$c.center"/></graph>
    <math name="rn" extend="$c.radius"/>
    <graph name="g2"><circle name="e" extend="$c"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        c: { center: [-3, 5], radius: 3 }
        g2.e: { center: [-3, 5], radius: 3 }
        g3.e: { center: [-3, 5], radius: 3 }
        C: { coords: [-3, 5] }
        O: { coords: [-3, 5] }
    references:
        - { ref: $ri, value: 3 }
        - { ref: $rn, value: 3 }
        - { ref: $dr, value: 3 }
    diagnostics:
        - { level: info, marks: 'radius="$dr"' }
steps:
    - do: drag
      name: c
      to: [2, 3]
      expect:
          renders:
              c: { center: [2, 3], radius: 3 }
              g2.e: { center: [2, 3], radius: 3 }
              g3.e: { center: [2, 3], radius: 3 }
              C: { coords: [2, 3] }
              O: { coords: [2, 3] }
          references:
              - { ref: $ri, value: 3 }
              - { ref: $rn, value: 3 }
              - { ref: $dr, value: 3 }
    - do: typeMath
      name: ri
      value: "-4"
      expect:
          renders:
              c: { center: [2, 3], radius: 3 }
              g2.e: { center: [2, 3], radius: 3 }
              g3.e: { center: [2, 3], radius: 3 }
              C: { coords: [2, 3] }
              O: { coords: [2, 3] }
          references:
              - { ref: $ri, value: 3 }
              - { ref: $rn, value: 3 }
              - { ref: $dr, value: 3 }
    - do: typeMath
      name: ri
      value: "5"
      expect:
          renders:
              c: { center: [2, 3], radius: 5 }
              g2.e: { center: [2, 3], radius: 5 }
              g3.e: { center: [2, 3], radius: 5 }
              C: { coords: [2, 3] }
              O: { coords: [2, 3] }
          references:
              - { ref: $ri, value: 5 }
              - { ref: $rn, value: 5 }
              - { ref: $dr, value: 5 }
    - do: drag
      name: O
      to: [11, -14]
      expect:
          renders:
              c: { center: [11, -14], radius: 5 }
              g2.e: { center: [11, -14], radius: 5 }
              g3.e: { center: [11, -14], radius: 5 }
              C: { coords: [11, -14] }
              O: { coords: [11, -14] }
          references:
              - { ref: $ri, value: 5 }
              - { ref: $rn, value: 5 }
              - { ref: $dr, value: 5 }
    - do: typeMath
      name: dr
      value: "-3"
      expect:
          renders:
              c: { center: [11, -14], radius: 1 }
              g2.e: { center: [11, -14], radius: 1 }
              g3.e: { center: [11, -14], radius: 1 }
              C: { coords: [11, -14] }
              O: { coords: [11, -14] }
          references:
              - { ref: $ri, value: 1 }
              - { ref: $rn, value: 1 }
              - { ref: $dr, value: -3 }
    - do: typeMath
      name: dr
      value: "7"
      expect:
          renders:
              c: { center: [11, -14], radius: 7 }
              g2.e: { center: [11, -14], radius: 7 }
              g3.e: { center: [11, -14], radius: 7 }
              C: { coords: [11, -14] }
              O: { coords: [11, -14] }
          references:
              - { ref: $ri, value: 7 }
              - { ref: $rn, value: 7 }
              - { ref: $dr, value: 7 }
    - do: drag
      name: C
      to: [-6, -2]
      expect:
          renders:
              c: { center: [-6, -2], radius: 7 }
              g2.e: { center: [-6, -2], radius: 7 }
              g3.e: { center: [-6, -2], radius: 7 }
              C: { coords: [-6, -2] }
              O: { coords: [-6, -2] }
          references:
              - { ref: $ri, value: 7 }
              - { ref: $rn, value: 7 }
              - { ref: $dr, value: 7 }
    - do: drag
      name: g2.e
      to: [-7, 9]
      expect:
          renders:
              c: { center: [-7, 9], radius: 7 }
              g2.e: { center: [-7, 9], radius: 7 }
              g3.e: { center: [-7, 9], radius: 7 }
              C: { coords: [-7, 9] }
              O: { coords: [-7, 9] }
          references:
              - { ref: $ri, value: 7 }
              - { ref: $rn, value: 7 }
              - { ref: $dr, value: 7 }
    - do: drag
      name: g3.e
      to: [6, -8]
      expect:
          renders:
              c: { center: [6, -8], radius: 7 }
              g2.e: { center: [6, -8], radius: 7 }
              g3.e: { center: [6, -8], radius: 7 }
              C: { coords: [6, -8] }
              O: { coords: [6, -8] }
          references:
              - { ref: $ri, value: 7 }
              - { ref: $rn, value: 7 }
              - { ref: $dr, value: 7 }
expectedFailures:
    js:
        ref: "#5486, #3949"
        reason: "a negative radius is 0, and no info at load where a reader could cause it"
        fails:
            - 'no info at "radius=\"$dr\""'
            - "after step 2 (typeMath): renders c: radius"
            - "after step 2 (typeMath): renders g2.e: radius"
            - "after step 2 (typeMath): renders g3.e: radius"
            - "after step 2 (typeMath): $ri is"
            - "after step 2 (typeMath): $rn is"
            - "after step 2 (typeMath): $dr is"
            - "after step 5 (typeMath): renders c: radius"
            - "after step 5 (typeMath): renders g2.e: radius"
            - "after step 5 (typeMath): renders g3.e: radius"
            - "after step 5 (typeMath): $ri is"
            - "after step 5 (typeMath): $rn is"
    cells:
        ref: "#5486, #5180"
        reason: "a negative radius is 0, and no info at load where a reader could cause it"
        fails:
            - 'no info at "radius=\"$dr\""'
            - "after step 2 (typeMath): renders c: radius"
            - "after step 2 (typeMath): renders g2.e: radius"
            - "after step 2 (typeMath): renders g3.e: radius"
            - "after step 2 (typeMath): $ri is"
            - "after step 2 (typeMath): $rn is"
            - "after step 2 (typeMath): $dr is"
            - "after step 5 (typeMath): renders c: radius"
            - "after step 5 (typeMath): renders g2.e: radius"
            - "after step 5 (typeMath): renders g3.e: radius"
            - "after step 5 (typeMath): $ri is"
            - "after step 5 (typeMath): $rn is"
```

```yaml case
name: a center and a through point from points, a point extending the center moving the center alone, and a radius written through a point's x scaling the through point
principle: [REFERENCES-1.4, circle.properties, circle.through, INTERACTION-1.2]
doenetML: |
    <graph><point name="P">(3,4)</point><point name="T">(5,6)</point><circle name="c" center="$P" through="$T"/></graph>
    <graph><point name="C" extend="$c.center"/><point name="R" x="$c.radius" y="0"/></graph>
    <math name="rn" extend="$c.radius"/>
    <graph name="g2"><circle name="e" extend="$c"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        c: { center: [3, 4], radius: 2.8284271247461903 }
        g2.e: { center: [3, 4], radius: 2.8284271247461903 }
        g3.e: { center: [3, 4], radius: 2.8284271247461903 }
        P: { coords: [3, 4] }
        T: { coords: [5, 6] }
        C: { coords: [3, 4] }
        R: { coords: [2.8284271247461903, 0] }
    references:
        - { ref: $rn, value: 2.8284271247461903 }
steps:
    - do: drag
      name: c
      to: [1, -2]
      expect:
          renders:
              c: { center: [1, -2], radius: 2.8284271247461903 }
              g2.e: { center: [1, -2], radius: 2.8284271247461903 }
              g3.e: { center: [1, -2], radius: 2.8284271247461903 }
              P: { coords: [1, -2] }
              T: { coords: [3, 0] }
              C: { coords: [1, -2] }
              R: { coords: [2.8284271247461903, 0] }
          references:
              - { ref: $rn, value: 2.8284271247461903 }
    - do: drag
      name: P
      to: [-5, 5]
      expect:
          renders:
              c: { center: [-5, 5], radius: 9.433981132056603 }
              g2.e: { center: [-5, 5], radius: 9.433981132056603 }
              g3.e: { center: [-5, 5], radius: 9.433981132056603 }
              P: { coords: [-5, 5] }
              T: { coords: [3, 0] }
              C: { coords: [-5, 5] }
              R: { coords: [9.433981132056603, 0] }
          references:
              - { ref: $rn, value: 9.433981132056603 }
    - do: drag
      name: C
      to: [1, -1]
      expect:
          renders:
              c: { center: [1, -1], radius: 2.23606797749979 }
              g2.e: { center: [1, -1], radius: 2.23606797749979 }
              g3.e: { center: [1, -1], radius: 2.23606797749979 }
              P: { coords: [1, -1] }
              T: { coords: [3, 0] }
              C: { coords: [1, -1] }
              R: { coords: [2.23606797749979, 0] }
          references:
              - { ref: $rn, value: 2.23606797749979 }
    - do: drag
      name: T
      to: [-4, 3]
      expect:
          renders:
              c: { center: [1, -1], radius: 6.4031242374328485 }
              g2.e: { center: [1, -1], radius: 6.4031242374328485 }
              g3.e: { center: [1, -1], radius: 6.4031242374328485 }
              P: { coords: [1, -1] }
              T: { coords: [-4, 3] }
              C: { coords: [1, -1] }
              R: { coords: [6.4031242374328485, 0] }
          references:
              - { ref: $rn, value: 6.4031242374328485 }
    - do: drag
      name: R
      to: [1.6007810593582121, 0]
      expect:
          renders:
              c: { center: [1, -1], radius: 1.6007810593582121 }
              g2.e: { center: [1, -1], radius: 1.6007810593582121 }
              g3.e: { center: [1, -1], radius: 1.6007810593582121 }
              P: { coords: [1, -1] }
              T: { coords: [-0.25, 0] }
              C: { coords: [1, -1] }
              R: { coords: [1.6007810593582121, 0] }
          references:
              - { ref: $rn, value: 1.6007810593582121 }
    - do: drag
      name: g2.e
      to: [5, -2]
      expect:
          renders:
              c: { center: [5, -2], radius: 1.6007810593582121 }
              g2.e: { center: [5, -2], radius: 1.6007810593582121 }
              g3.e: { center: [5, -2], radius: 1.6007810593582121 }
              P: { coords: [5, -2] }
              T: { coords: [3.75, -1] }
              C: { coords: [5, -2] }
              R: { coords: [1.6007810593582121, 0] }
          references:
              - { ref: $rn, value: 1.6007810593582121 }
    - do: drag
      name: g3.e
      to: [0, 2]
      expect:
          renders:
              c: { center: [0, 2], radius: 1.6007810593582121 }
              g2.e: { center: [0, 2], radius: 1.6007810593582121 }
              g3.e: { center: [0, 2], radius: 1.6007810593582121 }
              P: { coords: [0, 2] }
              T: { coords: [-1.25, 3] }
              C: { coords: [0, 2] }
              R: { coords: [1.6007810593582121, 0] }
          references:
              - { ref: $rn, value: 1.6007810593582121 }
```

```yaml case
name: a circle through one point, dragged and through its extends, and a radius written that keeps the point
principle: [REFERENCES-1.4, circle.properties, circle.through]
doenetML: |
    <mathInput name="ri">$c.radius</mathInput>
    <graph><point name="T">(2,-3)</point><circle name="c" through="$T"/></graph>
    <graph><point name="C" extend="$c.center"/></graph>
    <math name="rn" extend="$c.radius"/>
    <graph name="g2"><circle name="e" extend="$c"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        c: { center: [2, -4], radius: 1 }
        g2.e: { center: [2, -4], radius: 1 }
        g3.e: { center: [2, -4], radius: 1 }
        T: { coords: [2, -3] }
        C: { coords: [2, -4] }
    references:
        - { ref: $ri, value: 1 }
        - { ref: $rn, value: 1 }
steps:
    - do: drag
      name: c
      to: [2, 3]
      expect:
          renders:
              c: { center: [2, 3], radius: 1 }
              g2.e: { center: [2, 3], radius: 1 }
              g3.e: { center: [2, 3], radius: 1 }
              T: { coords: [2, 4] }
              C: { coords: [2, 3] }
          references:
              - { ref: $ri, value: 1 }
              - { ref: $rn, value: 1 }
    - do: typeMath
      name: ri
      value: "-4"
      expect:
          renders:
              c: { center: [2, 3], radius: 1 }
              g2.e: { center: [2, 3], radius: 1 }
              g3.e: { center: [2, 3], radius: 1 }
              T: { coords: [2, 4] }
              C: { coords: [2, 3] }
          references:
              - { ref: $ri, value: 1 }
              - { ref: $rn, value: 1 }
    - do: typeMath
      name: ri
      value: "5"
      expect:
          renders:
              c: { center: [2, -1], radius: 5 }
              g2.e: { center: [2, -1], radius: 5 }
              g3.e: { center: [2, -1], radius: 5 }
              T: { coords: [2, 4] }
              C: { coords: [2, -1] }
          references:
              - { ref: $ri, value: 5 }
              - { ref: $rn, value: 5 }
    - do: drag
      name: T
      to: [11, -9]
      expect:
          renders:
              c: { center: [11, -14], radius: 5 }
              g2.e: { center: [11, -14], radius: 5 }
              g3.e: { center: [11, -14], radius: 5 }
              T: { coords: [11, -9] }
              C: { coords: [11, -14] }
          references:
              - { ref: $ri, value: 5 }
              - { ref: $rn, value: 5 }
    - do: drag
      name: C
      to: [-6, -2]
      expect:
          renders:
              c: { center: [-6, -2], radius: 5 }
              g2.e: { center: [-6, -2], radius: 5 }
              g3.e: { center: [-6, -2], radius: 5 }
              T: { coords: [-6, 3] }
              C: { coords: [-6, -2] }
          references:
              - { ref: $ri, value: 5 }
              - { ref: $rn, value: 5 }
    - do: drag
      name: g2.e
      to: [-7, 9]
      expect:
          renders:
              c: { center: [-7, 9], radius: 5 }
              g2.e: { center: [-7, 9], radius: 5 }
              g3.e: { center: [-7, 9], radius: 5 }
              T: { coords: [-7, 14] }
              C: { coords: [-7, 9] }
          references:
              - { ref: $ri, value: 5 }
              - { ref: $rn, value: 5 }
    - do: drag
      name: g3.e
      to: [6, -8]
      expect:
          renders:
              c: { center: [6, -8], radius: 5 }
              g2.e: { center: [6, -8], radius: 5 }
              g3.e: { center: [6, -8], radius: 5 }
              T: { coords: [6, -3] }
              C: { coords: [6, -8] }
          references:
              - { ref: $ri, value: 5 }
              - { ref: $rn, value: 5 }
expectedFailures:
    js:
        ref: "#5486"
        reason: "a negative radius typed is 0"
        fails:
            - "after step 2 (typeMath): renders c: center"
            - "after step 2 (typeMath): renders g2.e: center"
            - "after step 2 (typeMath): renders g3.e: center"
            - "after step 2 (typeMath): renders c: radius"
            - "after step 2 (typeMath): renders g2.e: radius"
            - "after step 2 (typeMath): renders g3.e: radius"
            - "after step 2 (typeMath): renders C: coords"
            - "after step 2 (typeMath): $ri is"
            - "after step 2 (typeMath): $rn is"
    cells:
        ref: "#5486"
        reason: "a negative radius typed is 0"
        fails:
            - "after step 2 (typeMath): renders c: center"
            - "after step 2 (typeMath): renders g2.e: center"
            - "after step 2 (typeMath): renders g3.e: center"
            - "after step 2 (typeMath): renders c: radius"
            - "after step 2 (typeMath): renders g2.e: radius"
            - "after step 2 (typeMath): renders g3.e: radius"
            - "after step 2 (typeMath): renders C: coords"
            - "after step 2 (typeMath): $ri is"
            - "after step 2 (typeMath): $rn is"
```

```yaml case
name: a circle through one point with a radius from an input, a radius written keeping the point, and a negative one refused, or read as not written
principle: [REFERENCES-1.4, circle.properties, circle.through, circle.definition]
doenetML: |
    <mathInput name="ri">$c.radius</mathInput>
    <mathInput name="dr" prefill="13"/>
    <graph><point name="T">(2,-3)</point><circle name="c" through="$T" radius="$dr"/></graph>
    <graph><point name="C" extend="$c.center"/></graph>
    <math name="rn" extend="$c.radius"/>
    <graph name="g2"><circle name="e" extend="$c"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        c: { center: [2, -16], radius: 13 }
        g2.e: { center: [2, -16], radius: 13 }
        g3.e: { center: [2, -16], radius: 13 }
        T: { coords: [2, -3] }
        C: { coords: [2, -16] }
    references:
        - { ref: $ri, value: 13 }
        - { ref: $rn, value: 13 }
        - { ref: $dr, value: 13 }
    diagnostics:
        - { level: info, marks: 'radius="$dr"' }
steps:
    - do: drag
      name: c
      to: [2, 3]
      expect:
          renders:
              c: { center: [2, 3], radius: 13 }
              g2.e: { center: [2, 3], radius: 13 }
              g3.e: { center: [2, 3], radius: 13 }
              T: { coords: [2, 16] }
              C: { coords: [2, 3] }
          references:
              - { ref: $ri, value: 13 }
              - { ref: $rn, value: 13 }
              - { ref: $dr, value: 13 }
    - do: typeMath
      name: ri
      value: "-4"
      expect:
          renders:
              c: { center: [2, 3], radius: 13 }
              g2.e: { center: [2, 3], radius: 13 }
              g3.e: { center: [2, 3], radius: 13 }
              T: { coords: [2, 16] }
              C: { coords: [2, 3] }
          references:
              - { ref: $ri, value: 13 }
              - { ref: $rn, value: 13 }
              - { ref: $dr, value: 13 }
    - do: typeMath
      name: ri
      value: "5"
      expect:
          renders:
              c: { center: [2, 11], radius: 5 }
              g2.e: { center: [2, 11], radius: 5 }
              g3.e: { center: [2, 11], radius: 5 }
              T: { coords: [2, 16] }
              C: { coords: [2, 11] }
          references:
              - { ref: $ri, value: 5 }
              - { ref: $rn, value: 5 }
              - { ref: $dr, value: 5 }
    - do: drag
      name: T
      to: [11, -9]
      expect:
          renders:
              c: { center: [11, -14], radius: 5 }
              g2.e: { center: [11, -14], radius: 5 }
              g3.e: { center: [11, -14], radius: 5 }
              T: { coords: [11, -9] }
              C: { coords: [11, -14] }
          references:
              - { ref: $ri, value: 5 }
              - { ref: $rn, value: 5 }
              - { ref: $dr, value: 5 }
    - do: typeMath
      name: dr
      value: "-3"
      expect:
          renders:
              c: { center: [11, -10], radius: 1 }
              g2.e: { center: [11, -10], radius: 1 }
              g3.e: { center: [11, -10], radius: 1 }
              T: { coords: [11, -9] }
              C: { coords: [11, -10] }
          references:
              - { ref: $ri, value: 1 }
              - { ref: $rn, value: 1 }
              - { ref: $dr, value: -3 }
    - do: typeMath
      name: dr
      value: "7"
      expect:
          renders:
              c: { center: [11, -16], radius: 7 }
              g2.e: { center: [11, -16], radius: 7 }
              g3.e: { center: [11, -16], radius: 7 }
              T: { coords: [11, -9] }
              C: { coords: [11, -16] }
          references:
              - { ref: $ri, value: 7 }
              - { ref: $rn, value: 7 }
              - { ref: $dr, value: 7 }
    - do: drag
      name: C
      to: [-6, -2]
      expect:
          renders:
              c: { center: [-6, -2], radius: 7 }
              g2.e: { center: [-6, -2], radius: 7 }
              g3.e: { center: [-6, -2], radius: 7 }
              T: { coords: [-6, 5] }
              C: { coords: [-6, -2] }
          references:
              - { ref: $ri, value: 7 }
              - { ref: $rn, value: 7 }
              - { ref: $dr, value: 7 }
    - do: drag
      name: g2.e
      to: [-7, 9]
      expect:
          renders:
              c: { center: [-7, 9], radius: 7 }
              g2.e: { center: [-7, 9], radius: 7 }
              g3.e: { center: [-7, 9], radius: 7 }
              T: { coords: [-7, 16] }
              C: { coords: [-7, 9] }
          references:
              - { ref: $ri, value: 7 }
              - { ref: $rn, value: 7 }
              - { ref: $dr, value: 7 }
    - do: drag
      name: g3.e
      to: [6, -8]
      expect:
          renders:
              c: { center: [6, -8], radius: 7 }
              g2.e: { center: [6, -8], radius: 7 }
              g3.e: { center: [6, -8], radius: 7 }
              T: { coords: [6, -1] }
              C: { coords: [6, -8] }
          references:
              - { ref: $ri, value: 7 }
              - { ref: $rn, value: 7 }
              - { ref: $dr, value: 7 }
expectedFailures:
    js:
        ref: "#5486, #3949"
        reason: "a negative radius is 0, and no info at load where a reader could cause it"
        fails:
            - 'no info at "radius=\"$dr\""'
            - "after step 2 (typeMath): renders c: center"
            - "after step 2 (typeMath): renders c: radius"
            - "after step 2 (typeMath): renders g2.e: center"
            - "after step 2 (typeMath): renders g2.e: radius"
            - "after step 2 (typeMath): renders g3.e: center"
            - "after step 2 (typeMath): renders g3.e: radius"
            - "after step 2 (typeMath): renders C: coords"
            - "after step 2 (typeMath): $ri is"
            - "after step 2 (typeMath): $rn is"
            - "after step 2 (typeMath): $dr is"
            - "after step 5 (typeMath): renders c: center"
            - "after step 5 (typeMath): renders c: radius"
            - "after step 5 (typeMath): renders g2.e: center"
            - "after step 5 (typeMath): renders g2.e: radius"
            - "after step 5 (typeMath): renders g3.e: center"
            - "after step 5 (typeMath): renders g3.e: radius"
            - "after step 5 (typeMath): renders C: coords"
            - "after step 5 (typeMath): $ri is"
            - "after step 5 (typeMath): $rn is"
    cells:
        ref: "#5486, #5180"
        reason: "a negative radius is 0, and no info at load where a reader could cause it"
        fails:
            - 'no info at "radius=\"$dr\""'
            - "after step 2 (typeMath): renders c: center"
            - "after step 2 (typeMath): renders c: radius"
            - "after step 2 (typeMath): renders g2.e: center"
            - "after step 2 (typeMath): renders g2.e: radius"
            - "after step 2 (typeMath): renders g3.e: center"
            - "after step 2 (typeMath): renders g3.e: radius"
            - "after step 2 (typeMath): renders C: coords"
            - "after step 2 (typeMath): $ri is"
            - "after step 2 (typeMath): $rn is"
            - "after step 2 (typeMath): $dr is"
            - "after step 5 (typeMath): renders c: center"
            - "after step 5 (typeMath): renders c: radius"
            - "after step 5 (typeMath): renders g2.e: center"
            - "after step 5 (typeMath): renders g2.e: radius"
            - "after step 5 (typeMath): renders g3.e: center"
            - "after step 5 (typeMath): renders g3.e: radius"
            - "after step 5 (typeMath): renders C: coords"
            - "after step 5 (typeMath): $ri is"
            - "after step 5 (typeMath): $rn is"
```

```yaml case
name: a circle through two points dragged onto each other, and its radius written through a point's x
principle: [REFERENCES-1.4, circle.properties, circle.through]
doenetML: |
    <graph><point name="A">(2,-3)</point><point name="B">(3,4)</point><circle name="c" through="$A $B"/></graph>
    <graph><point name="C" extend="$c.center"/><point name="R" x="$c.radius" y="0"/></graph>
    <math name="rn" extend="$c.radius"/>
    <graph name="g2"><circle name="e" extend="$c"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        c: { center: [2.5, 0.5], radius: 3.5355339059327378 }
        g2.e: { center: [2.5, 0.5], radius: 3.5355339059327378 }
        g3.e: { center: [2.5, 0.5], radius: 3.5355339059327378 }
        A: { coords: [2, -3] }
        B: { coords: [3, 4] }
        C: { coords: [2.5, 0.5] }
        R: { coords: [3.5355339059327378, 0] }
    references:
        - { ref: $rn, value: 3.5355339059327378 }
steps:
    - do: drag
      name: c
      to: [-1.5, 3.5]
      expect:
          renders:
              c: { center: [-1.5, 3.5], radius: 3.5355339059327378 }
              g2.e: { center: [-1.5, 3.5], radius: 3.5355339059327378 }
              g3.e: { center: [-1.5, 3.5], radius: 3.5355339059327378 }
              A: { coords: [-2, 0] }
              B: { coords: [-1, 7] }
              C: { coords: [-1.5, 3.5] }
              R: { coords: [3.5355339059327378, 0] }
          references:
              - { ref: $rn, value: 3.5355339059327378 }
    - do: drag
      name: A
      to: [4, -1]
      expect:
          renders:
              c: { center: [1.5, 3], radius: 4.716990566028302 }
              g2.e: { center: [1.5, 3], radius: 4.716990566028302 }
              g3.e: { center: [1.5, 3], radius: 4.716990566028302 }
              A: { coords: [4, -1] }
              B: { coords: [-1, 7] }
              C: { coords: [1.5, 3] }
              R: { coords: [4.716990566028302, 0] }
          references:
              - { ref: $rn, value: 4.716990566028302 }
    - do: drag
      name: B
      to: [4, -1]
      expect:
          renders:
              c: { center: [4, -1], radius: 0 }
              g2.e: { center: [4, -1], radius: 0 }
              g3.e: { center: [4, -1], radius: 0 }
              A: { coords: [4, -1] }
              B: { coords: [4, -1] }
              C: { coords: [4, -1] }
              R: { coords: [0, 0] }
          references:
              - { ref: $rn, value: 0 }
    - do: drag
      name: B
      to: [8, -3]
      expect:
          renders:
              c: { center: [6, -2], radius: 2.23606797749979 }
              g2.e: { center: [6, -2], radius: 2.23606797749979 }
              g3.e: { center: [6, -2], radius: 2.23606797749979 }
              A: { coords: [4, -1] }
              B: { coords: [8, -3] }
              C: { coords: [6, -2] }
              R: { coords: [2.23606797749979, 0] }
          references:
              - { ref: $rn, value: 2.23606797749979 }
    - do: drag
      name: C
      to: [8, -5]
      expect:
          renders:
              c: { center: [8, -5], radius: 2.23606797749979 }
              g2.e: { center: [8, -5], radius: 2.23606797749979 }
              g3.e: { center: [8, -5], radius: 2.23606797749979 }
              A: { coords: [6, -4] }
              B: { coords: [10, -6] }
              C: { coords: [8, -5] }
              R: { coords: [2.23606797749979, 0] }
          references:
              - { ref: $rn, value: 2.23606797749979 }
    - do: drag
      name: R
      to: [1.118033988749895, 0]
      expect:
          renders:
              c: { center: [8, -5], radius: 1.118033988749895 }
              g2.e: { center: [8, -5], radius: 1.118033988749895 }
              g3.e: { center: [8, -5], radius: 1.118033988749895 }
              A: { coords: [7, -4.5] }
              B: { coords: [9, -5.5] }
              C: { coords: [8, -5] }
              R: { coords: [1.118033988749895, 0] }
          references:
              - { ref: $rn, value: 1.118033988749895 }
    - do: drag
      name: g2.e
      to: [9, -4]
      expect:
          renders:
              c: { center: [9, -4], radius: 1.118033988749895 }
              g2.e: { center: [9, -4], radius: 1.118033988749895 }
              g3.e: { center: [9, -4], radius: 1.118033988749895 }
              A: { coords: [8, -3.5] }
              B: { coords: [10, -4.5] }
              C: { coords: [9, -4] }
              R: { coords: [1.118033988749895, 0] }
          references:
              - { ref: $rn, value: 1.118033988749895 }
    - do: drag
      name: g3.e
      to: [6, 1]
      expect:
          renders:
              c: { center: [6, 1], radius: 1.118033988749895 }
              g2.e: { center: [6, 1], radius: 1.118033988749895 }
              g3.e: { center: [6, 1], radius: 1.118033988749895 }
              A: { coords: [5, 1.5] }
              B: { coords: [7, 0.5] }
              C: { coords: [6, 1] }
              R: { coords: [1.118033988749895, 0] }
          references:
              - { ref: $rn, value: 1.118033988749895 }
```

```yaml case
name: a center from a point constrained to a grid, with a through point, landing where the grid puts the center
principle: [REFERENCES-1.4, circle.properties, point.constraints]
doenetML: |
    <graph><point name="P">(3,4)<constrainToGrid dx="3" dy="2"/></point><point name="T">(5,6)</point><circle name="c" center="$P" through="$T"/></graph>
    <graph><point name="C" extend="$c.center"/><point name="R" x="$c.radius" y="0"/></graph>
    <math name="rn" extend="$c.radius"/>
    <graph name="g2"><circle name="e" extend="$c"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        c: { center: [3, 4], radius: 2.8284271247461903 }
        g2.e: { center: [3, 4], radius: 2.8284271247461903 }
        g3.e: { center: [3, 4], radius: 2.8284271247461903 }
        P: { coords: [3, 4] }
        T: { coords: [5, 6] }
        C: { coords: [3, 4] }
        R: { coords: [2.8284271247461903, 0] }
    references:
        - { ref: $rn, value: 2.8284271247461903 }
steps:
    - do: drag
      name: c
      to: [1, -2]
      expect:
          renders:
              c: { center: [0, -2], radius: 2.8284271247461903 }
              g2.e: { center: [0, -2], radius: 2.8284271247461903 }
              g3.e: { center: [0, -2], radius: 2.8284271247461903 }
              P: { coords: [0, -2] }
              T: { coords: [2, 0] }
              C: { coords: [0, -2] }
              R: { coords: [2.8284271247461903, 0] }
          references:
              - { ref: $rn, value: 2.8284271247461903 }
    - do: drag
      name: P
      to: [-5, 5]
      expect:
          renders:
              c: { center: [-6, 6], radius: 10 }
              g2.e: { center: [-6, 6], radius: 10 }
              g3.e: { center: [-6, 6], radius: 10 }
              P: { coords: [-6, 6] }
              T: { coords: [2, 0] }
              C: { coords: [-6, 6] }
              R: { coords: [10, 0] }
          references:
              - { ref: $rn, value: 10 }
    - do: drag
      name: C
      to: [1, -1]
      expect:
          renders:
              c: { center: [0, 0], radius: 2 }
              g2.e: { center: [0, 0], radius: 2 }
              g3.e: { center: [0, 0], radius: 2 }
              P: { coords: [0, 0] }
              T: { coords: [2, 0] }
              C: { coords: [0, 0] }
              R: { coords: [2, 0] }
          references:
              - { ref: $rn, value: 2 }
    - do: drag
      name: T
      to: [-4, 3]
      expect:
          renders:
              c: { center: [0, 0], radius: 5 }
              g2.e: { center: [0, 0], radius: 5 }
              g3.e: { center: [0, 0], radius: 5 }
              P: { coords: [0, 0] }
              T: { coords: [-4, 3] }
              C: { coords: [0, 0] }
              R: { coords: [5, 0] }
          references:
              - { ref: $rn, value: 5 }
    - do: drag
      name: R
      to: [1.25, 0]
      expect:
          renders:
              c: { center: [0, 0], radius: 1.25 }
              g2.e: { center: [0, 0], radius: 1.25 }
              g3.e: { center: [0, 0], radius: 1.25 }
              P: { coords: [0, 0] }
              T: { coords: [-1, 0.75] }
              C: { coords: [0, 0] }
              R: { coords: [1.25, 0] }
          references:
              - { ref: $rn, value: 1.25 }
    - do: drag
      name: g2.e
      to: [4, -1]
      expect:
          renders:
              c: { center: [3, 0], radius: 1.25 }
              g2.e: { center: [3, 0], radius: 1.25 }
              g3.e: { center: [3, 0], radius: 1.25 }
              P: { coords: [3, 0] }
              T: { coords: [2, 0.75] }
              C: { coords: [3, 0] }
              R: { coords: [1.25, 0] }
          references:
              - { ref: $rn, value: 1.25 }
    - do: drag
      name: g3.e
      to: [-2, 4]
      expect:
          renders:
              c: { center: [-3, 4], radius: 1.25 }
              g2.e: { center: [-3, 4], radius: 1.25 }
              g3.e: { center: [-3, 4], radius: 1.25 }
              P: { coords: [-3, 4] }
              T: { coords: [-4, 4.75] }
              C: { coords: [-3, 4] }
              R: { coords: [1.25, 0] }
          references:
              - { ref: $rn, value: 1.25 }
```

```yaml case
name: a through point constrained to a grid, landing where the grid puts it, also when a radius is written
principle: [REFERENCES-1.4, circle.properties, point.constraints]
doenetML: |
    <graph><point name="P">(3,4)</point><point name="T">(5,7)<constrainToGrid dx="3" dy="2"/></point><circle name="c" center="$P" through="$T"/></graph>
    <graph><point name="C" extend="$c.center"/><point name="R" x="$c.radius" y="0"/></graph>
    <math name="rn" extend="$c.radius"/>
    <graph name="g2"><circle name="e" extend="$c"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        c: { center: [3, 4], radius: 5 }
        g2.e: { center: [3, 4], radius: 5 }
        g3.e: { center: [3, 4], radius: 5 }
        P: { coords: [3, 4] }
        T: { coords: [6, 8] }
        C: { coords: [3, 4] }
        R: { coords: [5, 0] }
    references:
        - { ref: $rn, value: 5 }
steps:
    - do: drag
      name: c
      to: [1, -2]
      expect:
          renders:
              c: { center: [0, -2], radius: 5 }
              g2.e: { center: [0, -2], radius: 5 }
              g3.e: { center: [0, -2], radius: 5 }
              P: { coords: [0, -2] }
              T: { coords: [3, 2] }
              C: { coords: [0, -2] }
              R: { coords: [5, 0] }
          references:
              - { ref: $rn, value: 5 }
    - do: drag
      name: P
      to: [-5, 5]
      expect:
          renders:
              c: { center: [-5, 5], radius: 8.54400374531753 }
              g2.e: { center: [-5, 5], radius: 8.54400374531753 }
              g3.e: { center: [-5, 5], radius: 8.54400374531753 }
              P: { coords: [-5, 5] }
              T: { coords: [3, 2] }
              C: { coords: [-5, 5] }
              R: { coords: [8.54400374531753, 0] }
          references:
              - { ref: $rn, value: 8.54400374531753 }
    - do: drag
      name: C
      to: [1, -1]
      expect:
          renders:
              c: { center: [1, -1], radius: 3.605551275463989 }
              g2.e: { center: [1, -1], radius: 3.605551275463989 }
              g3.e: { center: [1, -1], radius: 3.605551275463989 }
              P: { coords: [1, -1] }
              T: { coords: [3, 2] }
              C: { coords: [1, -1] }
              R: { coords: [3.605551275463989, 0] }
          references:
              - { ref: $rn, value: 3.605551275463989 }
    - do: drag
      name: T
      to: [-4, 3]
      expect:
          renders:
              c: { center: [1, -1], radius: 6.4031242374328485 }
              g2.e: { center: [1, -1], radius: 6.4031242374328485 }
              g3.e: { center: [1, -1], radius: 6.4031242374328485 }
              P: { coords: [1, -1] }
              T: { coords: [-3, 4] }
              C: { coords: [1, -1] }
              R: { coords: [6.4031242374328485, 0] }
          references:
              - { ref: $rn, value: 6.4031242374328485 }
    - do: drag
      name: R
      to: [1.6007810593582121, 0]
      expect:
          renders:
              c: { center: [1, -1], radius: 1.4142135623730951 }
              g2.e: { center: [1, -1], radius: 1.4142135623730951 }
              g3.e: { center: [1, -1], radius: 1.4142135623730951 }
              P: { coords: [1, -1] }
              T: { coords: [0, 0] }
              C: { coords: [1, -1] }
              R: { coords: [1.4142135623730951, 0] }
          references:
              - { ref: $rn, value: 1.4142135623730951 }
    - do: drag
      name: g2.e
      to: [5, -2]
      expect:
          renders:
              c: { center: [4, -1], radius: 1.4142135623730951 }
              g2.e: { center: [4, -1], radius: 1.4142135623730951 }
              g3.e: { center: [4, -1], radius: 1.4142135623730951 }
              P: { coords: [4, -1] }
              T: { coords: [3, 0] }
              C: { coords: [4, -1] }
              R: { coords: [1.4142135623730951, 0] }
          references:
              - { ref: $rn, value: 1.4142135623730951 }
    - do: drag
      name: g3.e
      to: [-1, 3]
      expect:
          renders:
              c: { center: [-2, 3], radius: 1.4142135623730951 }
              g2.e: { center: [-2, 3], radius: 1.4142135623730951 }
              g3.e: { center: [-2, 3], radius: 1.4142135623730951 }
              P: { coords: [-2, 3] }
              T: { coords: [-3, 4] }
              C: { coords: [-2, 3] }
              R: { coords: [1.4142135623730951, 0] }
          references:
              - { ref: $rn, value: 1.4142135623730951 }
```

```yaml case
name: two through points, one constrained to a grid, dragged whole and through the extends
principle: [REFERENCES-1.4, circle.through, circle.properties]
doenetML: |
    <graph><point name="A">(2,-3)<constrainToGrid dx="3" dy="2"/></point><point name="B">(3,4)</point><circle name="c" through="$A $B"/></graph>
    <graph><point name="C" extend="$c.center"/><point name="R" x="$c.radius" y="0"/></graph>
    <math name="rn" extend="$c.radius"/>
    <graph name="g2"><circle name="e" extend="$c"/></graph>
    <graph name="g3" extend="$g2"/>
expect:
    renders:
        c: { center: [3, 1], radius: 3 }
        g2.e: { center: [3, 1], radius: 3 }
        g3.e: { center: [3, 1], radius: 3 }
        A: { coords: [3, -2] }
        B: { coords: [3, 4] }
        C: { coords: [3, 1] }
        R: { coords: [3, 0] }
    references:
        - { ref: $rn, value: 3 }
steps:
    - do: drag
      name: c
      to: [0, -5]
      expect:
          renders:
              c: { center: [0, -5], radius: 3 }
              g2.e: { center: [0, -5], radius: 3 }
              g3.e: { center: [0, -5], radius: 3 }
              A: { coords: [0, -8] }
              B: { coords: [0, -2] }
              C: { coords: [0, -5] }
              R: { coords: [3, 0] }
          references:
              - { ref: $rn, value: 3 }
    - do: drag
      name: A
      to: [4, -1]
      expect:
          renders:
              c: { center: [1.5, -1], radius: 1.8027756377319946 }
              g2.e: { center: [1.5, -1], radius: 1.8027756377319946 }
              g3.e: { center: [1.5, -1], radius: 1.8027756377319946 }
              A: { coords: [3, 0] }
              B: { coords: [0, -2] }
              C: { coords: [1.5, -1] }
              R: { coords: [1.8027756377319946, 0] }
          references:
              - { ref: $rn, value: 1.8027756377319946 }
    - do: drag
      name: B
      to: [8, -3]
      expect:
          renders:
              c: { center: [5.5, -1.5], radius: 2.9154759474226504 }
              g2.e: { center: [5.5, -1.5], radius: 2.9154759474226504 }
              g3.e: { center: [5.5, -1.5], radius: 2.9154759474226504 }
              A: { coords: [3, 0] }
              B: { coords: [8, -3] }
              C: { coords: [5.5, -1.5] }
              R: { coords: [2.9154759474226504, 0] }
          references:
              - { ref: $rn, value: 2.9154759474226504 }
    - do: drag
      name: c
      to: [-2.5, 3.5]
      expect:
          renders:
              c: { center: [-3.5, 4.5], radius: 2.9154759474226504 }
              g2.e: { center: [-3.5, 4.5], radius: 2.9154759474226504 }
              g3.e: { center: [-3.5, 4.5], radius: 2.9154759474226504 }
              A: { coords: [-6, 6] }
              B: { coords: [-1, 3] }
              C: { coords: [-3.5, 4.5] }
              R: { coords: [2.9154759474226504, 0] }
          references:
              - { ref: $rn, value: 2.9154759474226504 }
    - do: drag
      name: g3.e
      to: [-6.5, 7.5]
      expect:
          renders:
              c: { center: [-6.5, 8.5], radius: 2.9154759474226504 }
              g2.e: { center: [-6.5, 8.5], radius: 2.9154759474226504 }
              g3.e: { center: [-6.5, 8.5], radius: 2.9154759474226504 }
              A: { coords: [-9, 10] }
              B: { coords: [-4, 7] }
              C: { coords: [-6.5, 8.5] }
              R: { coords: [2.9154759474226504, 0] }
          references:
              - { ref: $rn, value: 2.9154759474226504 }
    - do: drag
      name: C
      to: [-5.5, 7]
      expect:
          renders:
              c: { center: [-6.5, 6.5], radius: 2.9154759474226504 }
              g2.e: { center: [-6.5, 6.5], radius: 2.9154759474226504 }
              g3.e: { center: [-6.5, 6.5], radius: 2.9154759474226504 }
              A: { coords: [-9, 8] }
              B: { coords: [-4, 5] }
              C: { coords: [-6.5, 6.5] }
              R: { coords: [2.9154759474226504, 0] }
          references:
              - { ref: $rn, value: 2.9154759474226504 }
expectedFailures:
    js:
        ref: "#375"
        reason: "a center written moves the free point the whole amount and snaps the constrained one, so the circle changes size"
        fails:
            - "after step 6 (drag): renders c: center"
            - "after step 6 (drag): renders c: radius"
            - "after step 6 (drag): renders g2.e: center"
            - "after step 6 (drag): renders g2.e: radius"
            - "after step 6 (drag): renders g3.e: center"
            - "after step 6 (drag): renders g3.e: radius"
            - "after step 6 (drag): renders B: coords"
            - "after step 6 (drag): renders C: coords"
            - "after step 6 (drag): renders R: coords"
            - "after step 6 (drag): $rn is"
```

```yaml case
name: three through points, one constrained to a grid, dragged whole and through the extends
principle: [REFERENCES-1.4, circle.through, circle.properties]
doenetML: |
    <graph><point name="A">(2,-3)</point><point name="B">(3,4)<constrainToGrid dx="3" dy="2"/></point><point name="D">(-3,4)</point><circle name="c" through="$A $B $D"/></graph>
    <graph><point name="C" extend="$c.center"/></graph>
    <math name="rn" extend="$c.radius"/>
    <graph name="g2"><circle name="e" extend="$c"/></graph>
    <graph name="g3" extend="$g2"/>
    <math name="dm" extend="$c.diameter"/>
expect:
    renders:
        c: { center: [0, 0.8571428571428571], radius: 4.344830378784443 }
        g2.e: { center: [0, 0.8571428571428571], radius: 4.344830378784443 }
        g3.e: { center: [0, 0.8571428571428571], radius: 4.344830378784443 }
        A: { coords: [2, -3] }
        B: { coords: [3, 4] }
        D: { coords: [-3, 4] }
        C: { coords: [0, 0.8571428571428571] }
    references:
        - { ref: $rn, value: 4.344830378784443 }
        - { ref: $dm, value: 8.689660757568886 }
steps:
    - do: drag
      name: c
      to: [5, 3.857142857142857]
      expect:
          renders:
              c: { center: [6, 4.857142857142857], radius: 4.344830378784443 }
              g2.e: { center: [6, 4.857142857142857], radius: 4.344830378784443 }
              g3.e: { center: [6, 4.857142857142857], radius: 4.344830378784443 }
              A: { coords: [8, 1] }
              B: { coords: [9, 8] }
              D: { coords: [3, 8] }
              C: { coords: [6, 4.857142857142857] }
          references:
              - { ref: $rn, value: 4.344830378784443 }
              - { ref: $dm, value: 8.689660757568886 }
    - do: drag
      name: g2.e
      to: [1, 2.6571428571428566]
      expect:
          renders:
              c: { center: [0, 2.8571428571428568], radius: 4.344830378784443 }
              g2.e: { center: [0, 2.8571428571428568], radius: 4.344830378784443 }
              g3.e: { center: [0, 2.8571428571428568], radius: 4.344830378784443 }
              A: { coords: [2, -1] }
              B: { coords: [3, 6] }
              D: { coords: [-3, 6] }
              C: { coords: [0, 2.8571428571428568] }
          references:
              - { ref: $rn, value: 4.344830378784443 }
              - { ref: $dm, value: 8.689660757568886 }
    - do: drag
      name: c
      to: [7, -0.14285714284714324]
      expect:
          renders:
              c: { center: [6, 0.8571428571428568], radius: 4.344830378784443 }
              g2.e: { center: [6, 0.8571428571428568], radius: 4.344830378784443 }
              g3.e: { center: [6, 0.8571428571428568], radius: 4.344830378784443 }
              A: { coords: [8, -3] }
              B: { coords: [9, 4] }
              D: { coords: [3, 4] }
              C: { coords: [6, 0.8571428571428568] }
          references:
              - { ref: $rn, value: 4.344830378784443 }
              - { ref: $dm, value: 8.689660757568886 }
    - do: drag
      name: C
      to: [8.6, 2.6]
      expect:
          renders:
              c: { center: [9, 2.857142857142857], radius: 4.344830378784443 }
              g2.e: { center: [9, 2.857142857142857], radius: 4.344830378784443 }
              g3.e: { center: [9, 2.857142857142857], radius: 4.344830378784443 }
              A: { coords: [11, -1] }
              B: { coords: [12, 6] }
              D: { coords: [6, 6] }
              C: { coords: [9, 2.857142857142857] }
          references:
              - { ref: $rn, value: 4.344830378784443 }
              - { ref: $dm, value: 8.689660757568886 }
expectedFailures:
    js:
        ref: "#375"
        reason: "a center written moves the free points the whole amount and snaps the constrained one, so the circle changes size"
        fails:
            - "after step 4 (drag): renders c: center"
            - "after step 4 (drag): renders c: radius"
            - "after step 4 (drag): renders g2.e: center"
            - "after step 4 (drag): renders g2.e: radius"
            - "after step 4 (drag): renders g3.e: center"
            - "after step 4 (drag): renders g3.e: radius"
            - "after step 4 (drag): renders A: coords"
            - "after step 4 (drag): renders D: coords"
            - "after step 4 (drag): renders C: coords"
            - "after step 4 (drag): $rn is"
            - "after step 4 (drag): $dm is"
```

```yaml case
name: three through points, two constrained to one grid, dragged whole and through the extends
principle: [REFERENCES-1.4, circle.through]
doenetML: |
    <graph><point name="A">(2,-3)</point><point name="B">(3,4)<constrainToGrid dx="3" dy="2"/></point><point name="D">(-3,4)<constrainToGrid dx="3" dy="2"/></point><circle name="c" through="$A $B $D"/></graph>
    <graph><point name="C" extend="$c.center"/></graph>
    <math name="rn" extend="$c.radius"/>
    <graph name="g2"><circle name="e" extend="$c"/></graph>
    <graph name="g3" extend="$g2"/>
    <math name="dm" extend="$c.diameter"/>
expect:
    diagnostics: [{ level: info, marks: 'through="$A $B $D"' }]
    renders:
        c: { center: [0, 0.8571428571428571], radius: 4.344830378784443 }
        g2.e: { center: [0, 0.8571428571428571], radius: 4.344830378784443 }
        g3.e: { center: [0, 0.8571428571428571], radius: 4.344830378784443 }
        A: { coords: [2, -3] }
        B: { coords: [3, 4] }
        D: { coords: [-3, 4] }
        C: { coords: [0, 0.8571428571428571] }
    references:
        - { ref: $rn, value: 4.344830378784443 }
        - { ref: $dm, value: 8.689660757568886 }
steps:
    - do: drag
      name: c
      to: [5, 3.857142857142857]
      expect:
          renders:
              c: { center: [6, 4.857142857142857], radius: 4.344830378784443 }
              g2.e: { center: [6, 4.857142857142857], radius: 4.344830378784443 }
              g3.e: { center: [6, 4.857142857142857], radius: 4.344830378784443 }
              A: { coords: [8, 1] }
              B: { coords: [9, 8] }
              D: { coords: [3, 8] }
              C: { coords: [6, 4.857142857142857] }
          references:
              - { ref: $rn, value: 4.344830378784443 }
              - { ref: $dm, value: 8.689660757568886 }
    - do: drag
      name: g2.e
      to: [1.0999999999999996, 2.6571428571428566]
      expect:
          renders:
              c: { center: [0, 2.8571428571428568], radius: 4.344830378784443 }
              g2.e: { center: [0, 2.8571428571428568], radius: 4.344830378784443 }
              g3.e: { center: [0, 2.8571428571428568], radius: 4.344830378784443 }
              A: { coords: [2, -1] }
              B: { coords: [3, 6] }
              D: { coords: [-3, 6] }
              C: { coords: [0, 2.8571428571428568] }
          references:
              - { ref: $rn, value: 4.344830378784443 }
              - { ref: $dm, value: 8.689660757568886 }
    - do: drag
      name: g3.e
      to: [7.1, -0.04285714285714315]
      expect:
          renders:
              c: { center: [6, 0.8571428571428568], radius: 4.344830378784443 }
              g2.e: { center: [6, 0.8571428571428568], radius: 4.344830378784443 }
              g3.e: { center: [6, 0.8571428571428568], radius: 4.344830378784443 }
              A: { coords: [8, -3] }
              B: { coords: [9, 4] }
              D: { coords: [3, 4] }
              C: { coords: [6, 0.8571428571428568] }
          references:
              - { ref: $rn, value: 4.344830378784443 }
              - { ref: $dm, value: 8.689660757568886 }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "through=\"$A $B $D\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "through=\"$A $B $D\""'
```

```yaml case
name: a point constrained to a circle stays on it as the circle moves and shrinks, also through the graph's extend
principle: [point.constraints, REFERENCES-1.4]
doenetML: |
    <math hide name="pX">$X.x</math>
    <graph><point name="X">(3,0)</point><point name="O">(0,0)</point></graph>
    <graph name="g1">
      <circle name="c" radius="$pX" center="$O"/>
      <point name="P" x="0" y="-6"><constrainTo>$c</constrainTo></point>
    </graph>
    <graph name="g2" extend="$g1"/>
    <graph><point name="C" extend="$c.center"/></graph>
    <math name="rn" extend="$c.radius"/>
expect:
    renders:
        P: { coords: [0, -3] }
        g2.P: { coords: [0, -3] }
        g2.c: { center: [0, 0], radius: 3 }
        C: { coords: [0, 0] }
    references:
        - { ref: $rn, value: 3 }
    diagnostics:
        - { level: info, marks: 'radius="$pX"' }
steps:
    - do: drag
      name: O
      to: [0, 2]
      expect:
          renders:
              P: { coords: [0, -1] }
              g2.P: { coords: [0, -1] }
              g2.c: { center: [0, 2], radius: 3 }
              C: { coords: [0, 2] }
          references:
              - { ref: $rn, value: 3 }
    - do: drag
      name: X
      to: [1, 0]
      expect:
          renders:
              P: { coords: [0, 1] }
              c: { center: [0, 2], radius: 1 }
              g2.c: { center: [0, 2], radius: 1 }
              C: { coords: [0, 2] }
          references:
              - { ref: $rn, value: 1 }
    - do: drag
      name: P
      to: [5, 2]
      expect:
          renders:
              P: { coords: [1, 2] }
              g2.P: { coords: [1, 2] }
              C: { coords: [0, 2] }
          references:
              - { ref: $rn, value: 1 }
    - do: drag
      name: g2.c
      to: [-3, 2]
      expect:
          renders:
              c: { center: [-3, 2], radius: 1 }
              O: { coords: [-3, 2] }
              P: { coords: [-2, 2] }
              g2.P: { coords: [-2, 2] }
              C: { coords: [-3, 2] }
          references:
              - { ref: $rn, value: 1 }
    - do: drag
      name: g2.P
      to: [-3, 8]
      expect:
          renders:
              P: { coords: [-3, 3] }
              g2.P: { coords: [-3, 3] }
              C: { coords: [-3, 2] }
          references:
              - { ref: $rn, value: 1 }
expectedFailures:
    js:
        ref: "#5486"
        reason: "no info at load where a reader could make the radius negative"
        fails:
            - 'no info at "radius=\"$pX\""'
    cells:
        ref: "#5486"
        reason: "no info at load where a reader could make the radius negative"
        fails:
            - 'no info at "radius=\"$pX\""'
```

```yaml case
name: a point constrained to a filled circle's interior stays inside it as the circle moves and shrinks, also through the graph's extend
principle: [point.constraints, REFERENCES-1.4]
doenetML: |
    <math hide name="pX">$X.x</math>
    <graph><point name="X">(3,0)</point><point name="O">(0,0)</point></graph>
    <graph name="g1">
      <circle name="c" radius="$pX" center="$O" filled/>
      <point name="P" x="0" y="-6"><constrainToInterior>$c</constrainToInterior></point>
    </graph>
    <graph name="g2" extend="$g1"/>
    <graph><point name="C" extend="$c.center"/></graph>
    <math name="rn" extend="$c.radius"/>
expect:
    renders:
        P: { coords: [0, -3] }
        g2.P: { coords: [0, -3] }
        C: { coords: [0, 0] }
    references:
        - { ref: $rn, value: 3 }
    diagnostics:
        - { level: info, marks: 'radius="$pX"' }
steps:
    - do: drag
      name: O
      to: [0, 2]
      expect:
          renders:
              P: { coords: [0, -1] }
              C: { coords: [0, 2] }
          references:
              - { ref: $rn, value: 3 }
    - do: drag
      name: P
      to: [0, 1]
      expect:
          renders:
              P: { coords: [0, 1] }
              C: { coords: [0, 2] }
          references:
              - { ref: $rn, value: 3 }
    - do: drag
      name: O
      to: [0, -1]
      expect:
          renders:
              P: { coords: [0, 1] }
              C: { coords: [0, -1] }
          references:
              - { ref: $rn, value: 3 }
    - do: drag
      name: O
      to: [5, 1]
      expect:
          renders:
              P: { coords: [2, 1] }
              C: { coords: [5, 1] }
          references:
              - { ref: $rn, value: 3 }
    - do: drag
      name: X
      to: [1, 0]
      expect:
          renders:
              c: { center: [5, 1], radius: 1 }
              P: { coords: [4, 1] }
              C: { coords: [5, 1] }
          references:
              - { ref: $rn, value: 1 }
    - do: drag
      name: P
      to: [5.3, 1.5]
      expect:
          renders:
              P: { coords: [5.3, 1.5] }
              C: { coords: [5, 1] }
          references:
              - { ref: $rn, value: 1 }
    - do: drag
      name: P
      to: [-9, 1]
      expect:
          renders:
              P: { coords: [4, 1] }
              C: { coords: [5, 1] }
          references:
              - { ref: $rn, value: 1 }
    - do: drag
      name: g2.c
      to: [-3, 1]
      expect:
          renders:
              c: { center: [-3, 1], radius: 1 }
              P: { coords: [-2, 1] }
              g2.P: { coords: [-2, 1] }
              C: { coords: [-3, 1] }
          references:
              - { ref: $rn, value: 1 }
    - do: drag
      name: g2.P
      to: [-9, 1]
      expect:
          renders:
              P: { coords: [-4, 1] }
              g2.P: { coords: [-4, 1] }
              C: { coords: [-3, 1] }
          references:
              - { ref: $rn, value: 1 }
    - do: drag
      name: g2.P
      to: [-2.8, 1.2]
      expect:
          renders:
              P: { coords: [-2.8, 1.2] }
              g2.P: { coords: [-2.8, 1.2] }
              C: { coords: [-3, 1] }
          references:
              - { ref: $rn, value: 1 }
expectedFailures:
    js:
        ref: "#5486"
        reason: "no info at load where a reader could make the radius negative"
        fails:
            - 'no info at "radius=\"$pX\""'
    cells:
        ref: "#5486"
        reason: "no info at load where a reader could make the radius negative"
        fails:
            - 'no info at "radius=\"$pX\""'
```

```yaml case
name: a point written from the center's coordinates, swapped, moves the circle, and the circle moves it
principle: [INTERACTION-1.2, PROPERTIES-1.2]
doenetML: |
    <graph>
      <circle name="c"/>
      <point name="P">($c.center.y, $c.center.x)</point>
      <point name="C" extend="$c.center"/>
    </graph>
expect:
    renders:
        c: { center: [0, 0], radius: 1 }
        P: { coords: [0, 0] }
steps:
    - do: drag
      name: c
      to: [-7, 2]
      expect:
          renders:
              c: { center: [-7, 2], radius: 1 }
              P: { coords: [2, -7] }
              C: { coords: [-7, 2] }
    - do: drag
      name: P
      to: [-3, -5]
      expect:
          renders:
              c: { center: [-5, -3], radius: 1 }
              P: { coords: [-3, -5] }
              C: { coords: [-5, -3] }
    - do: drag
      name: C
      to: [1, -4]
      expect:
          renders:
              c: { center: [1, -4], radius: 1 }
              P: { coords: [-4, 1] }
              C: { coords: [1, -4] }
```

```yaml case
name: a circle whose center and through point read one value, dragged by its center, writes the center first
principle: INTERACTION-2.4
doenetML: |
    <number name="x">1</number><graph><circle name="c" center="($x,0)" through="($x,2)"/></graph>
expect: { renders: { c: { center: [1, 0], radius: 2 } } }
steps:
    - { do: drag, name: c, to: [4, 3], expect: { renders: { c: { center: [4, 3], radius: 2 } }, references: [{ ref: $x, value: 4 }] } }
```

```yaml case
principle: [INTERACTION-1.4, NAMES-1.7]
name: a whole circle whose through point and radius read each other, or whose center and through point do, deforms, the center's write first
doenetML: |
    <graph>
      <circle name="a" radius="2" through="(1,2$a.radius)"/>
      <circle name="b" through="(1,2$b.radius)"/>
      <circle name="c" radius="$c.throughPoints[1].y/2" through="(1,4)"/>
      <circle name="d" center="($d.throughPoints[1].x,$d.throughPoints[1].y/2)" through="(1,4)"/><point name="D" extend="$d.center"/>
      <circle name="e" center="(1,2)" through="($e.center.x,2$e.center.y)"/>
    </graph>
expect:
    renders:
        a: { center: [1, 2], radius: 2 }
        b: { center: [1, 1], radius: 1 }
        c: { center: [1, 2], radius: 2 }
        d: { center: [1, 2], radius: 2 }
        e: { center: [1, 2], radius: 2 }
    diagnostics:
        - { level: info, marks: 'radius="$c.throughPoints[1].y/2"' }
steps:
    # the through point moves by the drag, and the radius it is written from follows
    - { do: drag, name: a, to: [3, 5], expect: { renders: { a: { center: [3, 3.5], radius: 3.5 } } } }
    - { do: drag, name: b, to: [3, 5], expect: { renders: { b: { center: [3, 3], radius: 3 } } } }
    - { do: drag, name: c, to: [3, 5], expect: { renders: { c: { center: [3, 3.5], radius: 3.5 } } } }
    - { do: drag, name: d, to: [3, 5], expect: { renders: { d: { center: [3, 5], radius: 5 } } } }
    - { do: drag, name: D, to: [2, 3], expect: { renders: { d: { center: [2, 3], radius: 3 } } } }
    - { do: drag, name: e, to: [3, 5], expect: { renders: { e: { center: [3, 5], radius: 5 } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "radius=\"$c.throughPoints[1].y/2\""'
    cells:
        ref: "#5774, #5180"
        reason: "the whole circle doesn't move, with a warning at three of them, and no info at load where a reader could cause it"
        fails:
            - 'no info at "radius=\"$c.throughPoints[1].y/2\""'
            - 'unexpected warning cells-request-reaches-its-source-twice at "<circle name=\"a\" radius=\"2\" through=\"(1,2$a.radius)\"/>"'
            - 'unexpected warning cells-request-reaches-its-source-twice at "<circle name=\"b\" through=\"(1,2$b.radius)\"/>"'
            - 'unexpected warning cells-request-reaches-its-source-twice at "<circle name=\"c\" radius=\"$c.throughPoints[1].y/2\" through=\"(1,4)\"/>"'
            - "after step 1 (drag): renders a: center"
            - "after step 1 (drag): renders a: radius"
            - "after step 2 (drag): renders b: center"
            - "after step 2 (drag): renders b: radius"
            - "after step 3 (drag): renders c: center"
            - "after step 3 (drag): renders c: radius"
            - "after step 4 (drag): renders d: center"
            - "after step 4 (drag): renders d: radius"
            - "after step 6 (drag): renders e: center"
            - "after step 6 (drag): renders e: radius"
```

```yaml case
principle: [INTERACTION-1.2, circle.properties]
name: a circle through a triangle's vertices moves the triangle, dragged, through its center or one coordinate of it, and scales it by its radius
doenetML: |
    <graph>
      <triangle name="t" vertices="(0,0) (6,0) (0,8)"/><circle name="c" through="$t.vertices"/>
      <point name="C" extend="$c.center"/><point name="X">($c.center.x,<number fixed>0</number>)</point>
    </graph>
    <mathInput name="r" bindValueTo="$c.radius"/>
expect:
    renders: { c: { center: [3, 4], radius: 5 }, X: { coords: [3, 0] } }
steps:
    - { do: drag, name: c, to: [4, 5], expect: { renders: { t: { vertices: [[1, 1], [7, 1], [1, 9]] }, c: { center: [4, 5], radius: 5 } } } }
    - { do: drag, name: C, to: [3, 4], expect: { renders: { t: { vertices: [[0, 0], [6, 0], [0, 8]] } } } }
    - { do: drag, name: X, to: [5, 0], expect: { renders: { t: { vertices: [[2, 0], [8, 0], [2, 8]] }, c: { center: [5, 4], radius: 5 } } } }
    - { do: typeMath, name: r, value: "10", expect: { renders: { t: { vertices: [[-1, -4], [11, -4], [-1, 12]] }, c: { center: [5, 4], radius: 10 } } } }
    - { do: drag, name: t, part: 1, to: [11, 12], expect: { renders: { c: { center: [5, 4], radius: 10 } } } }
```

```yaml case
# Each coordinate runs backward on its own (INTERACTION-1.3): the radius scales the circle about the
# center it has when the drag is made (circle.properties), and the center goes where the drag asks.
principle: [INTERACTION-1.3, INTERACTION-1.2, circle.properties]
name: a point written from the center's y and the radius, dragged, writes both, the radius from the center the circle had
doenetML: |
    <graph>
      <point name="A">(3,0)</point><point name="B">(-1,3)</point><circle name="c" center="$A" through="$B"/>
      <point name="P">($c.center.y,$c.radius)</point>
    </graph>
expect:
    renders: { c: { center: [3, 0], radius: 5 }, P: { coords: [0, 5] } }
steps:
    - { do: drag, name: P, to: [2, 10], expect: { renders: { A: { coords: [3, 2] }, B: { coords: [-5, 6] }, c: { center: [3, 2], radius: 8.94427190999916 } } } }
    - { do: drag, name: P, to: [2, 5], expect: { renders: { A: { coords: [3, 2] }, c: { center: [3, 2], radius: 5 } } } }
```

```yaml case
principle: [INTERACTION-1.4, circle.degenerate]
name: a circle through points on two different grids, dragged whole to where both land by one move, moves whole by it
doenetML: |
    <graph>
      <point name="A">(3,-2)<constrainToGrid dx="3" dy="2"/></point><point name="B">(4,4)<constrainToGrid dx="2" dy="2"/></point>
      <point name="C">(-3,4)</point><circle name="c" through="$A $B $C"/>
    </graph>
expect:
    renders: { c: { center: [0.5, 1.5], radius: 4.301162633521313 } }
    # on their grids, A and B can be put exactly in a line with C
    diagnostics: [{ level: info, marks: 'through="$A $B $C"' }]
steps:
    # A is dropped at (9.4, 1.6) and B at (10.4, 7.6): each lands (6, 4) from where it was
    - { do: drag, name: c, to: [6.9, 5.1], expect: { renders: { A: { coords: [9, 2] }, B: { coords: [10, 8] }, C: { coords: [3, 8] }, c: { center: [6.5, 5.5], radius: 4.301162633521313 } } } }
expectedFailures:
    js:
        ref: "#3949, #4168"
        reason: "no info at load where a reader could put the points in a line"
        fails:
            - 'no info at "through=\"$A $B $C\""'
    cells:
        ref: "#4168, #5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "through=\"$A $B $C\""'
```
