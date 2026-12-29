# `<derivative>`

What a `<derivative>` makes: the derivative of a function or a math, itself a function. This is a
tag spec ([README](README.md)): each statement has an id from what it says, and under it the cases
that check it, run on the JavaScript core and the cells core.

A derivative is a function, so what the [`<function>`](function.md) spec states of a function
holds of it: an evaluation `$$d(2)` (function.evaluate), a curve in a graph (function.graph), its
formula in an `<m>` (function.text), its extrema (function.extrema). The cases read it as the
function spec's do: an evaluation written in a paragraph, a derivative in a `<setup>` or a graph.
The form a derivative's formula is shown in (the order of its factors, how it is simplified) is not
stated: the cases compare `$d.formula` as math, or evaluate it, and show a formula only where both
cores show the same text.

## The derivative

### derivative.value: the derivative of its content, a function with its content's variables

**Statement.** A derivative is the derivative of its content, a function, a math, a formula written
as text, or a reference to one of them. Of a function, it is with respect to the function's first
variable (function.variables), and of a math or a text with respect to `x`, unless `variable` names
another (derivative.variables). `$d.formula` is its formula, and it is computed again when its
content changes (VALUES-1.1). A derivative of a derivative is the second derivative. A `<label>`
child labels it (INHERITANCE-1.9). A derivative whose content is a reference that names nothing is
made without it (DIAGNOSTICS-2.7). A derivative with nothing to differentiate is a blank: one with no
content, or whose content has no value, such as an empty math, an empty input or an empty
`<number/>`. A `<function/>` has a formula, 0 (function.formula), so its derivative is 0.

```yaml case
name: of a function, a math, a reference to a math and a text
doenetML: |
    <setup>
      <function name="f">sin(x)</function>
      <math name="m">x^3</math>
      <derivative name="d1">$f</derivative>
      <derivative name="d2"><math>x^2</math></derivative>
      <derivative name="d3">$m</derivative>
      <derivative name="d4" variable="z">x^2 sin(z)<label>d4</label></derivative>
      <derivative name="d5"><derivative>$m</derivative></derivative>
      <derivative name="d6"><function>x^2 sin(z)</function></derivative>
      <math name="v">z</math><number name="n">2</number>
      <derivative name="d7" variable="$v">x^$n sin($v)</derivative>
    </setup>
    <p name="p">$$d1(0) $$d2(3) $$d3(2) $$d5(2)</p>
expect:
    showsOf:
        - { name: p, shows: "1 6 12 12" }
    references:
        - { ref: $d1.formula, value: "cos(x)" }
        - { ref: $d2.formula, value: "2x" }
        - { ref: $d4.formula, value: "x^2 cos(z)" }
        - { ref: $d4.label, value: d4 }
        - { ref: $d5.formula, value: "6x" }
        - { ref: $d6.formula, value: "2x sin(z)" }
        - { ref: $d7.formula, value: "x^2 cos(z)" }
```

```yaml case
name: powers and inverses of trigonometric functions
doenetML: |
    <setup>
      <derivative name="d1">sin(x)^2</derivative>
      <derivative name="d2">sin^2(x)</derivative>
      <derivative name="d3">tan^3(x)</derivative>
      <derivative name="d3a">tan(x)^3</derivative>
      <derivative name="d4">arcsin(x)</derivative>
      <derivative name="d5">atan(x)</derivative>
      <derivative name="d6">arcsec(x)</derivative>
    </setup>
expect:
    references:
        - { ref: $d1.formula, value: "2 sin(x) cos(x)" }
        - { ref: $d2.formula, value: "2 sin(x) cos(x)" }
        - { ref: $d3.formula, value: "3 tan^2(x) sec^2(x)" }
        - { ref: $d3a.formula, value: "3 tan^2(x) sec^2(x)" }
        - { ref: $d4.formula, value: "1/sqrt(1-x^2)" }
        - { ref: $d5.formula, value: "1/(1+x^2)" }
        - { ref: $d6.formula, value: "1/(|x| sqrt(x^2-1))" }
```

```yaml case
principle: [function.text]
name: in an m it is typeset as its formula
doenetML: |
    <p name="p1">Let <m>f(x) = <function name="f">sin(x)</function></m>.</p>
    <p name="p2">Then <m>f'(x) = <derivative>$f</derivative></m>.</p>
expect:
    showsOf:
        - { name: p2, shows: "Then f'(x) = \\cos(x)." }
```

