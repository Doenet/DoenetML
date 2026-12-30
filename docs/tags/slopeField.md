# `<slopeField>`

What a `<slopeField>` does: the slope field of `y' = f(x, y)`, drawn as short marks over a graph.
This is a tag spec ([README](README.md)): each statement has an id from what it says,
`slopeField.marks`, and under it the cases that check it, run on the JavaScript core and the cells
core. A `<vectorField>` draws arrows instead ([vectorField.md](vectorField.md)); what the two share is
stated here.

A case checks a field by `renders`: `marks`, each `[x, y, slope]`, the slope of the mark at a point of
its lattice, `upright`, or `null` where it draws none ([principles README](../principles/README.md)). Which
marks are in view, how a field thins past `maxMarks`, and how a mark is drawn are the renderer's.

## Its function

### slopeField.marks: a mark at each point of its lattice, with the slope its function has there

**Statement.** The function is the field's content. An expression is one of `x` and `y`; a
`<function>`, or a reference to one, is used as it is, by its own variables: the first is the
horizontal coordinate and the second the vertical one. A function of one variable has the same slope
all the way up. Where the slope is `∞` or `-∞`, as for `y/x` at (0, 4) and (0, -4), the mark is upright, as a
line of that slope is (line.defaults). No mark is drawn where the function has no value: outside its
domain, where it isn't defined, as for `y/x` at (0, 0), or everywhere for a formula with another symbol in it.

```yaml case
name: an expression of x and y, of x alone, and with another symbol
doenetML: |
    <graph><slopeField name="a">y - x</slopeField><slopeField name="b">x^2</slopeField><slopeField name="c">x/y</slopeField><slopeField name="d">k x</slopeField></graph>
expect:
    renders:
        a: { kind: slopeField, marks: [[3, 5, 2], [-1, -4, -3], [2, 2, 0]] }
        b: { marks: [[3, 5, 9], [3, -1, 9]] }
        c: { marks: [[6, 3, 2], [0, 0, null]] }
        d: { marks: [[1, 1, null], [0, 0, null]] }
```

```yaml case
name: where the slope is infinite, of either sign, the mark is upright, at a domain's end too, and there is none at 0/0
doenetML: |
    <graph>
        <slopeField name="a">y/x</slopeField><slopeField name="b">x/y</slopeField><slopeField name="c">ln(|x|)</slopeField>
        <slopeField name="d"><function domain="[0,3)">1/x + 1/(3-x)</function></slopeField>
    </graph>
expect:
    renders:
        a: { marks: [[1, 4, 4], [0, 4, upright], [0, -4, upright], [0, 0, null]] }
        b: { marks: [[6, 0, upright], [-6, 0, upright], [0, 0, null]] }
        c: { marks: [[1, 3, 0], [0, 3, upright]] }
        d: { marks: [[1, 3, 1.5], [0, 3, upright], [3, 3, null], [-1, 3, null]] }
expectedFailures:
    js:
        ref: "#5698"
        reason: "no mark there"
        fails:
            - "after the load: renders a: marks: at (0, 4) it draws none, expected an upright mark"
            - "after the load: renders a: marks: at (0, -4) it draws none, expected an upright mark"
            - "after the load: renders b: marks: at (6, 0) it draws none, expected an upright mark"
            - "after the load: renders b: marks: at (-6, 0) it draws none, expected an upright mark"
            - "after the load: renders c: marks: at (0, 3) it draws none, expected an upright mark"
            - "after the load: renders d: marks: at (0, 3) it draws none, expected an upright mark"
    cells:
        ref: "#5698"
        reason: "no mark there"
        fails:
            - "after the load: renders a: marks: at (0, 4) it draws none, expected an upright mark"
            - "after the load: renders a: marks: at (0, -4) it draws none, expected an upright mark"
            - "after the load: renders b: marks: at (6, 0) it draws none, expected an upright mark"
            - "after the load: renders b: marks: at (-6, 0) it draws none, expected an upright mark"
            - "after the load: renders c: marks: at (0, 3) it draws none, expected an upright mark"
            - "after the load: renders d: marks: at (0, 3) it draws none, expected an upright mark"
```

