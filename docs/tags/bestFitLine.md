# `<bestFitLine>`

What a `<bestFitLine>` does: the line that best fits a list of points. This is a tag spec
([README](README.md)): each statement has an id from what it says, `bestFitLine.fit`, and under it the
cases that check it, run on the JavaScript core and the cells core. It is a line: what it shares with
one is `<line>`'s ([line.md](line.md)), as its label (line.label-position), its style
(INHERITANCE-1.11), and what it shows outside a graph (line.outside-graph). It is drawn through two
points a core picks, so its cases check its equation instead.

Not stated here: what `variables` with one name, or more than two, gives, and whether no points that
nothing can change (`data=""`) has a diagnostic.

## Its data

### bestFitLine.fit: the line closest to its points by least squares

**Statement.** `data` lists the points the line fits, separated by spaces or by commas; a point may
be a reference to one, and a reference to a list, a `<collect>` or a repeat is all of its points. The line is the one
for which the sum of the squares of the vertical distances to the points is smallest. Where that isn't one line,
because every point has the same `x`, it is the horizontal line at the mean of their heights: through
the point, for one point. It follows the points as they move, and as points come and go.

```yaml case
name: four points, and the line as they are dragged
doenetML: |
    <graph name="g"><point name="A">(1,2)</point><point name="B">(1,6)</point><point name="C">(7,3)</point><point name="D">(7,-1)</point><bestFitLine name="l" data="$A $B $C $D"/></graph>
    <p name="p">$l.equation</p>
expect:
    shows: "[graph: point, point, point, point, line]\ny = -0.5 x + 4.5"
    references:
        - { ref: $l.slope, value: -0.5 }
steps:
    - do: drag
      name: C
      to: [7, 9]
      expect: { showsOf: [{ name: p, shows: "y = 4" }] }
    - do: drag
      name: B
      to: [1, -2]
      expect: { showsOf: [{ name: p, shows: "y = 0.667 x - 0.667" }] }
    - do: reload
      expect: { showsOf: [{ name: p, shows: "y = 0.667 x - 0.667" }] }
```

```yaml case
name: points written in data, with spaces or commas, and from a list and a collect
doenetML: |
    <setup><list name="pts" type="point">(1,2) (3,4)</list><collect name="ps" componentType="point" from="$g"/></setup>
    <graph name="g"><point>(0,1)</point><point>(1,3)</point></graph>
    <p>$l.equation | $m.equation | $n.equation | $o.equation</p>
    <graph><bestFitLine name="l" data="(1,2) (3,6)"/><bestFitLine name="m" data="(1,2), (3,5), (5,8)"/><bestFitLine name="n" data="$pts"/><bestFitLine name="o" data="$ps"/></graph>
expect:
    shows: "[graph: point, point]\ny = 2 x | y = 1.5 x + 0.5 | y = x + 1 | y = 2 x + 1\n[graph: line, line, line, line]"
```

```yaml case
name: one point, or points above each other, give the horizontal line at the mean of their heights
doenetML: |
    <graph><point name="P">(3,4)</point><bestFitLine name="l" data="$P"/><bestFitLine name="m" data="(1,2) (1,4) (1,9)"/><bestFitLine name="n" data="(1,2) (1,2)"/></graph>
    <p name="p">$l.equation | $l.slope | $m.equation | $n.equation</p>
expect: { showsOf: [{ name: p, shows: "y = 4 | 0 | y = 5 | y = 2" }] }
steps:
    - do: drag
      name: P
      to: [-5, -8]
      expect: { showsOf: [{ name: p, shows: "y = -8 | 0 | y = 5 | y = 2" }] }
```

