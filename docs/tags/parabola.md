# `<parabola>`

What a `<parabola>` does: the parabola `y = a x² + b x + c` it makes from the points it is written
through or from its vertex, the properties it gives, how a change to it passes back to those points,
and how it holds a point constrained to it. This is a tag spec ([README](README.md)): each statement
has an id from what it says, `parabola.through`, and under it the cases that check it, run on the
JavaScript core and the cells core. The statements are grouped under headings that carry no id.
What every graphical object shares (`fixed`, `fixLocation`, `draggable`, a change passing back
through what it is written from, a reference, a reload, being drawn in its style with its label) is
stated by the principles; a statement here names the principle, and its cases check only what is
particular to a parabola.

A result reads as the principle cases do: `shows` is what the document shows, `showsOf` what one
paragraph of it shows; a reference check is a reference's exact `value`, written at the end of the
document without changing it. A parabola has no `renders` description yet, and the cores list it
differently among a graph's kinds (Open items), so the cases read its values, not how it is drawn.

## Defining a parabola

### parabola.through: the parabola through none, one, two or three points

**Statement.** `through` lists the points the parabola passes through, `y = a x² + b x + c`. With
no point (nothing written, or `through=""`) it is `y = x²`. Through one point, that point is its
vertex and `a` is 1. Through two points, `a` is 1 and the parabola passes through both. Through
three points, it is the one parabola through the three; through three on a line, it is that line,
with `a` 0. Two points at the same place, written so or dragged there, count as one. A point may be a
reference to a point, which it then is (ATTRIBUTES-1.2; parabola.changes). With more than three points,
or more than one beside a `vertex`, those past the third, or past the first, are ignored, with a
warning at `through` (DIAGNOSTICS-2.1). A `through` or a `vertex` that isn't a point (`3`) is an error
at the attribute (DIAGNOSTICS-2.8), as for a line (line.point-not-a-point).

```yaml case
# Pinning: the reference page states y = x² and three points; one and two points are as both cores
# make them.
name: through no point, one, two, three, and three on a line
doenetML: |
    <graph>
      <parabola name="d"/>
      <parabola name="e" through=""/>
      <parabola name="p1" through="(1,2)"/>
      <parabola name="p2" through="(1,2) (3,4)"/>
      <parabola name="p3" through="(1,2) (3,4) (5,7)"/>
      <parabola name="l" through="(1,2) (3,4) (5,6)"/>
      <parabola name="t" through="(1,2) (1,2) (3,6)"/>
    </graph>
    <p name="o">$d.equation|$e.equation|$p1.equation|$p2.equation|$p3.equation|$l.equation|$t.equation</p>
expect:
    showsOf:
        - {
              name: o,
              shows: "y = x^{2}|y = x^{2}|y = x^{2} - 2 x + 3|y = x^{2} - 3 x + 4|y = 0.125 x^{2} + 0.5 x + 1.38|y = x + 1|y = x^{2} - 2 x + 3",
          }
    references:
        - { ref: $p1.vertex, value: "(1,2)" }
        - { ref: $p2.vertex, value: "(1.5,1.75)" }
        - { ref: $p3.a, value: 0.125 }
        - { ref: $p3.c, value: 1.375 }
        - { ref: $p3.vertex, value: "(-2,0.875)" }
        - { ref: $l.a, value: 0 }
```

```yaml case
name: too many points, the first three are used, or the vertex and the first, with a warning at through
principle: [parabola.vertex, DIAGNOSTICS-2.1]
doenetML: |
    <graph><parabola name="q" through="(0,0) (1,1) (2,4) (3,0)"/><parabola name="r" vertex="(0,0)" through="(1,2) (5,5)"/></graph><p name="p">$q.a $q.b $q.c; $r.a $r.b $r.c</p>
expect: { showsOf: [{ name: p, shows: "1 0 0; 2 0 0" }], diagnostics: [{ level: warning, marks: 'through="(0,0) (1,1) (2,4) (3,0)"' }, { level: warning, marks: 'through="(1,2) (5,5)"' }] }
expectedFailures:
    js:
        ref: "#5247"
        reason: "the coefficients are NaN, with a warning at the parabola"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "through=\"(0,0) (1,1) (2,4) (3,0)\""'
            - 'after the load: no warning at "through=\"(1,2) (5,5)\""'
            - 'after the load: unexpected warning doenet-w0050 at "<parabola name=\"q\" through=\"(0,0) (1,1) (2,4) (3,0)\"/>"'
            - 'after the load: unexpected warning doenet-w0049 at "<parabola name=\"r\" vertex=\"(0,0)\" through=\"(1,2) (5,5)\"/>"'
    cells:
        ref: "#5247"
        reason: "the coefficients are NaN, with a warning at the parabola"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "through=\"(0,0) (1,1) (2,4) (3,0)\""'
            - 'after the load: no warning at "through=\"(1,2) (5,5)\""'
            - 'after the load: unexpected warning doenet-w0050 at "<parabola name=\"q\" through=\"(0,0) (1,1) (2,4) (3,0)\"/>"'
            - 'after the load: unexpected warning doenet-w0049 at "<parabola name=\"r\" vertex=\"(0,0)\" through=\"(1,2) (5,5)\"/>"'
```

