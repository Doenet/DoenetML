# `<function>`

What a `<function>` does: how its formula and its variables are written, what an evaluation
`$$f(2)` gives, what its `domain` restricts, how it is drawn in a graph and in text, and what it
gives as properties. This is a tag spec ([README](README.md)): each statement has an id from what
it says, `function.formula`, and under it the cases that check it, run on the JavaScript core and
the cells core. The statements are grouped under headings that carry no id. What every tag shares
(a reference, an extend that writes its own attributes, a reload, being drawn in its style with its
label) is stated by the principles; a statement here names the principle, and its cases check only
what is particular to a function. A function of several inputs or outputs is not stated here yet.
Its derivative and the function operators have specs of their own
([`<derivative>`](derivative.md), [`<clampFunction>`](clampFunction.md),
[`<wrapFunctionPeriodic>`](wrapFunctionPeriodic.md)).

A result reads as the principle cases do: `shows` is what the document shows, a graph the kinds it
draws, `[graph: curve]`; `renders` is what a function in a graph is drawn as (its label, its style,
the `x` range it is drawn over, its `extent`, and points it `passesThrough`); a reference check is
a reference's exact `value`, written at the end of the document without changing it. An evaluation
`$$f(2)` is no reference a check can read: the cases write it in a paragraph and check what that
shows. A function written outside a graph draws its formula, which the cells core doesn't draw yet
(#3645), so most cases put the function in a `<setup>` or a graph and check what a paragraph shows.

## Formula

### function.formula: the content is a formula in its variable, `x` unless written

**Statement.** A function's content is its formula, a math in its variable, `x` unless `variable`
or `variables` names another: written as text, as a `<math>`, or as a reference to a math or to
another function, whose formula it then is. `$f.formula` is the formula. A function with no content
is the function 0. A function of one variable has `numInputs` 1, and one whose formula is one value
has `numOutputs` 1. A function read where a math is read (the content of a `<math>`) is its
formula (VALUES-1.1).

```yaml case
name: the formula, the number of inputs and of outputs
doenetML: |
    <setup><function name="f">(x+1)(x-1)</function></setup>
    <p name="p">$f.formula</p>
expect:
    showsOf:
        - { name: p, shows: "(x + 1) (x - 1)" }
    references:
        - { ref: $f.numInputs, value: 1 }
        - { ref: $f.numOutputs, value: 1 }
```

```yaml case
name: a formula written as a math, or from another function
doenetML: |
    <setup>
      <function name="f"><math>x^2+1</math></function>
      <function name="g" variable="t">t^3</function>
      <function name="h">$g</function>
    </setup>
    <p name="p">$$f(2) $$h(2)</p>
expect:
    showsOf:
        - { name: p, shows: "5 8" }
```

```yaml case
name: with no formula the function is 0
doenetML: |
    <setup><function name="f"/></setup>
    <p name="p">$$f(2) $f.formula</p>
expect:
    showsOf:
        - { name: p, shows: "0 0" }
```

```yaml case
name: a function read as a math is its formula
doenetML: |
    <setup><function name="f">x^2+1</function></setup>
    <math name="m1">$f</math>
    <math name="m2">2$f</math>
expect:
    references:
        - { ref: $m1, value: "x^2+1" }
        - { ref: $m2, value: "2(x^2+1)" }
```

### function.variables: `variable` or `variables` names the variable; any other symbol is a constant

**Statement.** `variable` (or `variables`, the same for one variable) names the function's
variable, a symbol, written as text or as a reference to a math holding one (ATTRIBUTES-1.2). A
symbol of the formula that isn't its variable is a constant: `<function variables="t">x^2</function>`
is `x^2` wherever it is evaluated. `variables` names several, one per input, and the function then
takes that many arguments, in that order. A variable that isn't a symbol (`variables="2"`) is an
error at `variables`, and the function is made as if it weren't written, its variable `x`
(DIAGNOSTICS-2.8). So is an empty `variables=""`: a function has a variable, so an empty list isn't
a value `variables` can have.

```yaml case
name: the variable named by variables, and a symbol that isn't it is a constant
doenetML: |
    <setup>
      <function name="f" variables="t">t^2</function>
      <function name="g" variables="t">x^2</function>
      <function name="h" variable="y">x/y</function>
    </setup>
    <p name="p">$$f(3) $$g(3) $$h(3)</p>
expect:
    showsOf:
        - { name: p, shows: "9 x^{2} \\frac{x}{3}" }
```

```yaml case
name: several variables take that many arguments, in order
doenetML: |
    <setup>
      <function name="f" variables="y x">x/y</function>
      <function name="g" variables="x y">(x+y, x-y)</function>
    </setup>
    <p name="p">$$f(3,7) $$g(3,4)</p>
expect:
    showsOf:
        - { name: p, shows: "\\frac{7}{3} ( 7, -1 )" }
    references:
        - { ref: $f.numInputs, value: 2 }
        - { ref: $g.numOutputs, value: 2 }
```

```yaml case
name: a variable written as a reference to a math
doenetML: |
    <setup>
      <math name="v">s</math>
      <function name="f" variables="$v">s^2+1</function>
    </setup>
    <p name="p">$$f(2)</p>
expect:
    showsOf:
        - { name: p, shows: "5" }
```

```yaml case
name: a variable that isn't a symbol is an error at variables, and the variable is x
doenetML: |
    <setup><function name="f" variables="2">x^2</function></setup>
    <p name="p">$$f(3)</p>
expect:
    showsOf:
        - { name: p, shows: "9" }
    diagnostics:
        - { level: error, marks: 'variables="2"' }
expectedFailures:
    js:
        ref: "#4292"
        reason: "a warning at variables, not an error, and the variable is 2"
        fails:
            - "after the load: p shows"
            - 'after the load: no error at "variables=\"2\""'
            - 'after the load: unexpected warning doenet-w0017 at "variables=\"2\""'
```

```yaml case
name: an empty variables is an error at variables, and the variable is x
doenetML: |
    <setup><function name="f" variables="">x^2</function></setup>
    <p name="p">$$f(3)</p>
expect:
    showsOf:
        - { name: p, shows: "9" }
    diagnostics:
        - { level: error, marks: 'variables=""' }
expectedFailures:
    js:
        ref: "#4292"
        reason: "no diagnostic"
        fails:
            - 'after the load: no error at "variables=\"\""'
```

### function.formula-follows: a formula written from a value follows it, and a reload keeps it

**Statement.** A formula that holds a reference (to a number, a math, a math input) is computed
from it, and computed again when it changes (VALUES-1.1): an evaluation and the curve drawn in a
graph follow it. A reload shows what was shown before (SAVING-2.1).

```yaml case
name: a formula holding a math input follows what is typed, and a reload keeps it
doenetML: |
    <mathInput name="a" prefill="2"/>
    <setup><function name="f">$a x^2</function></setup>
    <p name="p">$$f(3)</p>
expect:
    showsOf:
        - { name: p, shows: "18" }
steps:
    - do: typeMath
      name: a
      value: "5"
      expect:
          showsOf:
              - { name: p, shows: "45" }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "45" }
```

```yaml case
name: a formula that is a math input's value
doenetML: |
    <mathInput name="mi" prefill="x^2"/>
    <setup><function name="f">$mi</function></setup>
    <p name="p">$$f(3)</p>
expect:
    showsOf:
        - { name: p, shows: "9" }
steps:
    - do: typeMath
      name: mi
      value: x+1
      expect:
          showsOf:
              - { name: p, shows: "4" }
```

```yaml case
name: the curve drawn follows the formula
doenetML: |
    <mathInput name="a" prefill="1"/>
    <graph><function name="f">$a x^2</function></graph>
expect:
    renders:
        f: { kind: curve, passesThrough: [[1, 1], [2, 4]] }
steps:
    - do: typeMath
      name: a
      value: "2"
      expect:
          renders:
              f: { passesThrough: [[1, 2], [2, 8]] }
    - do: reload
      expect:
          renders:
              f: { passesThrough: [[1, 2], [2, 8]] }
```

## Evaluating

### function.evaluate: `$$f(2)` is the formula at 2, simplified

**Statement.** `$$f(a)` is the function's formula with its variable replaced by `a`, simplified: a
number gives a number (`$$f(2)` of `x^2+1` is `5`), a symbol a formula in it (`$$f(z)` is
`z^2+1`), and a function whose formula is a tuple gives a tuple. It is that value wherever it is
written, in a paragraph, in a `<number>`, in a `<math>`. An argument that is a reference is
computed again when it changes (VALUES-1.1). More arguments than the function has inputs is a
blank, with a warning at the evaluation (LISTS-1.7). `$$f` with no arguments after it evaluates
nothing: it is an error, not `$f` (NAMES-1.3).

```yaml case
name: a number, a symbol and an expression as the argument
doenetML: |
    <setup><function name="f">x^2+3x-2</function></setup>
    <p name="p">$$f(3)|$$f(z)|$$f(x)</p>
expect:
    showsOf:
        - { name: p, shows: "16|z^{2} + 3 z - 2|x^{2} + 3 x - 2" }
```

```yaml case
name: an evaluation in a number and in a math is the simplified value
doenetML: |
    <setup><function name="f">x^2+1</function></setup>
    <p name="p"><number>$$f(2)</number> <math>$$f(2)</math> <math>$$f(2)+1</math></p>
expect:
    showsOf:
        - { name: p, shows: "5 5 5 + 1" }
```

```yaml case
name: an argument from a math input follows what is typed
doenetML: |
    <setup><function name="f">x^2</function></setup>
    <mathInput name="a" prefill="2"/>
    <p name="p">$$f($a)</p>
expect:
    showsOf:
        - { name: p, shows: "4" }
steps:
    - do: typeMath
      name: a
      value: "5"
      expect:
          showsOf:
              - { name: p, shows: "25" }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "25" }
```

```yaml case
name: too many arguments is a blank, with a warning
doenetML: |
    <setup><function name="f">x^2</function></setup>
    <p name="p">$$f(1,2)</p>
expect:
    showsOf:
        - { name: p, shows: "＿" }
    diagnostics:
        - { level: warning, marks: "$$f(1,2)" }
```

```yaml case
name: a tag or a function call written as an argument, first or last, is the argument, and a comment beside it isn't shown
doenetML: |
    <setup><function name="f" variables="x">x^2</function><function name="g" variables="a b">a+b</function></setup>
    <p>$$f(3)|$$f(<math>3</math>)|$$f(<!-- c --><math>3</math>)</p>
    <p>$$g($$f(<math>3</math>), 1)|$$g(1, $$f(<math>3</math>))</p>
expect: { shows: "9|9|9 10|10" }
```

## Domain

### function.domain: `domain` restricts it to one interval; outside it a value is a blank

**Statement.** `domain`, an interval, open or closed at each end (`[0,2)`), with `infinity`, `∞`
or `oo` for an end that has none (`(0,infinity)`), is where the function is defined: at a number
outside it the function's value is a blank (VALUES-1.2), and an evaluation at a symbol is the
formula, whatever the domain. An empty interval (`(2,1)`) is defined nowhere. A domain written as
a reference to an `<interval>` is that interval (ATTRIBUTES-1.2), and an end written from a
reference is computed again when it changes (VALUES-1.1). An extend that writes `domain` has its
own, and its source keeps its own (REFERENCES-1.5). In a graph the curve is drawn over its domain
only. The domain applies wherever the function is evaluated: an evaluation in a `<math>`,
and one in another function's formula, inside a `<math>` there too, is a blank outside it, held
as a part of what it is in (VALUES-2.3): `$$f(x)+1` of a function `f` on `(0,2]` is `＿ + 1` at
3.

```yaml case
name: a closed interval, its ends and outside it
doenetML: |
    <setup><function name="f" domain="[0,2]">x^2</function></setup>
    <p name="p">$$f(-1)|$$f(0)|$$f(1)|$$f(2)|$$f(3)</p>
expect:
    showsOf:
        - { name: p, shows: "＿|0|1|4|＿" }
```

```yaml case
name: an open end leaves it out, and infinity is an end that has none
doenetML: |
    <setup>
      <function name="f" domain="(0,2]">x^2</function>
      <function name="g" domain="(0,infinity)">x^2</function>
      <function name="h" domain="(-oo,0]">x^2</function>
      <function name="k" domain="[1,∞)">x^2</function>
    </setup>
    <p name="p">$$f(0) $$f(2)|$$g(0) $$g(100)|$$h(-100) $$h(1)|$$k(0) $$k(100)</p>
expect:
    showsOf:
        - { name: p, shows: "＿ 4|＿ 10000|10000 ＿|＿ 10000" }
```

```yaml case
name: at a symbol the domain is not applied
doenetML: |
    <setup><function name="f" domain="[-4,2)">x^2-8</function></setup>
    <p name="p">$$f(a) $$f(-5) $$f(-4)</p>
expect:
    showsOf:
        - { name: p, shows: "a^{2} - 8 ＿ 8" }
```

```yaml case
name: an empty interval is defined nowhere
doenetML: |
    <setup><function name="f" domain="(2,1)">x^2</function></setup>
    <p name="p">$$f(1.5)</p>
expect:
    showsOf:
        - { name: p, shows: "＿" }
```

```yaml case
name: a domain from a math input follows what is typed
doenetML: |
    <mathInput name="b" prefill="1"/>
    <setup><function name="f" domain="[0,$b]">x^2</function></setup>
    <p name="p">$$f(2)</p>
expect:
    showsOf:
        - { name: p, shows: "＿" }
    diagnostics:
        - { level: info, marks: 'domain="[0,$b]"' }
steps:
    - do: typeMath
      name: b
      value: "2"
      expect:
          showsOf:
              - { name: p, shows: "4" }
    - do: reload
      expect:
          showsOf:
              - { name: p, shows: "4" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "no info: a reader could leave something missing, and nothing says so at load"
        fails:
            - 'no info at "domain=\"[0,$b]\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "domain=\"[0,$b]\""'
```

```yaml case
name: a domain written as a reference to an interval
doenetML: |
    <setup>
      <interval name="i">[0,1]</interval>
      <function name="f" domain="$i">x^2</function>
    </setup>
    <p name="p">$$f(5) $$f(0.5)</p>
expect:
    showsOf:
        - { name: p, shows: "＿ 0.25" }
```

```yaml case
name: an extend's domain is its own
doenetML: |
    <setup>
      <function name="f">x^2</function>
      <function name="g" extend="$f" domain="[0,1]"/>
    </setup>
    <p name="p">$$f(2) $$g(2) $$g(1)</p>
expect:
    showsOf:
        - { name: p, shows: "4 ＿ 1" }
```

```yaml case
name: in a graph the curve is drawn over its domain
doenetML: |
    <graph>
      <function name="f" domain="[0,2]">x^2</function>
      <function name="g">x^3</function>
    </graph>
expect:
    shows: "[graph: curve, curve]"
    renders:
        f: { extent: [0, 2], passesThrough: [[1, 1], [2, 4], [3, null], [-1, null]] }
        g: { extent: [null, null], passesThrough: [[-1, -1], [2, 8]] }
```

```yaml case
name: a domain past the graph's edge, or empty, is drawn nowhere in it
doenetML: |
    <graph xMin="-5" xMax="5">
      <function name="f" domain="[10,20]">x</function>
      <function name="g" domain="(2,1)">x^2</function>
      <function name="h" domain="[3,20]">x^3</function>
    </graph>
expect:
    renders:
        f: { extent: null, passesThrough: [[15, null]] }
        g: { extent: null, passesThrough: [[1.5, null]] }
        h: { extent: [3, null], passesThrough: [[4, 64], [8, null]] }
```

```yaml case
principle: [VALUES-1.2, VALUES-2.3]
name: the domain applies inside a math, and in a function whose formula evaluates the function, inside a math too
doenetML: |
    <setup><function name="f" domain="(0,2]">x^2</function>
    <function name="fa">$$f(x)</function><function name="fxp1">$$f(x+1)</function><function name="fp1">$$f(x)+1</function><function name="fp1a">$$f(x)+<math>1</math></function><function name="fxp1p1">$$f(x+1)+1</function><function name="fm"><math>$$f(x)</math></function><function name="fp1m"><math>$$f(x)+1</math></function></setup>
    <p name="p1"><math>$$f(3)</math>|<math>$$f(1)</math>|<math>$$f(3)+1</math></p>
    <p name="p2">$$fa(0) $$fa(1) $$fa(2) $$fa(3)|$$fxp1(0) $$fxp1(1) $$fxp1(2) $$fxp1(3)|$$fp1(0) $$fp1(1) $$fp1(2) $$fp1(3)</p>
    <p name="p3">$$fp1a(0) $$fp1a(1) $$fp1a(2) $$fp1a(3)|$$fxp1p1(0) $$fxp1p1(1) $$fxp1p1(2) $$fxp1p1(3)</p>
    <p name="p4">$$fm(0) $$fm(1) $$fm(2) $$fm(3)|$$fp1m(0) $$fp1m(1) $$fp1m(2) $$fp1m(3)</p>
    <p name="p5"><evaluate function="$fa" input="3"/>|<evaluate function="$fm" input="0"/>|<evaluate function="$fp1m" input="3"/></p>
expect:
    showsOf:
        - { name: p1, shows: "＿|1|＿ + 1" }
        - { name: p2, shows: "＿ 1 4 ＿|1 4 ＿ ＿|＿ + 1 2 5 ＿ + 1" }
        - { name: p3, shows: "＿ + 1 2 5 ＿ + 1|2 5 ＿ + 1 ＿ + 1" }
        - { name: p4, shows: "＿ 1 4 ＿|＿ + 1 2 5 ＿ + 1" }
        - { name: p5, shows: "＿|＿|＿ + 1" }
expectedFailures:
    js:
        ref: "#4842"
        reason: "the domain is ignored inside a math in a formula"
        fails:
            - "after the load: p4 shows"
            - "after the load: p5 shows"
    cells:
        ref: "#4843"
        reason: "the domain is ignored in a formula"
        fails:
            - "after the load: p4 shows"
            - "after the load: p5 shows"
```

### function.domain-invalid: a domain that isn't an interval is an error, and the function is defined everywhere

**Statement.** A `domain` written as something that isn't an interval (`domain="hello"`,
`domain="5"`) is an error at `domain`, and the function is made as if `domain` weren't written,
defined everywhere (DIAGNOSTICS-2.8). `domain=""` is as if not written, with a warning at it
(DIAGNOSTICS-2.8). A domain written from a value (a reference to an `<interval>` holding a math
input) that could stop being an interval is an info at `domain`, at load, and while it isn't one the
function is defined everywhere (DIAGNOSTICS-2.8, DIAGNOSTICS-2.9).