```yaml case
name: points a button adds to a graph, collected
doenetML: |
    <graph name="g"/><setup><collect name="ps" componentType="point" from="$g"/></setup>
    <callAction name="add" target="$g" actionName="addChildren"><point>(1,1)</point><point>(2,3)</point></callAction>
    <graph><bestFitLine name="l" data="$ps"/></graph>
    <p name="p">$l.equation</p>
expect: { showsOf: [{ name: p, shows: ＿ }], diagnostics: [{ level: info, marks: 'data="$ps"' }] }
steps:
    - do: click
      name: add
      expect: { showsOf: [{ name: p, shows: "y = 2 x - 1" }] }
expectedFailures:
    js:
        ref: "#5462"
        reason: "no info"
        fails:
            - 'no info at "data=\"$ps\""'
    cells:
        ref: "#5462"
        reason: "no info"
        fails:
            - 'no info at "data=\"$ps\""'
```

### bestFitLine.no-data: with no points there is no line

**Statement.** A best-fit line can't work without `data`: with none written it is an error at the tag
(DIAGNOSTICS-2.1). With no points, its equation, its slope and its intercepts are blanks, and it isn't
drawn (VALUES-1.2): an info at `data` where a value or a button can change how many there are
(DIAGNOSTICS-2.9), as for a mean with no items (mean.value).

```yaml case
name: no data is an error at the tag, and the line is blank
principle: DIAGNOSTICS-2.1
doenetML: |
    <graph><bestFitLine name="l"/></graph>
    <p name="p">$l.equation | $l.slope | $l.yIntercept</p>
expect:
    showsOf: [{ name: p, shows: "＿ | ＿ | ＿" }]
    diagnostics: [{ level: error, marks: '<bestFitLine name="l"/>' }]
expectedFailures:
    js:
        ref: "#5462"
        reason: "the slope and the intercept aren't blanks, and there is no error"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "<bestFitLine name=\"l\"/>"'
    cells:
        ref: "#5462"
        reason: "the slope and the intercept are NaN, and there is no error"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "<bestFitLine name=\"l\"/>"'
```

```yaml case
name: a list with no points now gives a blank, and a line once a button gives it points
doenetML: |
    <number name="n">0</number><updateValue name="u" target="$n" newValue="2"/>
    <graph><repeatForSequence name="r" length="$n" valueName="v"><point>($v, $v)</point></repeatForSequence><bestFitLine name="l" data="$r"/></graph>
    <p name="p">$l.equation | $l.slope</p>
expect: { showsOf: [{ name: p, shows: "＿ | ＿" }], diagnostics: [{ level: info, marks: 'data="$r"' }] }
steps:
    - do: click
      name: u
      expect: { showsOf: [{ name: p, shows: "y = x | 1" }] }
expectedFailures:
    js:
        ref: "#5462"
        reason: "the slope isn't a blank, and there is no info"
        fails:
            - "after the load: p shows"
            - 'no info at "data=\"$r\""'
    cells:
        ref: "#5464, #5462"
        reason: "an error at the line, which stays blank, and no info"
        fails:
            - 'no info at "data=\"$r\""'
            - 'unexpected error cells-arity-mismatch at "<bestFitLine name=\"l\" data=\"$r\"/>"'
            - "after step 1 (click): p shows"
```

### bestFitLine.not-points: a point of `data` is a point in the plane

**Statement.** A number in `data` is an error at `data`, as a point of a line written as a number is
(line.point-not-a-point), and the line is blank. A point's third coordinate is dropped, with a warning
at `data`, as a circle's is (circle.dimensions). A point that isn't there, as one past the end of a
list (`$l[3]`), makes the line blank (VALUES-2.3). One that is there with a coordinate that isn't a
number, a symbol or a blank, is left out: the line fits the others. There is a warning at `data`, or an
info there at load where a reader could enter such a coordinate (DIAGNOSTICS-2.1, DIAGNOSTICS-2.9). With
every point left out there are no points (bestFitLine.no-data).