```yaml case
name: a point that isn't a point is an error at the attribute
principle: [parabola.vertex, DIAGNOSTICS-2.8]
doenetML: |
    <graph><parabola name="q" through="3"/><parabola name="r" vertex="3"/></graph>
expect: { diagnostics: [{ level: error, marks: 'through="3"' }, { level: error, marks: 'vertex="3"' }] }
expectedFailures:
    js:
        ref: "#5234"
        reason: "no diagnostic"
        fails:
            - 'after the load: no error at "through=\"3\""'
            - 'after the load: no error at "vertex=\"3\""'
    cells:
        ref: "#5234"
        reason: "the error for vertex is at the parabola"
        fails:
            - 'after the load: no error at "vertex=\"3\""'
            - 'after the load: unexpected error cells-bad-math at "<parabola name=\"r\" vertex=\"3\"/>"'
```

### parabola.vertex: a vertex alone, or a vertex and one point

**Statement.** `vertex` is the parabola's vertex. With no `through`, `a` is 1; with one point of
`through`, `a` is what takes the parabola through it. A point of `through` at the vertex counts as
no point, as two points at one place count as one (parabola.through).

```yaml case
name: a vertex, and a vertex with a point
doenetML: |
    <graph>
      <parabola name="v" vertex="(1,2)"/>
      <parabola name="vt" vertex="(1,2)" through="(3,4)"/>
      <parabola name="vv" vertex="(1,2)" through="(1,2)"/>
    </graph>
    <p name="o">$v.equation|$vt.equation|$vv.equation</p>
expect:
    showsOf:
        - {
              name: o,
              shows: "y = x^{2} - 2 x + 3|y = 0.5 x^{2} - x + 2.5|y = x^{2} - 2 x + 3",
          }
    references:
        - { ref: $v.vertex, value: "(1,2)" }
        - { ref: $vt.vertex, value: "(1,2)" }
        - { ref: $vt.a, value: 0.5 }
```

### parabola.blank: a parabola made from a blank point is a blank

**Statement.** A parabola whose vertex or a point of whose `through` is a blank is a blank, and so
are its `a`, `b` and `c` (VALUES-2.3). When the point gets a value, the parabola is made from it.

```yaml case
principle: VALUES-2.3
name: a blank vertex makes a blank parabola, until the vertex has a value
doenetML: |
    <mathInput name="mi"/>
    <graph>
      <point name="V" x="$mi" y="1"/>
      <parabola name="p" vertex="$V"/>
      <parabola name="q" through="$V (3,4)"/>
    </graph>
    <p name="o">$p.a $q.a</p>
expect:
    showsOf:
        - { name: o, shows: "＿ ＿" }
    diagnostics:
        - { level: info, marks: 'through="$V (3,4)"' }
        - { level: info, marks: 'x="$mi"' }
        - { level: info, marks: 'vertex="$V"' }
steps:
    - do: typeMath
      name: mi
      value: "2"
      expect:
          showsOf:
              - { name: o, shows: "1 1" }
          references:
              - { ref: $p.equation, value: "y = x^2 - 4x + 5" }
              - { ref: $q.equation, value: "y = x^2 - 2x + 1" }
expectedFailures:
    js:
        ref: "#3210, #3949"
        reason: "a parabola made from a blank point is NaN, and no info at load says a reader could make the point blank"
        fails:
            - "after the load: o shows"
            - 'no info at "through=\"$V (3,4)\""'
            - 'no info at "x=\"$mi\""'
            - 'no info at "vertex=\"$V\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "through=\"$V (3,4)\""'
            - 'no info at "x=\"$mi\""'
            - 'no info at "vertex=\"$V\""'
```