```yaml case
principle: [function.graph, VALUES-1.1]
name: it follows its function, is drawn in a graph with its label, and constrains a point
doenetML: |
    <mathInput name="a" prefill="1"/>
    <mathInput name="v" prefill="x"/>
    <graph>
      <function name="f" variable="$v">$a $v^2</function>
      <derivative name="d"><label>slope</label>$f</derivative>
      <point name="P" x="3" y="4"><constrainTo>$d</constrainTo></point>
    </graph>
    <p name="p">$$d(3)</p>
expect:
    showsOf:
        - { name: p, shows: "6" }
    renders:
        d: { kind: curve, label: slope, passesThrough: [[1, 2], [2, 4]] }
    references:
        - { ref: $P, value: "(3,6)" }
    diagnostics:
        - { level: info, marks: 'variable="$v"' }
steps:
    - do: typeMath
      name: a
      value: "2"
      expect:
          showsOf:
              - { name: p, shows: "12" }
          renders:
              d: { passesThrough: [[1, 4], [2, 8]] }
          references:
              - { ref: $P, value: "(3,12)" }
    - do: typeMath
      name: v
      value: q
      expect:
          showsOf:
              - { name: p, shows: "12" }
          references:
              - { ref: $d.variable, value: q }
              - { ref: $d.formula, value: "4q" }
    - do: drag
      name: P
      to: [1, 0]
      expect:
          references:
              - { ref: $P, value: "(1,4)" }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "12" }
          references:
              - { ref: $P, value: "(1,4)" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "variable=\"$v\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "variable=\"$v\""'
```

```yaml case
principle: DIAGNOSTICS-2.7
name: a derivative of a reference that names nothing shows a blank, then the error box
doenetML: <p name="p">a <derivative>$nothing</derivative> b</p>
expect:
    shows: "a ＿⟦⟧ b"
    diagnostics:
        - { level: error, marks: $nothing }
expectedFailures:
    cells:
        ref: "#4825"
        reason: "0 in place of the blank, after the error box"
        fails:
            - "after the load: shows"
```

```yaml case
name: a derivative with nothing to differentiate is a blank
principle: VALUES-2.3
doenetML: |
    <setup><math name="m"/><number name="n"/></setup><mathInput name="mi"/>
    <p name="p"><derivative/>|<derivative>$m</derivative>|<derivative>$mi</derivative>|<derivative>$n</derivative>|<derivative><function/></derivative></p>
expect: { showsOf: [{ name: p, shows: "＿|＿|＿|＿|0" }] }
steps:
    - { do: typeMath, name: mi, value: x^2, expect: { showsOf: [{ name: p, shows: "＿|＿|2 x|＿|0" }] } }
expectedFailures:
    js:
        ref: "#4825"
        reason: "0, not a blank"
        fails:
            - "after the load: p shows"
            - "after step 1 (typeMath): p shows"
    cells:
        ref: "#4825"
        reason: "0, not a blank"
        fails:
            - "after the load: p shows"
            - "after step 1 (typeMath): p shows"
```

## Variables

### derivative.variables: `derivVariables` names what it is with respect to; `variables` names its inputs

**Statement.** `derivVariables` (or `derivVariable`, the same) names the symbols the derivative is
with respect to, one after another, so a symbol written twice differentiates twice
(`derivVariables="x x y"`), and one the formula doesn't hold gives 0. A derivative takes its
function's variables as its own: the same inputs, in the same order, so it is evaluated with as many
arguments (function.evaluate). `variables` (or `variable`) written on a derivative names its
variables instead, as on a function (function.variables), invalid values included, and with no
`derivVariables` it is with respect to the first of them. `$d.variables` lists its variables,
`$d.numInputs` is how many there are, and `$d.derivVariables` the symbols it is with respect to.
Where `variables` leaves out a variable of its function, the derivative is a function of the ones
written alone, the others constants, with a warning at the derivative that names those left out
(DIAGNOSTICS-2.1), or an info at load where a value a reader can change names the variables
(DIAGNOSTICS-2.9); renaming, reordering or adding to them is no warning. An extend or a copy that
writes its own `variables` has the warning at its tag, and one that doesn't has none
(DIAGNOSTICS-2.4).

