# `<line>`

What a `<line>` does: how it is written, through two points, through a point with a slope, or as
an equation, what it gives as properties, how a reader drags it, how its label is placed, and what
it shows outside a graph. This is a tag spec ([README](README.md)): each statement has an id from
what it says, `line.through`, and under it the cases that check it, run on the JavaScript core and
the cells core. The statements are grouped under headings that carry no id. What every graphical
object shares (`fixed`, `fixLocation`, `draggable`, a drag passing back through what a point is
written from, a reference, a reload, a click, being drawn in its style with its label) is stated by
the principles, and checked there, with lines among their cases; a statement here names the
principle, and its cases check only what is particular to a line.

A result reads as the principle cases do: `shows` is what the document shows, a graph the kinds it
draws, `[graph: line]`; `renders` is what a line in a graph is drawn as (the two points it is drawn
through, its label and where it is drawn, its style, and whether a reader can drag it); a reference
check is a reference's exact `value`, written at the end of the document without changing it. A
line written as an equation is drawn through two points a core picks, which a case doesn't check:
its cases check its `slope`, its `equation` and its intercepts instead.

## Defining a line

### line.through: a line is drawn through its two `through` points

**Statement.** `through` lists two points a line passes through, separated by spaces or by commas.
In a graph the line is drawn through them, extended both ways. A point may be a reference to a
point, which it then is (ATTRIBUTES-1.2: a drag of the line moves the point, INTERACTION-1.2); a
list of two points written as `through` gives one point per entry (LISTS-2.2). With nothing else
written, a line has no label, its label would be drawn at its `center`, and a reader can drag it.

```yaml case
name: a line through two points
doenetML: <graph><line name="l" through="(1,2) (3,5)"/></graph>
expect:
    shows: "[graph: line]"
    renders:
        l:
            kind: line
            points: [[1, 2], [3, 5]]
            label: ""
            labelHasLatex: false
            labelPosition: center
            movable: true
    references:
        - { ref: $l.slope, value: 1.5 }
```

```yaml case
name: points separated by a comma, and written from points
doenetML: |
    <graph>
      <point name="A">(1,2)</point>
      <point name="B">(3,4)</point>
      <line name="l" through="(1,2), (3,4)"/>
      <line name="m" through="$A $B"/>
    </graph>
expect:
    shows: "[graph: point, point, line, line]"
    renders:
        l: { points: [[1, 2], [3, 4]] }
        m: { points: [[1, 2], [3, 4]] }
```

```yaml case
name: a list of two points gives one point per entry
doenetML: |
    <list type="point" name="pts">(1,2) (3,5)</list>
    <graph><line name="l" through="$pts"/></graph>
expect:
    renders:
        l: { points: [[1, 2], [3, 5]] }
```

```yaml case
principle: [NAMES-1.7, INTERACTION-1.3]
name: a point of a line may read its own other coordinate, or the line's other point, before or after it, through the line's extend too, and a drag runs back through it
doenetML: |
    <graph>
      <line name="a" through="(3,$a.points[1][1]) (4,5)"/><point name="A" extend="$a.points[1]"/>
      <line name="b" through="(1,2) ($b.points[1][2],$b.points[1][1])"/><point name="B" extend="$b.points[2]"/>
      <line name="c" through="(2$c.points[2][2]+1,2$c.points[2][1]+1) ($c.points[1][1]+1,1)"/><point name="C" extend="$c.points[1]"/><point name="D" extend="$c.points[2]"/>
      <line name="d" through="(3,$e.points[1][1]) (4,5)"/>
    </graph>
    <graph><line name="e" extend="$d"/><point name="E" extend="$e.points[1]"/></graph>
expect:
    renders:
        a: { points: [[3, 3], [4, 5]] }
        b: { points: [[1, 2], [2, 1]] }
        c: { points: [[3, 9], [4, 1]] }
        e: { points: [[3, 3], [4, 5]] }
steps:
    # both coordinates write the first, whose write wins
    - { do: drag, name: A, to: [7, 1], expect: { renders: { a: { points: [[7, 7], [4, 5]] } } } }
    - { do: drag, name: a, to: [[8, 8], [5, 6]], expect: { renders: { a: { points: [[8, 8], [5, 6]] } } } }
    - { do: drag, name: B, to: [4, 3], expect: { renders: { b: { points: [[3, 4], [4, 3]] } } } }
    - { do: drag, name: C, to: [5, 7], expect: { renders: { c: { points: [[5, 13], [6, 2]] } } } }
    - { do: drag, name: D, to: [0, -1], expect: { renders: { c: { points: [[-1, 1], [0, -1]] } } } }
    - { do: drag, name: E, to: [7, 1], expect: { renders: { d: { points: [[7, 7], [4, 5]] }, e: { points: [[7, 7], [4, 5]] } } } }
    - { do: drag, name: e, to: [[8, 8], [5, 6]], expect: { renders: { d: { points: [[8, 8], [5, 6]] } } } }
```

```yaml case
principle: [NAMES-1.7, INTERACTION-1.2]
name: three lines, each through a point of the next, are no cycle, and a drag of a line or a point moves the lines it is written from
doenetML: |
    <graph>
      <line name="a" through="$Q (1,0)"/><line name="b" through="$R (3,2)"/><line name="c" through="$P (-1,4)"/>
      <point name="P" extend="$a.points[2]"/><point name="Q" extend="$b.points[2]"/><point name="R" extend="$c.points[2]"/>
    </graph>
expect:
    renders:
        a: { points: [[3, 2], [1, 0]] }
        b: { points: [[-1, 4], [3, 2]] }
        c: { points: [[1, 0], [-1, 4]] }
steps:
    - { do: drag, name: Q, to: [4, 3], expect: { renders: { a: { points: [[4, 3], [1, 0]] }, b: { points: [[-1, 4], [4, 3]] } } } }
    - { do: drag, name: a, to: [[5, 4], [2, 1]], expect: { renders: { a: { points: [[5, 4], [2, 1]] }, b: { points: [[-1, 4], [5, 4]] }, c: { points: [[2, 1], [-1, 4]] } } } }
expectedFailures:
    js:
        ref: "#479"
        reason: "the points extending the lines' points are a cycle"
        fails:
            - "after the load: renders a: it is drawn"
            - "after the load: renders c: points"
            - 'after the load: unexpected error doenet-e0005 at "$Q"'
            - "after step 1 (drag): renders a: it is drawn"
            - 'after step 1 (drag): unexpected error doenet-e0005 at "$Q"'
            - "after step 2 (drag): Error: no drag for a <_error>"
```

```yaml case
principle: [LISTS-2.2, line.defaults]
name: a line through the points of a repeat follows it from none to two and back, the default filling in for a point that isn't there
doenetML: |
    <mathInput name="n" prefill="0"/><setup><sequence name="s" length="$n"/></setup>
    <repeat name="r" for="$s" valueName="v" hide><point>($v+<math>0</math>,2$v+<math>0</math>)</point></repeat>
    <graph><line name="l" through="$r"/></graph>
expect:
    renders: { l: { points: [[1, 0], [0, 0]] } }
    diagnostics: [{ level: info, marks: 'length="$n"' }]
steps:
    - { do: typeMath, name: n, value: "1", expect: { renders: { l: { points: [[1, 2], [0, 0]] } } } }
    - { do: typeMath, name: n, value: "2", expect: { renders: { l: { points: [[1, 2], [2, 4]] } } } }
    - { do: drag, name: l, to: [[2, 3], [3, 5]], expect: { renders: { l: { points: [[2, 3], [3, 5]] } } } }
    - { do: typeMath, name: n, value: "1", expect: { renders: { l: { points: [[2, 3], [0, 0]] } } } }
    - { do: typeMath, name: n, value: "0", expect: { renders: { l: { points: [[1, 0], [0, 0]] } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#5777, #3798"
        reason: "an arity error in place of the line, and no info at load where a reader could cause it"
        fails:
            - "after the load: renders l: it is not drawn"
            - 'after the load: no info at "length=\"$n\""'
            - 'after the load: unexpected error cells-arity-mismatch at "<line name=\"l\" through=\"$r\"/>"'
            - "after step 1 (typeMath): renders l: it is not drawn"
            - 'after step 1 (typeMath): no info at "length=\"$n\""'
            - 'after step 1 (typeMath): unexpected error cells-arity-mismatch at "<line name=\"l\" through=\"$r\"/>"'
            - "after step 2 (typeMath): renders l: it is not drawn"
            - 'after step 2 (typeMath): no info at "length=\"$n\""'
            - 'after step 2 (typeMath): unexpected error cells-arity-mismatch at "<line name=\"l\" through=\"$r\"/>"'
            - "after step 3 (drag): Error: no drag for a <_error>"
```

```yaml case
principle: NAMES-1.7
name: a point of a line may read the line's other point by its x and y, as by an index, and is no cycle
doenetML: <graph><line name="a" through="(1,2) ($a.points[1].y,$a.points[1].x)"/><line name="b" through="(3,$b.points[1].x) (4,5)"/></graph>
expect:
    renders: { a: { points: [[1, 2], [2, 1]] }, b: { points: [[3, 3], [4, 5]] } }
expectedFailures:
    js:
        ref: "#5775"
        reason: "`.x` of the line's own point is a cycle"
        fails:
            - "after the load: renders a: it is drawn"
            - "after the load: renders b: it is drawn"
            - 'after the load: unexpected error doenet-e0005 at "$a.points[1].y"'
            - 'after the load: unexpected error doenet-e0005 at "$b.points[1].x"'
```

### line.defaults: with fewer than two points, a slope or the origin fills in the rest

**Statement.** A line always has two points to be drawn through. With nothing written, it is the
x-axis, drawn through `(1,0)` and `(0,0)`. With one point written and no `slope`, the second is the
origin. With `slope` written: through the point written, or through the origin when none is, the
second point one unit from the first along the line, to the right; for a `slope` of `Infinity`,
one unit above the first, and for `-Infinity`, one unit below. Either way the line's `slope` reads
`Infinity` (line.properties).

```yaml case
# Pinning: no principle decides where a line with nothing, or with one point, written is drawn;
# both cores agree.
name: no points, one point, a slope, and a point with a slope
doenetML: |
    <graph>
      <line name="d"/>
      <line name="p" through="(1,2)"/>
      <line name="s" slope="2"/>
      <line name="ps" through="(1,2)" slope="3"/>
      <line name="n" through="(-1,1)" slope="-3"/>
    </graph>
expect:
    renders:
        d: { points: [[1, 0], [0, 0]] }
        p: { points: [[1, 2], [0, 0]] }
        s: { points: [[0, 0], [0.4472135954999579, 0.8944271909999159]] }
        ps: { points: [[1, 2], [1.3162277660168379, 2.948683298050514]] }
        n: { points: [[-1, 1], [-0.683772233983162, 0.05131670194948623]] }
    references:
        - { ref: $d.slope, value: 0 }
        - { ref: $p.slope, value: 2 }
        - { ref: $s.slope, value: 2 }
        - { ref: $ps.slope, value: 3 }
        - { ref: $n.slope, value: -3 }
```