```yaml case
name: a function by reference, by its own variables, of two or of one
doenetML: |
    <setup><function name="f" variables="u v">u-2v</function><function name="g" variable="t">t^2</function></setup>
    <graph><slopeField name="a">$f</slopeField><slopeField name="b">$g</slopeField></graph>
expect:
    renders:
        a: { marks: [[3, 5, -7], [5, 3, -1]] }
        b: { marks: [[3, 5, 9], [3, 0, 9]] }
```

```yaml case
name: a function written in it, with a domain, draws no mark outside it
doenetML: |
    <graph><slopeField name="a"><function domain="(-2,2)">x/2</function></slopeField></graph>
expect:
    renders: { a: { marks: [[1, 5, 0.5], [2, 5, null], [3, 5, null], [-1, 0, -0.5]] } }
```

```yaml case
name: a piecewise function's slope is its piece's, and one whose pieces end at a symbol has none
doenetML: |
    <setup>
      <piecewiseFunction name="f"><function domain="(-infinity, 0)">1</function><function domain="[0, infinity)">2</function></piecewiseFunction>
      <piecewiseFunction name="g"><function domain="(-infinity, q)">1</function><function domain="[q, infinity)">2</function></piecewiseFunction>
    </setup>
    <graph><slopeField name="a">$f</slopeField><slopeField name="b">$g</slopeField></graph>
expect:
    renders:
        a: { marks: [[-1, 3, 1], [0, 3, 2], [4, 3, 2]] }
        b: { marks: [[-1, 3, null], [4, 3, null]] }
expectedFailures:
    cells:
        ref: "#5467"
        reason: "a piecewise function's field draws nothing"
        fails:
            - "after the load: renders a: marks: at (-1, 3) it draws none, expected 1"
            - "after the load: renders a: marks: at (0, 3) it draws none, expected 2"
            - "after the load: renders a: marks: at (4, 3) it draws none, expected 2"
```

### slopeField.variables: `variables` names the variables of an expression

**Statement.** `variables` is two symbols, the variables of an expression written in the field: the first for the
horizontal coordinate and the second for the vertical one. They may be references, which the field
follows (ATTRIBUTES-1.2). Something that isn't a symbol is an error at `variables`, read as not
written, or an info there, at load, where a reader could enter one (function.variables). A `<function>`
or a reference to one names its own variables, so `variables` does nothing beside one, nor in a field
with nothing in it: a warning at `variables` (DIAGNOSTICS-2.1).

```yaml case
name: an expression in the variables named
doenetML: |
    <graph><slopeField name="a" variables="s t">s - 2t</slopeField></graph>
expect: { renders: { a: { marks: [[3, 5, -7], [5, 3, -1]] } } }
```

```yaml case
principle: ATTRIBUTES-1.2
name: variables from maths a button changes trade places
doenetML: |
    <math name="v">q</math><math name="w">r</math>
    <updateValue name="a" target="$v" newValue="r"/><updateValue name="b" target="$w" newValue="q"/>
    <graph><slopeField name="f" variables="$v $w">q - r</slopeField></graph>
expect: { renders: { f: { marks: [[3, 5, -2]] } } }
steps:
    - do: click
      name: a
      expect: { showsOf: [{ name: v, shows: r }] }
    - do: click
      name: b
      expect: { renders: { f: { marks: [[3, 5, 2]] } } }
    - do: reload
      expect: { renders: { f: { marks: [[3, 5, 2]] } } }
```

```yaml case
name: variables a reader types, with an info at load that stays
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="v" prefill="q"/>
    <graph><slopeField name="f" variables="$v r">q - r</slopeField></graph>
expect:
    renders: { f: { marks: [[3, 5, -2]] } }
    diagnostics: [{ level: info, marks: 'variables="$v r"' }]
steps:
    - do: typeMath
      name: v
      value: "s"
      expect: { renders: { f: { marks: [[3, 5, null]] } } }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "variables=\"$v r\""'
    cells:
        ref: "#5180"
        reason: "the info is at the whole field"
        fails:
            - 'no info at "variables=\"$v r\""'
            - 'unexpected info doenet-i0068 at "<slopeField name=\"f\" variables=\"$v r\">q - r</slopeField>"'
```

