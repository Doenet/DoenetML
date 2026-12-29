# `<intersection>`

What an `<intersection>` does: the points where two objects of a graph meet, how they follow the
objects, and what it does with anything but two objects it can use. This is a tag spec
([README](README.md)): each statement has an id from what it says, `intersection.points`, and under
it the cases that check it, run on the JavaScript core and the cells core.

What an intersection shares with other tags is stated by the principles; a statement here names the
principle:

- its points are entries, read by an index (`$i[2]`, `$i[2].x`, NAMES-1.3), and a bare
  reference to it is all of them (REFERENCES-1.3);
- an extend of it is the same points, a copy the points worked out again from what it is written
  from (REFERENCES-1.2, COPIES-1.1), each in a style of its own when it writes one
  (INHERITANCE-1.11);
- `hide` hides them (INHERITANCE-1.12);
- a reload keeps where a reader left the objects, and so the points (SAVING-2.1).

Not stated here: lines whose points have three coordinates, which the JavaScript core gives no point
and the cells core the point of their first two coordinates; a side of a polygon or a polyline that
shares only an end with a segment or a side along the same line; and a `<ray>` or a curve, which it
doesn't take yet (#463, #445).

## The points

### intersection.points: the points where two objects meet

**Statement.** An intersection holds two of these, written in it or as references: a `<line>`, a
`<lineSegment>`, a `<circle>`, a `<polygon>` (and a `<triangle>`, a `<rectangle>` and a
`<regularPolygon>`) and a `<polyline>`. It is the points where they meet, each once: in a graph the
points are drawn, and outside one they are their coordinates, with commas between them. A segment,
and each side of a polygon or a polyline, meets only what crosses it between its ends, its ends
included; two segments along one line that share only an end meet there. The order of several points is the one the cases show, which an index counts by. Where the
two don't meet, it is nothing.

```yaml case
name: a line, a segment and a circle, each with another
doenetML: |
    <graph>
      <line name="l" through="(0,0) (1,1)"/><line name="m" through="(0,2) (2,0)"/>
      <lineSegment name="s" endpoints="(0,3) (3,3)"/><lineSegment name="t" endpoints="(1,1) (1,3)"/>
      <circle name="c" center="(0,0)" radius="5"/><circle name="d" center="(0,8)" radius="5"/>
      <line name="v" through="(3,0) (3,1)"/>
    </graph>
    <p>[<intersection>$l $m</intersection>] [<intersection>$l $s</intersection>] [<intersection>$s $t</intersection>]</p>
    <p>[<intersection>$v $c</intersection>] [<intersection>$c $v</intersection>] [<intersection>$t $c</intersection>] [<intersection>$c $d</intersection>]</p>
expect:
    shows: |-
        [graph: line, line, lineSegment, lineSegment, circle, circle, line]
        [(1,1)] [(3,3)] [(1,3)]
        [(3,4), (3,-4)] [(3,4), (3,-4)] [] [(3,4), (-3,4)]
```

```yaml case
name: two segments along one line that share only an end meet at it, and apart they meet nowhere
doenetML: |
    <graph>
      <lineSegment name="s" endpoints="(0,0) (3,3)"/><lineSegment name="t" endpoints="(3,3) (5,5)"/><lineSegment name="u" endpoints="(5,5) (3,3)"/><lineSegment name="v" endpoints="(4,4) (5,5)"/>
      <lineSegment name="w" endpoints="(0,0) (0,2)"/><lineSegment name="x" endpoints="(0,2) (0,5)"/>
    </graph>
    <p>[<intersection>$s $t</intersection>] [<intersection>$t $s</intersection>] [<intersection>$s $u</intersection>] [<intersection>$w $x</intersection>] [<intersection>$s $v</intersection>]</p>
expect:
    shows: |-
        [graph: lineSegment, lineSegment, lineSegment, lineSegment, lineSegment, lineSegment]
        [(3,3)] [(3,3)] [(3,3)] [(0,2)] []
expectedFailures:
    js:
        ref: "#5541"
        reason: "the end they share isn't given"
        fails:
            - "after the load: shows"
    cells:
        ref: "#5541"
        reason: "the end they share isn't given"
        fails:
            - "after the load: shows"
```