### parabola.no-parabola: points no parabola passes through give none, with a warning or an info

**Statement.** Two points of `through` with the same `x` and different `y`, or a `vertex` and a
point of `through` with the same `x` and a different `y`, lie on no parabola: the parabola isn't
drawn, and its `a`, `b` and `c`, its vertex and its equation are blank (VALUES-1.2). When the points
are so at load and nothing can change that, it is a warning at `through`, with a `vertex` too; when
a reader could change it, by any drag, an info there. When they aren't so at load, it is an info
only where a reader can set the `x`s exactly (an input, a slider, a button, a grid); points that
only free drags could put above each other have no diagnostic (DIAGNOSTICS-2.9). That is how
`<line>` and `<circle>` treat points that make no line or circle (line.degenerate,
circle.degenerate).

```yaml case
name: points written that no parabola passes through make none, with a warning at through
doenetML: |
    <graph>
      <parabola name="pa" through="(1,2) (1,3)"/>
      <parabola name="pb" vertex="(1,2)" through="(1,3)"/>
      <parabola name="pc" through="(1,2) (1,3) (2,5)"/>
    </graph>
    <p name="a">$pa.a, $pa.b, $pa.c|$pa.vertex|$pa.equation</p>
    <p name="b">$pb.a, $pb.b, $pb.c|$pb.vertex|$pb.equation</p>
    <p name="c">$pc.a, $pc.b, $pc.c|$pc.vertex|$pc.equation</p>
expect:
    showsOf:
        - { name: a, shows: "＿, ＿, ＿|( ＿, ＿ )|＿" }
        - { name: b, shows: "＿, ＿, ＿|( ＿, ＿ )|＿" }
        - { name: c, shows: "＿, ＿, ＿|( ＿, ＿ )|＿" }
    diagnostics:
        - { level: warning, marks: 'through="(1,2) (1,3)"' }
        - { level: warning, marks: 'through="(1,3)"' }
        - { level: warning, marks: 'through="(1,2) (1,3) (2,5)"' }
expectedFailures:
    js:
        ref: "#5120"
        reason: "its coefficients and its equation are NaN, and there is no diagnostic"
        fails:
            - "after the load: a shows"
            - "after the load: b shows"
            - "after the load: c shows"
            - 'after the load: no warning at "through=\"(1,2) (1,3)\""'
            - 'after the load: no warning at "through=\"(1,3)\""'
            - 'after the load: no warning at "through=\"(1,2) (1,3) (2,5)\""'
    cells:
        ref: "#5121"
        reason: "its coefficients, its vertex and its equation are NaN, and there is no diagnostic"
        fails:
            - "after the load: a shows"
            - "after the load: b shows"
            - "after the load: c shows"
            - 'after the load: no warning at "through=\"(1,2) (1,3)\""'
            - 'after the load: no warning at "through=\"(1,3)\""'
            - 'after the load: no warning at "through=\"(1,2) (1,3) (2,5)\""'
```

```yaml case
name: points a reader can drag, standing above each other, make no parabola, with an info
doenetML: |
    <graph>
      <point name="A">(1,2)</point>
      <point name="B">(1,3)</point>
      <parabola name="pa" through="$A $B"/>
    </graph>
    <p name="p">$pa.a, $pa.b, $pa.c|$pa.equation</p>
expect:
    showsOf:
        - { name: p, shows: "＿, ＿, ＿|＿" }
    diagnostics:
        - { level: info, marks: 'through="$A $B"' }
expectedFailures:
    js:
        ref: "#5120"
        reason: "its coefficients and its equation are NaN, and there is no diagnostic"
        fails:
            - "after the load: p shows"
            - 'after the load: no info at "through=\"$A $B\""'
    cells:
        ref: "#5121"
        reason: "its coefficients and its equation are NaN, and there is no diagnostic"
        fails:
            - "after the load: p shows"
            - 'after the load: no info at "through=\"$A $B\""'
```

```yaml case
name: points that stand apart have no diagnostic where only free drags could put one above another
principle: DIAGNOSTICS-2.9
doenetML: |
    <graph>
      <point name="A">(1,2)</point>
      <point name="B">(3,2)</point>
      <parabola name="pa" through="$A $B"/>
    </graph>
expect:
    renders:
        A: { coords: [1, 2] }
steps:
    - { do: drag, name: B, to: [4, 5], expect: { renders: { B: { coords: [4, 5] } } } }
```

## Properties

### parabola.properties: its coefficients, equation, vertex and through points