```yaml case
name: a domain that isn't an interval is an error, and the function is defined everywhere
doenetML: |
    <setup><function name="f" domain="hello">x^2</function></setup>
    <p name="p">$$f(5)</p>
expect:
    showsOf:
        - { name: p, shows: "25" }
    diagnostics:
        - { level: error, marks: 'domain="hello"' }
expectedFailures:
    js:
        ref: "#4292"
        reason: "two warnings at domain, not one error"
        fails:
            - 'after the load: no error at "domain=\"hello\""'
            - 'after the load: unexpected warning doenet-w0106 at "domain=\"hello\""'
            - 'after the load: unexpected warning doenet-w0038 at "domain=\"hello\""'
```

```yaml case
name: a domain that is a number is an error
doenetML: |
    <setup><function name="f" domain="5">x^2</function></setup>
    <p name="p">$$f(3)</p>
expect:
    showsOf:
        - { name: p, shows: "9" }
    diagnostics:
        - { level: error, marks: 'domain="5"' }
expectedFailures:
    js:
        ref: "#4292"
        reason: "two warnings at domain, not one error"
        fails:
            - 'after the load: no error at "domain=\"5\""'
            - 'after the load: unexpected warning doenet-w0106 at "domain=\"5\""'
            - 'after the load: unexpected warning doenet-w0038 at "domain=\"5\""'
```