```yaml case
name: a variable that isn't a symbol is an error at variables, and they are x and y
principle: DIAGNOSTICS-2.8
doenetML: <graph><slopeField name="a" variables="2 3">x - y</slopeField></graph>
expect:
    renders: { a: { marks: [[3, 5, -2]] } }
    diagnostics: [{ level: error, marks: 'variables="2 3"' }]
expectedFailures:
    js:
        ref: "#5234"
        reason: "two warnings at variables, not an error, and the numbers are the variables"
        fails:
            - "after the load: renders a: marks: at (3, 5) it draws none, expected -2"
            - 'after the load: no error at "variables=\"2 3\""'
            - 'after the load: unexpected warning doenet-w0017 at "variables=\"2 3\""'
    cells:
        ref: "#5234"
        reason: "the errors are at the whole field, one for each"
        fails:
            - 'after the load: no error at "variables=\"2 3\""'
            - 'after the load: unexpected error doenet-w0017 at "<slopeField name=\"a\" variables=\"2 3\">x - y</slopeField>"'
```

```yaml case
name: variables beside a function, a reference to one or nothing do nothing, with a warning
principle: DIAGNOSTICS-2.1
doenetML: |
    <setup><function name="f" variables="x y">x-y</function></setup>
    <graph><slopeField name="a" variables="s t"><function variables="u v">u - v</function></slopeField><slopeField name="b" variables="p q">$f</slopeField><slopeField name="c" variables="k l"/></graph>
expect:
    renders:
        a: { marks: [[3, 5, -2]] }
        b: { marks: [[3, 5, -2]] }
        c: { marks: [[3, 5, null]] }
    diagnostics:
        - { level: warning, marks: 'variables="s t"', code: doenet-w0124 }
        - { level: warning, marks: 'variables="p q"' }
        - { level: warning, marks: 'variables="k l"', code: doenet-w0124 }
        - { level: warning, marks: '<slopeField name="c" variables="k l"/>' }
expectedFailures:
    js:
        ref: "#5466, #5461"
        reason: "ignored beside a reference with no warning, and no warning at the field with nothing in it"
        fails:
            - 'after the load: no warning at "variables=\"p q\""'
            - 'after the load: no warning at "<slopeField name=\"c\" variables=\"k l\"/>"'
    cells:
        ref: "#5466, #5461"
        reason: "ignored beside a reference with no warning, and no warning at the field with nothing in it"
        fails:
            - 'after the load: no warning at "variables=\"p q\""'
            - 'after the load: no warning at "<slopeField name=\"c\" variables=\"k l\"/>"'
```

### slopeField.not-its-function: it needs one function, with one output

**Statement.** A field with nothing in it draws no marks, with a warning at the tag, since it lacks
content it needs (DIAGNOSTICS-2.1). One whose function has more than one output draws none either, with
a warning at the tag that names `<vectorField>` where that is the tag for it, also when the function is
a reference that nothing can change (DIAGNOSTICS-2.2). With two functions the last is used, with an
info at the first (REFERENCES-1.7). Anything else in it, a `<label>` included, does nothing, with a warning at it.

```yaml case
name: nothing in it, or only spaces, draws no marks, with a warning at it
doenetML: <graph><slopeField name="a"/><slopeField name="b">   </slopeField></graph>
expect:
    shows: "[graph: slopeField, slopeField]"
    renders:
        a: { marks: [[1, 1, null]] }
        b: { marks: [[1, 1, null]] }
    diagnostics:
        - { level: warning, marks: '<slopeField name="a"/>' }
        - { level: warning, marks: '<slopeField name="b">   </slopeField>' }
expectedFailures:
    js:
        ref: "#5461"
        reason: "no diagnostic"
        fails:
            - 'after the load: no warning at "<slopeField name=\"a\"/>"'
            - 'after the load: no warning at "<slopeField name=\"b\">   </slopeField>"'
    cells:
        ref: "#5461"
        reason: "no diagnostic"
        fails:
            - 'after the load: no warning at "<slopeField name=\"a\"/>"'
            - 'after the load: no warning at "<slopeField name=\"b\">   </slopeField>"'
```