```yaml case
name: a line, a segment or a circle that touches a circle meets it once, and one that misses it or is inside it nowhere
doenetML: |
    <graph>
      <circle name="c" radius="5"/><circle name="e" center="(4,5)" radius="9/sqrt(2)"/><circle name="a" radius="2"/><circle name="b" center="(3,0)" radius="2"/>
      <line name="t" through="(0,5) (1,5)"/><line name="m" through="(0,6) (1,6)"/><line name="n" through="(0,0) (1,-1)"/><lineSegment name="s" endpoints="(-5,5) (5,5)"/>
    </graph>
    <p>[<intersection>$t $c</intersection>] [<intersection>$n $e</intersection>] [<intersection>$s $c</intersection>] [<intersection>$c $b</intersection>] [<intersection>$m $c</intersection>] [<intersection>$c $a</intersection>]</p>
expect:
    shows: |-
        [graph: circle, circle, circle, circle, line, line, line, lineSegment]
        [(0,5)] [(-0.5,0.5)] [(0,5)] [(5,0)] [] []
```

```yaml case
name: a polygon and a polyline, with a line, a segment, a circle and each other
doenetML: |
    <graph>
      <polygon name="p" vertices="(0,0) (4,0) (4,4) (0,4)"/><polyline name="q" vertices="(0,0) (4,0) (4,4) (0,4)"/>
      <line name="l" through="(0,1) (1,1)"/><lineSegment name="s" endpoints="(2,2) (6,2)"/><circle name="c" center="(4,2)" radius="1"/>
      <polygon name="r" vertices="(2,2) (6,2) (6,6) (2,6)"/><polyline name="t" vertices="(3,-1) (3,1) (5,1)"/>
    </graph>
    <p>[<intersection>$l $p</intersection>] [<intersection>$l $q</intersection>] [<intersection>$s $p</intersection>] [<intersection>$s $q</intersection>]</p>
    <p>[<intersection>$p $c</intersection>] [<intersection>$c $q</intersection>] [<intersection>$p $r</intersection>] [<intersection>$q $t</intersection>] [<intersection>$p $t</intersection>]</p>
expect:
    shows: |-
        [graph: polygon, polyline, line, lineSegment, circle, polygon, polyline]
        [(4,1), (0,1)] [(4,1)] [(4,2)] [(4,2)]
        [(4,3), (4,1)] [(4,3), (4,1)] [(4,2), (2,4)] [(3,0), (4,1)] [(3,0), (4,1)]
```

```yaml case
name: a triangle, a rectangle and a regular polygon, as polygons
doenetML: |
    <graph>
      <line name="l" through="(0,1) (1,1)"/>
      <rectangle name="r" width="4" height="4"/><regularPolygon name="g" numSides="4" circumRadius="3"/><triangle name="t" vertices="(0,0) (4,0) (0,4)"/>
    </graph>
    <p>[<intersection>$l $r</intersection>] [<intersection>$l $g</intersection>] [<intersection>$l $t</intersection>]</p>
expect:
    shows: |-
        [graph: line, rectangle, regularPolygon, triangle]
        [(4,1), (0,1)] [(2,1), (-2,1)] [(3,1), (0,1)]
```

```yaml case
name: a line and circles through a polygon's corners, each corner once, and a circle that crosses it six times
doenetML: |
    <graph>
      <polygon name="p" vertices="(0,0) (4,0) (4,4) (0,4)"/><line name="l" through="(0,0) (1,1)"/>
      <triangle name="t"/><triangle name="u" vertices="(0,1) (1,0) (0,-10)"/><triangle name="v" vertices="(-6,1) (6,1) (0,-10)"/>
      <circle name="c"/><circle name="d" radius="6"/><circle name="e" radius="10"/>
    </graph>
    <p>[<intersection>$l $p</intersection>] [<intersection>$t $c</intersection>] [<intersection>$u $c</intersection>]</p>
    <p>[<intersection>$v $d</intersection>] [<intersection>$v $e</intersection>]</p>
expect:
    shows: |-
        [graph: polygon, line, triangle, triangle, triangle, circle, circle, circle]
        [(0,0), (4,4)] [(0,1), (1,0)] [(0,1), (1,0), (0.98,-0.198), (0,-1)]
        [(5.92,1), (-5.92,1), (5.93,0.881), (2.47,-5.47), (-5.93,0.881), (-2.47,-5.47)] [(0,-10)]
```