**Statement.** `a`, `b` and `c` are the coefficients of `y = a x² + b x + c`, numbers; `equation` is
that equation, a math, with its numbers folded where they stand (a term with a coefficient of 0 left
out); `vertex` is the point at `x = -b/(2a)`; `throughPoints` are the points of `through` as
written, and an index selects one, as for any list (LISTS-1.2); an index from an input gives a blank
while it names no point, with an info at the reference, at load (DIAGNOSTICS-2.9). The display
settings (`displayDigits`, `displayDecimals`, …) written on the parabola round its coefficients, its
equation and its vertex where they are shown (INHERITANCE-1.8). Its style is described as a
`parabola` (INHERITANCE-1.14).

```yaml case
name: the coefficients, the equation, the vertex and the through points
doenetML: |
    <graph><parabola name="p" vertex="(0,-1)" through="(2,1)"/></graph>
    <p name="o">$p.a, $p.b, $p.c|$p.equation|$p.vertex|$p.throughPoints|$p.styleDescriptionWithNoun</p>
expect:
    showsOf:
        - {
              name: o,
              shows: "0.5, 0, -1|y = 0.5 x^{2} - 1|( 0, -1 )|( 2, 1 )|thick blue parabola",
          }
    references:
        - { ref: $p.a, value: 0.5 }
        - { ref: $p.b, value: 0 }
        - { ref: $p.c, value: -1 }
        - { ref: $p.equation, value: "y = 0.5x^2 - 1" }
        - { ref: $p.vertex, value: "(0,-1)" }
        - { ref: "$p.throughPoints[1]", value: "(2,1)" }
```

```yaml case
principle: [LISTS-1.2, DIAGNOSTICS-2.2]
name: an index selects a through point, and one from an input that names none is a blank
doenetML: |
    <graph><parabola through="(2,-3) (3,4) (-3,4)" name="p"/></graph>
    <number name="k">1</number>
    <p><mathInput name="n"/></p>
    <p name="i">$p.throughPoints[$k]|$p.throughPoints[2][$k]</p>
    <p name="o">$p.throughPoints[2]|$p.throughPoints[$n]|$p.throughPoints[2][$n]|$p.vertex[2]</p>
expect:
    showsOf:
        - { name: i, shows: "( 2, -3 )|3" }
        - { name: o, shows: "( 3, 4 )|＿|＿|-8.6" }
    references:
        - { ref: "$p.throughPoints[2]", value: "(3,4)" }
        - { ref: $p.c, value: -8.6 }
    diagnostics:
        - { level: info, marks: "$p.throughPoints[$n]" }
        - { level: info, marks: "$p.throughPoints[2][$n]" }
steps:
    - do: typeMath
      name: n
      value: "4"
      expect:
          showsOf:
              - { name: o, shows: "( 3, 4 )|＿|＿|-8.6" }
          diagnostics:
              - { level: info, marks: "$p.throughPoints[$n]" }
              - { level: info, marks: "$p.throughPoints[2][$n]" }
    - do: typeMath
      name: n
      value: "1"
      expect:
          showsOf:
              - { name: o, shows: "( 3, 4 )|( 2, -3 )|3|-8.6" }
```

```yaml case
principle: INHERITANCE-1.8
name: displayDigits on the parabola rounds its coefficients, equation and vertex
doenetML: |
    <graph><parabola name="p" through="(0,0) (3,1) (1,2)" displayDigits="5"/></graph>
    <p name="o">$p.a $p.b $p.c|$p.equation|$p.vertex</p>
expect:
    showsOf:
        - {
              name: o,
              shows: "-0.83333 2.8333 0|y = -0.83333 x^{2} + 2.8333 x|( 1.7, 2.4083 )",
          }
```

```yaml case
principle: REFERENCES-1.5
name: a vertex or through written on an extend replaces the source's
doenetML: |
    <graph>
      <parabola name="p0"/>
      <parabola extend="$p0" vertex="(3,4)" name="p1"/>
      <parabola extend="$p1" through="(5,-4)" name="p2"/>
      <parabola extend="$p0" through="(-5,-2)" name="p3"/>
      <parabola extend="$p3" vertex="(-6,6)" name="p4"/>
    </graph>
    <p name="o">$p0.equation|$p1.equation|$p2.equation|$p3.equation|$p4.equation</p>
expect:
    showsOf:
        - {
              name: o,
              shows: "y = x^{2}|y = x^{2} - 6 x + 13|y = -2 x^{2} + 12 x - 14|y = x^{2} + 10 x + 23|y = -8 x^{2} - 96 x - 282",
          }
```