```yaml case
name: points with a symbol or a blank for a coordinate are left out, with a warning at data, as the others are dragged
principle: DIAGNOSTICS-2.1
doenetML: |
    <setup><collect name="ps" componentType="point" from="$g"/></setup>
    <graph name="g"><point name="A">(a,b)</point><point name="B">(1,2)</point><point name="C">(c,2)</point><point name="D">(1,6)</point><point name="E">(1,d)</point><point name="F">(7,3)</point><point name="H">(7+f,3+g)</point><point name="J">(7,-1)</point><point name="K">(,-1)</point><bestFitLine name="l" data="$ps"/></graph>
    <p name="p">$l.equation</p>
expect:
    showsOf: [{ name: p, shows: "y = -0.5 x + 4.5" }]
    diagnostics: [{ level: warning, marks: 'data="$ps"' }]
steps:
    - { do: drag, name: B, to: [-5, -8], expect: { showsOf: [{ name: p, shows: "y = 0.606 x - 1.52" }] } }
    - { do: drag, name: D, to: [3, 5], expect: { showsOf: [{ name: p, shows: "y = 0.75 x - 2.5" }] } }
    - { do: drag, name: F, to: [-5, -10], expect: { showsOf: [{ name: p, shows: "y = 0.907 x - 3.5" }] } }
    - { do: drag, name: J, to: [3, 9], expect: { showsOf: [{ name: p, shows: "y = 2 x + 1" }] } }
    - { do: reload, expect: { showsOf: [{ name: p, shows: "y = 2 x + 1" }] } }
expectedFailures:
    js:
        ref: "#5463"
        reason: "no warning"
        fails:
            - 'no warning at "data=\"$ps\""'
    cells:
        ref: "#5463"
        reason: "a point with a blank coordinate makes the line blank, with no warning"
        fails:
            - "after the load: p shows"
            - 'no warning at "data=\"$ps\""'
            - "after step 1 (drag): p shows"
            - "after step 2 (drag): p shows"
            - "after step 3 (drag): p shows"
            - "after step 4 (drag): p shows"
            - "after step 5 (reload): p shows"
```

```yaml case
name: points written in data with a symbol or a blank are left out, with a warning, and with no others the line is blank
principle: DIAGNOSTICS-2.1
doenetML: |
    <graph><bestFitLine name="l" data="(1,2) (a,5) (3,6) (,4)"/><bestFitLine name="m" data="(a,b) (,1)"/></graph>
    <p name="p">$l.equation | $m.equation</p>
expect:
    showsOf: [{ name: p, shows: "y = 2 x | ＿" }]
    diagnostics:
        - { level: warning, marks: 'data="(1,2) (a,5) (3,6) (,4)"' }
        - { level: warning, marks: 'data="(a,b) (,1)"' }
expectedFailures:
    js:
        ref: "#5463"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "data=\"(1,2) (a,5) (3,6) (,4)\""'
            - 'after the load: no warning at "data=\"(a,b) (,1)\""'
    cells:
        ref: "#5463"
        reason: "a point with a blank coordinate makes the line blank, with no warning"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "data=\"(1,2) (a,5) (3,6) (,4)\""'
            - 'after the load: no warning at "data=\"(a,b) (,1)\""'
```

```yaml case
name: a point with a coordinate a reader enters is left out while it isn't a number, with an info at data at load
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="i" prefill="4"/>
    <graph><point name="A">(1,2)</point><point name="B">(3,6)</point><point name="C">(5,$i)</point><bestFitLine name="l" data="$A $B $C"/></graph>
    <p name="p">$l.equation</p>
expect:
    showsOf: [{ name: p, shows: "y = 0.5 x + 2.5" }]
    diagnostics:
        - { level: info, marks: '<point name="C">(5,$i)</point>' }
        - { level: info, marks: 'data="$A $B $C"' }
steps:
    - { do: typeMath, name: i, value: "a", expect: { showsOf: [{ name: p, shows: "y = 2 x" }] } }
    - { do: typeMath, name: i, value: "", expect: { showsOf: [{ name: p, shows: "y = 2 x" }] } }
    - { do: typeMath, name: i, value: "4", expect: { showsOf: [{ name: p, shows: "y = 0.5 x + 2.5" }] } }
expectedFailures:
    js:
        ref: "#5463, #3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "<point name=\"C\">(5,$i)</point>"'
            - 'no info at "data=\"$A $B $C\""'
    cells:
        ref: "#5463, #5180"
        reason: "a blank coordinate makes the line blank, and no info at load where a reader could cause it"
        fails:
            - 'no info at "<point name=\"C\">(5,$i)</point>"'
            - 'no info at "data=\"$A $B $C\""'
            - "after step 2 (typeMath): p shows"
```