```yaml case
name: a function of two outputs, written or a reference to one, draws no marks, with a warning at the field
principle: DIAGNOSTICS-2.2
doenetML: |
    <setup><function name="F" variables="x y">(y, -x)</function></setup>
    <graph><slopeField name="a">(y, -x)</slopeField><slopeField name="b">$F</slopeField></graph>
expect:
    renders:
        a: { marks: [[1, 1, null]] }
        b: { marks: [[1, 1, null]] }
    diagnostics:
        - { level: warning, marks: '<slopeField name="a">(y, -x)</slopeField>', code: doenet-w0122 }
        - { level: warning, marks: '<slopeField name="b">$F</slopeField>', code: doenet-w0122 }
expectedFailures:
    js:
        ref: "#5466"
        reason: "an info at the one by reference, not a warning"
        fails:
            - 'after the load: no warning at "<slopeField name=\"b\">$F</slopeField>"'
            - 'after the load: unexpected info doenet-w0122 at "<slopeField name=\"b\">$F</slopeField>"'
    cells:
        ref: "#5466"
        reason: "no diagnostic for the one by reference"
        fails:
            - 'after the load: no warning at "<slopeField name=\"b\">$F</slopeField>"'
```

```yaml case
name: a label in it that holds a value leaves the warning about its function a warning
principle: DIAGNOSTICS-2.2
doenetML: |
    <text name="t">name</text>
    <graph><slopeField name="a"><label>$t</label>(x,y)</slopeField></graph>
expect:
    renders: { a: { marks: [[1, 1, null]] } }
    diagnostics:
        - { level: warning, marks: '<slopeField name="a"><label>$t</label>(x,y)</slopeField>', code: doenet-w0122 }
        - { level: warning, marks: "<label>$t</label>" }
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning for the label is at the whole field"
        fails:
            - 'after the load: no warning at "<label>$t</label>"'
            - 'after the load: unexpected warning doenet-w0107 at "<slopeField name=\"a\"><label>$t</label>(x,y)</slopeField>"'
    cells:
        ref: "#4061"
        reason: "no warning for the label"
        fails:
            - 'after the load: no warning at "<label>$t</label>"'
```

```yaml case
name: of two functions the last is used, with an info at the first
principle: REFERENCES-1.7
doenetML: <graph><slopeField name="a"><function>x</function><function>2x</function></slopeField></graph>
expect:
    renders: { a: { marks: [[3, 5, 6]] } }
    diagnostics: [{ level: info, marks: "<function>x</function>" }]
expectedFailures:
    js:
        ref: "#5466"
        reason: "the first is used, with no diagnostic"
        fails:
            - "after the load: renders a: marks: at (3, 5) it draws 3, expected 6"
            - 'after the load: no info at "<function>x</function>"'
    cells:
        ref: "#5466"
        reason: "an error, and no field"
        fails:
            - "after the load: renders a: it is not drawn"
            - 'after the load: no info at "<function>x</function>"'
            - 'after the load: unexpected error cells-unsupported at "<slopeField name=\"a\"><function>x</function><function>2x</function></slopeField>"'
```

```yaml case
name: a label in it does nothing, with a warning at it
principle: DIAGNOSTICS-2.1
doenetML: <graph><slopeField name="a">y - x<label>a field</label></slopeField></graph>
expect:
    renders: { a: { marks: [[2, 7, 5]] } }
    diagnostics: [{ level: warning, marks: "<label>a field</label>" }]
expectedFailures:
    js:
        ref: "#5232"
        reason: "the warning is at the whole field"
        fails:
            - 'after the load: no warning at "<label>a field</label>"'
            - 'after the load: unexpected warning doenet-w0107 at "<slopeField name=\"a\">y - x<label>a field</label></slopeField>"'
    cells:
        ref: "#4061"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<label>a field</label>"'
```

```yaml case
name: a label a group puts in a slope field is its label, and leaves the warning about its function a warning
principle: [PLACEMENT-1.2, slopeField.not-its-function]
doenetML: <textInput name="t"/><graph><slopeField><group><label>$t</label></group><function>(x,y)</function></slopeField></graph><graph><point name="P"><group><label>A</label></group>(1,2)</point></graph><p name="p">$P.label</p>
expect: { showsOf: [{ name: p, shows: A }], diagnostics: [{ level: warning, marks: '<slopeField><group><label>$t</label></group><function>(x,y)</function></slopeField>' }] }
expectedFailures:
    js:
        ref: "#5853"
        reason: "the point has no label, and there is a warning at each label"
        fails:
            - "after the load: p shows"
            - 'after the load: unexpected warning doenet-w0107 at "<label>$t</label>"'
            - 'after the load: unexpected warning doenet-w0107 at "<label>A</label>"'
    cells:
        ref: "#5853"
        reason: "an error in place of the point and of the slope field"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "<slopeField><group><label>$t</label></group><function>(x,y)</function></slopeField>"'
            - 'after the load: unexpected error cells-unsupported at "<slopeField><group><label>$t</label></group><function>(x,y)</function></slopeField>"'
            - 'after the load: unexpected error cells-unsupported at "<point name=\"P\"><group><label>A</label></group>(1,2)</point>"'
```