### parabola.outside-graph: outside a graph a parabola shows its equation

**Statement.** Outside a graph a parabola, or a reference to one, shows its equation, as a line does
(line.outside-graph).

```yaml case
name: outside a graph a parabola shows its equation
principle: REFERENCES-1.3
doenetML: |
    <p name="p">a <parabola name="q" through="(1,2)"/> b $q c $q.equation</p>
expect: { showsOf: [{ name: p, shows: "a y = x^{2} - 2 x + 3 b y = x^{2} - 2 x + 3 c y = x^{2} - 2 x + 3" }] }
expectedFailures:
    js:
        ref: "#5247"
        reason: "nothing is shown for it, with a warning at the paragraph"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected warning doenet-w0107 at "<p name=\"p\">a <parabola name=\"q\" through=\"(1,2)\"/> b $q c $q.equation</p>"'
    cells:
        ref: "#5247"
        reason: "nothing is shown for it"
        fails:
            - "after the load: p shows"
```

## Changing it

### parabola.changes: a change to the parabola moves the points it is written from

**Statement.** A point of `through` or a `vertex` written as a reference to a point is that point
(ATTRIBUTES-1.2): dragging the point remakes the parabola from it (parabola.through,
parabola.vertex), with the `a` last set kept where one or two points of `through` leave it free.
A change asked of the parabola passes back to what it is written from (INTERACTION-1.2): a value
written to `a`, `b` or `c` (by an input bound to it) keeps the other two coefficients, and a value
written to `vertex` (by a drag of a point written from `$p.vertex`) keeps `a`. The points then move
onto the new parabola: with no point, the coefficients change; with one point of `through`, or a
`vertex` alone, that point moves to the new vertex; with a `vertex` and a point, the vertex moves
to the new vertex and the point moves as far across as the vertex did; with two or three points,
each keeps its `x`. A reload restores the points and the parabola (SAVING-2.1).

```yaml case
principle: INTERACTION-1.2
name: with no point or one, a coefficient or the vertex changed, and the point dragged
doenetML: |
    <graph>
      <parabola name="d"/>
      <point name="W" extend="$d.vertex"/>
      <point name="P">(1,2)</point>
      <parabola name="o" through="$P"/>
      <point name="Q">(1,2)</point>
      <parabola name="v" vertex="$Q"/>
    </graph>
    <p>a <mathInput name="da" bindValueTo="$d.a"/> b <mathInput name="db" bindValueTo="$d.b"/></p>
    <p>a <mathInput name="oa" bindValueTo="$o.a"/> c <mathInput name="oc" bindValueTo="$o.c"/></p>
    <p>a <mathInput name="va" bindValueTo="$v.a"/></p>
    <p name="r">$d.equation|$o.equation|$P|$v.equation|$Q</p>
expect:
    showsOf:
        - {
              name: r,
              shows: "y = x^{2}|y = x^{2} - 2 x + 3|( 1, 2 )|y = x^{2} - 2 x + 3|( 1, 2 )",
          }
steps:
    - do: typeMath
      name: da
      value: "-2"
      expect:
          showsOf:
              - {
                    name: r,
                    shows: "y = -2 x^{2}|y = x^{2} - 2 x + 3|( 1, 2 )|y = x^{2} - 2 x + 3|( 1, 2 )",
                }
    - do: typeMath
      name: db
      value: "4"
      expect:
          showsOf:
              - {
                    name: r,
                    shows: "y = -2 x^{2} + 4 x|y = x^{2} - 2 x + 3|( 1, 2 )|y = x^{2} - 2 x + 3|( 1, 2 )",
                }
    - do: drag
      name: W
      to: [3, 1]
      expect:
          showsOf:
              - {
                    name: r,
                    shows: "y = -2 x^{2} + 12 x - 17|y = x^{2} - 2 x + 3|( 1, 2 )|y = x^{2} - 2 x + 3|( 1, 2 )",
                }
    - do: typeMath
      name: oa
      value: "-2"
      expect:
          showsOf:
              - {
                    name: r,
                    shows: "y = -2 x^{2} + 12 x - 17|y = -2 x^{2} - 2 x + 3|( -0.5, 3.5 )|y = x^{2} - 2 x + 3|( 1, 2 )",
                }
    - do: typeMath
      name: oc
      value: "5"
      expect:
          showsOf:
              - {
                    name: r,
                    shows: "y = -2 x^{2} + 12 x - 17|y = -2 x^{2} - 2 x + 5|( -0.5, 5.5 )|y = x^{2} - 2 x + 3|( 1, 2 )",
                }
    - do: drag
      name: P
      to: [2, -1]
      expect:
          showsOf:
              - {
                    name: r,
                    shows: "y = -2 x^{2} + 12 x - 17|y = -2 x^{2} + 8 x - 9|( 2, -1 )|y = x^{2} - 2 x + 3|( 1, 2 )",
                }
    - do: typeMath
      name: va
      value: "3"
      expect:
          showsOf:
              - {
                    name: r,
                    shows: "y = -2 x^{2} + 12 x - 17|y = -2 x^{2} + 8 x - 9|( 2, -1 )|y = 3 x^{2} - 2 x + 3|( 0.333, 2.67 )",
                }
    - do: drag
      name: Q
      to: [0, 0]
      expect:
          showsOf:
              - {
                    name: r,
                    shows: "y = -2 x^{2} + 12 x - 17|y = -2 x^{2} + 8 x - 9|( 2, -1 )|y = 3 x^{2}|( 0, 0 )",
                }
```