```yaml case
name: an empty domain is as if not written, with a warning
doenetML: |
    <setup><function name="f" domain="">x^2</function></setup>
    <p name="p">$$f(5)</p>
expect:
    showsOf:
        - { name: p, shows: "25" }
    diagnostics:
        - { level: warning, marks: 'domain=""' }
```

```yaml case
name: a domain from an interval that a reader can make none is an info at load, and the function is defined everywhere while it is none
doenetML: |
    <mathInput name="d" prefill="[0,1]"/>
    <setup>
      <interval name="i">$d</interval>
      <function name="f" domain="$i">x^2</function>
    </setup>
    <p name="p">$$f(5) $$f(0.5)</p>
expect:
    showsOf:
        - { name: p, shows: "＿ 0.25" }
    diagnostics:
        - { level: info, marks: 'domain="$i"' }
steps:
    - do: typeMath
      name: d
      value: hello
      expect:
          showsOf:
              - { name: p, shows: "25 0.25" }
    - do: typeMath
      name: d
      value: "[0,1]"
      expect:
          showsOf:
              - { name: p, shows: "＿ 0.25" }
expectedFailures:
    js:
        ref: "#3949"
        reason: "an info comes and goes with the value, instead of being there from the load"
        fails:
            - 'no info at "domain=\"$i\""'
    cells:
        ref: "#5180"
        reason: "no info at load where a reader could cause it"
        fails:
            - 'no info at "domain=\"$i\""'
```

