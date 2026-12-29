# `<curve>`

What a `<curve>` does, so far only what is decided: the range of a curve made from a function, and how
a spline's control points are reached. This is a tag spec ([README](README.md)): each statement has an id from
what it says, and under it the cases that check it, run on the JavaScript core and the cells core.

## A curve of a function

### curve.function-range: `parMin` and `parMax` of a function's curve are the range it covers in its graph

**Statement.** `$c.parMin` and `$c.parMax` of a curve holding a function of one variable are the
attributes' values where they are written, unless one goes past the function's domain
(curve.function-domain). Where they aren't, they are the ends of the function's domain, cut to the graph's horizontal range, or to its vertical range with `flipFunction`: with no
domain, that range itself, with nothing added to it (that a core draws a little past the graph's edge
is a detail of the drawing). Outside a graph they are the ends of the domain, `-Infinity` and
`Infinity` with none.

```yaml case
name: the range not written is the domain cut to the graph's, and outside a graph the domain
doenetML: |
    <graph><curve name="a" parMin="-1" parMax="1"><function>x^2</function></curve><curve name="b"><function domain="(0,3)">x^2</function></curve><curve name="c"><function>x^2</function></curve></graph>
    <graph xMin="-2" xMax="8"><curve name="d"><function domain="(-5,30)">x^2</function></curve></graph>
    <graph yMin="-4" yMax="6"><curve name="e" flipFunction><function>x^2</function></curve></graph>
    <setup><curve name="f"><function domain="(0,3)">x^2</function></curve><curve name="g"><function>x^2</function></curve></setup>
expect:
    references:
        - { ref: $a.parMin, value: -1 }
        - { ref: $a.parMax, value: 1 }
        - { ref: $b.parMin, value: 0 }
        - { ref: $b.parMax, value: 3 }
        - { ref: $c.parMin, value: -10 }
        - { ref: $c.parMax, value: 10 }
        - { ref: $d.parMin, value: -2 }
        - { ref: $d.parMax, value: 8 }
        - { ref: $e.parMin, value: -4 }
        - { ref: $e.parMax, value: 6 }
        - { ref: $f.parMin, value: 0 }
        - { ref: $f.parMax, value: 3 }
        - { ref: $g.parMin, value: -.inf }
        - { ref: $g.parMax, value: .inf }
expectedFailures:
    js:
        ref: "#4778"
        reason: "a tenth of the graph's width, or its height, is added at each end"
        fails:
            - "after the load: $c.parMin is"
            - "after the load: $c.parMax is"
            - "after the load: $d.parMin is"
            - "after the load: $d.parMax is"
            - "after the load: $e.parMin is"
            - "after the load: $e.parMax is"
    cells:
        ref: "#4778"
        reason: "a tenth of the graph's width, or its height, is added at each end"
        fails:
            - "after the load: $c.parMin is"
            - "after the load: $c.parMax is"
            - "after the load: $d.parMin is"
            - "after the load: $d.parMax is"
            - "after the load: $e.parMin is"
            - "after the load: $e.parMax is"
```

### curve.function-domain: a function's curve is drawn only where the function is defined

**Statement.** A curve of a function stops at the ends of the function's domain, also where a written
`parMin` or `parMax` goes past them. Only the drawing stops there: `$c.parMin` and `$c.parMax` read as
written.

```yaml case
name: a written range past the function's domain is drawn within the domain
doenetML: <graph><curve name="c" parMin="-10" parMax="10"><function domain="(-1,1)">x^2</function></curve><curve name="d" parMin="0" parMax="2"><function domain="(-5,5)">x^2</function></curve></graph>
expect:
    renders:
        c: { extent: [-1, 1], passesThrough: [[-2, null], [0.5, 0.25], [2, null]] }
        d: { extent: [0, 2], passesThrough: [[-1, null], [1, 1], [3, null]] }
expectedFailures:
    js:
        ref: "#4778"
        reason: "the curve isn't kept to the function's domain"
        fails:
            - "after the load: renders c: extent"
            - "after the load: renders c: passesThrough"
    cells:
        ref: "#4778"
        reason: "the curve is drawn over the range written, past the function's domain"
        fails:
            - "after the load: renders c: extent"
            - "after the load: renders c: passesThrough"
```

```yaml case
name: parMin and parMax read as written past the function's domain
doenetML: <graph><curve name="c" parMin="-10" parMax="10"><function domain="(-1,1)">x^2</function></curve></graph><p name="p">$c.parMin $c.parMax</p>
expect: { showsOf: [{ name: p, shows: "-10 10" }] }
```

## Control points

### curve.control-points: a control point is reached by two indices, its through point's and its side's

**Statement.** Each point a spline goes through has two control points, one on each side of it, so
`$c.controlPoints[2][1]` is one of the second point's. One index alone names no point:
`$c.controlPoints[2]` is an error at the reference (DIAGNOSTICS-2.7).

```yaml case
name: one index into controlPoints is an error, and two name a point
principle: DIAGNOSTICS-2.7
doenetML: |
    <graph><curve name="c" through="(0,0) (1,2) (3,1)"><bezierControls/></curve></graph>
    <p name="p">$c.controlPoints[2]</p><setup><point name="P" extend="$c.controlPoints[2][1]"/></setup>
expect:
    showsOf: [{ name: p, shows: "⟦⟧" }]
    diagnostics: [{ level: error, marks: "$c.controlPoints[2]" }]
expectedFailures:
    js:
        ref: "#5156"
        reason: "both control points are shown, with no error"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "$c.controlPoints[2]"'
```

## Open items

- **What else a `<curve>` does** (a curve through points, a parametrized one, its drags, its
  extrapolation, its label and style): not stated yet.