```yaml case
principle: [INTERACTION-1.2, SAVING-2.1]
name: through two points, a coefficient or the vertex changed, a point dragged, a reload, and the points together
doenetML: |
    <graph>
      <point name="P1">(1,2)</point>
      <point name="P2">(3,4)</point>
      <parabola name="p" through="$P1 $P2"/>
      <point name="V" extend="$p.vertex"/>
    </graph>
    <p>a = <mathInput name="a" bindValueTo="$p.a"/></p>
    <p>c = <mathInput name="c" bindValueTo="$p.c"/></p>
    <p name="o">$p.equation|$P1|$P2|$V</p>
expect:
    showsOf:
        - {
              name: o,
              shows: "y = x^{2} - 3 x + 4|( 1, 2 )|( 3, 4 )|( 1.5, 1.75 )",
          }
steps:
    - do: typeMath
      name: a
      value: "-2"
      expect:
          showsOf:
              - {
                    name: o,
                    shows: "y = -2 x^{2} - 3 x + 4|( 1, -1 )|( 3, -23 )|( -0.75, 5.13 )",
                }
    - do: typeMath
      name: c
      value: "9"
      expect:
          showsOf:
              - {
                    name: o,
                    shows: "y = -2 x^{2} - 3 x + 9|( 1, 4 )|( 3, -18 )|( -0.75, 10.13 )",
                }
    - do: drag
      name: V
      to: [-2, 1]
      expect:
          showsOf:
              - {
                    name: o,
                    shows: "y = -2 x^{2} - 8 x - 7|( 1, -17 )|( 3, -49 )|( -2, 1 )",
                }
    - do: drag
      name: P1
      to: [-4, 7]
      expect:
          showsOf:
              - {
                    name: o,
                    shows: "y = -2 x^{2} - 10 x - 1|( -4, 7 )|( 3, -49 )|( -2.5, 11.5 )",
                }
    - do: reload
      expect:
          showsOf:
              - {
                    name: o,
                    shows: "y = -2 x^{2} - 10 x - 1|( -4, 7 )|( 3, -49 )|( -2.5, 11.5 )",
                }
    - do: drag
      name: P2
      to: [-4, 7]
      expect:
          showsOf:
              - {
                    name: o,
                    shows: "y = -2 x^{2} - 16 x - 25|( -4, 7 )|( -4, 7 )|( -4, 7 )",
                }
    - do: drag
      name: P2
      to: [1, 1]
      expect:
          showsOf:
              - {
                    name: o,
                    shows: "y = -2 x^{2} - 7.2 x + 10.2|( -4, 7 )|( 1, 1 )|( -1.8, 16.68 )",
                }
```