## Drawing

### function.graph: in a graph a function is drawn as a curve, in its style, with its label

**Statement.** In a graph a function is drawn as a curve, `y` its value at `x`, over its domain
(function.domain), in its style: `styleNumber` chooses the style, and `lineWidth` its line's width
(INHERITANCE-1.11). `labelIsName` labels it with its name (INHERITANCE-1.9). `$f` written in a
graph draws it again, and an extend that writes `styleNumber` is drawn in its own style
(REFERENCES-1.5). Whether a reader can drag a function's curve is not stated here.

```yaml case
name: a function in a graph is a curve through its values
doenetML: <graph><function name="f">x^2+1</function></graph>
expect:
    shows: "[graph: curve]"
    renders:
        f:
            kind: curve
            label: ""
            passesThrough: [[0, 1], [1, 2], [-2, 5]]
            style: { lineColor: "#1f5dff", lineWidth: 4, lineStyle: solid }
```

```yaml case
name: styleNumber and lineWidth, and labelIsName
doenetML: <graph><function name="f" styleNumber="2" lineWidth="5" labelIsName>x^2+1</function></graph>
expect:
    renders:
        f: { label: f, style: { lineColor: "#D4042D", lineWidth: 5 } }
```

```yaml case
name: a reference and an extend in a graph draw it again, the extend in its own style
doenetML: |
    <setup><function name="f">x^2</function></setup>
    <graph>
      $f
      <function name="g" extend="$f" styleNumber="3"/>
    </graph>
expect:
    shows: "[graph: curve, curve]"
    renders:
        g: { passesThrough: [[2, 4]], style: { lineColor: "#a6510c" } }
```