```yaml case
name: a number in data, alone or beside points, is an error at it, and the line is blank
principle: DIAGNOSTICS-2.8
doenetML: |
    <graph><bestFitLine name="l" data="1 2 3"/><bestFitLine name="m" data="(1,2) 3"/></graph><p name="p">$l.equation | $m.equation</p>
expect:
    showsOf: [{ name: p, shows: "＿ | ＿" }]
    diagnostics:
        - { level: error, marks: 'data="1 2 3"' }
        - { level: error, marks: 'data="(1,2) 3"' }
expectedFailures:
    js:
        ref: "#4070"
        reason: "no diagnostic, and a number beside a point is a point on the horizontal axis"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "data=\"1 2 3\""'
            - 'after the load: no error at "data=\"(1,2) 3\""'
```

```yaml case
name: a third coordinate, a symbol too, is dropped, with a warning, as the point is dragged
doenetML: |
    <graph><point name="A">(1,2)</point><point name="B">(1,6,a)</point><point name="C">(7,3,3)</point><point name="D">(7,-1,5)</point><bestFitLine name="l" data="$A $B $C $D"/></graph>
    <p name="p">$l.equation | $l.data</p>
expect:
    showsOf: [{ name: p, shows: "y = -0.5 x + 4.5 | (1,2), (1,6), (7,3), (7,-1)" }]
    diagnostics: [{ level: warning, marks: 'data="$A $B $C $D"' }]
steps:
    - do: drag
      name: B
      to: [1, 4]
      expect: { showsOf: [{ name: p, shows: "y = -0.333 x + 3.33 | (1,2), (1,4), (7,3), (7,-1)" }] }
expectedFailures:
    js:
        ref: "#4072"
        reason: "kept in the data, with no warning"
        fails:
            - "after the load: p shows"
            - 'no warning at "data=\"$A $B $C $D\""'
            - "after step 1 (drag): p shows"
```

## Properties

### bestFitLine.properties: a line's, and its `data`

**Statement.** Its properties are a line's (line.properties): its `equation`, `slope`, `xIntercept`,
`yIntercept` and coefficients. `data` is its points, one by an index and a coordinate by a second
(PROPERTIES-1.5). Its display settings are its values', and its data's (PROPERTIES-1.1).

```yaml case
name: the equation, the slope, the intercepts, the coefficients and the data
doenetML: |
    <graph><bestFitLine name="l" data="(1,2) (1,6) (7,3) (7,-1)"/></graph>
expect:
    references:
        - { ref: $l.equation, value: "y = -0.5x + 4.5" }
        - { ref: $l.slope, value: -0.5 }
        - { ref: $l.xIntercept, value: 9 }
        - { ref: $l.yIntercept, value: 4.5 }
        - { ref: $l.coeff0, value: 4.5 }
        - { ref: $l.coeffVar1, value: -0.5 }
        - { ref: $l.coeffVar2, value: -1 }
        - { ref: "$l.data[2]", value: "(1,6)" }
        - { ref: "$l.data[2][1]", value: 1 }
        - { ref: $l.numDimensions, value: 2 }
```

