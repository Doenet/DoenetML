# `<vectorField>`

What a `<vectorField>` does: an arrow of `F(x, y)` at each point of a lattice over a graph. This is a
tag spec ([README](README.md)): each statement has an id from what it says, `vectorField.arrows`, and
under it the cases that check it, run on the JavaScript core and the cells core. Its function, its
`variables` and its lattice are as a `<slopeField>`'s ([slopeField.md](slopeField.md)), with two outputs in
place of one.

A case checks a field by `renders`: `marks`, each `[x, y, [u, v]]`, the vector whose arrow starts at a
point of its lattice, or `null` where it draws none.

### vectorField.arrows: an arrow at each point of its lattice, along its function's vector there

**Statement.** The function's two outputs are the horizontal and vertical parts of the vector at a
point, whose arrow starts there. None is drawn where a part has no value or is infinite, or
where the vector has no length. With `normalize` every arrow has the same length; without it, the longest is
`markLength` pixels long, 24 by default.

```yaml case
name: an expression, and a function by reference, by its own variables
doenetML: |
    <setup><function name="F" variables="u v">(v, -2u)</function></setup>
    <graph><vectorField name="a">(y, -x)</vectorField><vectorField name="b">$F</vectorField><vectorField name="c" variables="s t">(t, -s)</vectorField></graph>
expect:
    renders:
        a: { kind: vectorField, marks: [[3, 5, [5, -3]], [0, 0, null]] }
        b: { marks: [[3, 5, [5, -6]]] }
        c: { marks: [[3, 5, [5, -3]]] }
```

```yaml case
name: where a part of the vector is infinite or has no value, there is no arrow
doenetML: |
    <graph>
        <vectorField name="a">(1/x, 0)</vectorField><vectorField name="b">(1, ln(|y|))</vectorField>
        <vectorField name="c">(1, sqrt(y))</vectorField>
    </graph>
expect:
    renders:
        a: { marks: [[2, 1, [0.5, 0]], [0, 1, null]] }
        b: { marks: [[3, 1, [1, 0]], [3, 0, null]] }
        c: { marks: [[3, 4, [1, 2]], [3, -4, null]] }
```

```yaml case
name: normalize, off unless written, and the length of an arrow
doenetML: <graph><vectorField name="a">(y, -x)</vectorField><vectorField name="b" normalize>(y, -x)</vectorField></graph>
expect:
    renders:
        a: { normalize: false, markLength: 24, dx: 1, dy: 1, maxMarks: 2500 }
        b: { normalize: true }
    references:
        - { ref: $a.normalize, value: false }
        - { ref: $b.normalize, value: true }
```

### vectorField.lattice: `dx`, `dy`, `xOffset` and `yOffset` place the arrows as a slope field's marks

**Statement.** The settings of its lattice are a slope field's (slopeField.lattice). A `dx` or a `dy` that
a reader could make 0, not a number, or clear has an info at it, at load, and is read as not written while
it is, so its arrows are 1 apart (DIAGNOSTICS-2.8, DIAGNOSTICS-2.9). A `markLength` that isn't a number is
an error at it, read as not written.

```yaml case
name: a dx and a dy a reader clears are read as not written, with an info at each, at load
principle: [DIAGNOSTICS-2.8, DIAGNOSTICS-2.9]
doenetML: |
    <mathInput name="n" prefill="2"/>
    <graph><vectorField name="a" dx="$n" dy="$n">(x,y)</vectorField></graph>
expect:
    renders: { a: { dx: 2, dy: 2 } }
    diagnostics:
        - { level: info, marks: 'dx="$n"' }
        - { level: info, marks: 'dy="$n"' }
steps:
    - { do: typeMath, name: n, value: "", expect: { renders: { a: { dx: 1, dy: 1 } } } }
    - { do: typeMath, name: n, value: "4", expect: { renders: { a: { dx: 4, dy: 4 } } } }
expectedFailures:
    js:
        ref: "#3949, #5234"
        reason: "no info, and nothing is used as entered"
        fails:
            - 'no info at "dx=\"$n\""'
            - 'no info at "dy=\"$n\""'
            - "after step 1 (typeMath): renders a: dx"
            - "after step 1 (typeMath): renders a: dy"
    cells:
        ref: "#5180, #5234"
        reason: "no info, and nothing is used as entered"
        fails:
            - 'no info at "dx=\"$n\""'
            - 'no info at "dy=\"$n\""'
            - "after step 1 (typeMath): renders a: dx"
            - "after step 1 (typeMath): renders a: dy"
```