```yaml case
principle: INTERACTION-1.2
name: through three points, a point dragged, a coefficient or the vertex changed
doenetML: |
    <graph>
      <point name="P1">(1,2)</point>
      <point name="P2">(3,4)</point>
      <point name="P3">(5,7)</point>
      <parabola name="p" through="$P1 $P2 $P3"/>
      <point name="V" extend="$p.vertex"/>
    </graph>
    <mathInput name="b" bindValueTo="$p.b"/>
    <p name="o">$p.equation|$P1|$P2|$P3|$V</p>
expect:
    showsOf:
        - {
              name: o,
              shows: "y = 0.125 x^{2} + 0.5 x + 1.38|( 1, 2 )|( 3, 4 )|( 5, 7 )|( -2, 0.875 )",
          }
steps:
    - do: drag
      name: P2
      to: [3, 3]
      expect:
          showsOf:
              - {
                    name: o,
                    shows: "y = 0.375 x^{2} - x + 2.63|( 1, 2 )|( 3, 3 )|( 5, 7 )|( 1.33, 1.96 )",
                }
    - do: typeMath
      name: b
      value: "0"
      expect:
          showsOf:
              - {
                    name: o,
                    shows: "y = 0.375 x^{2} + 2.63|( 1, 3 )|( 3, 6 )|( 5, 12 )|( 0, 2.63 )",
                }
    - do: drag
      name: V
      to: [0, 0]
      expect:
          showsOf:
              - {
                    name: o,
                    shows: "y = 0.375 x^{2}|( 1, 0.375 )|( 3, 3.38 )|( 5, 9.38 )|( 0, 0 )",
                }
```

```yaml case
principle: INTERACTION-1.2
name: a vertex and a point, the point dragged, a coefficient changed, the vertex dragged
doenetML: |
    <graph>
      <point name="P1">(1,2)</point>
      <point name="P2">(3,4)</point>
      <parabola name="p" vertex="$P1" through="$P2"/>
      <point name="V" extend="$p.vertex"/>
    </graph>
    <mathInput name="a" bindValueTo="$p.a"/>
    <p name="o">$p.equation|$P1|$P2</p>
expect:
    showsOf:
        - { name: o, shows: "y = 0.5 x^{2} - x + 2.5|( 1, 2 )|( 3, 4 )" }
steps:
    - do: drag
      name: P2
      to: [3, 6]
      expect:
          showsOf:
              - { name: o, shows: "y = x^{2} - 2 x + 3|( 1, 2 )|( 3, 6 )" }
    - do: typeMath
      name: a
      value: "2"
      expect:
          showsOf:
              - {
                    name: o,
                    shows: "y = 2 x^{2} - 2 x + 3|( 0.5, 2.5 )|( 2.5, 10.5 )",
                }
    - do: drag
      name: P1
      to: [0, 0]
      expect:
          showsOf:
              - { name: o, shows: "y = 1.68 x^{2}|( 0, 0 )|( 2.5, 10.5 )" }
    - do: drag
      name: V
      to: [1, -1]
      expect:
          showsOf:
              - {
                    name: o,
                    shows: "y = 1.68 x^{2} - 3.36 x + 0.68|( 1, -1 )|( 3.5, 9.5 )",
                }
```

### parabola.fixed: `fixed` and `fixLocation` hold its coefficients

**Statement.** A parabola's coefficients, equation and vertex are its location (INHERITANCE-2.1), so
`fixed` and `fixLocation` refuse a change to them, as they do for every graphical object
(INHERITANCE-1.1, INHERITANCE-1.2): an input bound to `a`, `b` or `c` snaps back, with a warning at
the input (INTERACTION-1.1).