```yaml case
name: two objects written in it, which aren't drawn, and its points by an index
doenetML: |
    <graph><intersection name="i"><line through="(0,0) (1,1)"/><circle radius="5" center="(1,0)"/></intersection></graph>
    <p>$i | $i[2] | $i[2].x</p>
expect:
    shows: "[graph: point, point]\n(4,4), (-3,-3) | (-3,-3) | -3"
```

### intersection.overlap: what two objects share along a length isn't a point of it

**Statement.** Lines and segments that share a whole length have no point of intersection there: a
line written twice and segments that overlap give nothing, as parallel lines do, and a circle written
twice. A side of a polygon or a polyline along a line, or along a side of another, gives no point
itself, but the sides next to it may: a line along a side of a polygon gives the ends of the side,
where the sides next to it meet the line.

```yaml case
name: lines and segments along each other, parallel lines and one circle twice give nothing
doenetML: |
    <graph>
      <line name="l" through="(0,0) (1,1)"/><line name="m" through="(2,2) (3,3)"/><line name="n" through="(0,1) (1,2)"/>
      <lineSegment name="s" endpoints="(0,0) (3,3)"/><lineSegment name="t" endpoints="(2,2) (5,5)"/>
      <circle name="c" radius="2"/><circle name="d" radius="2"/>
    </graph>
    <p>[<intersection>$l $m</intersection>] [<intersection>$l $n</intersection>] [<intersection>$l $s</intersection>] [<intersection>$s $t</intersection>] [<intersection>$c $d</intersection>]</p>
expect:
    shows: |-
        [graph: line, line, line, lineSegment, lineSegment, circle, circle]
        [] [] [] [] []
```

```yaml case
name: a line along a side of a polygon gives the side's ends
doenetML: |
    <graph><polygon name="p" vertices="(0,0) (4,0) (4,4) (0,4)"/><line name="l" through="(0,0) (1,0)"/></graph>
    <p>[<intersection>$l $p</intersection>]</p>
expect: { shows: "[graph: polygon, line]\n[(4,0), (0,0)]" }
```

```yaml case
name: polygons and polylines with sides along each other meet where another side reaches them
doenetML: |
    <graph>
      <triangle name="t" vertices="(0,1) (1,0) (0,0)"/><polygon name="r" vertices="(0,0) (1,0) (1,1) (0,1)"/><polygon name="s" vertices="(0,-1) (4,-1) (4,2) (0,2)"/>
      <polyline name="p" vertices="(0,1) (1,0) (0,0)"/><polyline name="q" vertices="(0,0) (1,0) (1,1) (0,1)"/><polyline name="o" vertices="(0,0) (4,0) (1,1) (0,4)"/>
    </graph>
    <p>[<intersection>$t $r</intersection>] [<intersection>$t $s</intersection>] [<intersection>$p $q</intersection>] [<intersection>$p $o</intersection>]</p>
expect:
    shows: |-
        [graph: triangle, polygon, polygon, polyline, polyline, polyline]
        [(1,0), (0,1), (0,0)] [(0,1), (0,0)] [(1,0), (0,1)] [(1,0)]
```

## As the objects change

### intersection.follows: its points follow the objects, and come and go as they meet or not

**Statement.** As the objects move, by a drag, an input or a button, the points move with them, and
there are as many as there are places the objects meet then.

