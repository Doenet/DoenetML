# `<curve>`

What a `<curve>` does: a function's curve, a parametrized one, and one through points, with the
controls that bend it, and a point held on any of them. This is a tag spec ([README](README.md)):
each statement has an id from what it says, and under it the cases that check it, run on the
JavaScript core and the cells core.

## A curve of a function

### curve.function: a curve holding a function, or its formula, is the function's graph

**Statement.** A `<curve>` holding a `<function>`, a reference to one, or a formula written in it is
drawn as the function's graph, `y` the function's value at `x`, and follows the values in it. A
formula written in the curve is in `x`, or in the variable `variable` names; a `<function>` written
in it has its own `variables`, or, with none written, the curve's `variable`. A reference to a
function keeps the function's own variable, whatever the curve's `variable`, so `<curve
variable="t">$f</curve>`, with `f` written in `x`, is `f`'s graph. With `flipFunction`
the two axes change places: the curve is drawn with `x` the function's value at `y`.

```yaml case
name: a function, a formula with references, and another variable, flipped or not
doenetML: |
    <setup><number name="a">3</number><math name="b">3</math></setup>
    <mathInput name="k" prefill="1"/>
    <graph>
      <function name="f">x^3-x</function>
      <curve name="c1"><function>x^3-x</function></curve><curve name="c2">x^3-x</curve><curve name="c3">x^$a-x</curve>
      <curve name="c4" variable="r">r^$b-r</curve><curve name="c5"><function variables="a">a^3-a</function></curve>
      <curve name="c6">$f</curve><curve name="c7">$$f(x)+1</curve><curve name="c8"><function>x^3-$k x</function></curve>
      <curve name="d1" flipFunction>x^3-x</curve><curve name="d2" flipFunction><function variables="a">a^3-a</function></curve>
    </graph>
    <p name="p">$c1.flipFunction $d1.flipFunction</p>
expect:
    renders:
        c1: { kind: curve, passesThrough: [[-1, 0], [0.5, -0.375], [2, 6]] }
        c2: { passesThrough: [[-1, 0], [0.5, -0.375], [2, 6]] }
        c3: { passesThrough: [[-1, 0], [0.5, -0.375], [2, 6]] }
        c4: { passesThrough: [[-1, 0], [0.5, -0.375], [2, 6]] }
        c5: { passesThrough: [[-1, 0], [0.5, -0.375], [2, 6]] }
        c6: { passesThrough: [[-1, 0], [0.5, -0.375], [2, 6]] }
        c7: { passesThrough: [[-1, 1], [0.5, 0.625], [2, 7]] }
        c8: { passesThrough: [[-1, 0], [0.5, -0.375], [2, 6]] }
        d1: { passesThrough: [[0, -1], [-0.375, 0.5], [6, 2], [0, 1]] }
        d2: { passesThrough: [[0, -1], [-0.375, 0.5], [6, 2], [0, 1]] }
    showsOf: [{ name: p, shows: "false true" }]
steps:
    - do: typeMath
      name: k
      value: "-2"
      expect:
          renders: { c8: { passesThrough: [[-1, -3], [0.5, 1.125], [2, 12]] } }
```

```yaml case
name: a function written in a curve with no variable of its own is in the curve's
doenetML: |
    <graph>
      <curve name="c1" variable="t"><function>t^2</function></curve><curve name="c2" variable="t"><function>x^2</function></curve>
      <curve name="c3" variable="t"><function variable="x">x^2</function></curve><curve name="c4" variable="t"><function>t</function><function>t^2</function></curve>
    </graph>
expect:
    renders:
        c1: { passesThrough: [[-1, 1], [2, 4]] }
        c2: { passesThrough: [[-1, null], [2, null]] }
        c3: { passesThrough: [[-1, 1], [2, 4]] }
        c4: { passesThrough: [[-1, 1], [2, 4]] }
```

```yaml case
name: a reference to a function in a curve with a variable keeps the function's own
doenetML: |
    <setup><function name="f">x^2</function><function name="g" variables="u">u+1</function></setup>
    <graph><curve name="c" variable="t">$f</curve><curve name="d" variable="t">$g</curve><curve name="e" variable="t">t+2</curve></graph>
expect:
    renders:
        c: { passesThrough: [[1, 1], [2, 4], [-3, 9]] }
        d: { passesThrough: [[1, 2], [2, 3]] }
        e: { passesThrough: [[1, 3]] }
expectedFailures:
    js:
        ref: "#5304"
        reason: "f's formula is read in the curve's variable, so nothing is drawn"
        fails:
            - "after the load: renders c: passesThrough"
```

### curve.functions: `$c.f` is the function a curve is made from, and `$c.fs` a parametrized curve's two

**Statement.** `$$c.f(3)` is the value at 3 of the function of the curve `c`, and the function can
be drawn or evaluated wherever a function is. `$c.fs[1]` and `$c.fs[2]` are a parametrized curve's,
for the horizontal and the vertical coordinate.

```yaml case
name: a curve's functions evaluated, and drawn in another graph
doenetML: |
    <graph><curve name="c"><function>x^2</function></curve><curve name="d" variable="t">(t+1,t^2)</curve></graph>
    <graph><function name="g" extend="$c.f"/><function name="h" extend="$d.fs[2]"/></graph>
    <curve name="e" parMin="-2" parMax="5"><function>x^2</function></curve>
    <p name="p">$$c.f(3), $$d.fs[1](3), $$d.fs[2](3), <evaluate function="$e.f" input="3"/></p>
expect:
    renders:
        g: { kind: curve, passesThrough: [[-1, 1], [2, 4]] }
        h: { kind: curve, passesThrough: [[-1, 1], [2, 4]] }
    showsOf: [{ name: p, shows: "9, 4, 9, 9" }]
expectedFailures:
    cells:
        ref: "#2999"
        reason: "a curve has no `f` or `fs`"
        fails:
            - "after the load: p shows"
            - "after the load: renders g: passesThrough"
            - "after the load: renders h: passesThrough"
            - 'after the load: unexpected error doenet-e0106 at "$c.f"'
            - 'after the load: unexpected error doenet-e0106 at "$d.fs[2]"'
            - 'after the load: unexpected error doenet-e0106 at "$$c.f(3)"'
            - 'after the load: unexpected error doenet-e0106 at "$$d.fs[1](3)"'
            - 'after the load: unexpected error doenet-e0106 at "$$d.fs[2](3)"'
            - 'after the load: unexpected error doenet-e0106 at "$e.f"'
```

### curve.function-range: `parMin` and `parMax` of a function's curve are the range it covers in its graph