```yaml case
name: derivVariables in order, twice, a symbol the formula doesn't hold, and a subscript
doenetML: |
    <setup>
      <function name="f" variables="x y z">sin(x+y^2)z</function>
      <function name="g" variables="x_1 x_2 x_3">sin(x_1+x_2^2)x_3</function>
      <derivative name="d1">$f</derivative>
      <derivative name="d2" derivVariables="y z">$f</derivative>
      <derivative name="d3" derivVariables="x x y">$f</derivative>
      <derivative name="d4" derivVariable="u">$f</derivative>
      <derivative name="d5" derivVariable="x_2">$g</derivative>
      <function name="k" variables="x y z">sin(x) y z</function>
      <derivative name="d6" derivVariables="z y">$k</derivative>
      <function name="h">$d6.formula</function>
    </setup>
    <p name="p">$$h(2)</p>
expect:
    showsOf:
        - { name: p, shows: "\\sin(2)" }
    references:
        - { ref: $d1.formula, value: "cos(x+y^2) z" }
        - { ref: $d2.formula, value: "2 y cos(x+y^2)" }
        - { ref: $d3.formula, value: "-2 y z cos(x+y^2)" }
        - { ref: $d4.formula, value: "0" }
        - { ref: $d5.formula, value: "2 x_2 x_3 cos(x_1+x_2^2)" }
expectedFailures:
    cells:
        ref: "#2998"
        reason: "a derivative of a function of several subscripted variables has no formula"
        fails:
            - "after the load: $d5.formula is"
```

```yaml case
name: it takes its function's variables, in their order, as its inputs
doenetML: |
    <setup>
      <function name="f" variables="x y z">sin(x+y^2)z</function>
      <function name="f2" variables="z y x">$f</function>
      <derivative name="d1">$f</derivative>
      <derivative name="d2">$f2</derivative>
      <derivative name="d3" derivVariables="x x y">$f</derivative>
      <derivative name="d4">$d2</derivative>
      <function name="g" variables="x_1 x_2 x_3">sin(x_1+x_2^2)x_3</function>
      <function name="g2" variables="x_3 x_2 x_1">$g</function>
      <derivative name="d5">$g2</derivative>
    </setup>
    <p name="p">$$d1(0,0,2) $$d2(1,0,0) $$d2(1,0,3)|$$d5(0,0,1)</p>
expect:
    showsOf:
        - { name: p, shows: "2 0 \\sin(3)|\\sin(1)" }
    references:
        - { ref: $d1.variables, value: [x, y, z] }
        - { ref: $d1.numInputs, value: 3 }
        - { ref: $d2.variables, value: [z, y, x] }
        - { ref: $d2.formula, value: "sin(x+y^2)" }
        - { ref: $d3.derivVariables, value: [x, x, y] }
        - { ref: $d4.formula, value: "0" }
        - { ref: $d5.formula, value: "sin(x_1+x_2^2)" }
expectedFailures:
    cells:
        ref: "#2998"
        reason: "a derivative has one variable, the first, so an evaluation with more arguments is a blank, and a derivative of a function of several subscripted variables has no formula"
        fails:
            - "after the load: p shows"
            - "after the load: $d1.variables is"
            - "after the load: $d1.numInputs is"
            - "after the load: $d2.variables is"
            - "after the load: $d3.derivVariables is"
            - "after the load: $d5.formula is"
```

```yaml case
principle: DIAGNOSTICS-2.1
name: variables that leave out some of its function's are a warning; reordering them is not
doenetML: |
    <setup>
      <function name="f" variables="x y z">sin(x+y^2)z</function>
      <derivative name="d1" variable="z">$f</derivative>
      <derivative name="d2" derivVariables="x x y" variables="z">$f</derivative>
      <derivative name="d3" variables="z y x">$f</derivative>
    </setup>
    <p name="p">$$d1(5)</p>
expect:
    showsOf:
        - { name: p, shows: "\\sin(y^{2} + x)" }
    references:
        - { ref: $d1.variables, value: [z] }
        - { ref: $d2.formula, value: "-2 y z cos(x+y^2)" }
        - { ref: $d3.formula, value: "sin(x+y^2)" }
    diagnostics:
        - { level: warning, marks: <derivative name="d1" variable="z">$f</derivative> }
        - { level: warning, marks: <derivative name="d2" derivVariables="x x y" variables="z">$f</derivative> }
expectedFailures:
    js:
        ref: "#4858"
        reason: "no warning unless the derivative's formula is read or drawn"
        fails:
            - 'after the load: no warning at "<derivative name=\"d1\" variable=\"z\">$f</derivative>"'
            - 'after the load: no warning at "<derivative name=\"d2\" derivVariables=\"x x y\" variables=\"z\">$f</derivative>"'
    cells:
        ref: "#4859"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "<derivative name=\"d1\" variable=\"z\">$f</derivative>"'
            - 'after the load: no warning at "<derivative name=\"d2\" derivVariables=\"x x y\" variables=\"z\">$f</derivative>"'
```