```yaml case
name: two lines dragged parallel and back
doenetML: |
    <graph><point name="A">(0,0)</point><line name="l" through="$A (4,4)"/><line name="m" through="(0,2) (2,2)"/><intersection name="i">$l $m</intersection></graph>
    <p name="p">[$i]</p>
expect:
    shows: "[graph: point, line, line, point]\n[(2,2)]"
steps:
    - do: drag
      name: A
      to: [0, 4]
      expect: { shows: "[graph: point, line, line]\n[]" }
    - do: drag
      name: A
      to: [4, 0]
      expect: { shows: "[graph: point, line, line, point]\n[(4,2)]", renders: { "i[1]": { coords: [4, 2] } } }
    - do: reload
      expect: { shows: "[graph: point, line, line, point]\n[(4,2)]" }
```

```yaml case
name: two circles meet at two points, one or none as one moves and the other's radius changes
doenetML: |
    <number name="r">1</number><updateValue name="u" target="$r" newValue="7"/>
    <graph><circle name="c" center="(0,0)" radius="5"/><circle name="d" center="(0,8)" radius="5"/><circle name="e" center="(0,6)" radius="$r"/></graph>
    <p name="p">[<intersection>$c $d</intersection>] [<intersection>$c $e</intersection>]</p>
expect: { showsOf: [{ name: p, shows: "[(3,4), (-3,4)] [(0,5)]" }] }
steps:
    - do: click
      name: u
      expect: { showsOf: [{ name: p, shows: "[(3,4), (-3,4)] [(4.9,1), (-4.9,1)]" }] }
    - do: drag
      name: d
      to: [6, 0]
      expect: { showsOf: [{ name: p, shows: "[(3,-4), (3,4)] [(4.9,1), (-4.9,1)]" }] }
    - do: drag
      name: d
      to: [20, 0]
      expect: { showsOf: [{ name: p, shows: "[] [(4.9,1), (-4.9,1)]" }] }
```

```yaml case
name: a segment whose end just reaches a line, a segment or a circle, and one that just misses
doenetML: |
    <graph>
      <point name="A">(2,5)</point><lineSegment name="s" endpoints="(2,9) $A"/>
      <line name="l" through="(0,4) (1,4)"/><lineSegment name="t" endpoints="(0,4) (3,4)"/><circle name="c" center="(2,2)" radius="2"/>
    </graph>
    <p name="p">[<intersection>$s $l</intersection>] [<intersection>$t $s</intersection>] [<intersection>$s $c</intersection>]</p>
expect: { showsOf: [{ name: p, shows: "[] [] []" }] }
steps:
    - do: drag
      name: A
      to: [2, 4]
      expect: { showsOf: [{ name: p, shows: "[(2,4)] [(2,4)] [(2,4)]" }] }
    - do: drag
      name: A
      to: [2, 4.01]
      expect: { showsOf: [{ name: p, shows: "[] [] []" }] }
    - do: drag
      name: A
      to: [2, -1]
      expect: { showsOf: [{ name: p, shows: "[(2,4)] [(2,4)] [(2,4), (2,0)]" }] }
```

```yaml case
name: a polygon's and a polyline's points with another as a vertex is dragged
doenetML: |
    <graph>
      <polygon name="a" vertices="(1,1) (3,1) (2,3)"/><polygon name="b" vertices="(0,2) (4,2) (4,5) (0,5)"/>
      <polyline name="c" vertices="(1,1) (3,1) (2,3)"/>
    </graph>
    <p name="p">[<intersection>$a $b</intersection>] [<intersection>$c $b</intersection>]</p>
expect: { showsOf: [{ name: p, shows: "[(2.5,2), (1.5,2)] [(2.5,2)]" }] }
steps:
    - do: drag
      name: a
      part: 3
      to: [2, 1.5]
      expect: { showsOf: [{ name: p, shows: "[] [(2.5,2)]" }] }
    - do: drag
      name: c
      part: 1
      to: [-1, 3]
      expect: { showsOf: [{ name: p, shows: "[] [(1,2), (0,2.5), (2.5,2)]" }] }
```