```yaml case
name: a markLength that isn't a number is an error at it, and the arrows are as long as with none
principle: DIAGNOSTICS-2.8
doenetML: <graph><vectorField name="a" markLength="q">(1, 0)</vectorField></graph>
expect:
    renders: { a: { markLength: 24, marks: [[1, 1, [1, 0]]] } }
    diagnostics: [{ level: error, marks: 'markLength="q"' }]
expectedFailures:
    js:
        ref: "#5234"
        reason: "no diagnostic, and no arrows"
        fails:
            - 'after the load: renders a: markLength is null, expected 24'
            - 'after the load: renders a: marks: at (1, 1) it draws none, expected [1,0]'
            - 'after the load: no error at "markLength=\"q\""'
    cells:
        ref: "#5234"
        reason: "no diagnostic, and no arrows"
        fails:
            - 'after the load: renders a: markLength is null, expected 24'
            - 'after the load: renders a: marks: at (1, 1) it draws none, expected [1,0]'
            - 'after the load: no error at "markLength=\"q\""'
```

### vectorField.not-its-function: it needs one function, with two outputs

**Statement.** With one output it draws no arrows, with a warning at the tag that names
`<slopeField>`; with nothing in it, none, with a warning at the tag, and at `variables` when it is
written, as for a slope field (slopeField.not-its-function).

```yaml case
name: a function of one output, written or a reference to one, draws no arrows, with a warning at the field
principle: DIAGNOSTICS-2.2
doenetML: |
    <setup><function name="f">x^2</function></setup>
    <graph><vectorField name="a">x*y</vectorField><vectorField name="b">$f</vectorField></graph>
expect:
    renders:
        a: { marks: [[1, 1, null]] }
        b: { marks: [[1, 1, null]] }
    diagnostics:
        - { level: warning, marks: '<vectorField name="a">x*y</vectorField>', code: doenet-w0122 }
        - { level: warning, marks: '<vectorField name="b">$f</vectorField>', code: doenet-w0122 }
expectedFailures:
    js:
        ref: "#5466"
        reason: "an info at the one by reference, not a warning"
        fails:
            - 'after the load: no warning at "<vectorField name=\"b\">$f</vectorField>"'
            - 'after the load: unexpected info doenet-w0122 at "<vectorField name=\"b\">$f</vectorField>"'
    cells:
        ref: "#5466"
        reason: "no diagnostic for the one by reference"
        fails:
            - 'after the load: no warning at "<vectorField name=\"b\">$f</vectorField>"'
```

```yaml case
name: nothing in it, with variables, draws no arrows, with a warning at each
principle: DIAGNOSTICS-2.1
doenetML: <graph><vectorField name="a" variables="u v"/></graph>
expect:
    renders: { a: { marks: [[1, 1, null]] } }
    diagnostics:
        - { level: warning, marks: '<vectorField name="a" variables="u v"/>' }
        - { level: warning, marks: 'variables="u v"', code: doenet-w0124 }
expectedFailures:
    js:
        ref: "#5461"
        reason: "no warning at the field"
        fails:
            - 'after the load: no warning at "<vectorField name=\"a\" variables=\"u v\"/>"'
    cells:
        ref: "#5461"
        reason: "no warning at the field"
        fails:
            - 'after the load: no warning at "<vectorField name=\"a\" variables=\"u v\"/>"'
```