```yaml case
principle: [INHERITANCE-1.1, INHERITANCE-1.2, INHERITANCE-2.1]
name: "fixLocation or fixed: a coefficient typed snaps back"
doenetML: |
    <graph><parabola name="q" through="(0,0)" fixLocation/><parabola name="r" through="(0,0)" fixed/></graph>
    <mathInput name="mi" bindValueTo="$q.c"/><mathInput name="mf" bindValueTo="$r.c"/><mathInput name="free"/>
    <p name="o">$q.equation|$r.equation</p>
expect:
    showsOf:
        - { name: o, shows: "y = x^{2}|y = x^{2}" }
    diagnostics:
        - { level: warning, marks: '<mathInput name="mi" bindValueTo="$q.c"/>' }
        - { level: warning, marks: '<mathInput name="mf" bindValueTo="$r.c"/>' }
steps:
    - do: typeMath
      name: mi
      value: "3"
      expect:
          showsOf:
              - { name: o, shows: "y = x^{2}|y = x^{2}" }
              - { name: mi, shows: "[0]" }
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi" bindValueTo="$q.c"/>' }
              - { level: warning, marks: '<mathInput name="mf" bindValueTo="$r.c"/>' }
    - do: typeMath
      name: mf
      value: "3"
      expect:
          showsOf:
              - { name: o, shows: "y = x^{2}|y = x^{2}" }
              - { name: mf, shows: "[0]" }
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi" bindValueTo="$q.c"/>' }
              - { level: warning, marks: '<mathInput name="mf" bindValueTo="$r.c"/>' }
    - do: typeMath
      name: free
      value: "1"
      expect:
          showsOf:
              - { name: free, shows: "[1]" }
          diagnostics:
              - { level: warning, marks: '<mathInput name="mi" bindValueTo="$q.c"/>' }
              - { level: warning, marks: '<mathInput name="mf" bindValueTo="$r.c"/>' }
expectedFailures:
    js:
        ref: "#3178"
        reason: "no warning at the binding; typing snaps back"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\" bindValueTo=\"$q.c\"/>"'
            - 'after the load: no warning at "<mathInput name=\"mf\" bindValueTo=\"$r.c\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$q.c\"/>"'
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mf\" bindValueTo=\"$r.c\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$q.c\"/>"'
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mf\" bindValueTo=\"$r.c\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$q.c\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mf\" bindValueTo=\"$r.c\"/>"'
    cells:
        ref: "#4959"
        reason: "with fixLocation, a coefficient typed reaches the parabola, with no warning"
        fails:
            - 'after the load: no warning at "<mathInput name=\"mi\" bindValueTo=\"$q.c\"/>"'
            - "after step 1 (typeMath): o shows"
            - "after step 1 (typeMath): mi shows"
            - 'after step 1 (typeMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$q.c\"/>"'
            - "after step 2 (typeMath): o shows"
            - 'after step 2 (typeMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$q.c\"/>"'
            - 'after step 3 (typeMath): no warning at "<mathInput name=\"mi\" bindValueTo=\"$q.c\"/>"'
```

## Constraining a point

### parabola.constraint: a point constrained to a parabola goes to its nearest point

**Statement.** A parabola is an object a point can be constrained to: `<constrainTo>` puts the point
at the parabola's nearest point, as point.constraints states for every object (a point with a
coordinate that isn't a number keeps its coordinates), and a drag rests where the constraint puts
the drop point (point.drag-constrained).

```yaml case
name: a point goes to the nearest point of y = x², and a drag rests on it
doenetML: |
    <graph>
      <parabola name="p"/>
      <point name="A" x="3" y="0"><constrainTo>$p</constrainTo></point>
    </graph>
expect:
    references:
        - { ref: $A, value: "(1,1)" }
steps:
    - do: drag
      name: A
      to: [-3, 0]
      expect:
          references:
              - { ref: $A, value: "(-1,1)" }
```

```yaml case
name: a point with a coordinate that isn't a number, constrained to a parabola, keeps its coordinates
doenetML: |
    <graph><parabola name="q"/><point name="A">(a,9)<constrainTo>$q</constrainTo></point></graph>
expect: { references: [{ ref: $A, value: "(a,9)" }] }
```

## Errors

### parabola.no-flip-function: `flipFunction` isn't an attribute of a parabola

**Statement.** A parabola has no `flipFunction` attribute. Written on one, it is an attribute the
tag doesn't have: an error at the attribute, and the parabola is made as without it (DIAGNOSTICS-2.8).

```yaml case
principle: DIAGNOSTICS-2.8
name: flipFunction on a parabola is an error at the attribute, and the parabola is made without it
doenetML: |
    <graph><parabola name="pa" vertex="(1,2)" flipFunction/></graph>
    <p name="p">$pa.equation</p>
expect:
    showsOf:
        - { name: p, shows: "y = x^{2} - 2 x + 3" }
    diagnostics:
        - { level: error, marks: flipFunction, code: doenet-e0004 }
expectedFailures:
    js:
        ref: "#5110"
        reason: "flipFunction is taken as an attribute of a parabola"
        fails:
            - 'after the load: no error at "flipFunction"'
    cells:
        ref: "#5111"
        reason: "flipFunction is taken as an attribute of a parabola"
        fails:
            - 'after the load: no error at "flipFunction"'
```

## Open items

- **The vertex and the equation where `a` is 0, or from a blank point**: not stated. Where `a` is 0
  (three points on a line), the JavaScript core gives the vertex `(＿, ＿)`, the cells core
  `(NaN, NaN)`; from a blank point the cells core gives the equation `y = ＿ x^{2} + ＿ x + ＿`. Points
  no parabola passes through are decided (parabola.no-parabola).
- **What a graph lists it as**: not stated. In `shows`, the JavaScript core lists a parabola among
  a graph's kinds as `parabola`, the cells core as `curve`.