```yaml case
principle: REFERENCES-1.4
name: a graph with two lines and their intersection extended in another, dragged in either
doenetML: |
    <graph name="g">
      <point name="A">(0,0)</point><point name="B">(4,4)</point>
      <line name="l" through="$A $B"/><line name="m" through="(0,2) (2,2)"/><intersection name="i">$l $m</intersection>
    </graph>
    <graph name="h" extend="$g"/>
    <p name="p">$g.i $h.i $g.l.slope $h.l.slope</p>
expect: { showsOf: [{ name: p, shows: "(2,2) (2,2) 1 1" }] }
steps:
    - do: drag
      name: h.A
      to: [0, -4]
      expect: { showsOf: [{ name: p, shows: "(3,2) (3,2) 2 2" }], renders: { "g.i[1]": { coords: [3, 2] }, g.A: { coords: [0, -4] } } }
    - do: drag
      name: h.l
      to: [[2, -4], [6, 4]]
      expect: { showsOf: [{ name: p, shows: "(5,2) (5,2) 2 2" }], renders: { g.B: { coords: [6, 4] }, "h.i[1]": { coords: [5, 2] } } }
```

### intersection.constraint-target: a point is attracted or constrained to its points

**Statement.** In an `<attractTo>` or a `<constrainTo>`, an intersection is its points: a point near
one of them is drawn to it, and with several objects to the nearest (point.attraction,
point.constraints).

```yaml case
name: a point attracted to lines, and before them to where they meet
doenetML: |
    <graph>
      <line name="l" through="(0,0) (1,-1)"/><line name="m" through="(0,0) (1,1)"/><line name="n" through="(0,-4) (8,0)"/>
      <point name="A">(7,3)<attractTo>$l $m $n</attractTo><attractTo><intersection>$l $m</intersection><intersection>$m $n</intersection><intersection>$l $n</intersection></attractTo></point>
    </graph>
expect: { renders: { A: { coords: [7, 3] } } }
steps:
    - { do: drag, name: A, to: [5.1, 4.9], expect: { renders: { A: { coords: [5, 5] } } } }
    - { do: drag, name: A, to: [0.1, 0.2], expect: { renders: { A: { coords: [0, 0] } } } }
    - { do: drag, name: A, to: [-7.8, -8.1], expect: { renders: { A: { coords: [-8, -8] } } } }
    - { do: drag, name: A, to: [7, 3], expect: { renders: { A: { coords: [7, 3] } } } }
```

```yaml case
name: a point constrained to lines, and attracted to where they meet
doenetML: |
    <graph>
      <line name="l" through="(0,0) (1,-1)"/><line name="m" through="(0,0) (1,1)"/>
      <point name="A">(7,3)<constrainTo>$l $m</constrainTo><attractTo><intersection>$l $m</intersection></attractTo></point>
    </graph>
expect: { renders: { A: { coords: [5, 5] } } }
steps:
    - { do: drag, name: A, to: [-7, 5], expect: { renders: { A: { coords: [-6, 6] } } } }
    - { do: drag, name: A, to: [0.3, -0.1], expect: { renders: { A: { coords: [0, 0] } } } }
```

### intersection.not-draggable: a reader can't drag its points

**Statement.** A point of an intersection is where the objects meet, so a reader can't drag it, nor
a point that extends it. It is drawn as one that can't be dragged.

```yaml case
name: a point of an intersection, and one extending it, stay where the lines meet
doenetML: |
    <graph><line name="l" through="(0,0) (1,1)"/><line name="m" through="(0,2) (2,0)"/><intersection name="i">$l $m</intersection><point name="P" extend="$i[1]"/></graph>
expect:
    renders:
        "i[1]": { coords: [1, 1], movable: false }
        P: { coords: [1, 1], movable: false }
steps:
    - do: drag
      name: P
      to: [5, 5]
      expect: { renders: { "i[1]": { coords: [1, 1] }, P: { coords: [1, 1] } } }
    - do: drag
      name: l
      to: [[2, 0], [3, 1]]
      expect: { renders: { "i[1]": { coords: [2, 0] }, P: { coords: [2, 0] } } }
expectedFailures:
    cells:
        ref: "#5459"
        reason: "drawn as one a reader can drag"
        fails:
            - "after the load: renders i[1]: movable"
            - "after the load: renders P: movable"
```

## What is in it

### intersection.items: it holds two objects