```yaml case
principle: PROPERTIES-1.1
name: its digits are those of its equation, its slope and its data
doenetML: |
    <setup><list type="point" name="pts">(1.2345678,2.3456789) (1.2345678,6.7891234) (7.8912345,3.4567891) (7.8912345,-1.2345678)</list></setup>
    <graph><bestFitLine name="l" data="$pts"/><bestFitLine name="m" data="$pts" displayDigits="5"/></graph>
    <p>$l.equation | $l.slope | $l.data</p>
    <p>$m.equation | $m.slope | $m.data</p>
expect:
    shows: |-
        [graph: line, line]
        y = -0.519 x + 5.21 | -0.519 | (1.23,2.35), (1.23,6.79), (7.89,3.46), (7.89,-1.23)
        y = -0.51922 x + 5.2084 | -0.51922 | (1.2346,2.3457), (1.2346,6.7891), (7.8912,3.4568), (7.8912,-1.2346)
```

### bestFitLine.variables: `variables` names the variables of its equation

**Statement.** `variables` is two symbols, the first for the horizontal variable and the second for
the vertical one, `x` and `y` when it isn't written; a symbol may be a reference to a math holding one
(ATTRIBUTES-1.2). Something that isn't a symbol is an error at `variables`, which is then read as not
written (DIAGNOSTICS-2.8), as a function's is (function.variables). An extend may name others.

```yaml case
name: the equation in the variables named, as its points are dragged, and in an extend's own
doenetML: |
    <graph><point name="P">(3,4)</point><bestFitLine name="l" data="$P (-5,0)" variables="t z"/></graph>
    <graph><bestFitLine name="m" extend="$l" variables="u v"/></graph>
    <p name="p">$l.equation | $l.variables | $m.equation</p>
expect: { showsOf: [{ name: p, shows: "z = 0.5 t + 2.5 | t, z | v = 0.5 u + 2.5" }] }
steps:
    - do: drag
      name: P
      to: [-4, 2]
      expect: { showsOf: [{ name: p, shows: "z = 2 t + 10 | t, z | v = 2 u + 10" }] }
```

```yaml case
principle: ATTRIBUTES-1.2
name: a variable from a math
doenetML: |
    <math name="v">t</math><updateValue name="u" target="$v" newValue="s"/>
    <graph><bestFitLine name="l" data="(1,2) (3,6)" variables="$v z"/></graph><p name="p">$l.equation</p>
expect: { showsOf: [{ name: p, shows: "z = 2 t" }] }
steps:
    - do: click
      name: u
      expect: { showsOf: [{ name: p, shows: "z = 2 s" }] }
expectedFailures:
    cells:
        ref: "#5465"
        reason: "a reference is an error at variables"
        fails:
            - "after the load: p shows"
            - 'unexpected error doenet-e0090 at "variables=\"$v z\""'
            - "after step 1 (click): p shows"
```

```yaml case
name: numbers for variables are an error, and they are x and y
principle: DIAGNOSTICS-2.8
doenetML: <graph><bestFitLine name="l" data="(1,2) (3,6)" variables="3 4"/></graph><p name="p">$l.equation</p>
expect:
    showsOf: [{ name: p, shows: "y = 2 x" }]
    diagnostics: [{ level: error, marks: 'variables="3 4"' }]
expectedFailures:
    js:
        ref: "#5465"
        reason: "the equation has the numbers for variables, and there are two warnings, not an error"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "variables=\"3 4\""'
            - 'after the load: unexpected warning doenet-w0017 at "variables=\"3 4\""'
    cells:
        ref: "#5465"
        reason: "no diagnostic"
        fails:
            - 'after the load: no error at "variables=\"3 4\""'
```

## Drawing

### bestFitLine.drawn: drawn as a line, which a reader can't drag

**Statement.** In a graph it is drawn as a line, with its label. It is where its points put it, so a
reader can't drag it.

```yaml case
name: drawn as a line with its label, not one a reader can drag
doenetML: |
    <graph><point name="P">(1,2)</point><bestFitLine name="l" data="$P (3,6)"><label>fit <m>L_1</m></label></bestFitLine></graph>
expect:
    shows: "[graph: point, line]"
    renders: { l: { kind: line, label: 'fit \(L_1\)', labelHasLatex: true, movable: false } }
    references: [{ ref: $l.slope, value: 2 }]
```