## Its lattice

### slopeField.lattice: `dx`, `dy`, `xOffset` and `yOffset` place the marks

**Statement.** There is a mark at each point `(xOffset + m dx, yOffset + n dy)`, for `m` and `n` whole
numbers; `dx` and `dy` are 1 and the offsets 0 when they aren't written. `markLength` is how long a
mark is on the screen, in pixels, 20 by default, and `maxMarks` the most marks drawn, 2500 by default. Each is a property
(PROPERTIES-2.1), and may be a reference, which it follows and which a change to the property changes
(ATTRIBUTES-1.2, PROPERTIES-1.2). A `dx` or a `dy` that is 0, or isn't a number, is an error at
the attribute, read as not written, and one written empty is read as not written with a warning
(DIAGNOSTICS-2.8). A `dx` or a `dy` that a reader could make 0, or
not a number, has an info at it, at load (DIAGNOSTICS-2.9), and is read as not written while it is 0 or
holds something that isn't a number, as `k`, or nothing, once it is cleared
(DIAGNOSTICS-2.8). A `markLength` that isn't a number is an error at
it, read as not written.

```yaml case
name: the settings when nothing is written, and as written
doenetML: |
    <graph><slopeField name="a">x</slopeField><slopeField name="b" dx="0.5" dy="2" xOffset="0.25" yOffset="1" markLength="30" maxMarks="900">x</slopeField></graph>
expect:
    renders:
        a: { dx: 1, dy: 1, xOffset: 0, yOffset: 0, markLength: 20, maxMarks: 2500 }
        b: { dx: 0.5, dy: 2, xOffset: 0.25, yOffset: 1, markLength: 30, maxMarks: 900, marks: [[0.75, 3, 0.75], [0.25, 1, 0.25]] }
    references:
        - { ref: $a.dx, value: 1 }
        - { ref: $a.dy, value: 1 }
        - { ref: $a.xOffset, value: 0 }
        - { ref: $a.yOffset, value: 0 }
        - { ref: $a.markLength, value: 20 }
        - { ref: $a.maxMarks, value: 2500 }
        - { ref: $b.dx, value: 0.5 }
        - { ref: $b.dy, value: 2 }
        - { ref: $b.xOffset, value: 0.25 }
        - { ref: $b.yOffset, value: 1 }
        - { ref: $b.markLength, value: 30 }
        - { ref: $b.maxMarks, value: 900 }
```

```yaml case
name: dx from a number, changed through the property, and kept through a reload
doenetML: |
    <number name="n">2</number><graph><slopeField name="a" dx="$n">x</slopeField></graph>
    <updateValue name="u" target="$a.dx" newValue="4"/>
expect: { renders: { a: { dx: 2 } } }
steps:
    - do: click
      name: u
      expect: { renders: { a: { dx: 4 } }, showsOf: [{ name: n, shows: "4" }] }
    - do: reload
      expect: { renders: { a: { dx: 4 } } }
```