**Statement.** An intersection holds two objects. With none or one it is nothing, since it lacks content
it needs (DIAGNOSTICS-2.1), and with more than two it is nothing too: a warning at the tag, or an info
there, at load, where the number can change (DIAGNOSTICS-2.2, DIAGNOSTICS-2.9). The
objects may come from a `<group>`, a `<repeat>` or a `<collect>`, or from content shown by a
condition: only those there now count. Another tag in it does nothing, with a warning at that tag, or at
the reference to it.

```yaml case
name: with no object, or one, it is nothing, with a warning at it
doenetML: |
    <graph><line name="l" through="(4,8) (5,8)"/><intersection name="a">$l</intersection><intersection name="b"/></graph>
    <p>[$a] [$b]</p>
expect:
    shows: "[graph: line]\n[] []"
    diagnostics:
        - { level: warning, marks: '<intersection name="a">$l</intersection>' }
        - { level: warning, marks: '<intersection name="b"/>' }
expectedFailures:
    js:
        ref: "#5461"
        reason: "nothing, with no diagnostic"
        fails:
            - 'after the load: no warning at "<intersection name=\"a\">$l</intersection>"'
            - 'after the load: no warning at "<intersection name=\"b\"/>"'
    cells:
        ref: "#5461"
        reason: "nothing, with no diagnostic"
        fails:
            - 'after the load: no warning at "<intersection name=\"a\">$l</intersection>"'
            - 'after the load: no warning at "<intersection name=\"b\"/>"'
```

```yaml case
name: with three objects it is nothing, with a warning at it
doenetML: |
    <graph>
      <line name="l" through="(1,0) (0,0)"/><line name="m" through="(1,2) (3,4)"/><line name="n" through="(-1,2) (-3,4)"/>
      <intersection name="i">$l $m $n</intersection>
    </graph>
expect:
    shows: "[graph: line, line, line]"
    diagnostics: [{ level: warning, marks: '<intersection name="i">$l $m $n</intersection>', code: doenet-w0055 }]
```

```yaml case
name: a third object shown by an input leaves nothing while it is there, with an info from load that stays
doenetML: |
    <booleanInput name="b"/>
    <graph>
      <line name="l" through="(1,0) (0,0)"/><line name="m" through="(1,2) (3,4)"/>
      <conditionalContent condition="$b" name="cc"><line name="n" through="(-1,2) (-3,4)"/></conditionalContent>
      <intersection name="i">$l $m $cc.n</intersection>
    </graph>
    <p name="p">[$i]</p>
expect:
    showsOf: [{ name: p, shows: "[(-1,0)]" }]
    diagnostics:
        - { level: info, marks: '<intersection name="i">$l $m $cc.n</intersection>' }
        - { level: info, marks: $cc.n }
steps:
    - do: setBoolean
      name: b
      value: true
      expect: { showsOf: [{ name: p, shows: "[]" }] }
    - do: setBoolean
      name: b
      value: false
      expect: { showsOf: [{ name: p, shows: "[(-1,0)]" }] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "<intersection name=\"i\">$l $m $cc.n</intersection>"'
            - 'no info at "$cc.n"'
            - 'after step 2 (setBoolean): no info at "<intersection name=\"i\">$l $m $cc.n</intersection>"'
    cells:
        ref: "#5460, #5180"
        reason: "the third line counts while it isn't there, with a warning, and no info at load where a reader could cause it"
        fails:
            - "after the load: p shows"
            - 'no info at "<intersection name=\"i\">$l $m $cc.n</intersection>"'
            - 'no info at "$cc.n"'
            - 'unexpected warning doenet-w0055 at "<intersection name=\"i\">$l $m $cc.n</intersection>"'
            - "after step 2 (setBoolean): p shows"
```