### function.text: outside a graph a function is drawn as its formula

**Statement.** Outside a graph a function is drawn as its formula, in the text around it, and so is
`$f` written there. A function written in an `<m>` is typeset as its formula there. A `styleNumber`
written on one drawn in text does nothing there, with an info at it (INHERITANCE-1.11).

```yaml case
name: a function in text is drawn as its formula
doenetML: |
    <p name="p1"><function name="f">x^2+1</function></p>
    <p name="p2">$f</p>
expect:
    showsOf:
        - { name: p1, shows: "x^{2} + 1" }
        - { name: p2, shows: "x^{2} + 1" }
```

```yaml case
name: a function in an m is typeset as its formula
doenetML: <p name="p"><m>f(x) = <function>x^2+1</function></m></p>
expect:
    showsOf:
        - { name: p, shows: "f(x) = x^{2} + 1" }
```

```yaml case
name: a styleNumber on a function drawn in text does nothing, with an info at it
doenetML: <p name="p"><m>f(x) = <function styleNumber="2">x^2+1</function></m></p>
expect:
    showsOf:
        - { name: p, shows: "f(x) = x^{2} + 1" }
    diagnostics:
        - { level: info, marks: 'styleNumber="2"' }
```

## Properties

### function.properties: its formula, variables, domain and counts are properties; `lineWidth` is not