**Statement.** `$c.parMin` and `$c.parMax` of a curve holding a function of one variable are the
attributes' values where they are written, also past the function's domain (curve.function-domain).
Where they aren't, they are the ends of the function's domain, cut to the graph's horizontal range,
or to its vertical range with `flipFunction`: with no domain, that range itself, with nothing added
to it (that a core draws a little past the graph's edge is a detail of the drawing). Outside a graph
they are the ends of the domain, `-Infinity` and `Infinity` with none.

```yaml case
name: the range not written is the domain cut to the graph's, and outside a graph the domain
doenetML: |
    <graph><curve name="a" parMin="-1" parMax="1"><function>x^2</function></curve><curve name="b"><function domain="(0,3)">x^2</function></curve><curve name="c"><function>x^2</function></curve></graph>
    <graph xMin="-2" xMax="8"><curve name="d"><function domain="(-5,30)">x^2</function></curve></graph>
    <graph yMin="-4" yMax="6"><curve name="e" flipFunction><function>x^2</function></curve><curve name="h" flipFunction><function domain="(0,30)">x^2</function></curve></graph>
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
        - { ref: $h.parMin, value: 0 }
        - { ref: $h.parMax, value: 6 }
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
            - "after the load: $h.parMax is"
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
            - "after the load: $h.parMax is"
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
        reason: "the range it is sent is the one written, though it has no height past the function's domain"
        fails:
            - "after the load: renders c: extent"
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

### curve.function-same-x: a function with two points at one `x` gives a curve nothing to draw

**Statement.** A curve holding a function through two points with one `x` isn't drawn while they
share it, and is drawn once they don't (function.same-x). The diagnostic is the function's, a
warning, an info or none by whether a reader can bring the points together or part them, at the
function's attribute, and the curve adds none of its own.

```yaml case
principle: [function.same-x, DIAGNOSTICS-2.9]
name: with points fixed at one x, points a slider can bring together, and points that stay apart
doenetML: |
    <slider name="s" from="1" to="6" step="1" initialValue="5"/>
    <graph>
      <curve name="a"><function through="(3,4) (3,5)"/></curve>
      <curve name="b"><function through="(3,4) ($s,5)"/></curve>
      <curve name="c"><function through="(3,4) (4,5)"/></curve>
    </graph>
expect:
    renders:
        a: { passesThrough: [[1, null], [3, null]] }
        b: { passesThrough: [[3, 4], [5, 5]] }
        c: { passesThrough: [[3, 4], [4, 5]] }
    diagnostics:
        - { level: warning, marks: 'through="(3,4) (3,5)"' }
        - { level: info, marks: 'through="(3,4) ($s,5)"' }
steps:
    - do: slide
      name: s
      to: 3
      expect:
          renders: { b: { passesThrough: [[3, null], [5, null]] }, c: { passesThrough: [[3, 4]] } }
expectedFailures:
    js:
        ref: "#5193, #3949"
        reason: "the diagnostics are at the function, and the info only while the points share an x"
        fails:
            - 'after the load: no warning at "through=\"(3,4) (3,5)\""'
            - 'after the load: no info at "through=\"(3,4) ($s,5)\""'
            - 'after the load: unexpected warning doenet-w0042 at "<function through=\"(3,4) (3,5)\"/>"'
            - 'after step 1 (slide): no warning at "through=\"(3,4) (3,5)\""'
            - 'after step 1 (slide): no info at "through=\"(3,4) ($s,5)\""'
            - 'after step 1 (slide): unexpected warning doenet-w0042 at "<function through=\"(3,4) (3,5)\"/>"'
            - 'after step 1 (slide): unexpected info doenet-w0042 at "<function through=\"(3,4) ($s,5)\"/>"'
    cells:
        ref: "#5193"
        reason: "no diagnostic"
        fails:
            - 'after the load: no warning at "through=\"(3,4) (3,5)\""'
            - 'after the load: no info at "through=\"(3,4) ($s,5)\""'
            - 'after step 1 (slide): no warning at "through=\"(3,4) (3,5)\""'
            - 'after step 1 (slide): no info at "through=\"(3,4) ($s,5)\""'
```

## A parametrized curve

### curve.parametrized: two functions of one variable, or a function giving a pair, trace a curve

**Statement.** A `<curve>` holding a pair of formulas, `(t^2,t^3)`, two `<function>`s, or one
function whose value is a pair is the curve of the points whose first coordinate is the first's
value and second the second's, for one value of the variable after another. A pair written in the
curve is in `x`, or in the variable `variable` names; a `<function>` written in it has its own
`variables`, or the curve's `variable` (curve.function). The curve follows the values in it.

```yaml case
name: a pair, two functions and a function giving a pair, in one variable or another
doenetML: |
    <setup><number name="a">3</number><math name="b">5</math><math name="v">t</math></setup>
    <graph>
      <curve name="c1">(5x^3,3x^5)</curve><curve name="c2">($b x^$a,$a x^$b)</curve><curve name="c3" variable="t">(5t^3,3t^5)</curve><curve name="c4" variable="$v">(5$v^3,3$v^5)</curve>
      <curve name="c5"><function variables="q">5q^3</function><function variables="u">3u^5</function></curve><curve name="c6"><function variables="q">(5q^3,3q^5)</function></curve>
    </graph>
expect:
    renders:
        c1: { kind: curve, passesThrough: [[5, 3], [-5, -3], [0.625, 0.09375]] }
        c2: { passesThrough: [[5, 3], [-5, -3], [0.625, 0.09375]] }
        c3: { passesThrough: [[5, 3], [-5, -3], [0.625, 0.09375]] }
        c4: { passesThrough: [[5, 3], [-5, -3], [0.625, 0.09375]] }
        c5: { passesThrough: [[5, 3], [-5, -3], [0.625, 0.09375]] }
        c6: { passesThrough: [[5, 3], [-5, -3], [0.625, 0.09375]] }
```

```yaml case
principle: function.graph
name: a function giving a pair is drawn in a graph as a parametrized curve, and a curve of a reference to it too
doenetML: <graph><function name="f" variables="t">(t^2,t)</function><curve name="c">$f</curve></graph>
expect:
    shows: "[graph: curve, curve]"
    renders:
        f: { passesThrough: [[4, 2], [4, -2], [-1, null]] }
        c: { passesThrough: [[4, 2], [4, -2], [-1, null]] }
expectedFailures:
    cells:
        ref: "#5257"
        reason: "drawn nowhere"
        fails:
            - "after the load: renders f: passesThrough"
            - "after the load: renders c: passesThrough"
```

```yaml case
name: a parametrized curve follows a value a reader enters
doenetML: |
    <mathInput name="mi" prefill="2"/>
    <graph><curve name="c"><function variables="t">t$mi+1</function><function variables="t">t^3-$mi</function></curve></graph>
expect:
    renders: { c: { passesThrough: [[1, -2], [3, -1], [5, 6]] } }
steps:
    - do: typeMath
      name: mi
      value: "-3"
      expect:
          renders: { c: { passesThrough: [[1, 3], [-2, 4], [4, 2]] } }
```

### curve.parametrized-range: `parMin` and `parMax` are the values a parametrized curve's variable runs between

**Statement.** The variable runs from `parMin` to `parMax`, -10 and 10 when not written, whatever
the bounds of the graph. Both are properties. The curve isn't drawn where one of its functions isn't
defined (function.domain), which changes neither. An extend or a copy that writes either has it, and
its source keeps its own.

```yaml case
principle: REFERENCES-1.5
name: the range not written, written, and written over on an extend, and a function with a domain
doenetML: |
    <graph>
      <curve name="a" variable="t">(t,t^2)</curve>
      <curve name="b" parMin="-1" parMax="0.5"><function variables="t">5t^3</function><function variables="t">3t^5</function></curve>
      <curve name="c" extend="$b" parMin="-2" parMax="0"/>
      <curve name="e"><function domain="[0,1]" variables="t">(t,t^2)</function></curve>
      <curve name="f"><function variables="t">t</function><function domain="[0,1]" variables="t">t^2</function></curve>
      <curve name="g" copy="$b" parMin="-2" parMax="0"/>
    </graph>
    <graph xMin="-100" xMax="100" yMin="-100" yMax="100"><curve name="d" variable="t">(t,t^2)</curve></graph>
    <p name="p">$a.parMin $a.parMax; $b.parMin $b.parMax; $c.parMin $c.parMax; $d.parMin $d.parMax; $e.parMin $e.parMax; $f.parMin $f.parMax; $g.parMin $g.parMax</p>
expect:
    renders:
        b: { passesThrough: [[-5, -3], [0.625, 0.09375], [0.8, null], [-5.2, null]] }
        c: { passesThrough: [[-5, -3], [-40, -96], [0, 0], [0.1, null]] }
        d: { passesThrough: [[-10, 100], [9, 81], [11, null], [-11, null]] }
        e: { passesThrough: [[0.2, 0.04], [0.5, 0.25], [0.9, 0.81], [-0.5, null], [1.5, null]] }
        f: { passesThrough: [[0.2, 0.04], [0.5, 0.25], [0.9, 0.81], [-0.5, null], [1.5, null]] }
        g: { passesThrough: [[-5, -3], [-40, -96], [0, 0], [0.1, null]] }
    showsOf: [{ name: p, shows: "-10 10; -1 0.5; -2 0; -10 10; -10 10; -10 10; -2 0" }]
```

## A point on a curve

### curve.constraint-target: a point constrained to a curve is held on it, and one attracted to it moves there when near

**Statement.** A point constrained to a curve through points, or to a parametrized one, is at the
curve's nearest point to where it is put, an end of it when that is the nearest. One constrained to
a function's curve keeps its `x`, or with `flipFunction` its `y`, and takes the function's value
there (function.constrain-to); past the function's domain, or past the `parMin` or the `parMax`
written on the curve, it is at the nearer end of what is drawn (curve.function-domain). With
`nearestPointAsCurve`, on the curve or on the function in it, it is at the nearest point of what is
drawn of the function's curve instead. `relativeToGraphScales` measures how near in the graph's
scales, each axis by its width. A point attracted to a curve (`<attractTo>`) moves to the same place
when that is near (point.attraction).

```yaml case
name: a function's curve holds the point at its x, or its y when flipped
doenetML: |
    <graph><curve name="c"><function variables="u">u^4-5u^2</function></curve><point name="P" x="3" y="5"><constrainTo>$c</constrainTo></point></graph>
    <graph><curve name="d" flipFunction><function variables="u">u^4-5u^2</function></curve><point name="Q" x="5" y="3"><constrainTo>$d</constrainTo></point></graph>
    <p name="p">($P.x,$P.y) ($Q.x,$Q.y)</p>
expect:
    showsOf: [{ name: p, shows: "(3,36) (36,3)" }]
steps:
    - { do: drag, name: P, to: [1.5, -1.5], expect: { showsOf: [{ name: p, shows: "(1.5,-6.19) (36,3)" }] } }
    - { do: drag, name: Q, to: [-1.5, 1.5], expect: { showsOf: [{ name: p, shows: "(1.5,-6.19) (-6.19,1.5)" }] } }
    - { do: drag, name: Q, to: [-10, -0.1], expect: { showsOf: [{ name: p, shows: "(1.5,-6.19) (-0.0499,-0.1)" }] } }
```

```yaml case
name: nearestPointAsCurve on the curve, or on its function, holds the point at the nearest point
doenetML: |
    <graph><curve name="c" nearestPointAsCurve><function variables="u">u^4-5u^2</function></curve><point name="P" x="3" y="5"><constrainTo>$c</constrainTo></point></graph>
    <graph><curve name="d"><function variables="u" nearestPointAsCurve>u^4-5u^2</function></curve><point name="Q" x="3" y="5"><constrainTo>$d</constrainTo></point></graph>
    <graph><curve name="e" flipFunction nearestPointAsCurve><function variables="u">u^4-5u^2</function></curve><point name="R" x="5" y="3"><constrainTo>$e</constrainTo></point></graph>
    <graph><function name="f" variables="u" nearestPointAsCurve>u^4-5u^2</function><point name="S" x="3" y="5"><constrainTo>$f</constrainTo></point></graph>
    <p name="p">($P.x,$P.y) ($Q.x,$Q.y) ($R.x,$R.y) ($S.x,$S.y)</p>
expect:
    showsOf: [{ name: p, shows: "(2.42,5.02) (2.42,5.02) (5.02,2.42) (2.42,5.02)" }]
steps:
    - { do: drag, name: P, to: [1.5, -1.5], expect: { showsOf: [{ name: p, shows: "(2.16,-1.54) (2.42,5.02) (5.02,2.42) (2.42,5.02)" }] } }
    - { do: drag, name: P, to: [-0.1, -10], expect: { showsOf: [{ name: p, shows: "(-1.56,-6.25) (2.42,5.02) (5.02,2.42) (2.42,5.02)" }] } }
    - { do: drag, name: R, to: [-10, 0.1], expect: { showsOf: [{ name: p, shows: "(-1.56,-6.25) (2.42,5.02) (-6.25,1.56) (2.42,5.02)" }] } }
    - { do: drag, name: R, to: [-3, 5], expect: { showsOf: [{ name: p, shows: "(-1.56,-6.25) (2.42,5.02) (-2.81,2.09) (2.42,5.02)" }] } }
    - { do: drag, name: Q, to: [5, -3], expect: { showsOf: [{ name: p, shows: "(-1.56,-6.25) (2.09,-2.81) (-2.81,2.09) (2.42,5.02)" }] } }
    - { do: drag, name: S, to: [5, -3], expect: { showsOf: [{ name: p, shows: "(-1.56,-6.25) (2.09,-2.81) (-2.81,2.09) (2.09,-2.81)" }] } }
```

```yaml case
name: in the graph's scales, a function's curve still keeps the x, or the y, and stops at the ends of the domain
doenetML: |
    <graph yMin="-45" yMax="120" xMin="-1" xMax="5.5"><curve name="c"><function domain="[0,5]">4x</function></curve><point name="P" x="1.5" y="2"><constrainTo relativeToGraphScales>$c</constrainTo></point></graph>
    <graph yMin="-45" yMax="120" xMin="-1" xMax="5.5"><curve name="d" flipFunction><function domain="[-20,100]">x/50+2</function></curve><point name="Q" x="2" y="10"><constrainTo relativeToGraphScales>$d</constrainTo></point></graph>
    <p name="p">($P.x,$P.y) ($Q.x,$Q.y)</p>
expect:
    showsOf: [{ name: p, shows: "(1.5,6) (2.2,10)" }]
steps:
    - { do: drag, name: P, to: [5.4, -30], expect: { showsOf: [{ name: p, shows: "(5,20) (2.2,10)" }] } }
    - { do: drag, name: P, to: [-0.5, 90], expect: { showsOf: [{ name: p, shows: "(0,0) (2.2,10)" }] } }
    - { do: drag, name: Q, to: [5, 90], expect: { showsOf: [{ name: p, shows: "(0,0) (3.8,90)" }] } }
    - { do: drag, name: Q, to: [0, 115], expect: { showsOf: [{ name: p, shows: "(0,0) (4,100)" }] } }
    - { do: drag, name: Q, to: [5, -40], expect: { showsOf: [{ name: p, shows: "(0,0) (1.6,-20)" }] } }
```

```yaml case
name: the nearest point of a parametrized curve, and its end when the range a reader sets stops short
doenetML: |
    <p><mathInput name="lo" prefill="-2"/><mathInput name="hi" prefill="2"/></p>
    <graph><curve name="c" parMin="$lo" parMax="$hi"><function variables="s">s^3</function><function variables="s">sin(2s)</function></curve><point name="P" x="7" y="1"><constrainTo>$c</constrainTo></point></graph>
    <graph><curve name="d" parMin="$lo" parMax="$hi"><function variables="s">(s^3,sin(2s))</function></curve><point name="Q" x="7" y="1"><constrainTo>$d</constrainTo></point></graph>
    <graph><function name="f" variables="s">(s^3,s)</function><point name="R" x="9" y="-1"><constrainTo>$f</constrainTo></point></graph>
    <p name="p">($P.x,$P.y) ($Q.x,$Q.y)</p><p name="r">($R.x,$R.y)</p>
expect:
    showsOf: [{ name: p, shows: "(6.76,-0.597) (6.76,-0.597)" }, { name: r, shows: "(8.76,2.06)" }]
    diagnostics:
        - { level: info, marks: 'parMin="$lo"' }
        - { level: info, marks: 'parMax="$hi"' }
        - { level: info, marks: 'parMin="$lo"' }
        - { level: info, marks: 'parMax="$hi"' }
steps:
    - { do: drag, name: P, to: [-10, 2], expect: { showsOf: [{ name: p, shows: "(-8,0.757) (6.76,-0.597)" }] } }
    - do: typeMath
      name: lo
      value: "-1"
      expect: { showsOf: [{ name: p, shows: "(-1,-0.909) (6.76,-0.597)" }] }
    - do: typeMath
      name: hi
      value: "1"
      expect: { showsOf: [{ name: p, shows: "(-1,-0.909) (1,0.909)" }] }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "parMin=\"$lo\""'
            - 'no info at "parMax=\"$hi\""'
    cells:
        ref: "#5258, #5180"
        reason: "a constraint to a parametrized curve is refused, and no info at load"
        fails:
            - 'no info at "parMin=\"$lo\""'
            - 'no info at "parMax=\"$hi\""'
            - "after the load: p shows"
            - "after the load: r shows"
            - 'after the load: unexpected error cells-unsupported at "<constrainTo>$c</constrainTo>"'
            - 'after the load: unexpected error cells-unsupported at "<constrainTo>$d</constrainTo>"'
            - "after step 1 (drag): p shows"
            - 'after step 1 (drag): unexpected error cells-unsupported at "<constrainTo>$c</constrainTo>"'
            - 'after step 1 (drag): unexpected error cells-unsupported at "<constrainTo>$d</constrainTo>"'
            - "after step 2 (typeMath): p shows"
            - 'after step 2 (typeMath): unexpected error cells-unsupported at "<constrainTo>$c</constrainTo>"'
            - 'after step 2 (typeMath): unexpected error cells-unsupported at "<constrainTo>$d</constrainTo>"'
            - "after step 3 (typeMath): p shows"
            - 'after step 3 (typeMath): unexpected error cells-unsupported at "<constrainTo>$c</constrainTo>"'
            - 'after step 3 (typeMath): unexpected error cells-unsupported at "<constrainTo>$d</constrainTo>"'
```

```yaml case
name: in the graph's scales, the nearest point of an ellipse is the one a circle has there
doenetML: |
    <graph xMin="-110" xMax="110" yMin="-0.11" yMax="0.11"><curve name="c" variable="t">(100cos(t),0.1sin(t))</curve><point name="P" x="1" y="0.001"><constrainTo relativeToGraphScales>$c</constrainTo></point></graph>
    <p name="p">($P.x,$P.y)</p>
expect:
    showsOf: [{ name: p, shows: "(70.71,0.0707)" }]
steps:
    - { do: drag, name: P, to: [-2, -0.001], expect: { showsOf: [{ name: p, shows: "(-89.44,-0.0447)" }] } }
expectedFailures:
    cells:
        ref: "#5258"
        reason: "a constraint to a parametrized curve is refused"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unsupported at "<constrainTo relativeToGraphScales>$c</constrainTo>"'
            - "after step 1 (drag): p shows"
            - 'after step 1 (drag): unexpected error cells-unsupported at "<constrainTo relativeToGraphScales>$c</constrainTo>"'
```

```yaml case
name: the nearest point of a curve through points, on it, at its end, and past its end where it is extrapolated
doenetML: |
    <p><booleanInput name="on"/></p>
    <graph><curve name="c" through="(-6,0) (0,0) (6,3)" splineTension="0" extrapolateForward="$on"/><point name="P" x="-3" y="4"><constrainTo>$c</constrainTo></point><point name="Q" x="-9" y="1"><constrainTo>$c</constrainTo></point></graph>
    <graph><curve name="d" through="(0,0) (1,1)" extrapolateForward="$on"><bezierControls>(-0.2,-0.2) (-0.2,-0.2)</bezierControls></curve><point name="R" x="8" y="6"><constrainTo>$d</constrainTo></point></graph>
    <p name="p">($P.x,$P.y) ($Q.x,$Q.y) ($R.x,$R.y)</p>
expect:
    showsOf: [{ name: p, shows: "(-3,0) (-6,0) (1,1)" }]
steps:
    - { do: drag, name: P, to: [3, 4], expect: { showsOf: [{ name: p, shows: "(4,2) (-6,0) (1,1)" }] } }
    - { do: setBoolean, name: on, value: true, expect: { showsOf: [{ name: p, shows: "(4,2) (-6,0) (7,7)" }] } }
    - { do: drag, name: R, to: [-3, 0.5], expect: { showsOf: [{ name: p, shows: "(4,2) (-6,0) (0,0)" }] } }
expectedFailures:
    cells:
        ref: "#5258"
        reason: "a constraint to a curve through points is refused"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unsupported at "<constrainTo>$c</constrainTo>"'
            - 'after the load: unexpected error cells-unsupported at "<constrainTo>$d</constrainTo>"'
            - "after step 1 (drag): p shows"
            - 'after step 1 (drag): unexpected error cells-unsupported at "<constrainTo>$c</constrainTo>"'
            - 'after step 1 (drag): unexpected error cells-unsupported at "<constrainTo>$d</constrainTo>"'
            - "after step 2 (setBoolean): p shows"
            - 'after step 2 (setBoolean): unexpected error cells-unsupported at "<constrainTo>$c</constrainTo>"'
            - 'after step 2 (setBoolean): unexpected error cells-unsupported at "<constrainTo>$d</constrainTo>"'
            - "after step 3 (drag): p shows"
            - 'after step 3 (drag): unexpected error cells-unsupported at "<constrainTo>$c</constrainTo>"'
            - 'after step 3 (drag): unexpected error cells-unsupported at "<constrainTo>$d</constrainTo>"'
```

```yaml case
name: a curve written in the constraint, an extend with nearestPointAsCurve
doenetML: |
    <graph><curve name="c" flipFunction><function variables="u">u^4-5u^2</function></curve><point name="P" x="5" y="3"><constrainTo><curve extend="$c" nearestPointAsCurve/></constrainTo></point></graph>
    <p name="p">($P.x,$P.y)</p>
expect:
    showsOf: [{ name: p, shows: "(5.02,2.42)" }]
expectedFailures:
    cells:
        ref: "#5258"
        reason: "a curve written in the constraint is refused"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unsupported at "<constrainTo><curve extend=\"$c\" nearestPointAsCurve/></constrainTo>"'
```

```yaml case
principle: point.attraction
name: a point attracted to a curve of each kind moves to it when it is near
doenetML: |
    <graph><curve name="c" variable="t">(t^2,t)</curve><point name="P" x="1" y="1.2"><attractTo>$c</attractTo></point></graph>
    <graph><curve name="d" through="(-6,0) (0,0) (6,0)"/><point name="Q" x="3" y="0.2"><attractTo>$d</attractTo></point></graph>
    <graph><curve name="e">x^2</curve><point name="R" x="2" y="4.2"><attractTo>$e</attractTo></point></graph>
    <p name="p">($P.x,$P.y) ($Q.x,$Q.y) ($R.x,$R.y)</p>
expect:
    showsOf: [{ name: p, shows: "(1.08,1.04) (3,0) (2,4)" }]
steps:
    - { do: drag, name: P, to: [-3, 4], expect: { showsOf: [{ name: p, shows: "(-3,4) (3,0) (2,4)" }] } }
    - { do: drag, name: Q, to: [1, 0.3], expect: { showsOf: [{ name: p, shows: "(-3,4) (1,0) (2,4)" }] } }
    - { do: drag, name: Q, to: [1, 3], expect: { showsOf: [{ name: p, shows: "(-3,4) (1,3) (2,4)" }] } }
expectedFailures:
    cells:
        ref: "#5258"
        reason: "an attraction to a curve that isn't one function's is refused"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unsupported at "<attractTo>$c</attractTo>"'
            - 'after the load: unexpected error cells-unsupported at "<attractTo>$d</attractTo>"'
            - "after step 1 (drag): p shows"
            - 'after step 1 (drag): unexpected error cells-unsupported at "<attractTo>$c</attractTo>"'
            - 'after step 1 (drag): unexpected error cells-unsupported at "<attractTo>$d</attractTo>"'
            - "after step 2 (drag): p shows"
            - 'after step 2 (drag): unexpected error cells-unsupported at "<attractTo>$c</attractTo>"'
            - 'after step 2 (drag): unexpected error cells-unsupported at "<attractTo>$d</attractTo>"'
            - 'after step 3 (drag): unexpected error cells-unsupported at "<attractTo>$c</attractTo>"'
            - 'after step 3 (drag): unexpected error cells-unsupported at "<attractTo>$d</attractTo>"'
```

```yaml case
name: a parametrized curve of a function with a domain holds the point at its nearest point within it
doenetML: |
    <graph><curve name="c"><function domain="[0,1]" variables="t">(t,t^2)</function></curve><point name="P" x="3" y="5"><constrainTo>$c</constrainTo></point></graph>
    <p name="p">($P.x,$P.y)</p>
expect: { showsOf: [{ name: p, shows: "(1,1)" }] }
expectedFailures:
    js:
        ref: "#5279"
        reason: "the point stays where it is put"
        fails:
            - "after the load: p shows"
    cells:
        ref: "#5258"
        reason: "refused"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error cells-unsupported at "<constrainTo>$c</constrainTo>"'
```

```yaml case
name: a function's curve drawn from parMin to parMax holds the point within them, at its x or its nearest point
doenetML: |
    <graph><curve name="c" parMin="-1" parMax="2">x^2</curve><point name="P" x="1" y="5"><constrainTo>$c</constrainTo></point></graph>
    <graph><curve name="d" flipFunction parMin="-1" parMax="2">x^2</curve><point name="Q" x="5" y="1"><constrainTo>$d</constrainTo></point></graph>
    <graph><curve name="e" nearestPointAsCurve parMin="-1" parMax="2">x^2</curve><point name="R" x="1" y="1"><constrainTo>$e</constrainTo></point></graph>
    <graph><curve name="f" parMin="-1" parMax="2"><function domain="[0,1]">x^2</function></curve><point name="S" x="0.5" y="1"><constrainTo>$f</constrainTo></point></graph>
    <p name="p">($P.x,$P.y) ($Q.x,$Q.y) ($R.x,$R.y) ($S.x,$S.y)</p>
expect:
    showsOf: [{ name: p, shows: "(1,1) (1,1) (1,1) (0.5,0.25)" }]
steps:
    - { do: drag, name: P, to: [3, 1], expect: { showsOf: [{ name: p, shows: "(2,4) (1,1) (1,1) (0.5,0.25)" }] } }
    - { do: drag, name: P, to: [-4, 1], expect: { showsOf: [{ name: p, shows: "(-1,1) (1,1) (1,1) (0.5,0.25)" }] } }
    - { do: drag, name: Q, to: [1, 3], expect: { showsOf: [{ name: p, shows: "(-1,1) (4,2) (1,1) (0.5,0.25)" }] } }
    - { do: drag, name: R, to: [3, 9], expect: { showsOf: [{ name: p, shows: "(-1,1) (4,2) (2,4) (0.5,0.25)" }] } }
    - { do: drag, name: S, to: [1.5, 3], expect: { showsOf: [{ name: p, shows: "(-1,1) (4,2) (2,4) (1,1)" }] } }
expectedFailures:
    js:
        ref: "#5302"
        reason: "the point keeps its x past the ends drawn, and stops just short of a domain's closed end"
        fails:
            - "after step 1 (drag): p shows"
            - "after step 2 (drag): p shows"
            - "after step 3 (drag): p shows"
            - "after step 4 (drag): p shows"
            - "after step 5 (drag): p shows"
    cells:
        ref: "#5302"
        reason: "the point keeps its x past the ends drawn, and its nearest point is on the whole curve"
        fails:
            - "after step 1 (drag): p shows"
            - "after step 2 (drag): p shows"
            - "after step 3 (drag): p shows"
            - "after step 4 (drag): p shows"
            - "after step 5 (drag): p shows"
```

```yaml case
name: the ends a point stops at follow a parMax a reader sets
doenetML: |
    <mathInput name="b" prefill="2"/>
    <graph><curve name="c" parMin="0" parMax="$b">x^2</curve><point name="P" x="1" y="5"><constrainTo>$c</constrainTo></point></graph>
    <p name="p">($P.x,$P.y)</p>
expect:
    showsOf: [{ name: p, shows: "(1,1)" }]
    diagnostics: [{ level: info, marks: 'parMax="$b"' }]
steps:
    - { do: drag, name: P, to: [2.5, 1], expect: { showsOf: [{ name: p, shows: "(2,4)" }] } }
    - { do: typeMath, name: b, value: "1", expect: { showsOf: [{ name: p, shows: "(1,1)" }] } }
    - { do: typeMath, name: b, value: "3", expect: { showsOf: [{ name: p, shows: "(2,4)" }] } }
expectedFailures:
    js:
        ref: "#5302, #3949"
        reason: "the point keeps its x past the end drawn, and no info"
        fails:
            - 'no info at "parMax=\"$b\""'
            - "after step 1 (drag): p shows"
            - "after step 2 (typeMath): p shows"
            - "after step 3 (typeMath): p shows"
    cells:
        ref: "#5302, #5180"
        reason: "the point keeps its x past the end drawn, and no info"
        fails:
            - 'no info at "parMax=\"$b\""'
            - "after step 1 (drag): p shows"
            - "after step 2 (typeMath): p shows"
            - "after step 3 (typeMath): p shows"
```

## Label and style

### curve.label: a curve's label

**Statement.** A `<label>` in a curve is its label, beside the curve in a graph: a curve through
points, a function's, whose formula it is no part of, or a parametrized one. `$c.label` is its text.

```yaml case
name: a label with math on a curve of each kind, following a value
doenetML: |
    <mathInput name="mi" prefill="-2"/>
    <setup><number name="a">3</number><math name="b">5</math></setup>
    <graph>
      <curve name="s" through="(-1,2) (2,$mi)"><label>Hi <m>$mi</m></label></curve>
      <curve name="f"><function>x^3-x</function><label>hello <m>x^3-x</m></label></curve>
      <curve name="t">($b x^$a,$a x^$b)<label><math>($b t^$a,$a t^$b)</math></label></curve>
    </graph>
    <p name="p">$s.label; $f.label; $t.label</p>
expect:
    renders:
        s: { label: 'Hi \(-2\)', labelHasLatex: true, passesThrough: [[2, -2]] }
        f: { label: 'hello \(x^3-x\)', labelHasLatex: true, passesThrough: [[2, 6]] }
        t: { label: '\(\left( 5 t^{3}, 3 t^{5} \right)\)', labelHasLatex: true, passesThrough: [[5, 3]] }
    showsOf: [{ name: p, shows: "Hi -2; hello x^3-x; (5 t^{3}, 3 t^{5})" }]
    diagnostics:
        - { level: info, marks: 'through="(-1,2) (2,$mi)"' }
steps:
    - do: typeMath
      name: mi
      value: "4"
      expect:
          renders: { s: { label: 'Hi \(4\)', passesThrough: [[2, 4]] } }
          showsOf: [{ name: p, shows: "Hi 4; hello x^3-x; (5 t^{3}, 3 t^{5})" }]
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "through=\"(-1,2) (2,$mi)\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "through=\"(-1,2) (2,$mi)\""'
```

### curve.style-description: a curve's style in words

**Statement.** A curve's style is described in words as any object's is (INHERITANCE-1.14):
`$c.styleDescription` is its line's width, dash and color, the usual width and a solid line left out,
and `$c.styleDescriptionWithNoun` is the same with the noun, `curve`.

```yaml case
name: the style in words, and with its noun
doenetML: |
    <setup><styleDefinition styleNumber="7" lineColor="#540907" lineColorWord="dark red" lineWidth="2" lineStyle="dashed"/></setup>
    <graph><curve name="a" through="(0,0) (0,2) (2,0)"/><curve name="b" through="(2,2) (2,4) (4,2)" styleNumber="7"/><curve name="c" styleNumber="5">x^2</curve></graph>
    <p name="p">$a.styleDescription; $b.styleDescriptionWithNoun; $c.styleDescriptionWithNoun</p>
expect:
    renders: { b: { style: { lineColor: "#540907", lineWidth: 2, lineStyle: dashed } } }
    showsOf: [{ name: p, shows: "thick blue; dashed dark red curve; thin black curve" }]
```

## A curve through points

### curve.through: a curve with `through` is one curve through its points, in the order written

**Statement.** `through` is a list of points: coordinates, references to points, or a repeat of
points. The curve goes through each in turn, and follows them when one changes or their number does.
One read from what a reader enters has an info at `through`, at load (DIAGNOSTICS-2.9).
A function or a formula written in a curve with `through` does nothing, and neither does a
`<bezierControls>` in a curve without it: each is ignored, with a warning (DIAGNOSTICS-2.1).
`$c.throughPoints` are its points, `$c.throughPoints[2]` the second and `$c.throughPoints[2][1]` its
first coordinate.

```yaml case
name: coordinates written with a value a reader enters are followed
doenetML: |
    <mathInput name="mi" prefill="-2"/>
    <graph><curve name="c" through="(-1,2) (2,$mi) (2$mi,-4) (5,6)"/></graph>
    <p name="p">$c.throughPoints</p><p name="q">$c.throughPoints[3], $c.throughPoints[3][1]</p>
expect:
    renders: { c: { kind: curve, passesThrough: [[-1, 2], [2, -2], [-4, -4], [5, 6]] } }
    showsOf:
        - { name: p, shows: "(-1, 2), (2, -2), (-4, -4), (5, 6)" }
        - { name: q, shows: "(-4, -4), -4" }
    diagnostics:
        - { level: info, marks: 'through="(-1,2) (2,$mi) (2$mi,-4) (5,6)"' }
steps:
    - do: typeMath
      name: mi
      value: "4"
      expect:
          renders: { c: { passesThrough: [[-1, 2], [2, 4], [8, -4], [5, 6]] } }
          showsOf:
              - { name: p, shows: "(-1, 2), (2, 4), (8, -4), (5, 6)" }
              - { name: q, shows: "(8, -4), 8" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "through=\"(-1,2) (2,$mi) (2$mi,-4) (5,6)\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "through=\"(-1,2) (2,$mi) (2$mi,-4) (5,6)\""'
```

```yaml case
name: a curve through points of the graph follows one dragged, and one a value moves
doenetML: |
    <mathInput name="mi" prefill="-2"/>
    <graph>
      <point name="A">(-1,2)</point><point name="B">(2,$mi)</point><point name="C">(2$mi,-4)</point><point name="D">(5,6)</point>
      <curve name="c" through="$A $B $C $D"/>
    </graph>
expect:
    renders: { c: { passesThrough: [[-1, 2], [2, -2], [-4, -4], [5, 6]] } }
    diagnostics:
        - { level: info, marks: 'through="$A $B $C $D"' }
        - { level: info, marks: '<point name="B">(2,$mi)</point>' }
        - { level: info, marks: '<point name="C">(2$mi,-4)</point>' }
steps:
    - do: typeMath
      name: mi
      value: "4"
      expect:
          renders: { c: { passesThrough: [[2, 4], [8, -4]] } }
    - do: drag
      name: B
      to: [5, 7]
      expect:
          renders: { c: { passesThrough: [[-1, 2], [5, 7], [14, -4], [5, 6]] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "through=\"$A $B $C $D\""'
            - 'no info at "<point name=\"B\">(2,$mi)</point>"'
            - 'no info at "<point name=\"C\">(2$mi,-4)</point>"'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "through=\"$A $B $C $D\""'
            - 'no info at "<point name=\"B\">(2,$mi)</point>"'
            - 'no info at "<point name=\"C\">(2$mi,-4)</point>"'
```

```yaml case
name: through a repeat of points, as many as a reader asks for
doenetML: |
    <p><mathInput name="n" prefill="3"/></p>
    <repeatForSequence hide name="r" from="0" length="$n" valueName="x"><point>($x,2$x)</point></repeatForSequence>
    <graph><curve name="c" through="$r"/></graph>
    <p name="p">$c.throughPoints</p>
expect:
    renders: { c: { passesThrough: [[0, 0], [1, 2], [2, 4], [3, null]] } }
    showsOf: [{ name: p, shows: "(0, 0), (1, 2), (2, 4)" }]
    diagnostics: [{ level: info, marks: 'length="$n"' }]
steps:
    - do: typeMath
      name: n
      value: "5"
      expect:
          renders: { c: { passesThrough: [[0, 0], [2, 4], [4, 8], [5, null]] } }
          showsOf: [{ name: p, shows: "(0, 0), (1, 2), (2, 4), (3, 6), (4, 8)" }]
    - do: typeMath
      name: n
      value: "2"
      expect:
          renders: { c: { passesThrough: [[0, 0], [1, 2], [2, null]] } }
          showsOf: [{ name: p, shows: "(0, 0), (1, 2)" }]
    - do: typeMath
      name: n
      value: "0"
      expect:
          renders: { c: { passesThrough: [[0, null], [1, null]] } }
          showsOf: [{ name: p, shows: "" }]
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "length=\"$n\""'
    cells:
        ref: "#5262, #3798"
        reason: "the curve is refused, and no info at load"
        fails:
            - 'no info at "length=\"$n\""'
            - "after the load: p shows"
            - "after the load: renders c: it"
            - 'after the load: unexpected error cells-arity-mismatch at "<curve name=\"c\" through=\"$r\"/>"'
            - "after step 1 (typeMath): p shows"
            - "after step 1 (typeMath): renders c: it"
            - 'after step 1 (typeMath): unexpected error cells-arity-mismatch at "<curve name=\"c\" through=\"$r\"/>"'
            - "after step 2 (typeMath): p shows"
            - "after step 2 (typeMath): renders c: it"
            - 'after step 2 (typeMath): unexpected error cells-arity-mismatch at "<curve name=\"c\" through=\"$r\"/>"'
            - "after step 3 (typeMath): p shows"
            - "after step 3 (typeMath): renders c: it"
            - 'after step 3 (typeMath): unexpected error cells-arity-mismatch at "<curve name=\"c\" through=\"$r\"/>"'
```

```yaml case
principle: DIAGNOSTICS-2.1
name: a function or a formula beside through, and bezierControls without through, are ignored with a warning
doenetML: |
    <setup><function name="f">x^2</function></setup>
    <graph>
      <curve name="a" through="(1,2) (3,4)"><function>x^2</function></curve>
      <curve name="b" through="(1,2) (3,4)">x^2</curve>
      <curve name="c" through="(1,2) (3,4)">$f</curve>
      <curve name="d"><function>x^2</function><bezierControls>(1,1)</bezierControls></curve>
    </graph>
expect:
    renders:
        a: { passesThrough: [[1, 2], [3, 4], [2, 3], [0, null]] }
        b: { passesThrough: [[1, 2], [3, 4], [2, 3], [0, null]] }
        c: { passesThrough: [[1, 2], [3, 4], [2, 3], [0, null]] }
        d: { passesThrough: [[1, 1], [2, 4]] }
    diagnostics:
        - { level: warning, marks: "<function>x^2</function>" }
        - { level: warning, marks: '<curve name="b" through="(1,2) (3,4)">x^2</curve>' }
        - { level: warning, marks: "$f" }
        - { level: warning, marks: "<bezierControls>(1,1)</bezierControls>" }
expectedFailures:
    js:
        ref: "#5305"
        reason: "no diagnostic"
        fails:
            - 'no warning at "<function>x^2</function>"'
            - 'no warning at "<curve name=\"b\" through=\"(1,2) (3,4)\">x^2</curve>"'
            - 'no warning at "$f"'
            - 'no warning at "<bezierControls>(1,1)</bezierControls>"'
    cells:
        ref: "#5305"
        reason: "no diagnostic"
        fails:
            - 'no warning at "<function>x^2</function>"'
            - 'no warning at "<curve name=\"b\" through=\"(1,2) (3,4)\">x^2</curve>"'
            - 'no warning at "$f"'
            - 'no warning at "<bezierControls>(1,1)</bezierControls>"'
```

### curve.through-not-numbers: a curve isn't drawn on either side of a point with a coordinate that isn't a number

**Statement.** The curve isn't drawn on either side of one of its points while that point has a
coordinate with no real value, and is drawn there once it has one. Its points keep their math. A
control point given for one of its other points (curve.controls) is that point plus its vector as
before; one whose point has no value is no number, never the vector alone. Where the controls are
the curve's own, those of the points next to it aren't numbers either, so the curve isn't drawn on
either side of those: one through three points isn't drawn at all. The rest of a longer curve is
drawn.

```yaml case
principle: VALUES-1.2
name: a curve through a letter, or a point with no real coordinate, isn't drawn, and the rest is
doenetML: |
    <mathInput name="mi" prefill="b"/>
    <graph>
      <curve name="a" through="A"/>
      <curve name="b" through="(1,2) (a,b) (5,6)"><bezierControls>(1,1) (1,1) (1,1)</bezierControls></curve>
      <curve name="c" through="(1,2) (sqrt(-4),3) (5,6)"><bezierControls>(1,1) (1,1) (1,1)</bezierControls></curve>
      <curve name="d" through="(0,0) (1,$mi) (2,3)"/>
      <point name="P">(3,3)</point>
    </graph>
    <p name="pb">$b.controlPoints</p><p name="pc">$c.controlPoints</p><p name="pd">$d.controlVectors</p><p name="q">$b.throughPoints</p>
expect:
    renders:
        a: { passesThrough: [[0, null]] }
        b: { passesThrough: [[1, null], [3, null], [5, null]] }
        c: { passesThrough: [[1, null], [3, null], [5, null]] }
        d: { passesThrough: [[0, null], [1, null], [2, null]] }
        P: { coords: [3, 3] }
    showsOf:
        - { name: pb, shows: "(2, 3), (0, 1), (NaN, NaN), (NaN, NaN), (6, 7), (4, 5)" }
        - { name: pc, shows: "(2, 3), (0, 1), (NaN, 4), (NaN, 2), (6, 7), (4, 5)" }
        - { name: pd, shows: "(NaN, NaN), (NaN, NaN), (NaN, NaN), (NaN, NaN), (NaN, NaN), (NaN, NaN)" }
        - { name: q, shows: "(1, 2), (a, b), (5, 6)" }
    diagnostics:
        - { level: info, marks: 'through="(0,0) (1,$mi) (2,3)"' }
steps:
    - do: typeMath
      name: mi
      value: "1"
      expect:
          renders: { d: { passesThrough: [[0, 0], [1, 1], [2, 3]] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "through=\"(0,0) (1,$mi) (2,3)\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "through=\"(0,0) (1,$mi) (2,3)\""'
```

```yaml case
principle: VALUES-1.2
name: a longer curve is drawn but for the parts beside such a point, and beside its neighbors when the controls are the curve's own
doenetML: |
    <graph>
      <curve name="a" through="(0,0) (1,1) (2,3) (3,3) (4,1) (5,b)"/>
      <curve name="b" through="(0,0) (1,1) (2,b) (3,3) (4,1) (5,0)"><bezierControls>(-1,0) (-1,0) (-1,0) (-1,0) (-1,0) (-1,0)</bezierControls></curve>
    </graph>
expect:
    renders:
        a: { passesThrough: [[0, 0], [1, 1], [2, 3], [3, 3], [3.5, null], [4.5, null]] }
        b: { passesThrough: [[0, 0], [0.5, 0.5], [1.5, null], [2.5, null], [4, 1], [5, 0]] }
```

### curve.spline: `splineTension` and `splineForm` shape a curve between its points

**Statement.** The curve's direction at a point comes from the points before and after it.
`splineTension`, from 0 to 1 and 0.8 when not written, says how far it bends: with 0 the curve is a
straight segment from each point to the next. A number outside is held to the nearer of 0 and 1.
`splineForm` says how the neighbors are weighed: `centripetal`, when not written, or `uniform`. Both
are properties. `$c.controlVectors` are the control vectors they give at each point
(curve.controls).

```yaml case
name: the default is centripetal with tension 0.8, tension 0 gives segments, and one past 0 or 1 is that end
doenetML: |
    <graph>
      <curve name="a" through="(-3,1) (-2.5,3.5) (2,5) (2.5,1)"/>
      <curve name="b" through="(-3,1) (-2.5,3.5) (2,5) (2.5,1)" splineForm="centripetal" splineTension="0.8"/>
      <curve name="c" through="(-3,1) (-2.5,3.5) (2,5) (2.5,1)" splineForm="uniform"/>
      <curve name="d" through="(-3,1) (-2.5,3.5) (2,5) (2.5,1)" splineTension="0"/>
      <curve name="e" through="(-3,1) (-2.5,3.5) (2,5) (2.5,1)" splineTension="7"/>
      <curve name="f" through="(-3,1) (-2.5,3.5) (2,5) (2.5,1)" splineTension="1"/>
      <curve name="g" through="(-3,1) (-2.5,3.5) (2,5) (2.5,1)" splineTension="-2"/>
    </graph>
    <p name="pa">$a.splineForm $a.splineTension: $a.controlVectors[2][1]</p><p name="pb">$b.splineForm $b.splineTension: $b.controlVectors[2][1]</p><p name="pc">$c.splineForm $c.splineTension: $c.controlVectors[2][1]</p>
    <p name="pd">$d.splineTension: $d.controlVectors[2][1]</p><p name="pe">$e.splineTension: $e.controlVectors[2][1]</p><p name="pf">$f.splineTension: $f.controlVectors[2][1]</p><p name="pg">$g.splineTension: $g.controlVectors[2][1]</p>
expect:
    renders:
        a: { passesThrough: [[-3, 1], [-2.5, 3.5], [2, 5], [2.5, 1]] }
        c: { passesThrough: [[-3, 1], [-2.5, 3.5], [2, 5], [2.5, 1]] }
        d: { passesThrough: [[-3, 1], [-2.75, 2.25], [-2.5, 3.5], [-1, 4], [2, 5], [2.25, 3], [2.5, 1]] }
    showsOf:
        - { name: pa, shows: "centripetal 0.8: (-0.524, -0.594)" }
        - { name: pb, shows: "centripetal 0.8: (-0.524, -0.594)" }
        - { name: pc, shows: "uniform 0.8: (-1.33, -1.07)" }
        - { name: pd, shows: "0: (0, 0)" }
        - { name: pe, shows: "1: (-0.656, -0.743)" }
        - { name: pf, shows: "1: (-0.656, -0.743)" }
        - { name: pg, shows: "0: (0, 0)" }
```

```yaml case
name: a form and a tension a reader enters are followed, and a blank for either is as if not written
doenetML: |
    <p><textInput name="form"/><mathInput name="t" prefill="0.8"/></p>
    <graph><curve name="c" through="(-3,1) (-2.5,3.5) (2,5) (2.5,1)" splineForm="$form" splineTension="$t"/></graph>
    <p name="p">$c.splineForm $c.splineTension</p><p name="q">$c.controlVectors[2][1]</p>
expect:
    showsOf:
        - { name: p, shows: "centripetal 0.8" }
        - { name: q, shows: "(-0.524, -0.594)" }
    diagnostics:
        - { level: info, marks: 'splineForm="$form"' }
        - { level: info, marks: 'splineTension="$t"' }
steps:
    - do: typeText
      name: form
      value: uniform
      expect:
          showsOf:
              - { name: p, shows: "uniform 0.8" }
              - { name: q, shows: "(-1.33, -1.07)" }
    - do: typeMath
      name: t
      value: "1"
      expect:
          showsOf:
              - { name: p, shows: "uniform 1" }
              - { name: q, shows: "(-1.67, -1.33)" }
    - do: typeText
      name: form
      value: ""
      expect:
          showsOf:
              - { name: p, shows: "centripetal 1" }
              - { name: q, shows: "(-0.656, -0.743)" }
    - do: typeMath
      name: t
      value: ""
      expect:
          showsOf:
              - { name: p, shows: "centripetal 0.8" }
              - { name: q, shows: "(-0.524, -0.594)" }
expectedFailures:
    js:
        ref: "#3072, #3949"
        reason: "the info for the form is at the whole tag, and stays once it is one the curve takes; the tension has none"
        fails:
            - 'after the load: no info at "splineForm=\"$form\""'
            - 'after the load: no info at "splineTension=\"$t\""'
            - 'after the load: unexpected info doenet-i0048 at "<curve name=\"c\" through=\"(-3,1) (-2.5,3.5) (2,5) (2.5,1)\" splineForm=\"$form\" splineTension=\"$t\"/>"'
            - 'after step 1 (typeText): no info at "splineForm=\"$form\""'
            - 'after step 1 (typeText): no info at "splineTension=\"$t\""'
            - 'after step 1 (typeText): unexpected info doenet-i0048 at "<curve name=\"c\" through=\"(-3,1) (-2.5,3.5) (2,5) (2.5,1)\" splineForm=\"$form\" splineTension=\"$t\"/>"'
            - 'after step 2 (typeMath): no info at "splineForm=\"$form\""'
            - 'after step 2 (typeMath): no info at "splineTension=\"$t\""'
            - 'after step 2 (typeMath): unexpected info doenet-i0048 at "<curve name=\"c\" through=\"(-3,1) (-2.5,3.5) (2,5) (2.5,1)\" splineForm=\"$form\" splineTension=\"$t\"/>"'
            - 'after step 3 (typeText): no info at "splineForm=\"$form\""'
            - 'after step 3 (typeText): no info at "splineTension=\"$t\""'
            - 'after step 3 (typeText): unexpected info doenet-i0048 at "<curve name=\"c\" through=\"(-3,1) (-2.5,3.5) (2,5) (2.5,1)\" splineForm=\"$form\" splineTension=\"$t\"/>"'
            - 'after step 4 (typeMath): no info at "splineForm=\"$form\""'
            - 'after step 4 (typeMath): no info at "splineTension=\"$t\""'
            - 'after step 4 (typeMath): unexpected info doenet-i0048 at "<curve name=\"c\" through=\"(-3,1) (-2.5,3.5) (2,5) (2.5,1)\" splineForm=\"$form\" splineTension=\"$t\"/>"'
    cells:
        ref: "#3010, #3072"
        reason: "splineForm written as a reference is refused, and the tension has no info"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'after the load: no info at "splineForm=\"$form\""'
            - 'after the load: no info at "splineTension=\"$t\""'
            - 'after the load: unexpected error doenet-e0090 at "splineForm=\"$form\""'
            - "after step 1 (typeText): p shows"
            - "after step 1 (typeText): q shows"
            - 'after step 1 (typeText): no info at "splineForm=\"$form\""'
            - 'after step 1 (typeText): no info at "splineTension=\"$t\""'
            - 'after step 1 (typeText): unexpected error doenet-e0090 at "splineForm=\"$form\""'
            - "after step 2 (typeMath): p shows"
            - "after step 2 (typeMath): q shows"
            - 'after step 2 (typeMath): no info at "splineForm=\"$form\""'
            - 'after step 2 (typeMath): no info at "splineTension=\"$t\""'
            - 'after step 2 (typeMath): unexpected error doenet-e0090 at "splineForm=\"$form\""'
            - "after step 3 (typeText): p shows"
            - "after step 3 (typeText): q shows"
            - 'after step 3 (typeText): no info at "splineForm=\"$form\""'
            - 'after step 3 (typeText): no info at "splineTension=\"$t\""'
            - 'after step 3 (typeText): unexpected error doenet-e0090 at "splineForm=\"$form\""'
            - "after step 4 (typeMath): p shows"
            - "after step 4 (typeMath): q shows"
            - 'after step 4 (typeMath): no info at "splineForm=\"$form\""'
            - 'after step 4 (typeMath): no info at "splineTension=\"$t\""'
            - 'after step 4 (typeMath): unexpected error doenet-e0090 at "splineForm=\"$form\""'
```

```yaml case
principle: ATTRIBUTES-1.1
name: splineForm in another letter case is read, and a word it doesn't take is an error, the curve made without it
doenetML: |
    <graph><curve name="a" through="(0,0) (1,2) (3,1)" splineForm="Uniform"/><curve name="b" through="(0,0) (1,2) (3,1)" splineForm="bad"/><curve name="c" through="(0,0) (1,2) (3,1)"/></graph>
    <p name="p">$a.splineForm $a.controlVectors[2][1]</p><p name="q">$b.splineForm $b.controlVectors[2][1]</p><p name="r">$c.splineForm $c.controlVectors[2][1]</p>
expect:
    showsOf:
        - { name: p, shows: "uniform (-0.8, -0.267)" }
        - { name: q, shows: "centripetal (-0.4, -0.133)" }
        - { name: r, shows: "centripetal (-0.4, -0.133)" }
    diagnostics: [{ level: error, marks: 'splineForm="bad"' }]
expectedFailures:
    js:
        ref: "#3072"
        reason: "an info at the curve, not an error at the attribute"
        fails:
            - 'no error at "splineForm=\"bad\""'
            - 'unexpected info doenet-i0048 at "<curve name=\"b\" through=\"(0,0) (1,2) (3,1)\" splineForm=\"bad\"/>"'
    cells:
        ref: "#5287"
        reason: "the curve is refused"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'no error at "splineForm=\"bad\""'
            - 'unexpected error cells-unsupported at "<curve name=\"a\" through=\"(0,0) (1,2) (3,1)\" splineForm=\"Uniform\"/>"'
            - 'unexpected error cells-unsupported at "<curve name=\"b\" through=\"(0,0) (1,2) (3,1)\" splineForm=\"bad\"/>"'
```

### curve.extrapolate: `extrapolateBackward` and `extrapolateForward` draw a curve on past its ends

**Statement.** With `extrapolateForward` a curve through points goes on past its last point, and
with `extrapolateBackward` before its first, as far as the edge of its graph. It leaves the end
point in the direction the curve has there: along a line where the curve doesn't bend there, or
where its direction there is level or upright, else along a parabola that opens up or down, or to a
side. Past an end whose control vector is (0,0), as every point's is with `splineTension="0"`, it
goes on along a line, the one its last segment there is on. `$c.extrapolateForwardMode` and
`$c.extrapolateBackwardMode` say which: `line`, `parabolaVertical` or `parabolaHorizontal`, and
nothing where the curve isn't extrapolated.

```yaml case
name: a curve stops at its ends, or goes on past either
doenetML: |
    <p><booleanInput name="back"/><booleanInput name="on"/></p>
    <graph><curve name="c" through="(-7,-4) (-4,3) (4,3) (7,-4)" extrapolateBackward="$back" extrapolateForward="$on"/></graph>
    <p name="p">$c.extrapolateBackward $c.extrapolateForward</p>
expect:
    renders: { c: { passesThrough: [[-7, -4], [7, -4], [-7.5, null], [7.5, null]] } }
    showsOf: [{ name: p, shows: "false false" }]
steps:
    - do: setBoolean
      name: on
      value: true
      expect:
          renders: { c: { passesThrough: [[-7, -4], [7, -4], [-7.5, null], [8, -5.68]] } }
          showsOf: [{ name: p, shows: "false true" }]
    - do: setBoolean
      name: back
      value: true
      expect:
          renders: { c: { passesThrough: [[-7, -4], [7, -4], [-8, -5.68], [8, -5.68]] } }
          showsOf: [{ name: p, shows: "true true" }]
```

```yaml case
name: the modes follow the bend at each end, a line, or a parabola opening up or down or to a side
doenetML: |
    <graph>
      <curve name="a" through="(1,2) (3,4) (-5,6)"><bezierControls>(1,0) (-1,0) (0,-1)</bezierControls></curve>
      <curve name="b" through="(1,2) (3,4) (-5,6)" extrapolateBackward extrapolateForward><bezierControls>(1,0) (-1,0) (0,-1)</bezierControls></curve>
      <curve name="c" through="(1,2) (3,4) (-5,6)" extrapolateBackward extrapolateForward><bezierControls>(1,-1) (-1,0) (1,-1)</bezierControls></curve>
      <curve name="d" through="(1,2) (-1,4) (-5,6)" extrapolateBackward extrapolateForward><bezierControls>(1,-1) (-1,0) (-1,-1)</bezierControls></curve>
    </graph>
    <p name="p">[$a.extrapolateBackwardMode] [$a.extrapolateForwardMode]</p><p name="q">$b.extrapolateBackwardMode $b.extrapolateForwardMode</p>
    <p name="r">$c.extrapolateBackwardMode $c.extrapolateForwardMode</p><p name="s">$d.extrapolateBackwardMode $d.extrapolateForwardMode</p>
expect:
    renders: { b: { passesThrough: [[5, 2], [9, 2], [-5, 8]] } }
    showsOf:
        - { name: p, shows: "[] []" }
        - { name: q, shows: "line line" }
        - { name: r, shows: "parabolaHorizontal parabolaVertical" }
        - { name: s, shows: "parabolaVertical parabolaHorizontal" }
```

```yaml case
name: an extrapolation reaches the edge of its graph, however small the curve's bend at its end
doenetML: |
    <graph name="g" xMin="-1000" xMax="1000" yMin="-1000" yMax="1000">
      <curve name="a" through="(0,0) (1,1)" extrapolateBackward extrapolateForward><bezierControls>(-0.01,-0.01) (-0.01,-0.01)</bezierControls></curve>
      <curve name="b" through="(0,0) (1,1)" extrapolateBackward extrapolateForward><bezierControls>(-0.01,0) (0,-0.01)</bezierControls></curve>
      <curve name="c" through="(0,0) (1,1)" extrapolateForward><bezierControls>(-0.01,-0.01) (-0.01,-0.012)</bezierControls></curve>
      <curve name="d" through="(0,0) (1,1)" extrapolateBackward extrapolateForward><bezierControls>(0.1,-0.1) (-0.012,-0.01)</bezierControls></curve>
    </graph>
expect:
    renders:
        a: { passesThrough: [[999, 999], [500, 500], [-999, -999]] }
        b: { passesThrough: [[1, 999], [-999, 0]] }
        c: { passesThrough: [[1, 999], [300, null]] }
        d: { passesThrough: [[999, 1], [999, -1], [-5, null]] }
```

```yaml case
name: a mode follows a drag of the control at that end, or of the next point
doenetML: |
    <p><booleanInput name="b"/><booleanInput name="f"/></p>
    <graph><curve name="c" through="(1,2) (3,4) (-5,6)" extrapolateBackward="$b" extrapolateForward="$f"><bezierControls>(1,0) (-1,0) (0,-1)</bezierControls></curve></graph>
    <p name="p">[$c.extrapolateBackwardMode] [$c.extrapolateForwardMode]</p>
expect:
    showsOf: [{ name: p, shows: "[] []" }]
steps:
    - { do: setBoolean, name: b, value: true, expect: { showsOf: [{ name: p, shows: "[line] []" }] } }
    - { do: drag, name: c, part: [1, 1], to: [1, -1], expect: { showsOf: [{ name: p, shows: "[parabolaHorizontal] []" }] } }
    - { do: drag, name: c, part: 2, to: [-1, 4], expect: { showsOf: [{ name: p, shows: "[parabolaVertical] []" }] } }
    - { do: setBoolean, name: f, value: true, expect: { showsOf: [{ name: p, shows: "[parabolaVertical] [line]" }] } }
    - { do: drag, name: c, part: [3, 1], to: [1, -1], expect: { showsOf: [{ name: p, shows: "[parabolaVertical] [parabolaVertical]" }] } }
    - { do: drag, name: c, part: [3, 1], to: [-1, -1], expect: { showsOf: [{ name: p, shows: "[parabolaVertical] [parabolaHorizontal]" }] } }
expectedFailures:
    cells:
        ref: "#5264"
        reason: "the controls dragged are lost by a reload"
        fails:
            - "after a save and reload:"
```

```yaml case
name: an end that bends but is level or upright there goes on along a line
doenetML: |
    <graph><curve name="a" through="(-6,3) (-3,3) (0,0) (3,3)" extrapolateBackward/><curve name="b" through="(0,0) (0,3) (2,5)" extrapolateBackward/></graph>
    <p name="p">$a.extrapolateBackwardMode $b.extrapolateBackwardMode</p>
expect:
    renders: { a: { passesThrough: [[-9, 3]] }, b: { passesThrough: [[0, -9]] } }
    showsOf: [{ name: p, shows: "line line" }]
```

```yaml case
name: past an end whose control vector is (0,0) a curve goes on along its last segment's line
doenetML: |
    <graph>
      <curve name="a" through="(-3,-4) (0,0) (3,1)" splineTension="0" extrapolateForward extrapolateBackward/>
      <curve name="b" through="(-3,0) (3,2)" extrapolateForward><bezierControls>(0,0) (0,0)</bezierControls></curve>
    </graph>
    <p name="p">$a.extrapolateBackwardMode $a.extrapolateForwardMode $b.extrapolateForwardMode</p>
expect:
    renders:
        a: { passesThrough: [[-3, -4], [0, 0], [3, 1], [6, 2], [9, 3], [-6, -8]] }
        b: { passesThrough: [[-3, 0], [3, 2], [6, 3], [9, 4]] }
    showsOf: [{ name: p, shows: "line line line" }]
expectedFailures:
    js:
        ref: "#5303"
        reason: "nothing is drawn past the end"
        fails:
            - "after the load: renders a: passesThrough"
            - "after the load: renders b: passesThrough"
    cells:
        ref: "#5303"
        reason: "nothing is drawn past the end"
        fails:
            - "after the load: renders a: passesThrough"
            - "after the load: renders b: passesThrough"
```

### curve.drag-point: a reader drags a curve by its points, and what each is written with moves

**Statement.** A curve through points has a handle on each, which a reader drags alone. The point
goes where what it is written with lets it: coordinates written as numbers change, a point it
references moves, held by that point's constraints, and one computed from another point moves that
one (INTERACTION-1.2). An extend of the curve is the same curve, so dragging either moves both. The
other points stay, unless what they are written with moves. With `draggable="false"`, `fixed` or
`fixLocation` it has no handles: no point of it is dragged, and no control.

```yaml case
principle: [INTERACTION-1.2, REFERENCES-1.5]
name: each point is dragged alone, on the curve or on an extend, and kept through a reload
doenetML: |
    <graph><curve name="a" through="(1,2) (3,4) (-5,6) (2,1)"/></graph>
    <graph name="g"><curve name="b" extend="$a"/></graph>
    <graph name="h" extend="$g"/>
expect:
    renders: { a: { passesThrough: [[1, 2], [3, 4]] }, h.b: { passesThrough: [[1, 2], [3, 4]] } }
steps:
    - do: drag
      name: a
      part: 1
      to: [2, -3]
      expect:
          references:
              - { ref: "$a.throughPoints[1]", value: "(2,-3)" }
              - { ref: "$b.throughPoints[1]", value: "(2,-3)" }
              - { ref: "$b.throughPoints[2]", value: "(3,4)" }
          renders: { a: { passesThrough: [[2, -3], [3, 4], [-5, 6], [2, 1]] }, h.b: { passesThrough: [[2, -3]] } }
    - do: drag
      name: h.b
      part: 3
      to: [-7, 0]
      expect:
          references:
              - { ref: "$a.throughPoints[1]", value: "(2,-3)" }
              - { ref: "$a.throughPoints[3]", value: "(-7,0)" }
              - { ref: "$b.throughPoints[4]", value: "(2,1)" }
          renders: { a: { passesThrough: [[2, -3], [3, 4], [-7, 0], [2, 1]] }, b: { passesThrough: [[-7, 0]] } }
    - do: reload
      expect:
          references:
              - { ref: "$a.throughPoints[1]", value: "(2,-3)" }
              - { ref: "$a.throughPoints[3]", value: "(-7,0)" }
```

```yaml case
principle: INTERACTION-1.2
name: dragged through points held on a grid, the points move and stay on the grid
doenetML: |
    <graph>
      <point name="P" x="1" y="2"><constrainToGrid/></point><point name="Q" x="3" y="4"><constrainToGrid/></point>
      <curve name="a" through="$P $Q (5,0)"/>
    </graph>
    <graph><curve name="b" extend="$a"/></graph>
expect:
    renders: { a: { passesThrough: [[1, 2], [3, 4], [5, 0]] } }
steps:
    - do: drag
      name: a
      part: 2
      to: [1.1, 8.7]
      expect:
          references: [{ ref: $Q.x, value: 1 }, { ref: $Q.y, value: 9 }, { ref: $P.x, value: 1 }, { ref: $P.y, value: 2 }]
          renders: { a: { passesThrough: [[1, 9]] }, b: { passesThrough: [[1, 9]] } }
    - do: drag
      name: b
      part: 1
      to: [-7.4, 1.6]
      expect:
          references: [{ ref: $P.x, value: -7 }, { ref: $P.y, value: 2 }]
          renders: { a: { passesThrough: [[-7, 2], [1, 9]] } }
    - do: drag
      name: P
      to: [-3.2, 4.9]
      expect:
          renders: { a: { passesThrough: [[-3, 5], [1, 9]] }, b: { passesThrough: [[-3, 5]] } }
```

```yaml case
principle: INTERACTION-1.2
name: a curve through another's points, some with their coordinates swapped, moves with it both ways
doenetML: |
    <graph><curve name="a" through="(-9,6) (-3,7) (4,0) (8,5)"/></graph>
    <graph><curve name="b" through="$a.throughPoints[1] ($a.throughPoints[2][2],$a.throughPoints[2][1]) $a.throughPoints[3] ($a.throughPoints[4][2],$a.throughPoints[4][1])"/></graph>
    <p name="pa">$a.throughPoints</p><p name="pb">$b.throughPoints</p>
expect:
    renders: { b: { passesThrough: [[-9, 6], [7, -3], [4, 0], [5, 8]] } }
    showsOf: [{ name: pb, shows: "(-9, 6), (7, -3), (4, 0), (5, 8)" }]
steps:
    - do: drag
      name: a
      part: 2
      to: [1, -3]
      expect:
          showsOf:
              - { name: pa, shows: "(-9, 6), (1, -3), (4, 0), (8, 5)" }
              - { name: pb, shows: "(-9, 6), (-3, 1), (4, 0), (5, 8)" }
    - do: drag
      name: b
      part: 3
      to: [-8, 1]
      expect:
          showsOf:
              - { name: pa, shows: "(-9, 6), (1, -3), (-8, 1), (8, 5)" }
              - { name: pb, shows: "(-9, 6), (-3, 1), (-8, 1), (5, 8)" }
    - do: drag
      name: b
      part: 4
      to: [6, -7]
      expect:
          showsOf:
              - { name: pa, shows: "(-9, 6), (1, -3), (-8, 1), (-7, 6)" }
              - { name: pb, shows: "(-9, 6), (-3, 1), (-8, 1), (6, -7)" }
```

```yaml case
principle: INTERACTION-1.2
name: through a point and its mirror image, points at their coordinates move the curve and each other
doenetML: |
    <setup><point name="P">(1,2)</point></setup>
    <graph>
      <curve name="c" through="$P ($P.y,$P.x)"/>
      <point name="A" x="$c.throughPoints[1][1]" y="3"/><point name="B" x="$c.throughPoints[2][1]" y="4"/>
      <point name="C" x="3" y="$c.throughPoints[1][2]"/><point name="D" x="4" y="$c.throughPoints[2][2]"/>
    </graph>
    <p name="p">$c.throughPoints</p>
expect:
    showsOf: [{ name: p, shows: "(1, 2), (2, 1)" }]
    renders: { A: { coords: [1, 3] }, B: { coords: [2, 4] }, C: { coords: [3, 2] }, D: { coords: [4, 1] } }
steps:
    - do: drag
      name: A
      to: [3, 3]
      expect:
          showsOf: [{ name: p, shows: "(3, 2), (2, 3)" }]
          renders: { D: { coords: [4, 3] } }
    - do: drag
      name: B
      to: [4, 4]
      expect:
          showsOf: [{ name: p, shows: "(3, 4), (4, 3)" }]
          renders: { C: { coords: [3, 4] } }
    - do: drag
      name: C
      to: [3, -6]
      expect:
          showsOf: [{ name: p, shows: "(3, -6), (-6, 3)" }]
          renders: { B: { coords: [-6, 4] } }
    - do: drag
      name: D
      to: [4, -8]
      expect:
          showsOf: [{ name: p, shows: "(-8, -6), (-6, -8)" }]
          renders: { A: { coords: [-8, 3] } }
```

```yaml case
principle: INTERACTION-1.2
name: points computed from others of the same curve move with them, and dragging one moves what it is computed from
doenetML: |
    <graph><curve name="a" through="($a.throughPoints[3][1]+1,$a.throughPoints[3][2]+1) (1,2) ($a.throughPoints[4][1]+1,$a.throughPoints[4][2]+1) (3,1)"/></graph>
    <graph><curve name="b" extend="$a"/></graph>
    <p name="p">$a.throughPoints</p>
expect:
    showsOf: [{ name: p, shows: "(5, 3), (1, 2), (4, 2), (3, 1)" }]
    renders: { b: { passesThrough: [[5, 3], [1, 2], [4, 2], [3, 1]] } }
steps:
    - do: drag
      name: a
      part: 4
      to: [6, -1]
      expect: { showsOf: [{ name: p, shows: "(8, 1), (1, 2), (7, 0), (6, -1)" }] }
    - do: drag
      name: b
      part: 1
      to: [0, 0]
      expect: { showsOf: [{ name: p, shows: "(0, 0), (1, 2), (-1, -1), (-2, -2)" }] }
    - do: drag
      name: a
      part: 3
      to: [4, 5]
      expect: { showsOf: [{ name: p, shows: "(5, 6), (1, 2), (4, 5), (3, 4)" }] }
    - do: drag
      name: a
      part: 2
      to: [-4, 7]
      expect: { showsOf: [{ name: p, shows: "(5, 6), (-4, 7), (4, 5), (3, 4)" }] }
```

```yaml case
principle: [INTERACTION-1.2, NAMES-1.7]
name: a point that is another whole point of the same curve, before or after it, is dragged as one with it
doenetML: |
    <graph><curve name="a" through="$a.throughPoints[3] (3,4) (1,2) $a.throughPoints[2] ($a.throughPoints[1][1]+1,2)"/></graph>
    <p name="p">$a.throughPoints</p>
expect:
    showsOf: [{ name: p, shows: "(1, 2), (3, 4), (1, 2), (3, 4), (2, 2)" }]
steps:
    - do: drag
      name: a
      part: 1
      to: [5, 0]
      expect: { showsOf: [{ name: p, shows: "(5, 0), (3, 4), (5, 0), (3, 4), (6, 2)" }] }
    - do: drag
      name: a
      part: 4
      to: [-2, 7]
      expect: { showsOf: [{ name: p, shows: "(5, 0), (-2, 7), (5, 0), (-2, 7), (6, 2)" }] }
    - do: drag
      name: a
      part: 5
      to: [0, 9]
      expect: { showsOf: [{ name: p, shows: "(-1, 0), (-2, 7), (-1, 0), (-2, 7), (0, 9)" }] }
expectedFailures:
    js:
        ref: "#479"
        reason: "an error, read as a cycle"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-e0005 at "$a.throughPoints[3]"'
            - "after step 1 (drag): Error: a <_error> has no part"
```

```yaml case
principle: INTERACTION-1.5
name: a curve that is fixed, or not draggable, has no handles, and a drag of a point leaves it
doenetML: |
    <graph>
      <curve name="a" through="(1,2) (3,4)" fixed><bezierControls>(1,1) (1,1)</bezierControls></curve>
      <curve name="b" through="(1,2) (3,4)" draggable="false"><bezierControls>(1,1) (1,1)</bezierControls></curve>
      <curve name="c" through="(1,2) (3,4)" fixLocation><bezierControls>(1,1) (1,1)</bezierControls></curve>
      <curve name="free" through="(1,2) (3,4)"><bezierControls>(1,1) (1,1)</bezierControls></curve>
    </graph>
    <p name="p">$a.throughPoints, $b.throughPoints, $c.throughPoints, $free.throughPoints</p>
expect:
    renders: { a: { handles: [none, none] }, b: { handles: [none, none] }, c: { handles: [none, none] }, free: { handles: [next, previous] } }
    showsOf: [{ name: p, shows: "(1, 2), (3, 4), (1, 2), (3, 4), (1, 2), (3, 4), (1, 2), (3, 4)" }]
steps:
    - { do: drag, name: a, part: 1, to: [0, 0], expect: { showsOf: [{ name: p, shows: "(1, 2), (3, 4), (1, 2), (3, 4), (1, 2), (3, 4), (1, 2), (3, 4)" }] } }
    - { do: drag, name: b, part: 1, to: [0, 0], expect: { showsOf: [{ name: p, shows: "(1, 2), (3, 4), (1, 2), (3, 4), (1, 2), (3, 4), (1, 2), (3, 4)" }] } }
    - { do: drag, name: c, part: 1, to: [0, 0], expect: { showsOf: [{ name: p, shows: "(1, 2), (3, 4), (1, 2), (3, 4), (1, 2), (3, 4), (1, 2), (3, 4)" }] } }
    - { do: drag, name: free, part: 1, to: [0, 0], expect: { showsOf: [{ name: p, shows: "(1, 2), (3, 4), (1, 2), (3, 4), (1, 2), (3, 4), (0, 0), (3, 4)" }] } }
```

```yaml case
principle: INTERACTION-2.4
name: a point or a control whose coordinates read one value gives it the first coordinate
doenetML: |
    <number name="x">1</number><math name="y">1</math><number name="z">1</number>
    <graph><curve name="a" through="($x,$x+1) (3,4)"/><curve name="b" through="(5,0) ($y,$y+1)"/><curve name="c" through="(0,0) (5,5)"><bezierControls>(1,1) ($z,$z)</bezierControls></curve></graph>
    <p name="p">$a.throughPoints[1] $b.throughPoints[2] $c.controlVectors[2][1]</p>
expect: { showsOf: [{ name: p, shows: "(1,2) (1,2) (1,1)" }] }
steps:
    - { do: drag, name: a, part: 1, to: [3, 7], expect: { showsOf: [{ name: p, shows: "(3,4) (1,2) (1,1)" }] } }
    - { do: drag, name: b, part: 2, to: [-2, 7], expect: { showsOf: [{ name: p, shows: "(3,4) (-2,-1) (1,1)" }] } }
    - { do: drag, name: c, part: [2, 1], to: [3, 7], expect: { showsOf: [{ name: p, shows: "(3,4) (-2,-1) (3,3)" }] } }
```

### curve.critical-points: where a curve turns, and where its bend changes side, are its properties

**Statement.** `$c.xCriticalPoints` are the points of a curve through points where its tangent is
vertical, `$c.yCriticalPoints` those where it is horizontal, and `$c.curvatureChangePoints` those
where it changes from bending one way to bending the other, each in the order along the curve, from
its first point to its last (none past them where it is extrapolated). A stretch that is a straight
line has none. `numXCriticalPoints`, `numYCriticalPoints` and `numCurvatureChangePoints` are how
many there are. An index picks one, and a second index its coordinate; one a reader sets past the
last names nothing, a blank.

```yaml case
principle: DIAGNOSTICS-2.9
name: the critical points of a curve whose controls are level or upright, and an index a reader sets
doenetML: |
    <mathInput name="n" prefill="2"/>
    <graph><curve name="c" through="(1,2) (3,4) (-2,6) (-4,7) (2,9) (6,5)"><bezierControls>(-1,0) (0,-1) (1,0) (0,-1) (-1,0) (-1,0)</bezierControls></curve></graph>
    <p name="x">$c.numXCriticalPoints: $c.xCriticalPoints</p><p name="y">$c.numYCriticalPoints: $c.yCriticalPoints</p><p name="k">$c.numCurvatureChangePoints: $c.curvatureChangePoints</p>
    <p name="i">$c.throughPoints[$n]; $c.xCriticalPoints[$n]; $c.yCriticalPoints[$n]; $c.curvatureChangePoints[$n]</p>
    <p name="j">$c.throughPoints[1][$n]; $c.xCriticalPoints[1][$n]; $c.yCriticalPoints[1][$n]; $c.curvatureChangePoints[1][$n]</p>
expect:
    showsOf:
        - { name: x, shows: "2: (3, 4), (-4, 7)" }
        - { name: y, shows: "4: (1, 2), (-2, 6), (2, 9), (6, 5)" }
        - { name: k, shows: "2: (-2, 6), (4, 7)" }
        - { name: i, shows: "(3, 4); (-4, 7); (-2, 6); (4, 7)" }
        - { name: j, shows: "2; 4; 2; 6" }
    diagnostics:
        - { level: info, marks: "$c.throughPoints[$n]" }
        - { level: info, marks: "$c.xCriticalPoints[$n]" }
        - { level: info, marks: "$c.yCriticalPoints[$n]" }
        - { level: info, marks: "$c.curvatureChangePoints[$n]" }
        - { level: info, marks: "$c.throughPoints[1][$n]" }
        - { level: info, marks: "$c.xCriticalPoints[1][$n]" }
        - { level: info, marks: "$c.yCriticalPoints[1][$n]" }
        - { level: info, marks: "$c.curvatureChangePoints[1][$n]" }
steps:
    - do: typeMath
      name: n
      value: "1"
      expect:
          showsOf:
              - { name: i, shows: "(1, 2); (3, 4); (1, 2); (-2, 6)" }
              - { name: j, shows: "1; 3; 1; -2" }
    - do: typeMath
      name: n
      value: ""
      expect:
          showsOf:
              - { name: i, shows: "＿; ＿; ＿; ＿" }
              - { name: j, shows: "＿; ＿; ＿; ＿" }
    - do: typeMath
      name: n
      value: "4"
      expect:
          showsOf:
              - { name: i, shows: "(-4, 7); ＿; (6, 5); ＿" }
              - { name: j, shows: "＿; ＿; ＿; ＿" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info while the index names an entry"
        fails:
            - 'after the load: no info at "$c.throughPoints[$n]"'
            - 'after the load: no info at "$c.xCriticalPoints[$n]"'
            - 'after the load: no info at "$c.yCriticalPoints[$n]"'
            - 'after the load: no info at "$c.curvatureChangePoints[$n]"'
            - 'after the load: no info at "$c.throughPoints[1][$n]"'
            - 'after the load: no info at "$c.xCriticalPoints[1][$n]"'
            - 'after the load: no info at "$c.yCriticalPoints[1][$n]"'
            - 'after the load: no info at "$c.curvatureChangePoints[1][$n]"'
            - 'after step 1 (typeMath): no info at "$c.throughPoints[$n]"'
            - 'after step 1 (typeMath): no info at "$c.xCriticalPoints[$n]"'
            - 'after step 1 (typeMath): no info at "$c.yCriticalPoints[$n]"'
            - 'after step 1 (typeMath): no info at "$c.curvatureChangePoints[$n]"'
            - 'after step 1 (typeMath): no info at "$c.throughPoints[1][$n]"'
            - 'after step 1 (typeMath): no info at "$c.xCriticalPoints[1][$n]"'
            - 'after step 1 (typeMath): no info at "$c.yCriticalPoints[1][$n]"'
            - 'after step 1 (typeMath): no info at "$c.curvatureChangePoints[1][$n]"'
```

```yaml case
name: between the points of a curve with its own controls, one that is extrapolated, and a straight line
doenetML: |
    <graph><curve name="a" through="(0,0) (1,2) (2,0) (3,2)"/><curve name="b" through="(-7,-4) (-4,3) (4,3) (7,-4)" extrapolateForward extrapolateBackward/><curve name="c" through="(0,0) (0,2)"/></graph>
    <p name="pa">$a.numXCriticalPoints|$a.yCriticalPoints|$a.curvatureChangePoints</p><p name="pb">$b.numXCriticalPoints|$b.yCriticalPoints|$b.curvatureChangePoints</p><p name="pc">$c.numXCriticalPoints $c.numYCriticalPoints $c.numCurvatureChangePoints</p>
expect:
    showsOf:
        - { name: pa, shows: "0|(1, 2), (2, 0)|(0.293, 0.692), (1.5, 1), (2.71, 1.31)" }
        - { name: pb, shows: "0|(0, 3.72)|(-6.25, -1.77), (6.25, -1.77)" }
        - { name: pc, shows: "0 0 0" }
```

## Controls

### curve.controls: `<bezierControls>` gives a curve's control vectors, one point's after another

**Statement.** A curve bends at each of its points toward two control points, one on the side of the
previous point and one on the side of the next, each the point plus a control vector.
`<bezierControls>` in a curve through points gives them: a list of vectors, one for each point in
order, each written in it or in a `<controlVectors>` of its own. A point's vector is its control
vector toward the previous point, and the one toward the next is its opposite.
`$c.controlVectors[2][1]` is the second point's vector toward the first, `$c.controlVectors[2][2]`
the one toward the third, and `$c.controlPoints` are the control points the same way
(curve.control-points). `pointNumber` on a `<controlVectors>` names its point, and one written after
it with no `pointNumber` is for the point after that one. A `pointNumber` that isn't a positive
whole number is an error at the attribute, read as not written (DIAGNOSTICS-2.8). A point given none
keeps the curve's own (curve.spline).

```yaml case
name: vectors in order, in a `<controlVectors>` each, by point number, and one left out
doenetML: |
    <graph>
      <curve name="a" through="(1,2) (3,4) (-5,6) (2,1)"/>
      <curve name="b" through="(1,2) (3,4) (-5,6) (2,1)"><bezierControls/></curve>
      <curve name="c" through="(1,2) (3,4) (-5,6) (2,1)"><bezierControls>(3,1) (-1,5) (5,3) (0,0)</bezierControls></curve>
      <curve name="d" through="(1,2) (3,4) (-5,6) (2,1)"><bezierControls><controlVectors>(3,1)</controlVectors><controlVectors pointNumber="3">(5,3)</controlVectors><controlVectors>(0,0)</controlVectors><controlVectors pointNumber="2">(-1,5)</controlVectors></bezierControls></curve>
      <curve name="e" through="(1,2) (3,4) (-5,6) (2,1)"><bezierControls><controlVectors>(3,1)</controlVectors><controlVectors pointNumber="3">(5,3)</controlVectors><controlVectors>(0,0)</controlVectors></bezierControls></curve>
    </graph>
    <p name="pa">$a.controlVectors</p><p name="pb">$b.controlVectors</p><p name="pc">$c.controlVectors</p><p name="pd">$d.controlVectors</p><p name="pe">$e.controlVectors</p><p name="q">$c.controlPoints</p>
expect:
    showsOf:
        - { name: pa, shows: "(-0.533, -0.533), (0.533, 0.533), (0.163, -0.59), (-0.163, 0.59), (0.176, 0.38), (-0.176, -0.38), (-1.87, 1.33), (1.87, -1.33)" }
        - { name: pb, shows: "(-0.533, -0.533), (0.533, 0.533), (0.163, -0.59), (-0.163, 0.59), (0.176, 0.38), (-0.176, -0.38), (-1.87, 1.33), (1.87, -1.33)" }
        - { name: pc, shows: "(3, 1), (-3, -1), (-1, 5), (1, -5), (5, 3), (-5, -3), (0, 0), (0, 0)" }
        - { name: pd, shows: "(3, 1), (-3, -1), (-1, 5), (1, -5), (5, 3), (-5, -3), (0, 0), (0, 0)" }
        - { name: pe, shows: "(3, 1), (-3, -1), (0.163, -0.59), (-0.163, 0.59), (5, 3), (-5, -3), (0, 0), (0, 0)" }
        - { name: q, shows: "(4, 3), (-2, 1), (2, 9), (4, -1), (0, 9), (-10, 3), (2, 1), (2, 1)" }
```

```yaml case
name: a control vector written as a `<vector>` is one written as coordinates
doenetML: |
    <graph><curve name="c" through="(1,2) (3,4) (-5,6)"><bezierControls><controlVectors><vector>(3,1)</vector></controlVectors><controlVectors>(-1,5)</controlVectors><controlVectors direction="both"><vector>(5,3)</vector><vector>(7,-1)</vector></controlVectors></bezierControls></curve></graph>
    <p name="p">$c.controlVectors</p>
expect:
    showsOf: [{ name: p, shows: "(3, 1), (-3, -1), (-1, 5), (1, -5), (5, 3), (7, -1)" }]
```

```yaml case
principle: DIAGNOSTICS-2.1
name: a control for a point the curve doesn't have, and a vector a `<controlVectors>` doesn't use, are ignored with a warning
doenetML: |
    <graph>
      <curve name="a" through="(1,2) (3,4)"><bezierControls>(1,1) (2,2) (3,3)</bezierControls></curve>
      <curve name="b" through="(1,2) (3,4)"><bezierControls><controlVectors pointNumber="7">(1,1)</controlVectors></bezierControls></curve>
      <curve name="c" through="(1,2) (3,4)"><bezierControls><controlVectors>(1,1) (2,2)</controlVectors></bezierControls></curve>
    </graph>
    <p name="p">$a.controlVectors</p><p name="q">$b.controlVectors</p><p name="r">$c.controlVectors[1][1]</p>
expect:
    showsOf:
        - { name: p, shows: "(1, 1), (-1, -1), (2, 2), (-2, -2)" }
        - { name: q, shows: "(-0.533, -0.533), (0.533, 0.533), (-0.533, -0.533), (0.533, 0.533)" }
        - { name: r, shows: "(1, 1)" }
    diagnostics:
        - { level: warning, marks: "(3,3)" }
        - { level: warning, marks: 'pointNumber="7"' }
        - { level: warning, marks: "(2,2)" }
expectedFailures:
    js:
        ref: "#5261, #2804"
        reason: "no diagnostic"
        fails:
            - 'after the load: no warning at "(3,3)"'
            - 'after the load: no warning at "pointNumber=\"7\""'
            - 'after the load: no warning at "(2,2)"'
    cells:
        ref: "#5261, #2804"
        reason: "no diagnostic"
        fails:
            - 'after the load: no warning at "(3,3)"'
            - 'after the load: no warning at "pointNumber=\"7\""'
            - 'after the load: no warning at "(2,2)"'
```

```yaml case
name: vectors written alone and in a `<controlVectors>`, mixed, are taken in the order written
doenetML: |
    <graph><curve name="c" through="(1,2) (3,4) (-5,6)"><bezierControls><controlVectors>(7,8)</controlVectors> (3,1) <controlVectors direction="both">(4,1) (0,2)</controlVectors></bezierControls></curve></graph>
    <p name="p">$c.controlVectors</p>
expect:
    showsOf: [{ name: p, shows: "(7, 8), (-7, -8), (3, 1), (-3, -1), (4, 1), (0, 2)" }]
expectedFailures:
    cells:
        ref: "#5277"
        reason: "the vectors written alone are taken first"
        fails:
            - "after the load: p shows"
```

```yaml case
principle: DIAGNOSTICS-2.8
name: a pointNumber that isn't a positive whole number is an error, and the vector is for the point it would be with none
doenetML: |
    <graph name="g">
      <curve name="a" through="(1,2) (3,4)"><bezierControls><controlVectors pointNumber="0">(1,1)</controlVectors></bezierControls></curve>
      <curve name="b" through="(1,2) (3,4)"><bezierControls><controlVectors>(1,2)</controlVectors><controlVectors pointNumber="-1">(1,1)</controlVectors></bezierControls></curve>
      <curve name="c" through="(1,2) (3,4)"><bezierControls><controlVectors pointNumber="abc">(1,1)</controlVectors></bezierControls></curve>
    </graph>
    <p name="p">$a.controlVectors[1][1] $b.controlVectors[1][1] $b.controlVectors[2][1] $c.controlVectors[1][1]</p>
expect:
    shows: "[graph]⟦⟧⟦⟧⟦⟧ (1, 1) (1, 2) (1, 1) (1, 1)"
    diagnostics:
        - { level: error, marks: 'pointNumber="0"' }
        - { level: error, marks: 'pointNumber="-1"' }
        - { level: error, marks: 'pointNumber="abc"' }
expectedFailures:
    js:
        ref: "#3072"
        reason: "the vector is ignored, with no diagnostic, or read as the first point's, with none"
        fails:
            - "after the load: shows"
            - 'no error at "pointNumber=\"0\""'
            - 'no error at "pointNumber=\"-1\""'
            - 'no error at "pointNumber=\"abc\""'
    cells:
        ref: "#3072"
        reason: "the vector is the first point's, or the next one's, with no diagnostic"
        fails:
            - "after the load: shows"
            - 'no error at "pointNumber=\"0\""'
            - 'no error at "pointNumber=\"-1\""'
            - 'no error at "pointNumber=\"abc\""'
```

```yaml case
name: a pointNumber given by reference names the point, and follows it
doenetML: |
    <mathInput name="n" prefill="2"><label>n</label></mathInput>
    <graph name="g"><curve name="c" through="(1,2) (3,4)"><bezierControls><controlVectors pointNumber="$n">(1,0)</controlVectors></bezierControls></curve></graph>
    <p name="p">$c.controlVectors[1][1] $c.controlVectors[2][1]</p>
expect: { showsOf: [{ name: p, shows: "(-0.533, -0.533) (1, 0)" }] }
steps:
    - { do: typeMath, name: n, value: "1", expect: { showsOf: [{ name: p, shows: "(1, 0) (-0.533, -0.533)" }] } }
expectedFailures:
    cells:
        ref: "#5336"
        reason: "the pointNumber is ignored, and the vector is the first point's"
        fails: ["after the load: p shows"]
```

```yaml case
name: a `<controlVectors>` is one point's control, not a list, so its numDimensions is its own
doenetML: |
    <graph><curve through="(1,2) (3,4)"><bezierControls><controlVectors name="cv">(1,0)</controlVectors></bezierControls></curve></graph>
    <p name="p">$cv.numDimensions</p>
expect: { showsOf: [{ name: p, shows: "2" }] }
```

### curve.control-directions: `direction` says which of a point's controls are given

**Statement.** `direction` on a `<controlVectors>` is `symmetric`, when not written: its one vector,
and the opposite on the other side. With `both` it holds two vectors, the one toward the previous
point, then the one toward the next. With `previous` or `next` its one vector is for the side named
alone, and the vector on the other side is the curve's own, toward the neighbor there; what it is at
an end of the curve, with no neighbor there, isn't stated. With `none` it gives none, and the point
keeps the curve's own (curve.spline). A vector left unwritten is (1,1), a reader's to drag: the
second of `both` when only one is written, and that of a `<controlVectors>` with no vector in it.

```yaml case
name: both, previous, next and none
doenetML: |
    <graph>
      <curve name="a" through="(1,2) (3,4) (-5,6) (2,1)"><bezierControls><controlVectors>(3,1)</controlVectors><controlVectors direction="both">(-1,5) (4,2)</controlVectors><controlVectors direction="symmetric">(5,3)</controlVectors><controlVectors direction="none">(1,1)</controlVectors></bezierControls></curve>
      <curve name="b" through="(1,2) (3,4) (-5,6) (2,1)"><bezierControls><controlVectors pointNumber="3" direction="next">(5,3)</controlVectors></bezierControls></curve>
    </graph>
    <p name="p">$a.controlVectors</p><p name="q">$b.controlVectors[3][2]</p>
expect:
    showsOf:
        - { name: p, shows: "(3, 1), (-3, -1), (-1, 5), (4, 2), (5, 3), (-5, -3), (-1.87, 1.33), (1.87, -1.33)" }
        - { name: q, shows: "(5, 3)" }
```

```yaml case
name: the side not given of a point with one is toward the neighbor on that side
doenetML: |
    <graph>
      <curve name="a" through="(1,2) (3,4) (-5,6)"><bezierControls><controlVectors pointNumber="2" direction="next">(5,3)</controlVectors></bezierControls></curve>
      <curve name="b" through="(1,2) (3,4) (-5,6)"><bezierControls><controlVectors pointNumber="2" direction="previous">(-1,5)</controlVectors></bezierControls></curve>
    </graph>
    <p name="p">$a.controlVectors[2][1], $a.controlVectors[2][2]</p><p name="q">$b.controlVectors[2][1], $b.controlVectors[2][2]</p>
expect:
    showsOf:
        - { name: p, shows: "(-0.533, -0.533), (5, 3)" }
        - { name: q, shows: "(-1, 5), (-2.13, 0.533)" }
expectedFailures:
    cells:
        ref: "#5259"
        reason: "it is toward the previous point"
        fails:
            - "after the load: q shows"
```

```yaml case
name: a control given fewer vectors than its direction has starts them at (1,1)
doenetML: |
    <graph>
      <curve name="a" through="(1,2) (3,4) (-5,6) (2,1)"><bezierControls><controlVectors direction="both">(-1,5)</controlVectors><controlVectors/><controlVectors direction="both"/><controlVectors direction="previous"/></bezierControls></curve>
      <curve name="b" through="(1,2) (3,4)"><bezierControls><controlVectors direction="next"/></bezierControls></curve>
    </graph>
    <p name="p">$a.controlVectors[1][1], $a.controlVectors[1][2], $a.controlVectors[2][1], $a.controlVectors[2][2]</p><p name="q">$a.controlVectors[3][1], $a.controlVectors[3][2], $a.controlVectors[4][1], $b.controlVectors[1][2]</p>
expect:
    renders: { a: { handles: [next, both, both, previous] }, b: { handles: [next, none] } }
    showsOf: [{ name: p, shows: "(-1, 5), (1, 1), (1, 1), (-1, -1)" }, { name: q, shows: "(1, 1), (1, 1), (1, 1), (1, 1)" }]
```

```yaml case
name: a direction from a value follows it
doenetML: |
    <choiceInput name="d" preselectChoice="1"><choice>symmetric</choice><choice>both</choice><choice>none</choice><choice>next</choice></choiceInput>
    <graph><curve name="c" through="(1,2) (3,4) (-5,6)"><bezierControls><controlVectors pointNumber="2" direction="$d">(-1,5)</controlVectors></bezierControls></curve></graph>
    <p name="p">$c.controlVectors[2][1] $c.controlVectors[2][2]</p>
expect:
    showsOf: [{ name: p, shows: "(-1, 5) (1, -5)" }]
    renders: { c: { handles: [none, both, none] } }
steps:
    - do: choose
      name: d
      text: both
      expect: { showsOf: [{ name: p, shows: "(-1, 5) (1, 1)" }], renders: { c: { handles: [none, both, none] } } }
    - do: choose
      name: d
      text: none
      expect: { showsOf: [{ name: p, shows: "(0.163, -0.59) (-0.163, 0.59)" }], renders: { c: { handles: [none, none, none] } } }
    - do: choose
      name: d
      text: next
      expect: { showsOf: [{ name: p, shows: "(-0.533, -0.533) (-1, 5)" }], renders: { c: { handles: [none, next, none] } } }
```

```yaml case
principle: ATTRIBUTES-2.1
name: a direction not written is changed by a button, on the tag or on an extend, and kept through a reload
doenetML: |
    <graph><curve name="c" through="(1,2) (3,4) (-5,6)"><bezierControls><controlVectors pointNumber="2" name="v">(-1,5)</controlVectors></bezierControls></curve><curve through="(0,0) (3,4) (-5,6)"><bezierControls><controlVectors extend="$v" name="w"/></bezierControls></curve></graph>
    <p name="p">$v.direction $w.direction $c.controlVectors[2][1] $c.controlVectors[2][2]</p>
    <updateValue name="b" target="$w.direction" newValue="both" type="text"/><updateValue name="n" target="$v.direction" newValue="none" type="text"/>
expect:
    showsOf: [{ name: p, shows: "symmetric symmetric (-1, 5) (1, -5)" }]
steps:
    - { do: click, name: b, expect: { showsOf: [{ name: p, shows: "both both (-1, 5) (1, 1)" }] } }
    - { do: click, name: n, expect: { showsOf: [{ name: p, shows: "none none (0.163, -0.59) (-0.163, 0.59)" }], renders: { c: { handles: [none, none, none] } } } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "none none (0.163, -0.59) (-0.163, 0.59)" }] } }
expectedFailures:
    cells:
        ref: "#5266"
        reason: "the curve keeps the direction written"
        fails:
            - "after step 1 (click): p shows"
            - "after step 2 (click): p shows"
            - "after step 2 (click): renders c: handles"
            - "after step 3 (reload): p shows"
```

### curve.control-handles: a reader has a handle on each control that is given

**Statement.** The controls `<bezierControls>` gives have a handle each, at the control point,
beside a curve's handles on its points: for `symmetric` and `both` one on either side of the point,
for `previous` or `next` the one on that side, and none for `none` or for a point with no control
given. The first point has none on its side before the curve, nor the last on its side after it,
unless the curve is extrapolated there (curve.extrapolate).

```yaml case
name: the handles by direction, at the ends, and at the ends of an extrapolated curve
doenetML: |
    <graph>
      <curve name="a" through="(1,2) (3,4) (-5,6) (2,1)"/>
      <curve name="b" through="(1,2) (3,4) (-5,6) (2,1)"><bezierControls/></curve>
      <curve name="c" through="(1,2) (3,4) (-5,6) (2,1)"><bezierControls>(3,1) (-1,5) (5,3) (0,0)</bezierControls></curve>
      <curve name="d" through="(1,2) (3,4) (-5,6) (2,1)" extrapolateBackward><bezierControls>(3,1) (-1,5) (5,3) (0,0)</bezierControls></curve>
      <curve name="e" through="(1,2) (3,4) (-5,6) (2,1)" extrapolateForward><bezierControls>(3,1) (-1,5) (5,3) (0,0)</bezierControls></curve>
      <curve name="f" through="(1,2) (3,4) (-5,6) (2,1) (0,0) (4,4)"><bezierControls><controlVectors pointNumber="2" direction="previous">(-1,5)</controlVectors><controlVectors direction="next">(5,3)</controlVectors><controlVectors direction="both">(5,3) (1,1)</controlVectors><controlVectors direction="none">(1,1)</controlVectors></bezierControls></curve>
    </graph>
expect:
    renders:
        a: { handles: [none, none, none, none] }
        b: { handles: [none, none, none, none] }
        c: { handles: [next, both, both, previous] }
        d: { handles: [both, both, both, previous] }
        e: { handles: [next, both, both, both] }
        f: { handles: [none, previous, next, both, none, none] }
```

### curve.drag-control: a reader bends a curve by its controls' handles

**Statement.** Dragging a control's handle changes that control vector and no point of the curve.
The other control of a `symmetric` one stays its opposite, and the other of `both` stays as it is,
unless what it is written with moves. The change goes to what the vector is written with
(INTERACTION-1.2), and one a `<controlVectors>` leaves unwritten is kept with the curve
(curve.control-directions). A point dragged keeps the control vectors given for it, so those control
points move with it; the curve's own are computed again (curve.spline). An extend of the curve is
the same curve.

```yaml case
principle: [INTERACTION-1.2, REFERENCES-1.5]
name: symmetric controls turn together, those of both apart, one side alone, on the curve or an extend, and through a reload
doenetML: |
    <graph><curve name="a" through="(1,2) (3,4) (-5,6) (2,1)"><bezierControls><controlVectors>(3,1)</controlVectors><controlVectors direction="both">(-1,5) (4,2)</controlVectors><controlVectors direction="next">(5,3)</controlVectors><controlVectors direction="previous">(0,1)</controlVectors></bezierControls></curve></graph>
    <graph name="g"><curve name="b" extend="$a"/></graph>
    <graph name="h" extend="$g"/>
expect:
    references:
        - { ref: "$b.controlVectors[1][2]", value: "(-3,-1)" }
steps:
    - do: drag
      name: a
      part: [1, 2]
      to: [2, 5]
      expect:
          references:
              - { ref: "$a.controlVectors[1][2]", value: "(2,5)" }
              - { ref: "$b.controlVectors[1][1]", value: "(-2,-5)" }
              - { ref: "$a.throughPoints[1]", value: "(1,2)" }
    - do: drag
      name: h.b
      part: [2, 2]
      to: [0, -3]
      expect:
          references:
              - { ref: "$a.controlVectors[2][1]", value: "(-1,5)" }
              - { ref: "$a.controlVectors[2][2]", value: "(0,-3)" }
    - do: drag
      name: b
      part: [2, 1]
      to: [-4, 1]
      expect:
          references:
              - { ref: "$a.controlVectors[2][1]", value: "(-4,1)" }
              - { ref: "$a.controlVectors[2][2]", value: "(0,-3)" }
    - do: drag
      name: a
      part: [3, 2]
      to: [1, 7]
      expect:
          references:
              - { ref: "$b.controlVectors[3][2]", value: "(1,7)" }
    - do: drag
      name: b
      part: [4, 1]
      to: [2, 2]
      expect:
          references:
              - { ref: "$a.controlVectors[4][1]", value: "(2,2)" }
    - do: drag
      name: a
      part: 2
      to: [0, 0]
      expect:
          references:
              - { ref: "$a.controlVectors[2][1]", value: "(-4,1)" }
              - { ref: "$a.controlPoints[2][1]", value: "(-4,1)" }
              - { ref: "$a.controlPoints[2][2]", value: "(0,-3)" }
    - do: reload
      expect:
          references:
              - { ref: "$a.controlVectors[1][2]", value: "(2,5)" }
              - { ref: "$a.controlVectors[2][1]", value: "(-4,1)" }
              - { ref: "$a.controlVectors[2][2]", value: "(0,-3)" }
              - { ref: "$a.controlVectors[3][2]", value: "(1,7)" }
              - { ref: "$a.controlVectors[4][1]", value: "(2,2)" }
              - { ref: "$a.throughPoints[2]", value: "(0,0)" }
expectedFailures:
    cells:
        ref: "#5264"
        reason: "the controls dragged are lost by a reload"
        fails:
            - "after step 7 (reload): $a.controlVectors[1][2] is"
            - "after step 7 (reload): $a.controlVectors[2][1] is"
            - "after step 7 (reload): $a.controlVectors[2][2] is"
            - "after step 7 (reload): $a.controlVectors[3][2] is"
            - "after step 7 (reload): $a.controlVectors[4][1] is"
```

```yaml case
principle: SAVING-2.1
name: vectors not written are a reader's to drag, kept through a reload and dragged again after it
doenetML: |
    <graph><curve name="c" through="(1,2) (3,4) (-5,6)"><bezierControls><controlVectors direction="both">(-1,5)</controlVectors><controlVectors/></bezierControls></curve></graph>
expect:
    references: [{ ref: "$c.controlVectors[1][2]", value: "(1,1)" }, { ref: "$c.controlVectors[2][1]", value: "(1,1)" }]
steps:
    - do: drag
      name: c
      part: [1, 2]
      to: [7, 8]
      expect:
          references: [{ ref: "$c.controlVectors[1][1]", value: "(-1,5)" }, { ref: "$c.controlVectors[1][2]", value: "(7,8)" }]
    - do: drag
      name: c
      part: [2, 1]
      to: [6, -2]
      expect:
          references: [{ ref: "$c.controlVectors[1][2]", value: "(7,8)" }, { ref: "$c.controlVectors[2][1]", value: "(6,-2)" }, { ref: "$c.controlVectors[2][2]", value: "(-6,2)" }]
    - do: reload
      expect:
          references: [{ ref: "$c.controlVectors[1][1]", value: "(-1,5)" }, { ref: "$c.controlVectors[1][2]", value: "(7,8)" }, { ref: "$c.controlVectors[2][1]", value: "(6,-2)" }, { ref: "$c.controlVectors[2][2]", value: "(-6,2)" }]
    - do: drag
      name: c
      part: [1, 2]
      to: [-3, 2]
      expect:
          references: [{ ref: "$c.controlVectors[1][1]", value: "(-1,5)" }, { ref: "$c.controlVectors[1][2]", value: "(-3,2)" }]
    - do: drag
      name: c
      part: [2, 2]
      to: [-3, 2]
      expect:
          references: [{ ref: "$c.controlVectors[2][1]", value: "(3,-2)" }, { ref: "$c.controlVectors[2][2]", value: "(-3,2)" }]
expectedFailures:
    cells:
        ref: "#5264"
        reason: "the controls dragged are lost by a reload"
        fails:
            - "after step 3 (reload): $c.controlVectors[1][2] is"
            - "after step 3 (reload): $c.controlVectors[2][1] is"
            - "after step 3 (reload): $c.controlVectors[2][2] is"
            - "after a save and reload:"
```

```yaml case
principle: [INTERACTION-1.2, INTERACTION-1.3]
name: a control vector written as a sum or a multiple of points and vectors goes back through it
doenetML: |
    <math name="m">(-3,2)</math>
    <setup><math name="k" copy="$m" fixed/></setup>
    <graph>
      <point name="P">(2,1)</point>
      <curve name="a" through="(1,2) (3,4) (-2,6) (-3,-5)"><bezierControls>2(2,-3)+(3,4) 3$P $P+2$k $m</bezierControls></curve>
      <curve name="b" through="(1,2) (3,4) (-5,6)"><bezierControls><controlVectors>(3,1)</controlVectors><controlVectors direction="both">3$P $P+2$k</controlVectors><controlVectors>$m</controlVectors></bezierControls></curve>
    </graph>
    <p name="p">$a.controlVectors</p><p name="q">$b.controlVectors</p>
expect:
    showsOf:
        - { name: p, shows: "(7, -2), (-7, 2), (6, 3), (-6, -3), (-4, 5), (4, -5), (-3, 2), (3, -2)" }
        - { name: q, shows: "(3, 1), (-3, -1), (6, 3), (-4, 5), (-3, 2), (3, -2)" }
steps:
    - do: drag
      name: a
      part: [1, 2]
      to: [-3, -5]
      expect:
          showsOf:
              - { name: p, shows: "(3, 5), (-3, -5), (6, 3), (-6, -3), (-4, 5), (4, -5), (-3, 2), (3, -2)" }
    - do: drag
      name: a
      part: [2, 1]
      to: [-9, -6]
      expect:
          references: [{ ref: $P.x, value: -3 }, { ref: $P.y, value: -2 }]
          showsOf:
              - { name: p, shows: "(3, 5), (-3, -5), (-9, -6), (9, 6), (-9, 2), (9, -2), (-3, 2), (3, -2)" }
              - { name: q, shows: "(3, 1), (-3, -1), (-9, -6), (-9, 2), (-3, 2), (3, -2)" }
    - do: drag
      name: b
      part: [2, 2]
      to: [-3, 1]
      expect:
          references: [{ ref: $P.x, value: 3 }, { ref: $P.y, value: -3 }]
          showsOf:
              - { name: p, shows: "(3, 5), (-3, -5), (9, -9), (-9, 9), (-3, 1), (3, -1), (-3, 2), (3, -2)" }
              - { name: q, shows: "(3, 1), (-3, -1), (9, -9), (-3, 1), (-3, 2), (3, -2)" }
    - do: drag
      name: a
      part: [4, 1]
      to: [-4, 3]
      expect:
          showsOf:
              - { name: p, shows: "(3, 5), (-3, -5), (9, -9), (-9, 9), (-3, 1), (3, -1), (-4, 3), (4, -3)" }
              - { name: q, shows: "(3, 1), (-3, -1), (9, -9), (-3, 1), (-4, 3), (4, -3)" }
expectedFailures:
    cells:
        ref: "#5260, #5264"
        reason: "each pair of brackets is read as a vector, and the controls dragged are lost by a reload"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - "after step 1 (drag): p shows"
            - "after step 2 (drag): p shows"
            - "after step 2 (drag): q shows"
            - "after step 2 (drag): $P.x is"
            - "after step 2 (drag): $P.y is"
            - "after step 3 (drag): p shows"
            - "after step 3 (drag): q shows"
            - "after step 3 (drag): $P.x is"
            - "after step 3 (drag): $P.y is"
            - "after step 4 (drag): p shows"
            - "after step 4 (drag): q shows"
            - "after a save and reload:"
```

```yaml case
principle: INTERACTION-1.2
name: a control that is another's of the same curve turns with it, and dragging either turns both
doenetML: |
    <graph><curve name="a" through="(1,2) (3,4) (-5,6)"><bezierControls><controlVectors>(-1,4)</controlVectors><controlVectors>(2,0)</controlVectors><controlVectors>$a.controlVectors[1][2]</controlVectors></bezierControls></curve></graph>
    <graph><curve name="b" extend="$a"/></graph>
    <p name="p">$a.controlVectors</p>
expect:
    showsOf: [{ name: p, shows: "(-1, 4), (1, -4), (2, 0), (-2, 0), (1, -4), (-1, 4)" }]
steps:
    - do: drag
      name: a
      part: [1, 2]
      to: [3, 5]
      expect: { showsOf: [{ name: p, shows: "(-3, -5), (3, 5), (2, 0), (-2, 0), (3, 5), (-3, -5)" }] }
    - do: drag
      name: b
      part: [3, 1]
      to: [-6, 1]
      expect: { showsOf: [{ name: p, shows: "(6, -1), (-6, 1), (2, 0), (-2, 0), (-6, 1), (6, -1)" }] }
expectedFailures:
    cells:
        ref: "#5264"
        reason: "the controls dragged are lost by a reload"
        fails:
            - "after a save and reload:"
```

```yaml case
principle: INTERACTION-2.2
name: a control that is another's which isn't given follows the curve, and a drag of it does nothing
doenetML: |
    <graph><curve name="a" through="(1,2) (3,4) (-5,6)"><bezierControls><controlVectors>$a.controlVectors[3][2]</controlVectors><controlVectors>(2,0)</controlVectors></bezierControls></curve></graph>
    <p name="p">$a.controlVectors</p>
expect:
    showsOf: [{ name: p, shows: "(-2.13, 0.533), (2.13, -0.533), (2, 0), (-2, 0), (2.13, -0.533), (-2.13, 0.533)" }]
steps:
    - do: drag
      name: a
      part: [1, 2]
      to: [4, 3]
      expect: { showsOf: [{ name: p, shows: "(-2.13, 0.533), (2.13, -0.533), (2, 0), (-2, 0), (2.13, -0.533), (-2.13, 0.533)" }] }
    - do: drag
      name: a
      part: [2, 2]
      to: [5, 3]
      expect: { showsOf: [{ name: p, shows: "(-2.13, 0.533), (2.13, -0.533), (-5, -3), (5, 3), (2.13, -0.533), (-2.13, 0.533)" }] }
expectedFailures:
    cells:
        ref: "#5264"
        reason: "the controls dragged are lost by a reload"
        fails:
            - "after a save and reload:"
```

```yaml case
principle: [INTERACTION-1.2, INTERACTION-2.4, NAMES-1.7]
name: controls whose coordinates are other controls' of the same curve, a control's own second coordinate among them
doenetML: |
    <graph><curve name="a" through="(1,2) (3,4) (-5,6) (3,5)"><bezierControls><controlVectors direction="both">(3,4) (-$a.controlVectors[1][1][2],$a.controlVectors[1][1][1])</controlVectors><controlVectors>($a.controlVectors[2][2][2],5)</controlVectors><controlVectors>($a.controlVectors[4][1][2],4)</controlVectors><controlVectors>($a.controlVectors[3][1][2],-2)</controlVectors></bezierControls></curve></graph>
    <p name="p">$a.controlVectors[1][1]; $a.controlVectors[1][2]; $a.controlVectors[3][1]; $a.controlVectors[4][1]</p><p name="q">$a.controlVectors[2][1]; $a.controlVectors[2][2]</p>
expect:
    showsOf: [{ name: p, shows: "(3, 4); (-4, 3); (-2, 4); (4, -2)" }, { name: q, shows: "(-5, 5); (5, -5)" }]
steps:
    - do: drag
      name: a
      part: [1, 2]
      to: [5, 6]
      expect: { showsOf: [{ name: p, shows: "(6, -5); (5, 6); (-2, 4); (4, -2)" }] }
    - do: drag
      name: a
      part: [3, 1]
      to: [7, 1]
      expect: { showsOf: [{ name: p, shows: "(6, -5); (5, 6); (7, 1); (1, 7)" }] }
    # Both coordinates go to the one that is written, the second: the first's change wins.
    - do: drag
      name: a
      part: [2, 2]
      to: [4, 3]
      expect: { showsOf: [{ name: q, shows: "(-4, 4); (4, -4)" }] }
expectedFailures:
    cells:
        ref: "#5260"
        reason: "a formula in a coordinate is refused"
        fails:
            - "after the load: p shows"
            - "after the load: q shows"
            - 'after the load: unexpected error cells-unsupported at "<curve name=\"a\" through=\"(1,2) (3,4) (-5,6) (3,5)\"><bezierControls><controlVectors direction=\"both\">(3,4) (-$a.controlVectors[1][1][2],$a.controlVectors[1][1][1])</controlVectors><controlVectors>($a.controlVectors[2][2][2],5)</controlVectors><controlVectors>($a.controlVectors[4][1][2],4)</controlVectors><controlVectors>($a.controlVectors[3][1][2],-2)</controlVectors></bezierControls></curve>"'
            - "after step 1 (drag): Error: a <_error> has no part"
```

```yaml case
principle: INTERACTION-1.2
name: a curve whose controls are another's, some with their coordinates swapped, turns with it both ways
doenetML: |
    <graph><curve name="a" through="(-9,6) (-3,7) (4,0)"><bezierControls><controlVectors>(3,1)</controlVectors><controlVectors>(5,-6)</controlVectors><controlVectors direction="both">(3,2) (-1,5)</controlVectors></bezierControls></curve></graph>
    <graph><curve name="b" through="(0,0) (1,1) (2,2)" extrapolateForward><bezierControls><controlVectors>$a.controlVectors[1][1]</controlVectors><controlVectors>($a.controlVectors[2][1].y,$a.controlVectors[2][1].x)</controlVectors><controlVectors direction="both">$a.controlVectors[3][1] ($a.controlVectors[3][2].y,$a.controlVectors[3][2].x)</controlVectors></bezierControls></curve></graph>
    <p name="p">$a.controlVectors</p><p name="q">$b.controlVectors</p>
expect:
    showsOf:
        - { name: p, shows: "(3, 1), (-3, -1), (5, -6), (-5, 6), (3, 2), (-1, 5)" }
        - { name: q, shows: "(3, 1), (-3, -1), (-6, 5), (6, -5), (3, 2), (5, -1)" }
steps:
    - do: drag
      name: a
      part: [2, 2]
      to: [1, 2]
      expect: { showsOf: [{ name: q, shows: "(3, 1), (-3, -1), (-2, -1), (2, 1), (3, 2), (5, -1)" }] }
    - do: drag
      name: b
      part: [2, 1]
      to: [8, 9]
      expect: { showsOf: [{ name: p, shows: "(3, 1), (-3, -1), (9, 8), (-9, -8), (3, 2), (-1, 5)" }] }
    - do: drag
      name: b
      part: [3, 2]
      to: [4, 7]
      expect: { showsOf: [{ name: p, shows: "(3, 1), (-3, -1), (9, 8), (-9, -8), (3, 2), (7, 4)" }] }
expectedFailures:
    cells:
        ref: "#5264"
        reason: "the controls dragged are lost by a reload"
        fails:
            - "after a save and reload:"
```

```yaml case
principle: [INTERACTION-1.2, NAMES-1.7]
name: a control whose first coordinate is the second of another, and the other way around
doenetML: |
    <graph><curve name="c" through="(1,2) (3,4) (-5,6)"><bezierControls><controlVectors>(2,1)</controlVectors><controlVectors>($c.controlVectors[3][1][2],4)</controlVectors><controlVectors>($c.controlVectors[2][1][2],-2)</controlVectors></bezierControls></curve></graph>
    <p name="p">$c.controlVectors[2][1] $c.controlVectors[3][1]</p>
expect:
    showsOf: [{ name: p, shows: "(-2, 4) (4, -2)" }]
steps:
    - { do: drag, name: c, part: [2, 1], to: [5, 7], expect: { showsOf: [{ name: p, shows: "(5, 7) (7, 5)" }] } }
expectedFailures:
    cells:
        ref: "#5278"
        reason: "refused as a cycle"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected error doenet-e0005 at "<curve name=\"c\" through=\"(1,2) (3,4) (-5,6)\"><bezierControls><controlVectors>(2,1)</controlVectors><controlVectors>($c.controlVectors[3][1][2],4)</controlVectors><controlVectors>($c.controlVectors[2][1][2],-2)</controlVectors></bezierControls></curve>"'
            - "after step 1 (drag): Error: a <_error> has no part"
```

```yaml case
principle: INTERACTION-2.2
name: a point dragged changes the controls that are the curve's own, and a point placed at one of those doesn't move it
doenetML: |
    <graph><curve name="c" through="(1,2) (3,4) (-5,6)"/><point name="A" extend="$c.controlPoints[2][1]"/></graph>
    <p name="p">$c.controlVectors[1][1] $c.controlVectors[2][1]</p>
expect:
    showsOf: [{ name: p, shows: "(-0.533, -0.533) (0.163, -0.59)" }]
steps:
    - { do: drag, name: A, to: [0, 0], expect: { showsOf: [{ name: p, shows: "(-0.533, -0.533) (0.163, -0.59)" }] } }
    - { do: drag, name: c, part: 2, to: [0, 0], expect: { showsOf: [{ name: p, shows: "(0.267, 0.533) (0.577, 0.067)" }] } }
```

### curve.control-points: a control point is reached by two indices, its through point's and its side's

**Statement.** Each point a spline goes through has two control points, one on each side of it, so
`$c.controlPoints[2][1]` is one of the second point's, and `$c.controlVectors[2][1]` its vector. One
index alone names no point and no vector: `$c.controlPoints[2]` and `$c.controlVectors[2]` are
errors at the reference (DIAGNOSTICS-2.7). Either index may be a value a
reader sets, a blank where it names nothing. A point placed at a control point that is given
(curve.controls) and dragged moves it, and so changes its control vector and not the point of the
curve; at one that isn't given, the drag does nothing (INTERACTION-2.2).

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

```yaml case
principle: DIAGNOSTICS-2.9
name: two indices a reader sets, into controlVectors and controlPoints
doenetML: |
    <p><mathInput name="m" prefill="2"/><mathInput name="n" prefill="1"/></p>
    <graph><curve name="c" through="(1,2) (3,4) (-5,6)"><bezierControls>(3,1) (-1,5) (5,3)</bezierControls></curve></graph>
    <p name="p">$c.controlVectors[$m][$n]; $c.controlPoints[$m][$n]</p>
expect:
    showsOf: [{ name: p, shows: "(-1, 5); (2, 9)" }]
    diagnostics:
        - { level: info, marks: "$c.controlVectors[$m][$n]" }
        - { level: info, marks: "$c.controlPoints[$m][$n]" }
steps:
    - { do: typeMath, name: n, value: "2", expect: { showsOf: [{ name: p, shows: "(1, -5); (4, -1)" }] } }
    - { do: typeMath, name: m, value: "3", expect: { showsOf: [{ name: p, shows: "(-5, -3); (-10, 3)" }] } }
    - { do: typeMath, name: n, value: "", expect: { showsOf: [{ name: p, shows: "＿; ＿" }] } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info while the indices name an entry"
        fails:
            - 'after the load: no info at "$c.controlVectors[$m][$n]"'
            - 'after the load: no info at "$c.controlPoints[$m][$n]"'
            - 'after step 1 (typeMath): no info at "$c.controlVectors[$m][$n]"'
            - 'after step 1 (typeMath): no info at "$c.controlPoints[$m][$n]"'
            - 'after step 2 (typeMath): no info at "$c.controlVectors[$m][$n]"'
            - 'after step 2 (typeMath): no info at "$c.controlPoints[$m][$n]"'
    cells:
        ref: "#5265"
        reason: "a second index that follows a value is refused"
        fails:
            - "after the load: p shows"
            - 'after the load: no info at "$c.controlVectors[$m][$n]"'
            - 'after the load: no info at "$c.controlPoints[$m][$n]"'
            - 'after the load: unexpected error cells-dynamic-index at "$c.controlVectors[$m][$n]"'
            - 'after the load: unexpected error cells-dynamic-index at "$c.controlPoints[$m][$n]"'
            - "after step 1 (typeMath): p shows"
            - 'after step 1 (typeMath): no info at "$c.controlVectors[$m][$n]"'
            - 'after step 1 (typeMath): no info at "$c.controlPoints[$m][$n]"'
            - 'after step 1 (typeMath): unexpected error cells-dynamic-index at "$c.controlVectors[$m][$n]"'
            - 'after step 1 (typeMath): unexpected error cells-dynamic-index at "$c.controlPoints[$m][$n]"'
            - "after step 2 (typeMath): p shows"
            - 'after step 2 (typeMath): no info at "$c.controlVectors[$m][$n]"'
            - 'after step 2 (typeMath): no info at "$c.controlPoints[$m][$n]"'
            - 'after step 2 (typeMath): unexpected error cells-dynamic-index at "$c.controlVectors[$m][$n]"'
            - 'after step 2 (typeMath): unexpected error cells-dynamic-index at "$c.controlPoints[$m][$n]"'
            - "after step 3 (typeMath): p shows"
            - 'after step 3 (typeMath): no info at "$c.controlVectors[$m][$n]"'
            - 'after step 3 (typeMath): no info at "$c.controlPoints[$m][$n]"'
            - 'after step 3 (typeMath): unexpected error cells-dynamic-index at "$c.controlVectors[$m][$n]"'
            - 'after step 3 (typeMath): unexpected error cells-dynamic-index at "$c.controlPoints[$m][$n]"'
```

```yaml case
principle: INTERACTION-1.2
name: a point at a control point, by an extend or by its coordinates, turns the control when it is dragged
doenetML: |
    <graph>
      <curve name="c" through="(1,2) (3,4) (-5,6)"><bezierControls>(3,1) (-1,5) (5,3)</bezierControls></curve>
      <point name="A" extend="$c.controlPoints[2][1]"/><point name="B" x="$c.controlPoints[1][2][1]" y="$c.controlPoints[1][2][2]"/>
    </graph>
    <p name="p">$c.controlVectors[1][1] $c.controlVectors[2][1]</p><p name="q">$c.throughPoints</p>
expect:
    showsOf: [{ name: p, shows: "(3, 1) (-1, 5)" }, { name: q, shows: "(1, 2), (3, 4), (-5, 6)" }]
    renders: { A: { coords: [2, 9] }, B: { coords: [-2, 1] } }
steps:
    - do: drag
      name: A
      to: [4, 4]
      expect: { showsOf: [{ name: p, shows: "(3, 1) (1, 0)" }, { name: q, shows: "(1, 2), (3, 4), (-5, 6)" }] }
    - do: drag
      name: B
      to: [0, 0]
      expect: { showsOf: [{ name: p, shows: "(1, 2) (1, 0)" }, { name: q, shows: "(1, 2), (3, 4), (-5, 6)" }] }
    - do: drag
      name: c
      part: 2
      to: [0, 0]
      expect: { renders: { A: { coords: [1, 0] }, B: { coords: [0, 0] } } }
expectedFailures:
    cells:
        ref: "#5264"
        reason: "the controls dragged are lost by a reload"
        fails:
            - "after a save and reload:"
```

```yaml case
name: one index into controlVectors is an error, and two name a vector
principle: DIAGNOSTICS-2.7
doenetML: |
    <graph><curve name="c" through="(0,0) (1,2) (3,1)"><bezierControls>(1,0) (0,1) (1,1)</bezierControls></curve></graph>
    <p name="p">$c.controlVectors[2]</p><p name="q">$c.controlVectors[2][1] $c.controlVectors[2][2]</p>
expect:
    showsOf: [{ name: p, shows: "⟦⟧" }, { name: q, shows: "(0, 1) (0, -1)" }]
    diagnostics: [{ level: error, marks: "$c.controlVectors[2]" }]
expectedFailures:
    js:
        ref: "#5301"
        reason: "both of the point's vectors are shown, with no error"
        fails:
            - "after the load: p shows"
            - 'no error at "$c.controlVectors[2]"'
```

## Open items

- **The domain, the formula and the display of a function taken from a curve** (`$c.f`): pending
  #2080, #2081 and #2082.
- **What is drawn and what a point is held to while `parMin` is past `parMax`, or either isn't a
  number**: not stated.
- **The line a curve is extrapolated along past an end whose control vector is (0,0), where its last
  segment isn't straight** (its other point's control is given, and points elsewhere): not stated.
- **The critical points of a curve with a control vector that is (0,0)**: not stated. Both cores
  list each such point among its `xCriticalPoints` and its `yCriticalPoints`, but where it is the
  last point and the curve is extrapolated past it, the JavaScript core lists a point that isn't a
  number instead.
- **The control on the outer side of a curve's end when only its inner one is given**
  (`direction="previous"` for the last point): not stated. `$c.controlVectors` has a vector that
  isn't a number there on the JavaScript core, and the curve's own on the cells core. No handle
  shows it.
- **A curve of one point, or of none** (`through=""`, `<curve/>`): not stated.
- **`hide` on a `<controlVectors>`, and `alwaysVisible` on a `<bezierControls>`**: not stated.
- **`periodic` and `numDiscretizationPoints`**: not stated.