```yaml case
name: the two objects of a group, a repeat or a collect, and the three of a repeat
doenetML: |
    <graph>
      <group name="g"><line through="(0,0) (1,1)"/><line through="(0,2) (2,0)"/></group>
      <repeatForSequence name="r" length="2" valueName="v"><line through="(0,$v) (1,2$v)"/></repeatForSequence>
      <repeatForSequence name="s" length="3" valueName="v"><line through="(0,$v) (1,2$v)"/></repeatForSequence>
    </graph>
    <setup><collect name="c" componentType="line" from="$g"/></setup>
    <p name="p">[<intersection>$g</intersection>] [<intersection>$r</intersection>] [<intersection>$c</intersection>] [<intersection>$s</intersection>]</p>
expect:
    showsOf: [{ name: p, shows: "[(1,1)] [(-1,0)] [(1,1)] []" }]
    diagnostics: [{ level: warning, marks: "<intersection>$s</intersection>" }]
expectedFailures:
    cells:
        ref: "#5460"
        reason: "a group, a repeat and a collect aren't taken, with a warning"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected warning cells-limit-reached at "<intersection>$g</intersection>"'
            - 'after the load: unexpected warning cells-limit-reached at "<intersection>$r</intersection>"'
            - 'after the load: unexpected warning cells-limit-reached at "<intersection>$c</intersection>"'
```

```yaml case
name: lines of a repeat whose count an input gives, with an info from load that stays
doenetML: |
    <mathInput name="n" prefill="2"/>
    <graph>
      <repeatForSequence name="r" length="$n" valueName="v"><line through="(0,$v) (1,2$v)"/></repeatForSequence>
      <intersection name="i">$r</intersection>
    </graph>
    <p name="p">[$i]</p>
expect:
    showsOf: [{ name: p, shows: "[(-1,0)]" }]
    diagnostics:
        - { level: info, marks: '<intersection name="i">$r</intersection>' }
        - { level: info, marks: 'length="$n"' }
steps:
    - do: typeMath
      name: n
      value: "3"
      expect: { showsOf: [{ name: p, shows: "[]" }] }
    - do: typeMath
      name: n
      value: "1"
      expect: { showsOf: [{ name: p, shows: "[]" }] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "<intersection name=\"i\">$r</intersection>"'
            - 'no info at "length=\"$n\""'
            - 'after step 2 (typeMath): no info at "<intersection name=\"i\">$r</intersection>"'
    cells:
        ref: "#5460, #5180"
        reason: "a repeat isn't taken, with a warning, and no info at load where a reader could cause it"
        fails:
            - "after the load: p shows"
            - 'no info at "<intersection name=\"i\">$r</intersection>"'
            - 'no info at "length=\"$n\""'
            - 'unexpected warning cells-limit-reached at "<intersection name=\"i\">$r</intersection>"'
```

```yaml case
name: a tag it doesn't take does nothing in it, with a warning at it or at the reference to it
principle: DIAGNOSTICS-2.1
doenetML: |
    <graph>
      <line name="l" through="(0,0) (1,1)"/><line name="m" through="(0,2) (2,0)"/><point name="A">(1,1)</point>
      <intersection name="i">$l $m $A</intersection><intersection name="j">$l <vector>(2,3)</vector> $m</intersection>
    </graph>
    <p name="p">[$i] [$j]</p>
expect:
    showsOf: [{ name: p, shows: "[(1,1)] [(1,1)]" }]
    diagnostics:
        - { level: warning, marks: $A }
        - { level: warning, marks: "<vector>(2,3)</vector>" }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the whole intersection"
        fails:
            - 'after the load: no warning at "$A"'
            - 'after the load: no warning at "<vector>(2,3)</vector>"'
            - 'after the load: unexpected warning doenet-w0107 at "<intersection name=\"i\">$l $m $A</intersection>"'
            - 'after the load: unexpected warning doenet-w0107 at "<intersection name=\"j\">$l <vector>(2,3)</vector> $m</intersection>"'
    cells:
        ref: "#5460, #5232"
        reason: "it counts as one of the two objects, and the warning is at the whole intersection"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "$A"'
            - 'after the load: no warning at "<vector>(2,3)</vector>"'
            - 'after the load: unexpected warning doenet-w0055 at "<intersection name=\"i\">$l $m $A</intersection>"'
            - 'after the load: unexpected warning doenet-w0055 at "<intersection name=\"j\">$l <vector>(2,3)</vector> $m</intersection>"'
```