```yaml case
name: a slope of Infinity or -Infinity, written or typed, draws a vertical line whose slope reads Infinity
doenetML: |
    <mathInput name="mi" prefill="1"/>
    <graph>
      <line name="g" slope="-Infinity"/>
      <line name="h" slope="Infinity"/>
      <line name="i" through="(1,2)" slope="-Infinity"/>
      <line name="l" through="(1,2)" slope="$mi"/>
    </graph>
expect:
    renders:
        g: { points: [[0, 0], [0, -1]] }
        h: { points: [[0, 0], [0, 1]] }
        i: { points: [[1, 2], [1, 1]] }
    references:
        - { ref: $g.slope, value: .inf }
        - { ref: $h.slope, value: .inf }
        - { ref: $i.slope, value: .inf }
    diagnostics:
        - { level: info, marks: 'slope="$mi"' }
steps:
    - do: typeMath
      name: mi
      value: "-∞"
      expect:
          renders:
              l: { points: [[1, 2], [1, 1]] }
          references:
              - { ref: $l.slope, value: .inf }
    - do: typeMath
      name: mi
      value: "∞"
      expect:
          renders:
              l: { points: [[1, 2], [1, 3]] }
          references:
              - { ref: $l.slope, value: .inf }
expectedFailures:
    js:
        ref: "#4423, #3949"
        reason: "a slope of -Infinity reads -Infinity; no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - "after the load: $g.slope is"
            - "after the load: $i.slope is"
            - 'no info at "slope=\"$mi\""'
            - "after step 1 (typeMath): $l.slope is"
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "slope=\"$mi\""'
```

```yaml case
principle: [REFERENCES-1.5, REFERENCES-1.4]
name: a slope or a point written on an extend of a line replaces or adds to its source's, and what it doesn't write it shares
doenetML: |
    <mathInput name="s" prefill="1"/><mathInput name="t" prefill="2"/>
    <graph>
      <line name="a" through="(-5,9)" slope="$s"/><line name="b" extend="$a" slope="$t"/><line name="c" extend="$b"/>
      <line name="d" slope="$s"/><line name="e" extend="$d" slope="$t"/><line name="f" extend="$d" through="(-5,9)"/>
      <line name="g" through="(-5,9)"/><line name="h" extend="$g" slope="$s"/>
      <line name="i"/><line name="j" extend="$i" slope="$s"/>
    </graph>
expect:
    renders: { g: { points: [[-5, 9], [0, 0]] }, i: { points: [[1, 0], [0, 0]] } }
    references:
        - { ref: "$a.slope", value: 1 }
        - { ref: "$b.points[1]", value: "(-5,9)" }
        - { ref: "$b.slope", value: 2 }
        - { ref: "$c.slope", value: 2 }
        - { ref: "$e.points[1]", value: "(0,0)" }
        - { ref: "$e.slope", value: 2 }
        - { ref: "$f.points[1]", value: "(-5,9)" }
        - { ref: "$f.slope", value: 1 }
        - { ref: "$h.points[1]", value: "(-5,9)" }
        - { ref: "$h.slope", value: 1 }
        - { ref: "$j.points[1]", value: "(0,0)" }
        - { ref: "$j.slope", value: 1 }
    diagnostics:
        - { level: info, marks: 'slope="$s"' }
        - { level: info, marks: 'slope="$t"' }
        - { level: info, marks: 'slope="$s"' }
        - { level: info, marks: 'slope="$t"' }
        - { level: info, marks: 'slope="$s"' }
        - { level: info, marks: 'slope="$s"' }
steps:
    - do: drag
      name: c
      to: [[1, 2], [1.4472135954999579, 2.8944271909999159]]
      expect:
          references:
              - { ref: "$a.points[1]", value: "(1,2)" }
              - { ref: "$a.slope", value: 1 }
              - { ref: "$b.points[1]", value: "(1,2)" }
              - { ref: "$b.slope", value: 2 }
    - do: drag
      name: h
      to: [[3, 4], [3.7071067811865475, 4.7071067811865475]]
      expect: { renders: { g: { points: [[3, 4], [0, 0]] } }, references: [{ ref: "$h.slope", value: 1 }] }
    - do: typeMath
      name: t
      value: "-1"
      expect:
          references:
              - { ref: "$a.slope", value: 1 }
              - { ref: "$c.slope", value: -1 }
              - { ref: "$c.points[1]", value: "(1,2)" }
              - { ref: "$d.slope", value: 1 }
              - { ref: "$e.slope", value: -1 }
    - do: typeMath
      name: s
      value: "3"
      expect:
          references:
              - { ref: "$a.slope", value: 3 }
              - { ref: "$c.slope", value: -1 }
              - { ref: "$e.slope", value: -1 }
              - { ref: "$f.slope", value: 3 }
              - { ref: "$f.points[1]", value: "(-5,9)" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "slope=\"$s\""'
            - 'no info at "slope=\"$t\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "slope=\"$s\""'
            - 'no info at "slope=\"$t\""'
```

### line.equation: a line written as an equation