**Statement.** A function's properties (PROPERTIES-1.1) include `formula` (function.formula),
`variables`, its variables, one per input, `variable`, the first, `domain`, and `numInputs` and
`numOutputs`. What reading `domain` gives isn't stated yet (#4757, how a subset of R^n is represented). `lineWidth` is not a property: `$f.lineWidth` names nothing, an error
(PROPERTIES-2.1, DIAGNOSTICS-2.7).

```yaml case
name: the variables as properties
doenetML: |
    <setup>
      <function name="f" variables="s t">s+t</function>
      <function name="g">x^2</function>
    </setup>
    <p name="p">$f.variables</p>
expect:
    showsOf:
        - { name: p, shows: "s, t" }
    references:
        - { ref: "$f.variables[2]", value: t }
        - { ref: $g.variable, value: x }
```

```yaml case
name: lineWidth is not a property
doenetML: |
    <setup><function name="f" lineWidth="5">x^2</function></setup>
    <p>$f.lineWidth</p>
expect:
    shows: "⟦⟧"
    diagnostics:
        - { level: error, marks: $f.lineWidth }
```

### function.style-description: its style in words

**Statement.** `styleDescription` describes a function's style in words, its line's width and
color: `thick blue` for style 1, `red` for style 2. A `lineWidth` of 1 or less is `thin`, of 4 or
more `thick`, and between them no word. `styleDescriptionWithNoun` adds the noun, `function`
(`thick blue function`). A style defined with a `<styleDefinition>` is described by what it
defines (`thin dashed green`).

```yaml case
name: style 1, style 2, and line widths
doenetML: |
    <setup>
      <function name="a">x</function>
      <function name="b" styleNumber="2">x</function>
      <function name="c" lineWidth="1">x</function>
      <function name="d" lineWidth="2">x</function>
    </setup>
    <p name="p">$a.styleDescription | $a.styleDescriptionWithNoun | $b.styleDescription | $c.styleDescription | $d.styleDescription</p>
expect:
    showsOf:
        - { name: p, shows: "thick blue | thick blue function | red | thin blue | blue" }
```

```yaml case
name: a style defined with a styleDefinition
doenetML: |
    <setup>
      <styleDefinition styleNumber="3" lineColor="green" lineStyle="dashed" lineWidth="1"/>
      <function name="f" styleNumber="3">x</function>
    </setup>
    <p name="p">$f.styleDescription | $f.styleDescriptionWithNoun</p>
expect:
    showsOf:
        - { name: p, shows: "thin dashed green | thin dashed green function" }
```

## In other tags

### function.as-a-math: a function read where a math is read is its formula

**Statement.** A function written where a math is read, as another tag's content or attribute, is
its formula there (function.formula, VALUES-1.1): a point's coordinate written as `$f` is the
formula.

```yaml case
name: a function as a point's coordinate is its formula
doenetML: |
    <setup><function name="f">x^2+1</function></setup>
    <point name="P">($f, 1)</point>
    <p name="p">$P</p>
expect:
    showsOf:
        - { name: p, shows: "( x^{2} + 1, 1 )" }
```

### function.piecewise-piece: a function in a `<piecewiseFunction>` is the piece on its domain

**Statement.** A `<function>` written in a `<piecewiseFunction>` is one of its pieces, defined on
the function's `domain`: the piecewise function's value at a number is the value of the piece whose
domain holds it, and in a graph it is drawn as one curve. In text it is drawn as its cases, a line for
each piece. A piece with no formula, such as one made `through` points, has `＿` on its line, and the
other pieces are drawn as they are. What else a `<piecewiseFunction>` does is
not stated here.