```yaml case
name: a best-fit line, which is a line
doenetML: |
    <graph><bestFitLine data="(1,2) (3,6)" name="l"/><line name="m" through="(0,4) (1,4)"/><intersection name="i">$l $m</intersection></graph>
expect:
    shows: "[graph: line, line, point]"
    renders: { "i[1]": { coords: [2, 4] } }
expectedFailures:
    cells:
        ref: "#5460"
        reason: "a best-fit line isn't taken, with a warning"
        fails:
            - "after the load: shows"
            - "after the load: renders i[1]: it does not resolve (notFound)"
            - 'after the load: unexpected warning cells-limit-reached at "<intersection name=\"i\">$l $m</intersection>"'
```

## Shown

### intersection.shown: hidden, in a style, and without commas

**Statement.** `displayWithCommas="false"` shows its points with nothing between them, and changes
nothing else; `asList` is its old name, still read, with a deprecation warning at it (LISTS-1.1). `hide`
hides the points, whichever are there (INHERITANCE-1.12). Its `styleNumber`, and one an extend or a copy of
it writes, is its points' style (INHERITANCE-1.11).

```yaml case
principle: LISTS-1.1
name: displayWithCommas false, or asList false with a warning, shows the points with nothing between them
doenetML: |
    <graph><line name="l" through="(3,0) (3,1)"/><circle name="c" radius="5"/><intersection name="i">$l $c</intersection></graph>
    <p>$i | <intersection extend="$i" displayWithCommas="false"/> | <intersection extend="$i" asList="false"/></p>
expect:
    shows: "[graph: line, circle, point, point]\n(3,4), (3,-4) | (3,4)(3,-4) | (3,4)(3,-4)"
    diagnostics: [{ level: warning, marks: asList="false", code: doenet-w0108 }]
expectedFailures:
    js:
        ref: "#2845"
        reason: "displayWithCommas is unknown, and asList gives no warning"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "asList=\"false\""'
            - 'after the load: unexpected error doenet-e0004 at "displayWithCommas=\"false\""'
```

```yaml case
principle: INHERITANCE-1.12
name: hidden as an input says, while its points change
doenetML: |
    <graph><point name="A">(1,2)</point><line name="l" through="$A (5,2)"/><line name="m" through="(3,0) (3,1)"/></graph>
    <booleanInput name="h"/>
    <p name="p">[<intersection hide="$h">$l $m</intersection>] [<intersection hide="not $h">$l $m</intersection>]</p>
expect: { showsOf: [{ name: p, shows: "[(3,2)] []" }] }
steps:
    - do: setBoolean
      name: h
      value: true
      expect: { showsOf: [{ name: p, shows: "[] [(3,2)]" }] }
    - do: drag
      name: A
      to: [1, 4]
      expect: { showsOf: [{ name: p, shows: "[] [(3,3)]" }] }
    - do: setBoolean
      name: h
      value: false
      expect: { showsOf: [{ name: p, shows: "[(3,3)] []" }] }
```

```yaml case
principle: INHERITANCE-1.11
name: its points are in the style it, an extend or a copy of it writes, or in the graph's
doenetML: |
    <graph><line name="l" through="(0,0) (1,1)"/><line name="m" through="(0,1) (1,0)"/><intersection name="a">$l $m</intersection></graph>
    <number name="n">2</number><updateValue name="u" target="$n" newValue="3"/>
    <graph><intersection extend="$a" styleNumber="2" name="b"/><intersection copy="$a" styleNumber="2" name="c"/><intersection extend="$a" styleNumber="$n" name="d"/></graph>
    <graph styleNumber="3"><intersection extend="$a" name="e"/><intersection extend="$b" name="f"/></graph>
expect:
    renders:
        "a[1]": { style: { markerStyle: circle } }
        "b[1]": { style: { markerStyle: square } }
        "c[1]": { style: { markerStyle: square } }
        "d[1]": { style: { markerStyle: square } }
        "e[1]": { style: { markerStyle: triangle } }
        "f[1]": { style: { markerStyle: square } }
steps:
    - do: click
      name: u
      expect: { renders: { "d[1]": { style: { markerStyle: triangle } } } }
```