```yaml case
principle: DIAGNOSTICS-2.8
name: an empty variables is an error at variables, and the variable is x
doenetML: |
    <setup><derivative name="d" variables="">x^2</derivative></setup>
    <p name="p">$$d(3)</p>
expect:
    showsOf:
        - { name: p, shows: "6" }
    diagnostics:
        - { level: error, marks: 'variables=""' }
expectedFailures:
    js:
        ref: "#4292"
        reason: "no diagnostic"
        fails:
            - 'after the load: no error at "variables=\"\""'
```

```yaml case
name: the variables of a derivative of a formula, one written with another variable, one with one more and derivVariable alone give no warning, and variables from an input an info
principle: [DIAGNOSTICS-2.1, DIAGNOSTICS-2.2]
doenetML: |
    <setup><function name="f" variables="x y">x^2 y</function><function name="g">sin(x)</function></setup><mathInput name="mi" prefill="x"/>
    <p name="p"><derivative variables="t">x cos(t)</derivative>|<derivative variables="q">$g</derivative>|<derivative variables="x y z">$f</derivative>|<derivative derivVariable="y">$f</derivative>|<derivative name="d" variables="$mi">$f</derivative></p>
expect:
    showsOf: [{ name: p, shows: "-x\\sin(t)|0|2xy|x^{2}|2xy" }]
    diagnostics: [{ level: info, marks: 'variables="$mi"' }, { level: info, marks: '<derivative name="d" variables="$mi">$f</derivative>', code: doenet-w0251 }]
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "variables=\"$mi\""'
    cells:
        ref: "#4859, #5180"
        reason: "no info at the derivative, nor at variables"
        fails:
            - 'no info at "variables=\"$mi\""'
            - 'no info at "<derivative name=\"d\" variables=\"$mi\">$f</derivative>"'
```

```yaml case
name: a copy or an extend of a derivative that leaves out a variable has no warning of its own, and one that writes its variables, in any letter case, has one at its tag
principle: [DIAGNOSTICS-2.1, DIAGNOSTICS-2.4]
doenetML: |
    <setup><function name="f" variables="a b">a^2 b</function></setup>
    <p name="p"><derivative name="d" variable="a">$f</derivative>|<derivative copy="$d"/>|<derivative extend="$d"/>|$d</p>
    <p name="q"><derivative name="k">$f</derivative>|<derivative copy="$k" variable="b"/>|<derivative extend="$k" VARIABLES="b"/></p>
expect:
    showsOf: [{ name: p, shows: "2ab|2ab|2ab|2ab" }, { name: q, shows: "2ab|a^{2}|a^{2}" }]
    diagnostics:
        - { level: warning, marks: '<derivative name="d" variable="a">$f</derivative>', code: doenet-w0251 }
        - { level: warning, marks: '<derivative copy="$k" variable="b"/>', code: doenet-w0251 }
        - { level: warning, marks: '<derivative extend="$k" VARIABLES="b"/>', code: doenet-w0251 }
        - { level: warning, marks: 'VARIABLES="b"', code: doenet-w0197 }
expectedFailures:
    cells:
        ref: "#4859"
        reason: "no warning"
        fails:
            - 'no warning at "<derivative name=\"d\" variable=\"a\">$f</derivative>"'
            - 'no warning at "<derivative copy=\"$k\" variable=\"b\"/>"'
            - 'no warning at "<derivative extend=\"$k\" VARIABLES=\"b\"/>"'
```

## Tuples and interpolated functions

### derivative.tuple: of a function whose formula is a tuple, the tuple of the derivatives

**Statement.** The derivative of a function or a math whose formula is a tuple is the tuple of the
derivatives of its entries.