```yaml case
name: each piece on its domain, drawn in a graph and evaluated
doenetML: |
    <graph>
      <piecewiseFunction name="pf">
        <function domain="(-infinity,0)">-x</function>
        <function domain="[0,infinity)">x^2</function>
      </piecewiseFunction>
    </graph>
    <p name="p">$$pf(-2) $$pf(3)</p>
expect:
    shows: "[graph: curve] 2 9"
    showsOf:
        - { name: p, shows: "2 9" }
```

```yaml case
name: a piece with no formula is a blank on its line, and the other pieces are drawn
doenetML: |
    <setup><piecewiseFunction name="pf"><function domain="[0,1]">x+5</function><function through="(0,0) (1,1) (2,0)"/></piecewiseFunction></setup>
    <p name="p">$pf</p><p name="q">$$pf(0.5) $$pf(2)</p>
expect: { showsOf: [{ name: p, shows: "«a»x+5«b»＿«c»" }, { name: q, shows: "5.5 0" }] }
expectedFailures:
    cells:
        ref: "#4828"
        reason: "the whole function is drawn as a blank"
        fails:
            - "after the load: p shows"
```

## Interpolation and extrema

### function.interpolated: with no formula, `through`, `minima` and `maxima` give points it passes through

**Statement.** A function with no formula, written with `through`, `minima` or `maxima`, each a list
of points, is not the function 0 (function.formula) but a function of its variable that passes
through each point written, with a local minimum at each point of `minima` and a local maximum at
each point of `maxima`. With one point of `minima` alone it is the parabola with its vertex there,
`minima="(3,4)"` taking the values of `(x-3)^2+4`, and with one point of `maxima` alone the parabola
opening down, `maxima="(-1,2)"` those of `-(x+1)^2+2`. What it is between the points otherwise is
not stated. A third coordinate of a point in `through` is dropped, with a warning at the attribute.
While two of its points share an `x`, it is no function: its value is a blank everywhere. That is a
warning at `through` when the points share it at load and nothing can change that, an info when a
reader could separate them, by any drag, and an info too when they differ at load but a reader can
set their `x`s exactly (an input, a slider, a button, a grid); points that only free drags could
bring together have no diagnostic (DIAGNOSTICS-2.9).

```yaml case
name: a parabola through one extremum, and a function through points and extrema
doenetML: |
    <setup>
      <function name="f" minima="(3,4)"/>
      <function name="g" maxima="(-1,2)"/>
      <function name="h" minima="(3,4)" through="(-1,5) (4,2)" maxima="(1,0)"/>
    </setup>
    <p name="p">$$f(1) $$f(3) $$g(0) $$g(-1)|$$h(-1) $$h(1) $$h(3) $$h(4)</p>
expect:
    showsOf:
        - { name: p, shows: "8 4 1 2|5 0 4 2" }
```

```yaml case
name: a third coordinate in through is dropped, with a warning
principle: DIAGNOSTICS-2.1
doenetML: <setup><function name="f" through="(1,2) (5,6,7) (3,0)"/></setup><p name="p">$$f(1) $$f(5) $$f(3)</p>
expect:
    showsOf: [{ name: p, shows: "2 6 0" }]
    diagnostics: [{ level: warning, marks: 'through="(1,2) (5,6,7) (3,0)"' }]
expectedFailures:
    js:
        ref: "#4803"
        reason: "no warning"
        fails:
            - 'after the load: no warning at "through=\"(1,2) (5,6,7) (3,0)\""'
    cells:
        ref: "#4803"
        reason: "the point is left out, with no warning"
        fails:
            - "after the load: p shows"
            - 'after the load: no warning at "through=\"(1,2) (5,6,7) (3,0)\""'
```

```yaml case
name: a function through two points with one x is a blank everywhere, with a warning where nothing can change it, and an info where a reader could separate them
principle: DIAGNOSTICS-2.9
doenetML: |
    <graph><point name="A">(1,2)</point><point name="B">(1,5)</point></graph>
    <setup>
      <function name="f" through="(3,4) (3,5)"/>
      <function name="g" through="$A $B"/>
    </setup>
    <p name="p">$$f(3)|$$f(1)|$$g(1)|$$g(3)</p>
expect:
    showsOf:
        - { name: p, shows: "＿|＿|＿|＿" }
    diagnostics:
        - { level: warning, marks: 'through="(3,4) (3,5)"' }
        - { level: info, marks: 'through="$A $B"' }
steps:
    - { do: drag, name: B, to: [3, 4], expect: { showsOf: [{ name: p, shows: "＿|＿|2|4" }] } }
expectedFailures:
    js:
        ref: "#4168, #3949"
        reason: "the function is NaN, not a blank, and the diagnostic is at the function, not at through, and an info goes when the points part"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (drag): p shows'
            - 'no warning at "through=\"(3,4) (3,5)\""'
            - 'no info at "through=\"$A $B\""'
            - 'unexpected warning doenet-w0042 at "<function name=\"f\" through=\"(3,4) (3,5)\"/>"'
            - 'after the load: unexpected info doenet-w0042 at "<function name=\"g\" through=\"$A $B\"/>"'
    cells:
        ref: "#4168"
        reason: "the function is NaN, not a blank, and no diagnostic says why"
        fails:
            - 'after the load: p shows'
            - 'after step 1 (drag): p shows'
            - 'no warning at "through=\"(3,4) (3,5)\""'
            - 'no info at "through=\"$A $B\""'
```