**Statement.** A line may be written as an equation, linear in `x` and `y`, as `equation` or as
the line's content (`<line>y = 2x - 4</line>`). Its `equation` is that equation, as written, and
its `slope` and intercepts are the line's. `variables` names the two variables the equation is in,
`x` and `y` by default, the first along the horizontal axis. A line written as an equation is
drawn through two points a core picks, which aren't checked (see the introduction). An equation
with symbols other than its variables (`y = mx + b`) is an open question (#4066), which no case
checks.

```yaml case
name: an equation as content and as the attribute
doenetML: |
    <graph>
      <line name="a">y = 2x - 4</line>
      <line name="b" equation="y = -x + 5"/>
      <line name="c" equation="2x + 3y = 6"/>
      <line name="d" equation="2y - 5x = -3"/>
      <line name="e" equation="-5x - 2y - 3 = 0"/>
      <line name="f" equation="-5x - 15 = 0"/>
    </graph>
    <p name="pa">$a.equation</p>
    <p name="pb">$b.equation</p>
expect:
    shows: "[graph: line, line, line, line, line, line] y = 2 x - 4 y = -x + 5"
    showsOf:
        - { name: pa, shows: "y = 2 x - 4" }
        - { name: pb, shows: "y = -x + 5" }
    references:
        - { ref: $a.slope, value: 2 }
        - { ref: $b.slope, value: -1 }
        - { ref: $c.slope, value: "-2/3" }
        - { ref: $a.equation, value: "y = 2x - 4" }
        - { ref: $a.yIntercept, value: -4 }
        - { ref: $a.xIntercept, value: 2 }
        - { ref: $c.coeff0, value: -6 }
        - { ref: $c.coeffVar1, value: 2 }
        - { ref: $c.coeffVar2, value: 3 }
        - { ref: $d.coeff0, value: 3 }
        - { ref: $d.coeffVar1, value: -5 }
        - { ref: $d.coeffVar2, value: 2 }
        - { ref: $e.coeff0, value: -3 }
        - { ref: $e.coeffVar1, value: -5 }
        - { ref: $e.coeffVar2, value: -2 }
        - { ref: $e.slope, value: -2.5 }
        - { ref: $f.coeff0, value: -15 }
        - { ref: $f.coeffVar1, value: -5 }
        - { ref: $f.coeffVar2, value: 0 }
        - { ref: $f.xIntercept, value: -3 }
```

```yaml case
name: a vertical and a horizontal line written as equations
doenetML: |
    <graph>
      <line name="v" equation="x = 3"/>
      <line name="h" equation="y = 2"/>
    </graph>
expect:
    references:
        - { ref: $v.xIntercept, value: 3 }
        - { ref: $h.slope, value: 0 }
        - { ref: $h.yIntercept, value: 2 }
```

```yaml case
name: variables names the equation's variables
doenetML: |
    <graph><line name="l" equation="v = 2t + 1" variables="t v"/></graph>
    <p name="p">$l.variables</p>
    <p name="q">$l.variables[1] $l.variables[2]</p>
expect:
    showsOf:
        - { name: p, shows: "t, v" }
        - { name: q, shows: "t v" }
    references:
        - { ref: $l.variables, value: [t, v] }
        - { ref: $l.slope, value: 2 }
        - { ref: $l.yIntercept, value: 1 }
```

### line.parallel-perpendicular: `parallelTo` and `perpendicularTo` give the direction

**Statement.** `parallelTo` or `perpendicularTo`, a line, a segment, a ray or a vector, gives a line's
direction: the line through its point (the origin when none is written) parallel or perpendicular to it.
It follows what it names.

```yaml case
# Pinning: where the second point is drawn (one unit along the line, to the right) isn't decided
# by a principle; both cores agree, as for a point and a slope (line.defaults).
name: parallel and perpendicular to a line, and parallel to a vector
doenetML: |
    <graph>
      <point name="B">(1,2)</point>
      <line name="a" through="(0,0) $B"/>
      <line name="p" through="(3,1)" parallelTo="$a"/>
      <line name="q" through="(3,1)" perpendicularTo="$a"/>
      <line name="v" parallelTo="(1,1)"/>
      <line name="w" parallelTo="(1,-1)"/>
    </graph>
expect:
    renders:
        p: { points: [[3, 1], [3.4472135954999579, 1.8944271909999159]] }
        v: { points: [[0, 0], [0.7071067811865476, 0.7071067811865476]] }
    references:
        - { ref: $p.slope, value: 2 }
        - { ref: $q.slope, value: -0.5 }
        - { ref: $v.slope, value: 1 }
        - { ref: $w.slope, value: -1 }
steps:
    - do: drag
      name: B
      to: [2, 1]
      expect:
          references:
              - { ref: $p.slope, value: 0.5 }
              - { ref: $q.slope, value: -2 }
```

```yaml case
name: parallel and perpendicular to a ray, and parallel to a segment
doenetML: <graph><ray name="r" endpoint="(0,0)" through="(1,2)"/><line name="a" through="(1,2)" parallelTo="$r"/><line name="b" through="(1,2)" perpendicularTo="$r"/><lineSegment name="s" endpoints="(0,0) (1,3)"/><line name="c" parallelTo="$s"/></graph>
expect: { references: [{ ref: $a.slope, value: 2 }, { ref: $b.slope, value: -0.5 }, { ref: $c.slope, value: 3 }] }
expectedFailures:
    cells:
        ref: "#5794"
        reason: "a ray gives no direction"
        fails:
            - 'after the load: $a.slope is'
            - 'after the load: $b.slope is'
            - 'after the load: unexpected warning doenet-w0203 at "$r"'
            - 'after the load: unexpected warning doenet-w0203 at "$r"'
```

### line.overspecified: what two points leave unused is ignored, with a warning

**Statement.** Two points define a line, and so does an equation: what is written beside them is
ignored, with a warning at it (DIAGNOSTICS-2.8). An equation wins over `through` and `slope`, and
two points over `slope`. Points in `through` past the second are ignored too, with a warning at
`through`.

```yaml case
name: a slope beside two points, and through or a slope beside an equation, are ignored with a warning
doenetML: |
    <graph>
      <line name="a" slope="-3" through="(-1,1) (8,4)"/>
      <line name="b" equation="y=x" through="(0,1) (1,3)"/>
      <line name="c" equation="y=x" slope="5"/>
    </graph>
expect:
    renders:
        a: { points: [[-1, 1], [8, 4]] }
    references:
        - { ref: $a.slope, value: "1/3" }
        - { ref: $b.slope, value: 1 }
        - { ref: $c.slope, value: 1 }
    diagnostics:
        - { level: warning, marks: 'slope="-3"' }
        - { level: warning, marks: 'through="(0,1) (1,3)"' }
        - { level: warning, marks: 'slope="5"' }
expectedFailures:
    js:
        ref: "#4071"
        reason: "ignored with no diagnostic"
        fails:
            - 'after the load: no warning at "slope=\"-3\""'
            - 'after the load: no warning at "through=\"(0,1) (1,3)\""'
            - 'after the load: no warning at "slope=\"5\""'
```

```yaml case
name: a third point is ignored, with a warning
doenetML: <graph><line name="l" through="(0,1) (1,3) (2,8)"/></graph>
expect:
    shows: "[graph: line]"
    renders:
        l: { points: [[0, 1], [1, 3]] }
    diagnostics:
        - { level: warning, marks: 'through="(0,1) (1,3) (2,8)"' }
expectedFailures:
    js:
        ref: "#4071"
        reason: "ignored with no diagnostic"
        fails:
            - 'after the load: no warning at "through=\"(0,1) (1,3) (2,8)\""'
```

### line.point-not-a-point: a point written as a number is an error; one written as a symbol keeps its math

**Statement.** A point of `through` is a point. One written as a number (`through="(1,2) 3"`) is an
error at `through`; the line is still made, with that point blank, not drawn (DIAGNOSTICS-2.8,
DIAGNOSTICS-2.5), as a polygon's vertex (polygon.vertex-not-a-point). One written as a symbol or
another math that isn't a point (`through="A B"`) keeps its math, isn't drawn, and has no
diagnostic. A point with a coordinate that isn't a number (`(a,2)`) keeps it. A point written from
a reference that names nothing is blank, with the error at the reference (DIAGNOSTICS-2.7), and a
point written with a blank coordinate (`( , )`, `(,5)`) is blank there, with a warning at `through`
(DIAGNOSTICS-2.1): the line isn't drawn.

```yaml case
name: a point written as a number is an error at through, and the point is blank
doenetML: <graph><line name="l" through="(1,2) 3"/></graph>
expect:
    shows: "[graph: line] ⟦⟧"
    renders:
        l: { points: [[1, 2], [null, null]] }
    diagnostics:
        - { level: error, marks: 'through="(1,2) 3"' }
expectedFailures:
    js:
        ref: "#4070"
        reason: "the number is read as the point (3, 0), with no diagnostic"
        fails:
            - "after the load: shows"
            - "after the load: renders l: points"
            - 'after the load: no error at "through=\"(1,2) 3\""'
```

```yaml case
name: points written as symbols keep their math, with no diagnostic
doenetML: <graph><line name="l" through="A B"/></graph>
expect:
    shows: "[graph: line]"
    references:
        - { ref: "$l.points[1]", value: A }
        - { ref: "$l.points[2]", value: B }
expectedFailures:
    js:
        ref: "#4070"
        reason: "a warning at the whole tag that the points need two coordinates"
        fails:
            - 'after the load: unexpected warning doenet-w0002 at "<line name=\"l\"'
```

```yaml case
name: a point with a coordinate that isn't a number keeps it
doenetML: <graph><line name="l" through="(a,2) (3,4)"/></graph>
expect:
    references:
        - { ref: "$l.points[1]", value: "(a,2)" }
        - { ref: "$l.points[2]", value: "(3,4)" }
```

```yaml case
name: a point from a reference that names nothing, and a point written blank, with a warning, are blank
doenetML: |
    <graph>
      <line name="l" through="$P (1,2)"/>
      <line name="m" through="( , ) (1,2)"/>
    </graph>
expect:
    shows: "[graph: line, line] ⟦⟧"
    renders:
        l: { points: [[null, null], [1, 2]] }
        m: { points: [[null, null], [1, 2]] }
    diagnostics:
        - { level: error, marks: $P }
        - { level: warning, marks: 'through="( , ) (1,2)"' }
expectedFailures:
    js:
        ref: "#4064, #5482"
        reason: "the point that names nothing is drawn at (0, 0), and no warning at a point written with a blank coordinate"
        fails:
            - "after the load: renders l: points"
            - 'after the load: no warning at "through=\"( , ) (1,2)\""'
    cells:
        ref: "#5482"
        reason: "no warning at a point written with a blank coordinate"
        fails:
            - 'after the load: no warning at "through=\"( , ) (1,2)\""'
```

```yaml case
name: a through whose points or coordinate an input gives is an info at load, and the line has a slope once both are points of numbers
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="a"/><mathInput name="b" prefill="(0,0)"/><mathInput name="c"/>
    <graph><line name="l" through="$a $b"/><line name="m" through="($c,1) (2,3)"/></graph><p name="p">$l.slope</p>
expect:
    showsOf: [{ name: p, shows: "＿" }]
    diagnostics:
        - { level: info, marks: 'through="$a $b"' }
        - { level: info, marks: 'through="($c,1) (2,3)"' }
steps:
    - { do: typeMath, name: a, value: "(3,6)", expect: { showsOf: [{ name: p, shows: "2" }] } }
    - { do: typeMath, name: c, value: "1", expect: { references: [{ ref: $m.slope, value: 2 }] } }
    - { do: typeMath, name: a, value: "", expect: { showsOf: [{ name: p, shows: "＿" }] } }
expectedFailures:
    js:
        ref: "#3949, #4168"
        reason: "no info where a reader could cause it, and the slope of a line with a blank point isn't a blank"
        fails:
            - 'after the load: p shows'
            - 'after step 3 (typeMath): p shows'
            - 'no info at "through=\"$a $b\""'
            - 'no info at "through=\"($c,1) (2,3)\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "through=\"$a $b\""'
            - 'no info at "through=\"($c,1) (2,3)\""'
```

### line.dimensions: a line's points may have three coordinates

**Statement.** A line whose points have three coordinates is three-dimensional: its
`numDimensions` is 3. Points of different dimensions are padded with 0 to the larger, with a
warning at `through`, as a polygon's vertices are (polygon.dimensions). An equation, a slope and
intercepts are a two-dimensional line's.

```yaml case
name: a line in three dimensions
doenetML: <graph><line name="l" through="(1,2,3) (4,5,6)"/></graph>
expect:
    references:
        - { ref: $l.numDimensions, value: 3 }
        - { ref: "$l.points[2][3]", value: 6 }
```

```yaml case
name: a point with two coordinates beside one with three is padded, with a warning
doenetML: <graph><line name="l" through="(1,2) (4,5,6)"/></graph>
expect:
    references:
        - { ref: $l.numDimensions, value: 3 }
        - { ref: "$l.points[1][3]", value: 0 }
    diagnostics:
        - { level: warning, marks: 'through="(1,2) (4,5,6)"' }
expectedFailures:
    js:
        ref: "#4072"
        reason: "padded with no warning"
        fails:
            - 'after the load: no warning at "through=\"(1,2) (4,5,6)\""'
```

### line.not-a-line: an equation that isn't a line is a blank line, with a warning, or an error at `equation`

**Statement.** An equation that isn't linear in the line's variables (`y = x^2`), or that holds
for every point or for none (`1 = 2`), gives no line: the line is blank, not drawn, and its
measures are blank. So does one that doesn't parse (`/2`). Written as the line's content it is a
warning at the line, and as `equation` an error at the attribute (DIAGNOSTICS-2.1).

```yaml case
name: an equation that isn't linear is a blank line, with a warning at the line
doenetML: |
    <graph><line name="l">y = x^2</line></graph>
    <p name="p">$l.slope</p>
expect:
    shows: "[graph: line] ＿"
    diagnostics:
        - { level: warning, marks: "<line name=\"l\">y = x^2</line>" }
expectedFailures:
    js:
        ref: "#4168"
        reason: "the slope of an equation that is no line is 0, not blank"
        fails:
            - "after the load: shows"
```

```yaml case
name: an equation that holds for no point is a blank line, with a warning at the line
doenetML: |
    <graph><line name="l">1 = 2</line></graph>
    <p name="p">$l.slope</p>
expect:
    shows: "[graph: line] ＿"
    diagnostics:
        - { level: warning, marks: "<line name=\"l\">1 = 2</line>" }
expectedFailures:
    js:
        ref: "#4168"
        reason: "the slope of an equation that is no line is NaN, not blank"
        fails:
            - "after the load: shows"
```

```yaml case
name: an equation that holds for every point is a blank line, with a warning at the line
doenetML: |
    <graph><line name="l">0 = 0</line></graph>
    <p name="p">$l.slope</p>
expect:
    shows: "[graph: line] ＿"
    diagnostics:
        - { level: warning, marks: "<line name=\"l\">0 = 0</line>" }
expectedFailures:
    js:
        ref: "#4168"
        reason: "the slope of an equation that is no line is NaN, not blank"
        fails:
            - "after the load: shows"
```

```yaml case
name: an equation that doesn't parse is a blank line, with a warning at a line written as it, and an error at the attribute
doenetML: |
    <graph>
      <line name="a">/2</line>
      <line name="b" equation="/2"/>
    </graph>
    <p>after</p>
    <p name="p">$a.coeff0, $b.coeffVar1</p>
expect:
    shows: "[graph: line, line] ⟦⟧ after ＿, ＿"
    diagnostics:
        - { level: warning, marks: "<line name=\"a\">/2</line>" }
        - { level: error, marks: 'equation="/2"' }
expectedFailures:
    js:
        ref: "#5234, #2581"
        reason: "no diagnostic"
        fails:
            - "after the load: shows"
            - 'after the load: no warning at "<line name=\"a\">/2</line>"'
            - 'after the load: no error at "equation=\"/2\""'
    cells:
        ref: "#5234"
        reason: "a warning, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "equation=\"/2\""'
            - 'after the load: unexpected warning doenet-w0004 at "equation=\"/2\""'
```

```yaml case
principle: DIAGNOSTICS-2.5
name: an equation from a reference that names nothing is a blank line, and the error box is below the graph
doenetML: |
    <graph>
      <line name="a">$nothing1</line>
      <line name="b" equation="$nothing2"/>
    </graph>
    <p name="p">$a.coeff0, $a.coeffVar1, $b.coeff0, $b.coeffVar2</p>
    <p>after</p>
expect:
    shows: "[graph: line, line] ⟦e0104⟧ ⟦e0104⟧ ＿, ＿, ＿, ＿ after"
    diagnostics:
        - { level: error, marks: $nothing1 }
        - { level: error, marks: $nothing2 }
```

```yaml case
name: an equation attribute that isn't linear, or that holds for no point or for every point, is an error at it
principle: DIAGNOSTICS-2.8
doenetML: |
    <graph><line name="a" equation="y=x^2"/><line name="b" equation="1=2"/><line name="c" equation="0=0"/></graph><p>after</p>
expect:
    shows: "[graph: line, line, line] ⟦⟧⟦⟧⟦⟧ after"
    diagnostics:
        - { level: error, marks: 'equation="y=x^2"' }
        - { level: error, marks: 'equation="1=2"' }
        - { level: error, marks: 'equation="0=0"' }
expectedFailures:
    js:
        ref: "#5234"
        reason: "a warning at the line, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "equation=\"y=x^2\""'
            - 'after the load: no error at "equation=\"1=2\""'
            - 'after the load: no error at "equation=\"0=0\""'
            - 'after the load: unexpected warning doenet-w0004 at "<line name=\"a\" equation=\"y=x^2\"/>"'
            - 'after the load: unexpected warning doenet-w0004 at "<line name=\"b\" equation=\"1=2\"/>"'
            - 'after the load: unexpected warning doenet-w0004 at "<line name=\"c\" equation=\"0=0\"/>"'
    cells:
        ref: "#5234"
        reason: "a warning, with no error box"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "equation=\"y=x^2\""'
            - 'after the load: no error at "equation=\"1=2\""'
            - 'after the load: no error at "equation=\"0=0\""'
            - 'after the load: unexpected warning doenet-w0004 at "equation=\"y=x^2\""'
            - 'after the load: unexpected warning doenet-w0004 at "equation=\"1=2\""'
            - 'after the load: unexpected warning doenet-w0004 at "equation=\"0=0\""'
```

```yaml case
name: an equation whose coefficient an input gives, which may make it no line, is an info at load, and the line has no slope while it isn't one
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="a" prefill="x"/><graph><line name="l" equation="y=$a x"/></graph><p name="p">$l.slope</p>
expect:
    showsOf: [{ name: p, shows: "＿" }]
    diagnostics:
        - { level: info, marks: 'equation="y=$a x"' }
steps:
    - { do: typeMath, name: a, value: "2", expect: { showsOf: [{ name: p, shows: "2" }] } }
    - { do: typeMath, name: a, value: "x", expect: { showsOf: [{ name: p, shows: "＿" }] } }
expectedFailures:
    js:
        ref: "#3949, #4168"
        reason: "no info at load, only one at the line while it isn't one, and the slope is then 0"
        fails:
            - 'after the load: p shows'
            - 'after step 2 (typeMath): p shows'
            - 'no info at "equation=\"y=$a x\""'
            - 'after the load: unexpected info doenet-w0004 at "<line name=\"l\" equation=\"y=$a x\"/>"'
            - 'after step 2 (typeMath): unexpected info doenet-w0004 at "<line name=\"l\" equation=\"y=$a x\"/>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "equation=\"y=$a x\""'
```

### line.empty-attribute: an empty `slope` or `equation` is as if not written; an empty `through` is no points

**Statement.** An empty `slope` or `equation` (`slope=""`) is read as not written, with a warning at
it (DIAGNOSTICS-2.8, whose cases have a line with only an empty `slope` or `equation`): the line is
the one the rest of what is written makes. An empty `through` (`through=""`) is a list of no points,
a value a line takes, with no diagnostic: the points it lacks come from line.defaults, as for any
list too short to make a line, so it is the line written with no points. A `slope` or `equation`
written as a reference that is blank for now (an empty input) is blank until it has a value: the
line isn't drawn, and once the value is there, the line is drawn from it. A `slope` or an `equation`
a reader can clear has an info at it, at load (DIAGNOSTICS-2.9).

```yaml case
name: an empty slope beside a point, and an empty equation beside two points, are as if not written, with a warning
doenetML: |
    <graph>
      <line name="l" through="(1,2)" slope=""/>
      <line name="m" equation="" through="(1,2) (3,5)"/>
    </graph>
expect:
    renders:
        l: { points: [[1, 2], [0, 0]] }
        m: { points: [[1, 2], [3, 5]] }
    diagnostics:
        - { level: warning, marks: 'slope=""' }
        - { level: warning, marks: 'equation=""' }
expectedFailures:
    js:
        ref: "#4169"
        reason: "each empty attribute is read as a blank, with no warning: the second point, and the other line, are blank"
        fails:
            - "after the load: renders l: points"
            - "after the load: renders m: points"
            - 'after the load: no warning at "slope=\"\""'
            - 'after the load: no warning at "equation=\"\""'
```

```yaml case
# Pinning: what an empty list makes is decided on #3250 (a list of no points, with no diagnostic);
# the points it lacks come from line.defaults, which is pinned there. Both cores agree.
name: an empty through is no points, with no diagnostic
doenetML: |
    <graph>
      <line name="l" through=""/>
      <line name="m" through="" slope="2"/>
    </graph>
expect:
    renders:
        l: { points: [[1, 0], [0, 0]] }
        m: { points: [[0, 0], [0.4472135954999579, 0.8944271909999159]] }
```

```yaml case
name: a slope and an equation from an empty input are blank until they have a value
doenetML: |
    <mathInput name="ms"/>
    <mathInput name="me"/>
    <graph>
      <line name="l" through="(1,2)" slope="$ms"/>
      <line name="m" equation="$me"/>
    </graph>
expect:
    renders:
        l: { points: [[1, 2], [null, null]] }
        m: { points: [[null, null], [null, null]] }
    diagnostics:
        - { level: info, marks: 'slope="$ms"' }
        - { level: info, marks: 'equation="$me"' }
steps:
    - do: typeMath
      name: ms
      value: "0"
      expect:
          renders:
              l: { points: [[1, 2], [2, 2]] }
    - do: typeMath
      name: me
      value: "y=3x"
      expect:
          references:
              - { ref: $m.slope, value: 3 }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "slope=\"$ms\""'
            - 'no info at "equation=\"$me\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "slope=\"$ms\""'
            - 'no info at "equation=\"$me\""'
```

### line.degenerate: a line through one point twice is no line, with a warning or an info

**Statement.** Two points that are the same define no line: the line isn't drawn, and its `slope`,
`equation` and intercepts are blank (VALUES-1.2). When the points are the same at load and nothing
can change that, it is a warning at `through`; when a reader could separate them, by any drag, an
info there, which stays once they differ (DIAGNOSTICS-2.9). When they differ at load, it is an info
only where a reader can set the coordinates exactly (an input, a slider, a button, a grid they are
constrained or attracted to); points that only free drags could bring together have no diagnostic.

```yaml case
name: a line through one point twice, written, is no line, with a warning
doenetML: |
    <graph><line name="l" through="(1,2) (1,2)"/></graph>
    <p name="p">$l.slope</p>
    <p name="q">$l.equation</p>
    <p name="xi">$l.xIntercept</p>
    <p name="yi">$l.yIntercept</p>
expect:
    showsOf:
        - { name: p, shows: "＿" }
        - { name: q, shows: "＿" }
        - { name: xi, shows: "＿" }
        - { name: yi, shows: "＿" }
    diagnostics:
        - { level: warning, marks: 'through="(1,2) (1,2)"' }
expectedFailures:
    js:
        ref: "#4168"
        reason: "the slope and the intercepts are NaN, and there is no diagnostic"
        fails:
            - "after the load: p shows"
            - "after the load: xi shows"
            - "after the load: yi shows"
            - 'after the load: no warning at "through=\"(1,2) (1,2)\""'
```

```yaml case
name: a line through two points at one place at load, which a reader can drag apart, is no line, with an info, which stays once they are apart
doenetML: |
    <graph>
      <point name="A">(1,2)</point>
      <point name="B">(1,2)</point>
      <line name="l" through="$A $B"/>
    </graph>
    <p name="p">$l.slope</p>
expect:
    showsOf:
        - { name: p, shows: "＿" }
    diagnostics:
        - { level: info, marks: 'through="$A $B"' }
steps:
    - do: drag
      name: B
      to: [3, 5]
      expect:
          references:
              - { ref: $l.slope, value: 1.5 }
    - do: drag
      name: B
      to: [1, 2]
      expect:
          showsOf:
              - { name: p, shows: "＿" }
expectedFailures:
    js:
        ref: "#4168"
        reason: "the slope is NaN, and there is no diagnostic"
        fails:
            - 'after the load: p shows'
            - 'after step 2 (drag): p shows'
            - 'no info at "through=\"$A $B\""'
    cells:
        ref: "#4168"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "through=\"$A $B\""'
```

```yaml case
name: a line through two points at different places has no diagnostic where only free drags could bring them together, and an info where an input sets a coordinate
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="x" prefill="3"/>
    <graph>
      <point name="A">(1,2)</point>
      <point name="B">(3,4)</point>
      <point name="C">($x,2)</point>
      <line name="l" through="$A $B"/>
      <line name="m" through="$A $C"/>
    </graph>
    <p name="p">$l.slope|$m.slope</p>
expect:
    showsOf:
        - { name: p, shows: "1|0" }
    diagnostics:
        - { level: info, marks: 'through="$A $C"' }
        - { level: info, marks: '<point name="C">($x,2)</point>' }
steps:
    - { do: typeMath, name: x, value: "1", expect: { showsOf: [{ name: p, shows: "1|＿" }] } }
    - { do: typeMath, name: x, value: "5", expect: { showsOf: [{ name: p, shows: "1|0" }] } }
expectedFailures:
    js:
        ref: "#3949, #4168"
        reason: "no info at load where a reader could put both points at one place, and the slope is NaN when they are"
        fails:
            - 'no info at "through=\"$A $C\""'
            - 'no info at "<point name=\"C\">($x,2)</point>"'
            - "after step 1 (typeMath): p shows"
    cells:
        ref: "#4168, #5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "through=\"$A $C\""'
            - 'no info at "<point name=\"C\">($x,2)</point>"'
```

```yaml case
name: a line through two points at different places held to a grid has an info, as a reader can put both at one place
principle: DIAGNOSTICS-2.9
doenetML: |
    <graph>
      <point name="A">(1,2)<constrainToGrid/></point>
      <point name="B">(3,4)<constrainToGrid/></point>
      <line name="l" through="$A $B"/>
    </graph>
    <p name="p">$l.slope</p>
expect:
    showsOf:
        - { name: p, shows: "1" }
    diagnostics:
        - { level: info, marks: 'through="$A $B"' }
steps:
    - { do: drag, name: B, to: [1.1, 2.1], expect: { showsOf: [{ name: p, shows: "＿" }] } }
    - { do: drag, name: B, to: [2.9, 2.1], expect: { showsOf: [{ name: p, shows: "0" }] } }
expectedFailures:
    js:
        ref: "#3949, #4168"
        reason: "no info at load where a reader could put both points at one place, and the slope is NaN when they are"
        fails:
            - 'no info at "through=\"$A $B\""'
            - 'after step 1 (drag): p shows'
    cells:
        ref: "#4168"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "through=\"$A $B\""'
```

## Properties

### line.properties: its points, slope, equation, intercepts and coefficients

**Statement.** A line's properties (PROPERTIES-1.1) are `points`, the two points it is written
through, an index reaching one point and a second index one coordinate (`$l.points[2]`,
`$l.points[2][1]`, PROPERTIES-1.5); `numDimensions`; `slope`, the rise over the run between its two
points, the same whichever is first (a vertical line's is `Infinity`, never `-Infinity`, however the
line is written: through two points in either order, or as any equation of it, since a line has no
direction); `equation`, an equation of the line; `xIntercept` and `yIntercept`; `coeff0`,
`coeffVar1` and `coeffVar2`, the constant and the coefficients of the two variables of the equation
written as `coeffVar1·x + coeffVar2·y + coeff0 = 0`; and `variables`. A line through two points has
the equation `0 = A x + B y + C` (`0 = -3 x + 2 y - 1` through `(1,2)` and `(3,5)`). Whether a value
worked out from numbers is written exactly or as a decimal is open (#4066), so the cases check
values compared as math, and equations shown only where both are written the same. A line has no
`value`.

```yaml case
# Pinning: no principle decides which of a line's equations is its `equation` when it is written
# through two points; both cores give `0 = A x + B y + C`, as here.
name: the points, the slope, the equation, the intercepts and the coefficients
doenetML: |
    <graph><line name="l" through="(1,2) (3,5)"/></graph>
    <p name="pp">$l.points</p>
    <p name="pe">$l.equation</p>
    <p name="pv">$l.variables</p>
expect:
    showsOf:
        - { name: pp, shows: "(1,2), (3,5)" }
        - { name: pe, shows: "0 = -3 x + 2 y - 1" }
        - { name: pv, shows: "x, y" }
    references:
        - { ref: $l.slope, value: 1.5 }
        - { ref: "$l.points[1]", value: "(1,2)" }
        - { ref: "$l.points[2]", value: "(3,5)" }
        - { ref: "$l.points[2][2]", value: 5 }
        - { ref: $l.numDimensions, value: 2 }
        - { ref: $l.equation, value: "0 = -3x + 2y - 1" }
        - { ref: $l.xIntercept, value: "-1/3" }
        - { ref: $l.yIntercept, value: 0.5 }
        - { ref: $l.coeff0, value: -1 }
        - { ref: $l.coeffVar1, value: -3 }
        - { ref: $l.coeffVar2, value: 2 }
```

```yaml case
name: a vertical line's slope is Infinity however it is written
doenetML: |
    <graph>
      <line name="u" through="(1,2) (1,5)"/>
      <line name="d" through="(1,5) (1,2)"/>
      <line name="a" equation="x = 3"/>
      <line name="b" equation="3 = x"/>
      <line name="c" equation="-5x - 15 = 0"/>
      <line name="e" equation="0 = x - 3"/>
    </graph>
expect:
    references:
        - { ref: $u.slope, value: .inf }
        - { ref: $d.slope, value: .inf }
        - { ref: $a.slope, value: .inf }
        - { ref: $b.slope, value: .inf }
        - { ref: $c.slope, value: .inf }
        - { ref: $e.slope, value: .inf }
expectedFailures:
    js:
        ref: "#4423"
        reason: "the slope is -Infinity through two points going down, and for x = 3 and 0 = x - 3"
        fails:
            - "after the load: $d.slope is"
            - "after the load: $a.slope is"
            - "after the load: $e.slope is"
```

```yaml case
name: a point extending a line's point is drawn there
doenetML: |
    <graph>
      <line name="l" through="(0,0) (4,2)"/>
      <point name="P" extend="$l.points[2]"/>
    </graph>
expect:
    renders:
        P: { coords: [4, 2] }
```

```yaml case
name: a line has no value
doenetML: <graph><line name="l"/></graph><p>$l.value</p>
expect:
    shows: "[graph] ⟦⟧"
    diagnostics:
        - { level: error, marks: $l.value }
```

### line.attribute-properties: `draggable` and `labelPosition` are properties

**Statement.** A line's `draggable` is a property too, a boolean, the attribute's value
(PROPERTIES-2.1), true unless written; so is `labelPosition`, in lowercase, `center` unless
written.

```yaml case
name: attributes read as properties
doenetML: |
    <graph>
      <line name="a"/>
      <line name="b" draggable="false" labelPosition="upperLeft"/>
    </graph>
expect:
    references:
        - { ref: $a.draggable, value: true }
        - { ref: $b.draggable, value: false }
        - { ref: $a.labelPosition, value: center }
        - { ref: $b.labelPosition, value: upperleft }
```

### line.style-description: its style in words

**Statement.** A line's style is described in words as any object's is (INHERITANCE-1.14): its
`styleDescription` is `thick blue` for style 1, and its `styleDescriptionWithNoun` `thick blue line`.

```yaml case
name: style 1, style 2, and a thin dashed line
doenetML: |
    <graph>
      <line name="a"/>
      <line name="b" styleNumber="2"/>
      <line name="c" lineWidth="1" lineStyle="dashed"/>
    </graph>
    <p name="pa">$a.styleDescription | $a.styleDescriptionWithNoun</p>
    <p name="pb">$b.styleDescription</p>
    <p name="pc">$c.styleDescription | $c.styleDescriptionWithNoun</p>
expect:
    showsOf:
        - { name: pa, shows: "thick blue | thick blue line" }
        - { name: pb, shows: "red" }
        - { name: pc, shows: "thin dashed blue | thin dashed blue line" }
```

```yaml case
principle: INHERITANCE-1.5
name: a line drawn as text reports the text and background colors of a style defined in setup, and of a styleNumber that changes
doenetML: |
    <setup>
      <styleDefinition styleNumber="2" textColor="green"/>
      <styleDefinition styleNumber="3" textColor="red" backgroundColor="blue"/>
    </setup>
    <mathInput name="sn" prefill="1"/>
    <p><line name="a">y = x</line></p>
    <p><line name="b" styleNumber="2">y = 2x</line></p>
    <p><line name="c" styleNumber="$sn">y = 3x</line></p>
expect:
    references:
        - { ref: $a.textColor, value: blue }
        - { ref: $a.backgroundColor, value: none }
        - { ref: $a.textStyleDescription, value: blue }
        - { ref: $b.textColor, value: green }
        - { ref: $b.backgroundColor, value: none }
        - { ref: $b.textStyleDescription, value: green }
        - { ref: $c.textColor, value: blue }
        - { ref: $c.backgroundColor, value: none }
        - { ref: $c.textStyleDescription, value: blue }
    diagnostics:
        - { level: info, marks: 'styleNumber="2"' }
        - { level: info, marks: 'styleNumber="$sn"' }
steps:
    - do: typeMath
      name: sn
      value: "2"
      expect:
          references:
              - { ref: $a.textColor, value: blue }
              - { ref: $a.backgroundColor, value: none }
              - { ref: $a.textStyleDescription, value: blue }
              - { ref: $b.textColor, value: green }
              - { ref: $b.backgroundColor, value: none }
              - { ref: $b.textStyleDescription, value: green }
              - { ref: $c.textColor, value: green }
              - { ref: $c.backgroundColor, value: none }
              - { ref: $c.textStyleDescription, value: green }
          diagnostics:
              - { level: info, marks: 'styleNumber="2"' }
              - { level: info, marks: 'styleNumber="$sn"' }
    - do: typeMath
      name: sn
      value: "3"
      expect:
          references:
              - { ref: $a.textColor, value: blue }
              - { ref: $a.backgroundColor, value: none }
              - { ref: $a.textStyleDescription, value: blue }
              - { ref: $b.textColor, value: green }
              - { ref: $b.backgroundColor, value: none }
              - { ref: $b.textStyleDescription, value: green }
              - { ref: $c.textColor, value: red }
              - { ref: $c.backgroundColor, value: blue }
              - { ref: $c.textStyleDescription, value: red with a blue background }
          diagnostics:
              - { level: info, marks: 'styleNumber="2"' }
              - { level: info, marks: 'styleNumber="$sn"' }
```

## Outside a graph

### line.outside-graph: outside a graph a line shows its equation

**Statement.** Outside a graph a line is shown as its equation, at the document's top level and in
a paragraph alike, with no diagnostic: unlike a shape that draws nothing there (DIAGNOSTICS-2.1),
it shows something. A reference to a line, `$l`, shows its equation too, and where a math is read
(`<math>$l</math>`, a list of maths, LISTS-2.8) the line is its equation.

```yaml case
name: a line at the top level, in a paragraph, and a reference to one show the equation
doenetML: |
    <line name="l" through="(1,2) (3,5)"/>
    <p>a <line through="(0,0) (1,1)"/> b</p>
    <p>$l</p>
expect:
    shows: "0 = -3 x + 2 y - 1 a 0 = -x + y b 0 = -3 x + 2 y - 1"
```

```yaml case
name: a line where a math is read is its equation
doenetML: |
    <graph><line name="l" through="(1,2) (3,5)"/></graph>
    <p><math name="m">$l</math></p>
expect:
    shows: "[graph: line] 0 = -3 x + 2 y - 1"
```

```yaml case
name: a line written as an equation, outside a graph, shows it as written
doenetML: <line>y = 2x - 4</line>
expect:
    shows: "y = 2 x - 4"
```

## Drawing

### line.not-filled: a line isn't filled

**Statement.** A line is drawn in its style (INHERITANCE-1.11). It has no `filled`: written, it is
an attribute the tag doesn't have (DIAGNOSTICS-2.8).

```yaml case
name: filled isn't an attribute of a line
doenetML: <graph><line name="l" filled through="(0,0) (1,1)"/></graph>
expect:
    shows: "[graph: line] ⟦⟧"
    renders:
        l: { points: [[0, 0], [1, 1]] }
    diagnostics:
        - { level: error, marks: filled }
expectedFailures:
    js:
        ref: "#2825"
        reason: "no error box after a tag with an attribute in error"
        fails:
            - "after the load: shows"
```

### line.label-position: `labelPosition` places the label along the line

**Statement.** A line is labeled as every object is (INHERITANCE-1.9), by a `<label>` child or, with
`labelIsName`, by its name. `labelPosition` says where the label is drawn: `center` (the default),
`upperRight`, `upperLeft`, `lowerRight`, `lowerLeft`, `top`, `bottom`, `left` or `right`, in any
case, whether the line is written through points or as an equation. It may come from a reference,
and the label moves when the reference changes. A reference that is blank for now (a choice input
with nothing chosen) is read as not written: the label is drawn at the center, with an info at
`labelPosition`, at load, which stays once it has a value (DIAGNOSTICS-2.8, DIAGNOSTICS-2.9).
Another value written in the DoenetML is invalid, an error at `labelPosition`, and the label is
drawn at the center (DIAGNOSTICS-2.8). A line has no `label` attribute: written, it is an attribute
the tag doesn't have.

```yaml case
name: the default and every position written
doenetML: |
    <graph>
      <line name="a" through="(0,1) (1,1)"><label>a</label></line>
      <line name="b" through="(0,2) (1,2)" labelPosition="upperLeft"><label>b</label></line>
      <line name="c" through="(0,3) (1,3)" labelPosition="BOTTOM"><label>c</label></line>
      <line name="d" through="(0,4) (1,4)" labelPosition="lowerRight"><label>d</label></line>
      <line name="e" through="(0,5) (1,5)" labelPosition="right"><label>e</label></line>
      <line name="f" through="(0,6) (1,6)" labelPosition="upperright"><label>f</label></line>
      <line name="g" through="(0,7) (1,7)" labelPosition="lowerLeft"><label>g</label></line>
      <line name="h" through="(0,8) (1,8)" labelPosition="top"><label>h</label></line>
      <line name="i" through="(0,9) (1,9)" labelPosition="left"><label>i</label></line>
      <line name="j" through="(0,10) (1,10)" labelPosition="Center"><label>j</label></line>
    </graph>
expect:
    renders:
        a: { label: a, labelPosition: center }
        b: { label: b, labelPosition: upperleft }
        c: { labelPosition: bottom }
        d: { labelPosition: lowerright }
        e: { labelPosition: right }
        f: { labelPosition: upperright }
        g: { labelPosition: lowerleft }
        h: { labelPosition: top }
        i: { labelPosition: left }
        j: { labelPosition: center }
```

```yaml case
name: a line written as an equation, labeled by its name, places its label too
doenetML: |
    <graph>
      <line name="l" labelIsName labelPosition="upperLeft">y = 2x + 1</line>
      <line name="m" equation="x + y = 0" labelPosition="lowerRight"><label><m>m</m></label></line>
    </graph>
expect:
    renders:
        l: { label: l, labelPosition: upperleft }
        m: { label: '\(m\)', labelHasLatex: true, labelPosition: lowerright }
```

```yaml case
name: labelPosition from a text input or a choice input follows it, and a label from a text input follows it
doenetML: |
    <textInput name="pos" prefill="left"/>
    <textInput name="lab" prefill="line"/>
    <choiceInput name="cpos" inline preselectChoice="1">
      <choice>upperRight</choice>
      <choice>upperLeft</choice>
    </choiceInput>
    <graph>
      <line name="l" through="(0,0) (1,1)" labelPosition="$pos"><label>L</label></line>
      <line name="m" through="(0,1) (1,2)" labelPosition="$cpos"><label>$lab</label></line>
    </graph>
expect:
    renders:
        l: { label: L, labelPosition: left }
        m: { label: line, labelPosition: upperright }
    diagnostics:
        - { level: info, marks: 'labelPosition="$pos"' }
steps:
    - do: typeText
      name: pos
      value: lowerRight
      expect:
          renders:
              l: { labelPosition: lowerright }
    - do: typeText
      name: lab
      value: l
      expect:
          renders:
              m: { label: l }
    - do: choose
      name: cpos
      text: upperLeft
      expect:
          renders:
              m: { label: l, labelPosition: upperleft }
    - do: choose
      name: cpos
      text: upperRight
      expect:
          renders:
              m: { label: l, labelPosition: upperright }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "labelPosition=\"$pos\""'
    cells:
        ref: "#4210"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "labelPosition=\"$pos\""'
```

```yaml case
name: a labelPosition from a choice input with nothing chosen is read as not written, with an info, which stays once a choice is made
doenetML: |
    <choiceInput name="ci" inline><choice>left</choice><choice>right</choice></choiceInput>
    <graph><line name="l" through="(0,0) (1,1)" labelPosition="$ci"><label>L</label></line></graph>
expect:
    renders:
        l: { label: L, labelPosition: center }
    diagnostics:
        - { level: info, marks: labelPosition="$ci" }
steps:
    - do: choose
      name: ci
      text: right
      expect:
          renders:
              l: { label: L, labelPosition: right }
expectedFailures:
    js:
        ref: "#4210"
        reason: "an info at the whole tag, not at the attribute, which stays once a choice is made"
        fails:
            - 'no info at "labelPosition=\"$ci\""'
            - 'unexpected info doenet-i0048 at "<line name=\"l\" through=\"(0,0) (1,1)\" labelPosition=\"$ci\"><label>L</label></line>"'
    cells:
        ref: "#4210"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "labelPosition=\"$ci\""'
```

```yaml case
name: the label stays where it is placed when the line is dragged
doenetML: |
    <graph><line name="l" through="(0,0) (1,1)" labelPosition="bottom"><label>L</label></line></graph>
expect:
    renders:
        l: { label: L, labelPosition: bottom }
steps:
    - do: drag
      name: l
      to: [[1, 0], [2, 1]]
      expect:
          renders:
              l: { points: [[1, 0], [2, 1]], label: L, labelPosition: bottom }
```

```yaml case
name: a labelPosition that isn't one is an error at it, and the label is drawn at the center
doenetML: <graph><line name="l" through="(0,0) (1,1)" labelPosition="middle"><label>L</label></line></graph>
expect:
    shows: "[graph: line] ⟦⟧"
    renders:
        l: { label: L, labelPosition: center }
    diagnostics:
        - { level: error, marks: labelPosition="middle" }
expectedFailures:
    js:
        ref: "#3072"
        reason: "an info at the whole tag, not an error at the attribute"
        fails:
            - "after the load: shows"
            - 'after the load: no error at "labelPosition=\"middle\""'
            - 'after the load: unexpected info doenet-i0048 at "<line name=\"l\"'
```

```yaml case
name: label isn't an attribute of a line
doenetML: <graph><line name="l" label="att" through="(0,0) (1,1)"/></graph>
expect:
    shows: "[graph: line] ⟦⟧"
    renders:
        l: { label: "" }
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

### line.drag: a reader drags the whole line, which moves without turning

**Statement.** A line in a graph is dragged whole: it moves by a translation, keeping its direction
(INTERACTION-1.4). What it is written from takes the move (INTERACTION-1.2): points written as
`through` move by the same amount, and so do the points they are written from; a line written with a
point and a `slope` keeps its slope, and its point moves, and a slope written from an input still
sets it after the drag; a line written as an equation takes the equation of the line where it is
dropped, and an equation written from an input is written back to it. Since the line doesn't turn,
only the equation's constant changes, never the coefficients of its variables, whether or not they
could: dragging `<line equation="$a x + $b y = $c"/>` changes `c` alone, and `<line>y=$n</line>`
changes `n` (INTERACTION-1.2). An equation written with no constant gains one: `y = 2x` dragged up
by 1 is `y = 2x + 1`, and so is `y = $a x` with `a` 2, whose `a` doesn't change and which still
follows `a`. Where the constant can't take the change, as when `c` is fixed, the line stays where it
was. A line through points that share a value can turn (INTERACTION-1.4), and so can one whose own
point is dragged through a reference to it. A point written from a point constrained to a grid moves
the whole line by where that point lands (point.drag-constrained). A line whose point is a symbol,
or blank, can't move as a whole, so it doesn't move (INTERACTION-1.4). `fixed`, `fixLocation` and
`draggable="false"` hold it (INHERITANCE-1.1, INHERITANCE-1.2, INHERITANCE-1.3), and a reload
restores it where the drag left it (SAVING-2.1). The cases of INTERACTION-1.4, INHERITANCE-1.2,
INHERITANCE-1.3 and REFERENCES-1.4 have lines among them.

```yaml case
name: dragged whole, and restored after a reload
doenetML: <graph><line name="l" through="(1,2) (3,5)"/></graph>
expect:
    renders:
        l: { points: [[1, 2], [3, 5]] }
steps:
    - do: drag
      name: l
      to: [[2, 3], [4, 6]]
      expect:
          renders:
              l: { points: [[2, 3], [4, 6]] }
          references:
              - { ref: $l.slope, value: 1.5 }
    - do: reload
      expect:
          renders:
              l: { points: [[2, 3], [4, 6]] }
```

```yaml case
name: a line written with a point and a slope keeps its slope, which its source still sets after the drag
doenetML: |
    <mathInput name="m" prefill="2"/>
    <graph>
      <line name="l" through="(1,2)" slope="3"/>
      <line name="k" slope="$m"/>
    </graph>
expect:
    references:
        - { ref: $l.slope, value: 3 }
        - { ref: $k.slope, value: 2 }
    diagnostics:
        - { level: info, marks: 'slope="$m"' }
steps:
    - do: drag
      name: l
      to: [[2, 2], [2.3162277660168379, 2.948683298050514]]
      expect:
          renders:
              l: { points: [[2, 2], [2.3162277660168379, 2.948683298050514]] }
          references:
              - { ref: $l.slope, value: 3 }
    - do: drag
      name: k
      to: [[1, 0], [1.4472135954999579, 0.8944271909999159]]
      expect:
          renders:
              k: { points: [[1, 0], [1.4472135954999579, 0.8944271909999159]] }
          references:
              - { ref: $k.slope, value: 2 }
              - { ref: $m, value: 2 }
    # A translation keeps any slope, so what shows the slope is still written
    # is a new one typed after the drag: the line turns about its moved point.
    - do: typeMath
      name: m
      value: "5"
      expect:
          renders:
              k: { points: [[1, 0], [1.1961161351381842, 0.9805806756909202]] }
          references:
              - { ref: $k.slope, value: 5 }
    - do: reload
      expect:
          renders:
              k: { points: [[1, 0], [1.1961161351381842, 0.9805806756909202]] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "slope=\"$m\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "slope=\"$m\""'
```

```yaml case
name: a line written as an equation takes the equation of the line where it is dropped
doenetML: <graph><line name="l" equation="y = 2x - 4"/></graph>
expect:
    references:
        - { ref: $l.yIntercept, value: -4 }
steps:
    - do: drag
      name: l
      to: [[1.2, -0.6], [1.4, -0.2]]
      expect:
          references:
              - { ref: $l.slope, value: 2 }
              - { ref: $l.yIntercept, value: -3 }
              - { ref: $l.xIntercept, value: 1.5 }
    - do: reload
      expect:
          references:
              - { ref: $l.yIntercept, value: -3 }
```

```yaml case
name: an equation written from an input is written back to it
doenetML: |
    <mathInput name="mi" prefill="y=2x"/>
    <mathInput name="mu" prefill="v=2u"/>
    <graph name="g1">
      <line name="l" equation="$mi"/>
      <line name="k" variables="u v">$mu</line>
    </graph>
    <graph name="g2">
      <line name="l" extend="$g1.l"/>
      <line name="k" extend="$g1.k"/>
    </graph>
    <graph name="g3" extend="$g2"/>
expect:
    references:
        - { ref: $g1.l.slope, value: 2 }
        - { ref: $g3.k.slope, value: 2 }
        - { ref: $g3.k.variables, value: [u, v] }
    diagnostics:
        - { level: info, marks: 'equation="$mi"' }
        - { level: info, marks: '<line name="k" variables="u v">$mu</line>' }
steps:
    - do: drag
      name: g3.l
      to: [[-0.4, 0.2], [-0.2, 0.6]]
      expect:
          references:
              - { ref: $mi, value: "y = 2x + 1" }
              - { ref: $g1.l.slope, value: 2 }
              - { ref: $g1.l.yIntercept, value: 1 }
              - { ref: $g2.l.yIntercept, value: 1 }
    - do: drag
      name: g2.k
      to: [[-0.4, 0.2], [-0.2, 0.6]]
      expect:
          references:
              - { ref: $mu, value: "v = 2u + 1" }
              - { ref: $g3.k.yIntercept, value: 1 }
    # A new equation typed is the line's, in every extend.
    - do: typeMath
      name: mi
      value: "y = -x + 3"
      expect:
          references:
              - { ref: $g1.l.slope, value: -1 }
              - { ref: $g3.l.slope, value: -1 }
              - { ref: $g2.l.yIntercept, value: 3 }
    - do: typeMath
      name: mu
      value: "v = 3u - 2"
      expect:
          references:
              - { ref: $g3.k.slope, value: 3 }
              - { ref: $g1.k.equation, value: "v = 3u - 2" }
    - do: reload
      expect:
          references:
              - { ref: $mi, value: "y = -x + 3" }
              - { ref: $mu, value: "v = 3u - 2" }
              - { ref: $g3.l.slope, value: -1 }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "equation=\"$mi\""'
            - 'no info at "<line name=\"k\" variables=\"u v\">$mu</line>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "equation=\"$mi\""'
            - 'no info at "<line name=\"k\" variables=\"u v\">$mu</line>"'
```

```yaml case
name: a number written into the equation takes the drag
doenetML: |
    <number name="n">1</number>
    <graph><line name="l">y=$n</line><line name="k">y=2x+$n</line></graph>
    <p name="p">$n|$l.equation|$k.equation</p>
expect:
    showsOf:
        - { name: p, shows: "1|y = 1|y = 2 x + 1" }
steps:
    - do: drag
      name: l
      to: [[0, 3], [1, 3]]
      expect:
          showsOf:
              - { name: p, shows: "3|y = 3|y = 2 x + 3" }
    - do: drag
      name: k
      to: [[-1.6, 1.8], [-1.4, 2.2]]
      expect:
          showsOf:
              - { name: p, shows: "5|y = 5|y = 2 x + 5" }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "5|y = 5|y = 2 x + 5" }
expectedFailures:
    js:
        ref: "#5119"
        reason: "a drag of a line written as an equation with a number in it doesn't move it, and the number stays"
        fails:
            - "after step 1 (drag): p shows"
            - "after step 2 (drag): p shows"
            - "after step 3 (reload): p shows"
```

```yaml case
name: a line with a symbol or a blank point doesn't move
doenetML: |
    <graph>
      <line name="l" through="(a,2) (3,4)"/>
      <line name="m" through="(1,2) ( , )"/>
      <line name="free" through="(0,0) (1,1)"/>
    </graph>
expect:
    references:
        - { ref: "$l.points[1]", value: "(a,2)" }
    diagnostics:
        - { level: warning, marks: 'through="(1,2) ( , )"' }
steps:
    - do: drag
      name: l
      to: [[2, 3], [4, 5]]
      expect:
          references:
              - { ref: "$l.points[1]", value: "(a,2)" }
              - { ref: "$l.points[2]", value: "(3,4)" }
    - do: drag
      name: m
      to: [[2, 3], [4, 5]]
      expect:
          references:
              - { ref: "$m.points[1]", value: "(1,2)" }
    - do: drag
      name: free
      to: [[1, 0], [2, 1]]
      expect:
          renders:
              free: { points: [[1, 0], [2, 1]] }
expectedFailures:
    js:
        ref: "#5482"
        reason: "no warning at a point written with a blank coordinate"
        fails:
            - 'no warning at "through=\"(1,2) ( , )\""'
    cells:
        ref: "#5482"
        reason: "no warning at a point written with a blank coordinate"
        fails:
            - 'no warning at "through=\"(1,2) ( , )\""'
```

```yaml case
name: a point from a point constrained to a grid moves the whole line by where that point lands
doenetML: |
    <graph>
      <point name="P">(3,5)<constrainToGrid dx="2" dy="3"/></point>
      <point name="Q">(-4,-1)</point>
      <line name="l" through="$P $Q"/>
    </graph>
expect:
    renders:
        l: { points: [[4, 6], [-4, -1]] }
steps:
    - do: drag
      name: l
      to: [[4.5, 2], [-3.5, -5]]
      expect:
          renders:
              l: { points: [[4, 3], [-4, -4]] }
              P: { coords: [4, 3] }
              Q: { coords: [-4, -4] }
```

```yaml case
name: a line written as an equation with references, dragged, doesn't turn, so only its constant changes, and with a fixed constant it stays
principle: INTERACTION-1.2
doenetML: |
    <number name="a">0</number><number name="b">1</number><number name="c">2</number><number name="k" fixed>3</number><number name="s">1</number><number name="n">4</number>
    <graph><line name="l" equation="$a x + $b y = $c"/><line name="m" equation="$a x + $b y = $k"/><line name="o" equation="y = $s x + $n"/></graph>
    <p name="p">$a $b $c $k | $s $n</p>
expect: { showsOf: [{ name: p, shows: "0 1 2 3 | 1 4" }] }
steps:
    - { do: drag, name: l, to: [[0, 5], [1, 5]], expect: { showsOf: [{ name: p, shows: "0 1 5 3 | 1 4" }] } }
    - { do: drag, name: m, to: [[0, 7], [1, 7]], expect: { showsOf: [{ name: p, shows: "0 1 5 3 | 1 4" }] } }
    - { do: drag, name: o, to: [[-3, 3], [-2.5, 3.5]], expect: { showsOf: [{ name: p, shows: "0 1 5 3 | 1 6" }] } }
expectedFailures:
    js:
        ref: "#5240"
        reason: "the line stays where it is"
        fails:
            - "after step 1 (drag): p shows"
            - "after step 2 (drag): p shows"
            - "after step 3 (drag): p shows"
```

```yaml case
name: a line written with no constant gains one when it is dragged, and still follows its slope's reference, after a reload too
doenetML: |
    <mathInput name="a" prefill="2"/>
    <graph><line name="l">y = $a x</line><line name="k">y = 2x</line></graph>
    <p name="p">$a|$l.slope|$l.yIntercept|$k.slope|$k.yIntercept</p>
expect: { showsOf: [{ name: p, shows: "2|2|0|2|0" }], diagnostics: [{ level: info, marks: '<line name="l">y = $a x</line>' }] }
steps:
    - { do: drag, name: l, to: [[0.6, -0.8], [0.8, -0.4]], expect: { showsOf: [{ name: p, shows: "2|2|-2|2|0" }] } }
    - { do: drag, name: k, to: [[-0.4, 0.2], [-0.2, 0.6]], expect: { showsOf: [{ name: p, shows: "2|2|-2|2|1" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "2|2|-2|2|1" }] } }
    - { do: typeMath, name: a, value: "3", expect: { showsOf: [{ name: p, shows: "3|3|-2|2|1" }] } }
expectedFailures:
    js:
        ref: "#5240, #3949"
        reason: "the line written with a reference returns to its place; no info at load"
        fails:
            - 'no info at "<line name=\"l\">y = $a x</line>"'
            - "after step 1 (drag): p shows"
            - "after step 2 (drag): p shows"
            - "after step 3 (reload): p shows"
            - "after step 4 (typeMath): p shows"
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<line name=\"l\">y = $a x</line>"'
```

```yaml case
principle: [INTERACTION-1.4, INTERACTION-1.3]
name: a line through two points, one written from the other's coordinates, swapped and one more, follows a drag of either, and dragged whole takes the first point's write
doenetML: |
    <math name="a" hide simplify>$B.x+1</math>
    <graph><point name="A">($B.y,$a)</point><point name="B">(5,3)</point><line name="l" through="$A $B"/></graph>
expect:
    renders: { l: { points: [[3, 6], [5, 3]] } }
steps:
    - { do: drag, name: A, to: [7, 9], expect: { renders: { l: { points: [[7, 9], [8, 7]] }, B: { coords: [8, 7] } } } }
    - { do: drag, name: l, to: [[8, 11], [9, 9]], expect: { renders: { l: { points: [[8, 11], [10, 8]] }, B: { coords: [10, 8] } } } }
```

### line.drag-point: a point that is one of a line's points, dragged, moves that point and may turn the line

**Statement.** A point extending one of a line's points (`<point extend="$l.points[1]"/>`) is that point (REFERENCES-1.4),
so dragging it moves the point the line is drawn through, in every graph the line or an extend of it is drawn in. Of a line drawn
through points, written or not (line.defaults), it moves that point alone, and the other holds. Of a line that has a `slope`, a
`parallelTo` or a `perpendicularTo`, its first point moves the line without turning it, and its second turns it about
the first. What the line is written from takes the change (INTERACTION-1.2): a point or a math in `through`, a `slope`
(`Infinity` for a vertical line, line.properties), or the line, segment, ray or vector in `parallelTo` or `perpendicularTo`,
which turns so that it still gives the line's direction. When a change elsewhere turns the line, its second point keeps
the distance it has from the first, in the new direction, or, with a `slope`, on the side of the first it was on.

```yaml case
name: a line through points turns about the point that isn't dragged, in each graph, and what it is written from moves
principle: [INTERACTION-1.2, REFERENCES-1.4]
doenetML: |
    <setup><math name="m">(4,7)</math><math name="u">1</math><math name="v">2</math></setup>
    <graph name="g"><point name="A">(1,2)</point><line name="l" through="$A $m"/><point name="p1" extend="$l.points[1]"/><point name="p2" extend="$l.points[2]"/><line name="k" through="($u,$v) (4,7)"/><point name="q1" extend="$k.points[1]"/><point name="q2" extend="$k.points[2]"/></graph>
    <graph name="h"><line name="l2" extend="$g.l"/><point name="r1" extend="$l2.points[1]"/><point name="r2" extend="$l2.points[2]"/></graph>
    <p name="p">$l.points|$l2.points|$A|$m</p><p name="q">$k.points|$u $v</p>
expect: { showsOf: [{ name: p, shows: "(1,2), (4,7)|(1,2), (4,7)|(1,2)|(4,7)" }, { name: q, shows: "(1,2), (4,7)|1 2" }] }
steps:
    - { do: drag, name: p1, to: [5, 6], expect: { showsOf: [{ name: p, shows: "(5,6), (4,7)|(5,6), (4,7)|(5,6)|(4,7)" }], references: [{ ref: $l.slope, value: -1 }] } }
    - { do: drag, name: r2, to: [5, 9], expect: { showsOf: [{ name: p, shows: "(5,6), (5,9)|(5,6), (5,9)|(5,6)|(5,9)" }], references: [{ ref: $l2.slope, value: .inf }] } }
    - { do: drag, name: r1, to: [3, 5], expect: { showsOf: [{ name: p, shows: "(3,5), (5,9)|(3,5), (5,9)|(3,5)|(5,9)" }], references: [{ ref: $l.slope, value: 2 }] } }
    - { do: drag, name: q1, to: [0, 3], expect: { showsOf: [{ name: q, shows: "(0,3), (4,7)|0 3" }] } }
    - { do: drag, name: q2, to: [2, 3], expect: { showsOf: [{ name: q, shows: "(0,3), (2,3)|0 3" }], references: [{ ref: $k.slope, value: 0 }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "(3,5), (5,9)|(3,5), (5,9)|(3,5)|(5,9)" }, { name: q, shows: "(0,3), (2,3)|0 3" }] } }
```

```yaml case
name: points a line has without their being written move alone too, onto each other and apart
principle: INTERACTION-1.2
doenetML: |
    <graph><line name="l"/><point name="p1" extend="$l.points[1]"/><point name="p2" extend="$l.points[2]"/><point name="O">(0,0)</point><line name="k" through="$O"/><point name="q1" extend="$k.points[1]"/><point name="q2" extend="$k.points[2]"/></graph>
    <p name="p">$l.points</p><p name="q">$k.points|$O</p>
expect:
    showsOf: [{ name: p, shows: "(1,0), (0,0)" }, { name: q, shows: "(0,0), (0,0)|(0,0)" }]
    diagnostics: &i [{ level: info, marks: 'through="$O"' }]
steps:
    - { do: drag, name: p1, to: [5, 6], expect: { showsOf: [{ name: p, shows: "(5,6), (0,0)" }], references: [{ ref: $l.slope, value: 1.2 }], diagnostics: *i } }
    - { do: drag, name: p2, to: [5, 6], expect: { showsOf: [{ name: p, shows: "(5,6), (5,6)" }], diagnostics: *i } }
    - { do: drag, name: p2, to: [5, 1], expect: { showsOf: [{ name: p, shows: "(5,6), (5,1)" }], references: [{ ref: $l.slope, value: .inf }], diagnostics: *i } }
    - { do: drag, name: q2, to: [2, 6], expect: { showsOf: [{ name: q, shows: "(0,0), (2,6)|(0,0)" }], references: [{ ref: $k.slope, value: 3 }], diagnostics: *i } }
    - { do: drag, name: q1, to: [1, 4], expect: { showsOf: [{ name: q, shows: "(1,4), (2,6)|(1,4)" }], references: [{ ref: $k.slope, value: 2 }], diagnostics: *i } }
expectedFailures:
    js:
        ref: "#4168, #4423"
        reason: "no info at load, and the slope of a line going straight down is -Infinity"
        fails:
            - 'after the load: no info at "through=\"$O\""'
            - 'after step 1 (drag): no info at "through=\"$O\""'
            - 'after step 2 (drag): no info at "through=\"$O\""'
            - 'after step 3 (drag): $l.slope is'
            - 'after step 3 (drag): no info at "through=\"$O\""'
            - 'after step 4 (drag): no info at "through=\"$O\""'
            - 'after step 5 (drag): no info at "through=\"$O\""'
    cells:
        ref: "#4168"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'after the load: no info at "through=\"$O\""'
            - 'after step 1 (drag): no info at "through=\"$O\""'
            - 'after step 2 (drag): no info at "through=\"$O\""'
            - 'after step 3 (drag): no info at "through=\"$O\""'
            - 'after step 4 (drag): no info at "through=\"$O\""'
            - 'after step 5 (drag): no info at "through=\"$O\""'
```

```yaml case
name: a line with a slope moves by its first point and turns by its second, which the slope takes
principle: INTERACTION-1.2
doenetML: |
    <setup><number name="s">0</number></setup><graph><point name="A">(1,2)</point><line name="l" through="$A" slope="$s"/><point name="p1" extend="$l.points[1]"/><point name="p2" extend="$l.points[2]"/><line name="k" slope="1"/><point name="q1" extend="$k.points[1]"/><point name="q2" extend="$k.points[2]"/></graph>
    <p name="p">$l.points|$A|$s</p><p name="q">$k.points[1]</p>
expect: { showsOf: [{ name: p, shows: "(1,2), (2,2)|(1,2)|0" }, { name: q, shows: "(0,0)" }] }
steps:
    - { do: drag, name: p1, to: [5, 6], expect: { showsOf: [{ name: p, shows: "(5,6), (6,6)|(5,6)|0" }] } }
    - { do: drag, name: p2, to: [7, 10], expect: { showsOf: [{ name: p, shows: "(5,6), (7,10)|(5,6)|2" }] } }
    - { do: drag, name: p1, to: [0, 0], expect: { showsOf: [{ name: p, shows: "(0,0), (2,4)|(0,0)|2" }] } }
    - { do: drag, name: p2, to: [0, 3], expect: { references: [{ ref: $l.slope, value: .inf }, { ref: "$l.points[2]", value: "(0,3)" }, { ref: $s, value: .inf }] } }
    - { do: drag, name: q1, to: [2, 1], expect: { showsOf: [{ name: q, shows: "(2,1)" }], references: [{ ref: $k.slope, value: 1 }] } }
    - { do: drag, name: q2, to: [4, 2], expect: { showsOf: [{ name: q, shows: "(2,1)" }], references: [{ ref: $k.slope, value: 0.5 }] } }
    - { do: reload, expect: { showsOf: [{ name: q, shows: "(2,1)" }], references: [{ ref: "$k.points[2]", value: "(4,2)" }, { ref: "$l.points[2]", value: "(0,3)" }] } }
```

```yaml case
name: a line with a parallelTo or a perpendicularTo moves by its first point, and turns what gives its direction by its second
principle: INTERACTION-1.2
doenetML: |
    <graph>
      <point name="B">(3,4)</point><line name="a" through="(0,0) $B"/><line name="l" through="(1,2)" parallelTo="$a"/><point name="p1" extend="$l.points[1]"/><point name="p2" extend="$l.points[2]"/>
      <lineSegment name="c" endpoints="(0,0) (1,2)"/><line name="m" through="(1,2)" perpendicularTo="$c"/><point name="q2" extend="$m.points[2]"/>
      <vector name="d" head="(1,3)"/><line name="dl" parallelTo="$d"/><line name="n" perpendicularTo="$d"/><point name="r2" extend="$n.points[2]"/>
      <point name="E">(1,2)</point><line name="o" parallelTo="($E.x,$E.y)"/><point name="t2" extend="$o.points[2]"/>
    </graph>
expect: { references: [{ ref: $l.slope, value: "4/3" }, { ref: $m.slope, value: -0.5 }, { ref: $n.slope, value: "-1/3" }, { ref: $o.slope, value: 2 }] }
steps:
    - { do: drag, name: p1, to: [5, 6], expect: { references: [{ ref: "$l.points[1]", value: "(5,6)" }, { ref: $l.slope, value: "4/3" }, { ref: $B, value: "(3,4)" }] } }
    - { do: drag, name: p2, to: [7, 7], expect: { references: [{ ref: "$l.points[1]", value: "(5,6)" }, { ref: "$l.points[2]", value: "(7,7)" }, { ref: $l.slope, value: 0.5 }, { ref: $a.slope, value: 0.5 }] } }
    - { do: drag, name: B, to: [2, 6], expect: { references: [{ ref: "$l.points[1]", value: "(5,6)" }, { ref: $l.slope, value: 3 }] } }
    - { do: drag, name: q2, to: [3, 6], expect: { references: [{ ref: $m.slope, value: 2 }, { ref: $c.slope, value: -0.5 }] } }
    - { do: drag, name: r2, to: [1, 2], expect: { references: [{ ref: $n.slope, value: 2 }, { ref: $dl.slope, value: -0.5 }] } }
    - { do: drag, name: t2, to: [2, 2], expect: { references: [{ ref: $o.slope, value: 1 }] } }
```

```yaml case
name: a line parallel or perpendicular to a ray turns the ray by its second point, and one perpendicular to a pair of numbers follows them
principle: INTERACTION-1.2
doenetML: |
    <graph>
      <ray name="r" endpoint="(0,0)" through="(1,2)"/><line name="l" through="(1,2)" parallelTo="$r"/><point name="l2" extend="$l.points[2]"/><line name="k" through="(1,2)" perpendicularTo="$r"/><point name="k2" extend="$k.points[2]"/>
      <point name="E">(1,2)</point><line name="o" perpendicularTo="($E.x,$E.y)"/><point name="o2" extend="$o.points[2]"/>
    </graph>
expect: { references: [{ ref: $o.slope, value: -0.5 }] }
steps:
    - { do: drag, name: o2, to: [1, 2], expect: { references: [{ ref: $o.slope, value: 2 }] } }
    - { do: drag, name: E, to: [2, 1], expect: { references: [{ ref: $o.slope, value: -2 }] } }
    - { do: drag, name: l2, to: [2, 3], expect: { references: [{ ref: $l.slope, value: 1 }, { ref: $k.slope, value: -1 }] } }
    - { do: drag, name: k2, to: [2, 4], expect: { references: [{ ref: $l.slope, value: -0.5 }, { ref: $k.slope, value: 2 }] } }
expectedFailures:
    cells:
        ref: "#5794"
        reason: "a ray gives no direction"
        fails:
            - 'unexpected warning doenet-w0203 at "$r"'
            - 'after step 3 (drag): $l.slope is'
            - 'after step 3 (drag): $k.slope is'
            - 'after step 4 (drag): $l.slope is'
            - 'after step 4 (drag): $k.slope is'
```

```yaml case
name: a graph that reads a line's points, or a segment's endpoints, draws them, and a drag of one moves that point alone
principle: [INTERACTION-1.2, PROPERTIES-1.1]
doenetML: |
    <graph><line name="l" through="(1,2) (4,7)"/><lineSegment name="s" endpoints="(1,2) (4,7)"/></graph><graph name="g">$l.points</graph><graph name="h">$s.endpoints</graph>
expect: { renders: { "g/point[2]": { coords: [4, 7] }, "h/point[2]": { coords: [4, 7] } } }
steps:
    - { do: drag, name: "g/point[1]", to: [0, 0], expect: { renders: { l: { points: [[0, 0], [4, 7]] } } } }
    - { do: drag, name: "h/point[2]", to: [3, 3], expect: { renders: { s: { endpoints: [[1, 2], [3, 3]] } } } }
```

```yaml case
name: a line made from another's points or equation follows a point of the other that is dragged
principle: [PROPERTIES-1.1, PROPERTIES-1.2]
doenetML: |
    <graph><line name="l" through="(1,2) (3,6)"/><point name="p1" extend="$l.points[1]"/></graph>
    <graph><line name="a" through="$l.points"/><point name="q2" extend="$a.points[2]"/><line name="b" equation="$l.equation"/></graph>
    <p name="p">$a.points|$l.points</p>
expect: { showsOf: [{ name: p, shows: "(1,2), (3,6)|(1,2), (3,6)" }], references: [{ ref: $b.slope, value: 2 }] }
steps:
    - { do: drag, name: p1, to: [2, 3], expect: { showsOf: [{ name: p, shows: "(2,3), (3,6)|(2,3), (3,6)" }], references: [{ ref: $b.slope, value: 3 }] } }
    - { do: drag, name: q2, to: [4, 4], expect: { showsOf: [{ name: p, shows: "(2,3), (4,4)|(2,3), (4,4)" }], references: [{ ref: $b.slope, value: 0.5 }] } }
```

```yaml case
name: a line whose equation is written from another's coefficients follows a point of the other that is dragged
principle: PROPERTIES-1.1
doenetML: |
    <graph><line name="l" through="(1,2) (3,6)"/><point name="p1" extend="$l.points[1]"/></graph>
    <graph><line name="c" variables="u v" equation="$l.coeffVar1 u + $l.coeffVar2 v + $l.coeff0 = 0"/></graph>
expect: { references: [{ ref: $c.slope, value: 2 }, { ref: $c.yIntercept, value: 0 }] }
steps:
    - { do: drag, name: p1, to: [2, 3], expect: { references: [{ ref: $c.slope, value: 3 }, { ref: $c.yIntercept, value: -3 }] } }
expectedFailures:
    cells:
        ref: "#5795"
        reason: "a warning that a drag of the line could not be taken"
        fails:
            - 'after the load: unexpected warning cells-request-reaches-its-source-twice at "<line name=\"c\" variables=\"u v\" equation=\"$l.coeffVar1 u + $l.coeffVar2 v + $l.coeff0 = 0\"/>"'
            - 'after step 1 (drag): unexpected warning cells-request-reaches-its-source-twice at "<line name=\"c\" variables=\"u v\" equation=\"$l.coeffVar1 u + $l.coeffVar2 v + $l.coeff0 = 0\"/>"'
```

```yaml case
name: the second point keeps its distance as the direction it is drawn by changes otherwise
# Pinning: the distance and, with a slope, the side; no principle decides them, and both cores agree.
doenetML: |
    <mathInput name="s" prefill="0"/><mathInput name="d" prefill="(1,0)"/><mathInput name="e" prefill="(0,1)"/>
    <graph><line name="a" through="(0,0)" slope="$s"/><point name="pa" extend="$a.points[2]"/><line name="b" through="(0,0)" parallelTo="$d"/><point name="pb" extend="$b.points[2]"/><line name="c" through="(0,0)" perpendicularTo="$e"/><point name="pc" extend="$c.points[2]"/></graph>
expect: { renders: { pa: { coords: [1, 0] }, pb: { coords: [1, 0] }, pc: { coords: [1, 0] } }, diagnostics: [{ level: info, marks: 'slope="$s"' }, { level: info, marks: 'parallelTo="$d"' }, { level: info, marks: 'perpendicularTo="$e"' }] }
steps:
    - { do: drag, name: pa, to: [-5, 0], expect: { renders: { pa: { coords: [-5, 0] } } } }
    - { do: drag, name: pb, to: [-5, 0], expect: { renders: { pb: { coords: [-5, 0] } } } }
    - { do: drag, name: pc, to: [-5, 0], expect: { renders: { pc: { coords: [-5, 0] } } } }
    - { do: typeMath, name: s, value: "3/4", expect: { renders: { pa: { coords: [-4, -3] } } } }
    - { do: typeMath, name: d, value: "(4,3)", expect: { renders: { pb: { coords: [4, 3] } } } }
    - { do: typeMath, name: e, value: "(-3,4)", expect: { renders: { pc: { coords: [4, 3] } } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "slope=\"$s\""'
            - 'no info at "parallelTo=\"$d\""'
            - 'no info at "perpendicularTo=\"$e\""'
    cells:
        ref: "#3798"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "slope=\"$s\""'
            - 'no info at "parallelTo=\"$d\""'
            - 'no info at "perpendicularTo=\"$e\""'
```