```yaml case
name: of a function and of a math whose formula is a tuple
doenetML: |
    <setup>
      <function name="f">(sin(x), cos(x))</function>
      <derivative name="d1">$f</derivative>
      <derivative name="d2"><math>(x^2, x^3)</math></derivative>
    </setup>
    <p name="p">$$d1(0) $$d2(2)</p>
expect:
    showsOf:
        - { name: p, shows: "( 1, 0 ) ( 4, 12 )" }
expectedFailures:
    cells:
        ref: "#4860"
        reason: "not differentiated: an evaluation shows derivative(...)"
        fails:
            - "after the load: p shows"
```

### derivative.interpolated: of a function interpolated through points, the derivative of its curve

**Statement.** The derivative of a function written with `through`, `minima` or `maxima`
(function.interpolated) is the derivative of that function, with respect to its variable: 0 at each
of its minima and maxima, and 0 with respect to any other symbol. Its extrema are where its
function's slope is steepest (function.extrema).

```yaml case
principle: function.interpolated
name: of a parabola through its minimum, again and again, and with respect to its variable
doenetML: |
    <setup>
      <function name="f" minima="(3,4)"/>
      <derivative name="d1">$f</derivative>
      <derivative name="d2">$d1</derivative>
      <derivative name="d3">$d2</derivative>
      <function name="g" variable="y" minima="(3,-9)" maxima="(-3,9)"/>
      <derivative name="dg">$g</derivative>
      <derivative name="dgx" derivVariable="x">$g</derivative>
      <function name="k" variable="y" minima="(3,4)"/>
      <derivative name="dk">$k</derivative>
      <function name="h" variable="x_1" minima="(3,4)"/>
      <derivative name="dh">$h</derivative>
    </setup>
    <p name="p">$$d1(1) $$d2(1) $$d3(1)|$$dg(3) $$dg(-3) $$dgx(1) $$dk(1)|$$dh(1)</p>
expect:
    showsOf:
        - { name: p, shows: "-4 2 0|0 0 0 -4|-4" }
expectedFailures:
    cells:
        ref: "#4861"
        reason: "the derivative of an interpolated function whose variable is a subscript is a blank"
        fails:
            - "after the load: p shows"
```

```yaml case
principle: function.extrema
name: the extrema of the derivative of an interpolated function
doenetML: |
    <graph>
      <function name="f" minima="(-5,-3) (0,-5)" maxima="(-3,0) (6,8)"/>
      <derivative name="d">$f</derivative>
    </graph>
    <p name="p">$d.numMinima $d.minima|$d.numMaxima $d.maxima</p>
expect:
    showsOf:
        - { name: p, shows: "1 ( -1.5, -2.5 )|2 ( -4, 2.25 ), ( 3, 3.25 )" }
```

```yaml case
principle: function.extrema
name: the extrema of a derivative follow its function, also through an extend
doenetML: |
    <mathInput name="c" prefill="3"/>
    <mathInput name="v" prefill="x"/>
    <setup>
      <function name="f" variable="$v">$v^4/4 - $c $v^2/2</function>
      <derivative name="d">$f</derivative>
      <derivative name="d2" extend="$d"/>
    </setup>
    <p name="p">$d.numMinima $d.minima|$d.numMaxima $d.maxima|$d2.numMinima $d2.minima $d2.maxima</p>
expect:
    showsOf:
        - { name: p, shows: "1 ( 1, -2 )|1 ( -1, 2 )|1 ( 1, -2 ) ( -1, 2 )" }
    diagnostics:
        - { level: info, marks: 'variable="$v"' }
steps:
    - do: typeMath
      name: c
      value: "12"
      expect:
          showsOf:
              - { name: p, shows: "1 ( 2, -16 )|1 ( -2, 16 )|1 ( 2, -16 ) ( -2, 16 )" }
    - do: typeMath
      name: v
      value: y
      expect:
          showsOf:
              - { name: p, shows: "1 ( 2, -16 )|1 ( -2, 16 )|1 ( 2, -16 ) ( -2, 16 )" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "variable=\"$v\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "variable=\"$v\""'
```

## Open items

- **The variables of a derivative of a math with `derivVariables`** (`<derivative
  derivVariables="x y">$m</derivative>`, which the JavaScript core makes a function of `x` and `y`):
  not stated.
- **The domain of a derivative with more variables than its function**: what `$d.domain` gives is
  not stated (#4757).
- **`numInputs` written as an attribute on a derivative or a function operator**: not stated.
  (`$d.numInputs` as a property is stated, derivative.variables.)
- **The form a derivative's formula is shown in**: not stated (see the intro).