```yaml case
name: a function through points with different xs has no diagnostic where only free drags could give two of them one x, and an info where an input sets an x
principle: DIAGNOSTICS-2.9
doenetML: |
    <mathInput name="x" prefill="3"/>
    <graph><point name="A">(1,2)</point><point name="B">(3,4)</point><point name="C">($x,4)</point></graph>
    <setup>
      <function name="f" through="$A $B"/>
      <function name="g" through="$A $C"/>
    </setup>
    <p name="p">$$f(3)|$$g(1)|$$g(3)</p>
expect:
    showsOf:
        - { name: p, shows: "4|2|4" }
    diagnostics:
        - { level: info, marks: 'through="$A $C"' }
steps:
    - { do: typeMath, name: x, value: "1", expect: { showsOf: [{ name: p, shows: "4|＿|＿" }] } }
    - { do: typeMath, name: x, value: "3", expect: { showsOf: [{ name: p, shows: "4|2|4" }] } }
expectedFailures:
    js:
        ref: "#4168, #3949"
        reason: "no info at load where a reader could give the points one x; while they have one, the function is NaN and the info is at it, not at through"
        fails:
            - 'no info at "through=\"$A $C\""'
            - 'after step 1 (typeMath): p shows'
            - 'after step 1 (typeMath): unexpected info doenet-w0042 at "<function name=\"g\" through=\"$A $C\"/>"'
    cells:
        ref: "#4168"
        reason: "no info at load where a reader could give the points one x, and the function is NaN while they have one"
        fails:
            - 'no info at "through=\"$A $C\""'
            - 'after step 1 (typeMath): p shows'
```

### function.extrema: `minima` and `maxima` are its local extrema, as points

**Statement.** `$f.minima` lists a function's local minima, each a point `(x, y)`, in the order of
their `x`, and `$f.numMinima` counts them; `$f.maxima` and `$f.numMaxima` are its local maxima. They
are computed again when its formula changes (VALUES-1.1).

```yaml case
name: the extrema of a formula and of a function through points
doenetML: |
    <setup>
      <function name="f">x^3-3x</function>
      <function name="g" through="(0,0) (1,1) (2,0)"/>
    </setup>
    <p name="p">$f.numMinima $f.minima|$f.numMaxima $f.maxima|$g.numMaxima $g.maxima</p>
expect:
    showsOf:
        - { name: p, shows: "1 ( 1, -2 )|1 ( -1, 2 )|1 ( 1, 1 )" }
    references:
        - { ref: "$f.minima[1]", value: "(1,-2)" }
```

## Open items

- **Several intervals as the domain of a function of one variable** (`domain="(0,1) (2,3)"`): not
  stated; whether a union is a domain is #1000.
- **A domain written as a reference to a math holding an interval** (`domain="$d"`, `$d` a
  `<math>` or a math input holding `[0,1]`): not stated; neither core reads it as a domain today.
  A reference to an `<interval>` is stated (function.domain).
- **`inf` written as an end of a domain**: not stated (open: needs a decision); the cases write
  `infinity`, `∞` or `oo`.
- **A numerical function (`symbolic="false"`) at a number outside its domain**: not stated (open:
  needs a decision).
- **An evaluation with no argument, `$$f()`**: not stated (open: needs a decision).
- **Where the error of `$$s` in `copy` or `extend` is marked** (`s` not a function being
  evaluated): it is an error (NAMES-1.3), but whether it is marked at the tag or at the attribute
  is not stated (open: needs a decision). In
  `<math name="s">x+1</math><p><math copy="$$s"/></p><p><math extend="$$s"/></p>` the JavaScript
  core reads each as `$s`, with no diagnostic; the cells core gives an error at the tag for the
  `copy` and at the attribute for the `extend`. `$$s` written in content is an error at the
  reference (NAMES-1.3).
- **A formula that doesn't parse** (`x^`), and `formula` written as an attribute: not stated yet.
- **Dragging a function's curve**: not stated.
- **A function made from an interpolated function with another variable** (`<function
  variable="y">$f</function>` of `<function name="f" minima="(3,4)"/>`): not stated. The JavaScript
  core makes it the same function of `y`; the cells core a blank.
- **Several inputs or outputs, and `<piecewiseFunction>` itself**: later specs. Derivatives and
  the function operators have their own specs.