```yaml case
name: a dx or dy that is 0 or isn't a number is an error at it, and an empty one a warning, read as not written
principle: DIAGNOSTICS-2.8
doenetML: |
    <graph><slopeField name="a" dx="0">x</slopeField><slopeField name="b" dy="0">x</slopeField><slopeField name="c" dx="k">x</slopeField><slopeField name="d" dx="">x</slopeField></graph>
expect:
    renders:
        a: { dx: 1 }
        b: { dy: 1 }
        c: { dx: 1 }
        d: { dx: 1 }
    diagnostics:
        - { level: error, marks: 'dx="0"' }
        - { level: error, marks: 'dy="0"' }
        - { level: error, marks: 'dx="k"' }
        - { level: warning, marks: 'dx=""' }
expectedFailures:
    js:
        ref: "#5234, #4169"
        reason: "used as written, with no diagnostic"
        fails:
            - "after the load: renders a: dx"
            - "after the load: renders b: dy"
            - "after the load: renders c: dx"
            - "after the load: renders d: dx"
            - 'after the load: no error at "dx=\"0\""'
            - 'after the load: no error at "dy=\"0\""'
            - 'after the load: no error at "dx=\"k\""'
            - 'after the load: no warning at "dx=\"\""'
    cells:
        ref: "#5234"
        reason: "used as written, with no diagnostic"
        fails:
            - "after the load: renders a: dx"
            - "after the load: renders b: dy"
            - "after the load: renders c: dx"
            - 'after the load: no error at "dx=\"0\""'
            - 'after the load: no error at "dy=\"0\""'
            - 'after the load: no error at "dx=\"k\""'
```

```yaml case
name: a markLength that isn't a number is an error at it, and the marks are as long as with none
principle: DIAGNOSTICS-2.8
doenetML: <graph><slopeField name="a" markLength="q">x</slopeField></graph>
expect:
    renders: { a: { markLength: 20, marks: [[1, 1, 1]] } }
    diagnostics: [{ level: error, marks: 'markLength="q"' }]
expectedFailures:
    js:
        ref: "#5234"
        reason: "no diagnostic, and no arrows"
        fails:
            - 'after the load: renders a: markLength is null, expected 20'
            - 'after the load: renders a: marks: at (1, 1) it draws none, expected 1'
            - 'after the load: no error at "markLength=\"q\""'
    cells:
        ref: "#5234"
        reason: "no diagnostic, and no arrows"
        fails:
            - 'after the load: renders a: markLength is null, expected 20'
            - 'after the load: renders a: marks: at (1, 1) it draws none, expected 1'
            - 'after the load: no error at "markLength=\"q\""'
```

```yaml case
name: a dx or dy a reader can make 0, or not a number, or clear, has an info at it, at load, and is read as not written while it is
principle: [DIAGNOSTICS-2.8, DIAGNOSTICS-2.9]
doenetML: |
    <mathInput name="n" prefill="2"/>
    <graph><slopeField name="a" dx="$n">x</slopeField><slopeField name="b" dy="$n">x</slopeField></graph>
expect:
    renders: { a: { dx: 2 }, b: { dy: 2 } }
    diagnostics:
        - { level: info, marks: 'dx="$n"' }
        - { level: info, marks: 'dy="$n"' }
steps:
    - do: typeMath
      name: n
      value: "0"
      expect: { renders: { a: { dx: 1 }, b: { dy: 1 } } }
    - do: typeMath
      name: n
      value: "4"
      expect: { renders: { a: { dx: 4 }, b: { dy: 4 } } }
    - do: typeMath
      name: n
      value: "k"
      expect: { renders: { a: { dx: 1 }, b: { dy: 1 } } }
    - do: typeMath
      name: n
      value: ""
      expect: { renders: { a: { dx: 1 }, b: { dy: 1 } } }
expectedFailures:
    js:
        ref: "#3949, #5234"
        reason: "no info, and 0, k and nothing are used as entered"
        fails:
            - 'no info at "dx=\"$n\""'
            - 'no info at "dy=\"$n\""'
            - "after step 1 (typeMath): renders a: dx"
            - "after step 1 (typeMath): renders b: dy"
            - "after step 3 (typeMath): renders a: dx"
            - "after step 3 (typeMath): renders b: dy"
            - "after step 4 (typeMath): renders a: dx"
            - "after step 4 (typeMath): renders b: dy"
    cells:
        ref: "#5180, #5234"
        reason: "no info, and 0, k and nothing are used as entered"
        fails:
            - 'no info at "dx=\"$n\""'
            - 'no info at "dy=\"$n\""'
            - "after step 1 (typeMath): renders a: dx"
            - "after step 1 (typeMath): renders b: dy"
            - "after step 3 (typeMath): renders a: dx"
            - "after step 3 (typeMath): renders b: dy"
            - "after step 4 (typeMath): renders a: dx"
            - "after step 4 (typeMath): renders b: dy"
```
